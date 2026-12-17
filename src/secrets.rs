//! Secrets (mots de passe, jetons OAuth2) chiffrés par DPAPI.
//!
//! DPAPI lie le chiffrement à la session Windows de l'utilisateur sur ce poste :
//! un autre utilisateur, ou le même fichier copié sur un autre PC, ne peut pas le lire.
//! C'est le mécanisme qu'utilise aussi le Gestionnaire d'identification Windows.
//! Fichiers : %APPDATA%\VeilleCourrier\secrets\<id>_<genre>.bin

use std::path::PathBuf;

use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    MotDePasse,
    JetonRenouvellement,
    SecretClientOauth,
}

impl Genre {
    fn suffixe(self) -> &'static str {
        match self {
            Genre::MotDePasse => "mdp",
            Genre::JetonRenouvellement => "jeton",
            Genre::SecretClientOauth => "client",
        }
    }
}

/// Entropie propre à l'application (empêche une autre application DPAPI de déchiffrer par erreur).
#[cfg_attr(not(windows), allow(dead_code))]
const ENTROPIE: &[u8] = b"VeilleCourrier/secrets/v1";

pub fn dossier() -> PathBuf {
    crate::config::dossier_config().join("secrets")
}

fn chemin(id: &str, g: Genre) -> Option<PathBuf> {
    crate::config::id_valide(id).then(|| dossier().join(format!("{id}_{}.bin", g.suffixe())))
}

pub fn existe(id: &str, g: Genre) -> bool {
    chemin(id, g).is_some_and(|p| p.is_file())
}

pub fn lire(id: &str, g: Genre) -> Option<Zeroizing<String>> {
    let p = chemin(id, g)?;
    let chiffre = std::fs::read(p).ok()?;
    let clair = Zeroizing::new(dechiffrer(&chiffre)?);
    let s = std::str::from_utf8(&clair).ok()?.to_string();
    Some(Zeroizing::new(s))
}

pub fn ecrire(id: &str, g: Genre, valeur: &str) -> std::io::Result<()> {
    let p = chemin(id, g).ok_or_else(|| std::io::Error::other("identifiant de compte invalide"))?;
    std::fs::create_dir_all(dossier())?;
    let chiffre = chiffrer(valeur.as_bytes())
        .ok_or_else(|| std::io::Error::other("chiffrement DPAPI impossible"))?;
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, &chiffre)?;
    std::fs::rename(&tmp, &p)
}

pub fn supprimer(id: &str, g: Genre) {
    if let Some(p) = chemin(id, g) {
        let _ = std::fs::remove_file(p);
    }
}

/// Supprime les secrets des comptes qui n'existent plus.
pub fn nettoyer(ids_valides: &[&str]) {
    let Ok(rd) = std::fs::read_dir(dossier()) else {
        return;
    };
    for e in rd.flatten() {
        let nom = e.file_name().to_string_lossy().to_string();
        let id = nom.split('_').next().unwrap_or("");
        if nom.ends_with(".bin") && !ids_valides.contains(&id) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Supprime tous les secrets enregistrés.
pub fn tout_supprimer() {
    let Ok(rd) = std::fs::read_dir(dossier()) else {
        return;
    };
    for e in rd.flatten() {
        if e.file_name().to_string_lossy().ends_with(".bin") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(windows)]
fn chiffrer(clair: &[u8]) -> Option<Vec<u8>> {
    crate::win::systeme::dpapi(clair, ENTROPIE, true)
}

#[cfg(windows)]
fn dechiffrer(chiffre: &[u8]) -> Option<Vec<u8>> {
    crate::win::systeme::dpapi(chiffre, ENTROPIE, false)
}

// Hors Windows (tests uniquement) : aucun chiffrement réel.
#[cfg(not(windows))]
fn chiffrer(clair: &[u8]) -> Option<Vec<u8>> {
    Some(clair.to_vec())
}

#[cfg(not(windows))]
fn dechiffrer(chiffre: &[u8]) -> Option<Vec<u8>> {
    Some(chiffre.to_vec())
}
