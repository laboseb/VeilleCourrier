//! Mises à jour sous Windows : recherche en arrière-plan, proposition ou
//! installation automatique, lancement du programme d'installation.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::systeme;
use crate::lang::{tr, trs};
use crate::maj::{self, Publication, Recherche};

pub const VERROU_RESIDENT: &str = "Local\\VeilleCourrier.Resident";
const VERROU_REGLAGES: &str = "Local\\VeilleCourrier.Reglages";

/// Résultat d'une demande d'installation depuis le résident.
pub enum Installation {
    /// Programme d'installation lancé : le résident doit se fermer.
    Lancee,
    /// Fenêtre des réglages ouverte : installation reportée (modifications à enregistrer).
    Reportee,
    /// Rien à installer, ou échec (déjà signalé).
    Aucune,
}

/// L'utilisateur a été prévenu du report (une seule fois par mise à jour).
static PREVENU: AtomicBool = AtomicBool::new(false);

/// Recherche (ou téléchargement) en cours : une seule à la fois.
static EN_COURS: AtomicBool = AtomicBool::new(false);
/// Dernière version déjà proposée sans être acceptée (pas de nouvelle question avant la suivante).
static PROPOSEE: Mutex<Option<String>> = Mutex::new(None);
/// Programme d'installation prêt (téléchargé et vérifié).
static PRET: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Verrou d'instance du résident, relâché juste avant l'installation.
static VERROU: AtomicIsize = AtomicIsize::new(0);

pub fn retenir_verrou(h: HANDLE) {
    VERROU.store(h.0 as isize, Ordering::Relaxed);
}

/// Libère le verrou d'instance du résident (le programme d'installation l'attend).
fn liberer_verrou() {
    let h = VERROU.swap(0, Ordering::Relaxed);
    if h != 0 {
        systeme::liberer(HANDLE(h as *mut _));
    }
}

fn titre() -> String {
    format!("VeilleCourrier {}", crate::config::VERSION)
}

/// Texte de proposition d'une nouvelle version.
fn texte_proposition(p: &Publication) -> String {
    trs(
        format!(
            "La version {} de VeilleCourrier est disponible (vous avez la {}).\n\nL'installer maintenant ? Elle est téléchargée depuis GitHub, vérifiée, puis installée ; VeilleCourrier redémarre tout seul. Vos comptes et mots de passe sont conservés.\n\nNouveautés : {}",
            p.version,
            crate::config::VERSION,
            p.page
        ),
        format!(
            "VeilleCourrier {} is available (you have {}).\n\nInstall it now? It is downloaded from GitHub, checked, then installed; VeilleCourrier restarts by itself. Your accounts and passwords are kept.\n\nWhat's new: {}",
            p.version,
            crate::config::VERSION,
            p.page
        ),
    )
}

/// Recherche en arrière-plan depuis le résident.
/// `manuel` : demandée par l'utilisateur (réponse affichée même s'il n'y a rien de neuf).
pub fn rechercher_en_fond(resident: HWND, general: crate::config::General, manuel: bool) {
    if EN_COURS.swap(true, Ordering::SeqCst) {
        if manuel {
            systeme::message(
                &titre(),
                tr(
                    "Une recherche de mise à jour est déjà en cours.",
                    "An update check is already running.",
                ),
                false,
            );
        }
        return;
    }
    let h = resident.0 as isize;
    std::thread::spawn(move || {
        let r = derouler(&general, manuel);
        EN_COURS.store(false, Ordering::SeqCst);
        if let Some(chemin) = r {
            if let Ok(mut g) = PRET.lock() {
                *g = Some(chemin);
            }
            // SAFETY : message privé à la fenêtre du résident.
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(h as *mut _)),
                    systeme::WM_APP_MAJ_PRETE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    });
}

/// Recherche, proposition éventuelle et téléchargement ; renvoie le programme
/// d'installation prêt à lancer.
fn derouler(general: &crate::config::General, manuel: bool) -> Option<PathBuf> {
    let p = match maj::rechercher(general) {
        Ok(Recherche::AJour(v)) => {
            crate::journal::info(&format!(
                "mise à jour : version {} à jour (dernière publiée : {v})",
                crate::config::VERSION
            ));
            if manuel {
                systeme::message(
                    &titre(),
                    &trs(
                        format!(
                            "VeilleCourrier est à jour (version {}).",
                            crate::config::VERSION
                        ),
                        format!(
                            "VeilleCourrier is up to date (version {}).",
                            crate::config::VERSION
                        ),
                    ),
                    false,
                );
            }
            return None;
        }
        Ok(Recherche::Disponible(p)) => p,
        Err(e) => {
            crate::journal::erreur(&format!("mise à jour : recherche impossible : {e:#}"));
            if manuel {
                systeme::message(
                    &titre(),
                    &trs(
                        format!(
                            "La recherche de mise à jour a échoué.\n\n{e:#}\n\nPage des versions : {}",
                            maj::PAGE_RELEASES
                        ),
                        format!(
                            "The update check failed.\n\n{e:#}\n\nReleases page: {}",
                            maj::PAGE_RELEASES
                        ),
                    ),
                    true,
                );
            }
            return None;
        }
    };
    crate::journal::info(&format!("mise à jour : version {} disponible", p.version));
    if !(general.maj_auto && !manuel) {
        let deja = PROPOSEE
            .lock()
            .map(|g| g.as_deref() == Some(p.version.as_str()))
            .unwrap_or(false);
        if deja && !manuel {
            return None;
        }
        if !systeme::question(&titre(), &texte_proposition(&p)) {
            if let Ok(mut g) = PROPOSEE.lock() {
                *g = Some(p.version.clone());
            }
            crate::journal::info(&format!("mise à jour {} refusée pour l'instant", p.version));
            return None;
        }
    }
    match maj::telecharger(&p, general) {
        Ok(chemin) => Some(chemin),
        Err(e) => {
            crate::journal::erreur(&format!("mise à jour {} : {e:#}", p.version));
            // Échec silencieux en automatique ; message si l'utilisateur attend une réponse.
            if manuel || !general.maj_auto {
                systeme::message(
                    &titre(),
                    &trs(
                        format!(
                            "La mise à jour {} n'a pas pu être téléchargée.\n\n{e:#}",
                            p.version
                        ),
                        format!("Update {} could not be downloaded.\n\n{e:#}", p.version),
                    ),
                    true,
                );
            }
            None
        }
    }
}

/// Ligne de commande de cmd.exe : installation silencieuse, puis relance de l'ancienne
/// version si l'installation échoue ou est abandonnée (droits refusés, fichier bloqué…).
/// En cas de succès, c'est le programme d'installation qui relance la nouvelle version.
pub fn ligne_surveillance(setup: &str, exe: &str) -> String {
    format!(
        "/d /s /c \"\"{setup}\" {} || start \"\" \"{exe}\"\"",
        maj::ARGS_SETUP.join(" ")
    )
}

/// Lance l'installation silencieuse sous la surveillance de cmd.exe (fenêtre invisible).
fn lancer_setup(chemin: &std::path::Path) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let setup = chemin.display().to_string();
    let exe = systeme::exe();
    let cmd = std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".into());
    // Guillemets impossibles dans un chemin Windows : la ligne reste bien formée.
    let r = if setup.contains('"') || exe.contains('"') {
        Err(std::io::Error::other("chemin invalide"))
    } else {
        std::process::Command::new(cmd)
            .raw_arg(ligne_surveillance(&setup, &exe))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
    };
    match r {
        Ok(_) => {
            crate::journal::info(&format!("mise à jour : installation lancée ({setup})"));
            true
        }
        Err(e) => {
            crate::journal::erreur(&format!(
                "mise à jour : lancement de l'installation impossible : {e}"
            ));
            systeme::message(
                &titre(),
                &trs(
                    format!(
                        "L'installation de la mise à jour n'a pas pu démarrer.\n\n{e}\n\nFichier : {setup}"
                    ),
                    format!("The update installation could not start.\n\n{e}\n\nFile: {setup}"),
                ),
                true,
            );
            false
        }
    }
}

/// Dans le résident : installe la mise à jour prête, sauf si la fenêtre des réglages
/// est ouverte (le programme d'installation la fermerait, modifications perdues).
pub fn installer_depuis_resident() -> Installation {
    if PRET.lock().map(|g| g.is_none()).unwrap_or(true) {
        return Installation::Aucune;
    }
    if systeme::verrou_existe(VERROU_REGLAGES) {
        if !PREVENU.swap(true, Ordering::Relaxed) {
            crate::journal::info("mise à jour prête : installation à la fermeture des réglages");
            std::thread::spawn(|| {
                systeme::message(
                    &titre(),
                    tr(
                        "Une mise à jour de VeilleCourrier est prête. Elle s'installera dès que vous aurez fermé la fenêtre des réglages (pensez à enregistrer vos modifications).",
                        "A VeilleCourrier update is ready. It will install as soon as you close the settings window (remember to save your changes).",
                    ),
                    false,
                );
            });
        }
        return Installation::Reportee;
    }
    let Some(chemin) = PRET.lock().ok().and_then(|mut g| g.take()) else {
        return Installation::Aucune;
    };
    // Le programme d'installation refuse de démarrer tant que le résident tient son verrou.
    liberer_verrou();
    if lancer_setup(&chemin) {
        return Installation::Lancee;
    }
    // Échec : le résident continue et reprend son verrou d'instance.
    if let Some(h) = systeme::instance_unique(VERROU_RESIDENT) {
        retenir_verrou(h);
    }
    Installation::Aucune
}

/// `VeilleCourrier.exe --maj` : recherche interactive hors résident (bouton des
/// réglages quand le résident ne tourne pas).
pub fn interactif() {
    let cfg = crate::config::Config::charger().config;
    crate::lang::definir(cfg.langue);
    let Some(chemin) = derouler(&cfg.general, true) else {
        return;
    };
    // Lancé depuis les réglages : on attend leur fermeture (modifications à enregistrer).
    if systeme::verrou_existe(VERROU_REGLAGES) {
        systeme::message(
            &titre(),
            tr(
                "La mise à jour est prête. Enregistrez vos modifications puis fermez la fenêtre des réglages : l'installation démarrera aussitôt.",
                "The update is ready. Save your changes, then close the settings window: the installation will start right away.",
            ),
            false,
        );
        while systeme::verrou_existe(VERROU_REGLAGES) {
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }
    // Résident éventuellement lancé entre-temps : on le ferme proprement.
    let resident = systeme::fenetre_resident();
    let fermer_resident = resident.is_some();
    if let Some(h) = resident {
        // SAFETY : message standard à une fenêtre existante.
        unsafe {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    for _ in 0..75 {
        if !systeme::verrou_existe(VERROU_RESIDENT) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    if !lancer_setup(&chemin) && fermer_resident {
        // Le résident a été fermé pour rien : on le relance.
        systeme::lancer(&[]);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ligne_de_surveillance() {
        assert_eq!(
            super::ligne_surveillance(
                r"C:\T\VeilleCourrier-1.3.0-setup.exe",
                r"C:\Program Files\VeilleCourrier\VeilleCourrier.exe"
            ),
            r#"/d /s /c ""C:\T\VeilleCourrier-1.3.0-setup.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /RELANCER=1 || start "" "C:\Program Files\VeilleCourrier\VeilleCourrier.exe"""#
        );
    }
}
