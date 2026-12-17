//! Icône de la zone de notification, dessinée à la volée :
//! enveloppe bleu nuit filetée d'or, point de la couleur du dernier compte.

#[cfg(windows)]
use windows::Win32::Graphics::Gdi::*;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::charte::{self, Rgb};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pastille {
    Aucune,
    Couleur(Rgb),
    Erreur,
}

/// Échantillon de la forme au point (x, y) normalisé : couleur et opacité.
fn echantillon(x: f32, y: f32, pastille: Pastille) -> Option<(Rgb, f32)> {
    let mut res: Option<(Rgb, f32)> = None;
    let mut poser = |c: Rgb, a: f32| {
        res = Some(match res {
            None => (c, a),
            Some((c0, a0)) => {
                let a2 = a + a0 * (1.0 - a);
                let m = |i: usize| {
                    ((c[i] as f32 * a + c0[i] as f32 * a0 * (1.0 - a)) / a2.max(1e-6)) as u8
                };
                ([m(0), m(1), m(2)], a2)
            }
        })
    };
    // Corps de l'enveloppe (rectangle arrondi).
    let (x0, x1, y0, y1, r) = (0.06f32, 0.94f32, 0.20f32, 0.82f32, 0.10f32);
    let dans_rect = |x: f32, y: f32, marge: f32| {
        let (ax0, ax1, ay0, ay1, rr) = (
            x0 + marge,
            x1 - marge,
            y0 + marge,
            y1 - marge,
            (r - marge).max(0.0),
        );
        if x < ax0 || x > ax1 || y < ay0 || y > ay1 {
            return false;
        }
        let cx = x.clamp(ax0 + rr, ax1 - rr);
        let cy = y.clamp(ay0 + rr, ay1 - rr);
        (x - cx).powi(2) + (y - cy).powi(2) <= rr * rr
    };
    let ep = 0.075;
    if dans_rect(x, y, 0.0) {
        if dans_rect(x, y, ep) {
            poser(charte::NUIT_SURFACE, 1.0);
            // Rabat en V.
            let d = distance_segment(x, y, (x0 + 0.04, y0 + 0.05), (0.5, 0.55))
                .min(distance_segment(x, y, (0.5, 0.55), (x1 - 0.04, y0 + 0.05)));
            if d <= ep / 2.0 {
                poser(charte::OR, 1.0);
            }
        } else {
            poser(charte::OR, 1.0);
        }
    }
    // Pastille.
    let (cx, cy, rp) = (0.76f32, 0.74f32, 0.25f32);
    let dp = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
    match pastille {
        Pastille::Aucune => {}
        Pastille::Couleur(c) => {
            if dp <= rp {
                poser(if dp > rp - 0.07 { charte::OR_PALE } else { c }, 1.0);
            }
        }
        Pastille::Erreur => {
            if dp <= rp && dp > rp - 0.09 {
                poser(charte::ROUGE_ALERTE, 1.0);
            } else if dp <= rp - 0.09 {
                poser(charte::NUIT_FOND, 1.0);
            }
        }
    }
    res
}

fn distance_segment(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let t = (((px - a.0) * vx + (py - a.1) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
    ((px - a.0 - t * vx).powi(2) + (py - a.1 - t * vy).powi(2)).sqrt()
}

/// Pixels BGRA (alpha non pré-multiplié), lissés par sur-échantillonnage.
pub fn pixels(taille: usize, pastille: Pastille, attenue: bool) -> Vec<u8> {
    let mut px = vec![0u8; taille * taille * 4];
    const N: usize = 4;
    for y in 0..taille {
        for x in 0..taille {
            let (mut r, mut g, mut b, mut a) = (0f32, 0f32, 0f32, 0f32);
            for sy in 0..N {
                for sx in 0..N {
                    let fx = (x as f32 + (sx as f32 + 0.5) / N as f32) / taille as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) / N as f32) / taille as f32;
                    if let Some((c, al)) = echantillon(fx, fy, pastille) {
                        r += c[0] as f32 * al;
                        g += c[1] as f32 * al;
                        b += c[2] as f32 * al;
                        a += al;
                    }
                }
            }
            let i = (y * taille + x) * 4;
            if a > 0.0 {
                px[i] = (b / a) as u8;
                px[i + 1] = (g / a) as u8;
                px[i + 2] = (r / a) as u8;
                let mut alpha = a / (N * N) as f32;
                if attenue {
                    alpha *= 0.45;
                }
                px[i + 3] = (alpha * 255.0).round() as u8;
            }
        }
    }
    px
}

/// Crée une HICON (à détruire par DestroyIcon).
#[cfg(windows)]
pub fn creer(taille: i32, pastille: Pastille, attenue: bool) -> Option<HICON> {
    let t = taille.clamp(16, 256);
    let donnees = pixels(t as usize, pastille, attenue);
    // SAFETY : DIB 32 bits de t×t, copie des pixels dans le tampon alloué par le système.
    unsafe {
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = t;
        bmi.bmiHeader.biHeight = -t; // de haut en bas
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let couleur = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(couleur.into());
            return None;
        }
        std::ptr::copy_nonoverlapping(donnees.as_ptr(), bits as *mut u8, donnees.len());
        let masque_octets = vec![0u8; ((t as usize).div_ceil(16) * 2) * t as usize];
        let masque = CreateBitmap(t, t, 1, 1, Some(masque_octets.as_ptr() as *const _));
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: masque,
            hbmColor: couleur,
        };
        let icone = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(couleur.into());
        let _ = DeleteObject(masque.into());
        icone
    }
}
