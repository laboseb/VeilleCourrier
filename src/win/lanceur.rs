//! Lanceur de la fenêtre des réglages.
//!
//! `--reglages` ne dessine rien lui-même : il ouvre la fenêtre dans un processus
//! fils et surveille sa sortie. Si le fils s'arrête avant d'avoir affiché quoi
//! que ce soit (erreur graphique, pilote bloqué, plantage du pilote qui ne laisse
//! aucune trace), le lanceur le consigne dans le journal, réessaie en rendu
//! logiciel, puis affiche un message avec le chemin du journal.

use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::core::HSTRING;

use super::systeme;
use crate::rendu::{self, Mode};

const VERROU: &str = "Local\\VeilleCourrier.Reglages";
const SIGNAL: &str = "Local\\VeilleCourrier.Reglages.Affichee";
/// Argument du processus fils qui dessine la fenêtre.
pub const ARG_FENETRE: &str = "--fenetre";

/// Mémoire du mode qui a fonctionné, pour ne pas refaire l'essai raté à chaque ouverture.
fn chemin_memoire() -> std::path::PathBuf {
    crate::config::dossier_local().join("rendu_logiciel")
}

fn logiciel_memorise() -> bool {
    std::fs::read_to_string(chemin_memoire())
        .map(|v| v.trim() == crate::config::VERSION)
        .unwrap_or(false)
}

fn memoriser_logiciel() {
    let _ = std::fs::create_dir_all(crate::config::dossier_local());
    let _ = std::fs::write(chemin_memoire(), crate::config::VERSION);
}

fn signal() -> Option<HANDLE> {
    // SAFETY : nom valide ; événement à réarmement manuel, initialement non signalé.
    unsafe { CreateEventW(None, true, false, &HSTRING::from(SIGNAL)).ok() }
}

/// Appelé par le fils à sa première image : prévient le lanceur.
pub fn signaler_affichage() {
    if let Some(h) = signal() {
        // SAFETY : poignée valide, fermée juste après.
        unsafe {
            let _ = SetEvent(h);
            let _ = CloseHandle(h);
        }
    }
}

fn libelle_code(code: i32) -> String {
    match code {
        crate::reglages::SORTIE_ECHEC_GRAPHIQUE => "erreur graphique".into(),
        crate::reglages::SORTIE_BLOQUE => "pilote graphique bloqué".into(),
        crate::reglages::SORTIE_PANIQUE => "panique".into(),
        c => format!("arrêt brutal, code 0x{:08X}", c as u32),
    }
}

pub fn executer(aide: bool, impose_logiciel: bool) {
    crate::journal::info(&format!(
        "réglages : lancement (VeilleCourrier {}, {})",
        crate::config::VERSION,
        systeme::exe()
    ));
    let Some(verrou) = systeme::instance_unique(VERROU) else {
        // Déjà ouverte (ou en cours d'ouverture) : on la met au premier plan.
        if !crate::reglages::premier_plan() {
            crate::journal::info("réglages : une ouverture est déjà en cours");
        }
        return;
    };
    let Some(evt) = signal() else {
        crate::journal::erreur("réglages : création du signal impossible, ouverture directe");
        crate::reglages::lancer(aide, Mode::Normal);
        return;
    };
    let modes: &[Mode] = if impose_logiciel || logiciel_memorise() {
        &[Mode::Logiciel]
    } else {
        &[Mode::Normal, Mode::Logiciel]
    };
    for (i, &mode) in modes.iter().enumerate() {
        // SAFETY : poignée valide.
        unsafe {
            let _ = ResetEvent(evt);
        }
        let mut args = vec!["--reglages", ARG_FENETRE];
        if mode == Mode::Logiciel {
            args.push(rendu::ARG_LOGICIEL);
        }
        if aide {
            args.push("--aide");
        }
        let statut = match std::process::Command::new(systeme::exe())
            .args(&args)
            .status()
        {
            Ok(s) => s,
            Err(e) => {
                crate::journal::erreur(&format!("réglages : lancement impossible : {e}"));
                crate::reglages::echec(&e.to_string());
                break;
            }
        };
        // SAFETY : poignée valide ; attente nulle.
        let affichee = unsafe { WaitForSingleObject(evt, 0) } == WAIT_OBJECT_0;
        let code = statut.code().unwrap_or(-1);
        if affichee && i > 0 {
            crate::journal::info(
                "réglages : le rendu logiciel fonctionne, il sera utilisé directement la prochaine fois",
            );
            memoriser_logiciel();
        }
        if code == 0 || affichee {
            if code != 0 {
                crate::journal::erreur(&format!(
                    "réglages ({mode:?}) : fermeture anormale après affichage ({})",
                    libelle_code(code)
                ));
            }
            break;
        }
        let dernier = libelle_code(code);
        crate::journal::erreur(&format!(
            "réglages ({mode:?}) : rien n'a pu s'afficher ({dernier})"
        ));
        if i + 1 == modes.len() {
            crate::reglages::echec(&dernier);
        } else {
            crate::journal::info("réglages : nouvel essai en rendu logiciel");
        }
    }
    // SAFETY : poignées obtenues ci-dessus.
    unsafe {
        let _ = CloseHandle(evt);
    }
    systeme::liberer(verrou);
}
