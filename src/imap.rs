//! Surveillance IMAP (IDLE ou relève).
//!
//! - Boîte ouverte en lecture seule (EXAMINE) : rien n'est jamais marqué comme lu.
//! - Seul l'en-tête From est demandé (BODY.PEEK[HEADER.FIELDS (FROM)]).
//! - Les nouveaux messages sont repérés par leur UID.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use async_imap::extensions::idle::IdleResponse;
use futures::TryStreamExt;
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;

use crate::config::{Auth, Compte, ModeSurveillance};
use crate::expediteur::{self, Expediteur};
use crate::superviseur::{Contexte, ErreurAuth, Etat, Evenement};

type Flux = TlsStream<TcpStream>;
type Session = async_imap::Session<Flux>;

const DELAI_COMMANDE: Duration = Duration::from_secs(60);
/// Les serveurs coupent IDLE vers 29 min ; on relance toutes les 9 min.
const DUREE_IDLE: Duration = Duration::from_secs(9 * 60);
/// Au-delà, les messages sont regroupés (« +N ») sans lire tous les en-têtes.
const MAX_ENTETES: u32 = 20;

/// Point de repère : UIDVALIDITY et dernier UID connu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Repere {
    validite: u32,
    dernier: u32,
}

async fn avec_delai<T, F>(quoi: &str, f: F) -> Result<T>
where
    F: std::future::Future<Output = async_imap::error::Result<T>>,
{
    match tokio::time::timeout(DELAI_COMMANDE, f).await {
        Ok(r) => r.with_context(|| quoi.to_string()),
        Err(_) => Err(anyhow!("délai dépassé : {quoi}")),
    }
}

/// Jeton XOAUTH2 (RFC 7628, format Google/Microsoft).
struct XOAuth2 {
    chaine: String,
    envoye: bool,
}

impl async_imap::Authenticator for &mut XOAuth2 {
    type Response = String;
    fn process(&mut self, _defi: &[u8]) -> String {
        if self.envoye {
            // Le serveur a renvoyé un détail d'erreur : réponse vide pour terminer.
            String::new()
        } else {
            self.envoye = true;
            self.chaine.clone()
        }
    }
}

/// Connexion + identification. Renvoie la session ouverte.
async fn ouvrir(c: &Compte, ctx: &Contexte) -> Result<Session> {
    let flux = crate::net::connecter_tls(c.hote.trim(), c.port, &ctx.proxy).await?;
    let mut client = async_imap::Client::new(flux);
    let accueil = tokio::time::timeout(DELAI_COMMANDE, client.read_response())
        .await
        .map_err(|_| anyhow!("le serveur n'envoie pas de message d'accueil"))?
        .context("lecture de l'accueil IMAP")?;
    if accueil.is_none() {
        bail!("connexion fermée par le serveur");
    }
    let utilisateur = c.utilisateur.trim();
    let session = match c.auth {
        Auth::MotDePasse => {
            let mdp = crate::secrets::lire(&c.id, crate::secrets::Genre::MotDePasse)
                .ok_or_else(|| ErreurAuth("aucun mot de passe enregistré pour ce compte".into()))?;
            let r = tokio::time::timeout(DELAI_COMMANDE, client.login(utilisateur, mdp.as_str()))
                .await
                .map_err(|_| anyhow!("délai dépassé à l'identification"))?;
            match r {
                Ok(s) => s,
                Err((async_imap::error::Error::No(m), _))
                | Err((async_imap::error::Error::Bad(m), _)) => {
                    return Err(ErreurAuth(format!("identification refusée : {m}")).into());
                }
                Err((e, _)) => return Err(anyhow!(e).context("identification")),
            }
        }
        Auth::OauthGoogle | Auth::OauthMicrosoft => {
            let jeton = crate::oauth::jeton_acces(c, &ctx.general).await?;
            let mut x = XOAuth2 {
                chaine: format!(
                    "user={utilisateur}\x01auth=Bearer {}\x01\x01",
                    jeton.as_str()
                ),
                envoye: false,
            };
            let r = tokio::time::timeout(DELAI_COMMANDE, client.authenticate("XOAUTH2", &mut x))
                .await
                .map_err(|_| anyhow!("délai dépassé à l'identification OAuth2"))?;
            use zeroize::Zeroize;
            x.chaine.zeroize();
            match r {
                Ok(s) => s,
                Err((async_imap::error::Error::No(m), _))
                | Err((async_imap::error::Error::Bad(m), _)) => {
                    crate::oauth::oublier_jeton(&c.id);
                    return Err(ErreurAuth(format!("jeton OAuth2 refusé : {m}")).into());
                }
                Err((e, _)) => return Err(anyhow!(e).context("identification OAuth2")),
            }
        }
        Auth::Windows => bail!("la session Windows n'est utilisable qu'avec Exchange (EWS)"),
    };
    Ok(session)
}

/// Plus grand UID présent (0 si la boîte est vide).
async fn dernier_uid(s: &mut Session, uid_next: Option<u32>) -> Result<u32> {
    if let Some(n) = uid_next {
        return Ok(n.saturating_sub(1));
    }
    let r = tokio::time::timeout(DELAI_COMMANDE, async {
        let flux = s.uid_fetch("*", "(UID)").await?;
        let v: Vec<async_imap::types::Fetch> = flux.try_collect().await?;
        Ok::<_, async_imap::error::Error>(v.iter().filter_map(|f| f.uid).max().unwrap_or(0))
    })
    .await
    .map_err(|_| anyhow!("délai dépassé (UID)"))?;
    match r {
        Ok(u) => Ok(u),
        // Boîte vide : certains serveurs répondent NO/BAD à « * ».
        Err(async_imap::error::Error::No(_)) | Err(async_imap::error::Error::Bad(_)) => Ok(0),
        Err(e) => Err(anyhow!(e).context("lecture du dernier UID")),
    }
}

/// Clé d'un message signalé : dossier + UID (unique pour un compte et une validité d'UID).
fn cle_message(dossier: &str, uid: u32) -> String {
    format!("{dossier}\u{1f}{uid}")
}

fn est_lu(f: &async_imap::types::Fetch) -> bool {
    f.flags().any(|x| x == async_imap::types::Flag::Seen)
}

/// Au plus autant de messages signalés suivis par dossier (les plus récents).
const MAX_SUIVIS: usize = 300;

/// Parmi les messages signalés, ceux qui ont été lus, supprimés ou déplacés depuis.
/// Simple lecture des drapeaux (FETCH FLAGS) : la boîte reste ouverte en lecture seule.
async fn verifier_lus(s: &mut Session, suivis: &mut Vec<u32>) -> Result<Vec<u32>> {
    if suivis.is_empty() {
        return Ok(Vec::new());
    }
    let ensemble = suivis
        .iter()
        .map(|u| u.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let r = tokio::time::timeout(DELAI_COMMANDE, async {
        let flux = s.uid_fetch(&ensemble, "(UID FLAGS)").await?;
        let v: Vec<async_imap::types::Fetch> = flux.try_collect().await?;
        Ok::<_, async_imap::error::Error>(v)
    })
    .await
    .map_err(|_| anyhow!("délai dépassé (lecture des drapeaux)"))?;
    let non_lus: Vec<u32> = match r {
        Ok(v) => v
            .iter()
            .filter(|f| !est_lu(f))
            .filter_map(|f| f.uid)
            .collect(),
        // Plus aucun de ces messages dans le dossier.
        Err(async_imap::error::Error::No(_)) => Vec::new(),
        Err(e) => return Err(anyhow!(e).context("lecture des drapeaux")),
    };
    let (garder, lus): (Vec<u32>, Vec<u32>) = suivis.iter().partition(|u| non_lus.contains(u));
    *suivis = garder;
    Ok(lus)
}

/// Cherche les messages plus récents que le repère et renvoie leurs expéditeurs
/// (messages déjà lus exclus), avec leur UID.
async fn nouveaux(
    s: &mut Session,
    repere: &mut Repere,
    dossier: &str,
) -> Result<Vec<(u32, Expediteur)>> {
    let debut = repere.dernier.saturating_add(1);
    let r = tokio::time::timeout(DELAI_COMMANDE, async {
        let flux = s.uid_fetch(format!("{debut}:*"), "(UID)").await?;
        let v: Vec<async_imap::types::Fetch> = flux.try_collect().await?;
        Ok::<_, async_imap::error::Error>(v)
    })
    .await
    .map_err(|_| anyhow!("délai dépassé (recherche des nouveaux messages)"))?;
    let liste = match r {
        Ok(v) => v,
        Err(async_imap::error::Error::No(_)) | Err(async_imap::error::Error::Bad(_)) => Vec::new(),
        Err(e) => return Err(anyhow!(e).context("recherche des nouveaux messages")),
    };
    let mut uids: Vec<u32> = liste
        .iter()
        .filter_map(|f| f.uid)
        .filter(|u| *u > repere.dernier)
        .collect();
    uids.sort_unstable();
    uids.dedup();
    let Some(&max) = uids.last() else {
        return Ok(Vec::new());
    };

    // En-têtes From des derniers messages seulement (au plus MAX_ENTETES).
    let a_lire: Vec<u32> = uids
        .iter()
        .rev()
        .take(MAX_ENTETES as usize)
        .rev()
        .copied()
        .collect();
    let ensemble = a_lire
        .iter()
        .map(|u| u.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let r = tokio::time::timeout(DELAI_COMMANDE, async {
        let flux = s
            .uid_fetch(&ensemble, "(UID FLAGS BODY.PEEK[HEADER.FIELDS (FROM)])")
            .await?;
        let v: Vec<async_imap::types::Fetch> = flux.try_collect().await?;
        Ok::<_, async_imap::error::Error>(v)
    })
    .await
    .map_err(|_| anyhow!("délai dépassé (lecture des expéditeurs)"))?
    .context("lecture des expéditeurs")?;
    // Déjà lu (par exemple sur le téléphone) avant d'avoir été vu ici : pas d'alerte.
    let mut parus: Vec<(u32, Expediteur)> = r
        .iter()
        .filter(|f| !est_lu(f))
        .filter_map(|f| {
            f.uid.map(|u| {
                (
                    u,
                    f.header()
                        .map(expediteur::depuis_entetes)
                        .unwrap_or_default()
                        .avec_cle(cle_message(dossier, u)),
                )
            })
        })
        .collect();
    parus.sort_by_key(|(u, _)| *u);
    // Messages au-delà de MAX_ENTETES : comptés sans expéditeur.
    let mut resultat: Vec<(u32, Expediteur)> = uids
        .iter()
        .filter(|u| !a_lire.contains(u))
        .map(|&u| (u, Expediteur::default().avec_cle(cle_message(dossier, u))))
        .collect();
    resultat.extend(parus);
    repere.dernier = max;
    Ok(resultat)
}

fn vider_non_sollicites(s: &mut Session) {
    while s.unsolicited_responses.try_recv().is_ok() {}
}

/// Une session complète : connexion, attente, détection. Ne rend la main qu'en cas d'erreur
/// (ou d'arrêt demandé, avec Ok).
async fn session(
    c: &Compte,
    dossier: &str,
    cle: &str,
    ctx: &Contexte,
    memoire: &std::sync::Mutex<Option<Repere>>,
    suivis_m: &std::sync::Mutex<Vec<u32>>,
) -> Result<()> {
    // Le repère survit aux reconnexions : les messages arrivés pendant une coupure sont signalés.
    let lire = || memoire.lock().map(|g| *g).unwrap_or(None);
    let ecrire = |r: Repere| {
        if let Ok(mut g) = memoire.lock() {
            *g = Some(r);
        }
    };
    let mut repere = lire();
    let mut s = ouvrir(c, ctx).await?;
    let boite = avec_delai("ouverture du dossier", s.examine(dossier))
        .await
        .map_err(|e| anyhow!("dossier « {dossier} » : {e:#}"))?;
    let validite = boite.uid_validity.unwrap_or(0);
    let mut suivis: Vec<u32> = suivis_m.lock().map(|g| g.clone()).unwrap_or_default();
    // Heure du dernier signalement de ce dossier : déclenche une heure de relecture rapprochée.
    let mut dernier_signal: Option<std::time::Instant> =
        (!suivis.is_empty()).then(std::time::Instant::now);
    let garder = |v: &Vec<u32>| {
        if let Ok(mut g) = suivis_m.lock() {
            *g = v.clone();
        }
    };
    match repere {
        Some(r) if r.validite == validite => {}
        _ => {
            // Dossier renuméroté : les UID signalés n'ont plus de sens, leurs alertes sont retirées.
            if !suivis.is_empty() {
                let cles = suivis.drain(..).map(|u| cle_message(dossier, u)).collect();
                garder(&suivis);
                ctx.emettre(Evenement::Lus {
                    compte_id: c.id.clone(),
                    cles,
                });
            }
            let d = dernier_uid(&mut s, boite.uid_next).await?;
            let r = Repere {
                validite,
                dernier: d,
            };
            repere = Some(r);
            ecrire(r);
        }
    }
    let idle = c.mode == ModeSurveillance::Push
        && avec_delai("capacités", s.capabilities())
            .await?
            .has_str("IDLE");
    ctx.etat(cle, &c.id, Etat::Connecte);
    crate::journal::info(&format!(
        "{cle} : connecté ({})",
        if idle { "IDLE" } else { "relève" }
    ));

    loop {
        // Contrôle (y compris des messages arrivés pendant une coupure).
        if let Some(r) = repere.as_mut() {
            let liste = nouveaux(&mut s, r, dossier).await?;
            ecrire(*r);
            // Messages signalés entre-temps lus, supprimés ou déplacés : l'alerte est retirée.
            let lus = verifier_lus(&mut s, &mut suivis).await?;
            if !lus.is_empty() {
                let cles = lus.into_iter().map(|u| cle_message(dossier, u)).collect();
                ctx.emettre(Evenement::Lus {
                    compte_id: c.id.clone(),
                    cles,
                });
            }
            if !liste.is_empty() {
                dernier_signal = Some(std::time::Instant::now());
                suivis.extend(liste.iter().map(|(u, _)| *u));
                if suivis.len() > MAX_SUIVIS {
                    suivis.drain(..suivis.len() - MAX_SUIVIS);
                }
                ctx.emettre(Evenement::Courrier {
                    compte_id: c.id.clone(),
                    expediteurs: liste.into_iter().map(|(_, e)| e).collect(),
                });
            }
            garder(&suivis);
        }
        vider_non_sollicites(&mut s);

        if idle {
            let mut h = s.idle();
            tokio::time::timeout(DELAI_COMMANDE, h.init())
                .await
                .map_err(|_| anyhow!("délai dépassé (IDLE)"))?
                .context("IDLE")?;
            {
                // Messages signalés encore non lus : relecture de leur état toutes les
                // 30 s, car certains serveurs ne signalent pas en IDLE une lecture faite
                // depuis un autre logiciel.
                let duree =
                    if crate::config::relecture_rapprochee(!suivis.is_empty(), dernier_signal) {
                        Duration::from_secs(crate::config::RELECTURE_LUS_S)
                    } else {
                        DUREE_IDLE
                    };
                let (attente, arret) = h.wait_with_timeout(duree);
                tokio::pin!(attente);
                let r = tokio::select! {
                    r = &mut attente => Some(r),
                    _ = ctx.annuler.cancelled() => return Ok(()),
                    _ = ctx.verifier.notified() => None,
                };
                drop(arret);
                match r {
                    // Nouveau message, délai écoulé ou interruption : on contrôle.
                    Some(r) => {
                        let _: IdleResponse = r.context("attente IDLE")?;
                    }
                    // Vérification demandée : on laisse l'attente se terminer proprement.
                    None => {
                        let _ = tokio::time::timeout(Duration::from_secs(10), &mut attente).await;
                    }
                }
            }
            s = tokio::time::timeout(DELAI_COMMANDE, h.done())
                .await
                .map_err(|_| anyhow!("délai dépassé (fin IDLE)"))?
                .context("fin IDLE")?;
        } else {
            let mut attente = c.intervalle() as u64;
            if crate::config::relecture_rapprochee(!suivis.is_empty(), dernier_signal) {
                attente = attente.min(crate::config::RELECTURE_LUS_S);
            }
            if !ctx.patienter(Duration::from_secs(attente)).await {
                let _ = tokio::time::timeout(Duration::from_secs(5), s.logout()).await;
                return Ok(());
            }
            avec_delai("NOOP", s.noop()).await?;
        }
    }
}

/// Tâche de surveillance d'un dossier d'un compte (jusqu'à l'arrêt).
/// Repère et messages signalés d'un dossier, conservés pour toute la vie du processus :
/// ils survivent au redémarrage de la surveillance (sortie de veille, réglages enregistrés),
/// pour que les messages déjà signalés soient toujours retirés une fois lus.
type MemoireDossier = Arc<(std::sync::Mutex<Option<Repere>>, std::sync::Mutex<Vec<u32>>)>;

static MEMOIRES: std::sync::LazyLock<std::sync::Mutex<HashMap<String, MemoireDossier>>> =
    std::sync::LazyLock::new(Default::default);

fn memoire_dossier(compte_id: &str, dossier: &str) -> MemoireDossier {
    let cle = format!("{compte_id}\u{1f}{dossier}");
    match MEMOIRES.lock() {
        Ok(mut m) => m.entry(cle).or_default().clone(),
        Err(_) => MemoireDossier::default(),
    }
}

pub async fn surveiller(c: Compte, dossier: String, ctx: Contexte) {
    let cle = format!("{}|{}", c.nom, dossier);
    let m = memoire_dossier(&c.id, &dossier);
    let (memoire, suivis) = (&m.0, &m.1);
    let id = c.id.clone();
    let ctx2 = ctx.clone();
    crate::superviseur::boucle(cle.clone(), id, ctx2, || {
        session(&c, &dossier, &cle, &ctx, memoire, suivis)
    })
    .await;
}

/// Test ponctuel d'un compte (bouton « Tester » des réglages).
pub async fn tester(c: &Compte, ctx: &Contexte) -> Result<String> {
    let mut s = ouvrir(c, ctx).await?;
    let mut lignes = Vec::new();
    for d in c.dossiers_effectifs() {
        match avec_delai("ouverture du dossier", s.examine(&d)).await {
            Ok(b) => lignes.push(crate::lang::trs(
                format!("« {d} » : {} message(s)", b.exists),
                format!("\"{d}\": {} message(s)", b.exists),
            )),
            Err(e) => lignes.push(format!("« {d} » : {e:#}")),
        }
    }
    let idle = avec_delai("capacités", s.capabilities())
        .await
        .map(|c| c.has_str("IDLE"))
        .unwrap_or(false);
    let _ = tokio::time::timeout(Duration::from_secs(5), s.logout()).await;
    lignes.push(if idle {
        crate::lang::tr(
            "IDLE (alerte immédiate) disponible.",
            "IDLE (instant alert) available.",
        )
        .to_string()
    } else {
        crate::lang::tr(
            "IDLE indisponible : relève périodique utilisée.",
            "IDLE unavailable: periodic polling used.",
        )
        .to_string()
    });
    Ok(lignes.join("\n"))
}

/// Test de bout en bout contre un vrai serveur (Dovecot local) :
/// `VC_TEST_IMAP=1 SSL_CERT_FILE=/tmp/dv/ca.pem cargo test integration -- --ignored --nocapture`
#[cfg(test)]
mod integration {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn depot(fichier: &str, from: &str) {
        let tmp = format!("/tmp/dv/mail/test/Maildir/tmp/{fichier}");
        let corps = format!(
            "From: {from}\r\nTo: test@localhost\r\nSubject: =?UTF-8?Q?Secret_m=C3=A9dical?=\r\n\r\nCorps confidentiel\r\n"
        );
        std::fs::write(&tmp, corps).unwrap();
        std::fs::rename(&tmp, format!("/tmp/dv/mail/test/Maildir/new/{fichier}")).unwrap();
    }

    /// Pose le drapeau \\Seen comme le ferait un autre logiciel (Maildir : suffixe « :2,S » dans cur/).
    fn marquer_lu(fichier: &str) {
        let base = "/tmp/dv/mail/test/Maildir";
        for d in ["cur", "new"] {
            for e in std::fs::read_dir(format!("{base}/{d}")).unwrap().flatten() {
                let nom = e.file_name().to_string_lossy().to_string();
                if nom.starts_with(fichier) {
                    let racine = nom.split(':').next().unwrap().to_string();
                    std::fs::rename(e.path(), format!("{base}/cur/{racine}:2,S")).unwrap();
                    return;
                }
            }
        }
        panic!("{fichier} introuvable");
    }

    fn contexte() -> (Contexte, Arc<Mutex<Vec<Evenement>>>) {
        let recus = Arc::new(Mutex::new(Vec::new()));
        let r2 = recus.clone();
        let ctx = Contexte {
            emetteur: Arc::new(move |e| r2.lock().unwrap().push(e)),
            annuler: tokio_util::sync::CancellationToken::new(),
            verifier: Arc::new(tokio::sync::Notify::new()),
            proxy: crate::net::Proxy::Direct,
            general: crate::config::General::default(),
        };
        (ctx, recus)
    }

    async fn attendre<F: Fn(&[Evenement]) -> bool>(
        r: &Arc<Mutex<Vec<Evenement>>>,
        f: F,
        s: u64,
    ) -> bool {
        for _ in 0..(s * 10) {
            if f(&r.lock().unwrap()) {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    fn courriers(v: &[Evenement]) -> Vec<Vec<Expediteur>> {
        v.iter()
            .filter_map(|e| {
                if let Evenement::Courrier { expediteurs, .. } = e {
                    Some(expediteurs.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    fn compte(mode: ModeSurveillance) -> Compte {
        let c = Compte {
            nom: "Test".into(),
            hote: "localhost".into(),
            port: 9993,
            utilisateur: "test".into(),
            mode,
            intervalle_s: 30,
            ..Compte::default()
        };
        crate::secrets::ecrire(&c.id, crate::secrets::Genre::MotDePasse, "secret123").unwrap();
        c
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore]
    async fn integration_imap() {
        if std::env::var("VC_TEST_IMAP").is_err() {
            return;
        }
        // SAFETY de test : dossier de configuration isolé.
        unsafe { std::env::set_var("APPDATA", "/tmp/dv/appdata") };
        depot("ancien.eml", "Ancien <ancien@x.fr>");

        // 1. IDLE : l'existant n'est pas signalé, le nouveau l'est en moins de 5 s.
        let c = compte(ModeSurveillance::Push);
        let (ctx, recus) = contexte();
        let t = tokio::spawn(surveiller(c.clone(), "INBOX".into(), ctx.clone()));
        assert!(
            attendre(
                &recus,
                |v| v.iter().any(|e| matches!(
                    e,
                    Evenement::Etat {
                        etat: Etat::Connecte,
                        ..
                    }
                )),
                15
            )
            .await,
            "pas connecté : {:?}",
            recus.lock().unwrap()
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(
            courriers(&recus.lock().unwrap()).is_empty(),
            "l'existant ne doit pas être signalé"
        );
        let t0 = std::time::Instant::now();
        depot("n1.eml", "=?UTF-8?B?w4lsaXNl?= Martin <elise@x.fr>");
        assert!(
            attendre(&recus, |v| !courriers(v).is_empty(), 10).await,
            "IDLE : rien reçu"
        );
        println!("IDLE : alerte en {:?}", t0.elapsed());
        let c1 = courriers(&recus.lock().unwrap());
        assert_eq!(c1[0].len(), 1);
        assert_eq!(c1[0][0].nom.as_deref(), Some("Élise Martin"));
        let cle_n1 = c1[0][0].cle.clone().expect("clé du message");

        // 1 bis. Message lu depuis un autre logiciel : l'alerte doit être retirée.
        let t0 = std::time::Instant::now();
        marquer_lu("n1.eml");
        let lus = |v: &[Evenement]| {
            v.iter()
                .any(|e| matches!(e, Evenement::Lus { cles, .. } if cles.contains(&cle_n1)))
        };
        assert!(
            attendre(&recus, lus, 10).await,
            "lecture ailleurs non détectée : {:?}",
            recus.lock().unwrap()
        );
        println!("Lu ailleurs : alerte retirée en {:?}", t0.elapsed());

        // 2. Trois messages d'un coup.
        depot("n2.eml", "A <a@x.fr>");
        depot("n3.eml", "B <b@x.fr>");
        depot("n4.eml", "C <c@x.fr>");
        assert!(
            attendre(
                &recus,
                |v| courriers(v).iter().map(|l| l.len()).sum::<usize>() >= 4,
                10
            )
            .await
        );

        // 3. Les messages ne sont pas marqués comme lus (restent dans new/ ou cur/ sans drapeau S).
        for e in std::fs::read_dir("/tmp/dv/mail/test/Maildir/cur")
            .unwrap()
            .flatten()
        {
            let n = e.file_name().to_string_lossy().to_string();
            // n1 a été marqué lu volontairement (étape 1 bis), pas par VeilleCourrier.
            assert!(
                n.starts_with("n1.eml") || (!n.contains(":2,S") && !n.ends_with('S')),
                "message marqué lu : {n}"
            );
        }

        // 4. Vérifier maintenant + arrêt propre.
        ctx.verifier.notify_waiters();
        tokio::time::sleep(Duration::from_millis(500)).await;
        ctx.annuler.cancel();
        tokio::time::timeout(Duration::from_secs(5), t)
            .await
            .expect("arrêt trop lent")
            .unwrap();

        // 5. Relève : nouveau message détecté après « Vérifier maintenant ».
        let c = compte(ModeSurveillance::Releve);
        let (ctx, recus) = contexte();
        let t = tokio::spawn(surveiller(c, "INBOX".into(), ctx.clone()));
        assert!(
            attendre(
                &recus,
                |v| v.iter().any(|e| matches!(
                    e,
                    Evenement::Etat {
                        etat: Etat::Connecte,
                        ..
                    }
                )),
                15
            )
            .await
        );
        depot("n5.eml", "\"Dupont, Jean\" <jd@x.fr>");
        tokio::time::sleep(Duration::from_millis(300)).await;
        ctx.verifier.notify_waiters();
        assert!(
            attendre(&recus, |v| !courriers(v).is_empty(), 10).await,
            "relève : rien reçu"
        );
        assert_eq!(
            courriers(&recus.lock().unwrap())[0][0].nom.as_deref(),
            Some("Dupont, Jean")
        );
        ctx.annuler.cancel();
        let _ = tokio::time::timeout(Duration::from_secs(5), t).await;

        // 6. Mauvais mot de passe : erreur d'identification, pas de rafale.
        let c = compte(ModeSurveillance::Push);
        crate::secrets::ecrire(&c.id, crate::secrets::Genre::MotDePasse, "faux").unwrap();
        let (ctx, recus) = contexte();
        let t = tokio::spawn(surveiller(c, "INBOX".into(), ctx.clone()));
        assert!(
            attendre(
                &recus,
                |v| v.iter().any(|e| matches!(
                    e,
                    Evenement::Etat {
                        etat: Etat::Erreur { auth: true, .. },
                        ..
                    }
                )),
                20
            )
            .await
        );
        tokio::time::sleep(Duration::from_secs(2)).await;
        let tentatives = recus
            .lock()
            .unwrap()
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Evenement::Etat {
                        etat: Etat::Connexion,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(
            tentatives, 1,
            "pas de nouvelle tentative immédiate après un refus"
        );
        ctx.annuler.cancel();
        let _ = tokio::time::timeout(Duration::from_secs(5), t).await;

        // 7. Certificat non reconnu : refus.
        let c = Compte {
            hote: "127.0.0.1".into(),
            ..compte(ModeSurveillance::Push)
        };
        let (ctx, _r) = contexte();
        let e = tester(&c, &ctx).await.unwrap_err();
        println!("certificat refusé comme attendu : {e:#}");

        // 8. Test ponctuel.
        let c = compte(ModeSurveillance::Push);
        let (ctx, _r) = contexte();
        println!("{}", tester(&c, &ctx).await.unwrap());
    }
}
