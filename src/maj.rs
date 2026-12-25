//! Mises à jour depuis les Releases GitHub du projet.
//!
//! - Recherche : API GitHub `releases/latest` (versions publiées, ni brouillon ni préversion).
//! - Téléchargement du programme d'installation de la Release, uniquement depuis
//!   l'adresse de téléchargement des Releases du dépôt officiel.
//! - Contrôle : taille et empreinte SHA-256 publiées par GitHub pour ce fichier ;
//!   un fichier qui ne correspond pas est supprimé et jamais lancé.
//! - Installation silencieuse (`/VERYSILENT`), puis relance de VeilleCourrier
//!   (`/RELANCER=1`, voir le script Inno Setup).

use anyhow::{Context, Result, anyhow, bail};
use sha2::{Digest, Sha256};

const API_DERNIERE: &str = "https://api.github.com/repos/laboseb/VeilleCourrier/releases/latest";
const PREFIXE_TELECHARGEMENT: &str = "https://github.com/laboseb/VeilleCourrier/releases/download/";
pub const PAGE_RELEASES: &str = "https://github.com/laboseb/VeilleCourrier/releases";
/// Taille maximale acceptée pour le programme d'installation.
pub const TAILLE_MAX_SETUP: u64 = 60 * 1024 * 1024;

/// Version publiée sur GitHub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Publication {
    pub version: String,
    pub page: String,
    pub setup_nom: String,
    pub setup_url: String,
    pub setup_taille: u64,
    /// Empreinte SHA-256 en hexadécimal minuscule.
    pub setup_sha256: String,
}

/// Découpe « v1.2.10 » ou « 1.2 » en nombres ; None si ce n'est pas une version.
fn numeros(v: &str) -> Option<Vec<u64>> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let v = v.split(['-', '+']).next()?;
    let n: Option<Vec<u64>> = v.split('.').map(|p| p.parse().ok()).collect();
    n.filter(|n| !n.is_empty() && n.len() <= 4)
}

/// `distante` est-elle strictement plus récente que `locale` ?
pub fn plus_recente(distante: &str, locale: &str) -> bool {
    match (numeros(distante), numeros(locale)) {
        (Some(mut d), Some(mut l)) => {
            let n = d.len().max(l.len());
            d.resize(n, 0);
            l.resize(n, 0);
            d > l
        }
        _ => false,
    }
}

/// Lit la réponse de l'API GitHub (dernière Release).
pub fn analyser(json: &[u8]) -> Result<Publication> {
    let v: serde_json::Value = serde_json::from_slice(json).context("réponse GitHub illisible")?;
    if v["draft"].as_bool() == Some(true) || v["prerelease"].as_bool() == Some(true) {
        bail!("dernière Release non définitive");
    }
    let etiquette = v["tag_name"]
        .as_str()
        .ok_or_else(|| anyhow!("Release sans étiquette"))?;
    if numeros(etiquette).is_none() {
        bail!("étiquette de version invalide : {etiquette}");
    }
    let version = etiquette.trim_start_matches(['v', 'V']).to_string();
    let page = v["html_url"].as_str().unwrap_or(PAGE_RELEASES).to_string();
    let fichiers = v["assets"]
        .as_array()
        .ok_or_else(|| anyhow!("Release sans fichiers"))?;
    let setup = fichiers
        .iter()
        .find(|a| {
            a["name"]
                .as_str()
                .is_some_and(|n| n.to_ascii_lowercase().ends_with("-setup.exe"))
        })
        .ok_or_else(|| anyhow!("pas de programme d'installation dans la Release {version}"))?;
    let setup_nom = setup["name"].as_str().unwrap_or_default().to_string();
    let setup_url = setup["browser_download_url"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    if !setup_url.starts_with(PREFIXE_TELECHARGEMENT) {
        bail!("adresse de téléchargement inattendue : {setup_url}");
    }
    let setup_taille = setup["size"].as_u64().unwrap_or(0);
    if setup_taille == 0 || setup_taille > TAILLE_MAX_SETUP {
        bail!("taille du programme d'installation invalide ({setup_taille} octets)");
    }
    let setup_sha256 = setup["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(str::to_ascii_lowercase)
        .filter(|h| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| {
            anyhow!("empreinte SHA-256 absente : installation automatique impossible")
        })?;
    Ok(Publication {
        version,
        page,
        setup_nom,
        setup_url,
        setup_taille,
        setup_sha256,
    })
}

/// Le fichier téléchargé correspond-il exactement à celui publié ?
pub fn conforme(octets: &[u8], p: &Publication) -> bool {
    if octets.len() as u64 != p.setup_taille {
        return false;
    }
    let h = Sha256::digest(octets);
    let hex: String = h.iter().map(|b| format!("{b:02x}")).collect();
    hex == p.setup_sha256
}

/// Nom de fichier sûr pour le programme d'installation téléchargé.
fn nom_sur(p: &Publication) -> String {
    let n: String = p
        .setup_nom
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if n.to_ascii_lowercase().ends_with(".exe") && !n.starts_with('.') {
        n
    } else {
        format!(
            "VeilleCourrier-{}-setup.exe",
            p.version
                .replace(|c: char| !c.is_ascii_alphanumeric() && c != '.', "")
        )
    }
}

/// Résultat d'une recherche de mise à jour.
pub enum Recherche {
    AJour(String),
    Disponible(Publication),
}

/// Interroge GitHub.
pub fn rechercher(general: &crate::config::General) -> Result<Recherche> {
    let r = crate::http::requete(
        "GET",
        API_DERNIERE,
        &[
            ("Accept", "application/vnd.github+json"),
            ("X-GitHub-Api-Version", "2022-11-28"),
        ],
        &[],
        &crate::http::AuthHttp::Aucune,
        general,
        20_000,
    )?;
    if r.statut == 404 {
        bail!("aucune version publiée sur GitHub");
    }
    if r.statut != 200 {
        bail!("GitHub a répondu {}", r.statut);
    }
    let p = analyser(&r.corps)?;
    Ok(if plus_recente(&p.version, crate::config::VERSION) {
        Recherche::Disponible(p)
    } else {
        Recherche::AJour(p.version)
    })
}

/// Télécharge et contrôle le programme d'installation ; renvoie son chemin.
pub fn telecharger(
    p: &Publication,
    general: &crate::config::General,
) -> Result<std::path::PathBuf> {
    let r = crate::http::requete(
        "GET",
        &p.setup_url,
        &[("Accept", "application/octet-stream")],
        &[],
        &crate::http::AuthHttp::Aucune,
        general,
        180_000,
    )
    .context("téléchargement de la mise à jour")?;
    if r.statut != 200 {
        bail!("téléchargement : GitHub a répondu {}", r.statut);
    }
    if !conforme(&r.corps, p) {
        bail!(
            "le fichier téléchargé ne correspond pas à l'empreinte publiée : installation annulée"
        );
    }
    let dossier = std::env::temp_dir().join("VeilleCourrier-maj");
    // Les programmes d'installation des mises à jour précédentes ne servent plus.
    if let Ok(lecture) = std::fs::read_dir(&dossier) {
        for f in lecture.flatten() {
            let _ = std::fs::remove_file(f.path());
        }
    }
    std::fs::create_dir_all(&dossier)?;
    let chemin = dossier.join(nom_sur(p));
    std::fs::write(&chemin, &r.corps)?;
    // Relecture : le fichier sur disque doit être celui contrôlé.
    let relu = std::fs::read(&chemin)?;
    if !conforme(&relu, p) {
        let _ = std::fs::remove_file(&chemin);
        bail!("fichier modifié après téléchargement : installation annulée");
    }
    crate::journal::info(&format!(
        "mise à jour {} téléchargée et vérifiée (SHA-256)",
        p.version
    ));
    Ok(chemin)
}

/// Paramètres de l'installation silencieuse.
pub const ARGS_SETUP: &[&str] = &[
    "/VERYSILENT",
    "/SUPPRESSMSGBOXES",
    "/NORESTART",
    "/RELANCER=1",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparaison_des_versions() {
        assert!(plus_recente("v1.2.0", "1.1.2"));
        assert!(plus_recente("1.10.0", "1.9.9"));
        assert!(plus_recente("2", "1.9"));
        assert!(!plus_recente("1.1.2", "1.1.2"));
        assert!(!plus_recente("v1.1.2", "1.2.0"));
        assert!(!plus_recente("1.2", "1.2.0"));
        assert!(!plus_recente("nimporte", "1.0.0"));
        assert!(plus_recente("v1.3.0-beta", "1.2.0"));
    }

    fn json(url: &str, digest: &str) -> String {
        format!(
            r#"{{"tag_name":"v1.3.0","html_url":"https://github.com/laboseb/VeilleCourrier/releases/tag/v1.3.0","draft":false,"prerelease":false,
            "assets":[{{"name":"VeilleCourrier.exe","size":5,"browser_download_url":"x","digest":"sha256:00"}},
            {{"name":"VeilleCourrier-1.3.0-setup.exe","size":3,"browser_download_url":"{url}","digest":"{digest}"}}]}}"#
        )
    }

    #[test]
    fn lecture_de_la_release() {
        let h: String = Sha256::digest(b"abc")
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let ok = json(
            "https://github.com/laboseb/VeilleCourrier/releases/download/v1.3.0/VeilleCourrier-1.3.0-setup.exe",
            &format!("sha256:{h}"),
        );
        let p = analyser(ok.as_bytes()).unwrap();
        assert_eq!(p.version, "1.3.0");
        assert_eq!(p.setup_nom, "VeilleCourrier-1.3.0-setup.exe");
        assert!(conforme(b"abc", &p));
        assert!(!conforme(b"abd", &p));
        assert!(!conforme(b"abcd", &p));
        assert_eq!(nom_sur(&p), "VeilleCourrier-1.3.0-setup.exe");
        // Autre dépôt ou autre hôte : refusé.
        let ailleurs = json(
            "https://example.com/VeilleCourrier-1.3.0-setup.exe",
            &format!("sha256:{h}"),
        );
        assert!(analyser(ailleurs.as_bytes()).is_err());
        // Sans empreinte : refusé.
        let sans = json(
            "https://github.com/laboseb/VeilleCourrier/releases/download/v1.3.0/x-setup.exe",
            "",
        );
        assert!(analyser(sans.as_bytes()).is_err());
        // Préversion : ignorée.
        let pre = ok.replace(r#""prerelease":false"#, r#""prerelease":true"#);
        assert!(analyser(pre.as_bytes()).is_err());
    }
}
