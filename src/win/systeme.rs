//! Services Windows : DPAPI, registre, instance unique, ouverture de liens,
//! état « ne pas déranger », thème, boîtes de message.

use windows::Win32::Foundation::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

pub const CLASSE_RESIDENT: PCWSTR = w!("VeilleCourrier.Resident");
pub const CLE_RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Messages privés entre processus et fils.
pub const WM_APP_EVENEMENT: u32 = WM_APP + 1;
pub const WM_APP_ICONE: u32 = WM_APP + 2;
pub const WM_APP_RECHARGER: u32 = WM_APP + 3;
pub const WM_APP_APERCU: u32 = WM_APP + 4;
pub const WM_APP_HISTORIQUE: u32 = WM_APP + 5;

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
pub fn ouvrir(cible: &str) {
    let cible = cible.trim().to_string();
    if cible.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        // SAFETY : COM initialisé pour ce fil ; chaînes valides pendant l'appel.
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED
                    | windows::Win32::System::Com::COINIT_DISABLE_OLE1DDE,
            );
            let r = ShellExecuteW(
                None,
                w!("open"),
                &HSTRING::from(cible.as_str()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
            if (r.0 as isize) <= 32 {
                crate::journal::erreur(&format!("ouverture impossible : {cible}"));
            }
        }
    });
}

/// Relance l'exécutable avec des arguments (réglages, aide).
pub fn lancer(args: &[&str]) {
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

pub fn poster_resident(msg: u32) -> bool {
    match fenetre_resident() {
        // SAFETY : message privé sans pointeur.
        Some(h) => unsafe { PostMessageW(Some(h), msg, WPARAM(0), LPARAM(0)).is_ok() },
        None => false,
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
            style | MB_OK | MB_SETFOREGROUND,
        );
    }
}
