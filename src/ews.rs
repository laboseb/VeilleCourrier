//! Exchange sur site par EWS (FindItem sur la boîte de réception, relève périodique).
//! Ne demande que l'identifiant, la date de réception et l'expéditeur des messages.

use std::collections::HashSet;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use chrono::{DateTime, Utc};
use quick_xml::events::Event;

use crate::config::{Auth, Compte, General};
use crate::expediteur::Expediteur;
use crate::http::AuthHttp;
use crate::superviseur::{Contexte, ErreurAuth, Etat, Evenement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub id: String,
    pub recu: Option<DateTime<Utc>>,
    pub nom: Option<String>,
    pub adresse: Option<String>,
    pub lu: bool,
}

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Requête SOAP FindItem. `depuis` : seuls les éléments reçus à partir de cette date.
pub fn requete_find_item(depuis: Option<DateTime<Utc>>, max: u32) -> String {
    let restriction = match depuis {
        Some(d) => format!(
            "<m:Restriction><t:IsGreaterThanOrEqualTo><t:FieldURI FieldURI=\"item:DateTimeReceived\"/><t:FieldURIOrConstant><t:Constant Value=\"{}\"/></t:FieldURIOrConstant></t:IsGreaterThanOrEqualTo></m:Restriction>",
            echapper(&d.format("%Y-%m-%dT%H:%M:%SZ").to_string())
        ),
        None => String::new(),
    };
    format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>",
            "<soap:Envelope xmlns:soap=\"http://schemas.xmlsoap.org/soap/envelope/\" ",
            "xmlns:t=\"http://schemas.microsoft.com/exchange/services/2006/types\" ",
            "xmlns:m=\"http://schemas.microsoft.com/exchange/services/2006/messages\">",
            "<soap:Header><t:RequestServerVersion Version=\"Exchange2013\"/></soap:Header>",
            "<soap:Body><m:FindItem Traversal=\"Shallow\">",
            "<m:ItemShape><t:BaseShape>IdOnly</t:BaseShape><t:AdditionalProperties>",
            "<t:FieldURI FieldURI=\"item:DateTimeReceived\"/><t:FieldURI FieldURI=\"message:From\"/><t:FieldURI FieldURI=\"message:IsRead\"/>",
            "</t:AdditionalProperties></m:ItemShape>",
            "<m:IndexedPageItemView MaxEntriesReturned=\"{max}\" Offset=\"0\" BasePoint=\"Beginning\"/>",
            "{restriction}",
            "<m:SortOrder><t:FieldOrder Order=\"Descending\"><t:FieldURI FieldURI=\"item:DateTimeReceived\"/></t:FieldOrder></m:SortOrder>",
            "<m:ParentFolderIds><t:DistinguishedFolderId Id=\"inbox\"/></m:ParentFolderIds>",
            "</m:FindItem></soap:Body></soap:Envelope>"
        ),
        max = max,
        restriction = restriction
    )
}

/// Analyse la réponse FindItem.
pub fn analyser_reponse(xml: &[u8]) -> Result<Vec<Element>> {
    let mut lecteur = quick_xml::Reader::from_reader(xml);
    let mut pile: Vec<String> = Vec::new();
    let mut elements = Vec::new();
    let mut courant: Option<Element> = None;
    let mut classe: Option<String> = None;
    let mut message_erreur: Option<String> = None;
    let mut faute: Option<String> = None;
    // Texte de l'élément en cours (les entités arrivent en événements séparés).
    let mut texte = String::new();
    let mut tampon = Vec::new();

    loop {
        let ev = lecteur
            .read_event_into(&mut tampon)
            .map_err(|e| anyhow!("réponse EWS illisible : {e}"))?;
        match ev {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let ouvrant = matches!(ev, Event::Start(_));
                let nom = e.local_name().as_ref().to_string();
                if nom == "FindItemResponseMessage" {
                    for a in e.attributes().flatten() {
                        if a.key.local_name().as_ref() == "ResponseClass" {
                            classe = Some(a.value.to_string());
                        }
                    }
                }
                // Tout élément enfant direct de <Items> est un message (Message, MeetingRequest...).
                if ouvrant && pile.last().is_some_and(|p| p == "Items") {
                    courant = Some(Element {
                        id: String::new(),
                        recu: None,
                        nom: None,
                        adresse: None,
                        lu: false,
                    });
                }
                if nom == "ItemId"
                    && let Some(c) = courant.as_mut()
                {
                    for a in e.attributes().flatten() {
                        if a.key.local_name().as_ref() == "Id" {
                            c.id = a.value.to_string();
                        }
                    }
                }
                if ouvrant {
                    pile.push(nom);
                    texte.clear();
                }
            }
            Event::Text(t) => texte.push_str(&t.xml10_content()),
            Event::GeneralRef(r) => {
                if let Ok(Some(c)) = r.resolve_char_ref() {
                    texte.push(c);
                } else if let Some(v) =
                    quick_xml::escape::resolve_predefined_entity(&r.xml10_content())
                {
                    texte.push_str(v);
                }
            }
            Event::End(_) => {
                let n = pile.len();
                let dernier = pile.last().map(String::as_str).unwrap_or("");
                let parent = if n >= 2 { pile[n - 2].as_str() } else { "" };
                let grand_parent = if n >= 3 { pile[n - 3].as_str() } else { "" };
                let valeur = texte.trim().to_string();
                match (grand_parent, parent, dernier) {
                    (_, _, "MessageText") => message_erreur = Some(valeur),
                    (_, _, "faultstring") => faute = Some(valeur),
                    (_, _, "DateTimeReceived") => {
                        if let Some(c) = courant.as_mut() {
                            c.recu = DateTime::parse_from_rfc3339(&valeur)
                                .ok()
                                .map(|d| d.with_timezone(&Utc));
                        }
                    }
                    (_, _, "IsRead") if pile.len() >= 2 && pile[n - 2] != "Mailbox" => {
                        if let Some(c) = courant.as_mut() {
                            c.lu = valeur.eq_ignore_ascii_case("true");
                        }
                    }
                    ("From", "Mailbox", "Name") => {
                        if let Some(c) = courant.as_mut() {
                            c.nom = Some(valeur);
                        }
                    }
                    ("From", "Mailbox", "EmailAddress") => {
                        if let Some(c) = courant.as_mut() {
                            c.adresse = Some(valeur);
                        }
                    }
                    _ => {}
                }
                texte.clear();
                pile.pop();
                if pile.last().is_some_and(|p| p == "Items")
                    && let Some(c) = courant.take()
                    && !c.id.is_empty()
                {
                    elements.push(c);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        tampon.clear();
    }
    if let Some(f) = faute {
        bail!("erreur EWS : {f}");
    }
    match classe.as_deref() {
        Some("Success") | Some("Warning") => Ok(elements),
        Some(_) => bail!(
            "erreur EWS : {}",
            message_erreur.unwrap_or_else(|| "réponse en échec".into())
        ),
        None => bail!("réponse EWS inattendue (est-ce bien l'URL /EWS/Exchange.asmx ?)"),
    }
}

/// Requête SOAP GetItem : état « lu » des messages déjà signalés (ni objet, ni contenu).
pub fn requete_get_item(ids: &[String]) -> String {
    let liste: String = ids
        .iter()
        .map(|i| format!("<t:ItemId Id=\"{}\"/>", echapper(i)))
        .collect();
    format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>",
            "<soap:Envelope xmlns:soap=\"http://schemas.xmlsoap.org/soap/envelope/\" ",
            "xmlns:t=\"http://schemas.microsoft.com/exchange/services/2006/types\" ",
            "xmlns:m=\"http://schemas.microsoft.com/exchange/services/2006/messages\">",
            "<soap:Header><t:RequestServerVersion Version=\"Exchange2013\"/></soap:Header>",
            "<soap:Body><m:GetItem>",
            "<m:ItemShape><t:BaseShape>IdOnly</t:BaseShape><t:AdditionalProperties>",
            "<t:FieldURI FieldURI=\"message:IsRead\"/>",
            "</t:AdditionalProperties></m:ItemShape>",
            "<m:ItemIds>{liste}</m:ItemIds>",
            "</m:GetItem></soap:Body></soap:Envelope>"
        ),
        liste = liste
    )
}

/// Analyse la réponse GetItem : une valeur par message demandé, dans l'ordre de la demande.
/// `true` : lu, ou introuvable (supprimé, déplacé) ; `false` : toujours non lu.
pub fn analyser_get_item(xml: &[u8]) -> Result<Vec<bool>> {
    let mut lecteur = quick_xml::Reader::from_reader(xml);
    let mut tampon = Vec::new();
    let mut texte = String::new();
    let mut resultats: Vec<bool> = Vec::new();
    let mut classe: Option<String> = None;
    let mut lu = false;
    let mut faute: Option<String> = None;
    loop {
        let ev = lecteur
            .read_event_into(&mut tampon)
            .map_err(|e| anyhow!("réponse EWS illisible : {e}"))?;
        match ev {
            Event::Start(ref e) | Event::Empty(ref e) => {
                if e.local_name().as_ref() == "GetItemResponseMessage" {
                    classe = None;
                    lu = false;
                    for a in e.attributes().flatten() {
                        if a.key.local_name().as_ref() == "ResponseClass" {
                            classe = Some(a.value.to_string());
                        }
                    }
                }
                texte.clear();
            }
            Event::Text(t) => texte.push_str(&t.xml10_content()),
            Event::End(ref e) => {
                match e.local_name().as_ref() {
                    "IsRead" => lu = texte.trim().eq_ignore_ascii_case("true"),
                    "faultstring" => faute = Some(texte.trim().to_string()),
                    "GetItemResponseMessage" => {
                        resultats.push(classe.as_deref() != Some("Success") || lu)
                    }
                    _ => {}
                }
                texte.clear();
            }
            Event::Eof => break,
            _ => {}
        }
        tampon.clear();
    }
    if let Some(f) = faute {
        bail!("erreur EWS : {f}");
    }
    Ok(resultats)
}

/// Suivi des éléments déjà vus.
#[derive(Default, Debug)]
pub struct Suivi {
    pub depuis: Option<DateTime<Utc>>,
    pub vus: HashSet<String>,
}

impl Suivi {
    /// Premier passage : mémorise l'existant sans alerter.
    pub fn initialiser(&mut self, elements: &[Element], maintenant: DateTime<Utc>) {
        self.vus = elements.iter().map(|e| e.id.clone()).collect();
        self.depuis = elements
            .iter()
            .filter_map(|e| e.recu)
            .max()
            .or(Some(maintenant - chrono::Duration::minutes(5)));
    }

    /// Passages suivants : renvoie les nouveaux éléments (du plus ancien au plus récent).
    pub fn integrer(&mut self, elements: Vec<Element>) -> Vec<Element> {
        let lus_deja: Vec<String> = elements
            .iter()
            .filter(|e| !self.vus.contains(&e.id) && e.lu)
            .map(|e| e.id.clone())
            .collect();
        // Un message déjà lu (sur un autre appareil) avant d'avoir été vu ici ne donne pas d'alerte.
        let mut nouveaux: Vec<Element> = elements
            .iter()
            .filter(|e| !self.vus.contains(&e.id) && !e.lu)
            .cloned()
            .collect();
        nouveaux.sort_by_key(|e| e.recu);
        if let Some(max) = elements.iter().filter_map(|e| e.recu).max()
            && self.depuis.is_none_or(|d| max > d)
        {
            self.depuis = Some(max);
        }
        // On ne garde que les identifiants encore dans la fenêtre interrogée.
        let depuis = self.depuis;
        self.vus = elements
            .into_iter()
            .filter(|e| e.recu.is_none() || e.recu >= depuis)
            .map(|e| e.id)
            .collect();
        for n in &nouveaux {
            self.vus.insert(n.id.clone());
        }
        // Les éléments écartés parce que déjà lus restent connus pour ne pas alerter plus tard.
        self.vus.extend(lus_deja);
        nouveaux
    }
}

fn auth_http(c: &Compte) -> Result<AuthHttp> {
    Ok(match c.auth {
        Auth::Windows => AuthHttp::Windows,
        Auth::MotDePasse => {
            let mdp = crate::secrets::lire(&c.id, crate::secrets::Genre::MotDePasse)
                .ok_or_else(|| ErreurAuth("aucun mot de passe enregistré pour ce compte".into()))?;
            AuthHttp::Identifiants(c.utilisateur.trim().to_string(), mdp)
        }
        _ => bail!("mode d'identification non pris en charge pour EWS"),
    })
}

/// Un appel FindItem (bloquant, à exécuter hors du moteur asynchrone).
pub fn interroger(
    c: &Compte,
    general: &General,
    depuis: Option<DateTime<Utc>>,
    max: u32,
) -> Result<Vec<Element>> {
    let auth = auth_http(c)?;
    let corps = requete_find_item(depuis, max);
    let r = crate::http::requete(
        "POST",
        c.ews_url.trim(),
        &[
            ("Content-Type", "text/xml; charset=utf-8"),
            ("Accept", "text/xml"),
        ],
        corps.as_bytes(),
        &auth,
        general,
        60_000,
    )?;
    match r.statut {
        200 => analyser_reponse(&r.corps),
        401 | 403 => Err(ErreurAuth(format!("accès EWS refusé (HTTP {})", r.statut)).into()),
        500 => {
            analyser_reponse(&r.corps).and_then(|_| Err(anyhow!("erreur serveur EWS (HTTP 500)")))
        }
        s => bail!("réponse HTTP {s} du serveur EWS"),
    }
}

/// État « lu » des messages signalés (bloquant). Renvoie les identifiants lus ou disparus.
pub fn verifier_lus(c: &Compte, general: &General, ids: &[String]) -> Result<Vec<String>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let auth = auth_http(c)?;
    let corps = requete_get_item(ids);
    let r = crate::http::requete(
        "POST",
        c.ews_url.trim(),
        &[
            ("Content-Type", "text/xml; charset=utf-8"),
            ("Accept", "text/xml"),
        ],
        corps.as_bytes(),
        &auth,
        general,
        60_000,
    )?;
    match r.statut {
        200 | 500 => {
            let etats = analyser_get_item(&r.corps)?;
            // Réponse incomplète : on ne retire rien plutôt que de retirer à tort.
            if etats.len() != ids.len() {
                return Ok(Vec::new());
            }
            Ok(ids
                .iter()
                .zip(etats)
                .filter(|(_, lu)| *lu)
                .map(|(i, _)| i.clone())
                .collect())
        }
        401 | 403 => Err(ErreurAuth(format!("accès EWS refusé (HTTP {})", r.statut)).into()),
        s => bail!("réponse HTTP {s} du serveur EWS"),
    }
}

async fn interroger_async(
    c: &Compte,
    general: &General,
    depuis: Option<DateTime<Utc>>,
    max: u32,
) -> Result<Vec<Element>> {
    let (c2, g2) = (c.clone(), general.clone());
    tokio::task::spawn_blocking(move || interroger(&c2, &g2, depuis, max))
        .await
        .map_err(|e| anyhow!("{e}"))?
}

/// Au plus autant de messages signalés suivis (les plus récents).
const MAX_SIGNALES: usize = 200;

async fn session(
    c: &Compte,
    cle: &str,
    ctx: &Contexte,
    memoire: &std::sync::Mutex<Option<Suivi>>,
    signales: &std::sync::Mutex<Vec<String>>,
) -> Result<()> {
    let deja = memoire.lock().map(|g| g.is_some()).unwrap_or(false);
    if !deja {
        let base = interroger_async(c, &ctx.general, None, 50).await?;
        let mut s = Suivi::default();
        s.initialiser(&base, Utc::now());
        if let Ok(mut g) = memoire.lock() {
            *g = Some(s);
        }
    }
    ctx.etat(cle, &c.id, Etat::Connecte);
    crate::journal::info(&format!(
        "{cle} : connecté (EWS, relève toutes les {} s)",
        c.intervalle()
    ));
    let mut dernier_signal: Option<std::time::Instant> = signales
        .lock()
        .map(|g| !g.is_empty())
        .unwrap_or(false)
        .then(std::time::Instant::now);
    loop {
        let depuis = memoire
            .lock()
            .ok()
            .and_then(|g| g.as_ref().and_then(|s| s.depuis));
        let liste = interroger_async(c, &ctx.general, depuis, 100).await?;
        let nouveaux = match memoire.lock() {
            Ok(mut g) => g.as_mut().map(|s| s.integrer(liste)).unwrap_or_default(),
            Err(_) => Vec::new(),
        };
        // Messages signalés entre-temps lus, supprimés ou déplacés : l'alerte est retirée.
        let ids: Vec<String> = signales.lock().map(|g| g.clone()).unwrap_or_default();
        if !ids.is_empty() {
            let (c2, g2) = (c.clone(), ctx.general.clone());
            let lus = tokio::task::spawn_blocking(move || verifier_lus(&c2, &g2, &ids))
                .await
                .map_err(|e| anyhow!("{e}"))??;
            if !lus.is_empty() {
                if let Ok(mut g) = signales.lock() {
                    g.retain(|i| !lus.contains(i));
                }
                ctx.emettre(Evenement::Lus {
                    compte_id: c.id.clone(),
                    cles: lus,
                });
            }
        }
        if !nouveaux.is_empty() {
            dernier_signal = Some(std::time::Instant::now());
            if let Ok(mut g) = signales.lock() {
                g.extend(nouveaux.iter().map(|e| e.id.clone()));
                if g.len() > MAX_SIGNALES {
                    let trop = g.len() - MAX_SIGNALES;
                    g.drain(..trop);
                }
            }
            let exp = nouveaux
                .into_iter()
                .map(|e| Expediteur::nouveau(e.nom, e.adresse).avec_cle(e.id))
                .collect();
            ctx.emettre(Evenement::Courrier {
                compte_id: c.id.clone(),
                expediteurs: exp,
            });
        }
        ctx.etat(cle, &c.id, Etat::Connecte);
        let mut attente = c.intervalle() as u64;
        let suivis = signales.lock().map(|g| !g.is_empty()).unwrap_or(false);
        if crate::config::relecture_rapprochee(suivis, dernier_signal) {
            // Messages signalés encore non lus : leur état est relu plus souvent.
            attente = attente.min(crate::config::RELECTURE_LUS_S);
        }
        if !ctx.patienter(Duration::from_secs(attente)).await {
            return Ok(());
        }
    }
}

/// Suivi et messages signalés d'un compte, conservés pour toute la vie du processus
/// (redémarrage de la surveillance après une veille ou un enregistrement des réglages).
type MemoireCompte = std::sync::Arc<(
    std::sync::Mutex<Option<Suivi>>,
    std::sync::Mutex<Vec<String>>,
)>;

static MEMOIRES: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<String, MemoireCompte>>,
> = std::sync::LazyLock::new(Default::default);

pub async fn surveiller(c: Compte, ctx: Contexte) {
    let cle = format!("{}|EWS", c.nom);
    let m = match MEMOIRES.lock() {
        Ok(mut g) => g.entry(c.id.clone()).or_default().clone(),
        Err(_) => MemoireCompte::default(),
    };
    let (memoire, signales) = (&m.0, &m.1);
    let ctx2 = ctx.clone();
    crate::superviseur::boucle(cle.clone(), c.id.clone(), ctx2, || {
        session(&c, &cle, &ctx, memoire, signales)
    })
    .await;
}

/// Test ponctuel (bouton « Tester »).
pub fn tester(c: &Compte, general: &General) -> Result<String> {
    let l = interroger(c, general, None, 5)?;
    Ok(crate::lang::trs(
        format!(
            "Boîte de réception accessible ({} message(s) récent(s) lus pour le test).",
            l.len()
        ),
        format!(
            "Inbox reachable ({} recent message(s) read for the test).",
            l.len()
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPONSE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Header/><s:Body>
<m:FindItemResponse xmlns:m="http://schemas.microsoft.com/exchange/services/2006/messages" xmlns:t="http://schemas.microsoft.com/exchange/services/2006/types">
<m:ResponseMessages><m:FindItemResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode>
<m:RootFolder TotalItemsInView="2" IncludesLastItemInRange="true"><t:Items>
<t:Message><t:ItemId Id="AAA=" ChangeKey="x"/><t:DateTimeReceived>2026-12-13T10:05:00Z</t:DateTimeReceived><t:IsRead>false</t:IsRead>
<t:From><t:Mailbox><t:Name>Secr&#233;tariat Martin &amp; Co</t:Name><t:EmailAddress>sec@exemple.fr</t:EmailAddress><t:RoutingType>SMTP</t:RoutingType></t:Mailbox></t:From></t:Message>
<t:MeetingRequest><t:ItemId Id="BBB=" ChangeKey="y"/><t:DateTimeReceived>2026-12-13T10:00:00Z</t:DateTimeReceived><t:IsRead>true</t:IsRead>
<t:From><t:Mailbox><t:Name>Jean</t:Name><t:EmailAddress>/O=EXEMPLE/OU=EXCHANGE/CN=JEAN</t:EmailAddress></t:Mailbox></t:From></t:MeetingRequest>
</t:Items></m:RootFolder></m:FindItemResponseMessage></m:ResponseMessages></m:FindItemResponse></s:Body></s:Envelope>"#;

    #[test]
    fn analyse() {
        let l = analyser_reponse(REPONSE.as_bytes()).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].id, "AAA=");
        assert_eq!(l[0].nom.as_deref(), Some("Secrétariat Martin & Co"));
        assert_eq!(l[0].adresse.as_deref(), Some("sec@exemple.fr"));
        assert_eq!(l[1].id, "BBB=");
        assert!(!l[0].lu);
        assert!(l[1].lu);
        let e = Expediteur::nouveau(l[1].nom.clone(), l[1].adresse.clone());
        assert_eq!(e.adresse, None); // adresse X.500 interne ignorée
    }

    #[test]
    fn erreurs() {
        let ko = r#"<Envelope><Body><FindItemResponseMessage ResponseClass="Error"><MessageText>Accès refusé</MessageText></FindItemResponseMessage></Body></Envelope>"#;
        assert!(
            analyser_reponse(ko.as_bytes())
                .unwrap_err()
                .to_string()
                .contains("Accès refusé")
        );
        assert!(analyser_reponse(b"<html><body>login</body></html>").is_err());
        assert!(analyser_reponse(b"pas du xml <").is_err());
    }

    #[test]
    fn requete() {
        let d = DateTime::parse_from_rfc3339("2026-12-13T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let r = requete_find_item(Some(d), 50);
        assert!(r.contains("Value=\"2026-12-13T10:00:00Z\""));
        assert!(r.contains("MaxEntriesReturned=\"50\""));
        assert!(!requete_find_item(None, 1).contains("Restriction"));
    }

    #[test]
    fn suivi() {
        let el = |id: &str, h: &str| Element {
            id: id.into(),
            recu: Some(DateTime::parse_from_rfc3339(h).unwrap().with_timezone(&Utc)),
            nom: None,
            adresse: None,
            lu: false,
        };
        let mut s = Suivi::default();
        s.initialiser(
            &[
                el("a", "2026-12-13T10:00:00Z"),
                el("b", "2026-12-13T09:00:00Z"),
            ],
            Utc::now(),
        );
        // même seconde que « a » mais nouvel élément
        let n = s.integrer(vec![
            el("a", "2026-12-13T10:00:00Z"),
            el("c", "2026-12-13T10:00:00Z"),
        ]);
        assert_eq!(
            n.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
            vec!["c"]
        );
        let n = s.integrer(vec![
            el("a", "2026-12-13T10:00:00Z"),
            el("c", "2026-12-13T10:00:00Z"),
        ]);
        assert!(n.is_empty());
        let n = s.integrer(vec![
            el("d", "2026-12-13T10:01:00Z"),
            el("a", "2026-12-13T10:00:00Z"),
            el("c", "2026-12-13T10:00:00Z"),
        ]);
        assert_eq!(n.len(), 1);
        assert_eq!(s.vus.len(), 1);
        let n = s.integrer(vec![el("d", "2026-12-13T10:01:00Z")]);
        assert!(n.is_empty());
        // Nouveau message déjà lu ailleurs : pas d'alerte, ni maintenant ni plus tard.
        let mut lu = el("e", "2026-12-13T10:02:00Z");
        lu.lu = true;
        assert!(s.integrer(vec![lu.clone()]).is_empty());
        lu.lu = false;
        assert!(s.integrer(vec![lu]).is_empty());
    }

    #[test]
    fn etat_lu() {
        let r = requete_get_item(&["A&B".into(), "C".into()]);
        assert!(r.contains("<t:ItemId Id=\"A&amp;B\"/><t:ItemId Id=\"C\"/>"));
        assert!(r.contains("message:IsRead"));
        let rep = r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><m:GetItemResponse xmlns:m="m" xmlns:t="t"><m:ResponseMessages>
<m:GetItemResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode><m:Items><t:Message><t:ItemId Id="1"/><t:IsRead>false</t:IsRead></t:Message></m:Items></m:GetItemResponseMessage>
<m:GetItemResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode><m:Items><t:Message><t:ItemId Id="2"/><t:IsRead>true</t:IsRead></t:Message></m:Items></m:GetItemResponseMessage>
<m:GetItemResponseMessage ResponseClass="Error"><m:MessageText>The specified object was not found in the store.</m:MessageText><m:ResponseCode>ErrorItemNotFound</m:ResponseCode><m:Items/></m:GetItemResponseMessage>
</m:ResponseMessages></m:GetItemResponse></s:Body></s:Envelope>"#;
        assert_eq!(
            analyser_get_item(rep.as_bytes()).unwrap(),
            vec![false, true, true]
        );
        assert!(
            analyser_get_item(
                b"<Envelope><Body><Fault><faultstring>non</faultstring></Fault></Body></Envelope>"
            )
            .is_err()
        );
    }
}
