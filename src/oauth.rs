//! OAuth2 (Google et Microsoft) pour IMAP : code d'autorisation + PKCE,
//! redirection vers une adresse locale (127.0.0.1 / localhost), comme le recommandent
//! les deux fournisseurs pour les applications de bureau.
//!
//! Seul le jeton de renouvellement est conservé (chiffré DPAPI) ; le jeton d'accès
//! reste en mémoire et expire au bout d'environ une heure.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use base64::Engine;
use sha2::Digest;
use zeroize::Zeroizing;

use crate::config::{Auth, Compte, General};
use crate::secrets::{self, Genre};
use crate::superviseur::ErreurAuth;

pub struct Points {
    pub autorisation: String,
    pub jeton: String,
    pub portee: &'static str,
    /// Google : 127.0.0.1 ; Microsoft : localhost (port libre).
    pub hote_retour: &'static str,
}

pub fn points(c: &Compte) -> Result<Points> {
    match c.auth {
        Auth::OauthGoogle => Ok(Points {
            autorisation: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            jeton: "https://oauth2.googleapis.com/token".into(),
            portee: "https://mail.google.com/",
            hote_retour: "127.0.0.1",
        }),
        Auth::OauthMicrosoft => {
            let t = c.oauth_tenant.trim();
            let t = if t.is_empty() { "consumers" } else { t };
            if !t
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '.')
            {
                bail!("locataire Microsoft invalide : {t}");
            }
            Ok(Points {
                autorisation: format!(
                    "https://login.microsoftonline.com/{t}/oauth2/v2.0/authorize"
                ),
                jeton: format!("https://login.microsoftonline.com/{t}/oauth2/v2.0/token"),
                portee: "https://outlook.office.com/IMAP.AccessAsUser.All offline_access",
                hote_retour: "localhost",
            })
        }
        _ => bail!("ce compte n'utilise pas OAuth2"),
    }
}

fn aleatoire_b64(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("générateur aléatoire du système");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

/// (vérificateur, défi S256)
pub fn pkce() -> (String, String) {
    let v = aleatoire_b64(48);
    let d =
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(v.as_bytes()));
    (v, d)
}

pub fn url_autorisation(p: &Points, c: &Compte, retour: &str, etat: &str, defi: &str) -> String {
    let mut u = url::Url::parse(&p.autorisation).expect("URL fixe");
    {
        let mut q = u.query_pairs_mut();
        q.append_pair("client_id", c.oauth_client_id.trim())
            .append_pair("response_type", "code")
            .append_pair("redirect_uri", retour)
            .append_pair("scope", p.portee)
            .append_pair("state", etat)
            .append_pair("code_challenge", defi)
            .append_pair("code_challenge_method", "S256");
        if !c.utilisateur.trim().is_empty() {
            q.append_pair("login_hint", c.utilisateur.trim());
        }
        if c.auth == Auth::OauthGoogle {
            q.append_pair("access_type", "offline")
                .append_pair("prompt", "consent");
        } else {
            q.append_pair("prompt", "select_account");
        }
    }
    u.into()
}

#[derive(Debug)]
pub struct Jetons {
    pub acces: Zeroizing<String>,
    pub renouvellement: Option<Zeroizing<String>>,
    pub expire_s: u64,
}

/// Lit la réponse JSON du point « token ».
pub fn analyser_jetons(corps: &[u8]) -> Result<Jetons> {
    let v: serde_json::Value =
        serde_json::from_slice(corps).map_err(|_| anyhow!("réponse OAuth2 illisible"))?;
    if let Some(err) = v.get("error").and_then(|e| e.as_str()) {
        let detail = v
            .get("error_description")
            .and_then(|e| e.as_str())
            .unwrap_or("");
        let detail: String = detail.chars().take(200).collect();
        if err == "invalid_grant" || err == "invalid_client" || err == "unauthorized_client" {
            return Err(ErreurAuth(format!(
                "OAuth2 « {err} » : reconnectez le compte dans les réglages. {detail}"
            ))
            .into());
        }
        bail!("OAuth2 « {err} » : {detail}");
    }
    let acces = v
        .get("access_token")
        .and_then(|t| t.as_str())
        .ok_or_else(|| anyhow!("pas de jeton d'accès dans la réponse"))?;
    Ok(Jetons {
        acces: Zeroizing::new(acces.to_string()),
        renouvellement: v
            .get("refresh_token")
            .and_then(|t| t.as_str())
            .map(|s| Zeroizing::new(s.to_string())),
        expire_s: v
            .get("expires_in")
            .and_then(|t| {
                t.as_u64()
                    .or_else(|| t.as_str().and_then(|s| s.parse().ok()))
            })
            .unwrap_or(3600),
    })
}

fn formulaire(paires: &[(&str, &str)]) -> Zeroizing<String> {
    let mut f = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in paires {
        f.append_pair(k, v);
    }
    Zeroizing::new(f.finish())
}

fn poster_jeton(url: &str, corps: &str, general: &General) -> Result<Jetons> {
    let r = crate::http::requete(
        "POST",
        url,
        &[
            ("Content-Type", "application/x-www-form-urlencoded"),
            ("Accept", "application/json"),
        ],
        corps.as_bytes(),
        &crate::http::AuthHttp::Aucune,
        general,
        30_000,
    )?;
    if r.statut >= 500 {
        bail!("serveur OAuth2 indisponible (HTTP {})", r.statut);
    }
    analyser_jetons(&r.corps)
}

// ---------------------------------------------------------------------------
// Jeton d'accès en mémoire (résident)
// ---------------------------------------------------------------------------

/// Jetons d'accès en mémoire : identifiant du compte → (jeton, expiration).
type Cache = HashMap<String, (Zeroizing<String>, Instant)>;
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

pub fn oublier_jeton(id: &str) {
    if let Ok(mut g) = CACHE.lock()
        && let Some(m) = g.as_mut()
    {
        m.remove(id);
    }
}

pub fn oublier_tous() {
    if let Ok(mut g) = CACHE.lock() {
        *g = None;
    }
}

/// Jeton d'accès valide (renouvelé si nécessaire).
pub async fn jeton_acces(c: &Compte, general: &General) -> Result<Zeroizing<String>> {
    if let Ok(g) = CACHE.lock()
        && let Some((j, exp)) = g.as_ref().and_then(|m| m.get(&c.id))
        && *exp > Instant::now() + Duration::from_secs(120)
    {
        return Ok(j.clone());
    }
    let (c2, g2) = (c.clone(), general.clone());
    let jetons = tokio::task::spawn_blocking(move || renouveler(&c2, &g2))
        .await
        .map_err(|e| anyhow!("{e}"))??;
    let exp = Instant::now() + Duration::from_secs(jetons.expire_s.clamp(60, 86_400));
    if let Ok(mut g) = CACHE.lock() {
        g.get_or_insert_with(HashMap::new)
            .insert(c.id.clone(), (jetons.acces.clone(), exp));
    }
    Ok(jetons.acces)
}

fn renouveler(c: &Compte, general: &General) -> Result<Jetons> {
    let p = points(c)?;
    let rt = secrets::lire(&c.id, Genre::JetonRenouvellement).ok_or_else(|| {
        ErreurAuth(
            "compte OAuth2 non connecté : utilisez « Se connecter » dans les réglages".into(),
        )
    })?;
    let secret = secrets::lire(&c.id, Genre::SecretClientOauth);
    let mut paires = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", rt.as_str()),
        ("client_id", c.oauth_client_id.trim()),
    ];
    if c.auth == Auth::OauthMicrosoft {
        paires.push(("scope", p.portee));
    }
    if let Some(s) = secret.as_ref() {
        paires.push(("client_secret", s.as_str()));
    }
    let corps = formulaire(&paires);
    let j = poster_jeton(&p.jeton, &corps, general)?;
    // Microsoft renouvelle le jeton de renouvellement à chaque fois.
    if let Some(nouveau) = &j.renouvellement {
        secrets::ecrire(&c.id, Genre::JetonRenouvellement, nouveau)?;
    }
    Ok(j)
}

// ---------------------------------------------------------------------------
// Connexion interactive (réglages)
// ---------------------------------------------------------------------------

/// Ouvre le navigateur, attend le retour sur l'adresse locale, échange le code
/// et enregistre le jeton de renouvellement. Bloquant (jusqu'à 5 minutes).
pub fn connexion_interactive(
    c: &Compte,
    general: &General,
    ouvrir_navigateur: impl Fn(&str),
) -> Result<()> {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let p = points(c)?;
    if c.oauth_client_id.trim().is_empty() {
        bail!("indiquez d'abord l'identifiant d'application (client ID)");
    }
    let ecoute4 = TcpListener::bind("127.0.0.1:0")?;
    let port = ecoute4.local_addr()?.port();
    // « localhost » peut être résolu en ::1 par le navigateur : on écoute aussi en IPv6.
    let ecoute6 = TcpListener::bind(("::1", port)).ok();
    ecoute4.set_nonblocking(true)?;
    if let Some(e) = &ecoute6 {
        e.set_nonblocking(true)?;
    }
    let retour = format!("http://{}:{port}/", p.hote_retour);
    let etat = aleatoire_b64(24);
    let (verif, defi) = pkce();
    ouvrir_navigateur(&url_autorisation(&p, c, &retour, &etat, &defi));

    let limite = Instant::now() + Duration::from_secs(300);
    let code = loop {
        if Instant::now() > limite {
            bail!("aucune réponse du navigateur en 5 minutes");
        }
        let flux = match ecoute4.accept() {
            Ok((f, _)) => Some(f),
            Err(_) => ecoute6
                .as_ref()
                .and_then(|e| e.accept().ok())
                .map(|(f, _)| f),
        };
        let Some(mut flux) = flux else {
            std::thread::sleep(Duration::from_millis(150));
            continue;
        };
        flux.set_nonblocking(false)?;
        flux.set_read_timeout(Some(Duration::from_secs(10)))?;
        let mut tampon = vec![0u8; 8192];
        let n = flux.read(&mut tampon).unwrap_or(0);
        let requete = String::from_utf8_lossy(&tampon[..n]).to_string();
        let chemin = requete
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .unwrap_or("/")
            .to_string();
        let u = url::Url::parse(&format!("http://localhost{chemin}")).ok();
        let param = |k: &str| {
            u.as_ref().and_then(|u| {
                u.query_pairs()
                    .find(|(a, _)| a == k)
                    .map(|(_, v)| v.to_string())
            })
        };
        let (code, erreur, etat_recu) = (param("code"), param("error"), param("state"));
        let (titre, ok) = match (&code, &erreur) {
            (Some(_), _) if etat_recu.as_deref() == Some(etat.as_str()) => {
                ("Connexion réussie / Sign-in complete", true)
            }
            (Some(_), _) => (
                "Réponse refusée (état invalide) / Response refused (invalid state)",
                false,
            ),
            (None, Some(_)) => ("Connexion refusée / Sign-in refused", false),
            (None, None) => {
                // favicon ou autre requête : on ignore.
                let _ = flux.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
                continue;
            }
        };
        let page = format!(
            "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>VeilleCourrier</title></head><body style=\"font-family:Segoe UI,sans-serif;margin:3em\"><h2>{titre}</h2><p>Vous pouvez fermer cet onglet et revenir à VeilleCourrier.<br>You can close this tab and return to VeilleCourrier.</p></body></html>"
        );
        let _ = flux.write_all(
            format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{page}", page.len()).as_bytes(),
        );
        if !ok {
            if let Some(e) = erreur {
                bail!("le fournisseur a refusé la connexion : {e}");
            }
            bail!("réponse invalide (paramètre state différent) : tentative ignorée par sécurité");
        }
        break Zeroizing::new(code.unwrap_or_default());
    };

    let secret = secrets::lire(&c.id, Genre::SecretClientOauth);
    let mut paires = vec![
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", retour.as_str()),
        ("client_id", c.oauth_client_id.trim()),
        ("code_verifier", verif.as_str()),
    ];
    if c.auth == Auth::OauthMicrosoft {
        paires.push(("scope", p.portee));
    }
    if let Some(s) = secret.as_ref() {
        paires.push(("client_secret", s.as_str()));
    }
    let corps = formulaire(&paires);
    let j = poster_jeton(&p.jeton, &corps, general)?;
    let rt = j.renouvellement.ok_or_else(|| {
        anyhow!("le fournisseur n'a pas délivré de jeton de renouvellement (accès hors ligne)")
    })?;
    secrets::ecrire(&c.id, Genre::JetonRenouvellement, &rt)?;
    oublier_jeton(&c.id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_conforme() {
        let (v, d) = pkce();
        assert!(v.len() >= 43 && v.len() <= 128);
        assert_eq!(d.len(), 43);
        assert_ne!(pkce().0, v);
    }

    #[test]
    fn url_google() {
        let c = Compte {
            auth: Auth::OauthGoogle,
            oauth_client_id: "abc.apps.googleusercontent.com".into(),
            utilisateur: "moi@gmail.com".into(),
            ..Compte::default()
        };
        let p = points(&c).unwrap();
        let u = url_autorisation(&p, &c, "http://127.0.0.1:5000/", "etat", "defi");
        assert!(u.starts_with("https://accounts.google.com/o/oauth2/v2/auth?client_id=abc.apps"));
        assert!(u.contains("scope=https%3A%2F%2Fmail.google.com%2F"));
        assert!(u.contains("code_challenge_method=S256"));
        assert!(u.contains("access_type=offline"));
    }

    #[test]
    fn locataire() {
        let mut c = Compte {
            auth: Auth::OauthMicrosoft,
            ..Compte::default()
        };
        assert!(points(&c).unwrap().jeton.contains("/consumers/"));
        c.oauth_tenant = "evil/../x".into();
        assert!(points(&c).is_err());
    }

    #[test]
    fn jetons() {
        let j = analyser_jetons(br#"{"access_token":"A","refresh_token":"R","expires_in":3599}"#)
            .unwrap();
        assert_eq!(j.acces.as_str(), "A");
        assert_eq!(j.renouvellement.as_deref().map(|s| s.as_str()), Some("R"));
        assert_eq!(j.expire_s, 3599);
        let e = analyser_jetons(br#"{"error":"invalid_grant","error_description":"expired"}"#)
            .unwrap_err();
        assert!(crate::superviseur::est_erreur_auth(&e));
        assert!(analyser_jetons(b"<html>").is_err());
    }
}
