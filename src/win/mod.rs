//! Partie propre à Windows.

pub mod alerte;
pub mod icone;
pub mod resident;
pub mod systeme;
pub mod voix;

/// Point d'entrée Windows.
pub fn principal() {
    // Toute panique est consignée dans le journal (jamais de données de messagerie).
    std::panic::set_hook(Box::new(|info| {
        crate::journal::erreur(&format!("panique : {info}"));
    }));
    // Netteté sur les écrans haute résolution (le manifeste le déclare aussi).
    // SAFETY : réglage de processus, sans effet s'il est déjà défini par le manifeste.
    unsafe {
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let args: Vec<String> = std::env::args().skip(1).map(|a| a.to_lowercase()).collect();
    let a = |s: &str| args.iter().any(|x| x == s || x == &s.replace("--", "/"));
    if a("--reglages") || a("--settings") {
        crate::reglages::lancer(a("--aide") || a("--help"));
    } else {
        resident::executer();
    }
}
