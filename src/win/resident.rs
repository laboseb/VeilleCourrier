//! Le résident : icône de la zone de notification, réception des événements,
//! décisions d'affichage (silence, filtres) et menu.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{Local, Timelike};
use windows::Win32::Foundation::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, w};

use super::alerte::{
    self, Contenu, WM_APP_ALERTE_CLIC, WM_APP_ALERTE_DEPLACEE, WM_APP_ALERTE_FERMEE,
};
use super::icone::{self, Pastille};
use super::systeme::{self, *};
use super::voix;
use crate::charte;
use crate::config::{Config, StyleAlerte, Theme};
use crate::expediteur::{self, Expediteur};
use crate::lang::{self, tr, trs};
use crate::superviseur::{Etat, Evenement, Superviseur};
use crate::tableau::{self, Historique, Ligne, Tableau};

const ID_HISTORIQUE: usize = 1;
const ID_VERIFIER: usize = 2;
const ID_VOIX: usize = 3;
const ID_PAUSE_HEURE: usize = 10;
const ID_PAUSE_DEMAIN: usize = 11;
const ID_REPRENDRE: usize = 12;
const ID_REGLAGES: usize = 20;
const ID_AIDE: usize = 21;
const ID_MAJ: usize = 22;
const ID_QUITTER: usize = 99;

const MINUTEUR_REPRISE: usize = 2;
const MINUTEUR_PAUSE: usize = 3;
const MINUTEUR_OCCUPE: usize = 4;
const MINUTEUR_APERCU: usize = 5;
const MINUTEUR_MAJ: usize = 6;
/// Mise à jour prête mais réglages ouverts : nouvel essai régulier.
const MINUTEUR_MAJ_REPORT: usize = 7;
/// Première recherche de mise à jour après le démarrage, puis intervalle.
const MAJ_PREMIERE_MS: u32 = 2 * 60 * 1000;
const MAJ_INTERVALLE_MS: u32 = 6 * 60 * 60 * 1000;
const UID_ICONE: u32 = 1;

struct Resident {
    hwnd: HWND,
    cfg: Config,
    superviseur: Superviseur,
    tx: Arc<Mutex<Sender<Evenement>>>,
    rx: Receiver<Evenement>,
    tableau: Tableau,
    affiche: Vec<Ligne>,
    historique_affiche: bool,
    historique: Historique,
    etats: HashMap<String, Etat>,
    echecs: HashMap<String, u32>,
    alerte_erreur: HashMap<String, Instant>,
    pause_jusqua: Option<chrono::DateTime<Local>>,
    pastille: Pastille,
    icone: HICON,
    msg_barre: u32,
}

thread_local! {
    static RESIDENT: RefCell<Option<Resident>> = const { RefCell::new(None) };
}

fn avec<R>(f: impl FnOnce(&mut Resident) -> R) -> Option<R> {
    RESIDENT.with(|r| r.try_borrow_mut().ok().and_then(|mut r| r.as_mut().map(f)))
}

fn palette(cfg: &Config) -> charte::Palette {
    match cfg.affichage.theme {
        Theme::Nuit => charte::PALETTE_NUIT,
        Theme::Clair => charte::PALETTE_IVOIRE,
        Theme::Auto => {
            if systeme::windows_sombre() {
                charte::PALETTE_NUIT
            } else {
                charte::PALETTE_IVOIRE
            }
        }
    }
}

/// Contenu d'alerte selon une configuration (réelle ou d'aperçu).
fn contenu_pour(
    cfg: &Config,
    lignes: Vec<Ligne>,
    historique: bool,
    epingler: bool,
    ouvrir: bool,
    marques: Vec<[u8; 3]>,
) -> Contenu {
    let a = &cfg.affichage;
    Contenu {
        lignes,
        palette: palette(cfg),
        lettre: a.lettre_dans_point,
        duree_s: a.duree_s,
        historique,
        epingler,
        coin: a.coin,
        ecran: a.ecran,
        opacite: a.opacite,
        style: a.style,
        position: a.flottante_x.zip(a.flottante_y),
        cote: a.lateral_cote,
        position_v: a.lateral_position,
        delai_ms: a.lateral_delai_ms,
        marques,
        ouvrir,
        zoom: a.zoom,
        masquees: 0,
    }
}

/// Montre le liseré (style latéral) ou cache tout (autres styles), après démarrage ou rechargement.
fn installer_style_alerte() {
    let c = avec(|r| {
        if r.lateral() {
            Some(r.contenu_lateral(false, false))
        } else {
            None
        }
    })
    .flatten();
    match c {
        Some(c) => alerte::afficher(c),
        None => alerte::cacher_tout(),
    }
}

/// Le volet latéral se repliera au prochain affichage (ouvrir = false et non déplié).
fn alerte_repli_requis() {
    alerte::masquer();
}

fn heure() -> String {
    Local::now().format("%H:%M").to_string()
}

impl Resident {
    fn emetteur(&self) -> crate::superviseur::Emetteur {
        let tx = self.tx.clone();
        let h = self.hwnd.0 as isize;
        Arc::new(move |e: Evenement| {
            if let Ok(t) = tx.lock() {
                let _ = t.send(e);
            }
            // SAFETY : message privé posté à la fenêtre du résident (qui vit jusqu'à la fin du processus).
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(h as *mut _)),
                    WM_APP_EVENEMENT,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        })
    }

    fn demarrer_surveillance(&mut self) {
        self.etats.clear();
        self.echecs.clear();
        let em = self.emetteur();
        self.superviseur.demarrer(&self.cfg, em);
    }

    fn en_pause(&self) -> bool {
        self.pause_jusqua.is_some_and(|p| Local::now() < p)
    }

    fn silencieux(&self) -> bool {
        if self.en_pause() {
            return true;
        }
        let s = &self.cfg.silence;
        if s.plage_active
            && let (Some(d), Some(f)) = (tableau::minutes(&s.debut), tableau::minutes(&s.fin))
        {
            let n = Local::now();
            if tableau::dans_plage(n.hour() * 60 + n.minute(), d, f) {
                return true;
            }
        }
        s.plein_ecran && systeme::utilisateur_occupe()
    }

    fn lateral(&self) -> bool {
        self.cfg.affichage.style == StyleAlerte::Laterale
    }

    fn contenu(&self, lignes: Vec<Ligne>, historique: bool) -> Contenu {
        contenu_pour(&self.cfg, lignes, historique, historique, false, Vec::new())
    }

    /// Volet latéral : nouveautés s'il y en a, sinon derniers messages ; marques = comptes ayant du nouveau.
    fn contenu_lateral(&mut self, ouvrir: bool, forcer_historique: bool) -> Contenu {
        let a = &self.cfg.affichage;
        let marques: Vec<[u8; 3]> = self.tableau.lignes.iter().map(|l| l.couleur).collect();
        let (lignes, historique) = if self.tableau.est_vide() || forcer_historique {
            (
                self.historique
                    .vers_tableau(
                        &self.cfg.comptes,
                        a.mode_expediteur,
                        a.max_lignes as usize,
                        a.precedents as usize,
                    )
                    .lignes,
                true,
            )
        } else {
            (self.tableau.lignes.clone(), false)
        };
        self.affiche = lignes.clone();
        self.historique_affiche = historique;
        contenu_pour(&self.cfg, lignes, historique, false, ouvrir, marques)
    }

    fn courrier(&mut self, compte_id: &str, expediteurs: Vec<Expediteur>) -> Option<Contenu> {
        let c = self.cfg.compte(compte_id)?.clone();
        if !c.actif {
            return None;
        }
        let total = expediteurs.len();
        let retenus = expediteur::filtrer(expediteurs, &c.ignores, &c.vip, c.vip_seulement);
        crate::journal::info(&format!(
            "{} : {total} nouveau(x) message(s), {} signalé(s)",
            c.nom,
            retenus.len()
        ));
        if retenus.is_empty() {
            return None;
        }
        let h = heure();
        for e in &retenus {
            self.historique.ajouter(&c.id, e, &h);
        }
        self.pastille = Pastille::Couleur(c.rgb());
        let a = &self.cfg.affichage;
        if self.silencieux() {
            // Volet latéral : la marque discrète du liseré est mise à jour, sans son ni ouverture.
            if self.lateral() {
                self.tableau.ajouter_courrier(
                    &c,
                    &retenus,
                    a.mode_expediteur,
                    &h,
                    a.max_lignes as usize,
                    a.precedents as usize,
                );
                return Some(self.contenu_lateral(false, false));
            }
            return None;
        }
        self.tableau.ajouter_courrier(
            &c,
            &retenus,
            a.mode_expediteur,
            &h,
            a.max_lignes as usize,
            a.precedents as usize,
        );
        let son = &self.cfg.son;
        voix::annoncer(voix::Annonce {
            texte: tableau::phrase_annonce(c.nom_pour_annonce(), retenus.len()),
            langue: self.cfg.langue,
            volume: son.volume,
            carillon: son.carillon,
            voix: son.annonce_vocale && c.annonce,
        });
        if self.lateral() {
            let auto = self.cfg.affichage.lateral_ouverture_auto;
            return Some(self.contenu_lateral(auto, false));
        }
        self.historique_affiche = false;
        self.affiche = self.tableau.lignes.clone();
        Some(self.contenu(self.affiche.clone(), false))
    }

    /// Messages lus (ou supprimés) depuis le logiciel de messagerie (webmail, logiciel
    /// installé, téléphone) : ils disparaissent de l'alerte, du volet, de l'historique
    /// et de l'icône.
    fn lus(&mut self, compte_id: &str, cles: &[String]) -> Option<Contenu> {
        let a = &self.cfg.affichage;
        let (mode, precedents, max) = (
            a.mode_expediteur,
            a.precedents as usize,
            a.max_lignes as usize,
        );
        let dans_historique = self.historique.retirer(compte_id, cles);
        let dans_tableau = self.tableau.retirer_lus(compte_id, cles, mode, precedents);
        if !dans_historique && !dans_tableau {
            return None;
        }
        crate::journal::info(&format!(
            "{} message(s) lu(s) ailleurs : alerte mise à jour",
            cles.len()
        ));
        if !self.tableau.a_du_courrier() {
            self.pastille = Pastille::Aucune;
        }
        if self.lateral() {
            // Marque du liseré et contenu du volet mis à jour ; un volet ouvert reste ouvert.
            return Some(self.contenu_lateral(false, false));
        }
        if !alerte::visible() {
            return None;
        }
        if self.historique_affiche {
            // Derniers messages affichés : on les recalcule sans les messages lus.
            let t = self
                .historique
                .vers_tableau(&self.cfg.comptes, mode, max, precedents);
            self.affiche = t.lignes.clone();
            return Some(self.contenu(t.lignes, true));
        }
        // Liste vide : la fenêtre d'alerte se ferme.
        self.affiche = self.tableau.lignes.clone();
        Some(self.contenu(self.affiche.clone(), false))
    }

    fn etat(&mut self, cle: String, compte_id: String, etat: Etat) -> Option<Contenu> {
        let mut afficher = None;
        match &etat {
            Etat::Connecte => {
                self.echecs.insert(cle.clone(), 0);
                let avant = self.tableau.lignes.len();
                self.tableau
                    .lignes
                    .retain(|l| !(l.compte_id == compte_id && l.erreur));
                if self.tableau.lignes.len() != avant && self.lateral() {
                    afficher = Some(self.contenu_lateral(false, false));
                } else if self.tableau.lignes.len() != avant
                    && !self.historique_affiche
                    && alerte::visible()
                {
                    self.affiche = self.tableau.lignes.clone();
                    afficher = Some(self.contenu(self.affiche.clone(), false));
                }
            }
            Etat::Erreur { auth, .. } => {
                let n = self.echecs.entry(cle.clone()).or_insert(0);
                *n += 1;
                let deja = self
                    .alerte_erreur
                    .get(&compte_id)
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(3600));
                if (*auth || *n >= 3)
                    && self.cfg.affichage.signaler_erreurs
                    && !deja
                    && !self.silencieux()
                    && let Some(c) = self.cfg.compte(&compte_id).cloned()
                {
                    self.alerte_erreur.insert(compte_id.clone(), Instant::now());
                    let a = &self.cfg.affichage;
                    self.tableau.ajouter_erreur(
                        &c,
                        tableau::texte_erreur(*auth),
                        &heure(),
                        a.max_lignes as usize,
                    );
                    if self.lateral() {
                        afficher = Some(self.contenu_lateral(false, false));
                    } else {
                        self.historique_affiche = false;
                        self.affiche = self.tableau.lignes.clone();
                        afficher = Some(self.contenu(self.affiche.clone(), false));
                    }
                }
            }
            Etat::Connexion => {}
        }
        self.etats.insert(cle, etat);
        afficher
    }

    fn infobulle(&self) -> String {
        let total = self.etats.len();
        let ok = self
            .etats
            .values()
            .filter(|e| **e == Etat::Connecte)
            .count();
        let erreurs = self
            .etats
            .values()
            .filter(|e| matches!(e, Etat::Erreur { .. }))
            .count();
        let mut t = format!("VeilleCourrier {}", crate::config::VERSION);
        if self.cfg.comptes.is_empty() {
            t.push_str(tr(
                "\nAucun compte : ouvrez les réglages",
                "\nNo account: open the settings",
            ));
        } else {
            t.push_str(&trs(
                format!("\n{ok}/{total} connexion(s) active(s)"),
                format!("\n{ok}/{total} connection(s) active"),
            ));
            if erreurs > 0 {
                t.push_str(&trs(
                    format!(", {erreurs} en erreur"),
                    format!(", {erreurs} failing"),
                ));
            }
        }
        if let Some(p) = self.pause_jusqua.filter(|_| self.en_pause()) {
            t.push_str(&trs(
                format!("\nEn pause jusqu'à {}", p.format("%H:%M")),
                format!("\nPaused until {}", p.format("%H:%M")),
            ));
        }
        t
    }
}

// ---------------------------------------------------------------------------
// Icône
// ---------------------------------------------------------------------------

fn taille_icone() -> i32 {
    // SAFETY : métriques système.
    unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()).max(16) }
}

fn donnees_icone(hwnd: HWND, icone: HICON, info: &str) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: UID_ICONE,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_APP_ICONE,
        hIcon: icone,
        ..Default::default()
    };
    for (i, c) in info.encode_utf16().take(127).enumerate() {
        nid.szTip[i] = c;
    }
    nid
}

/// Redessine l'icône et son infobulle.
fn maj_icone(ajout: bool) {
    let Some((hwnd, pastille, pause, info, ancienne)) = avec(|r| {
        // Sans nouveau message, un compte en erreur se voit sur l'icône (rond rouge).
        let erreur = r.etats.values().any(|e| matches!(e, Etat::Erreur { .. }));
        let p = if r.pastille == Pastille::Aucune && erreur {
            Pastille::Erreur
        } else {
            r.pastille
        };
        (r.hwnd, p, r.en_pause(), r.infobulle(), r.icone)
    }) else {
        return;
    };
    let nouvelle = icone::creer(taille_icone(), pastille, pause).unwrap_or(ancienne);
    let nid = donnees_icone(hwnd, nouvelle, &info);
    // SAFETY : structure valide ; ancienne icône détruite après remplacement.
    unsafe {
        let ok = Shell_NotifyIconW(if ajout { NIM_ADD } else { NIM_MODIFY }, &nid).as_bool();
        if !ok && !ajout {
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);
        }
        if nouvelle != ancienne {
            avec(|r| r.icone = nouvelle);
            if !ancienne.is_invalid() {
                let _ = DestroyIcon(ancienne);
            }
        }
    }
}

fn retirer_icone(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: UID_ICONE,
        ..Default::default()
    };
    // SAFETY : structure valide.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

// ---------------------------------------------------------------------------
// Menu
// ---------------------------------------------------------------------------

fn menu(hwnd: HWND) {
    let Some((voix, pause, n_hist, hist)) = avec(|r| {
        (
            r.cfg.son.annonce_vocale,
            r.en_pause(),
            r.historique.len(),
            !r.historique.is_empty(),
        )
    }) else {
        return;
    };
    // SAFETY : menu créé, affiché de façon modale puis détruit ; aucun emprunt pendant TrackPopupMenu.
    let choix = unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let Ok(sous) = CreatePopupMenu() else { return };
        let ajouter = |m: HMENU, id: usize, t: &str, coche: bool, actif: bool| {
            let mut f = MF_STRING;
            if coche {
                f |= MF_CHECKED;
            }
            if !actif {
                f |= MF_GRAYED;
            }
            let _ = AppendMenuW(m, f, id, &HSTRING::from(t));
        };
        ajouter(
            m,
            ID_HISTORIQUE,
            &trs(
                format!("Afficher les dernières alertes ({n_hist})"),
                format!("Show latest alerts ({n_hist})"),
            ),
            false,
            hist,
        );
        ajouter(
            m,
            ID_VERIFIER,
            tr("Vérifier maintenant", "Check now"),
            false,
            true,
        );
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        ajouter(
            m,
            ID_VOIX,
            tr("Annonce vocale", "Voice announcement"),
            voix,
            true,
        );
        ajouter(
            sous,
            ID_PAUSE_HEURE,
            tr("Pendant 1 heure", "For 1 hour"),
            false,
            true,
        );
        ajouter(
            sous,
            ID_PAUSE_DEMAIN,
            tr("Jusqu'à demain 7 h", "Until 7 am tomorrow"),
            false,
            true,
        );
        ajouter(
            sous,
            ID_REPRENDRE,
            tr("Reprendre maintenant", "Resume now"),
            false,
            pause,
        );
        let _ = AppendMenuW(
            m,
            MF_POPUP | if pause { MF_CHECKED } else { MF_STRING },
            sous.0 as usize,
            &HSTRING::from(tr("Pause", "Pause")),
        );
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        ajouter(m, ID_REGLAGES, tr("Réglages…", "Settings…"), false, true);
        ajouter(m, ID_AIDE, tr("Aide", "Help"), false, true);
        ajouter(
            m,
            ID_MAJ,
            tr("Rechercher une mise à jour", "Check for updates"),
            false,
            true,
        );
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        ajouter(
            m,
            ID_QUITTER,
            tr("Quitter VeilleCourrier", "Quit VeilleCourrier"),
            false,
            true,
        );
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let r = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_RIGHTALIGN,
            pt.x,
            pt.y,
            None,
            hwnd,
            None,
        );
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        r.0 as usize
    };
    commande(hwnd, choix);
}

fn commande(hwnd: HWND, id: usize) {
    match id {
        ID_HISTORIQUE => afficher_historique(),
        ID_VERIFIER => {
            avec(|r| r.superviseur.verifier_maintenant());
        }
        ID_VOIX => {
            avec(|r| {
                // On relit la configuration pour ne pas écraser un enregistrement des réglages.
                let mut cfg = Config::charger().config;
                cfg.son.annonce_vocale = !r.cfg.son.annonce_vocale;
                r.cfg.son.annonce_vocale = cfg.son.annonce_vocale;
                if let Err(e) = cfg.enregistrer() {
                    crate::journal::erreur(&format!("enregistrement de la configuration : {e}"));
                }
            });
        }
        ID_PAUSE_HEURE | ID_PAUSE_DEMAIN => {
            let fin = if id == ID_PAUSE_HEURE {
                Local::now() + chrono::Duration::hours(1)
            } else {
                let demain = Local::now().date_naive() + chrono::Duration::days(1);
                demain
                    .and_hms_opt(7, 0, 0)
                    .and_then(|d| d.and_local_timezone(Local).earliest())
                    .unwrap_or_else(|| Local::now() + chrono::Duration::hours(12))
            };
            avec(|r| r.pause_jusqua = Some(fin));
            alerte::masquer();
            // SAFETY : minuteur de contrôle de fin de pause.
            unsafe {
                SetTimer(Some(hwnd), MINUTEUR_PAUSE, 60_000, None);
            }
        }
        ID_REPRENDRE => {
            avec(|r| r.pause_jusqua = None);
        }
        ID_MAJ => rechercher_maj(true),
        ID_REGLAGES => systeme::lancer(&["--reglages"]),
        ID_AIDE => systeme::lancer(&["--reglages", "--aide"]),
        ID_QUITTER => {
            // SAFETY : fermeture de la fenêtre principale.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
        _ => {}
    }
    maj_icone(false);
}

fn afficher_historique() {
    let c = avec(|r| {
        r.pastille = Pastille::Aucune;
        if r.historique.is_empty() {
            return None;
        }
        if r.lateral() {
            return Some(r.contenu_lateral(true, true));
        }
        let a = &r.cfg.affichage;
        let t = r.historique.vers_tableau(
            &r.cfg.comptes,
            a.mode_expediteur,
            a.max_lignes as usize,
            a.precedents as usize,
        );
        r.historique_affiche = true;
        r.affiche = t.lignes.clone();
        Some(r.contenu(t.lignes, true))
    })
    .flatten();
    match c {
        Some(c) => alerte::afficher(c),
        None => systeme::message(
            "VeilleCourrier",
            tr(
                "Aucun message signalé depuis le démarrage.",
                "No message reported since start-up.",
            ),
            false,
        ),
    }
    maj_icone(false);
}

/// Aperçu demandé par les réglages : utilise les réglages en cours d'édition
/// (fichier apercu.toml écrit par la fenêtre des réglages), même non enregistrés.
fn apercu(hwnd: HWND) {
    let chemin = crate::config::dossier_config().join("apercu.toml");
    let cfg = std::fs::read_to_string(&chemin)
        .ok()
        .and_then(|t| Config::depuis_toml(&t).ok())
        .unwrap_or_else(|| Config::charger().config);
    let _ = std::fs::remove_file(&chemin);
    lang::definir(cfg.langue);
    let mode = cfg.affichage.mode_expediteur;
    let exemples = [
        "Jean Dupont <jean.dupont@exemple.fr>",
        "=?UTF-8?Q?Secr=C3=A9tariat_Martin?= <secretariat@exemple.fr>",
        "n.martin@exemple.fr",
        "Claire Petit <claire.petit@exemple.fr>",
        "Mairie <accueil@mairie-exemple.fr>",
    ];
    let mut t = Tableau::default();
    let mut comptes = cfg.comptes.clone();
    if comptes.is_empty() {
        for f in ["gmail", "exchange", "infomaniak"] {
            comptes.push(crate::config::fournisseur(f).nouveau_compte());
        }
    }
    for (i, c) in comptes.iter().take(3).enumerate() {
        // Premier compte : plusieurs messages, pour montrer les précédents en petit.
        let n = if i == 0 { exemples.len() } else { 1 };
        let liste: Vec<Expediteur> = (0..n)
            .map(|k| {
                let mut e = expediteur::depuis_valeur(exemples[(i + k) % exemples.len()]);
                e.heure = (Local::now() - chrono::Duration::minutes(((n - 1 - k) * 7) as i64))
                    .format("%H:%M")
                    .to_string();
                e
            })
            .collect();
        t.ajouter_courrier(
            c,
            &liste,
            mode,
            &heure(),
            cfg.affichage.max_lignes as usize,
            cfg.affichage.precedents as usize,
        );
    }
    if let Some(c) = comptes.get(3) {
        t.ajouter_erreur(
            c,
            tableau::texte_erreur(false),
            &heure(),
            cfg.affichage.max_lignes as usize,
        );
    }
    let marques = t.lignes.iter().map(|l| l.couleur).collect();
    avec(|r| {
        r.historique_affiche = true;
        r.affiche = t.lignes.clone();
    });
    alerte::afficher(contenu_pour(&cfg, t.lignes, false, false, true, marques));
    // Après l'aperçu, on revient au style réellement enregistré.
    // SAFETY : minuteur sur la fenêtre du résident.
    unsafe {
        SetTimer(
            Some(hwnd),
            MINUTEUR_APERCU,
            (cfg.affichage.duree_s.max(3) + 3) * 1000,
            None,
        );
    }
}

/// Recherche de mise à jour (automatique ou demandée par l'utilisateur).
fn rechercher_maj(manuel: bool) {
    let Some((hwnd, general)) = avec(|r| (r.hwnd, r.cfg.general.clone())) else {
        return;
    };
    if !manuel && !general.maj_verifier {
        return;
    }
    super::maj::rechercher_en_fond(hwnd, general, manuel);
}

fn recharger() {
    avec(|r| {
        let ch = Config::charger();
        r.cfg = ch.config;
        lang::definir(r.cfg.langue);
        crate::journal::activer(r.cfg.general.journal);
        systeme::demarrage_auto(r.cfg.general.demarrage_windows);
        r.tableau.vider();
        r.affiche.clear();
        r.demarrer_surveillance();
        crate::journal::info("configuration rechargée");
    });
    alerte::cacher_tout();
    installer_style_alerte();
    maj_icone(false);
}

fn traiter_evenements() {
    loop {
        let suivant = avec(|r| r.rx.try_recv().ok()).flatten();
        let Some(ev) = suivant else { break };
        let a_afficher = avec(|r| match ev {
            Evenement::Courrier {
                compte_id,
                expediteurs,
            } => r.courrier(&compte_id, expediteurs),
            Evenement::Etat {
                cle,
                compte_id,
                etat,
            } => r.etat(cle, compte_id, etat),
            Evenement::Lus { compte_id, cles } => r.lus(&compte_id, &cles),
        })
        .flatten();
        if let Some(c) = a_afficher {
            alerte::afficher(c);
        }
    }
    maj_icone(false);
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY : procédure de fenêtre ; l'état n'est jamais emprunté pendant un appel
    // système qui pourrait renvoyer un message à cette fenêtre.
    unsafe {
        let barre = avec(|r| r.msg_barre).unwrap_or(u32::MAX);
        if msg == barre && barre != 0 {
            maj_icone(true);
            return LRESULT(0);
        }
        match msg {
            WM_APP_EVENEMENT => {
                traiter_evenements();
                return LRESULT(0);
            }
            WM_APP_ICONE => {
                match (lp.0 & 0xFFFF) as u32 {
                    WM_LBUTTONUP => afficher_historique(),
                    WM_RBUTTONUP | WM_CONTEXTMENU => menu(hwnd),
                    _ => {}
                }
                return LRESULT(0);
            }
            WM_APP_RECHARGER => {
                recharger();
                return LRESULT(0);
            }
            WM_APP_APERCU => {
                apercu(hwnd);
                return LRESULT(0);
            }
            WM_APP_HISTORIQUE => {
                afficher_historique();
                return LRESULT(0);
            }
            WM_APP_MAJ_RECHERCHER => {
                rechercher_maj(true);
                return LRESULT(0);
            }
            WM_APP_MAJ_PRETE => {
                match super::maj::installer_depuis_resident() {
                    super::maj::Installation::Lancee => {
                        // Le programme d'installation remplace l'exécutable puis relance VeilleCourrier.
                        crate::journal::info("arrêt pour mise à jour");
                        let _ = DestroyWindow(hwnd);
                    }
                    super::maj::Installation::Reportee => {
                        SetTimer(Some(hwnd), MINUTEUR_MAJ_REPORT, 5000, None);
                    }
                    super::maj::Installation::Aucune => {}
                }
                return LRESULT(0);
            }
            WM_APP_ALERTE_CLIC => {
                let i = wp.0;
                let suite = avec(|r| {
                    let ligne = r.affiche.get(i).cloned()?;
                    let ouvrir = r
                        .cfg
                        .compte(&ligne.compte_id)
                        .map(|c| c.ouvrir.clone())
                        .unwrap_or_default();
                    r.tableau.retirer_compte(&ligne.compte_id);
                    r.pastille = Pastille::Aucune;
                    if r.lateral() {
                        // On part lire son courrier : le volet se replie, la marque du compte disparaît.
                        alerte_repli_requis();
                        return Some((ouvrir, Some(r.contenu_lateral(false, false))));
                    }
                    r.affiche.remove(i);
                    let reste = (!r.affiche.is_empty())
                        .then(|| r.contenu(r.affiche.clone(), r.historique_affiche));
                    Some((ouvrir, reste))
                })
                .flatten();
                if let Some((ouvrir, reste)) = suite {
                    systeme::ouvrir(&ouvrir);
                    match reste {
                        Some(c) => alerte::afficher(c),
                        None => alerte::masquer(),
                    }
                }
                maj_icone(false);
                return LRESULT(0);
            }
            WM_APP_ALERTE_FERMEE => {
                let lisere = avec(|r| {
                    if r.lateral() {
                        // Volet consulté (wParam = 1) : les nouveautés sont vues, le liseré se vide.
                        if wp.0 == 1 {
                            r.tableau.vider();
                            r.pastille = Pastille::Aucune;
                            return Some(r.contenu_lateral(false, false));
                        }
                        return None;
                    }
                    r.tableau.vider();
                    r.affiche.clear();
                    r.historique_affiche = false;
                    if wp.0 == 1 {
                        r.pastille = Pastille::Aucune;
                    }
                    None
                })
                .flatten();
                if let Some(c) = lisere {
                    alerte::afficher(c);
                }
                maj_icone(false);
                return LRESULT(0);
            }
            WM_APP_ALERTE_DEPLACEE => {
                // Fenêtre flottante déplacée : on mémorise sa position.
                let (x, y) = (wp.0 as isize as i32, lp.0 as i32);
                avec(|r| {
                    r.cfg.affichage.flottante_x = Some(x);
                    r.cfg.affichage.flottante_y = Some(y);
                    let mut cfg = Config::charger().config;
                    cfg.affichage.flottante_x = Some(x);
                    cfg.affichage.flottante_y = Some(y);
                    if let Err(e) = cfg.enregistrer() {
                        crate::journal::erreur(&format!("position de la fenêtre flottante : {e}"));
                    }
                });
                return LRESULT(0);
            }
            WM_TIMER => {
                if wp.0 == MINUTEUR_REPRISE {
                    let _ = KillTimer(Some(hwnd), MINUTEUR_REPRISE);
                    crate::journal::info("reprise après veille : reconnexion");
                    avec(|r| r.demarrer_surveillance());
                } else if wp.0 == MINUTEUR_APERCU {
                    let _ = KillTimer(Some(hwnd), MINUTEUR_APERCU);
                    let lang_reelle = avec(|r| r.cfg.langue);
                    if let Some(l) = lang_reelle {
                        lang::definir(l);
                    }
                    if !alerte::visible()
                        || avec(|r| r.lateral()).unwrap_or(false)
                        || avec(|r| r.historique_affiche).unwrap_or(false)
                    {
                        installer_style_alerte();
                    }
                } else if wp.0 == MINUTEUR_MAJ_REPORT {
                    let _ = KillTimer(Some(hwnd), MINUTEUR_MAJ_REPORT);
                    let _ = PostMessageW(Some(hwnd), WM_APP_MAJ_PRETE, WPARAM(0), LPARAM(0));
                } else if wp.0 == MINUTEUR_MAJ {
                    SetTimer(Some(hwnd), MINUTEUR_MAJ, MAJ_INTERVALLE_MS, None);
                    rechercher_maj(false);
                } else if wp.0 == MINUTEUR_OCCUPE {
                    let occupe = avec(|r| r.lateral() && r.cfg.silence.plein_ecran)
                        .unwrap_or(false)
                        && systeme::utilisateur_occupe();
                    alerte::suspendre(occupe);
                } else if wp.0 == MINUTEUR_PAUSE && !avec(|r| r.en_pause()).unwrap_or(false) {
                    let _ = KillTimer(Some(hwnd), MINUTEUR_PAUSE);
                    avec(|r| r.pause_jusqua = None);
                    maj_icone(false);
                }
                return LRESULT(0);
            }
            WM_POWERBROADCAST => {
                if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC || wp.0 as u32 == PBT_APMRESUMESUSPEND {
                    // Le réseau met quelques secondes à revenir.
                    SetTimer(Some(hwnd), MINUTEUR_REPRISE, 15_000, None);
                }
                return LRESULT(1);
            }
            WM_QUERYENDSESSION => return LRESULT(1),
            WM_ENDSESSION | WM_DESTROY => {
                retirer_icone(hwnd);
                alerte::masquer();
                avec(|r| r.superviseur.arreter());
                crate::journal::info("arrêt");
                if msg == WM_DESTROY {
                    PostQuitMessage(0);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

/// Lance le résident (boucle de messages jusqu'à « Quitter »).
pub fn executer() {
    let Some(verrou) = systeme::instance_unique(super::maj::VERROU_RESIDENT) else {
        // Déjà lancé : on montre les dernières alertes de l'instance existante.
        systeme::poster_resident(WM_APP_HISTORIQUE);
        return;
    };
    super::maj::retenir_verrou(verrou);
    let ch = Config::charger();
    let cfg = ch.config;
    lang::definir(cfg.langue);
    crate::journal::activer(cfg.general.journal);
    crate::journal::info(&format!(
        "démarrage de VeilleCourrier {}",
        crate::config::VERSION
    ));
    if let Some(a) = ch.avertissement {
        crate::journal::erreur(&a);
        systeme::message("VeilleCourrier", &a, true);
    }
    systeme::demarrage_auto(cfg.general.demarrage_windows);
    let premier_lancement = cfg.comptes.is_empty();

    let superviseur = match Superviseur::nouveau() {
        Ok(s) => s,
        Err(e) => {
            systeme::message("VeilleCourrier", &format!("{e}"), true);
            return;
        }
    };

    // SAFETY : création de la fenêtre cachée et boucle de messages du fil principal.
    unsafe {
        let Ok(module) = windows::Win32::System::LibraryLoader::GetModuleHandleW(None) else {
            return;
        };
        let instance = HINSTANCE(module.0);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: CLASSE_RESIDENT,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASSE_RESIDENT,
            w!("VeilleCourrier"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        ) else {
            systeme::message(
                "VeilleCourrier",
                tr(
                    "Impossible de créer la fenêtre principale.",
                    "Cannot create the main window.",
                ),
                true,
            );
            return;
        };
        if let Err(e) = alerte::creer(instance, hwnd) {
            crate::journal::erreur(&format!("fenêtre d'alerte : {e}"));
        }
        let (tx, rx) = channel();
        let msg_barre = RegisterWindowMessageW(w!("TaskbarCreated"));
        RESIDENT.with(|r| {
            *r.borrow_mut() = Some(Resident {
                hwnd,
                cfg,
                superviseur,
                tx: Arc::new(Mutex::new(tx)),
                rx,
                tableau: Tableau::default(),
                affiche: Vec::new(),
                historique_affiche: false,
                historique: Historique::default(),
                etats: HashMap::new(),
                echecs: HashMap::new(),
                alerte_erreur: HashMap::new(),
                pause_jusqua: None,
                pastille: Pastille::Aucune,
                icone: HICON::default(),
                msg_barre,
            })
        });
        maj_icone(true);
        avec(|r| r.demarrer_surveillance());
        installer_style_alerte();
        // Contrôle régulier du plein écran (masque le liseré du volet latéral).
        SetTimer(Some(hwnd), MINUTEUR_OCCUPE, 3000, None);
        // Recherche de mise à jour peu après le démarrage, puis toutes les 6 heures.
        SetTimer(Some(hwnd), MINUTEUR_MAJ, MAJ_PREMIERE_MS, None);
        if premier_lancement {
            systeme::lancer(&["--reglages"]);
        }

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        RESIDENT.with(|r| {
            if let Ok(mut r) = r.try_borrow_mut()
                && let Some(r) = r.take()
            {
                if !r.icone.is_invalid() {
                    let _ = DestroyIcon(r.icone);
                }
                drop(r);
            }
        });
    }
}
