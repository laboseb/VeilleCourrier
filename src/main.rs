//! VeilleCourrier — alerte discrète de nouveaux courriers pour Windows 10/11.
//!
//! Un seul exécutable :
//! - sans argument : le résident (zone de notification + alertes) ;
//! - `--reglages` : la fenêtre de réglages ;
//! - `--reglages --aide` : la fenêtre de réglages ouverte sur l'aide ;
//! - `--reglages --logiciel` : la fenêtre de réglages en rendu logiciel (cartes graphiques récalcitrantes) ;
//! - `--diagnostic` : liste des cartes graphiques dans le journal.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
// Faux positif de Clippy sur thread_local! dont l'initialiseur est déjà `const`.
#![allow(clippy::missing_const_for_thread_local)]

mod aide;
mod charte;
mod config;
mod ews;
mod expediteur;
mod http;
mod imap;
mod journal;
mod lang;
mod maj;
mod net;
mod oauth;
mod secrets;
mod superviseur;
mod tableau;

mod reglages;
mod rendu;
#[cfg(windows)]
mod win;
// Hors Windows : substituts permettant de compiler et vérifier la fenêtre des réglages (tests).
#[cfg(not(windows))]
#[path = "win_stub.rs"]
mod win;

fn main() {
    #[cfg(windows)]
    win::principal();
    #[cfg(not(windows))]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.iter().any(|a| a == "--reglages") {
            let mode = if args.iter().any(|a| a == rendu::ARG_LOGICIEL) {
                rendu::Mode::Logiciel
            } else {
                rendu::Mode::Normal
            };
            reglages::lancer(args.iter().any(|a| a == "--aide"), mode);
        } else if args.iter().any(|a| a == "--diagnostic") {
            for c in rendu::inventaire() {
                println!("{c}");
            }
        } else {
            eprintln!("VeilleCourrier fonctionne sous Windows 10 et 11.");
        }
    }
}
