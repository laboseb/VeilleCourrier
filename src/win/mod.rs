//! Partie propre à Windows.

pub mod alerte;
pub mod icone;
pub mod lanceur;
pub mod maj;
pub mod resident;
pub mod systeme;
pub mod voix;

use crate::lang::trs;
use crate::rendu;

/// Point d'entrée Windows.
pub fn principal() {
    let args: Vec<String> = std::env::args().skip(1).map(|a| a.to_lowercase()).collect();
    let a = |s: &str| args.iter().any(|x| x == s || x == &s.replace("--", "/"));
    let reglages = a("--reglages") || a("--settings");
    let fenetre = reglages && a(lanceur::ARG_FENETRE);
    let aide = a("--aide") || a("--help");
    let logiciel = a(rendu::ARG_LOGICIEL) || a("--software");

    // Toute panique est consignée dans le journal (jamais de données de messagerie).
    // Fenêtre des réglages : avant l'affichage, le lanceur prend le relais (rendu
    // logiciel) ; après, ou dans le lanceur lui-même, un message prévient l'utilisateur.
    std::panic::set_hook(Box::new(move |info| {
        crate::journal::erreur(&format!("panique : {info}"));
        if !reglages || std::thread::current().name() != Some("main") {
            return;
        }
        if fenetre && !rendu::premiere_image() {
            std::process::exit(crate::reglages::SORTIE_PANIQUE);
        }
        crate::reglages::echec(&info.to_string());
        std::process::exit(1);
    }));
    // Netteté sur les écrans haute résolution (le manifeste le déclare aussi).
    // SAFETY : réglage de processus, sans effet s'il est déjà défini par le manifeste.
    unsafe {
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }
    if fenetre {
        let mode = if logiciel {
            rendu::Mode::Logiciel
        } else {
            rendu::Mode::Normal
        };
        crate::reglages::lancer(aide, mode);
    } else if reglages {
        lanceur::executer(aide, logiciel);
    } else if a("--maj") || a("--update") {
        maj::interactif();
    } else if a("--diagnostic") {
        diagnostic();
    } else {
        resident::executer();
    }
}

/// Inventaire des cartes graphiques, consigné dans le journal et affiché.
fn diagnostic() {
    let cfg = crate::config::Config::charger().config;
    crate::lang::definir(cfg.langue);
    crate::journal::info(&format!(
        "diagnostic : VeilleCourrier {} ({})",
        crate::config::VERSION,
        systeme::exe()
    ));
    let cartes = rendu::inventaire();
    for c in &cartes {
        crate::journal::info(&format!("diagnostic : carte {c}"));
    }
    let liste = if cartes.is_empty() {
        trs("(aucune)".into(), "(none)".into())
    } else {
        cartes.join("\n")
    };
    systeme::message(
        "VeilleCourrier",
        &trs(
            format!(
                "Cartes graphiques vues par VeilleCourrier :\n\n{liste}\n\nCes informations sont aussi dans le journal :\n{}",
                crate::journal::chemin().display()
            ),
            format!(
                "Graphics adapters seen by VeilleCourrier:\n\n{liste}\n\nThis information is also in the log:\n{}",
                crate::journal::chemin().display()
            ),
        ),
        false,
    );
}
