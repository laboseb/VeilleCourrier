//! Contenu de la fenêtre d'alerte, historique et plages de silence.
//! Logique pure, sans Windows, testée à part.

use std::collections::VecDeque;

use crate::config::{Compte, ModeExpediteur};
use crate::expediteur::Expediteur;
use crate::lang::{tr, trs};

#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    pub compte_id: String,
    pub compte: String,
    pub couleur: [u8; 3],
    pub lettre: String,
    /// Texte de l'expéditeur, déjà mis en forme selon le mode de confidentialité.
    pub texte: String,
    /// Nombre d'autres messages regroupés sur cette ligne.
    pub autres: u32,
    pub heure: String,
    /// Ligne d'erreur de connexion (rond creux).
    pub erreur: bool,
    /// Messages encore non lus regroupés sur cette ligne (du plus ancien au plus récent).
    pub messages: Vec<Expediteur>,
    /// Messages précédents affichés en petit sous le plus récent : (expéditeur, heure),
    /// du plus récent au plus ancien, au plus `MAX_PRECEDENTS`.
    pub precedents: Vec<(String, String)>,
}

/// Nombre maximal de messages précédents affichés sous le plus récent d'un compte.
pub const MAX_PRECEDENTS: usize = 5;

/// Au-delà, les plus anciens messages d'une ligne ne sont plus suivis individuellement.
const MAX_MESSAGES_LIGNE: usize = 500;

impl Ligne {
    /// Recalcule le texte du message le plus récent et la liste des précédents.
    fn recalculer(&mut self, mode: ModeExpediteur, precedents: usize) {
        let Some(d) = self.messages.last() else {
            self.precedents.clear();
            return;
        };
        self.texte = d.affichage(mode);
        if !d.heure.is_empty() {
            self.heure = d.heure.clone();
        }
        let n = precedents.min(MAX_PRECEDENTS);
        self.precedents = self
            .messages
            .iter()
            .rev()
            .skip(1)
            .take(n)
            .map(|e| (e.affichage(mode), e.heure.clone()))
            .collect();
    }

    /// Messages non lus de ce compte qui ne tiennent pas dans l'alerte (ni en tête, ni en dessous).
    pub fn non_affiches(&self) -> u32 {
        self.autres.saturating_sub(self.precedents.len() as u32)
    }

    pub fn texte_complet(&self) -> String {
        if self.autres > 0 {
            format!("{} (+{})", self.texte, self.autres)
        } else {
            self.texte.clone()
        }
    }
}

/// Lignes actuellement visibles (une par compte, la plus récente en bas).
#[derive(Default, Debug)]
pub struct Tableau {
    pub lignes: Vec<Ligne>,
}

impl Tableau {
    /// Ajoute des messages reçus sur un compte. `expediteurs` est non vide et dans l'ordre d'arrivée.
    pub fn ajouter_courrier(
        &mut self,
        c: &Compte,
        expediteurs: &[Expediteur],
        mode: ModeExpediteur,
        heure: &str,
        max: usize,
        precedents: usize,
    ) {
        if expediteurs.is_empty() {
            return;
        }
        let nouveaux_autres = (expediteurs.len() - 1) as u32;
        let precedent = self
            .lignes
            .iter()
            .position(|l| l.compte_id == c.id && !l.erreur);
        let (autres, mut messages) = match precedent {
            Some(i) => {
                let ancienne = self.lignes.remove(i);
                (ancienne.autres + 1 + nouveaux_autres, ancienne.messages)
            }
            None => (nouveaux_autres, Vec::new()),
        };
        messages.extend(expediteurs.iter().cloned().map(|mut e| {
            if e.heure.is_empty() {
                e.heure = heure.to_string();
            }
            e
        }));
        if messages.len() > MAX_MESSAGES_LIGNE {
            messages.drain(..messages.len() - MAX_MESSAGES_LIGNE);
        }
        // Une erreur affichée pour ce compte n'a plus lieu d'être.
        self.lignes.retain(|l| !(l.compte_id == c.id && l.erreur));
        let mut ligne = Ligne {
            compte_id: c.id.clone(),
            compte: c.nom.clone(),
            couleur: c.rgb(),
            lettre: c.lettre_affichee(),
            texte: String::new(),
            autres,
            heure: heure.to_string(),
            erreur: false,
            messages,
            precedents: Vec::new(),
        };
        ligne.recalculer(mode, precedents);
        self.lignes.push(ligne);
        self.limiter(max);
    }

    pub fn ajouter_erreur(&mut self, c: &Compte, message: &str, heure: &str, max: usize) {
        self.lignes.retain(|l| !(l.compte_id == c.id && l.erreur));
        self.lignes.push(Ligne {
            compte_id: c.id.clone(),
            compte: c.nom.clone(),
            couleur: c.rgb(),
            lettre: c.lettre_affichee(),
            texte: crate::expediteur::tronquer(message, 60),
            autres: 0,
            heure: heure.to_string(),
            erreur: true,
            messages: Vec::new(),
            precedents: Vec::new(),
        });
        self.limiter(max);
    }

    /// Retire les messages lus (ou disparus) d'un compte. La ligne disparaît s'il n'en reste aucun,
    /// sinon elle affiche le plus récent des messages restants. Renvoie vrai si quelque chose a changé.
    pub fn retirer_lus(
        &mut self,
        compte_id: &str,
        cles: &[String],
        mode: ModeExpediteur,
        precedents: usize,
    ) -> bool {
        let Some(i) = self
            .lignes
            .iter()
            .position(|l| l.compte_id == compte_id && !l.erreur)
        else {
            return false;
        };
        let l = &mut self.lignes[i];
        let avant = l.messages.len();
        l.messages
            .retain(|e| e.cle.as_ref().is_none_or(|k| !cles.contains(k)));
        if l.messages.len() == avant {
            return false;
        }
        let retires = (avant - l.messages.len()) as u32;
        if l.messages.is_empty() {
            self.lignes.remove(i);
        } else {
            l.autres = l.autres.saturating_sub(retires);
            l.recalculer(mode, precedents);
        }
        true
    }

    /// Vrai s'il reste au moins un message non lu signalé (hors lignes d'erreur).
    pub fn a_du_courrier(&self) -> bool {
        self.lignes.iter().any(|l| !l.erreur)
    }

    pub fn retirer_compte(&mut self, compte_id: &str) {
        self.lignes.retain(|l| l.compte_id != compte_id);
    }

    pub fn vider(&mut self) {
        self.lignes.clear();
    }

    pub fn est_vide(&self) -> bool {
        self.lignes.is_empty()
    }

    fn limiter(&mut self, max: usize) {
        let max = max.max(1);
        while self.lignes.len() > max {
            self.lignes.remove(0);
        }
    }
}

/// Historique en mémoire uniquement (jamais écrit sur disque).
#[derive(Default)]
pub struct Historique {
    elements: VecDeque<(String, Expediteur, String)>, // (compte_id, expéditeur, heure)
}

pub const TAILLE_HISTORIQUE: usize = 50;

impl Historique {
    pub fn ajouter(&mut self, compte_id: &str, e: &Expediteur, heure: &str) {
        self.elements
            .push_back((compte_id.to_string(), e.clone(), heure.to_string()));
        while self.elements.len() > TAILLE_HISTORIQUE {
            self.elements.pop_front();
        }
    }

    /// Reconstruit un tableau des derniers messages (un par compte, au plus `max`).
    pub fn vers_tableau(
        &self,
        comptes: &[Compte],
        mode: ModeExpediteur,
        max: usize,
        precedents: usize,
    ) -> Tableau {
        let mut t = Tableau::default();
        for (id, e, heure) in &self.elements {
            if let Some(c) = comptes.iter().find(|c| &c.id == id) {
                t.ajouter_courrier(c, std::slice::from_ref(e), mode, heure, max, precedents);
            }
        }
        t
    }

    /// Retire de l'historique les messages lus (ou disparus) d'un compte. Vrai si changé.
    pub fn retirer(&mut self, compte_id: &str, cles: &[String]) -> bool {
        let avant = self.elements.len();
        self.elements.retain(|(id, e, _)| {
            id != compte_id || e.cle.as_ref().is_none_or(|k| !cles.contains(k))
        });
        self.elements.len() != avant
    }

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

/// « HH:MM » → minutes depuis minuit.
pub fn minutes(hhmm: &str) -> Option<u32> {
    let (h, m) = hhmm.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// L'instant `maintenant` (minutes) est-il dans la plage [debut, fin[ (qui peut passer minuit) ?
pub fn dans_plage(maintenant: u32, debut: u32, fin: u32) -> bool {
    match debut.cmp(&fin) {
        std::cmp::Ordering::Equal => false,
        std::cmp::Ordering::Less => maintenant >= debut && maintenant < fin,
        std::cmp::Ordering::Greater => maintenant >= debut || maintenant < fin,
    }
}

/// Phrase de l'annonce vocale.
pub fn phrase_annonce(nom: &str, nombre: usize) -> String {
    if nombre <= 1 {
        trs(
            format!("Vous avez un nouveau courrier sur {nom}."),
            format!("You have new mail on {nom}."),
        )
    } else {
        trs(
            format!("Vous avez {nombre} nouveaux courriers sur {nom}."),
            format!("You have {nombre} new messages on {nom}."),
        )
    }
}

/// Message d'erreur court affiché dans l'alerte.
pub fn texte_erreur(auth: bool) -> &'static str {
    if auth {
        tr("identification refusée", "sign-in refused")
    } else {
        tr("connexion perdue", "connection lost")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expediteur::depuis_valeur;

    fn compte(id: &str, nom: &str) -> Compte {
        Compte {
            id: id.into(),
            nom: nom.into(),
            ..Compte::default()
        }
    }

    #[test]
    fn regroupement() {
        let (a, b) = (
            compte("aaaaaaaaaaaaaaaa", "Gmail"),
            compte("bbbbbbbbbbbbbbbb", "Exchange"),
        );
        let mut t = Tableau::default();
        t.ajouter_courrier(
            &a,
            &[depuis_valeur("Jean <j@x.fr>")],
            ModeExpediteur::Nom,
            "12:00",
            8,
            0,
        );
        t.ajouter_courrier(
            &b,
            &[
                depuis_valeur("Paul <p@x.fr>"),
                depuis_valeur("Zoé <z@x.fr>"),
            ],
            ModeExpediteur::Nom,
            "12:01",
            8,
            0,
        );
        t.ajouter_courrier(
            &a,
            &[depuis_valeur("Marie <m@x.fr>")],
            ModeExpediteur::Nom,
            "12:02",
            8,
            0,
        );
        assert_eq!(t.lignes.len(), 2);
        assert_eq!(t.lignes[0].texte_complet(), "Zoé (+1)");
        assert_eq!(t.lignes[1].texte_complet(), "Marie (+1)");
        assert_eq!(t.lignes[1].heure, "12:02");
    }

    #[test]
    fn messages_lus_ailleurs() {
        let c = compte("g", "Gmail");
        let e = |n: &str, k: &str| Expediteur::nouveau(Some(n.into()), None).avec_cle(k.into());
        let mut t = Tableau::default();
        t.ajouter_courrier(
            &c,
            &[e("Alice", "INBOX\u{1f}1"), e("Bruno", "INBOX\u{1f}2")],
            ModeExpediteur::Nom,
            "10:00",
            5,
            0,
        );
        t.ajouter_courrier(
            &c,
            &[e("Chloé", "INBOX\u{1f}3")],
            ModeExpediteur::Nom,
            "10:01",
            5,
            0,
        );
        assert_eq!(t.lignes[0].texte_complet(), "Chloé (+2)");
        // Chloé lue dans le logiciel de messagerie : on revient au précédent.
        assert!(t.retirer_lus("g", &["INBOX\u{1f}3".into()], ModeExpediteur::Nom, 0));
        assert_eq!(t.lignes[0].texte_complet(), "Bruno (+1)");
        // Clé inconnue ou autre compte : rien ne change.
        assert!(!t.retirer_lus("g", &["INBOX\u{1f}9".into()], ModeExpediteur::Nom, 0));
        assert!(!t.retirer_lus("x", &["INBOX\u{1f}1".into()], ModeExpediteur::Nom, 0));
        // Tout est lu : la ligne disparaît.
        assert!(t.retirer_lus(
            "g",
            &["INBOX\u{1f}1".into(), "INBOX\u{1f}2".into()],
            ModeExpediteur::Nom,
            0
        ));
        assert!(t.est_vide());
        assert!(!t.a_du_courrier());
    }

    #[test]
    fn precedents_du_plus_recent_au_plus_ancien() {
        let c = compte("g", "Gmail");
        let e = |n: &str, k: &str| Expediteur::nouveau(Some(n.into()), None).avec_cle(k.into());
        let noms = ["A", "B", "C", "D", "E", "F", "G", "H"];
        let mut t = Tableau::default();
        for (i, n) in noms.iter().enumerate() {
            t.ajouter_courrier(
                &c,
                &[e(n, &format!("INBOX\u{1f}{i}"))],
                ModeExpediteur::Nom,
                &format!("10:0{i}"),
                8,
                5,
            );
        }
        let l = &t.lignes[0];
        assert_eq!(l.texte, "H");
        assert_eq!(l.heure, "10:07");
        let p: Vec<&str> = l.precedents.iter().map(|(x, _)| x.as_str()).collect();
        assert_eq!(p, ["G", "F", "E", "D", "C"]);
        assert_eq!(l.precedents[0].1, "10:06");
        assert_eq!(l.non_affiches(), 2);
        // H lu ailleurs : G passe en tête, B réapparaît en dessous.
        assert!(t.retirer_lus("g", &["INBOX\u{1f}7".into()], ModeExpediteur::Nom, 5));
        let l = &t.lignes[0];
        assert_eq!((l.texte.as_str(), l.heure.as_str()), ("G", "10:06"));
        let p: Vec<&str> = l.precedents.iter().map(|(x, _)| x.as_str()).collect();
        assert_eq!(p, ["F", "E", "D", "C", "B"]);
        assert_eq!(l.non_affiches(), 1);
        // Réglage à 0 : plus de précédents, le nombre reste en tête.
        t.ajouter_courrier(
            &c,
            &[e("I", "INBOX\u{1f}9")],
            ModeExpediteur::Nom,
            "11:00",
            8,
            0,
        );
        assert!(t.lignes[0].precedents.is_empty());
        assert_eq!(t.lignes[0].texte_complet(), "I (+7)");
    }

    #[test]
    fn historique_sans_messages_lus() {
        let c = compte("g", "Gmail");
        let e = |n: &str, k: &str| Expediteur::nouveau(Some(n.into()), None).avec_cle(k.into());
        let mut h = Historique::default();
        h.ajouter("g", &e("A", "k1"), "10:00");
        h.ajouter("g", &e("B", "k2"), "10:01");
        assert!(h.retirer("g", &["k2".into()]));
        assert!(!h.retirer("x", &["k1".into()]));
        let t = h.vers_tableau(std::slice::from_ref(&c), ModeExpediteur::Nom, 8, 5);
        assert_eq!(t.lignes[0].texte, "A");
        assert_eq!(t.lignes[0].heure, "10:00");
    }

    #[test]
    fn erreurs_et_limite() {
        let a = compte("aaaaaaaaaaaaaaaa", "A");
        let mut t = Tableau::default();
        t.ajouter_erreur(&a, "connexion perdue", "10:00", 8);
        t.ajouter_erreur(&a, "connexion perdue", "10:05", 8);
        assert_eq!(t.lignes.len(), 1);
        t.ajouter_courrier(
            &a,
            &[depuis_valeur("x@y.fr")],
            ModeExpediteur::Nom,
            "10:06",
            8,
            0,
        );
        assert_eq!(t.lignes.len(), 1);
        assert!(!t.lignes[0].erreur);
        for i in 0..20 {
            let c = compte(&format!("{i:016x}"), "C");
            t.ajouter_courrier(
                &c,
                &[depuis_valeur("x@y.fr")],
                ModeExpediteur::Nom,
                "10:07",
                3,
                0,
            );
        }
        assert_eq!(t.lignes.len(), 3);
        t.ajouter_courrier(&a, &[], ModeExpediteur::Nom, "10:08", 3, 0);
        assert_eq!(t.lignes.len(), 3);
    }

    #[test]
    fn historique() {
        let a = compte("aaaaaaaaaaaaaaaa", "A");
        let mut h = Historique::default();
        for i in 0..60 {
            h.ajouter(&a.id, &depuis_valeur(&format!("N{i} <n@x.fr>")), "09:00");
        }
        assert_eq!(h.len(), TAILLE_HISTORIQUE);
        let t = h.vers_tableau(std::slice::from_ref(&a), ModeExpediteur::Nom, 8, 0);
        assert_eq!(t.lignes.len(), 1);
        assert_eq!(t.lignes[0].texte_complet(), "N59 (+49)");
        let vide = h.vers_tableau(&[], ModeExpediteur::Nom, 8, 0);
        assert!(vide.est_vide());
    }

    #[test]
    fn plages() {
        assert_eq!(minutes("07:30"), Some(450));
        assert_eq!(minutes("24:00"), None);
        assert_eq!(minutes("7h30"), None);
        let (d, f) = (minutes("20:00").unwrap(), minutes("07:30").unwrap());
        assert!(dans_plage(minutes("23:00").unwrap(), d, f));
        assert!(dans_plage(minutes("03:00").unwrap(), d, f));
        assert!(!dans_plage(minutes("07:30").unwrap(), d, f));
        assert!(!dans_plage(minutes("12:00").unwrap(), d, f));
        assert!(dans_plage(600, 540, 720));
        assert!(!dans_plage(720, 540, 720));
        assert!(!dans_plage(100, 100, 100));
    }

    #[test]
    fn annonces() {
        crate::lang::definir(crate::lang::Langue::Fr);
        assert_eq!(
            phrase_annonce("Gmail", 1),
            "Vous avez un nouveau courrier sur Gmail."
        );
        assert_eq!(
            phrase_annonce("Gmail", 3),
            "Vous avez 3 nouveaux courriers sur Gmail."
        );
    }
}
