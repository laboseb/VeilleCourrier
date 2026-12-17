//! Carillon Windows et annonce vocale (SAPI), dans un fil dédié.

use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};

use windows::Win32::Media::Audio::*;
use windows::Win32::Media::Speech::*;
use windows::Win32::System::Com::*;
use windows::core::{HSTRING, w};

use crate::lang::Langue;

pub struct Annonce {
    pub texte: String,
    pub langue: Langue,
    pub volume: u8,
    pub carillon: bool,
    pub voix: bool,
}

fn canal() -> &'static std::sync::Mutex<Sender<Annonce>> {
    static C: OnceLock<std::sync::Mutex<Sender<Annonce>>> = OnceLock::new();
    C.get_or_init(|| {
        let (tx, rx) = channel::<Annonce>();
        std::thread::Builder::new()
            .name("voix".into())
            .spawn(move || {
                // SAFETY : COM initialisé pour ce fil ; objet SAPI utilisé dans ce fil uniquement.
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                    let mut voix: Option<ISpVoice> = None;
                    for a in rx {
                        if a.carillon {
                            let _ = PlaySoundW(
                                w!("Notification.Default"),
                                None,
                                SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
                            );
                        }
                        if !a.voix {
                            continue;
                        }
                        if a.carillon {
                            std::thread::sleep(std::time::Duration::from_millis(700));
                        }
                        if voix.is_none() {
                            voix = CoCreateInstance(&SpVoice, None, CLSCTX_ALL).ok();
                        }
                        let Some(v) = voix.as_ref() else {
                            crate::journal::erreur("synthèse vocale indisponible");
                            continue;
                        };
                        let _ = v.SetVolume(a.volume.min(100) as u16);
                        // Langue : 40C = français, 409 = anglais (voix choisie si installée).
                        let lcid = if a.langue == Langue::En { "409" } else { "40C" };
                        let xml = format!(
                            "<voice optional=\"Language={lcid}\">{}</voice>",
                            echapper_xml(&a.texte)
                        );
                        let drapeaux = (SPF_IS_XML.0 | SPF_PURGEBEFORESPEAK.0) as u32;
                        if v.Speak(&HSTRING::from(xml), drapeaux, None).is_err() {
                            let _ = v.Speak(
                                &HSTRING::from(a.texte.as_str()),
                                SPF_IS_NOT_XML.0 as u32,
                                None,
                            );
                        }
                    }
                }
            })
            .expect("fil de synthèse vocale");
        std::sync::Mutex::new(tx)
    })
}

fn echapper_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Joue le carillon et/ou prononce l'annonce, sans bloquer.
pub fn annoncer(a: Annonce) {
    if !a.carillon && !a.voix {
        return;
    }
    if let Ok(tx) = canal().lock() {
        let _ = tx.send(a);
    }
}
