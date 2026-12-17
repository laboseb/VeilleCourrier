//! Charte graphique : bleu nuit et or orangé.

pub type Rgb = [u8; 3];

pub const NUIT_FOND: Rgb = [0x0B, 0x16, 0x30];
pub const NUIT_SURFACE: Rgb = [0x13, 0x22, 0x4A];
pub const NUIT_SURVOL: Rgb = [0x1C, 0x2F, 0x5E];
pub const NUIT_BORD: Rgb = [0x2A, 0x3F, 0x73];
pub const OR: Rgb = [0xF2, 0xA9, 0x3B];
pub const OR_ORANGE: Rgb = [0xE8, 0x89, 0x2B];
pub const OR_PALE: Rgb = [0xF7, 0xD0, 0x8A];
pub const TEXTE_CLAIR: Rgb = [0xEE, 0xF1, 0xF7];
pub const TEXTE_DOUX: Rgb = [0xA9, 0xB4, 0xCC];
pub const ROUGE_ALERTE: Rgb = [0xF0, 0x6B, 0x5B];

pub const IVOIRE_FOND: Rgb = [0xFB, 0xF7, 0xEE];
pub const IVOIRE_SURVOL: Rgb = [0xF2, 0xEA, 0xD8];
pub const IVOIRE_BORD: Rgb = [0xC8, 0x91, 0x3A];
pub const NUIT_TEXTE: Rgb = [0x0B, 0x16, 0x30];
pub const NUIT_TEXTE_DOUX: Rgb = [0x4A, 0x57, 0x78];
pub const OR_FONCE: Rgb = [0xA8, 0x63, 0x12];

/// Couleurs d'une alerte selon le thème.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub fond: Rgb,
    pub survol: Rgb,
    pub bord: Rgb,
    pub filet: Rgb,
    pub compte: Rgb,
    pub texte: Rgb,
    pub doux: Rgb,
    pub erreur: Rgb,
}

pub const PALETTE_NUIT: Palette = Palette {
    fond: NUIT_FOND,
    survol: NUIT_SURVOL,
    bord: NUIT_BORD,
    filet: OR,
    compte: OR,
    texte: TEXTE_CLAIR,
    doux: TEXTE_DOUX,
    erreur: ROUGE_ALERTE,
};

pub const PALETTE_IVOIRE: Palette = Palette {
    fond: IVOIRE_FOND,
    survol: IVOIRE_SURVOL,
    bord: IVOIRE_BORD,
    filet: OR_ORANGE,
    compte: OR_FONCE,
    texte: NUIT_TEXTE,
    doux: NUIT_TEXTE_DOUX,
    erreur: [0xB4, 0x2B, 0x1E],
};

/// Texte lisible (blanc ou bleu nuit) sur une couleur donnée.
pub fn texte_sur(c: Rgb) -> Rgb {
    let l = 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]);
    if l > 0.40 {
        NUIT_FOND
    } else {
        [0xFF, 0xFF, 0xFF]
    }
}

fn lin(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Image ARGB (pré-multipliée) d'un disque lissé, avec anneau facultatif.
/// Renvoie `taille * taille` pixels au format BGRA (ordre mémoire Windows).
pub fn disque_bgra(taille: usize, plein: Rgb, anneau: Option<(Rgb, f32)>, creux: bool) -> Vec<u8> {
    let mut px = vec![0u8; taille * taille * 4];
    let r = taille as f32 / 2.0;
    let (c_anneau, ep_anneau) = anneau.unwrap_or((plein, 0.0));
    for y in 0..taille {
        for x in 0..taille {
            // Couverture approchée par sur-échantillonnage 4x4.
            let (mut cov_ext, mut cov_int) = (0.0f32, 0.0f32);
            for sy in 0..4 {
                for sx in 0..4 {
                    let dx = x as f32 + (sx as f32 + 0.5) / 4.0 - r;
                    let dy = y as f32 + (sy as f32 + 0.5) / 4.0 - r;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d <= r - 0.5 {
                        cov_ext += 1.0;
                        let limite = if creux {
                            r - 0.5 - (taille as f32 * 0.16).max(1.5)
                        } else {
                            r - 0.5 - ep_anneau
                        };
                        if d <= limite {
                            cov_int += 1.0;
                        }
                    }
                }
            }
            let (a_ext, a_int) = (cov_ext / 16.0, cov_int / 16.0);
            // Intérieur : couleur pleine (ou transparent si creux) ; bord : anneau.
            let (couleur_int, alpha_int) = if creux { (plein, 0.0) } else { (plein, a_int) };
            let alpha_bord = (a_ext - a_int).max(0.0);
            let c_bord = if creux { plein } else { c_anneau };
            let a = (alpha_int + alpha_bord).min(1.0);
            let i = (y * taille + x) * 4;
            for k in 0..3 {
                let v = couleur_int[k] as f32 * alpha_int + c_bord[k] as f32 * alpha_bord;
                px[i + (2 - k)] = v.min(255.0) as u8; // BGR pré-multiplié
            }
            px[i + 3] = (a * 255.0).round() as u8;
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contraste() {
        assert_eq!(texte_sur([0xF2, 0xA9, 0x3B]), NUIT_FOND);
        assert_eq!(texte_sur([0x18, 0x5F, 0xA5]), [0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn disque() {
        let p = disque_bgra(16, [255, 0, 0], None, false);
        assert_eq!(p.len(), 16 * 16 * 4);
        assert_eq!(p[3], 0); // coin transparent
        let c = (8 * 16 + 8) * 4;
        assert_eq!(p[c + 3], 255);
        assert_eq!(p[c + 2], 255);
        let creux = disque_bgra(16, [255, 0, 0], None, true);
        assert_eq!(creux[c + 3], 0);
    }
}
