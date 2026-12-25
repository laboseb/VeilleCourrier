//! Requêtes HTTPS par WinHTTP (pile réseau de Windows).
//!
//! Avantages : magasin de certificats Windows, proxy système (y compris PAC),
//! identification intégrée Kerberos/NTLM pour Exchange sans stocker de mot de passe.

use anyhow::Result;
use zeroize::Zeroizing;

use crate::config::General;

pub enum AuthHttp {
    Aucune,
    /// Session Windows courante (Negotiate/Kerberos, sinon NTLM).
    Windows,
    /// Identifiant et mot de passe (NTLM/Negotiate, ou Basic sur TLS).
    Identifiants(String, Zeroizing<String>),
}

pub struct Reponse {
    pub statut: u16,
    pub corps: Vec<u8>,
}

#[cfg(not(windows))]
pub fn requete(
    _m: &str,
    _u: &str,
    _e: &[(&str, &str)],
    _c: &[u8],
    _a: &AuthHttp,
    _g: &General,
    _t: u32,
) -> Result<Reponse> {
    anyhow::bail!("HTTP disponible uniquement sous Windows")
}

#[cfg(windows)]
pub use imp::{proxy_ie, requete};

#[cfg(windows)]
mod imp {
    use super::*;
    use anyhow::{Context, anyhow, bail};
    use core::ffi::c_void;
    use windows::Win32::Networking::WinHttp::*;
    use windows::core::{HSTRING, PCWSTR};

    const TAILLE_MAX: usize = 64 * 1024 * 1024;

    struct Poignee(*mut c_void);

    impl Poignee {
        fn verifier(p: *mut c_void, quoi: &str) -> Result<Self> {
            if p.is_null() {
                Err(anyhow!(windows::core::Error::from_thread())).context(quoi.to_string())
            } else {
                Ok(Poignee(p))
            }
        }
    }

    impl Drop for Poignee {
        fn drop(&mut self) {
            // SAFETY : poignée WinHTTP valide, fermée une seule fois.
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }

    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    /// Proxy déclaré dans les paramètres Internet de Windows : (proxy, contournement).
    pub fn proxy_ie() -> Option<(String, String)> {
        let mut cfg = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default();
        // SAFETY : structure de sortie fournie ; les chaînes sont libérées par GlobalFree.
        unsafe {
            WinHttpGetIEProxyConfigForCurrentUser(&mut cfg).ok()?;
            let lire = |p: windows::core::PWSTR| -> String {
                if p.is_null() {
                    String::new()
                } else {
                    let s = p.to_string().unwrap_or_default();
                    let _ = windows::Win32::Foundation::GlobalFree(Some(
                        windows::Win32::Foundation::HGLOBAL(p.0 as _),
                    ));
                    s
                }
            };
            let proxy = lire(cfg.lpszProxy);
            let contournement = lire(cfg.lpszProxyBypass);
            let _ = lire(cfg.lpszAutoConfigUrl);
            (!proxy.is_empty()).then_some((proxy, contournement))
        }
    }

    pub fn requete(
        methode: &str,
        url: &str,
        entetes: &[(&str, &str)],
        corps: &[u8],
        auth: &AuthHttp,
        general: &General,
        delai_ms: u32,
    ) -> Result<Reponse> {
        let u = url::Url::parse(url).with_context(|| format!("URL invalide : {url}"))?;
        if u.scheme() != "https" {
            bail!("seules les adresses https:// sont acceptées");
        }
        let hote = u
            .host_str()
            .ok_or_else(|| anyhow!("URL sans serveur"))?
            .to_string();
        let port = u.port_or_known_default().unwrap_or(443);
        let mut chemin = u.path().to_string();
        if let Some(q) = u.query() {
            chemin.push('?');
            chemin.push_str(q);
        }
        let agent = HSTRING::from(format!("VeilleCourrier/{}", crate::config::VERSION));

        // SAFETY : appels WinHTTP avec chaînes UTF-16 vivantes pendant l'appel et poignées fermées par Drop.
        unsafe {
            let session = match general.proxy {
                crate::config::ModeProxy::Aucun => WinHttpOpen(
                    &agent,
                    WINHTTP_ACCESS_TYPE_NO_PROXY,
                    PCWSTR::null(),
                    PCWSTR::null(),
                    0,
                ),
                crate::config::ModeProxy::Systeme => WinHttpOpen(
                    &agent,
                    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                    PCWSTR::null(),
                    PCWSTR::null(),
                    0,
                ),
                crate::config::ModeProxy::Manuel => {
                    let p = HSTRING::from(format!(
                        "{}:{}",
                        general.proxy_hote.trim(),
                        general.proxy_port
                    ));
                    WinHttpOpen(
                        &agent,
                        WINHTTP_ACCESS_TYPE_NAMED_PROXY,
                        &p,
                        &HSTRING::from("<local>"),
                        0,
                    )
                }
            };
            let session = Poignee::verifier(session, "ouverture WinHTTP")?;
            let d = delai_ms.min(i32::MAX as u32) as i32;
            let _ = WinHttpSetTimeouts(session.0, d, d, d, d);

            let connexion = Poignee::verifier(
                WinHttpConnect(session.0, &HSTRING::from(hote.as_str()), port, 0),
                "connexion au serveur",
            )?;
            let req = Poignee::verifier(
                WinHttpOpenRequest(
                    connexion.0,
                    &HSTRING::from(methode),
                    &HSTRING::from(chemin.as_str()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    core::ptr::null(),
                    WINHTTP_FLAG_SECURE,
                ),
                "création de la requête",
            )?;
            if matches!(auth, AuthHttp::Windows) {
                // Autorise l'envoi automatique des identifiants de session (intranet et Internet).
                let niveau = WINHTTP_AUTOLOGON_SECURITY_LEVEL_LOW.to_ne_bytes();
                let _ =
                    WinHttpSetOption(Some(req.0), WINHTTP_OPTION_AUTOLOGON_POLICY, Some(&niveau));
            }

            let mut txt_entetes = String::new();
            for (k, v) in entetes {
                txt_entetes.push_str(&format!("{k}: {v}\r\n"));
            }
            let h16 = utf16(&txt_entetes);
            let mut identifiants_envoyes = false;

            for _ in 0..4 {
                WinHttpSendRequest(
                    req.0,
                    if h16.is_empty() { None } else { Some(&h16) },
                    if corps.is_empty() {
                        None
                    } else {
                        Some(corps.as_ptr() as *const c_void)
                    },
                    corps.len() as u32,
                    corps.len() as u32,
                    0,
                )
                .with_context(|| format!("envoi de la requête vers {hote}"))?;
                WinHttpReceiveResponse(req.0, core::ptr::null_mut())
                    .with_context(|| format!("réponse de {hote}"))?;

                let mut statut: u32 = 0;
                let mut taille = std::mem::size_of::<u32>() as u32;
                WinHttpQueryHeaders(
                    req.0,
                    WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                    PCWSTR::null(),
                    Some(&mut statut as *mut u32 as *mut c_void),
                    &mut taille,
                    core::ptr::null_mut(),
                )
                .context("lecture du code HTTP")?;

                if statut == 401 && !identifiants_envoyes && !matches!(auth, AuthHttp::Aucune) {
                    let (mut prises, mut premiere, mut cible) = (0u32, 0u32, 0u32);
                    if WinHttpQueryAuthSchemes(req.0, &mut prises, &mut premiere, &mut cible)
                        .is_ok()
                    {
                        let schema = if prises & WINHTTP_AUTH_SCHEME_NEGOTIATE.0 != 0 {
                            WINHTTP_AUTH_SCHEME_NEGOTIATE.0
                        } else if prises & WINHTTP_AUTH_SCHEME_NTLM.0 != 0 {
                            WINHTTP_AUTH_SCHEME_NTLM.0
                        } else if prises & WINHTTP_AUTH_SCHEME_BASIC.0 != 0
                            && matches!(auth, AuthHttp::Identifiants(..))
                        {
                            WINHTTP_AUTH_SCHEME_BASIC.0
                        } else {
                            0
                        };
                        if schema != 0 {
                            vider(&req)?;
                            match auth {
                                AuthHttp::Windows => {
                                    WinHttpSetCredentials(
                                        req.0,
                                        cible,
                                        schema,
                                        PCWSTR::null(),
                                        PCWSTR::null(),
                                        core::ptr::null_mut(),
                                    )
                                    .context("identification Windows")?;
                                }
                                AuthHttp::Identifiants(u, p) => {
                                    let mut p16: Zeroizing<Vec<u16>> = Zeroizing::new(
                                        p.encode_utf16().chain(std::iter::once(0)).collect(),
                                    );
                                    WinHttpSetCredentials(
                                        req.0,
                                        cible,
                                        schema,
                                        &HSTRING::from(u.as_str()),
                                        PCWSTR(p16.as_ptr()),
                                        core::ptr::null_mut(),
                                    )
                                    .context("identification")?;
                                    p16.iter_mut().for_each(|c| *c = 0);
                                }
                                AuthHttp::Aucune => {}
                            }
                            identifiants_envoyes = true;
                            continue;
                        }
                    }
                }
                let corps = lire_corps(&req)?;
                return Ok(Reponse {
                    statut: statut as u16,
                    corps,
                });
            }
            bail!("trop d'échanges d'identification avec {hote}")
        }
    }

    /// Lit (et jette) le corps d'une réponse intermédiaire.
    unsafe fn vider(req: &Poignee) -> Result<()> {
        let _ = unsafe { lire_corps(req) }?;
        Ok(())
    }

    unsafe fn lire_corps(req: &Poignee) -> Result<Vec<u8>> {
        let mut tout = Vec::new();
        loop {
            let mut dispo: u32 = 0;
            unsafe { WinHttpQueryDataAvailable(req.0, &mut dispo) }
                .context("lecture de la réponse")?;
            if dispo == 0 {
                break;
            }
            let mut morceau = vec![0u8; dispo as usize];
            let mut lus: u32 = 0;
            unsafe { WinHttpReadData(req.0, morceau.as_mut_ptr() as *mut c_void, dispo, &mut lus) }
                .context("lecture de la réponse")?;
            if lus == 0 {
                break;
            }
            tout.extend_from_slice(&morceau[..lus as usize]);
            if tout.len() > TAILLE_MAX {
                bail!("réponse trop volumineuse");
            }
        }
        Ok(tout)
    }
}
