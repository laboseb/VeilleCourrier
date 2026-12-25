//! Fenêtre d'alerte, au-dessus de tout et sans jamais prendre le focus.
//! Trois styles :
//! - carte dans un coin de l'écran ;
//! - fenêtre flottante, déplaçable par son en-tête (position mémorisée) ;
//! - volet latéral replié en liseré bleu nuit et or au bord de l'écran,
//!   qui s'ouvre quand la souris bute sur le bord (après un délai réglable)
//!   et se replie dès qu'elle s'éloigne.

use std::cell::RefCell;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::charte::{self, Palette, Rgb};
use crate::config::{Coin, Cote, StyleAlerte};
use crate::lang::{tr, trs};
use crate::tableau::Ligne;

const CLASSE: PCWSTR = w!("VeilleCourrier.Alerte");
const MINUTEUR: usize = 1;
const MINUTEUR_OUVERTURE: usize = 2;
const MINUTEUR_FERMETURE: usize = 3;
/// Délai avant de replier le volet quand la souris s'en va.
const DELAI_REPLI_MS: u32 = 700;
/// WM_MOUSELEAVE (défini dans Win32_UI_Controls, non importé ici).
const WM_MOUSELEAVE: u32 = 0x02A3;

/// Notifications envoyées au résident.
pub const WM_APP_ALERTE_CLIC: u32 = WM_APP + 20;
/// wParam : 0 = disparue seule, 1 = fermée ou consultée par l'utilisateur.
pub const WM_APP_ALERTE_FERMEE: u32 = WM_APP + 21;
/// Fenêtre flottante déplacée : wParam = x, lParam = y (coin haut gauche).
pub const WM_APP_ALERTE_DEPLACEE: u32 = WM_APP + 22;

#[derive(Clone)]
pub struct Contenu {
    pub lignes: Vec<Ligne>,
    pub palette: Palette,
    pub lettre: bool,
    pub duree_s: u32,
    /// Titre « derniers messages ».
    pub historique: bool,
    /// Épinglée dès l'affichage (historique demandé).
    pub epingler: bool,
    pub coin: Coin,
    pub ecran: u32,
    pub opacite: u8,
    pub style: StyleAlerte,
    pub position: Option<(i32, i32)>,
    pub cote: Cote,
    pub position_v: u8,
    pub delai_ms: u32,
    /// Volet latéral : couleurs des comptes ayant du nouveau (marques sur le liseré).
    pub marques: Vec<Rgb>,
    /// Volet latéral : ouvrir le volet maintenant (sinon simple mise à jour du liseré).
    pub ouvrir: bool,
    /// Zoom du contenu (100 = taille normale).
    pub zoom: u16,
    /// Comptes les plus anciens laissés de côté faute de place à l'écran (calculé à l'affichage).
    pub masquees: usize,
}

impl Contenu {
    /// Lignes réellement affichées (les plus anciennes peuvent manquer de place).
    fn visibles(&self) -> &[Ligne] {
        &self.lignes[self.masquees.min(self.lignes.len())..]
    }
}

/// Adapte le contenu à la hauteur de l'écran : on retire d'abord les messages
/// précédents des comptes les plus anciens, puis, s'il le faut, ces comptes eux-mêmes.
/// Le compte le plus récent reste toujours affiché.
fn ajuster(c: &mut Contenu) {
    let (mon, travail) = moniteur(c.ecran);
    let z = c.zoom.clamp(80, 250) as f32 / 100.0;
    let e = echelle(mon) * z;
    let limite = travail.bottom - travail.top;
    c.masquees = 0;
    while hauteur(e, c.visibles()) > limite {
        let debut = c.masquees;
        if let Some(l) = c.lignes[debut..]
            .iter_mut()
            .find(|l| !l.precedents.is_empty())
        {
            l.precedents.pop();
        } else if c.lignes.len() - c.masquees > 1 {
            c.masquees += 1;
        } else {
            break;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Zone {
    Ligne(usize),
    Epingle,
    Fermer,
}

struct Etat {
    hwnd: HWND,
    resident: HWND,
    contenu: Option<Contenu>,
    restant: u32,
    epingle: bool,
    souris: bool,
    survol: Option<Zone>,
    echelle: f32,
    zones: Vec<(RECT, Zone)>,
    /// Volet latéral déplié ?
    deplie: bool,
    /// Volet latéral : minuteur d'ouverture armé ?
    ouverture_armee: bool,
    /// Volet masqué (plein écran, pause de l'affichage).
    suspendu: bool,
    /// En-tête (zone de déplacement de la fenêtre flottante), coordonnées client.
    tete: RECT,
}

thread_local! {
    static ETAT: RefCell<Option<Etat>> = const { RefCell::new(None) };
}

fn rgb(c: Rgb) -> COLORREF {
    COLORREF(c[0] as u32 | ((c[1] as u32) << 8) | ((c[2] as u32) << 16))
}

fn px(e: f32, v: i32) -> i32 {
    (v as f32 * e).round() as i32
}

/// Crée la fenêtre (cachée). À appeler une fois depuis le fil de l'interface.
pub fn creer(instance: HINSTANCE, resident: HWND) -> windows::core::Result<()> {
    // SAFETY : enregistrement de classe et création de fenêtre classiques.
    unsafe {
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASSE,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            CLASSE,
            w!("VeilleCourrier"),
            WS_POPUP,
            0,
            0,
            10,
            10,
            None,
            None,
            Some(instance),
            None,
        )?;
        ETAT.with(|e| {
            *e.borrow_mut() = Some(Etat {
                hwnd,
                resident,
                contenu: None,
                restant: 0,
                epingle: false,
                souris: false,
                survol: None,
                echelle: 1.0,
                zones: Vec::new(),
                deplie: false,
                ouverture_armee: false,
                suspendu: false,
                tete: RECT::default(),
            })
        });
    }
    Ok(())
}

/// Moniteur choisi (0 = principal, n = n-ième écran) et sa zone de travail.
fn moniteur(index: u32) -> (HMONITOR, RECT) {
    unsafe extern "system" fn collecte(
        h: HMONITOR,
        _: HDC,
        _: *mut RECT,
        l: LPARAM,
    ) -> windows::core::BOOL {
        // SAFETY : l pointe sur le Vec fourni par l'appelant, vivant pendant l'énumération.
        unsafe { (*(l.0 as *mut Vec<HMONITOR>)).push(h) };
        TRUE
    }
    // SAFETY : énumération synchrone ; structures de sortie fournies.
    unsafe {
        let mut liste: Vec<HMONITOR> = Vec::new();
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collecte),
            LPARAM(&mut liste as *mut _ as isize),
        );
        let principal = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let h = if index == 0 {
            principal
        } else {
            liste.get(index as usize - 1).copied().unwrap_or(principal)
        };
        (h, zone_travail(h))
    }
}

fn zone_travail(h: HMONITOR) -> RECT {
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : structure de sortie fournie.
    unsafe {
        let _ = GetMonitorInfoW(h, &mut mi);
    }
    mi.rcWork
}

fn echelle(h: HMONITOR) -> f32 {
    let mut dpi = (96u32, 96u32);
    // SAFETY : sorties fournies.
    unsafe {
        let _ = GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dpi.0, &mut dpi.1);
    }
    (dpi.0.max(96) as f32) / 96.0
}

const H_LIGNE: i32 = 32;
const H_PETITE: i32 = 20;
const H_SEPARATION: i32 = 9;

/// Hauteur du bloc d'un compte : message le plus récent, précédents en petit, reste éventuel.
fn hauteur_bloc(e: f32, ln: &Ligne) -> i32 {
    let petites =
        ln.precedents.len() as i32 + i32::from(ln.non_affiches() > 0 && !ln.precedents.is_empty());
    px(e, H_LIGNE) + px(e, H_PETITE) * petites + if petites > 0 { px(e, 4) } else { 0 }
}

fn hauteur(e: f32, lignes: &[Ligne]) -> i32 {
    let blocs: i32 = lignes.iter().map(|l| hauteur_bloc(e, l)).sum();
    let separations = px(e, H_SEPARATION) * (lignes.len().max(1) as i32 - 1);
    px(e, 2 + 28 + 2) + blocs.max(px(e, H_LIGNE)) + separations + px(e, 24)
}

const LARGEUR: i32 = 380;

/// Géométrie (x, y, largeur, hauteur, échelle) selon le style et l'état déplié.
fn geometrie(c: &Contenu, deplie: bool) -> (i32, i32, i32, i32, f32) {
    let (mon, travail) = moniteur(c.ecran);
    let z = c.zoom.clamp(80, 250) as f32 / 100.0;
    let e = echelle(mon) * z;
    let (tl, th) = (travail.right - travail.left, travail.bottom - travail.top);
    if c.style == StyleAlerte::Laterale {
        // Liseré : bande fine au bord, à la hauteur choisie.
        let hl = (th as f32 * 0.28).max(150.0 * e).min(th as f32) as i32;
        let yl = travail.top + ((th - hl) as f32 * c.position_v.clamp(5, 95) as f32 / 100.0) as i32;
        if !deplie {
            // Le liseré grossit moins vite que le contenu.
            let lw = px(echelle(mon) * z.sqrt(), 7).max(5);
            let x = if c.cote == Cote::Droite {
                travail.right - lw
            } else {
                travail.left
            };
            return (x, yl, lw, hl, e);
        }
        let (l, h) = (px(e, LARGEUR).min(tl), hauteur(e, c.visibles()).min(th));
        let centre = yl + hl / 2;
        let y = (centre - h / 2).clamp(travail.top, travail.bottom - h);
        let x = if c.cote == Cote::Droite {
            travail.right - l
        } else {
            travail.left
        };
        return (x, y, l, h, e);
    }
    let (l, h) = (px(e, LARGEUR), hauteur(e, c.visibles()));
    if c.style == StyleAlerte::Flottante
        && let Some((x, y)) = c.position
    {
        // Position mémorisée, si elle est encore sur un écran.
        // SAFETY : simple interrogation.
        let m = unsafe {
            MonitorFromPoint(
                POINT {
                    x: x + 20,
                    y: y + 10,
                },
                MONITOR_DEFAULTTONULL,
            )
        };
        if !m.is_invalid() {
            let t = zone_travail(m);
            let e2 = echelle(m) * z;
            let (l2, h2) = (px(e2, LARGEUR), hauteur(e2, c.visibles()));
            return (
                x.clamp(t.left, (t.right - l2).max(t.left)),
                y.clamp(t.top, (t.bottom - h2).max(t.top)),
                l2,
                h2,
                e2,
            );
        }
    }
    let marge = px(e, 14);
    let (l, h) = (l.min(tl), h.min(th));
    let (x, y) = match c.coin {
        Coin::BasDroite => (travail.right - l - marge, travail.bottom - h - marge),
        Coin::BasGauche => (travail.left + marge, travail.bottom - h - marge),
        Coin::HautDroite => (travail.right - l - marge, travail.top + marge),
        Coin::HautGauche => (travail.left + marge, travail.top + marge),
    };
    (x, y, l, h, e)
}

/// Place et montre la fenêtre (aucun emprunt de l'état ne doit être actif).
fn placer(hwnd: HWND, x: i32, y: i32, l: i32, h: i32, opacite: u8, visible: bool) {
    let alpha = ((opacite.clamp(60, 100) as u32 * 255) / 100) as u8;
    // SAFETY : fenêtre valide créée par ce module.
    unsafe {
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
        let drapeaux = SWP_NOACTIVATE
            | if visible {
                SWP_SHOWWINDOW
            } else {
                SWP_HIDEWINDOW
            };
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, l, h, drapeaux);
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

/// Affiche ou met à jour l'alerte selon son style.
pub fn afficher(mut c: Contenu) {
    if c.style != StyleAlerte::Laterale && c.lignes.is_empty() {
        masquer();
        return;
    }
    ajuster(&mut c);
    let lateral = c.style == StyleAlerte::Laterale;
    let deplier = !lateral
        || c.ouvrir
        || ETAT.with(|s| {
            s.borrow().as_ref().is_some_and(|s| {
                s.deplie
                    && s.contenu
                        .as_ref()
                        .is_some_and(|x| x.style == StyleAlerte::Laterale)
            })
        });
    let (x, y, l, h, e) = geometrie(&c, deplier);
    let opacite = if lateral && !deplier { 100 } else { c.opacite };
    let infos = ETAT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut()?;
        if !lateral || c.ouvrir {
            s.restant = c.duree_s.max(3);
            s.epingle = c.epingler;
        }
        s.echelle = e;
        s.survol = None;
        s.deplie = lateral && deplier;
        let visible = !(lateral && s.suspendu);
        // Volet ouvert automatiquement : compte à rebours ; ouvert à la main : repli à la sortie de la souris.
        let minuteur = !lateral || (c.ouvrir && !c.epingler);
        s.contenu = Some(c);
        Some((s.hwnd, visible, minuteur))
    });
    let Some((hwnd, visible, minuteur)) = infos else {
        return;
    };
    placer(hwnd, x, y, l, h, opacite, visible);
    // SAFETY : minuteur sur une fenêtre valide.
    unsafe {
        if minuteur && deplier {
            SetTimer(Some(hwnd), MINUTEUR, 1000, None);
        } else {
            let _ = KillTimer(Some(hwnd), MINUTEUR);
        }
    }
}

/// Déplie le volet latéral (survol prolongé du liseré ou clic).
fn deplier() {
    let c = ETAT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut()?;
        let mut c = s.contenu.clone()?;
        c.ouvrir = true;
        c.epingler = false;
        s.ouverture_armee = false;
        Some(c)
    });
    if let Some(c) = c {
        afficher(c);
        // Ouvert à la main : pas de compte à rebours, repli quand la souris part.
        if let Some(h) = ETAT.with(|s| s.borrow().as_ref().map(|s| s.hwnd)) {
            // SAFETY : fenêtre valide.
            unsafe {
                let _ = KillTimer(Some(h), MINUTEUR);
            }
        }
    }
}

/// Replie le volet latéral en liseré.
fn replier() {
    let c = ETAT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut()?;
        s.deplie = false;
        s.epingle = false;
        s.souris = false;
        let mut c = s.contenu.clone()?;
        c.ouvrir = false;
        Some((c, s.hwnd))
    });
    if let Some((c, h)) = c {
        // SAFETY : fenêtre valide.
        unsafe {
            let _ = KillTimer(Some(h), MINUTEUR);
            let _ = KillTimer(Some(h), MINUTEUR_FERMETURE);
        }
        let (x, y, l, hh, _) = geometrie(&c, false);
        let visible = ETAT.with(|s| s.borrow().as_ref().is_some_and(|s| !s.suspendu));
        placer(h, x, y, l, hh, 100, visible);
    }
}

fn style_courant() -> Option<StyleAlerte> {
    ETAT.with(|s| {
        s.try_borrow()
            .ok()
            .and_then(|s| s.as_ref().and_then(|s| s.contenu.as_ref().map(|c| c.style)))
    })
}

/// Ferme l'alerte (en style latéral : replie le volet, le liseré reste).
pub fn masquer() {
    if style_courant() == Some(StyleAlerte::Laterale) {
        replier();
        return;
    }
    cacher_tout();
}

/// Cache complètement la fenêtre (changement de style, arrêt).
pub fn cacher_tout() {
    let hwnd = ETAT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut()?;
        s.contenu = None;
        s.epingle = false;
        s.souris = false;
        s.survol = None;
        s.deplie = false;
        Some(s.hwnd)
    });
    if let Some(h) = hwnd {
        // SAFETY : fenêtre valide ; aucun emprunt actif.
        unsafe {
            for m in [MINUTEUR, MINUTEUR_OUVERTURE, MINUTEUR_FERMETURE] {
                let _ = KillTimer(Some(h), m);
            }
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}

/// Volet latéral : masque le liseré pendant un plein écran ou une présentation.
pub fn suspendre(oui: bool) {
    let r = ETAT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut()?;
        let lateral = s
            .contenu
            .as_ref()
            .is_some_and(|c| c.style == StyleAlerte::Laterale);
        if !lateral || s.suspendu == oui {
            return None;
        }
        s.suspendu = oui;
        Some((s.hwnd, s.deplie))
    });
    if let Some((h, deplie)) = r {
        if oui {
            // SAFETY : fenêtre valide.
            unsafe {
                let _ = ShowWindow(h, SW_HIDE);
            }
        } else if deplie {
            deplier();
        } else {
            replier();
        }
    }
}

pub fn visible() -> bool {
    ETAT.with(|s| s.borrow().as_ref().is_some_and(|s| s.contenu.is_some()))
}

fn curseur_dedans(h: HWND) -> bool {
    let mut p = POINT::default();
    let mut r = RECT::default();
    // SAFETY : sorties fournies.
    unsafe {
        let _ = GetCursorPos(&mut p);
        let _ = GetWindowRect(h, &mut r);
    }
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

/// Liseré : bande bleu nuit filetée d'or, avec une marque par compte ayant du nouveau.
fn peindre_lisere(s: &Etat, hdc_ecran: HDC) {
    let Some(c) = s.contenu.as_ref() else { return };
    let e = s.echelle;
    let mut rc = RECT::default();
    // SAFETY : dessin double tampon, objets GDI libérés.
    unsafe {
        let _ = GetClientRect(s.hwnd, &mut rc);
        let (l, h) = (rc.right, rc.bottom);
        let dc = CreateCompatibleDC(Some(hdc_ecran));
        let bmp = CreateCompatibleBitmap(hdc_ecran, l, h);
        let ancien = SelectObject(dc, bmp.into());
        let fond = CreateSolidBrush(rgb(charte::NUIT_FOND));
        FillRect(dc, &rc, fond);
        let _ = DeleteObject(fond.into());
        // Filet d'or côté intérieur de l'écran, et bouts dorés.
        let or = CreateSolidBrush(rgb(if s.souris {
            charte::OR_PALE
        } else {
            charte::OR
        }));
        let ep = px(e, 2).max(1);
        let filet = if c.cote == Cote::Droite {
            RECT {
                left: 0,
                top: 0,
                right: ep,
                bottom: h,
            }
        } else {
            RECT {
                left: l - ep,
                top: 0,
                right: l,
                bottom: h,
            }
        };
        FillRect(dc, &filet, or);
        FillRect(
            dc,
            &RECT {
                left: 0,
                top: 0,
                right: l,
                bottom: ep,
            },
            or,
        );
        FillRect(
            dc,
            &RECT {
                left: 0,
                top: h - ep,
                right: l,
                bottom: h,
            },
            or,
        );
        let _ = DeleteObject(or.into());
        let d = (l - ep - px(e, 1)).max(3);
        let x0 = if c.cote == Cote::Droite {
            ep + (l - ep - d) / 2
        } else {
            (l - ep - d) / 2
        };
        if c.marques.is_empty() {
            // Trois points dorés discrets au centre (poignée).
            for i in -1..=1 {
                pastille(
                    dc,
                    x0,
                    h / 2 + i * (d + px(e, 4)) - d / 2,
                    d,
                    charte::OR,
                    charte::OR,
                    false,
                );
            }
        } else {
            let pas = d + px(e, 5);
            let max = ((h - px(e, 16)) / pas).max(1) as usize;
            for (i, m) in c.marques.iter().take(max).enumerate() {
                pastille(dc, x0, px(e, 10) + i as i32 * pas, d, *m, *m, false);
            }
        }
        let _ = BitBlt(hdc_ecran, 0, 0, l, h, Some(dc), 0, 0, SRCCOPY);
        SelectObject(dc, ancien);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
    }
}

fn police(e: f32, taille: i32, graisse: i32, nom: PCWSTR) -> HFONT {
    // SAFETY : création d'une police GDI (détruite par l'appelant).
    unsafe {
        CreateFontW(
            -px(e, taille),
            0,
            0,
            0,
            graisse,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            nom,
        )
    }
}

fn texte(hdc: HDC, s: &str, r: RECT, couleur: Rgb, format: DRAW_TEXT_FORMAT) {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    let mut r = r;
    // SAFETY : tampon et rectangle valides.
    unsafe {
        SetTextColor(hdc, rgb(couleur));
        DrawTextW(
            hdc,
            &mut v,
            &mut r,
            format | DT_NOPREFIX | DT_SINGLELINE | DT_VCENTER,
        );
    }
}

fn pastille(hdc: HDC, x: i32, y: i32, d: i32, c: Rgb, anneau: Rgb, creux: bool) {
    let d = d.max(8);
    let donnees = charte::disque_bgra(
        d as usize,
        c,
        Some((anneau, (d as f32 * 0.09).max(1.0))),
        creux,
    );
    // SAFETY : DIB temporaire sélectionné dans un DC mémoire puis libéré.
    unsafe {
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = d;
        bmi.bmiHeader.biHeight = -d;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(Some(hdc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            return;
        };
        if !bits.is_null() {
            std::ptr::copy_nonoverlapping(donnees.as_ptr(), bits as *mut u8, donnees.len());
            let dc = CreateCompatibleDC(Some(hdc));
            let ancien = SelectObject(dc, bmp.into());
            let bf = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = AlphaBlend(hdc, x, y, d, d, dc, 0, 0, d, d, bf);
            SelectObject(dc, ancien);
            let _ = DeleteDC(dc);
        }
        let _ = DeleteObject(bmp.into());
    }
}

fn peindre(s: &mut Etat, hdc_ecran: HDC) {
    let Some(c) = s.contenu.as_ref() else { return };
    let e = s.echelle;
    let p = c.palette;
    let mut rc = RECT::default();
    // SAFETY : dessin double tampon dans un DC mémoire, objets GDI libérés en fin de fonction.
    unsafe {
        let _ = GetClientRect(s.hwnd, &mut rc);
        let (l, h) = (rc.right, rc.bottom);
        let dc = CreateCompatibleDC(Some(hdc_ecran));
        let bmp = CreateCompatibleBitmap(hdc_ecran, l, h);
        let ancien_bmp = SelectObject(dc, bmp.into());
        SetBkMode(dc, TRANSPARENT);

        let pinceau = |c: Rgb| CreateSolidBrush(rgb(c));
        let fond = pinceau(p.fond);
        FillRect(dc, &rc, fond);
        let _ = DeleteObject(fond.into());

        // Filet d'or supérieur.
        let filet = pinceau(p.filet);
        FillRect(
            dc,
            &RECT {
                left: 0,
                top: 0,
                right: l,
                bottom: px(e, 2),
            },
            filet,
        );

        let f_titre = police(e, 11, 600, w!("Segoe UI"));
        let f_icone = police(e, 12, 400, w!("Segoe MDL2 Assets"));
        let f_compte = police(e, 12, 600, w!("Segoe UI"));
        let f_texte = police(e, 12, 400, w!("Segoe UI"));
        let f_petit = police(e, 11, 400, w!("Segoe UI"));
        let f_lettre = police(e, 10, 700, w!("Segoe UI"));
        let f_precedent = police(e, 10, 400, w!("Segoe UI"));

        s.zones.clear();
        let marge = px(e, 14);

        // En-tête : titre et boutons.
        let haut = px(e, 2);
        let h_tete = px(e, 28);
        let ancienne_police = SelectObject(dc, f_titre.into());
        let titre = if c.historique {
            tr(
                "VEILLECOURRIER · DERNIERS MESSAGES",
                "VEILLECOURRIER · LATEST MESSAGES",
            )
        } else {
            "VEILLECOURRIER"
        };
        texte(
            dc,
            titre,
            RECT {
                left: marge,
                top: haut,
                right: l - px(e, 70),
                bottom: haut + h_tete,
            },
            p.compte,
            DT_LEFT,
        );

        let taille_btn = px(e, 26);
        let r_fermer = RECT {
            left: l - px(e, 8) - taille_btn,
            top: haut + px(e, 1),
            right: l - px(e, 8),
            bottom: haut + px(e, 1) + taille_btn,
        };
        let r_epingle = RECT {
            left: r_fermer.left - taille_btn,
            top: r_fermer.top,
            right: r_fermer.left,
            bottom: r_fermer.bottom,
        };
        s.tete = RECT {
            left: 0,
            top: 0,
            right: r_epingle.left,
            bottom: haut + h_tete,
        };
        for (r, z) in [(r_epingle, Zone::Epingle), (r_fermer, Zone::Fermer)] {
            if s.survol == Some(z) {
                let b = pinceau(p.survol);
                FillRect(dc, &r, b);
                let _ = DeleteObject(b.into());
            }
            s.zones.push((r, z));
        }
        SelectObject(dc, f_icone.into());
        let glyphe_epingle = if s.epingle { "\u{E841}" } else { "\u{E718}" };
        texte(
            dc,
            glyphe_epingle,
            r_epingle,
            if s.epingle { p.filet } else { p.doux },
            DT_CENTER,
        );
        texte(dc, "\u{E8BB}", r_fermer, p.doux, DT_CENTER);

        // Séparateur fin.
        let sep = pinceau(p.bord);
        let y_sep = haut + h_tete;
        FillRect(
            dc,
            &RECT {
                left: marge,
                top: y_sep,
                right: l - marge,
                bottom: y_sep + px(e, 1).max(1),
            },
            sep,
        );
        let _ = DeleteObject(sep.into());

        // Comptes, du plus récent au plus ancien : le dernier message en tête, puis
        // jusqu'à cinq précédents en plus petit ; un trait horizontal sépare les comptes.
        let h_ligne = px(e, H_LIGNE);
        let h_petite = px(e, H_PETITE);
        let mut y = y_sep + px(e, 2);
        let d = px(e, 20);
        let l_compte = px(e, 104);
        let l_heure = px(e, 44);
        let x_texte = marge + d + px(e, 10);
        let visibles = c.lignes.iter().enumerate().skip(c.masquees);
        for (rang, (i, ln)) in visibles.rev().enumerate() {
            if rang > 0 {
                // Trait de séparation entre deux comptes.
                let y_trait = y + px(e, H_SEPARATION) / 2;
                let b = pinceau(p.bord);
                FillRect(
                    dc,
                    &RECT {
                        left: marge,
                        top: y_trait,
                        right: l - marge,
                        bottom: y_trait + px(e, 1).max(1),
                    },
                    b,
                );
                let _ = DeleteObject(b.into());
                y += px(e, H_SEPARATION);
            }
            let h_bloc = hauteur_bloc(e, ln);
            let r = RECT {
                left: px(e, 4),
                top: y,
                right: l - px(e, 4),
                bottom: y + h_bloc,
            };
            if s.survol == Some(Zone::Ligne(i)) {
                let b = pinceau(p.survol);
                FillRect(dc, &r, b);
                let _ = DeleteObject(b.into());
            }
            s.zones.push((r, Zone::Ligne(i)));
            let yd = y + (h_ligne - d) / 2;
            pastille(
                dc,
                marge,
                yd,
                d,
                ln.couleur,
                if ln.erreur {
                    ln.couleur
                } else {
                    charte::OR_PALE
                },
                ln.erreur,
            );
            if c.lettre && !ln.erreur && !ln.lettre.is_empty() {
                SelectObject(dc, f_lettre.into());
                texte(
                    dc,
                    &ln.lettre,
                    RECT {
                        left: marge,
                        top: yd,
                        right: marge + d,
                        bottom: yd + d,
                    },
                    charte::texte_sur(ln.couleur),
                    DT_CENTER,
                );
            }
            SelectObject(dc, f_compte.into());
            texte(
                dc,
                &ln.compte,
                RECT {
                    left: x_texte,
                    top: y,
                    right: x_texte + l_compte,
                    bottom: y + h_ligne,
                },
                p.compte,
                DT_LEFT | DT_END_ELLIPSIS,
            );
            SelectObject(dc, f_texte.into());
            let x_exp = x_texte + l_compte + px(e, 8);
            let couleur_texte = if ln.erreur { p.erreur } else { p.texte };
            // Sans précédents affichés, le nombre d'autres messages reste indiqué en tête.
            let tete = if ln.precedents.is_empty() {
                ln.texte_complet()
            } else {
                ln.texte.clone()
            };
            texte(
                dc,
                &tete,
                RECT {
                    left: x_exp,
                    top: y,
                    right: l - marge - l_heure,
                    bottom: y + h_ligne,
                },
                couleur_texte,
                DT_LEFT | DT_END_ELLIPSIS,
            );
            SelectObject(dc, f_petit.into());
            texte(
                dc,
                &ln.heure,
                RECT {
                    left: l - marge - l_heure,
                    top: y,
                    right: l - marge,
                    bottom: y + h_ligne,
                },
                p.doux,
                DT_RIGHT,
            );
            y += h_ligne;
            // Messages précédents du même compte, en plus petit.
            if !ln.precedents.is_empty() {
                SelectObject(dc, f_precedent.into());
                for (exp, h_msg) in &ln.precedents {
                    texte(
                        dc,
                        exp,
                        RECT {
                            left: x_exp,
                            top: y,
                            right: l - marge - l_heure,
                            bottom: y + h_petite,
                        },
                        p.doux,
                        DT_LEFT | DT_END_ELLIPSIS,
                    );
                    texte(
                        dc,
                        h_msg,
                        RECT {
                            left: l - marge - l_heure,
                            top: y,
                            right: l - marge,
                            bottom: y + h_petite,
                        },
                        p.doux,
                        DT_RIGHT,
                    );
                    y += h_petite;
                }
                let reste = ln.non_affiches();
                if reste > 0 {
                    texte(
                        dc,
                        &trs(
                            format!("+ {reste} autre(s) message(s) non lu(s)"),
                            format!("+ {reste} more unread message(s)"),
                        ),
                        RECT {
                            left: x_exp,
                            top: y,
                            right: l - marge,
                            bottom: y + h_petite,
                        },
                        p.doux,
                        DT_LEFT | DT_END_ELLIPSIS,
                    );
                    y += h_petite;
                }
                y += px(e, 4);
            }
        }

        // Pied : compte à rebours ou état épinglé.
        SelectObject(dc, f_petit.into());
        let lateral = c.style == StyleAlerte::Laterale;
        let pied = if lateral && !s.epingle {
            tr(
                "Se replie quand la souris s'éloigne · cliquez pour ouvrir",
                "Folds away when the mouse leaves · click to open",
            )
            .to_string()
        } else if s.epingle {
            tr(
                "Épinglée · cliquez une ligne pour ouvrir la messagerie",
                "Pinned · click a line to open the mailbox",
            )
            .to_string()
        } else if s.souris {
            tr(
                "En pause tant que la souris est ici",
                "Paused while the mouse is here",
            )
            .to_string()
        } else {
            trs(
                format!("Disparaît dans {} s · cliquez pour ouvrir", s.restant),
                format!("Closes in {} s · click to open", s.restant),
            )
        };
        texte(
            dc,
            &pied,
            RECT {
                left: marge,
                top: h - px(e, 24),
                right: l - marge,
                bottom: h - px(e, 2),
            },
            p.doux,
            DT_LEFT | DT_END_ELLIPSIS,
        );

        // Cadre.
        let bord = pinceau(p.bord);
        FrameRect(dc, &rc, bord);
        let _ = DeleteObject(bord.into());
        FillRect(
            dc,
            &RECT {
                left: 0,
                top: 0,
                right: l,
                bottom: px(e, 2),
            },
            filet,
        );
        let _ = DeleteObject(filet.into());

        let _ = BitBlt(hdc_ecran, 0, 0, l, h, Some(dc), 0, 0, SRCCOPY);
        SelectObject(dc, ancienne_police);
        for f in [
            f_titre,
            f_icone,
            f_compte,
            f_texte,
            f_petit,
            f_lettre,
            f_precedent,
        ] {
            let _ = DeleteObject(f.into());
        }
        SelectObject(dc, ancien_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
    }
}

fn zone_a(s: &Etat, x: i32, y: i32) -> Option<Zone> {
    s.zones
        .iter()
        .find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
        .map(|(_, z)| *z)
}

fn coords(l: LPARAM) -> (i32, i32) {
    (
        (l.0 & 0xFFFF) as i16 as i32,
        ((l.0 >> 16) & 0xFFFF) as i16 as i32,
    )
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY : procédure de fenêtre appelée par le système ; tous les accès à l'état
    // passent par try_borrow(_mut) et aucun emprunt n'est gardé pendant un appel
    // système susceptible de renvoyer un message à cette fenêtre.
    unsafe {
        // (style, déplié, épinglé, délai d'ouverture, résident)
        let info = ETAT.with(|s| {
            s.try_borrow().ok().and_then(|s| {
                s.as_ref().map(|s| {
                    let st = s.contenu.as_ref().map(|c| c.style);
                    (
                        st,
                        s.deplie,
                        s.epingle,
                        s.contenu.as_ref().map(|c| c.delai_ms).unwrap_or(500),
                        s.resident,
                    )
                })
            })
        });
        let Some((style, deplie, epingle, delai, resident)) = info else {
            return DefWindowProcW(hwnd, msg, wp, lp);
        };
        let lateral = style == Some(StyleAlerte::Laterale);
        let lisere = lateral && !deplie;
        match msg {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_ERASEBKGND => return LRESULT(1),
            WM_DPICHANGED => return LRESULT(0),
            WM_NCHITTEST if style == Some(StyleAlerte::Flottante) => {
                // L'en-tête (hors boutons) sert de poignée de déplacement.
                let mut p = POINT {
                    x: (lp.0 & 0xFFFF) as i16 as i32,
                    y: ((lp.0 >> 16) & 0xFFFF) as i16 as i32,
                };
                let _ = ScreenToClient(hwnd, &mut p);
                let dans_tete = ETAT.with(|s| {
                    s.try_borrow().ok().and_then(|s| {
                        s.as_ref().map(|s| {
                            let t = s.tete;
                            p.x >= t.left && p.x < t.right && p.y >= t.top && p.y < t.bottom
                        })
                    })
                });
                if dans_tete == Some(true) {
                    return LRESULT(HTCAPTION as isize);
                }
            }
            WM_ENTERSIZEMOVE => {
                // Pendant le déplacement, le compte à rebours est suspendu.
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                    {
                        s.souris = true;
                    }
                });
            }
            WM_EXITSIZEMOVE if style == Some(StyleAlerte::Flottante) => {
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                    {
                        s.souris = false;
                    }
                });
                let mut r = RECT::default();
                let _ = GetWindowRect(hwnd, &mut r);
                let _ = PostMessageW(
                    Some(resident),
                    WM_APP_ALERTE_DEPLACEE,
                    WPARAM(r.left as isize as usize),
                    LPARAM(r.top as isize),
                );
                return LRESULT(0);
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                    {
                        if lisere {
                            peindre_lisere(s, hdc);
                        } else {
                            peindre(s, hdc);
                        }
                    }
                });
                let _ = EndPaint(hwnd, &ps);
                return LRESULT(0);
            }
            WM_TIMER if wp.0 == MINUTEUR_OUVERTURE => {
                let _ = KillTimer(Some(hwnd), MINUTEUR_OUVERTURE);
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                    {
                        s.ouverture_armee = false;
                    }
                });
                // La souris doit toujours buter sur le liseré : pas d'ouverture sur simple passage.
                if lisere && curseur_dedans(hwnd) {
                    deplier();
                }
                return LRESULT(0);
            }
            WM_TIMER if wp.0 == MINUTEUR_FERMETURE => {
                let _ = KillTimer(Some(hwnd), MINUTEUR_FERMETURE);
                if lateral && deplie && !epingle && !curseur_dedans(hwnd) {
                    replier();
                    let _ =
                        PostMessageW(Some(resident), WM_APP_ALERTE_FERMEE, WPARAM(1), LPARAM(0));
                }
                return LRESULT(0);
            }
            WM_TIMER if wp.0 == MINUTEUR => {
                let mut expire = false;
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                        && s.contenu.is_some()
                        && !s.epingle
                        && !s.souris
                    {
                        s.restant = s.restant.saturating_sub(1);
                        expire = s.restant == 0;
                    }
                });
                if expire {
                    if lateral {
                        // Ouverture automatique terminée : le liseré garde ses marques.
                        replier();
                    } else {
                        cacher_tout();
                        let _ = PostMessageW(
                            Some(resident),
                            WM_APP_ALERTE_FERMEE,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                } else {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                return LRESULT(0);
            }
            WM_MOUSEMOVE => {
                let (x, y) = coords(lp);
                let mut suivre = false;
                let mut armer = false;
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                    {
                        if !s.souris {
                            s.souris = true;
                            suivre = true;
                        }
                        s.survol = if lisere { None } else { zone_a(s, x, y) };
                        if lisere && !s.ouverture_armee {
                            s.ouverture_armee = true;
                            armer = true;
                        }
                    }
                });
                if suivre {
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut t);
                }
                if armer {
                    if delai == 0 {
                        deplier();
                    } else {
                        SetTimer(Some(hwnd), MINUTEUR_OUVERTURE, delai, None);
                    }
                }
                if lateral && deplie {
                    let _ = KillTimer(Some(hwnd), MINUTEUR_FERMETURE);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                return LRESULT(0);
            }
            WM_MOUSELEAVE => {
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                    {
                        s.souris = false;
                        s.survol = None;
                        s.ouverture_armee = false;
                    }
                });
                if lisere {
                    // La souris n'a fait que passer : on annule l'ouverture.
                    let _ = KillTimer(Some(hwnd), MINUTEUR_OUVERTURE);
                } else if lateral && deplie && !epingle {
                    SetTimer(Some(hwnd), MINUTEUR_FERMETURE, DELAI_REPLI_MS, None);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                return LRESULT(0);
            }
            WM_SETCURSOR => {
                let cliquable = lisere
                    || ETAT.with(|s| {
                        s.try_borrow()
                            .ok()
                            .and_then(|s| s.as_ref().map(|s| s.survol.is_some()))
                            .unwrap_or(false)
                    });
                if cliquable && let Ok(c) = LoadCursorW(None, IDC_HAND) {
                    SetCursor(Some(c));
                    return LRESULT(1);
                }
            }
            WM_LBUTTONUP => {
                if lisere {
                    let _ = KillTimer(Some(hwnd), MINUTEUR_OUVERTURE);
                    deplier();
                    return LRESULT(0);
                }
                let (x, y) = coords(lp);
                let mut action: Option<Zone> = None;
                ETAT.with(|s| {
                    if let Ok(mut s) = s.try_borrow_mut()
                        && let Some(s) = s.as_mut()
                        && let Some(z) = zone_a(s, x, y)
                    {
                        if z == Zone::Epingle {
                            s.epingle = !s.epingle;
                        }
                        action = Some(z);
                    }
                });
                match action {
                    Some(Zone::Fermer) => {
                        masquer();
                        let _ = PostMessageW(
                            Some(resident),
                            WM_APP_ALERTE_FERMEE,
                            WPARAM(1),
                            LPARAM(0),
                        );
                    }
                    Some(Zone::Ligne(i)) => {
                        let _ =
                            PostMessageW(Some(resident), WM_APP_ALERTE_CLIC, WPARAM(i), LPARAM(0));
                    }
                    Some(Zone::Epingle) if lateral && !curseur_dedans(hwnd) => {
                        SetTimer(Some(hwnd), MINUTEUR_FERMETURE, DELAI_REPLI_MS, None);
                    }
                    _ => {}
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                return LRESULT(0);
            }
            WM_RBUTTONUP => {
                // Clic droit : fermeture rapide.
                masquer();
                let _ = PostMessageW(Some(resident), WM_APP_ALERTE_FERMEE, WPARAM(1), LPARAM(0));
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}
