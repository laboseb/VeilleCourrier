//! Journal technique : états de connexion et erreurs uniquement.
//! Aucun expéditeur, objet ni contenu n'y est jamais écrit.
//! Fichier : %LOCALAPPDATA%\VeilleCourrier\journal.log (1 Mo max, une génération .old).

use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static ACTIF: AtomicBool = AtomicBool::new(true);
static VERROU: Mutex<()> = Mutex::new(());
const TAILLE_MAX: u64 = 1024 * 1024;

pub fn activer(actif: bool) {
    ACTIF.store(actif, Ordering::Relaxed);
}

pub fn chemin() -> std::path::PathBuf {
    crate::config::dossier_local().join("journal.log")
}

pub fn ecrire(niveau: &str, message: &str) {
    if !ACTIF.load(Ordering::Relaxed) {
        return;
    }
    let Ok(_g) = VERROU.lock() else { return };
    let chemin = chemin();
    if let Some(d) = chemin.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if std::fs::metadata(&chemin)
        .map(|m| m.len() > TAILLE_MAX)
        .unwrap_or(false)
    {
        let _ = std::fs::rename(&chemin, chemin.with_extension("log.old"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&chemin)
    {
        let horodatage = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let msg: String = message
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(500)
            .collect();
        let _ = writeln!(f, "{horodatage} [{niveau}] {msg}");
    }
}

pub fn info(m: &str) {
    ecrire("INFO", m);
}

pub fn erreur(m: &str) {
    ecrire("ERREUR", m);
}
