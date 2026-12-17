//! Lance et arrête la surveillance de tous les comptes (une tâche par compte et par dossier).

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

use crate::config::{Config, Protocole};
use crate::expediteur::Expediteur;
use crate::net::Proxy;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Etat {
    Connexion,
    Connecte,
    Erreur { message: String, auth: bool },
}

#[derive(Clone, Debug)]
pub enum Evenement {
    Courrier {
        compte_id: String,
        expediteurs: Vec<Expediteur>,
    },
    /// Messages signalés qui ont été lus (ou supprimés, déplacés) depuis un autre logiciel.
    Lus {
        compte_id: String,
        cles: Vec<String>,
    },
    /// `cle` = identifiant du compte + dossier surveillé.
    Etat {
        cle: String,
        compte_id: String,
        etat: Etat,
    },
}

pub type Emetteur = Arc<dyn Fn(Evenement) + Send + Sync>;

/// Erreur d'identification : on espace fortement les nouvelles tentatives
/// pour ne jamais faire verrouiller le compte par le fournisseur.
#[derive(Debug)]
pub struct ErreurAuth(pub String);

impl std::fmt::Display for ErreurAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ErreurAuth {}

pub fn est_erreur_auth(e: &anyhow::Error) -> bool {
    e.downcast_ref::<ErreurAuth>().is_some()
}

#[derive(Clone)]
pub struct Contexte {
    pub emetteur: Emetteur,
    pub annuler: CancellationToken,
    pub verifier: Arc<Notify>,
    pub proxy: Proxy,
    pub general: crate::config::General,
}

impl Contexte {
    pub fn emettre(&self, e: Evenement) {
        if !self.annuler.is_cancelled() {
            (self.emetteur)(e);
        }
    }

    pub fn etat(&self, cle: &str, compte_id: &str, etat: Etat) {
        self.emettre(Evenement::Etat {
            cle: cle.into(),
            compte_id: compte_id.into(),
            etat,
        });
    }

    /// Attend `duree`, ou moins si une vérification est demandée.
    /// Renvoie `false` si la surveillance est arrêtée.
    pub async fn patienter(&self, duree: Duration) -> bool {
        tokio::select! {
            _ = self.annuler.cancelled() => false,
            _ = self.verifier.notified() => true,
            _ = tokio::time::sleep(duree) => true,
        }
    }
}

/// Délai avant nouvelle tentative après une erreur.
pub fn delai_reprise(echecs: u32, auth: bool) -> Duration {
    if auth {
        // 15 min, puis 30 min, puis 1 h : jamais de rafale de mots de passe faux.
        return Duration::from_secs(match echecs {
            0 | 1 => 15 * 60,
            2 => 30 * 60,
            _ => 60 * 60,
        });
    }
    let s = 5u64.saturating_mul(1u64 << echecs.min(6)).min(300);
    Duration::from_secs(s)
}

/// Boucle de surveillance résistante : relance la session après chaque erreur.
pub async fn boucle<F, Fut>(cle: String, compte_id: String, ctx: Contexte, mut session: F)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<()>>,
{
    let mut echecs: u32 = 0;
    loop {
        if ctx.annuler.is_cancelled() {
            return;
        }
        ctx.etat(&cle, &compte_id, Etat::Connexion);
        let debut = std::time::Instant::now();
        let r = tokio::select! {
            _ = ctx.annuler.cancelled() => return,
            r = session() => r,
        };
        match r {
            Ok(()) => return,
            Err(e) => {
                let auth = est_erreur_auth(&e);
                // Une session restée active plus de 2 min remet le compteur à zéro.
                if debut.elapsed() > Duration::from_secs(120) {
                    echecs = 0;
                }
                echecs = echecs.saturating_add(1);
                let message = format!("{e:#}");
                crate::journal::erreur(&format!("{cle} : {message}"));
                ctx.etat(&cle, &compte_id, Etat::Erreur { message, auth });
                if !ctx.patienter(delai_reprise(echecs, auth)).await {
                    return;
                }
            }
        }
    }
}

/// Surveillance de l'ensemble des comptes actifs.
pub struct Superviseur {
    rt: tokio::runtime::Runtime,
    annuler: CancellationToken,
    verifier: Arc<Notify>,
}

impl Superviseur {
    pub fn nouveau() -> std::io::Result<Self> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("veille")
            .enable_all()
            .build()?;
        Ok(Superviseur {
            rt,
            annuler: CancellationToken::new(),
            verifier: Arc::new(Notify::new()),
        })
    }

    /// (Re)démarre la surveillance avec cette configuration.
    pub fn demarrer(&mut self, cfg: &Config, emetteur: Emetteur) {
        self.arreter();
        self.annuler = CancellationToken::new();
        let proxy = crate::net::resoudre_proxy(&cfg.general);
        let ctx = Contexte {
            emetteur,
            annuler: self.annuler.clone(),
            verifier: self.verifier.clone(),
            proxy,
            general: cfg.general.clone(),
        };
        let mut n = 0;
        for c in cfg
            .comptes
            .iter()
            .filter(|c| c.actif && c.valider().is_empty())
        {
            match c.protocole {
                Protocole::Imap => {
                    for d in c.dossiers_effectifs() {
                        let (c2, ctx2) = (c.clone(), ctx.clone());
                        self.rt
                            .spawn(async move { crate::imap::surveiller(c2, d, ctx2).await });
                        n += 1;
                    }
                }
                Protocole::Ews => {
                    let (c2, ctx2) = (c.clone(), ctx.clone());
                    self.rt
                        .spawn(async move { crate::ews::surveiller(c2, ctx2).await });
                    n += 1;
                }
            }
        }
        crate::journal::info(&format!("surveillance démarrée : {n} connexion(s)"));
    }

    pub fn arreter(&mut self) {
        self.annuler.cancel();
    }

    pub fn verifier_maintenant(&self) {
        self.verifier.notify_waiters();
    }
}

impl Drop for Superviseur {
    fn drop(&mut self) {
        self.annuler.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delais() {
        assert_eq!(delai_reprise(1, false), Duration::from_secs(10));
        assert_eq!(delai_reprise(0, false), Duration::from_secs(5));
        assert_eq!(delai_reprise(20, false), Duration::from_secs(300));
        assert_eq!(delai_reprise(1, true), Duration::from_secs(900));
        assert_eq!(delai_reprise(9, true), Duration::from_secs(3600));
    }
}
