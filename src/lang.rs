//! Langue de l'interface (FR / EN).
//!
//! Chaque texte est écrit à l'endroit où il sert, dans les deux langues :
//! `tr("Bonjour", "Hello")`. La langue active est globale au processus.

use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

static ANGLAIS: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Langue {
    #[default]
    Fr,
    En,
}

pub fn definir(l: Langue) {
    ANGLAIS.store(l == Langue::En, Ordering::Relaxed);
}

pub fn actuelle() -> Langue {
    if ANGLAIS.load(Ordering::Relaxed) {
        Langue::En
    } else {
        Langue::Fr
    }
}

/// Renvoie le texte dans la langue active.
pub fn tr(fr: &'static str, en: &'static str) -> &'static str {
    if ANGLAIS.load(Ordering::Relaxed) {
        en
    } else {
        fr
    }
}

/// Variante pour des textes construits (format!).
pub fn trs(fr: String, en: String) -> String {
    if ANGLAIS.load(Ordering::Relaxed) {
        en
    } else {
        fr
    }
}
