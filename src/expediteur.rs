//! Lecture de l'en-tête « From » et présentation de l'expéditeur.
//!
//! Seul cet en-tête est demandé au serveur : ni objet, ni corps, ni pièce jointe.

use crate::config::ModeExpediteur;
use crate::lang::tr;
use base64::Engine;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expediteur {
    pub nom: Option<String>,
    pub adresse: Option<String>,
    /// Identifiant du message sur le serveur (dossier + UID, ou identifiant EWS) :
    /// permet de retirer l'alerte quand le message est lu ailleurs.
    pub cle: Option<String>,
    /// Heure de signalement (HH:MM), posée par le tableau d'alerte.
    pub heure: String,
}

const LONGUEUR_MAX: usize = 60;

impl Expediteur {
    pub fn avec_cle(mut self, cle: String) -> Self {
        self.cle = Some(cle);
        self
    }

    pub fn nouveau(nom: Option<String>, adresse: Option<String>) -> Self {
        let nom = nom.map(|n| nettoyer(&n)).filter(|n| !n.is_empty());
        let adresse = adresse
            .map(|a| nettoyer(&a).trim_matches(['<', '>']).to_string())
            .filter(|a| a.contains('@') && !a.starts_with('/'));
        // Un nom identique à l'adresse n'apporte rien.
        let nom = match (&nom, &adresse) {
            (Some(n), Some(a)) if n.eq_ignore_ascii_case(a) => None,
            _ => nom,
        };
        Expediteur {
            nom,
            adresse,
            cle: None,
            heure: String::new(),
        }
    }

    /// Texte à afficher selon le mode de confidentialité choisi.
    pub fn affichage(&self, mode: ModeExpediteur) -> String {
        let inconnu = || tr("Expéditeur inconnu", "Unknown sender").to_string();
        let s = match mode {
            ModeExpediteur::Masque => tr("Nouveau message", "New message").to_string(),
            ModeExpediteur::Complet => match (&self.nom, &self.adresse) {
                (Some(n), Some(a)) => format!("{n} <{a}>"),
                (Some(n), None) => n.clone(),
                (None, Some(a)) => a.clone(),
                (None, None) => inconnu(),
            },
            ModeExpediteur::Nom => match (&self.nom, &self.adresse) {
                (Some(n), _) => n.clone(),
                (None, Some(a)) => masquer_domaine(a),
                (None, None) => inconnu(),
            },
            ModeExpediteur::Initiales => {
                let i = match (&self.nom, &self.adresse) {
                    (Some(n), _) => initiales(n),
                    (None, Some(a)) => initiales(a.split('@').next().unwrap_or("")),
                    (None, None) => String::new(),
                };
                if i.is_empty() { "?".into() } else { i }
            }
        };
        tronquer(&s, LONGUEUR_MAX)
    }

    /// Le motif correspond-il à cet expéditeur ?
    /// « @exemple.fr » = domaine, « a@b.fr » = adresse exacte, sinon fragment du nom ou de l'adresse.
    pub fn correspond(&self, motif: &str) -> bool {
        let m = motif.trim().to_lowercase();
        if m.is_empty() {
            return false;
        }
        let adr = self.adresse.as_deref().unwrap_or("").to_lowercase();
        if let Some(dom) = m.strip_prefix('@') {
            return !dom.is_empty()
                && adr
                    .rsplit('@')
                    .next()
                    .is_some_and(|d| d == dom || d.ends_with(&format!(".{dom}")));
        }
        if m.contains('@') {
            return adr == m;
        }
        let nom = self.nom.as_deref().unwrap_or("").to_lowercase();
        nom.contains(&m) || adr.contains(&m)
    }
}

/// Applique les listes « ignorer » et « importants » d'un compte.
pub fn filtrer(
    liste: Vec<Expediteur>,
    ignores: &[String],
    vip: &[String],
    vip_seulement: bool,
) -> Vec<Expediteur> {
    liste
        .into_iter()
        .filter(|e| !ignores.iter().any(|m| e.correspond(m)))
        .filter(|e| !vip_seulement || vip.iter().any(|m| e.correspond(m)))
        .collect()
}

/// Analyse le bloc d'en-têtes renvoyé par `BODY.PEEK[HEADER.FIELDS (FROM)]`.
pub fn depuis_entetes(brut: &[u8]) -> Expediteur {
    let texte = decoder_octets(brut);
    // Dépliage des lignes (RFC 5322 §2.2.3).
    let deplie = texte
        .replace("\r\n ", " ")
        .replace("\r\n\t", " ")
        .replace("\n ", " ")
        .replace("\n\t", " ");
    for ligne in deplie.lines() {
        if let Some((nom, valeur)) = ligne.split_once(':')
            && nom.trim().eq_ignore_ascii_case("from")
        {
            return depuis_valeur(valeur);
        }
    }
    Expediteur::default()
}

/// Analyse la valeur d'un en-tête From (« "Nom" <adresse> », « adresse (Nom) »...).
pub fn depuis_valeur(valeur: &str) -> Expediteur {
    let premier = premiere_adresse(valeur.trim());
    let p = premier.trim();
    if let (Some(d), Some(f)) = (p.rfind('<'), p.rfind('>'))
        && d < f
    {
        let nom = enlever_guillemets(p[..d].trim());
        let adresse = p[d + 1..f].trim().to_string();
        return Expediteur::nouveau(Some(decoder_mots(&nom)), Some(adresse));
    }
    if let (Some(d), Some(f)) = (p.find('('), p.rfind(')'))
        && d < f
    {
        let adresse = p[..d].trim().to_string();
        let nom = decoder_mots(p[d + 1..f].trim());
        return Expediteur::nouveau(Some(nom), Some(adresse));
    }
    if p.contains('@') {
        return Expediteur::nouveau(None, Some(p.to_string()));
    }
    // Groupe (« Destinataires non révélés: ; ») ou texte libre.
    let nom = p.trim_end_matches(';').trim_end_matches(':').to_string();
    Expediteur::nouveau(Some(decoder_mots(&enlever_guillemets(&nom))), None)
}

/// Première adresse d'une liste, en respectant guillemets, chevrons et parenthèses.
fn premiere_adresse(s: &str) -> &str {
    let (mut guillemets, mut chevron, mut paren) = (false, false, 0i32);
    let mut echap = false;
    for (i, c) in s.char_indices() {
        if echap {
            echap = false;
            continue;
        }
        match c {
            '\\' if guillemets => echap = true,
            '"' => guillemets = !guillemets,
            '<' if !guillemets => chevron = true,
            '>' if !guillemets => chevron = false,
            '(' if !guillemets => paren += 1,
            ')' if !guillemets => paren = (paren - 1).max(0),
            ',' if !guillemets && !chevron && paren == 0 => return &s[..i],
            _ => {}
        }
    }
    s
}

fn enlever_guillemets(s: &str) -> String {
    let s = s.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        let mut r = String::new();
        let mut echap = false;
        for c in s[1..s.len() - 1].chars() {
            if echap {
                r.push(c);
                echap = false;
            } else if c == '\\' {
                echap = true;
            } else {
                r.push(c);
            }
        }
        r
    } else {
        s.to_string()
    }
}

/// UTF-8 si possible, sinon Windows-1252 (en-têtes 8 bits mal formés).
fn decoder_octets(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(b).0.into_owned(),
    }
}

/// Décode les mots encodés RFC 2047 (=?charset?B|Q?texte?=).
pub fn decoder_mots(s: &str) -> String {
    let mut sortie = String::new();
    let mut reste = s;
    let mut dernier_etait_encode = false;
    while let Some(debut) = reste.find("=?") {
        let avant = &reste[..debut];
        if let Some((decode, longueur)) = decoder_un_mot(&reste[debut..]) {
            // Les blancs entre deux mots encodés sont ignorés.
            if !(dernier_etait_encode && avant.trim().is_empty()) {
                sortie.push_str(avant);
            }
            sortie.push_str(&decode);
            reste = &reste[debut + longueur..];
            dernier_etait_encode = true;
        } else {
            sortie.push_str(&reste[..debut + 2]);
            reste = &reste[debut + 2..];
            dernier_etait_encode = false;
        }
    }
    sortie.push_str(reste);
    sortie
}

/// Décode un mot encodé placé au début de `s`. Renvoie (texte, longueur consommée).
fn decoder_un_mot(s: &str) -> Option<(String, usize)> {
    let corps = s.strip_prefix("=?")?;
    let q1 = corps.find('?')?;
    let charset = &corps[..q1];
    let apres1 = &corps[q1 + 1..];
    let q2 = apres1.find('?')?;
    let enc = &apres1[..q2];
    let apres2 = &apres1[q2 + 1..];
    let fin = apres2.find("?=")?;
    let texte = &apres2[..fin];
    if charset.is_empty() || texte.contains(' ') {
        return None;
    }
    let octets = match enc {
        "B" | "b" => base64::engine::general_purpose::STANDARD
            .decode(texte.trim_end_matches('='))
            .or_else(|_| {
                base64::engine::general_purpose::STANDARD_NO_PAD.decode(texte.trim_end_matches('='))
            })
            .ok()?,
        "Q" | "q" => decoder_q(texte),
        _ => return None,
    };
    // « utf-8*fr » : la langue après * est ignorée (RFC 2231).
    let nom_charset = charset.split('*').next().unwrap_or(charset);
    let encodage =
        encoding_rs::Encoding::for_label(nom_charset.as_bytes()).unwrap_or(encoding_rs::UTF_8);
    let (txt, _, _) = encodage.decode(&octets);
    let longueur = 2 + q1 + 1 + q2 + 1 + fin + 2;
    Some((txt.into_owned(), longueur))
}

fn decoder_q(t: &str) -> Vec<u8> {
    let b = t.as_bytes();
    let mut v = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'_' => v.push(b' '),
            b'=' if i + 2 < b.len() => {
                let h = std::str::from_utf8(&b[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                match h {
                    Some(x) => {
                        v.push(x);
                        i += 2;
                    }
                    None => v.push(b'='),
                }
            }
            c => v.push(c),
        }
        i += 1;
    }
    v
}

/// Retire les caractères de contrôle et les espaces superflus.
fn nettoyer(s: &str) -> String {
    let filtre: String = s
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    filtre.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn masquer_domaine(a: &str) -> String {
    match a.split_once('@') {
        Some((local, _)) => format!("{local}@…"),
        None => a.to_string(),
    }
}

fn initiales(n: &str) -> String {
    n.split(|c: char| c.is_whitespace() || c == '.' || c == '-' || c == '_' || c == ',')
        .filter_map(|m| m.chars().find(|c| c.is_alphanumeric()))
        .take(3)
        .map(|c| format!("{}.", c.to_uppercase()))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn tronquer(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut r: String = s.chars().take(max.saturating_sub(1)).collect();
        r.push('…');
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formes_classiques() {
        let e = depuis_valeur("\"Dupont, Jean\" <jean.dupont@exemple.fr>");
        assert_eq!(e.nom.as_deref(), Some("Dupont, Jean"));
        assert_eq!(e.adresse.as_deref(), Some("jean.dupont@exemple.fr"));
        let e = depuis_valeur("Jean Dupont <jd@x.fr>, Autre <a@b.c>");
        assert_eq!(e.nom.as_deref(), Some("Jean Dupont"));
        let e = depuis_valeur("jd@x.fr (Jean D.)");
        assert_eq!(e.nom.as_deref(), Some("Jean D."));
        assert_eq!(e.adresse.as_deref(), Some("jd@x.fr"));
        let e = depuis_valeur("  jd@x.fr ");
        assert_eq!(e.nom, None);
        assert_eq!(e.adresse.as_deref(), Some("jd@x.fr"));
        let e = depuis_valeur("<jd@x.fr>");
        assert_eq!(e.adresse.as_deref(), Some("jd@x.fr"));
        let e = depuis_valeur("Destinataires non révélés:;");
        assert_eq!(e.nom.as_deref(), Some("Destinataires non révélés"));
    }

    #[test]
    fn mots_encodes() {
        assert_eq!(
            decoder_mots("=?UTF-8?B?U8OpYmFzdGllbg==?= Durand"),
            "Sébastien Durand"
        );
        assert_eq!(
            decoder_mots("=?ISO-8859-1?Q?Fran=E7ois_Martin?="),
            "François Martin"
        );
        assert_eq!(decoder_mots("=?utf-8?q?a?= =?utf-8?q?b?="), "ab");
        assert_eq!(decoder_mots("=?utf-8?q?fin=3?="), "fin=3");
        assert_eq!(decoder_mots("pas =? encodé"), "pas =? encodé");
        assert_eq!(decoder_mots("=?windows-1252?Q?=80uro?="), "€uro");
        let e = depuis_valeur("=?UTF-8?Q?Soci=C3=A9t=C3=A9_Exemple?= <contact@exemple.fr>");
        assert_eq!(e.nom.as_deref(), Some("Société Exemple"));
    }

    #[test]
    fn entetes_brutes() {
        let e = depuis_entetes(b"From: =?UTF-8?B?w4lsaXNl?=\r\n <elise@exemple.fr>\r\n\r\n");
        assert_eq!(e.nom.as_deref(), Some("Élise"));
        assert_eq!(e.adresse.as_deref(), Some("elise@exemple.fr"));
        let e = depuis_entetes(b"FROM: Ren\xe9 <r@x.fr>\r\n\r\n");
        assert_eq!(e.nom.as_deref(), Some("René"));
        assert_eq!(depuis_entetes(b"\r\n"), Expediteur::default());
    }

    #[test]
    fn modes_affichage() {
        let e = depuis_valeur("Jean-Pierre Dupont <jp@x.fr>");
        assert_eq!(
            e.affichage(ModeExpediteur::Complet),
            "Jean-Pierre Dupont <jp@x.fr>"
        );
        assert_eq!(e.affichage(ModeExpediteur::Nom), "Jean-Pierre Dupont");
        assert_eq!(e.affichage(ModeExpediteur::Initiales), "J. P. D.");
        let a = depuis_valeur("n.martin@x.fr");
        assert_eq!(a.affichage(ModeExpediteur::Nom), "n.martin@…");
        assert_eq!(a.affichage(ModeExpediteur::Initiales), "N. M.");
        let long = depuis_valeur(&format!("{} <a@b.fr>", "x".repeat(100)));
        assert_eq!(
            long.affichage(ModeExpediteur::Nom).chars().count(),
            LONGUEUR_MAX
        );
        let ctrl = depuis_valeur("Evil\u{7}\u{1b}[31m Name <a@b.fr>");
        assert!(
            !ctrl
                .affichage(ModeExpediteur::Nom)
                .chars()
                .any(|c| c.is_control())
        );
    }

    #[test]
    fn filtres() {
        let l = vec![
            depuis_valeur("News <news@pub.exemple.com>"),
            depuis_valeur("Chef <chef@societe-exemple.fr>"),
            depuis_valeur("Ami <ami@gmail.com>"),
        ];
        let f = filtrer(l.clone(), &["@exemple.com".into()], &[], false);
        assert_eq!(f.len(), 2);
        let f = filtrer(
            l.clone(),
            &[],
            &["@societe-exemple.fr".into(), "ami".into()],
            true,
        );
        assert_eq!(f.len(), 2);
        let f = filtrer(
            l,
            &["news@pub.exemple.com".into()],
            &["chef@societe-exemple.fr".into()],
            true,
        );
        assert_eq!(f.len(), 1);
    }
}
