//! Substituts hors Windows : uniquement pour compiler et vérifier visuellement
//! la fenêtre des réglages pendant le développement. Aucun effet réel.

#[path = "win/icone.rs"]
pub mod icone;

pub mod systeme {
    pub const WM_APP_RECHARGER: u32 = 0;
    pub const WM_APP_APERCU: u32 = 0;
    pub const WM_APP_MAJ_RECHERCHER: u32 = 0;
    pub fn fenetre_resident() -> Option<()> {
        Some(())
    }
    pub fn poster_resident(_m: u32) -> bool {
        true
    }
    pub fn ouvrir(_c: &str) {}
    pub fn lancer(_a: &[&str]) {}
    pub fn message(t: &str, m: &str, _e: bool) {
        eprintln!("{t} : {m}");
    }
    pub fn instance_unique(_n: &str) -> Option<()> {
        Some(())
    }
    pub fn liberer(_h: ()) {}
    pub fn demarrage_auto(_a: bool) {}
    pub fn windows_sombre() -> bool {
        true
    }
}

pub mod voix {
    pub struct Annonce {
        pub texte: String,
        pub langue: crate::lang::Langue,
        pub volume: u8,
        pub carillon: bool,
        pub voix: bool,
    }
    pub fn annoncer(_a: Annonce) {}
}
