//! Configuration de VeilleCourrier (fichier TOML sans aucun secret).
//!
//! Emplacement : `%APPDATA%\VeilleCourrier\config.toml`.
//! Les mots de passe et jetons sont rangés à part, chiffrés par DPAPI
//! (voir `secrets.rs`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::lang::{Langue, tr};

pub const NOM_APPLI: &str = "VeilleCourrier";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Après un signalement, et tant que des messages signalés restent non lus, leur état
/// est relu au moins à ce rythme (en secondes), même si le serveur ne prévient pas d'une
/// lecture faite ailleurs.
pub const RELECTURE_LUS_S: u64 = 30;
/// Durée de cette relecture rapprochée après le dernier signalement (ensuite : rythme
/// normal du compte, pour ne pas solliciter le serveur indéfiniment).
pub const RELECTURE_LUS_DUREE_S: u64 = 3600;

/// Relecture rapprochée de l'état « lu » en cours ?
pub fn relecture_rapprochee(suivis: bool, dernier_signal: Option<std::time::Instant>) -> bool {
    suivis && dernier_signal.is_some_and(|t| t.elapsed().as_secs() < RELECTURE_LUS_DUREE_S)
}

// ---------------------------------------------------------------------------
// Emplacements
// ---------------------------------------------------------------------------

/// Dossier de configuration (itinérant) : %APPDATA%\VeilleCourrier
pub fn dossier_config() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    base.join(NOM_APPLI)
}

/// Dossier des données locales (journal) : %LOCALAPPDATA%\VeilleCourrier
pub fn dossier_local() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join(NOM_APPLI)
}

pub fn chemin_config() -> PathBuf {
    dossier_config().join("config.toml")
}

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Coin {
    #[default]
    BasDroite,
    BasGauche,
    HautDroite,
    HautGauche,
}

impl Coin {
    pub const TOUS: [Coin; 4] = [
        Coin::BasDroite,
        Coin::BasGauche,
        Coin::HautDroite,
        Coin::HautGauche,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            Coin::BasDroite => tr("En bas à droite", "Bottom right"),
            Coin::BasGauche => tr("En bas à gauche", "Bottom left"),
            Coin::HautDroite => tr("En haut à droite", "Top right"),
            Coin::HautGauche => tr("En haut à gauche", "Top left"),
        }
    }
}

/// Forme de l'alerte.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum StyleAlerte {
    /// Carte dans un coin de l'écran, qui disparaît seule.
    #[default]
    Coin,
    /// Carte déplaçable à la souris ; sa position est mémorisée.
    Flottante,
    /// Volet latéral replié en liseré, ouvert quand la souris bute sur le bord.
    Laterale,
}

impl StyleAlerte {
    pub const TOUS: [StyleAlerte; 3] = [
        StyleAlerte::Coin,
        StyleAlerte::Flottante,
        StyleAlerte::Laterale,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            StyleAlerte::Coin => tr("Carte dans un coin de l'écran", "Card in a screen corner"),
            StyleAlerte::Flottante => tr(
                "Fenêtre flottante (déplaçable, position mémorisée)",
                "Floating window (movable, position remembered)",
            ),
            StyleAlerte::Laterale => tr(
                "Volet latéral discret (liseré au bord de l'écran)",
                "Discreet side panel (thin strip at the screen edge)",
            ),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Cote {
    #[default]
    Droite,
    Gauche,
}

impl Cote {
    pub fn libelle(self) -> &'static str {
        match self {
            Cote::Droite => tr("Bord droit", "Right edge"),
            Cote::Gauche => tr("Bord gauche", "Left edge"),
        }
    }
}

/// Ce qui est montré de l'expéditeur.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModeExpediteur {
    /// « Jean Dupont <jean.dupont@exemple.fr> »
    Complet,
    /// « Jean Dupont » (ou « jean.dupont@… » s'il n'y a pas de nom)
    #[default]
    Nom,
    /// « J. D. »
    Initiales,
    /// « Nouveau message »
    Masque,
}

impl ModeExpediteur {
    pub const TOUS: [ModeExpediteur; 4] = [
        ModeExpediteur::Complet,
        ModeExpediteur::Nom,
        ModeExpediteur::Initiales,
        ModeExpediteur::Masque,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            ModeExpediteur::Complet => tr("Nom et adresse complète", "Full name and address"),
            ModeExpediteur::Nom => tr("Nom seul (recommandé)", "Name only (recommended)"),
            ModeExpediteur::Initiales => tr("Initiales seulement", "Initials only"),
            ModeExpediteur::Masque => {
                tr("Masqué (« Nouveau message »)", "Hidden (\"New message\")")
            }
        }
    }
    pub fn exemple(self) -> &'static str {
        match self {
            ModeExpediteur::Complet => "Jean Dupont <jean.dupont@exemple.fr>",
            ModeExpediteur::Nom => "Jean Dupont",
            ModeExpediteur::Initiales => "J. D.",
            ModeExpediteur::Masque => tr("Nouveau message", "New message"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Bleu nuit et or (thème maison).
    #[default]
    Nuit,
    /// Ivoire et bleu nuit.
    Clair,
    /// Suit le mode clair/sombre de Windows.
    Auto,
}

impl Theme {
    pub const TOUS: [Theme; 3] = [Theme::Nuit, Theme::Clair, Theme::Auto];
    pub fn libelle(self) -> &'static str {
        match self {
            Theme::Nuit => tr("Bleu nuit et or", "Midnight blue and gold"),
            Theme::Clair => tr("Ivoire et bleu nuit", "Ivory and midnight blue"),
            Theme::Auto => tr("Comme Windows", "Same as Windows"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModeProxy {
    /// Connexion directe.
    #[default]
    Aucun,
    /// Proxy déclaré dans Windows (paramètres Internet).
    Systeme,
    /// Proxy HTTP saisi à la main.
    Manuel,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Protocole {
    #[default]
    Imap,
    /// Exchange Web Services (Exchange sur site).
    Ews,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Auth {
    /// Mot de passe (de préférence un mot de passe d'application).
    #[default]
    MotDePasse,
    /// OAuth2 Google (connexion dans le navigateur).
    OauthGoogle,
    /// OAuth2 Microsoft (Outlook.com / Hotmail / Live).
    OauthMicrosoft,
    /// Session Windows (Kerberos / NTLM) : Exchange sur site uniquement.
    Windows,
}

impl Auth {
    pub fn libelle(self) -> &'static str {
        match self {
            Auth::MotDePasse => tr("Mot de passe d'application", "App password"),
            Auth::OauthGoogle => tr("OAuth2 Google (navigateur)", "OAuth2 Google (browser)"),
            Auth::OauthMicrosoft => tr(
                "OAuth2 Microsoft (navigateur)",
                "OAuth2 Microsoft (browser)",
            ),
            Auth::Windows => tr(
                "Session Windows (Kerberos/NTLM)",
                "Windows session (Kerberos/NTLM)",
            ),
        }
    }
    pub fn est_oauth(self) -> bool {
        matches!(self, Auth::OauthGoogle | Auth::OauthMicrosoft)
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModeSurveillance {
    /// IMAP IDLE : le serveur prévient immédiatement.
    #[default]
    Push,
    /// Relève périodique.
    Releve,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Compte {
    /// Identifiant interne (hexadécimal), sert aussi à nommer les secrets.
    pub id: String,
    pub nom: String,
    pub actif: bool,
    /// Clé du profil fournisseur (gmail, infomaniak, orange...).
    pub fournisseur: String,
    pub protocole: Protocole,
    pub hote: String,
    pub port: u16,
    pub utilisateur: String,
    pub auth: Auth,
    /// OAuth2 : identifiant de l'application inscrite (Google Cloud / Entra).
    pub oauth_client_id: String,
    /// OAuth2 Microsoft : locataire (consumers, common, organizations ou GUID).
    pub oauth_tenant: String,
    /// EWS : URL complète du service, https obligatoire.
    pub ews_url: String,
    pub couleur: String,
    pub lettre: String,
    pub mode: ModeSurveillance,
    pub intervalle_s: u32,
    pub dossiers: Vec<String>,
    /// Ce qui s'ouvre au clic : URL du webmail ou programme (outlook.exe...).
    pub ouvrir: String,
    pub annonce: bool,
    /// Nom prononcé par l'annonce vocale (« Gmail », « la messagerie du bureau »...).
    pub nom_annonce: String,
    pub vip: Vec<String>,
    pub ignores: Vec<String>,
    pub vip_seulement: bool,
}

impl Default for Compte {
    fn default() -> Self {
        Compte {
            id: nouvel_id(),
            nom: String::new(),
            actif: true,
            fournisseur: "imap".into(),
            protocole: Protocole::Imap,
            hote: String::new(),
            port: 993,
            utilisateur: String::new(),
            auth: Auth::MotDePasse,
            oauth_client_id: String::new(),
            oauth_tenant: "consumers".into(),
            ews_url: String::new(),
            couleur: "#378ADD".into(),
            lettre: String::new(),
            mode: ModeSurveillance::Push,
            intervalle_s: 120,
            dossiers: vec!["INBOX".into()],
            ouvrir: String::new(),
            annonce: true,
            nom_annonce: String::new(),
            vip: Vec::new(),
            ignores: Vec::new(),
            vip_seulement: false,
        }
    }
}

impl Compte {
    /// Couleur RGB du compte (gris si la valeur est invalide).
    pub fn rgb(&self) -> [u8; 3] {
        parse_couleur(&self.couleur).unwrap_or([0x87, 0x87, 0x87])
    }

    /// Lettre affichée dans le point (1er caractère du nom à défaut).
    pub fn lettre_affichee(&self) -> String {
        let src = if self.lettre.trim().is_empty() {
            self.nom.trim()
        } else {
            self.lettre.trim()
        };
        src.chars()
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default()
    }

    pub fn nom_pour_annonce(&self) -> &str {
        if self.nom_annonce.trim().is_empty() {
            self.nom.trim()
        } else {
            self.nom_annonce.trim()
        }
    }

    /// Intervalle de relève borné (30 s à 1 h).
    pub fn intervalle(&self) -> u32 {
        self.intervalle_s.clamp(30, 3600)
    }

    /// Dossiers à surveiller (INBOX si la liste est vide).
    pub fn dossiers_effectifs(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .dossiers
            .iter()
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty())
            .collect();
        v.dedup();
        if v.is_empty() {
            v.push("INBOX".into());
        }
        v.truncate(5);
        v
    }

    /// Contrôle la cohérence du compte. Renvoie la liste des problèmes.
    pub fn valider(&self) -> Vec<String> {
        let mut e = Vec::new();
        if self.nom.trim().is_empty() {
            e.push(
                tr(
                    "Le nom du compte est obligatoire.",
                    "The account name is required.",
                )
                .to_string(),
            );
        }
        if parse_couleur(&self.couleur).is_none() {
            e.push(
                tr(
                    "La couleur doit être au format #RRGGBB.",
                    "The colour must use the #RRGGBB format.",
                )
                .to_string(),
            );
        }
        match self.protocole {
            Protocole::Imap => {
                if !hote_valide(&self.hote) {
                    e.push(
                        tr(
                            "Le serveur IMAP est invalide.",
                            "The IMAP server is invalid.",
                        )
                        .to_string(),
                    );
                }
                if self.port == 0 {
                    e.push(tr("Le port est invalide.", "The port is invalid.").to_string());
                }
                if self.utilisateur.trim().is_empty() {
                    e.push(
                        tr(
                            "L'identifiant est obligatoire.",
                            "The user name is required.",
                        )
                        .to_string(),
                    );
                }
                if self.auth == Auth::Windows {
                    e.push(
                        tr(
                            "La session Windows n'est possible qu'avec Exchange (EWS).",
                            "Windows session sign-in only works with Exchange (EWS).",
                        )
                        .to_string(),
                    );
                }
                if self.auth.est_oauth() && self.oauth_client_id.trim().is_empty() {
                    e.push(
                        tr(
                            "OAuth2 : l'identifiant d'application (client ID) est obligatoire.",
                            "OAuth2: the application (client) ID is required.",
                        )
                        .to_string(),
                    );
                }
                for d in &self.dossiers {
                    if d.contains(['"', '\r', '\n', '\\']) {
                        e.push(
                            tr(
                                "Un nom de dossier contient un caractère interdit.",
                                "A folder name contains a forbidden character.",
                            )
                            .to_string(),
                        );
                        break;
                    }
                }
            }
            Protocole::Ews => {
                let u = self.ews_url.trim().to_ascii_lowercase();
                if !u.starts_with("https://") || u.len() < 12 {
                    e.push(
                        tr(
                            "L'URL EWS doit commencer par https:// (ex. https://msg.exemple.fr/EWS/Exchange.asmx).",
                            "The EWS URL must start with https:// (e.g. https://mail.example.com/EWS/Exchange.asmx).",
                        )
                        .to_string(),
                    );
                }
                if self.auth.est_oauth() {
                    e.push(
                        tr(
                            "OAuth2 n'est pas proposé pour Exchange sur site.",
                            "OAuth2 is not offered for on-premises Exchange.",
                        )
                        .to_string(),
                    );
                }
                if self.auth == Auth::MotDePasse && self.utilisateur.trim().is_empty() {
                    e.push(
                        tr(
                            "L'identifiant est obligatoire (DOMAINE\\compte ou adresse).",
                            "The user name is required (DOMAIN\\user or address).",
                        )
                        .to_string(),
                    );
                }
            }
        }
        e
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Affichage {
    pub style: StyleAlerte,
    /// Fenêtre flottante : position mémorisée (coin haut gauche, pixels écran).
    pub flottante_x: Option<i32>,
    pub flottante_y: Option<i32>,
    /// Volet latéral : bord, position verticale du liseré (% de la hauteur), délai d'ouverture.
    pub lateral_cote: Cote,
    pub lateral_position: u8,
    pub lateral_delai_ms: u32,
    /// Volet latéral : s'ouvre seul quelques secondes à l'arrivée d'un courrier.
    pub lateral_ouverture_auto: bool,
    /// Zoom du contenu de l'alerte, en % (80 à 250) : texte et points plus grands.
    pub zoom: u16,
    pub duree_s: u32,
    /// 0 = écran principal, 1..n = numéro d'écran.
    pub ecran: u32,
    pub coin: Coin,
    pub mode_expediteur: ModeExpediteur,
    pub max_lignes: u32,
    /// Messages précédents affichés en petit sous le plus récent de chaque compte (0 à 5).
    pub precedents: u8,
    /// Opacité en % (60 à 100).
    pub opacite: u8,
    pub lettre_dans_point: bool,
    pub theme: Theme,
    pub signaler_erreurs: bool,
}

impl Default for Affichage {
    fn default() -> Self {
        Affichage {
            style: StyleAlerte::Coin,
            flottante_x: None,
            flottante_y: None,
            lateral_cote: Cote::Droite,
            lateral_position: 50,
            lateral_delai_ms: 500,
            lateral_ouverture_auto: false,
            zoom: 100,
            duree_s: 30,
            ecran: 0,
            coin: Coin::BasDroite,
            mode_expediteur: ModeExpediteur::Nom,
            max_lignes: 8,
            precedents: 5,
            opacite: 96,
            lettre_dans_point: true,
            theme: Theme::Nuit,
            signaler_erreurs: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Son {
    pub annonce_vocale: bool,
    pub carillon: bool,
    /// Volume de la voix (0 à 100).
    pub volume: u8,
}

impl Default for Son {
    fn default() -> Self {
        Son {
            annonce_vocale: false,
            carillon: true,
            volume: 80,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Silence {
    /// Pas d'alerte quand une application est en plein écran ou en présentation.
    pub plein_ecran: bool,
    pub plage_active: bool,
    pub debut: String,
    pub fin: String,
}

impl Default for Silence {
    fn default() -> Self {
        Silence {
            plein_ecran: true,
            plage_active: false,
            debut: "20:00".into(),
            fin: "07:30".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct General {
    pub demarrage_windows: bool,
    pub proxy: ModeProxy,
    pub proxy_hote: String,
    pub proxy_port: u16,
    pub journal: bool,
    /// Recherche des nouvelles versions sur GitHub (au démarrage puis toutes les 6 heures).
    pub maj_verifier: bool,
    /// Nouvelle version installée automatiquement (sinon, proposée).
    pub maj_auto: bool,
}

impl Default for General {
    fn default() -> Self {
        General {
            demarrage_windows: true,
            proxy: ModeProxy::Aucun,
            proxy_hote: String::new(),
            proxy_port: 8080,
            journal: true,
            maj_verifier: true,
            maj_auto: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Config {
    pub langue: Langue,
    pub affichage: Affichage,
    pub son: Son,
    pub silence: Silence,
    pub general: General,
    pub comptes: Vec<Compte>,
}

/// Résultat du chargement : la configuration et un éventuel avertissement.
pub struct Chargement {
    pub config: Config,
    pub avertissement: Option<String>,
}

impl Config {
    pub fn charger() -> Chargement {
        let chemin = chemin_config();
        match std::fs::read_to_string(&chemin) {
            Ok(txt) => {
                let txt = txt.trim_start_matches('\u{feff}');
                match toml::from_str::<Config>(txt) {
                    Ok(mut c) => {
                        c.normaliser();
                        Chargement {
                            config: c,
                            avertissement: None,
                        }
                    }
                    Err(e) => {
                        // On garde une copie du fichier illisible au lieu de l'écraser.
                        let copie = chemin.with_extension("toml.illisible");
                        let _ = std::fs::copy(&chemin, &copie);
                        Chargement {
                            config: Config::default(),
                            avertissement: Some(format!(
                                "{} {} ({})",
                                tr(
                                    "Configuration illisible, valeurs par défaut utilisées. Copie :",
                                    "Unreadable configuration, defaults used. Copy:"
                                ),
                                copie.display(),
                                e.message()
                            )),
                        }
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Chargement {
                config: Config::default(),
                avertissement: None,
            },
            Err(e) => Chargement {
                config: Config::default(),
                avertissement: Some(format!(
                    "{} {e}",
                    tr(
                        "Lecture de la configuration impossible :",
                        "Cannot read the configuration:"
                    )
                )),
            },
        }
    }

    /// Enregistrement atomique (fichier temporaire puis remplacement).
    pub fn enregistrer(&self) -> std::io::Result<()> {
        let dossier = dossier_config();
        std::fs::create_dir_all(&dossier)?;
        let txt = self.vers_toml()?;
        let tmp = dossier.join("config.toml.tmp");
        std::fs::write(&tmp, txt.as_bytes())?;
        std::fs::rename(&tmp, chemin_config())
    }

    pub fn vers_toml(&self) -> std::io::Result<String> {
        let corps = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        Ok(format!(
            "# {NOM_APPLI} {VERSION} - configuration (aucun mot de passe ici)\n# {NOM_APPLI} {VERSION} - settings (no password stored here)\n\n{corps}"
        ))
    }

    /// Lit une configuration exportée (import).
    pub fn depuis_toml(txt: &str) -> Result<Config, String> {
        let mut c: Config = toml::from_str(txt.trim_start_matches('\u{feff}'))
            .map_err(|e| e.message().to_string())?;
        c.normaliser();
        Ok(c)
    }

    /// Corrige les valeurs hors bornes et les identifiants manquants ou en double.
    pub fn normaliser(&mut self) {
        let a = &mut self.affichage;
        a.duree_s = a.duree_s.clamp(3, 3600);
        a.max_lignes = a.max_lignes.clamp(1, 15);
        a.precedents = a.precedents.min(crate::tableau::MAX_PRECEDENTS as u8);
        a.opacite = a.opacite.clamp(60, 100);
        a.ecran = a.ecran.min(8);
        a.lateral_position = a.lateral_position.clamp(5, 95);
        a.lateral_delai_ms = a.lateral_delai_ms.min(3000);
        a.zoom = if a.zoom == 0 {
            100
        } else {
            a.zoom.clamp(80, 250)
        };
        self.son.volume = self.son.volume.min(100);
        if self.general.proxy_port == 0 {
            self.general.proxy_port = 8080;
        }
        let mut vus = std::collections::HashSet::new();
        for c in &mut self.comptes {
            if !id_valide(&c.id) || !vus.insert(c.id.clone()) {
                c.id = nouvel_id();
                vus.insert(c.id.clone());
            }
            if c.oauth_tenant.trim().is_empty() {
                c.oauth_tenant = "consumers".into();
            }
        }
    }

    pub fn compte(&self, id: &str) -> Option<&Compte> {
        self.comptes.iter().find(|c| c.id == id)
    }
}

// ---------------------------------------------------------------------------
// Outils
// ---------------------------------------------------------------------------

/// Nouvel identifiant aléatoire de 16 caractères hexadécimaux.
pub fn nouvel_id() -> String {
    let mut b = [0u8; 8];
    if getrandom::fill(&mut b).is_err() {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        b = (n as u64).to_le_bytes();
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn id_valide(id: &str) -> bool {
    (8..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn parse_couleur(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().strip_prefix('#')?;
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

pub fn couleur_hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

fn hote_valide(h: &str) -> bool {
    let h = h.trim();
    !h.is_empty()
        && h.len() <= 253
        && h.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b':')
}

// ---------------------------------------------------------------------------
// Profils de fournisseurs
// ---------------------------------------------------------------------------

pub struct Fournisseur {
    pub cle: &'static str,
    pub nom: &'static str,
    pub protocole: Protocole,
    pub hote: &'static str,
    pub port: u16,
    pub auth: Auth,
    pub webmail: &'static str,
    pub couleur: &'static str,
    /// Conseil court affiché dans l'éditeur de compte.
    pub conseil_fr: &'static str,
    pub conseil_en: &'static str,
}

pub const FOURNISSEURS: &[Fournisseur] = &[
    Fournisseur {
        cle: "gmail",
        nom: "Gmail",
        protocole: Protocole::Imap,
        hote: "imap.gmail.com",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://mail.google.com/",
        couleur: "#E24B4A",
        conseil_fr: "Mot de passe d'application obligatoire : activez la validation en deux étapes puis créez-le sur myaccount.google.com/apppasswords. Comptes Google Workspace : OAuth2 uniquement.",
        conseil_en: "An app password is required: turn on 2-Step Verification, then create one at myaccount.google.com/apppasswords. Google Workspace accounts: OAuth2 only.",
    },
    Fournisseur {
        cle: "outlookcom",
        nom: "Outlook.com / Hotmail / Live",
        protocole: Protocole::Imap,
        hote: "outlook.office365.com",
        port: 993,
        auth: Auth::OauthMicrosoft,
        webmail: "https://outlook.live.com/mail/",
        couleur: "#185FA5",
        conseil_fr: "Microsoft refuse tout mot de passe en IMAP depuis septembre 2024 : OAuth2 obligatoire (voir l'aide, chapitre OAuth2).",
        conseil_en: "Microsoft has refused passwords over IMAP since September 2024: OAuth2 is required (see Help, OAuth2 chapter).",
    },
    Fournisseur {
        cle: "infomaniak",
        nom: "Infomaniak",
        protocole: Protocole::Imap,
        hote: "mail.infomaniak.com",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://mail.infomaniak.com/",
        couleur: "#639922",
        conseil_fr: "Utilisez un mot de passe créé pour cette adresse mail (Manager ou Mail Infomaniak), pas celui de votre compte Infomaniak.",
        conseil_en: "Use a password created for this mail address (Manager or Infomaniak Mail), not your Infomaniak account password.",
    },
    Fournisseur {
        cle: "orange",
        nom: "Orange",
        protocole: Protocole::Imap,
        hote: "imap.orange.fr",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://messagerie.orange.fr/",
        couleur: "#D85A30",
        conseil_fr: "Créez un « mot de passe pour logiciels et applications de messagerie tiers » : Espace client > Infos personnelles > Connexion et sécurité. L'accès IMAP doit être autorisé.",
        conseil_en: "Create a \"password for third-party mail software and apps\": Customer area > Personal info > Sign-in and security. IMAP access must be allowed.",
    },
    Fournisseur {
        cle: "yahoo",
        nom: "Yahoo Mail",
        protocole: Protocole::Imap,
        hote: "imap.mail.yahoo.com",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://mail.yahoo.com/",
        couleur: "#7F77DD",
        conseil_fr: "Mot de passe d'application obligatoire : Sécurité du compte > Générer un mot de passe d'application.",
        conseil_en: "An app password is required: Account security > Generate app password.",
    },
    Fournisseur {
        cle: "icloud",
        nom: "iCloud Mail",
        protocole: Protocole::Imap,
        hote: "imap.mail.me.com",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://www.icloud.com/mail/",
        couleur: "#878787",
        conseil_fr: "Mot de passe pour application obligatoire (account.apple.com > Connexion et sécurité).",
        conseil_en: "An app-specific password is required (account.apple.com > Sign-In and Security).",
    },
    Fournisseur {
        cle: "free",
        nom: "Free",
        protocole: Protocole::Imap,
        hote: "imap.free.fr",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://webmail.free.fr/",
        couleur: "#A32D2D",
        conseil_fr: "Identifiant = partie avant @free.fr. L'accès IMAP doit être activé dans l'espace abonné.",
        conseil_en: "User name = the part before @free.fr. IMAP access must be enabled in the subscriber area.",
    },
    Fournisseur {
        cle: "nordnet",
        nom: "Nordnet",
        protocole: Protocole::Imap,
        hote: "imap.nordnet.fr",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://www.nordnet.com/messagerie",
        couleur: "#D85A30",
        conseil_fr: "Identifiant = partie avant @nordnet.fr (sans le domaine). Mot de passe de la boîte de messagerie.",
        conseil_en: "User name = the part before @nordnet.fr (without the domain). Mailbox password.",
    },
    Fournisseur {
        cle: "sfr",
        nom: "SFR",
        protocole: Protocole::Imap,
        hote: "imap.sfr.fr",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://webmail.sfr.fr/",
        couleur: "#E24B4A",
        conseil_fr: "Identifiant = adresse complète.",
        conseil_en: "User name = full address.",
    },
    Fournisseur {
        cle: "laposte",
        nom: "La Poste (laposte.net)",
        protocole: Protocole::Imap,
        hote: "imap.laposte.net",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://www.laposte.net/accueil",
        couleur: "#EF9F27",
        conseil_fr: "L'accès par logiciel de messagerie doit être autorisé dans les paramètres du compte.",
        conseil_en: "Access from mail software must be allowed in the account settings.",
    },
    Fournisseur {
        cle: "exchange",
        nom: "Exchange sur site (EWS)",
        protocole: Protocole::Ews,
        hote: "",
        port: 443,
        auth: Auth::Windows,
        webmail: "outlook.exe",
        couleur: "#378ADD",
        conseil_fr: "Session Windows : aucun mot de passe stocké. URL type : https://serveur/EWS/Exchange.asmx. Seule la boîte de réception est surveillée.",
        conseil_en: "Windows session: no password stored. Typical URL: https://server/EWS/Exchange.asmx. Only the Inbox is watched.",
    },
    Fournisseur {
        cle: "tuta",
        nom: "Tuta (via transfert)",
        protocole: Protocole::Imap,
        hote: "",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "https://app.tuta.com/",
        couleur: "#A32D2D",
        conseil_fr: "Tuta n'offre ni IMAP ni API. Possible seulement avec une offre Business et domaine personnalisé : le transfert automatique (activé par le support Tuta) envoie une copie vers une autre boîte, que l'on surveille ici avec ses propres réglages IMAP.",
        conseil_en: "Tuta offers neither IMAP nor an API. Only possible with a Business plan and custom domain: automatic forwarding (enabled by Tuta support) sends a copy to another mailbox, which is watched here with its own IMAP settings.",
    },
    Fournisseur {
        cle: "imap",
        nom: "Autre (IMAP générique)",
        protocole: Protocole::Imap,
        hote: "",
        port: 993,
        auth: Auth::MotDePasse,
        webmail: "",
        couleur: "#1D9E75",
        conseil_fr: "IMAP sur TLS (port 993). Les connexions non chiffrées sont refusées.",
        conseil_en: "IMAP over TLS (port 993). Unencrypted connections are refused.",
    },
];

pub fn fournisseur(cle: &str) -> &'static Fournisseur {
    FOURNISSEURS
        .iter()
        .find(|f| f.cle == cle)
        .unwrap_or(&FOURNISSEURS[FOURNISSEURS.len() - 1])
}

impl Fournisseur {
    pub fn conseil(&self) -> &'static str {
        tr(self.conseil_fr, self.conseil_en)
    }

    /// Nouveau compte prérempli pour ce fournisseur.
    pub fn nouveau_compte(&self) -> Compte {
        let nom = if self.cle == "imap" || self.cle == "tuta" {
            String::new()
        } else {
            self.nom.split(" (").next().unwrap_or(self.nom).to_string()
        };
        Compte {
            nom: nom.clone(),
            fournisseur: self.cle.into(),
            protocole: self.protocole,
            hote: self.hote.into(),
            port: self.port,
            auth: self.auth,
            couleur: self.couleur.into(),
            ouvrir: self.webmail.into(),
            nom_annonce: nom,
            mode: if self.protocole == Protocole::Ews {
                ModeSurveillance::Releve
            } else {
                ModeSurveillance::Push
            },
            intervalle_s: if self.protocole == Protocole::Ews {
                60
            } else {
                120
            },
            ..Compte::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn couleur_aller_retour() {
        assert_eq!(parse_couleur("#E24B4A"), Some([0xE2, 0x4B, 0x4A]));
        assert_eq!(parse_couleur("e24b4a"), None);
        assert_eq!(parse_couleur("#E24B4"), None);
        assert_eq!(parse_couleur("#GGGGGG"), None);
        assert_eq!(couleur_hex([1, 2, 255]), "#0102FF");
    }

    #[test]
    fn toml_aller_retour() {
        let mut c = Config::default();
        c.comptes.push(fournisseur("gmail").nouveau_compte());
        c.comptes.push(fournisseur("exchange").nouveau_compte());
        let t = c.vers_toml().unwrap();
        let c2 = Config::depuis_toml(&t).unwrap();
        assert_eq!(c, c2);
        assert!(!t.to_lowercase().contains("password ="));
    }

    #[test]
    fn toml_partiel_et_bom() {
        let c = Config::depuis_toml(
            "\u{feff}langue = \"en\"\n[affichage]\nduree_s = 1\nopacite = 10\n",
        )
        .unwrap();
        assert_eq!(c.langue, Langue::En);
        assert_eq!(c.affichage.duree_s, 3);
        assert_eq!(c.affichage.opacite, 60);
        assert_eq!(c.affichage.max_lignes, 8);
        assert_eq!(c.affichage.style, StyleAlerte::Coin);
        let c = Config::depuis_toml(
            "[affichage]\nstyle = \"laterale\"\nlateral_delai_ms = 99999\nflottante_x = -1200\n",
        )
        .unwrap();
        assert_eq!(c.affichage.style, StyleAlerte::Laterale);
        assert_eq!(c.affichage.lateral_delai_ms, 3000);
        assert_eq!(c.affichage.flottante_x, Some(-1200));
        assert_eq!(c.affichage.zoom, 100);
        assert_eq!(
            Config::depuis_toml("[affichage]\nzoom = 900\n")
                .unwrap()
                .affichage
                .zoom,
            250
        );
    }

    #[test]
    fn ids_corriges() {
        let mut c = Config::default();
        let a = Compte {
            id: "bad id".into(),
            ..Compte::default()
        };
        let b = a.clone();
        c.comptes = vec![a, b];
        c.normaliser();
        assert!(id_valide(&c.comptes[0].id));
        assert_ne!(c.comptes[0].id, c.comptes[1].id);
    }

    #[test]
    fn validation() {
        let mut g = fournisseur("gmail").nouveau_compte();
        assert!(!g.valider().is_empty()); // identifiant manquant
        g.utilisateur = "moi@gmail.com".into();
        assert!(g.valider().is_empty());
        let mut e = fournisseur("exchange").nouveau_compte();
        e.ews_url = "http://x/EWS/Exchange.asmx".into();
        assert!(!e.valider().is_empty());
        e.ews_url = "https://msg.exemple.fr/EWS/Exchange.asmx".into();
        assert!(e.valider().is_empty());
        let mut o = fournisseur("outlookcom").nouveau_compte();
        o.utilisateur = "a@outlook.fr".into();
        assert!(!o.valider().is_empty()); // client id manquant
    }

    #[test]
    fn dossiers_et_lettre() {
        let mut c = Compte {
            nom: "gmail perso".into(),
            dossiers: vec![" ".into(), "INBOX".into(), "INBOX".into()],
            ..Compte::default()
        };
        assert_eq!(c.dossiers_effectifs(), vec!["INBOX".to_string()]);
        assert_eq!(c.lettre_affichee(), "G");
        c.lettre = "x".into();
        assert_eq!(c.lettre_affichee(), "X");
    }
}
