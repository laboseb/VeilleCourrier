//! Connexions réseau sortantes : TCP (direct ou tunnel HTTP CONNECT) puis TLS.
//! TLS obligatoire, certificat toujours vérifié (magasin Windows + autorités publiques).

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls;

use crate::config::{General, ModeProxy};

pub const DELAI_CONNEXION: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proxy {
    Direct,
    Http {
        hote: String,
        port: u16,
        contournement: Vec<String>,
    },
}

impl Proxy {
    /// Proxy à utiliser pour joindre `cible`.
    pub fn pour(&self, cible: &str) -> Option<(&str, u16)> {
        match self {
            Proxy::Direct => None,
            Proxy::Http {
                hote,
                port,
                contournement,
            } => {
                if contournement
                    .iter()
                    .any(|m| correspond_contournement(m, cible))
                {
                    None
                } else {
                    Some((hote.as_str(), *port))
                }
            }
        }
    }
}

/// Détermine le proxy d'après la configuration.
pub fn resoudre_proxy(g: &General) -> Proxy {
    match g.proxy {
        ModeProxy::Aucun => Proxy::Direct,
        ModeProxy::Manuel => {
            if g.proxy_hote.trim().is_empty() {
                Proxy::Direct
            } else {
                Proxy::Http {
                    hote: g.proxy_hote.trim().to_string(),
                    port: g.proxy_port,
                    contournement: vec!["<local>".into()],
                }
            }
        }
        ModeProxy::Systeme => proxy_systeme().unwrap_or(Proxy::Direct),
    }
}

#[cfg(windows)]
fn proxy_systeme() -> Option<Proxy> {
    let (proxy, contournement) = crate::http::proxy_ie()?;
    analyser_proxy_ie(&proxy, &contournement)
}

#[cfg(not(windows))]
fn proxy_systeme() -> Option<Proxy> {
    None
}

/// Analyse la chaîne de proxy Windows : « hote:port » ou « http=h:p;https=h:p ».
pub fn analyser_proxy_ie(proxy: &str, contournement: &str) -> Option<Proxy> {
    let mut choisi: Option<&str> = None;
    for part in proxy
        .split([';', ' '])
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        match part.split_once('=') {
            Some((schema, val)) if schema.eq_ignore_ascii_case("https") => {
                choisi = Some(val);
                break;
            }
            Some((schema, val)) if schema.eq_ignore_ascii_case("http") && choisi.is_none() => {
                choisi = Some(val)
            }
            Some(_) => {}
            None => {
                if choisi.is_none() {
                    choisi = Some(part)
                }
            }
        }
    }
    let val = choisi?
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/');
    let (hote, port) = match val.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().ok()?),
        None => (val.to_string(), 80),
    };
    if hote.is_empty() {
        return None;
    }
    let contournement = contournement
        .split([';', ' ', ','])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    Some(Proxy::Http {
        hote,
        port,
        contournement,
    })
}

/// Motif de contournement Windows (« <local> », « *.exemple.fr », « 10.* »).
pub fn correspond_contournement(motif: &str, hote: &str) -> bool {
    let m = motif.trim().to_ascii_lowercase();
    let h = hote.trim().to_ascii_lowercase();
    if m == "<local>" {
        return !h.contains('.') || h == "127.0.0.1" || h == "localhost";
    }
    joker(&m, &h)
}

fn joker(motif: &str, texte: &str) -> bool {
    let (m, t): (Vec<char>, Vec<char>) = (motif.chars().collect(), texte.chars().collect());
    let (mut i, mut j, mut etoile, mut marque) = (0usize, 0usize, None::<usize>, 0usize);
    while j < t.len() {
        if i < m.len() && (m[i] == '?' || m[i] == t[j]) {
            i += 1;
            j += 1;
        } else if i < m.len() && m[i] == '*' {
            etoile = Some(i);
            marque = j;
            i += 1;
        } else if let Some(e) = etoile {
            i = e + 1;
            marque += 1;
            j = marque;
        } else {
            return false;
        }
    }
    while i < m.len() && m[i] == '*' {
        i += 1;
    }
    i == m.len()
}

/// Configuration TLS partagée.
fn config_tls() -> Arc<rustls::ClientConfig> {
    static CFG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    CFG.get_or_init(|| {
        let mut racines = rustls::RootCertStore::empty();
        racines.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        // Magasin Windows : autorités internes de l'établissement comprises.
        let natifs = rustls_native_certs::load_native_certs();
        let (ajoutes, _ignores) = racines.add_parsable_certificates(natifs.certs);
        crate::journal::info(&format!(
            "TLS : {ajoutes} autorités du magasin système chargées"
        ));
        // ring : compilation simple sous Windows (pas de CMake/NASM) ; TLS 1.2/1.3 classiques.
        #[allow(deprecated)]
        let fournisseur = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = rustls::ClientConfig::builder_with_provider(fournisseur)
            .with_safe_default_protocol_versions()
            .expect("versions TLS")
            .with_root_certificates(racines)
            .with_no_client_auth();
        Arc::new(cfg)
    })
    .clone()
}

fn regler_socket(s: &TcpStream) {
    let _ = s.set_nodelay(true);
    let ka = socket2::TcpKeepalive::new()
        .with_time(Duration::from_secs(60))
        .with_interval(Duration::from_secs(20));
    let _ = socket2::SockRef::from(s).set_tcp_keepalive(&ka);
}

/// Ouvre une connexion TCP vers hote:port, directement ou via un tunnel HTTP CONNECT.
pub async fn connecter_tcp(hote: &str, port: u16, proxy: &Proxy) -> Result<TcpStream> {
    match proxy.pour(hote) {
        None => {
            let s = tokio::time::timeout(DELAI_CONNEXION, TcpStream::connect((hote, port)))
                .await
                .map_err(|_| anyhow!("délai de connexion dépassé vers {hote}:{port}"))?
                .with_context(|| format!("connexion à {hote}:{port}"))?;
            regler_socket(&s);
            Ok(s)
        }
        Some((ph, pp)) => {
            let mut s = tokio::time::timeout(DELAI_CONNEXION, TcpStream::connect((ph, pp)))
                .await
                .map_err(|_| anyhow!("délai de connexion dépassé vers le proxy {ph}:{pp}"))?
                .with_context(|| format!("connexion au proxy {ph}:{pp}"))?;
            regler_socket(&s);
            let cible = if hote.contains(':') {
                format!("[{hote}]:{port}")
            } else {
                format!("{hote}:{port}")
            };
            let req = format!(
                "CONNECT {cible} HTTP/1.1\r\nHost: {cible}\r\nProxy-Connection: Keep-Alive\r\n\r\n"
            );
            s.write_all(req.as_bytes()).await?;
            let reponse = tokio::time::timeout(DELAI_CONNEXION, lire_entete_http(&mut s))
                .await
                .map_err(|_| anyhow!("le proxy ne répond pas"))??;
            let ligne = reponse.lines().next().unwrap_or("");
            let code = ligne.split_whitespace().nth(1).unwrap_or("");
            if code != "200" {
                if code == "407" {
                    bail!(
                        "le proxy exige une authentification (407) : utilisez un contournement ou le mode direct"
                    );
                }
                bail!("le proxy refuse le tunnel : {ligne}");
            }
            Ok(s)
        }
    }
}

/// Lit l'en-tête HTTP octet par octet (pour ne rien consommer au-delà).
async fn lire_entete_http(s: &mut TcpStream) -> Result<String> {
    let mut tampon = Vec::with_capacity(256);
    let mut octet = [0u8; 1];
    while !tampon.ends_with(b"\r\n\r\n") {
        if s.read(&mut octet).await? == 0 {
            bail!("connexion fermée par le proxy");
        }
        tampon.push(octet[0]);
        if tampon.len() > 16 * 1024 {
            bail!("réponse du proxy trop longue");
        }
    }
    Ok(String::from_utf8_lossy(&tampon).into_owned())
}

/// Connexion TLS complète (TCP + poignée de main, certificat vérifié).
pub async fn connecter_tls(hote: &str, port: u16, proxy: &Proxy) -> Result<TlsStream<TcpStream>> {
    let tcp = connecter_tcp(hote, port, proxy).await?;
    let nom = rustls::pki_types::ServerName::try_from(hote.to_string())
        .map_err(|_| anyhow!("nom de serveur invalide : {hote}"))?;
    let connecteur = TlsConnector::from(config_tls());
    let tls = tokio::time::timeout(DELAI_CONNEXION, connecteur.connect(nom, tcp))
        .await
        .map_err(|_| anyhow!("délai TLS dépassé vers {hote}"))?
        .with_context(|| format!("négociation TLS avec {hote} (certificat vérifié)"))?;
    Ok(tls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyse_proxy() {
        assert_eq!(
            analyser_proxy_ie("proxy.entreprise.local:3128", "<local>;*.entreprise.lan"),
            Some(Proxy::Http {
                hote: "proxy.entreprise.local".into(),
                port: 3128,
                contournement: vec!["<local>".into(), "*.entreprise.lan".into()]
            })
        );
        assert_eq!(
            analyser_proxy_ie("http=p1:80;https=p2:8443", ""),
            Some(Proxy::Http {
                hote: "p2".into(),
                port: 8443,
                contournement: vec![]
            })
        );
        assert_eq!(analyser_proxy_ie("socks=s:1080", ""), None);
        assert_eq!(analyser_proxy_ie("", ""), None);
    }

    #[test]
    fn contournement() {
        assert!(correspond_contournement("<local>", "intranet"));
        assert!(!correspond_contournement("<local>", "imap.gmail.com"));
        assert!(correspond_contournement(
            "*.entreprise.lan",
            "msg.entreprise.lan"
        ));
        assert!(correspond_contournement("10.*", "10.128.0.73"));
        assert!(!correspond_contournement("10.*", "110.1.1.1"));
        let p = Proxy::Http {
            hote: "p".into(),
            port: 1,
            contournement: vec!["*.lan".into()],
        };
        assert_eq!(p.pour("a.lan"), None);
        assert_eq!(p.pour("imap.gmail.com"), Some(("p", 1)));
    }
}
