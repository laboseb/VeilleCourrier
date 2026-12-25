//! Fenêtre de réglages (egui), charte bleu nuit et or.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, RichText, Stroke, Vec2};

use crate::aide::{self, Bloc};
use crate::charte::{self, Rgb};
use crate::config::{
    self, Auth, Coin, Compte, Config, Cote, ModeExpediteur, ModeProxy, ModeSurveillance, Protocole,
    StyleAlerte, Theme,
};
use crate::lang::{self, Langue, tr, trs};
use crate::rendu;
use crate::secrets::{self, Genre};
use crate::win::systeme;

fn c32(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Couleurs de la fenêtre des réglages selon le thème (bleu nuit ou ivoire).
#[derive(Clone, Copy)]
struct Couleurs {
    or: Color32,
    or_pale: Color32,
    doux: Color32,
    rouge: Color32,
    vert: Color32,
    fond: Color32,
    surface: Color32,
    bord: Color32,
    texte: Color32,
    sur_or: Color32,
    encadre: Color32,
    encadre_bord: Color32,
    code: Color32,
    gras: Color32,
    ok_fond: Color32,
    ko_fond: Color32,
}

const NUIT: Couleurs = Couleurs {
    or: Color32::from_rgb(0xF2, 0xA9, 0x3B),
    or_pale: Color32::from_rgb(0xF7, 0xD0, 0x8A),
    doux: Color32::from_rgb(0xA9, 0xB4, 0xCC),
    rouge: Color32::from_rgb(0xF0, 0x6B, 0x5B),
    vert: Color32::from_rgb(0x7F, 0xD1, 0x9B),
    fond: Color32::from_rgb(0x0B, 0x16, 0x30),
    surface: Color32::from_rgb(0x13, 0x22, 0x4A),
    bord: Color32::from_rgb(0x2A, 0x3F, 0x73),
    texte: Color32::from_rgb(0xEE, 0xF1, 0xF7),
    sur_or: Color32::from_rgb(0x0B, 0x16, 0x30),
    encadre: Color32::from_rgb(0x15, 0x24, 0x4C),
    encadre_bord: Color32::from_rgb(0x8A, 0x6A, 0x2E),
    code: Color32::from_rgb(0x07, 0x0F, 0x22),
    gras: Color32::WHITE,
    ok_fond: Color32::from_rgb(0x12, 0x33, 0x2A),
    ko_fond: Color32::from_rgb(0x3A, 0x18, 0x1C),
};

const IVOIRE: Couleurs = Couleurs {
    or: Color32::from_rgb(0xA8, 0x63, 0x12),
    or_pale: Color32::from_rgb(0x0B, 0x16, 0x30),
    doux: Color32::from_rgb(0x4A, 0x57, 0x78),
    rouge: Color32::from_rgb(0xB4, 0x2B, 0x1E),
    vert: Color32::from_rgb(0x1E, 0x7A, 0x45),
    fond: Color32::from_rgb(0xFB, 0xF7, 0xEE),
    surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    bord: Color32::from_rgb(0xD9, 0xC6, 0x9A),
    texte: Color32::from_rgb(0x0B, 0x16, 0x30),
    sur_or: Color32::from_rgb(0x0B, 0x16, 0x30),
    encadre: Color32::from_rgb(0xF5, 0xE9, 0xCF),
    encadre_bord: Color32::from_rgb(0xC8, 0x91, 0x3A),
    code: Color32::from_rgb(0xF2, 0xEA, 0xD8),
    gras: Color32::from_rgb(0x0B, 0x16, 0x30),
    ok_fond: Color32::from_rgb(0xDC, 0xF0, 0xE2),
    ko_fond: Color32::from_rgb(0xF8, 0xDE, 0xDA),
};

static CLAIR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn k() -> Couleurs {
    if CLAIR.load(std::sync::atomic::Ordering::Relaxed) {
        IVOIRE
    } else {
        NUIT
    }
}

fn est_clair(t: Theme) -> bool {
    match t {
        Theme::Nuit => false,
        Theme::Clair => true,
        Theme::Auto => !systeme::windows_sombre(),
    }
}

const NUANCIER: [Rgb; 10] = [
    [0xE2, 0x4B, 0x4A],
    [0xE8, 0x89, 0x2B],
    [0xF2, 0xA9, 0x3B],
    [0x63, 0x99, 0x22],
    [0x1D, 0x9E, 0x75],
    [0x37, 0x8A, 0xDD],
    [0x18, 0x5F, 0xA5],
    [0x7F, 0x77, 0xDD],
    [0xD4, 0x53, 0x7E],
    [0x87, 0x87, 0x87],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Onglet {
    Comptes,
    Affichage,
    Son,
    Silence,
    Confidentialite,
    General,
    Aide,
}

impl Onglet {
    const TOUS: [Onglet; 7] = [
        Onglet::Comptes,
        Onglet::Affichage,
        Onglet::Son,
        Onglet::Silence,
        Onglet::Confidentialite,
        Onglet::General,
        Onglet::Aide,
    ];
    fn libelle(self) -> &'static str {
        match self {
            Onglet::Comptes => tr("Comptes", "Accounts"),
            Onglet::Affichage => tr("Affichage", "Display"),
            Onglet::Son => tr("Son", "Sound"),
            Onglet::Silence => tr("Silence", "Quiet times"),
            Onglet::Confidentialite => tr("Confidentialité", "Privacy"),
            Onglet::General => tr("Général", "General"),
            Onglet::Aide => tr("Aide", "Help"),
        }
    }
}

struct Edition {
    index: Option<usize>,
    compte: Compte,
    mdp: String,
    secret_client: String,
    dossiers: String,
    vip: String,
    ignores: String,
    erreurs: Vec<String>,
}

impl Edition {
    fn nouvelle(index: Option<usize>, c: Compte) -> Self {
        Edition {
            index,
            dossiers: c.dossiers.join(", "),
            vip: c.vip.join("\n"),
            ignores: c.ignores.join("\n"),
            compte: c,
            mdp: String::new(),
            secret_client: String::new(),
            erreurs: Vec::new(),
        }
    }

    /// Recopie les champs texte dans le compte.
    fn appliquer_textes(&mut self) {
        let liste = |s: &str, sep: &[char]| {
            s.split(sep)
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(String::from)
                .collect::<Vec<_>>()
        };
        self.compte.dossiers = liste(&self.dossiers, &[',', ';', '\n']);
        self.compte.vip = liste(&self.vip, &['\n', ';']);
        self.compte.ignores = liste(&self.ignores, &['\n', ';']);
        self.compte.lettre = self.compte.lettre.chars().take(1).collect();
    }

    /// Enregistre immédiatement les secrets saisis (chiffrés DPAPI), puis efface les champs.
    fn enregistrer_secrets(&mut self) -> Result<(), String> {
        use zeroize::Zeroize;
        if !self.mdp.is_empty() {
            let r = secrets::ecrire(&self.compte.id, Genre::MotDePasse, self.mdp.trim());
            self.mdp.zeroize();
            r.map_err(|e| e.to_string())?;
        }
        if !self.secret_client.is_empty() {
            let r = secrets::ecrire(
                &self.compte.id,
                Genre::SecretClientOauth,
                self.secret_client.trim(),
            );
            self.secret_client.zeroize();
            r.map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

type Resultats = Arc<Mutex<HashMap<String, Result<String, String>>>>;

/// Recherche de mise à jour lancée depuis l'onglet Général.
#[derive(Clone, Default)]
enum EtatMaj {
    #[default]
    Rien,
    EnCours,
    AJour(String),
    Disponible(String),
    Erreur(String),
}

struct Appli {
    cfg: Config,
    origine: Config,
    onglet: Onglet,
    edition: Option<Edition>,
    suppression: Option<usize>,
    message: Option<(String, bool)>,
    tests: Resultats,
    tests_en_cours: Arc<Mutex<Vec<String>>>,
    oauth: Arc<Mutex<Option<Result<(), String>>>>,
    oauth_en_cours: bool,
    maj: Arc<Mutex<EtatMaj>>,
    resident: bool,
    verif_resident: f64,
    fermeture: bool,
    fermer_ok: bool,
}

/// Code de sortie : la fenêtre n'a pas pu s'ouvrir (le lanceur réessaie en rendu logiciel).
pub const SORTIE_ECHEC_GRAPHIQUE: i32 = 2;
/// Code de sortie : aucune image au bout du délai (pilote bloqué).
pub const SORTIE_BLOQUE: i32 = 3;
/// Code de sortie : panique avant l'affichage.
pub const SORTIE_PANIQUE: i32 = 4;

/// Ouvre la fenêtre des réglages dans ce processus.
/// Sous Windows, c'est le lanceur (`win::lanceur`) qui l'appelle dans un processus
/// fils, surveille sa sortie et réessaie en rendu logiciel si besoin.
pub fn lancer(aide: bool, mode: rendu::Mode) {
    rendu::installer_relais();
    crate::journal::info(&format!(
        "réglages : ouverture de la fenêtre (rendu {mode:?})"
    ));
    surveiller_demarrage(mode);
    let ch = Config::charger();
    lang::definir(ch.config.langue);
    let icone = {
        let t = 64usize;
        let bgra = crate::win::icone::pixels(
            t,
            crate::win::icone::Pastille::Couleur(charte::OR_ORANGE),
            false,
        );
        let mut rgba = bgra.clone();
        for p in rgba.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        egui::IconData {
            rgba,
            width: t as u32,
            height: t as u32,
        }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(titre_fenetre(ch.config.langue))
            .with_inner_size([1000.0, 720.0])
            .with_min_inner_size([780.0, 560.0])
            .with_icon(Arc::new(icone)),
        wgpu_options: rendu::configuration(mode),
        ..Default::default()
    };
    let avertissement = ch.avertissement.clone();
    let cfg = ch.config;
    let r = eframe::run_native(
        "VeilleCourrier",
        options,
        Box::new(move |cc| {
            installer_style(&cc.egui_ctx);
            appliquer_theme(&cc.egui_ctx, cfg.affichage.theme);
            #[allow(unused_mut)]
            let mut appli = Box::new(Appli {
                origine: cfg.clone(),
                cfg,
                onglet: if aide { Onglet::Aide } else { Onglet::Comptes },
                edition: None,
                suppression: None,
                message: avertissement.map(|a| (a, true)),
                tests: Arc::default(),
                tests_en_cours: Arc::default(),
                oauth: Arc::default(),
                oauth_en_cours: false,
                maj: Arc::default(),
                resident: systeme::fenetre_resident().is_some(),
                verif_resident: 0.0,
                fermeture: false,
                fermer_ok: false,
            });
            #[cfg(not(windows))]
            demo(&mut appli);
            Ok(appli)
        }),
    );
    if let Err(e) = r {
        crate::journal::erreur(&format!("réglages ({mode:?}) : {e}"));
        if !rendu::premiere_image() {
            std::process::exit(SORTIE_ECHEC_GRAPHIQUE);
        }
        echec(&e.to_string());
    }
}

/// Message d'échec définitif, avec le chemin du journal.
pub fn echec(detail: &str) {
    systeme::message(
        "VeilleCourrier",
        &trs(
            format!(
                "La fenêtre des réglages n'a pas pu s'ouvrir, y compris en rendu logiciel.\n\nDétail : {detail}\n\nJournal à transmettre :\n{}\n\nVous pouvez aussi modifier le fichier :\n{}",
                crate::journal::chemin().display(),
                config::chemin_config().display()
            ),
            format!(
                "The settings window could not open, software rendering included.\n\nDetail: {detail}\n\nLog to send:\n{}\n\nYou can also edit the file:\n{}",
                crate::journal::chemin().display(),
                config::chemin_config().display()
            ),
        ),
        true,
    );
}

/// Garde-fou : si la fenêtre n'a rien affiché au bout de 20 s (pilote bloqué),
/// on consigne l'incident et on quitte ; le lanceur passe alors au rendu logiciel.
fn surveiller_demarrage(mode: rendu::Mode) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(20));
        if rendu::premiere_image() {
            return;
        }
        crate::journal::erreur(&format!(
            "réglages ({mode:?}) : aucune image après 20 s, pilote graphique bloqué"
        ));
        std::process::exit(SORTIE_BLOQUE);
    });
}

/// Met au premier plan la fenêtre de réglages déjà ouverte.
#[cfg(windows)]
pub fn premier_plan() -> bool {
    let mut trouve = false;
    // SAFETY : recherche de fenêtre par titre.
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::*;
        for titre in [titre_fenetre(Langue::Fr), titre_fenetre(Langue::En)] {
            if let Ok(h) = FindWindowW(
                windows::core::PCWSTR::null(),
                &windows::core::HSTRING::from(titre),
            ) && !h.is_invalid()
            {
                let _ = ShowWindow(h, SW_RESTORE);
                let _ = SetForegroundWindow(h);
                trouve = true;
            }
        }
    }
    trouve
}

/// Vérification visuelle hors Windows : onglet, éditeur et résultat de test imposés par variables d'environnement.
#[cfg(not(windows))]
fn demo(a: &mut Appli) {
    if let Ok(o) = std::env::var("VC_ONGLET") {
        a.onglet = Onglet::TOUS
            .into_iter()
            .find(|x| x.libelle().to_lowercase().starts_with(&o))
            .unwrap_or(Onglet::Comptes);
    }
    if let Some(c) = a.cfg.comptes.first()
        && let Ok(mut m) = a.tests.lock()
    {
        m.insert(
            c.id.clone(),
            Ok(tr(
                "« INBOX » : 14959 message(s)\nIDLE (alerte immédiate) disponible.",
                "\"INBOX\": 14959 message(s)\nIDLE (instant alert) available.",
            )
            .into()),
        );
    }
    if let Some(c) = a.cfg.comptes.get(3)
        && let Ok(mut m) = a.tests.lock()
    {
        m.insert(
            c.id.clone(),
            Err(tr(
                "identification refusée : [AUTHENTICATIONFAILED] Invalid credentials",
                "sign-in refused: [AUTHENTICATIONFAILED] Invalid credentials",
            )
            .into()),
        );
    }
    if std::env::var("VC_EDITION").is_ok() {
        a.edition = Some(Edition::nouvelle(Some(0), a.cfg.comptes[0].clone()));
    }
    if std::env::var("VC_MAJ").is_ok() {
        a.lancer_recherche_maj();
    }
    if std::env::var("VC_MESSAGE").is_ok() {
        a.message = Some(("Réglages enregistrés et appliqués.".into(), false));
    }
}

/// Choix d'un fichier (export / import).
fn choisir_fichier(enregistrer: bool) -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    {
        let d = rfd::FileDialog::new().add_filter("TOML", &["toml"]);
        if enregistrer {
            d.set_file_name("VeilleCourrier.toml").save_file()
        } else {
            d.pick_file()
        }
    }
    #[cfg(not(windows))]
    {
        let _ = enregistrer;
        None
    }
}

fn titre_fenetre(l: Langue) -> &'static str {
    match l {
        Langue::Fr => "VeilleCourrier — Réglages",
        Langue::En => "VeilleCourrier — Settings",
    }
}

fn installer_style(ctx: &egui::Context) {
    // Polices Windows (Segoe UI) si présentes, pour un rendu net et familier.
    let mut polices = egui::FontDefinitions::default();
    let dossier = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let charger =
        |f: &str| std::fs::read(std::path::Path::new(&dossier).join("Fonts").join(f)).ok();
    if let Some(d) = charger("segoeui.ttf") {
        polices
            .font_data
            .insert("segoe".into(), Arc::new(egui::FontData::from_owned(d)));
        polices
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
    }
    // Symboles (↑ ↓ ● ◆ ✕…) absents de Segoe UI : police de repli Segoe UI Symbol.
    if let Some(d) = charger("seguisym.ttf") {
        polices
            .font_data
            .insert("symboles".into(), Arc::new(egui::FontData::from_owned(d)));
        let p = polices
            .families
            .entry(FontFamily::Proportional)
            .or_default();
        let rang = if p.first().map(|f| f == "segoe").unwrap_or(false) {
            1
        } else {
            0
        };
        p.insert(rang, "symboles".into());
    }
    let titre: Arc<str> = Arc::from("titre");
    let mut famille_titre = Vec::new();
    for f in ["seguisb.ttf", "segoeuib.ttf"] {
        if let Some(d) = charger(f) {
            polices
                .font_data
                .insert("titre".into(), Arc::new(egui::FontData::from_owned(d)));
            famille_titre.push("titre".to_string());
            break;
        }
    }
    famille_titre.extend(
        polices
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default(),
    );
    polices
        .families
        .insert(FontFamily::Name(titre), famille_titre);
    ctx.set_fonts(polices);

    // egui garde un style par thème (clair / sombre) : on règle les deux.
    let regler = |s: &mut egui::Style| {
        s.spacing.item_spacing = Vec2::new(10.0, 8.0);
        s.spacing.button_padding = Vec2::new(12.0, 5.0);
        s.spacing.interact_size.y = 26.0;
        s.spacing.slider_width = 260.0;
        s.spacing.combo_width = 260.0;
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(14.5));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.5));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(
            egui::TextStyle::Heading,
            FontId::new(22.0, FontFamily::Name("titre".into())),
        );
    };
    ctx.style_mut_of(egui::Theme::Dark, regler);
    ctx.style_mut_of(egui::Theme::Light, regler);
}

/// Applique le thème (bleu nuit et or, ou ivoire et bleu nuit) à la fenêtre des réglages.
fn appliquer_theme(ctx: &egui::Context, theme: Theme) {
    let clair = est_clair(theme);
    CLAIR.store(clair, std::sync::atomic::Ordering::Relaxed);
    let c = k();
    let mut v = if clair {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.panel_fill = c.fond;
    v.window_fill = c.surface;
    v.window_stroke = Stroke::new(1.0, c.bord);
    v.extreme_bg_color = if clair { Color32::WHITE } else { c.code };
    v.text_edit_bg_color = Some(if clair { Color32::WHITE } else { c.code });
    v.faint_bg_color = if clair {
        Color32::from_rgb(0xF5, 0xEF, 0xE1)
    } else {
        Color32::from_rgb(0x10, 0x1D, 0x3E)
    };
    v.hyperlink_color = c.or;
    v.override_text_color = Some(c.texte);
    v.selection.bg_fill = if clair {
        Color32::from_rgb(0xF2, 0xC9, 0x7E)
    } else {
        Color32::from_rgb(0x8A, 0x5E, 0x1C)
    };
    v.selection.stroke = Stroke::new(1.0, if clair { c.texte } else { c.or_pale });
    v.warn_fg_color = c.or;
    v.error_fg_color = c.rouge;
    let arrondi = CornerRadius::same(6);
    let (survol, actif, or_trait) = if clair {
        (
            Color32::from_rgb(0xF2, 0xEA, 0xD8),
            Color32::from_rgb(0xEC, 0xDD, 0xBB),
            Color32::from_rgb(0xC8, 0x91, 0x3A),
        )
    } else {
        (
            c32(charte::NUIT_SURVOL),
            Color32::from_rgb(0x26, 0x3B, 0x70),
            c32(charte::OR),
        )
    };
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = c.fond;
    w.noninteractive.weak_bg_fill = c.fond;
    w.noninteractive.bg_stroke = Stroke::new(1.0, c.bord);
    w.noninteractive.fg_stroke = Stroke::new(1.0, c.texte);
    // En ivoire, fond légèrement teinté pour que boutons et rails de curseurs restent visibles.
    let fond_widget = if clair {
        Color32::from_rgb(0xF3, 0xEA, 0xD6)
    } else {
        c.surface
    };
    for (wv, fond, trait_) in [
        (&mut w.inactive, fond_widget, c.bord),
        (&mut w.hovered, survol, Color32::from_rgb(0xC8, 0x91, 0x3A)),
        (&mut w.active, actif, or_trait),
        (&mut w.open, survol, or_trait),
    ] {
        wv.bg_fill = fond;
        wv.weak_bg_fill = fond;
        wv.bg_stroke = Stroke::new(1.0, trait_);
        wv.corner_radius = arrondi;
    }
    w.inactive.fg_stroke = Stroke::new(1.0, c.texte);
    w.hovered.fg_stroke = Stroke::new(1.5, if clair { c.texte } else { c.or_pale });
    w.active.fg_stroke = Stroke::new(1.5, c.or);
    // Thème egui forcé : sinon egui suivrait le mode clair/sombre de Windows et ignorerait ces couleurs.
    ctx.set_theme(if clair {
        egui::ThemePreference::Light
    } else {
        egui::ThemePreference::Dark
    });
    ctx.set_visuals(v);
}

fn titre(ui: &mut egui::Ui, t: &str) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(t)
            .family(FontFamily::Name("titre".into()))
            .size(18.0)
            .color(k().or),
    );
    ui.add_space(2.0);
}

fn note(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).size(12.5).color(k().doux));
}

/// Encadré « conseil » à filet doré.
fn encadre(ui: &mut egui::Ui, contenu: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(k().encadre)
        .stroke(Stroke::new(1.0, k().encadre_bord))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, contenu);
}

/// Or des boutons principaux et de l'onglet actif (identique dans les deux thèmes).
const OR_BOUTON: Color32 = Color32::from_rgb(0xF2, 0xA9, 0x3B);
const OR_BOUTON_BORD: Color32 = Color32::from_rgb(0xC8, 0x91, 0x3A);

fn bouton_or(ui: &mut egui::Ui, t: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(t).color(k().sur_or).strong())
            .fill(OR_BOUTON)
            .stroke(Stroke::new(1.0, OR_BOUTON_BORD)),
    )
}

/// Résultat d'un test : pastille « Test réussi » / « Échec » puis une ligne par information.
fn resultat_test(ui: &mut egui::Ui, r: &Result<String, String>, retrait: f32) {
    let (ok, texte) = match r {
        Ok(t) => (true, t.as_str()),
        Err(e) => (false, e.as_str()),
    };
    let couleur = if ok { k().vert } else { k().rouge };
    ui.horizontal_top(|ui| {
        ui.add_space(retrait);
        egui::Frame::new()
            .fill(if ok { k().ok_fond } else { k().ko_fond })
            .corner_radius(CornerRadius::same(4))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(if ok {
                        tr("Test réussi", "Test passed")
                    } else {
                        tr("Échec", "Failed")
                    })
                    .size(12.5)
                    .strong()
                    .color(couleur),
                );
            });
        ui.vertical(|ui| {
            for l in texte.lines().filter(|l| !l.trim().is_empty()) {
                ui.label(RichText::new(l).size(13.0).color(couleur));
            }
        });
    });
}

/// Point de couleur avec sa lettre.
fn point(ui: &mut egui::Ui, couleur: Rgb, lettre: &str, diametre: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(diametre), egui::Sense::hover());
    let p = ui.painter();
    p.circle(
        r.center(),
        diametre / 2.0 - 0.5,
        c32(couleur),
        Stroke::new(1.5, k().or_pale),
    );
    if !lettre.is_empty() {
        p.text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            lettre,
            FontId::proportional(diametre * 0.55),
            c32(charte::texte_sur(couleur)),
        );
    }
}

/// Logo : enveloppe dorée.
fn logo(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(34.0, 28.0), egui::Sense::hover());
    let p = ui.painter();
    let corps = egui::Rect::from_min_max(r.min + Vec2::new(1.0, 4.0), r.max - Vec2::new(1.0, 2.0));
    p.rect(
        corps,
        CornerRadius::same(4),
        k().surface,
        Stroke::new(2.0, k().or),
        egui::StrokeKind::Inside,
    );
    let a = corps.left_top() + Vec2::new(3.0, 3.0);
    let m = egui::pos2(corps.center().x, corps.center().y + 2.0);
    let b = corps.right_top() + Vec2::new(-3.0, 3.0);
    p.line_segment([a, m], Stroke::new(2.0, k().or));
    p.line_segment([m, b], Stroke::new(2.0, k().or));
    p.circle(
        corps.right_bottom() + Vec2::new(-2.0, -2.0),
        6.0,
        c32(charte::OR_ORANGE),
        Stroke::new(1.5, k().or_pale),
    );
}

impl eframe::App for Appli {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        rendu::marquer_premiere_image();
        let ctx = ui.ctx().clone();
        self.surveiller_fermeture(&ctx);
        let t = ctx.input(|i| i.time);
        if t - self.verif_resident > 2.0 {
            self.verif_resident = t;
            self.resident = systeme::fenetre_resident().is_some();
        }
        if !self
            .tests_en_cours
            .lock()
            .map(|v| v.is_empty())
            .unwrap_or(true)
            || self.oauth_en_cours
            || matches!(self.etat_maj(), EtatMaj::EnCours)
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
        if self.oauth_en_cours
            && let Ok(mut o) = self.oauth.lock()
            && let Some(r) = o.take()
        {
            self.oauth_en_cours = false;
            self.message = Some(match r {
                Ok(()) => (
                    tr(
                        "Compte OAuth2 connecté : jeton enregistré (chiffré).",
                        "OAuth2 account connected: token stored (encrypted).",
                    )
                    .into(),
                    false,
                ),
                Err(e) => (format!("OAuth2 : {e}"), true),
            });
        }

        egui::Panel::top("entete").exact_size(58.0).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(6.0);
                logo(ui);
                ui.label(
                    RichText::new("VeilleCourrier")
                        .family(FontFamily::Name("titre".into()))
                        .size(24.0)
                        .color(k().or),
                );
                ui.label(
                    RichText::new(format!("v{}", config::VERSION))
                        .size(12.0)
                        .color(k().doux),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    let avant = self.cfg.langue;
                    ui.selectable_value(&mut self.cfg.langue, Langue::En, "EN");
                    ui.selectable_value(&mut self.cfg.langue, Langue::Fr, "FR");
                    if self.cfg.langue != avant {
                        lang::definir(self.cfg.langue);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Title(
                            titre_fenetre(self.cfg.langue).into(),
                        ));
                    }
                });
            });
        });

        egui::Panel::bottom("pied").exact_size(52.0).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(6.0);
                let modifie = self.cfg != self.origine;
                if bouton_or(ui, tr("Enregistrer", "Save")).clicked() {
                    self.enregistrer();
                }
                if ui
                    .add_enabled(
                        modifie,
                        egui::Button::new(tr("Annuler les modifications", "Discard changes")),
                    )
                    .clicked()
                {
                    self.cfg = self.origine.clone();
                    lang::definir(self.cfg.langue);
                    appliquer_theme(&ctx, self.cfg.affichage.theme);
                    self.edition = None;
                }
                if modifie {
                    ui.label(
                        RichText::new(tr("● modifications non enregistrées", "● unsaved changes"))
                            .color(k().or)
                            .size(12.5),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    if self.resident {
                        ui.label(
                            RichText::new(tr("● Surveillance active", "● Watching"))
                                .color(k().vert),
                        );
                        if ui
                            .button(tr("Aperçu de l'alerte", "Preview alert"))
                            .clicked()
                        {
                            self.message = Some(self.apercu());
                        }
                    } else {
                        if ui
                            .button(tr("Démarrer la surveillance", "Start watching"))
                            .clicked()
                        {
                            systeme::lancer(&[]);
                        }
                        ui.label(
                            RichText::new(tr("● Surveillance arrêtée", "● Not watching"))
                                .color(k().rouge),
                        );
                    }
                });
            });
        });

        egui::Panel::left("onglets")
            .exact_size(178.0)
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(10.0);
                for o in Onglet::TOUS {
                    let choisi = self.onglet == o;
                    let texte = RichText::new(o.libelle()).size(15.5).color(if choisi {
                        k().sur_or
                    } else {
                        k().texte
                    });
                    let b = egui::Button::new(texte)
                        .fill(if choisi {
                            OR_BOUTON
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(if choisi {
                            Stroke::new(1.0, OR_BOUTON_BORD)
                        } else {
                            Stroke::NONE
                        })
                        .min_size(Vec2::new(160.0, 34.0));
                    if ui.add(b).clicked() {
                        self.onglet = o;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr(
                            "Aucun contenu de message\nn'est jamais téléchargé.",
                            "No message content\nis ever downloaded.",
                        ))
                        .size(11.5)
                        .color(k().doux),
                    );
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some((m, err)) = self.message.clone() {
                encadre(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&m).color(if err { k().rouge } else { k().vert }));
                        if ui.small_button("✕").clicked() {
                            self.message = None;
                        }
                    });
                });
                ui.add_space(6.0);
            }
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width(760.0);
                    match self.onglet {
                        Onglet::Comptes => {
                            if self.edition.is_some() {
                                self.ui_edition(ui);
                            } else {
                                self.ui_comptes(ui);
                            }
                        }
                        Onglet::Affichage => self.ui_affichage(ui),
                        Onglet::Son => self.ui_son(ui),
                        Onglet::Silence => self.ui_silence(ui),
                        Onglet::Confidentialite => self.ui_confidentialite(ui),
                        Onglet::General => self.ui_general(ui),
                        Onglet::Aide => ui_aide(ui),
                    }
                });
        });

        self.ui_suppression(&ctx);
        self.ui_fermeture(&ctx);
    }
}

impl Appli {
    fn surveiller_fermeture(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && !self.fermer_ok
            && (self.cfg != self.origine || self.edition.is_some())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.fermeture = true;
        }
    }

    fn ui_fermeture(&mut self, ctx: &egui::Context) {
        if !self.fermeture {
            return;
        }
        egui::Modal::new(egui::Id::unique("fermeture")).show(ctx, |ui| {
            ui.set_width(420.0);
            titre(ui, tr("Modifications non enregistrées", "Unsaved changes"));
            ui.label(tr(
                "Voulez-vous enregistrer avant de fermer ?",
                "Do you want to save before closing?",
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if bouton_or(ui, tr("Enregistrer", "Save")).clicked() {
                    self.edition = None;
                    if self.enregistrer() {
                        self.fermer_ok = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    self.fermeture = false;
                }
                if ui
                    .button(tr("Fermer sans enregistrer", "Close without saving"))
                    .clicked()
                {
                    self.fermer_ok = true;
                    self.fermeture = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if ui.button(tr("Annuler", "Cancel")).clicked() {
                    self.fermeture = false;
                }
            });
        });
    }

    fn enregistrer(&mut self) -> bool {
        if let Some(c) = self.cfg.comptes.iter().find(|c| !c.valider().is_empty()) {
            self.message = Some((
                trs(
                    format!("Le compte « {} » est incomplet.", c.nom),
                    format!("Account \"{}\" is incomplete.", c.nom),
                ),
                true,
            ));
            return false;
        }
        self.cfg.normaliser();
        match self.cfg.enregistrer() {
            Ok(()) => {
                let ids: Vec<&str> = self.cfg.comptes.iter().map(|c| c.id.as_str()).collect();
                secrets::nettoyer(&ids);
                systeme::demarrage_auto(self.cfg.general.demarrage_windows);
                crate::journal::activer(self.cfg.general.journal);
                self.origine = self.cfg.clone();
                if systeme::poster_resident(systeme::WM_APP_RECHARGER) {
                    self.message = Some((
                        tr(
                            "Réglages enregistrés et appliqués.",
                            "Settings saved and applied.",
                        )
                        .into(),
                        false,
                    ));
                } else {
                    self.message = Some((
                        tr("Réglages enregistrés. La surveillance n'est pas lancée : cliquez sur « Démarrer la surveillance ».", "Settings saved. Watching is not running: click \"Start watching\".").into(),
                        false,
                    ));
                }
                true
            }
            Err(e) => {
                self.message = Some((
                    format!("{} {e}", tr("Enregistrement impossible :", "Cannot save:")),
                    true,
                ));
                false
            }
        }
    }

    // ------------------------------------------------------------------ Comptes

    fn ui_comptes(&mut self, ui: &mut egui::Ui) {
        titre(ui, tr("Comptes surveillés", "Watched accounts"));
        note(
            ui,
            tr(
                "Chaque compte a sa couleur. Un clic sur une alerte ouvre la messagerie du compte.",
                "Each account has its own colour. Clicking an alert opens that account's mailbox.",
            ),
        );
        ui.add_space(8.0);
        if self.cfg.comptes.is_empty() {
            encadre(ui, |ui| {
                ui.label(
                    RichText::new(tr("Ajoutez votre premier compte", "Add your first account"))
                        .color(k().or_pale)
                        .size(16.0),
                );
                ui.label(tr(
                    "Choisissez le fournisseur : serveur, port et couleur sont préremplis. Pensez au mot de passe d'application (voir l'onglet Aide).",
                    "Choose the provider: server, port and colour are filled in. Remember the app password (see the Help tab).",
                ));
            });
            ui.add_space(8.0);
        }
        let resultats = self.tests.lock().map(|m| m.clone()).unwrap_or_default();
        let en_cours = self
            .tests_en_cours
            .lock()
            .map(|v| v.clone())
            .unwrap_or_default();
        let mut action: Option<(usize, &str)> = None;
        let n = self.cfg.comptes.len();
        for (i, c) in self.cfg.comptes.iter_mut().enumerate() {
            egui::Frame::new()
                .fill(k().surface)
                .stroke(Stroke::new(
                    1.0,
                    if c.actif {
                        k().bord
                    } else {
                        k().bord.gamma_multiply(0.5)
                    },
                ))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Ligne 1 : point, nom, puis boutons alignés à droite sur la même hauteur.
                    ui.horizontal(|ui| {
                        ui.set_min_height(32.0);
                        point(ui, c.rgb(), &c.lettre_affichee(), 28.0);
                        ui.add_space(4.0);
                        // Nom tronqué (…) pour ne jamais passer sous les boutons.
                        let place = (ui.available_width() - 480.0).max(90.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(place, 32.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_max_width(place);
                                let mut nom = RichText::new(&c.nom)
                                    .strong()
                                    .size(17.0)
                                    .color(if c.actif { k().or_pale } else { k().doux });
                                if !c.actif {
                                    nom = nom.italics();
                                }
                                ui.add(egui::Label::new(nom).truncate())
                                    .on_hover_text(&c.nom);
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(tr("Supprimer", "Delete"))
                                .on_hover_text(tr("Supprimer ce compte", "Delete this account"))
                                .clicked()
                            {
                                action = Some((i, "suppr"));
                            }
                            if ui
                                .add_enabled(i + 1 < n, egui::Button::new("↓"))
                                .on_hover_text(tr("Descendre", "Move down"))
                                .clicked()
                            {
                                action = Some((i, "bas"));
                            }
                            if ui
                                .add_enabled(i > 0, egui::Button::new("↑"))
                                .on_hover_text(tr("Monter", "Move up"))
                                .clicked()
                            {
                                action = Some((i, "haut"));
                            }
                            let teste = en_cours.contains(&c.id);
                            if ui
                                .add_enabled(
                                    !teste,
                                    egui::Button::new(if teste {
                                        tr("Test…", "Testing…")
                                    } else {
                                        tr("Tester", "Test")
                                    }),
                                )
                                .clicked()
                            {
                                action = Some((i, "tester"));
                            }
                            if bouton_or(ui, tr("Modifier", "Edit")).clicked() {
                                action = Some((i, "modifier"));
                            }
                            ui.add_space(6.0);
                            ui.separator();
                            ui.checkbox(&mut c.actif, tr("Actif", "On"));
                        });
                    });
                    // Ligne 2 : description, sous le nom.
                    let f = config::fournisseur(&c.fournisseur);
                    let mode = match (c.protocole, c.mode) {
                        (Protocole::Ews, _) | (_, ModeSurveillance::Releve) => trs(
                            format!("relève {} s", c.intervalle()),
                            format!("polling {} s", c.intervalle()),
                        ),
                        _ => tr("immédiate (IDLE)", "instant (IDLE)").into(),
                    };
                    let mut parties = vec![f.nom.to_string()];
                    if c.auth != Auth::Windows && !c.utilisateur.trim().is_empty() {
                        parties.push(c.utilisateur.trim().to_string());
                    }
                    parties.push(c.auth.libelle().to_string());
                    parties.push(mode);
                    if !c.actif {
                        parties.push(tr("désactivé", "turned off").to_string());
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(38.0);
                        note(ui, &parties.join("  ·  "));
                    });
                    // Ligne 3 : résultat du dernier test.
                    if let Some(r) = resultats.get(&c.id) {
                        ui.add_space(4.0);
                        resultat_test(ui, r, 38.0);
                    }
                });
            ui.add_space(6.0);
        }
        if let Some((i, a)) = action {
            match a {
                "suppr" => self.suppression = Some(i),
                "haut" => self.cfg.comptes.swap(i, i - 1),
                "bas" => self.cfg.comptes.swap(i, i + 1),
                "tester" => {
                    let c = self.cfg.comptes[i].clone();
                    self.lancer_test(c);
                }
                "modifier" => {
                    self.edition = Some(Edition::nouvelle(Some(i), self.cfg.comptes[i].clone()))
                }
                _ => {}
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr("Ajouter un compte :", "Add an account:")).color(k().or_pale),
            );
            let mut choix: Option<&'static config::Fournisseur> = None;
            egui::ComboBox::from_id_salt("ajout")
                .selected_text(tr("Choisir le fournisseur…", "Choose the provider…"))
                .width(280.0)
                .show_ui(ui, |ui| {
                    for f in config::FOURNISSEURS {
                        if ui.selectable_label(false, f.nom).clicked() {
                            choix = Some(f);
                        }
                    }
                });
            if let Some(f) = choix {
                let mut c = f.nouveau_compte();
                // Couleur distincte des comptes existants si possible.
                let prises: Vec<[u8; 3]> = self.cfg.comptes.iter().map(|c| c.rgb()).collect();
                if prises.contains(&c.rgb())
                    && let Some(libre) = NUANCIER.iter().find(|n| !prises.contains(n))
                {
                    c.couleur = config::couleur_hex(*libre);
                }
                self.edition = Some(Edition::nouvelle(None, c));
            }
        });
    }

    fn lancer_test(&mut self, c: Compte) {
        let (res, cours) = (self.tests.clone(), self.tests_en_cours.clone());
        let general = self.cfg.general.clone();
        if let Ok(mut v) = cours.lock() {
            v.push(c.id.clone());
        }
        if let Ok(mut m) = res.lock() {
            m.remove(&c.id);
        }
        std::thread::spawn(move || {
            let r = tester(&c, &general);
            if let Ok(mut m) = res.lock() {
                m.insert(c.id.clone(), r);
            }
            if let Ok(mut v) = cours.lock() {
                v.retain(|x| x != &c.id);
            }
        });
    }

    fn ui_suppression(&mut self, ctx: &egui::Context) {
        let Some(i) = self.suppression else { return };
        let Some(nom) = self.cfg.comptes.get(i).map(|c| c.nom.clone()) else {
            self.suppression = None;
            return;
        };
        egui::Modal::new(egui::Id::unique("suppression")).show(ctx, |ui| {
            ui.set_width(420.0);
            titre(ui, tr("Supprimer le compte", "Delete account"));
            ui.label(trs(
                format!("Supprimer « {nom} » et son mot de passe enregistré ? (effectif après « Enregistrer »)"),
                format!("Delete \"{nom}\" and its stored password? (applies after \"Save\")"),
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if bouton_or(ui, tr("Supprimer", "Delete")).clicked() {
                    self.cfg.comptes.remove(i);
                    self.suppression = None;
                }
                if ui.button(tr("Annuler", "Cancel")).clicked() {
                    self.suppression = None;
                }
            });
        });
    }

    fn ui_edition(&mut self, ui: &mut egui::Ui) {
        let general = self.cfg.general.clone();
        let Some(ed) = self.edition.as_mut() else {
            return;
        };
        let mut fin: Option<bool> = None;
        let mut test: Option<Compte> = None;
        let mut oauth: Option<Compte> = None;

        titre(
            ui,
            if ed.index.is_some() {
                tr("Modifier le compte", "Edit account")
            } else {
                tr("Nouveau compte", "New account")
            },
        );
        let c = &mut ed.compte;
        let f = config::fournisseur(&c.fournisseur);
        ui.horizontal(|ui| {
            ui.label(tr("Fournisseur", "Provider"));
            let mut nouveau: Option<&'static config::Fournisseur> = None;
            egui::ComboBox::from_id_salt("fournisseur")
                .selected_text(f.nom)
                .width(300.0)
                .show_ui(ui, |ui| {
                    for p in config::FOURNISSEURS {
                        if ui.selectable_label(p.cle == c.fournisseur, p.nom).clicked()
                            && p.cle != c.fournisseur
                        {
                            nouveau = Some(p);
                        }
                    }
                });
            if let Some(p) = nouveau {
                let modele = p.nouveau_compte();
                c.fournisseur = modele.fournisseur;
                c.protocole = modele.protocole;
                c.hote = modele.hote;
                c.port = modele.port;
                c.auth = modele.auth;
                c.ouvrir = modele.ouvrir;
                c.mode = modele.mode;
                c.intervalle_s = modele.intervalle_s;
                if c.nom.trim().is_empty() {
                    c.nom = modele.nom.clone();
                    c.nom_annonce = modele.nom_annonce;
                }
            }
        });
        let f = config::fournisseur(&c.fournisseur);
        encadre(ui, |ui| {
            ui.label(RichText::new(f.conseil()).color(k().or_pale).size(13.5));
        });
        ui.add_space(6.0);

        egui::Grid::new("edition")
            .num_columns(2)
            .spacing([14.0, 10.0])
            .show(ui, |ui| {
                ui.label(tr("Nom affiché", "Display name"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut c.nom)
                            .desired_width(260.0)
                            .hint_text(tr("Gmail perso", "Personal Gmail")),
                    );
                    ui.checkbox(&mut c.actif, tr("Compte actif", "Account on"));
                });
                ui.end_row();

                match c.protocole {
                    Protocole::Imap => {
                        ui.label(tr("Serveur IMAP", "IMAP server"));
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut c.hote)
                                    .desired_width(260.0)
                                    .hint_text("imap.exemple.fr"),
                            );
                            ui.label(tr("Port", "Port"));
                            ui.add(egui::DragValue::new(&mut c.port).range(1..=65535));
                            note(ui, tr("TLS obligatoire", "TLS required"));
                        });
                        ui.end_row();
                    }
                    Protocole::Ews => {
                        ui.label(tr("URL EWS", "EWS URL"));
                        ui.add(
                            egui::TextEdit::singleline(&mut c.ews_url)
                                .desired_width(460.0)
                                .hint_text("https://msg.exemple.fr/EWS/Exchange.asmx"),
                        );
                        ui.end_row();
                    }
                }

                ui.label(tr("Identification", "Sign-in"));
                let choix: &[Auth] = match c.protocole {
                    Protocole::Imap => &[Auth::MotDePasse, Auth::OauthGoogle, Auth::OauthMicrosoft],
                    Protocole::Ews => &[Auth::Windows, Auth::MotDePasse],
                };
                if !choix.contains(&c.auth) {
                    c.auth = choix[0];
                }
                egui::ComboBox::from_id_salt("auth")
                    .selected_text(c.auth.libelle())
                    .width(300.0)
                    .show_ui(ui, |ui| {
                        for a in choix {
                            ui.selectable_value(&mut c.auth, *a, a.libelle());
                        }
                    });
                ui.end_row();

                if c.auth != Auth::Windows {
                    ui.label(tr("Identifiant", "User name"));
                    ui.add(
                        egui::TextEdit::singleline(&mut c.utilisateur)
                            .desired_width(300.0)
                            .hint_text(if c.protocole == Protocole::Ews {
                                "DOMAINE\\compte"
                            } else {
                                "prenom.nom@exemple.fr"
                            }),
                    );
                    ui.end_row();
                }

                if c.auth == Auth::MotDePasse {
                    ui.label(tr("Mot de passe d'application", "App password"));
                    let existe = secrets::existe(&c.id, Genre::MotDePasse);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut ed.mdp)
                                .password(true)
                                .desired_width(260.0)
                                .hint_text(if existe {
                                    tr(
                                        "•••••• enregistré (laisser vide)",
                                        "•••••• stored (leave empty)",
                                    )
                                } else {
                                    tr("à saisir", "enter it")
                                }),
                        );
                        if existe && ui.small_button(tr("Effacer", "Clear")).clicked() {
                            secrets::supprimer(&c.id, Genre::MotDePasse);
                        }
                        note(
                            ui,
                            tr(
                                "chiffré DPAPI, jamais réaffiché",
                                "DPAPI-encrypted, never shown again",
                            ),
                        );
                    });
                    ui.end_row();
                }

                if c.auth.est_oauth() {
                    ui.label(tr("ID d'application (client)", "Application (client) ID"));
                    ui.add(egui::TextEdit::singleline(&mut c.oauth_client_id).desired_width(420.0));
                    ui.end_row();
                    if c.auth == Auth::OauthGoogle {
                        ui.label(tr("Code secret du client", "Client secret"));
                        let existe = secrets::existe(&c.id, Genre::SecretClientOauth);
                        ui.add(
                            egui::TextEdit::singleline(&mut ed.secret_client)
                                .password(true)
                                .desired_width(300.0)
                                .hint_text(if existe {
                                    tr("•••••• enregistré", "•••••• stored")
                                } else {
                                    "GOCSPX-…"
                                }),
                        );
                        ui.end_row();
                    } else {
                        ui.label(tr("Locataire", "Tenant"));
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut c.oauth_tenant)
                                    .desired_width(200.0),
                            );
                            note(
                                ui,
                                tr(
                                    "consumers = compte personnel",
                                    "consumers = personal account",
                                ),
                            );
                        });
                        ui.end_row();
                    }
                    ui.label("");
                    ui.horizontal(|ui| {
                        let connecte = secrets::existe(&c.id, Genre::JetonRenouvellement);
                        if bouton_or(
                            ui,
                            tr(
                                "Se connecter dans le navigateur…",
                                "Sign in with the browser…",
                            ),
                        )
                        .clicked()
                        {
                            oauth = Some(c.clone());
                        }
                        if self.oauth_en_cours {
                            ui.spinner();
                            note(
                                ui,
                                tr(
                                    "en attente du navigateur (5 min max)…",
                                    "waiting for the browser (5 min max)…",
                                ),
                            );
                        } else if connecte {
                            ui.label(
                                RichText::new(tr("✔ connecté", "✔ connected")).color(k().vert),
                            );
                        } else {
                            ui.label(
                                RichText::new(tr("non connecté", "not connected")).color(k().doux),
                            );
                        }
                    });
                    ui.end_row();
                }

                ui.label(tr("Couleur et lettre", "Colour and letter"));
                ui.horizontal(|ui| {
                    let mut rgb = c.rgb();
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        c.couleur = config::couleur_hex(rgb);
                    }
                    for n in NUANCIER {
                        let (r, rep) =
                            ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::click());
                        let choisi = c.rgb() == n;
                        ui.painter().circle(
                            r.center(),
                            9.0,
                            c32(n),
                            Stroke::new(
                                if choisi { 2.5 } else { 1.0 },
                                if choisi { k().or } else { k().bord },
                            ),
                        );
                        if rep.clicked() {
                            c.couleur = config::couleur_hex(n);
                        }
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut c.lettre)
                            .desired_width(28.0)
                            .char_limit(1),
                    );
                    point(ui, c.rgb(), &c.lettre_affichee(), 24.0);
                });
                ui.end_row();

                ui.label(tr("Surveillance", "Watching"));
                ui.horizontal(|ui| {
                    if c.protocole == Protocole::Imap {
                        ui.radio_value(
                            &mut c.mode,
                            ModeSurveillance::Push,
                            tr(
                                "Immédiate (IDLE, recommandé)",
                                "Instant (IDLE, recommended)",
                            ),
                        );
                        ui.radio_value(
                            &mut c.mode,
                            ModeSurveillance::Releve,
                            tr("Relève toutes les", "Poll every"),
                        );
                    } else {
                        ui.label(tr("Relève toutes les", "Poll every"));
                    }
                    if c.protocole == Protocole::Ews || c.mode == ModeSurveillance::Releve {
                        ui.add(
                            egui::DragValue::new(&mut c.intervalle_s)
                                .range(30..=3600)
                                .suffix(" s"),
                        );
                    }
                });
                ui.end_row();

                if c.protocole == Protocole::Imap {
                    ui.label(tr("Dossiers", "Folders"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut ed.dossiers)
                                .desired_width(300.0)
                                .hint_text("INBOX"),
                        );
                        note(
                            ui,
                            tr(
                                "séparés par des virgules (5 max)",
                                "comma-separated (5 max)",
                            ),
                        );
                    });
                    ui.end_row();
                }

                ui.label(tr("Ouvrir au clic", "Open on click"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut c.ouvrir)
                            .desired_width(340.0)
                            .hint_text(tr(
                                "vide = logiciel de messagerie par défaut de Windows",
                                "empty = Windows default mail app",
                            )),
                    )
                    .on_hover_text(tr(
                        "Adresse du webmail (https://…) ou programme (outlook.exe…). Laissé vide, c'est le logiciel de messagerie déclaré par défaut dans Windows qui s'ouvre (Thunderbird, Outlook…).",
                        "Webmail address (https://…) or program (outlook.exe…). Left empty, the mail app set as default in Windows opens (Thunderbird, Outlook…).",
                    ));
                    if !f.webmail.is_empty()
                        && ui.small_button(tr("Par défaut", "Default")).clicked()
                    {
                        c.ouvrir = f.webmail.into();
                    }
                });
                ui.end_row();

                ui.label(tr("Annonce vocale", "Voice announcement"));
                ui.horizontal(|ui| {
                    ui.checkbox(
                        &mut c.annonce,
                        tr(
                            "pour ce compte, nom prononcé :",
                            "for this account, spoken name:",
                        ),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut c.nom_annonce)
                            .desired_width(200.0)
                            .hint_text(c.nom.clone()),
                    );
                });
                ui.end_row();

                ui.label(tr("Expéditeurs importants", "Important senders"));
                ui.vertical(|ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut ed.vip)
                            .desired_rows(2)
                            .desired_width(420.0)
                            .hint_text("@societe-exemple.fr\nchef@exemple.fr"),
                    );
                    ui.checkbox(
                        &mut c.vip_seulement,
                        tr(
                            "Signaler seulement les expéditeurs importants",
                            "Only report important senders",
                        ),
                    );
                });
                ui.end_row();

                ui.label(tr("Ignorer", "Ignore"));
                ui.add(
                    egui::TextEdit::multiline(&mut ed.ignores)
                        .desired_rows(2)
                        .desired_width(420.0)
                        .hint_text("newsletter\n@pub.exemple.com"),
                );
                ui.end_row();
            });

        if !ed.erreurs.is_empty() {
            ui.add_space(6.0);
            for e in &ed.erreurs {
                ui.label(RichText::new(format!("✖ {e}")).color(k().rouge));
            }
        }
        if let Some(r) = self
            .tests
            .lock()
            .ok()
            .and_then(|m| m.get(&ed.compte.id).cloned())
        {
            ui.add_space(6.0);
            resultat_test(ui, &r, 0.0);
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if bouton_or(ui, tr("Valider", "OK")).clicked() {
                fin = Some(true);
            }
            if ui.button(tr("Annuler", "Cancel")).clicked() {
                fin = Some(false);
            }
            let teste = self
                .tests_en_cours
                .lock()
                .map(|v| v.contains(&ed.compte.id))
                .unwrap_or(false);
            if teste {
                ui.spinner();
            } else if ui
                .button(tr("Tester la connexion", "Test the connection"))
                .clicked()
            {
                test = Some(ed.compte.clone());
            }
        });

        // Actions différées (hors emprunt de l'édition).
        if test.is_some() || oauth.is_some() || fin == Some(true) {
            ed.appliquer_textes();
            if let Err(e) = ed.enregistrer_secrets() {
                ed.erreurs = vec![format!(
                    "{} {e}",
                    tr("Secret non enregistré :", "Secret not stored:")
                )];
                return;
            }
        }
        if let Some(mut c) = test {
            c.dossiers = ed.compte.dossiers.clone();
            ed.erreurs = c.valider();
            if ed.erreurs.is_empty() {
                self.lancer_test(c);
            }
        }
        if let Some(c) = oauth {
            self.lancer_oauth(c, general);
        }
        match fin {
            Some(true) => {
                let Some(ed) = self.edition.as_mut() else {
                    return;
                };
                ed.erreurs = ed.compte.valider();
                if ed.compte.auth == Auth::MotDePasse
                    && !secrets::existe(&ed.compte.id, Genre::MotDePasse)
                {
                    ed.erreurs.push(
                        tr(
                            "Saisissez le mot de passe d'application.",
                            "Enter the app password.",
                        )
                        .into(),
                    );
                }
                if ed.erreurs.is_empty()
                    && let Some(ed) = self.edition.take()
                {
                    match ed.index {
                        Some(i) if i < self.cfg.comptes.len() => self.cfg.comptes[i] = ed.compte,
                        _ => self.cfg.comptes.push(ed.compte),
                    }
                    self.message = Some((
                        tr(
                            "Compte validé. Cliquez sur « Enregistrer » pour l'appliquer.",
                            "Account accepted. Click \"Save\" to apply it.",
                        )
                        .into(),
                        false,
                    ));
                }
            }
            Some(false) => self.edition = None,
            None => {}
        }
    }

    fn lancer_oauth(&mut self, c: Compte, general: config::General) {
        if self.oauth_en_cours {
            return;
        }
        if c.oauth_client_id.trim().is_empty() {
            self.message = Some((
                tr(
                    "Indiquez d'abord l'ID d'application.",
                    "Enter the application ID first.",
                )
                .into(),
                true,
            ));
            return;
        }
        self.oauth_en_cours = true;
        let sortie = self.oauth.clone();
        std::thread::spawn(move || {
            let r = crate::oauth::connexion_interactive(&c, &general, systeme::ouvrir)
                .map_err(|e| format!("{e:#}"));
            if let Ok(mut o) = sortie.lock() {
                *o = Some(r);
            }
        });
    }

    // ------------------------------------------------------------------ Autres onglets

    fn ui_affichage(&mut self, ui: &mut egui::Ui) {
        let a = &mut self.cfg.affichage;
        titre(ui, tr("Style de l'alerte", "Alert style"));
        for st in StyleAlerte::TOUS {
            ui.radio_value(&mut a.style, st, st.libelle());
        }
        ui.add_space(4.0);
        encadre(ui, |ui| match a.style {
            StyleAlerte::Coin => note(
                ui,
                tr(
                    "La carte apparaît dans le coin choisi puis disparaît seule après la durée réglée.",
                    "The card appears in the chosen corner, then disappears by itself after the set time.",
                ),
            ),
            StyleAlerte::Flottante => {
                note(
                    ui,
                    tr(
                        "Faites glisser la carte par son en-tête doré : sa position est mémorisée. Tant qu'elle n'a pas été déplacée, elle s'affiche dans le coin choisi.",
                        "Drag the card by its gold header: its position is remembered. Until it has been moved, it shows in the chosen corner.",
                    ),
                );
                ui.horizontal(|ui| {
                    match a.flottante_x.zip(a.flottante_y) {
                        Some((x, y)) => note(
                            ui,
                            &trs(
                                format!("Position mémorisée : {x}, {y}"),
                                format!("Remembered position: {x}, {y}"),
                            ),
                        ),
                        None => note(
                            ui,
                            tr("Aucune position mémorisée.", "No remembered position."),
                        ),
                    }
                    if ui
                        .small_button(tr("Réinitialiser la position", "Reset position"))
                        .clicked()
                    {
                        a.flottante_x = None;
                        a.flottante_y = None;
                    }
                });
            }
            StyleAlerte::Laterale => {
                note(
                    ui,
                    tr(
                        "Un liseré bleu nuit et or reste au bord de l'écran. Une marque de couleur y apparaît pour chaque compte ayant du nouveau. Poussez la souris contre le bord : le volet s'ouvre après le délai choisi, puis se replie quand la souris s'éloigne. Un simple passage ne l'ouvre pas.",
                        "A midnight blue and gold strip stays at the screen edge. A colour mark appears on it for each account with new mail. Push the mouse against the edge: the panel opens after the chosen delay, then folds away when the mouse leaves. Merely passing over does not open it.",
                    ),
                );
            }
        });
        if a.style == StyleAlerte::Laterale {
            ui.add_space(4.0);
            egui::Grid::new("lateral").num_columns(2).spacing([14.0, 12.0]).show(ui, |ui| {
                ui.label(tr("Bord", "Edge"));
                ui.horizontal(|ui| {
                    ui.radio_value(&mut a.lateral_cote, Cote::Droite, Cote::Droite.libelle());
                    ui.radio_value(&mut a.lateral_cote, Cote::Gauche, Cote::Gauche.libelle());
                });
                ui.end_row();
                ui.label(tr("Hauteur du liseré", "Strip height"));
                ui.add(egui::Slider::new(&mut a.lateral_position, 5..=95).suffix(" %").text(tr("du haut vers le bas", "top to bottom")));
                ui.end_row();
                ui.label(tr("Délai d'ouverture", "Opening delay"));
                ui.add(egui::Slider::new(&mut a.lateral_delai_ms, 0..=3000).step_by(100.0).suffix(" ms").text(tr("évite les ouvertures accidentelles", "avoids accidental opening")));
                ui.end_row();
                ui.label(tr("Arrivée d'un courrier", "New mail"));
                ui.checkbox(&mut a.lateral_ouverture_auto, tr("Ouvrir le volet quelques secondes (sinon : marque sur le liseré seulement)", "Open the panel for a few seconds (otherwise: mark on the strip only)"));
                ui.end_row();
            });
        }
        ui.add_space(10.0);
        titre(ui, tr("Présentation", "Appearance"));
        let theme_avant = a.theme;
        egui::Grid::new("affichage")
            .num_columns(2)
            .spacing([14.0, 12.0])
            .show(ui, |ui| {
                ui.label(tr("Thème", "Theme"));
                egui::ComboBox::from_id_salt("theme")
                    .selected_text(a.theme.libelle())
                    .width(260.0)
                    .show_ui(ui, |ui| {
                        for t in Theme::TOUS {
                            ui.selectable_value(&mut a.theme, t, t.libelle());
                        }
                    });
                ui.end_row();
                if a.style != StyleAlerte::Laterale {
                    ui.label(tr("Durée d'affichage", "Display time"));
                    ui.add(
                        egui::Slider::new(&mut a.duree_s, 3..=600)
                            .suffix(" s")
                            .logarithmic(true),
                    );
                    ui.end_row();
                } else if a.lateral_ouverture_auto {
                    ui.label(tr("Ouverture automatique", "Automatic opening"));
                    ui.add(
                        egui::Slider::new(&mut a.duree_s, 3..=600)
                            .suffix(" s")
                            .logarithmic(true),
                    );
                    ui.end_row();
                }
                if a.style != StyleAlerte::Laterale {
                    ui.label(if a.style == StyleAlerte::Flottante {
                        tr("Coin par défaut", "Default corner")
                    } else {
                        tr("Position", "Position")
                    });
                    egui::ComboBox::from_id_salt("coin")
                        .selected_text(a.coin.libelle())
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for c in Coin::TOUS {
                                ui.selectable_value(&mut a.coin, c, c.libelle());
                            }
                        });
                    ui.end_row();
                }
                ui.label(tr("Écran", "Screen"));
                ui.vertical(|ui| {
                    egui::ComboBox::from_id_salt("ecran")
                        .selected_text(if a.ecran == 0 {
                            tr("Écran principal", "Main screen").to_string()
                        } else {
                            trs(format!("Écran {}", a.ecran), format!("Screen {}", a.ecran))
                        })
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut a.ecran,
                                0,
                                tr("Écran principal", "Main screen"),
                            );
                            for i in 1..=4 {
                                ui.selectable_value(
                                    &mut a.ecran,
                                    i,
                                    trs(format!("Écran {i}"), format!("Screen {i}")),
                                );
                            }
                        });
                    note(
                        ui,
                        tr(
                            "Si l'écran n'existe pas, l'écran principal est utilisé.",
                            "If the screen does not exist, the main screen is used.",
                        ),
                    );
                });
                ui.end_row();
                ui.label(tr("Taille du contenu (zoom)", "Content size (zoom)"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Slider::new(&mut a.zoom, 80..=250)
                            .step_by(10.0)
                            .suffix(" %"),
                    );
                    if ui.small_button("100 %").clicked() {
                        a.zoom = 100;
                    }
                });
                ui.end_row();
                ui.label("");
                note(
                    ui,
                    tr(
                        "Agrandit textes, points et boutons de l'alerte (confort de lecture).",
                        "Enlarges the alert's text, dots and buttons (easier reading).",
                    ),
                );
                ui.end_row();
                ui.label(tr("Comptes au maximum", "Maximum accounts"));
                ui.add(egui::Slider::new(&mut a.max_lignes, 1..=15))
                    .on_hover_text(tr(
                        "Nombre de comptes affichés dans l'alerte, le plus récent en haut.",
                        "Number of accounts shown in the alert, most recent at the top.",
                    ));
                ui.end_row();
                ui.label(tr("Messages précédents", "Earlier messages"));
                ui.add(egui::Slider::new(&mut a.precedents, 0..=5))
                    .on_hover_text(tr(
                        "Sous le dernier message de chaque compte, jusqu'à 5 messages non lus précédents en plus petit.",
                        "Under each account's latest message, up to 5 earlier unread messages in smaller text.",
                    ));
                ui.end_row();
                ui.label(tr("Opacité", "Opacity"));
                ui.add(egui::Slider::new(&mut a.opacite, 60..=100).suffix(" %"));
                ui.end_row();
                ui.label(tr("Point de couleur", "Colour dot"));
                ui.checkbox(
                    &mut a.lettre_dans_point,
                    tr(
                        "Lettre du compte dans le point (lisible sans les couleurs)",
                        "Account letter inside the dot (readable without colours)",
                    ),
                );
                ui.end_row();
                ui.label(tr("Erreurs", "Errors"));
                ui.checkbox(
                    &mut a.signaler_erreurs,
                    tr(
                        "Signaler un compte en erreur (rond creux, 1 fois par heure)",
                        "Report a failing account (hollow dot, once an hour)",
                    ),
                );
                ui.end_row();
            });
        if a.theme != theme_avant {
            appliquer_theme(ui.ctx(), a.theme);
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if bouton_or(ui, tr("Aperçu de l'alerte", "Preview alert")).clicked() {
                self.message = Some(self.apercu());
            }
            note(
                ui,
                tr(
                    "L'aperçu utilise les réglages affichés, même non enregistrés.",
                    "The preview uses the settings shown, even if not saved.",
                ),
            );
        });
    }

    /// Demande un aperçu au résident avec les réglages en cours d'édition.
    fn apercu(&self) -> (String, bool) {
        let chemin = config::dossier_config().join("apercu.toml");
        let ecrit = std::fs::create_dir_all(config::dossier_config())
            .and_then(|_| self.cfg.vers_toml())
            .and_then(|t| std::fs::write(&chemin, t));
        if let Err(e) = ecrit {
            return (format!("{e}"), true);
        }
        if systeme::poster_resident(systeme::WM_APP_APERCU) {
            (tr("Aperçu affiché.", "Preview shown.").into(), false)
        } else {
            let _ = std::fs::remove_file(&chemin);
            (
                tr(
                    "La surveillance n'est pas lancée : cliquez sur « Démarrer la surveillance ».",
                    "Watching is not running: click \"Start watching\".",
                )
                .into(),
                true,
            )
        }
    }

    fn ui_son(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.cfg.son;
        titre(ui, tr("Son", "Sound"));
        ui.checkbox(
            &mut s.carillon,
            tr(
                "Carillon « Notification » de Windows",
                "Windows \"Notification\" chime",
            ),
        );
        ui.checkbox(
            &mut s.annonce_vocale,
            tr(
                "Annonce vocale : « Vous avez un nouveau courrier sur Gmail »",
                "Voice announcement: \"You have new mail on Gmail\"",
            ),
        );
        ui.horizontal(|ui| {
            ui.label(tr("Volume de la voix", "Voice volume"));
            ui.add(egui::Slider::new(&mut s.volume, 0..=100).suffix(" %"));
        });
        ui.add_space(6.0);
        if ui
            .button(tr("Écouter un exemple", "Play a sample"))
            .clicked()
        {
            crate::win::voix::annoncer(crate::win::voix::Annonce {
                texte: crate::tableau::phrase_annonce("Gmail", 1),
                langue: self.cfg.langue,
                volume: s.volume,
                carillon: s.carillon,
                voix: true,
            });
        }
        ui.add_space(8.0);
        encadre(ui, |ui| {
            note(
                ui,
                tr(
                    "L'expéditeur n'est jamais prononcé. La voix suit la langue de l'interface si une voix française ou anglaise est installée (Paramètres Windows > Heure et langue > Voix). Chaque compte peut avoir son annonce coupée.",
                    "The sender is never spoken. The voice follows the interface language if a French or English voice is installed (Windows Settings > Time & language > Speech). Each account can have its announcement turned off.",
                ),
            );
        });
    }

    fn ui_silence(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.cfg.silence;
        titre(ui, tr("Moments de silence", "Quiet times"));
        ui.checkbox(
            &mut s.plein_ecran,
            tr(
                "Pas d'alerte pendant un plein écran ou une présentation",
                "No alert during full screen or a presentation",
            ),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut s.plage_active,
                tr("Silence chaque jour de", "Quiet every day from"),
            );
            ui.add(egui::TextEdit::singleline(&mut s.debut).desired_width(60.0));
            ui.label(tr("à", "to"));
            ui.add(egui::TextEdit::singleline(&mut s.fin).desired_width(60.0));
        });
        if s.plage_active
            && (crate::tableau::minutes(&s.debut).is_none()
                || crate::tableau::minutes(&s.fin).is_none())
        {
            ui.label(
                RichText::new(tr(
                    "Format attendu : HH:MM (ex. 20:00)",
                    "Expected format: HH:MM (e.g. 20:00)",
                ))
                .color(k().rouge),
            );
        }
        ui.add_space(8.0);
        encadre(ui, |ui| {
            note(
                ui,
                tr(
                    "Pendant un silence, les messages restent dans l'historique et l'icône change de couleur. Pour un partage d'écran Teams ou Zoom, utilisez « Pause » dans le menu de l'icône.",
                    "During quiet times, messages stay in the history and the icon changes colour. For a Teams or Zoom screen share, use \"Pause\" in the icon menu.",
                ),
            );
        });
    }

    fn ui_confidentialite(&mut self, ui: &mut egui::Ui) {
        titre(
            ui,
            tr(
                "Ce qui est affiché de l'expéditeur",
                "What is shown of the sender",
            ),
        );
        for m in ModeExpediteur::TOUS {
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.cfg.affichage.mode_expediteur, m, m.libelle());
                note(ui, &format!("→ {}", m.exemple()));
            });
        }
        ui.add_space(10.0);
        titre(ui, tr("Garanties", "Guarantees"));
        for t in [
            tr(
                "Seul l'en-tête « De » des nouveaux messages est lu : ni objet, ni contenu, ni pièce jointe.",
                "Only the \"From\" header of new messages is read: no subject, content or attachment.",
            ),
            tr(
                "Boîtes ouvertes en lecture seule : aucun message n'est marqué comme lu.",
                "Mailboxes opened read-only: no message is marked as read.",
            ),
            tr(
                "TLS obligatoire, certificat toujours vérifié.",
                "TLS required, certificate always checked.",
            ),
            tr(
                "Mots de passe et jetons chiffrés par DPAPI (session Windows).",
                "Passwords and tokens encrypted with DPAPI (Windows session).",
            ),
            tr(
                "Historique en mémoire seulement ; journal sans aucun expéditeur.",
                "History in memory only; log without any sender.",
            ),
            tr(
                "Aucune télémétrie ; hors messagerie, seule la recherche de mise à jour contacte GitHub.",
                "No telemetry; besides mail, only the update check contacts GitHub.",
            ),
        ] {
            ui.label(format!("•  {t}"));
        }
        ui.add_space(10.0);
        ui.checkbox(
            &mut self.cfg.general.journal,
            tr(
                "Tenir un journal technique (états de connexion et erreurs)",
                "Keep a technical log (connection states and errors)",
            ),
        );
        ui.add_space(8.0);
        if ui
            .button(tr(
                "Supprimer tous les secrets enregistrés",
                "Delete all stored secrets",
            ))
            .clicked()
        {
            secrets::tout_supprimer();
            crate::oauth::oublier_tous();
            self.message = Some((
                tr(
                    "Tous les mots de passe et jetons ont été supprimés.",
                    "All passwords and tokens have been deleted.",
                )
                .into(),
                false,
            ));
        }
    }

    fn etat_maj(&self) -> EtatMaj {
        self.maj.lock().map(|e| e.clone()).unwrap_or_default()
    }

    fn lancer_recherche_maj(&mut self) {
        if let Ok(mut e) = self.maj.lock() {
            *e = EtatMaj::EnCours;
        }
        let sortie = self.maj.clone();
        let general = self.cfg.general.clone();
        std::thread::spawn(move || {
            let r = match crate::maj::rechercher(&general) {
                Ok(crate::maj::Recherche::AJour(v)) => EtatMaj::AJour(v),
                Ok(crate::maj::Recherche::Disponible(p)) => EtatMaj::Disponible(p.version),
                Err(e) => EtatMaj::Erreur(format!("{e:#}")),
            };
            if let Ok(mut e) = sortie.lock() {
                *e = r;
            }
        });
    }

    fn ui_general(&mut self, ui: &mut egui::Ui) {
        let g = &mut self.cfg.general;
        titre(ui, tr("Démarrage", "Start-up"));
        ui.checkbox(
            &mut g.demarrage_windows,
            tr(
                "Lancer VeilleCourrier à l'ouverture de session Windows",
                "Start VeilleCourrier when signing in to Windows",
            ),
        );
        ui.add_space(8.0);
        titre(ui, tr("Mises à jour", "Updates"));
        ui.checkbox(
            &mut g.maj_verifier,
            tr(
                "Rechercher les nouvelles versions sur GitHub (au démarrage puis toutes les 6 heures)",
                "Look for new versions on GitHub (at start-up, then every 6 hours)",
            ),
        );
        ui.add_enabled(
            g.maj_verifier,
            egui::Checkbox::new(
                &mut g.maj_auto,
                tr(
                    "Les installer automatiquement (sinon, VeilleCourrier les propose)",
                    "Install them automatically (otherwise VeilleCourrier offers them)",
                ),
            ),
        );
        ui.add_space(4.0);
        ui.label(trs(
            format!("Version installée : {}", env!("CARGO_PKG_VERSION")),
            format!("Installed version: {}", env!("CARGO_PKG_VERSION")),
        ));
        let etat = self.etat_maj();
        ui.horizontal(|ui| {
            let libre = !matches!(etat, EtatMaj::EnCours);
            if ui
                .add_enabled(
                    libre,
                    egui::Button::new(tr("Rechercher maintenant", "Check now")),
                )
                .clicked()
            {
                self.lancer_recherche_maj();
            }
            if ui
                .button(tr(
                    "Voir toutes les versions sur GitHub",
                    "See all versions on GitHub",
                ))
                .on_hover_text(crate::maj::PAGE_RELEASES)
                .clicked()
            {
                systeme::ouvrir(crate::maj::PAGE_RELEASES);
            }
        });
        let c = k();
        match &etat {
            EtatMaj::Rien => {}
            EtatMaj::EnCours => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Recherche sur GitHub…", "Checking GitHub…"));
                });
            }
            EtatMaj::AJour(v) => {
                ui.colored_label(
                    c.vert,
                    trs(
                        format!("Vous avez la dernière version ({v})."),
                        format!("You have the latest version ({v})."),
                    ),
                );
            }
            EtatMaj::Disponible(v) => {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        c.or,
                        trs(
                            format!("La version {v} est disponible."),
                            format!("Version {v} is available."),
                        ),
                    );
                    if ui.button(tr("Installer", "Install")).clicked() {
                        // Le résident télécharge et vérifie ; sinon un processus dédié.
                        if !systeme::poster_resident(systeme::WM_APP_MAJ_RECHERCHER) {
                            systeme::lancer(&["--maj"]);
                        }
                        self.message = Some((
                            tr(
                                "Téléchargement lancé. L'installation se fera dès que vous fermerez cette fenêtre ; VeilleCourrier redémarrera seul.",
                                "Download started. Installation will happen as soon as you close this window; VeilleCourrier will restart by itself.",
                            )
                            .into(),
                            false,
                        ));
                    }
                });
            }
            EtatMaj::Erreur(e) => {
                ui.colored_label(
                    c.rouge,
                    trs(
                        format!("Recherche impossible : {e}"),
                        format!("Check failed: {e}"),
                    ),
                );
            }
        }
        note(
            ui,
            tr(
                "Le programme d'installation vient uniquement des Releases officielles du projet sur GitHub ; son empreinte SHA-256 est vérifiée avant toute installation. Vos comptes et mots de passe sont conservés.",
                "The installer only comes from the project's official GitHub Releases; its SHA-256 fingerprint is checked before anything is installed. Your accounts and passwords are kept.",
            ),
        );
        ui.add_space(8.0);
        let g = &mut self.cfg.general;
        titre(ui, tr("Réseau", "Network"));
        ui.radio_value(
            &mut g.proxy,
            ModeProxy::Aucun,
            tr("Connexion directe", "Direct connection"),
        );
        ui.radio_value(
            &mut g.proxy,
            ModeProxy::Systeme,
            tr(
                "Proxy de Windows (paramètres Internet)",
                "Windows proxy (Internet settings)",
            ),
        );
        ui.horizontal(|ui| {
            ui.radio_value(
                &mut g.proxy,
                ModeProxy::Manuel,
                tr("Proxy HTTP :", "HTTP proxy:"),
            );
            ui.add_enabled(
                g.proxy == ModeProxy::Manuel,
                egui::TextEdit::singleline(&mut g.proxy_hote)
                    .desired_width(220.0)
                    .hint_text("proxy.exemple.fr"),
            );
            ui.add_enabled(
                g.proxy == ModeProxy::Manuel,
                egui::DragValue::new(&mut g.proxy_port).range(1..=65535),
            );
        });
        note(
            ui,
            tr(
                "IMAP passe par un tunnel CONNECT vers le port 993 ; proxy authentifié non pris en charge.",
                "IMAP goes through a CONNECT tunnel to port 993; authenticated proxies are not supported.",
            ),
        );
        ui.add_space(8.0);
        titre(ui, tr("Configuration", "Settings file"));
        ui.horizontal(|ui| {
            if ui.button(tr("Exporter…", "Export…")).clicked() {
                let mut copie = self.cfg.clone();
                copie.normaliser();
                if let Some(p) = choisir_fichier(true) {
                    self.message = Some(match copie.vers_toml().and_then(|t| std::fs::write(&p, t)) {
                        Ok(()) => (trs(format!("Configuration exportée (sans secret) : {}", p.display()), format!("Settings exported (no secret): {}", p.display())), false),
                        Err(e) => (format!("{e}"), true),
                    });
                }
            }
            if ui.button(tr("Importer…", "Import…")).clicked()
                && let Some(p) = choisir_fichier(false)
            {
                match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| Config::depuis_toml(&t)) {
                    Ok(c) => {
                        self.cfg = c;
                        lang::definir(self.cfg.langue);
                        appliquer_theme(ui.ctx(), self.cfg.affichage.theme);
                        self.message = Some((
                            tr("Configuration importée : saisissez les mots de passe des comptes, puis Enregistrer.", "Settings imported: enter the account passwords, then Save.").into(),
                            false,
                        ));
                    }
                    Err(e) => self.message = Some((format!("{} {e}", tr("Import impossible :", "Import failed:")), true)),
                }
            }
            if ui.button(tr("Ouvrir le journal", "Open the log")).clicked() {
                let p = crate::journal::chemin();
                if p.exists() {
                    systeme::ouvrir(&p.display().to_string());
                } else {
                    self.message = Some((tr("Le journal est vide pour l'instant.", "The log is empty for now.").into(), false));
                }
            }
            if ui.button(tr("Dossier des réglages", "Settings folder")).clicked() {
                let _ = std::fs::create_dir_all(config::dossier_config());
                systeme::ouvrir(&config::dossier_config().display().to_string());
            }
        });
        ui.add_space(12.0);
        note(
            ui,
            &format!(
                "VeilleCourrier {} · {}",
                config::VERSION,
                config::chemin_config().display()
            ),
        );
    }
}

/// Test d'un compte (fil séparé).
fn tester(c: &Compte, general: &config::General) -> Result<String, String> {
    match c.protocole {
        Protocole::Ews => crate::ews::tester(c, general).map_err(|e| format!("{e:#}")),
        Protocole::Imap => {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?;
            rt.block_on(async {
                let ctx = crate::superviseur::Contexte {
                    emetteur: Arc::new(|_| {}),
                    annuler: tokio_util::sync::CancellationToken::new(),
                    verifier: Arc::new(tokio::sync::Notify::new()),
                    proxy: crate::net::resoudre_proxy(general),
                    general: general.clone(),
                };
                match tokio::time::timeout(
                    std::time::Duration::from_secs(90),
                    crate::imap::tester(c, &ctx),
                )
                .await
                {
                    Ok(r) => r.map_err(|e| format!("{e:#}")),
                    Err(_) => Err(tr("délai dépassé", "timed out").into()),
                }
            })
        }
    }
}

// ---------------------------------------------------------------------- Aide

fn ligne_riche(ui: &mut egui::Ui, texte: &str, taille: f32, couleur: Color32) {
    let mut job = egui::text::LayoutJob::default();
    for (s, gras, code) in aide::segments(texte) {
        let fmt = egui::TextFormat {
            font_id: if code {
                FontId::monospace(taille - 1.0)
            } else if gras {
                FontId::new(taille, FontFamily::Name("titre".into()))
            } else {
                FontId::proportional(taille)
            },
            color: if code {
                k().or_pale
            } else if gras {
                k().gras
            } else {
                couleur
            },
            background: if code { k().code } else { Color32::TRANSPARENT },
            ..Default::default()
        };
        job.append(&s, 0.0, fmt);
    }
    job.wrap.max_width = ui.available_width();
    ui.label(job);
}

fn ui_aide(ui: &mut egui::Ui) {
    let texte = k().texte;
    for b in aide::analyser(aide::texte()) {
        match b {
            Bloc::Titre1(t) => {
                ui.label(
                    RichText::new(t)
                        .family(FontFamily::Name("titre".into()))
                        .size(26.0)
                        .color(k().or),
                );
                let (r, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width().min(600.0), 2.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(r, 0.0, k().or);
            }
            Bloc::Titre2(t) => {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(t)
                        .family(FontFamily::Name("titre".into()))
                        .size(19.0)
                        .color(k().or),
                );
            }
            Bloc::Titre3(t) => {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(t)
                        .family(FontFamily::Name("titre".into()))
                        .size(16.0)
                        .color(k().or_pale),
                );
            }
            Bloc::Puce(t) => {
                ui.horizontal_top(|ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new("◆").size(10.0).color(k().or));
                    ui.vertical(|ui| ligne_riche(ui, t, 14.5, texte));
                });
            }
            Bloc::Note(t) => {
                encadre(ui, |ui| ligne_riche(ui, t, 13.5, k().or_pale));
            }
            Bloc::Code(lignes) => {
                egui::Frame::new()
                    .fill(k().code)
                    .inner_margin(8)
                    .corner_radius(6)
                    .show(ui, |ui| {
                        for l in lignes {
                            ui.label(RichText::new(l).monospace().color(k().or_pale));
                        }
                    });
            }
            Bloc::Paragraphe(p) => ligne_riche(ui, &p, 14.5, texte),
            Bloc::Espace => ui.add_space(4.0),
        }
    }
    ui.add_space(20.0);
}
