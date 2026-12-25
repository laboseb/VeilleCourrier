//! Services Windows : DPAPI, registre, instance unique, ouverture de liens,
//! état « ne pas déranger », thème, boîtes de message.

use windows::Win32::Foundation::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::lang::tr;

pub const CLASSE_RESIDENT: PCWSTR = w!("VeilleCourrier.Resident");
pub const CLE_RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Messages privés entre processus et fils.
pub const WM_APP_EVENEMENT: u32 = WM_APP + 1;
pub const WM_APP_ICONE: u32 = WM_APP + 2;
pub const WM_APP_RECHARGER: u32 = WM_APP + 3;
pub const WM_APP_APERCU: u32 = WM_APP + 4;
pub const WM_APP_HISTORIQUE: u32 = WM_APP + 5;
/// Recherche de mise à jour demandée (menu, réglages).
pub const WM_APP_MAJ_RECHERCHER: u32 = WM_APP + 6;
/// Mise à jour téléchargée et vérifiée : installation.
pub const WM_APP_MAJ_PRETE: u32 = WM_APP + 7;

/// Chiffre (`proteger = true`) ou déchiffre avec DPAPI, lié à l'utilisateur courant.
pub fn dpapi(donnees: &[u8], entropie: &[u8], proteger: bool) -> Option<Vec<u8>> {
    let entree = CRYPT_INTEGER_BLOB {
        cbData: donnees.len() as u32,
        pbData: donnees.as_ptr() as *mut u8,
    };
    let ent = CRYPT_INTEGER_BLOB {
        cbData: entropie.len() as u32,
        pbData: entropie.as_ptr() as *mut u8,
    };
    let mut sortie = CRYPT_INTEGER_BLOB::default();
    // SAFETY : tampons valides pendant l'appel ; la sortie est libérée par LocalFree.
    unsafe {
        let r = if proteger {
            CryptProtectData(
                &entree,
                w!("VeilleCourrier"),
                Some(&ent),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut sortie,
            )
        } else {
            CryptUnprotectData(
                &entree,
                None,
                Some(&ent),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut sortie,
            )
        };
        if r.is_err() || sortie.pbData.is_null() {
            return None;
        }
        let v = std::slice::from_raw_parts(sortie.pbData, sortie.cbData as usize).to_vec();
        if !proteger {
            // Efface la copie en clair avant de la rendre au système.
            std::ptr::write_bytes(sortie.pbData, 0, sortie.cbData as usize);
        }
        let _ = windows::Win32::Foundation::LocalFree(Some(HLOCAL(sortie.pbData as _)));
        Some(v)
    }
}

pub fn exe() -> String {
    std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

/// Ajoute ou retire le démarrage automatique (HKCU\...\Run).
pub fn demarrage_auto(actif: bool) {
    let nom = HSTRING::from(crate::config::NOM_APPLI);
    let cle = HSTRING::from(CLE_RUN);
    // SAFETY : chaînes UTF-16 terminées valides pendant l'appel.
    unsafe {
        if actif {
            let valeur: Vec<u16> = format!("\"{}\"", exe())
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &cle,
                &nom,
                REG_SZ.0,
                Some(valeur.as_ptr() as *const _),
                (valeur.len() * 2) as u32,
            );
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &cle, &nom);
        }
    }
}

fn lire_dword(cle: &str, valeur: &str) -> Option<u32> {
    let mut v: u32 = 0;
    let mut taille = 4u32;
    // SAFETY : tampon de 4 octets fourni.
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(cle),
            &HSTRING::from(valeur),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut u32 as *mut _),
            Some(&mut taille),
        )
    };
    (r == ERROR_SUCCESS).then_some(v)
}

/// Les applications Windows sont-elles en mode sombre ?
pub fn windows_sombre() -> bool {
    lire_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
    ) == Some(0)
}

/// Plein écran, jeu D3D ou mode présentation en cours ?
pub fn utilisateur_occupe() -> bool {
    // SAFETY : appel sans paramètre.
    match unsafe { SHQueryUserNotificationState() } {
        Ok(e) => e == QUNS_BUSY || e == QUNS_RUNNING_D3D_FULL_SCREEN || e == QUNS_PRESENTATION_MODE,
        Err(_) => false,
    }
}

/// Ouvre une URL ou un programme (dans un fil séparé pour ne jamais bloquer l'interface).
/// Cible vide : logiciel de messagerie déclaré par défaut dans Windows (Thunderbird, Outlook…).
pub fn ouvrir(cible: &str) {
    let cible = cible.trim().to_string();
    std::thread::spawn(move || {
        // SAFETY : COM initialisé pour ce fil (ShellExecute peut en avoir besoin).
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED
                    | windows::Win32::System::Com::COINIT_DISABLE_OLE1DDE,
            );
        }
        if cible.is_empty() {
            ouvrir_messagerie();
        } else if !executer_shell(&cible, None) {
            crate::journal::erreur(&format!("ouverture impossible : {cible}"));
        }
    });
}

/// ShellExecute « open » ; vrai si Windows a accepté.
fn executer_shell(cible: &str, parametres: Option<&str>) -> bool {
    let p = parametres.map(HSTRING::from);
    // SAFETY : chaînes valides pendant l'appel.
    let r = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(cible),
            p.as_ref().map_or(PCWSTR::null(), |h| PCWSTR(h.as_ptr())),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    (r.0 as isize) > 32
}

/// Programme qui gère le protocole mailto: (choix de l'utilisateur dans Paramètres >
/// Applications par défaut).
#[derive(Debug, PartialEq, Eq)]
pub enum GestionnaireMail {
    /// Logiciel de messagerie classique, lancé par son exécutable (Thunderbird, Outlook…).
    Logiciel(String),
    /// Navigateur (webmail par mailto:) ou application du Store (nouvel Outlook,
    /// Courrier) : ils ne s'ouvrent correctement que par le protocole mailto:.
    ParProtocole,
    /// Aucun gestionnaire déclaré.
    Aucun,
}

pub fn gestionnaire_mailto() -> GestionnaireMail {
    let mut tampon = [0u16; 1024];
    let mut n = tampon.len() as u32;
    // SAFETY : tampon et longueur valides.
    let r = unsafe {
        AssocQueryStringW(
            ASSOCF_IS_PROTOCOL | ASSOCF_INIT_IGNOREUNKNOWN | ASSOCF_NOTRUNCATE,
            ASSOCSTR_EXECUTABLE,
            w!("mailto"),
            PCWSTR::null(),
            Some(windows::core::PWSTR(tampon.as_mut_ptr())),
            &mut n,
        )
    };
    if r.is_err() {
        return GestionnaireMail::Aucun;
    }
    let fin = tampon.iter().position(|&c| c == 0).unwrap_or(tampon.len());
    classer_gestionnaire(&String::from_utf16_lossy(&tampon[..fin]), |p| {
        std::path::Path::new(p).is_file()
    })
}

/// Classe l'exécutable associé à mailto: (logique pure, testée).
pub fn classer_gestionnaire(chemin: &str, existe: impl Fn(&str) -> bool) -> GestionnaireMail {
    let bas = chemin.trim().to_ascii_lowercase();
    if bas.is_empty() {
        return GestionnaireMail::Aucun;
    }
    let fichier = bas.rsplit(['\\', '/']).next().unwrap_or("");
    const NAVIGATEURS: &[&str] = &[
        "chrome.exe",
        "msedge.exe",
        "firefox.exe",
        "brave.exe",
        "opera.exe",
        "launcher.exe",
        "vivaldi.exe",
        "iexplore.exe",
        "chromium.exe",
        "waterfox.exe",
        "librewolf.exe",
    ];
    const INTERMEDIAIRES: &[&str] = &[
        "rundll32.exe",
        "explorer.exe",
        "openwith.exe",
        "launchwinapp.exe",
        "cmd.exe",
    ];
    if bas.contains("\\windowsapps\\")
        || NAVIGATEURS.contains(&fichier)
        || INTERMEDIAIRES.contains(&fichier)
    {
        return GestionnaireMail::ParProtocole;
    }
    if existe(chemin.trim()) {
        GestionnaireMail::Logiciel(chemin.trim().to_string())
    } else {
        GestionnaireMail::ParProtocole
    }
}

/// Ancien enregistrement « Clients\Mail » (programme de messagerie par défaut des
/// versions précédentes de Windows) : ligne de commande d'ouverture du logiciel.
fn messagerie_clients_mail() -> Option<String> {
    let lire = |racine: HKEY, cle: &str, valeur: Option<&str>| -> Option<String> {
        let mut tampon = [0u16; 1024];
        let mut taille = (tampon.len() * 2) as u32;
        let v = valeur.map(HSTRING::from);
        // SAFETY : tampon d'octets fourni avec sa taille.
        let r = unsafe {
            RegGetValueW(
                racine,
                &HSTRING::from(cle),
                v.as_ref().map_or(PCWSTR::null(), |h| PCWSTR(h.as_ptr())),
                RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
                None,
                Some(tampon.as_mut_ptr() as *mut _),
                Some(&mut taille),
            )
        };
        if r != ERROR_SUCCESS {
            return None;
        }
        let fin = tampon.iter().position(|&c| c == 0).unwrap_or(tampon.len());
        Some(String::from_utf16_lossy(&tampon[..fin])).filter(|t| !t.trim().is_empty())
    };
    let nom = lire(HKEY_CURRENT_USER, r"Software\Clients\Mail", None)
        .or_else(|| lire(HKEY_LOCAL_MACHINE, r"Software\Clients\Mail", None))?;
    let cle = format!(r"Software\Clients\Mail\{nom}\shell\open\command");
    lire(HKEY_CURRENT_USER, &cle, None).or_else(|| lire(HKEY_LOCAL_MACHINE, &cle, None))
}

/// Sépare « "C:\…\prog.exe" /arg » en (programme, arguments).
pub fn decouper_commande(commande: &str) -> (String, String) {
    let c = commande.trim();
    if let Some(reste) = c.strip_prefix('"')
        && let Some(fin) = reste.find('"')
    {
        return (
            reste[..fin].to_string(),
            reste[fin + 1..].trim().to_string(),
        );
    }
    // Sans guillemets : on cherche la fin du nom en .exe (chemins avec espaces).
    let bas = c.to_ascii_lowercase();
    if let Some(i) = bas.find(".exe") {
        let fin = i + 4;
        return (c[..fin].to_string(), c[fin..].trim().to_string());
    }
    (c.to_string(), String::new())
}

/// Ouvre le logiciel de messagerie par défaut sur sa boîte de réception.
fn ouvrir_messagerie() {
    match gestionnaire_mailto() {
        GestionnaireMail::Logiciel(exe) => {
            crate::journal::info(&format!("ouverture de la messagerie par défaut : {exe}"));
            if executer_shell(&exe, None) {
                return;
            }
        }
        GestionnaireMail::ParProtocole => {}
        GestionnaireMail::Aucun => {
            // Ancien enregistrement, utilisé seulement quand mailto: n'a aucun gestionnaire.
            if let Some(commande) = messagerie_clients_mail() {
                // Les paramètres « %1 » éventuels n'ont pas de sens sans adresse : retirés.
                let (exe, args) = decouper_commande(&commande);
                let args = args.replace("\"%1\"", "").replace("%1", "");
                let args = args.trim();
                crate::journal::info(&format!(
                    "ouverture de la messagerie (Clients\\Mail) : {exe}"
                ));
                if executer_shell(&exe, (!args.is_empty()).then_some(args)) {
                    return;
                }
            }
        }
    }
    // Navigateur, application du Store (nouvel Outlook, Courrier) ou dernier recours :
    // le protocole mailto: ouvre le gestionnaire choisi dans Windows (nouveau message).
    crate::journal::info("ouverture de la messagerie par défaut via mailto:");
    if !executer_shell("mailto:", None) {
        crate::journal::erreur("aucun logiciel de messagerie par défaut dans Windows");
        message(
            "VeilleCourrier",
            tr(
                "Aucun logiciel de messagerie n'est déclaré par défaut dans Windows.\n\nIndiquez l'adresse du webmail ou le programme à ouvrir dans les réglages du compte (champ « Ouvrir au clic »), ou choisissez une application de messagerie par défaut dans Paramètres > Applications > Applications par défaut.",
                "No default mail app is set in Windows.\n\nEnter the webmail address or the program to open in the account settings (\"Open on click\" field), or choose a default mail app in Settings > Apps > Default apps.",
            ),
            false,
        );
    }
}

/// Relance l'exécutable avec des arguments (réglages, aide).
pub fn lancer(args: &[&str]) {
    autoriser_premier_plan();
    let _ = std::process::Command::new(exe()).args(args).spawn();
}

/// Mutex nommé d'instance unique. Renvoie None si une autre instance tourne déjà.
pub fn instance_unique(nom: &str) -> Option<HANDLE> {
    // SAFETY : nom valide ; la poignée reste ouverte toute la vie du processus.
    unsafe {
        let h = CreateMutexW(None, true, &HSTRING::from(nom)).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(h);
            None
        } else {
            Some(h)
        }
    }
}

/// Relâche un verrou d'instance unique avant la fin du processus.
pub fn liberer(h: HANDLE) {
    // SAFETY : poignée obtenue par instance_unique, fermée une seule fois.
    unsafe {
        let _ = windows::Win32::System::Threading::ReleaseMutex(h);
        let _ = CloseHandle(h);
    }
}

/// Fenêtre du résident (si lancé).
pub fn fenetre_resident() -> Option<HWND> {
    // SAFETY : recherche par nom de classe.
    unsafe {
        FindWindowW(CLASSE_RESIDENT, PCWSTR::null())
            .ok()
            .filter(|h| !h.is_invalid())
    }
}

/// Autorise le processus appelé (résident ou `--maj`) à passer au premier plan :
/// sans cela, Windows laisse ses petites fenêtres derrière la fenêtre active.
pub fn autoriser_premier_plan() {
    // SAFETY : appel sans pointeur ; un échec est sans conséquence.
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
}

pub fn poster_resident(msg: u32) -> bool {
    autoriser_premier_plan();
    match fenetre_resident() {
        // SAFETY : message privé sans pointeur.
        Some(h) => unsafe { PostMessageW(Some(h), msg, WPARAM(0), LPARAM(0)).is_ok() },
        None => false,
    }
}

/// Question Oui / Non ; vrai si Oui.
pub fn question(titre: &str, texte: &str) -> bool {
    // SAFETY : chaînes valides.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(texte),
            &HSTRING::from(titre),
            MB_ICONQUESTION | MB_YESNO | MB_SETFOREGROUND | MB_TOPMOST,
        ) == IDYES
    }
}

/// Un verrou d'instance (mutex nommé) existe-t-il encore ?
pub fn verrou_existe(nom: &str) -> bool {
    // SAFETY : ouverture en lecture seule, poignée refermée aussitôt.
    unsafe {
        match windows::Win32::System::Threading::OpenMutexW(
            windows::Win32::System::Threading::SYNCHRONIZATION_SYNCHRONIZE,
            false,
            &HSTRING::from(nom),
        ) {
            Ok(h) => {
                let _ = CloseHandle(h);
                true
            }
            Err(_) => false,
        }
    }
}

pub fn message(titre: &str, texte: &str, erreur: bool) {
    let style = if erreur {
        MB_ICONERROR
    } else {
        MB_ICONINFORMATION
    };
    // SAFETY : chaînes valides.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(texte),
            &HSTRING::from(titre),
            style | MB_OK | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gestionnaire_de_mailto() {
        let oui = |_: &str| true;
        assert_eq!(
            classer_gestionnaire(r"C:\Program Files\Mozilla Thunderbird\thunderbird.exe", oui),
            GestionnaireMail::Logiciel(
                r"C:\Program Files\Mozilla Thunderbird\thunderbird.exe".into()
            )
        );
        assert_eq!(
            classer_gestionnaire(r"C:\Program Files\Mozilla Firefox\firefox.exe", oui),
            GestionnaireMail::ParProtocole
        );
        assert_eq!(
            classer_gestionnaire(
                r"C:\Program Files\WindowsApps\Microsoft.OutlookForWindows_1\olk.exe",
                oui
            ),
            GestionnaireMail::ParProtocole
        );
        assert_eq!(
            classer_gestionnaire(r"C:\x\absent.exe", |_| false),
            GestionnaireMail::ParProtocole
        );
        assert_eq!(classer_gestionnaire("", oui), GestionnaireMail::Aucun);
    }

    #[test]
    fn decoupage_de_commande() {
        assert_eq!(
            decouper_commande(r#""C:\Program Files\Outlook\OUTLOOK.EXE" /recycle"#),
            (
                r"C:\Program Files\Outlook\OUTLOOK.EXE".into(),
                "/recycle".into()
            )
        );
        assert_eq!(
            decouper_commande(r"C:\Program Files\Thunderbird\thunderbird.exe -mail"),
            (
                r"C:\Program Files\Thunderbird\thunderbird.exe".into(),
                "-mail".into()
            )
        );
    }
}
