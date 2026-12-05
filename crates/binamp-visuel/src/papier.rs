//! Génération procédurale d'une texture papier coton/vergé réaliste sans couture (tuilable 512×512)
//! pour le thème Papier : nuages de pâte multi-octaves, grain pressé à froid sous lumière rasante,
//! fines vergures horizontales, micro-fibres organiques et léger vignettage théâtral.

use crate::dessin::{rect, Zone};
use crate::theme::ModeTheme;
use toile::{Couleur, Image, Lecture, Texture, Vignette};

/// Taille (en pixels) de la tuile papier générée en mémoire puis envoyée une seule fois au GPU.
pub const TAILLE_TUILE_PAPIER: u32 = 512;

/// Hachage déterministe rapide sur grille périodique (`periode` puissance de 2).
#[inline]
fn hash_grille(ix: i32, iy: i32, periode: i32, graine: u32) -> f32 {
    let x = ix.rem_euclid(periode) as u32;
    let y = iy.rem_euclid(periode) as u32;
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(graine.wrapping_mul(1_442_695_041));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Bruit de valeur 2D périodique (interpolation cubique lisse, sans couture aux bords).
#[inline]
fn bruit_periodique(u: f32, v: f32, periode: i32, graine: u32) -> f32 {
    let fx = u * periode as f32;
    let fy = v * periode as f32;
    let ix = fx.floor() as i32;
    let iy = fy.floor() as i32;
    let tx = fx - ix as f32;
    let ty = fy - iy as f32;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);

    let a = hash_grille(ix, iy, periode, graine);
    let b = hash_grille(ix + 1, iy, periode, graine);
    let c = hash_grille(ix, iy + 1, periode, graine);
    let d = hash_grille(ix + 1, iy + 1, periode, graine);

    let ab = a + (b - a) * sx;
    let cd = c + (d - c) * sx;
    ab + (cd - ab) * sy
}

/// Petit générateur LCG déterministe pour placer les fibres organiques et mouchetures.
struct RngPapier(u64);

impl RngPapier {
    fn nouveau(graine: u64) -> Self {
        Self(graine ^ 0x9E37_79B9_7F4A_7C15)
    }

    #[inline]
    fn suivant_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 32) as u32
    }

    #[inline]
    fn f32(&mut self) -> f32 {
        (self.suivant_u32() & 0x00FF_FFFF) as f32 / 16_777_215.0
    }
}

/// Génère une tuile RGBA8 512×512 sans couture reproduisant un papier coton/vergé pressé à froid
/// (mode clair) ou un papier cartonné ardoise Canson à grain fin (mode sombre).
///
/// `grain` varie de `0.0` (quasi lisse) à `1.0` (texture prononcée très tactile).
pub fn generer_tuile_papier(base: Couleur, mode: ModeTheme, grain: f32) -> (u32, u32, Vec<u8>) {
    let n = TAILLE_TUILE_PAPIER as usize;
    let g = grain.clamp(0.0, 1.0);
    let [br, bg, bb, _] = base.0;
    let br_f = br as f32;
    let bg_f = bg as f32;
    let bb_f = bb as f32;

    // 1. Carte de hauteur du grain papier (pour relief directionnel réaliste sous lumière rasante)
    let mut hauteur = vec![0.0_f32; n * n];
    let inv_n = 1.0 / n as f32;
    for y in 0..n {
        let v = y as f32 * inv_n;
        // Subtiles vergures horizontales de papier d'édition (environ 64 lignes sur 512 px = 8 px d'écart)
        let vergure = (v * std::f32::consts::TAU * 64.0).sin() * 0.5
            + (v * std::f32::consts::TAU * 128.0).sin() * 0.15;
        let ligne_idx = y * n;
        for x in 0..n {
            let u = x as f32 * inv_n;
            // Nuages de densité de pâte (basses fréquences)
            let n4 = bruit_periodique(u, v, 4, 11) - 0.5;
            let n8 = bruit_periodique(u, v, 8, 23) - 0.5;
            let n16 = bruit_periodique(u, v, 16, 47) - 0.5;
            // Grain pressé à froid (moyennes fréquences)
            let n64 = bruit_periodique(u, v, 64, 97) - 0.5;
            let n128 = bruit_periodique(u, v, 128, 191) - 0.5;
            // Micro-grain haute fréquence
            let h_fin = hash_grille(x as i32, y as i32, n as i32, 313) - 0.5;

            hauteur[ligne_idx + x] =
                n4 * 0.30 + n8 * 0.24 + n16 * 0.16 + n64 * 0.28 + n128 * 0.22 + h_fin * 0.14
                    + vergure * 0.045;
        }
    }

    // 2. Conversion en RGBA avec relief directionnel (lumière douce venant d'en haut à gauche)
    let mut rgba = vec![0_u8; n * n * 4];
    let amp_clair = if mode == ModeTheme::Clair { 26.0 } else { 19.0 };
    let amp_relief = if mode == ModeTheme::Clair { 18.0 } else { 14.0 };

    for y in 0..n {
        let y_prev = (y + n - 1) % n;
        let y_next = (y + 1) % n;
        let row = y * n;
        for x in 0..n {
            let x_prev = (x + n - 1) % n;
            let x_next = (x + 1) % n;
            let h_c = hauteur[row + x];
            let dhx = hauteur[row + x_next] - hauteur[row + x_prev];
            let dhy = hauteur[y_next * n + x] - hauteur[y_prev * n + x];
            // Éclairage rasant venant du coin haut-gauche (-0.7, -0.7)
            let relief = (-dhx * 0.65 - dhy * 0.75) * amp_relief * g;
            let delta = h_c * amp_clair * g + relief;

            // Légère chaleur organique : les creux du papier coton tirent subtilement vers l'ocre chaud
            let chaleur = if mode == ModeTheme::Clair {
                (-h_c).max(0.0) * 5.0 * g
            } else {
                h_c.max(0.0) * 3.0 * g
            };

            let r = (br_f + delta + chaleur * 0.45).clamp(0.0, 255.0).round() as u8;
            let gr = (bg_f + delta - chaleur * 0.10).clamp(0.0, 255.0).round() as u8;
            let b = (bb_f + delta - chaleur * 0.75).clamp(0.0, 255.0).round() as u8;

            let idx = (row + x) * 4;
            rgba[idx] = r;
            rgba[idx + 1] = gr;
            rgba[idx + 2] = b;
            rgba[idx + 3] = 255;
        }
    }

    // 3. Fibres organiques de lin / coton et minuscules mouchetures de pâte (sans couture toroïdale)
    if g > 0.04 {
        let mut rng = RngPapier::nouveau(0xB1A0_2026_u64);
        let nb_fibres = (520.0 * g) as usize;
        for _ in 0..nb_fibres {
            let mut fx = rng.f32() * n as f32;
            let mut fy = rng.f32() * n as f32;
            let mut angle = rng.f32() * std::f32::consts::TAU;
            let courbure = (rng.f32() - 0.5) * 0.18;
            let longueur = (4.0 + rng.f32() * 11.0) as usize;
            let sombre = rng.f32() < 0.72;
            let intensite = (0.04 + rng.f32() * 0.075) * g;

            let (tr, tg, tb) = match (mode, sombre) {
                (ModeTheme::Clair, true) => (148.0_f32, 126.0, 96.0),
                (ModeTheme::Clair, false) => (255.0, 253.0, 246.0),
                (ModeTheme::Sombre, true) => (22.0, 24.0, 29.0),
                (ModeTheme::Sombre, false) => (96.0, 98.0, 106.0),
            };

            for step in 0..longueur {
                let env = (1.0 - (step as f32 / longueur as f32 - 0.5).abs() * 1.8).clamp(0.2, 1.0);
                let a = intensite * env;
                let px = (fx.floor() as i32).rem_euclid(n as i32) as usize;
                let py = (fy.floor() as i32).rem_euclid(n as i32) as usize;
                let idx = (py * n + px) * 4;
                rgba[idx] = (rgba[idx] as f32 * (1.0 - a) + tr * a).clamp(0.0, 255.0) as u8;
                rgba[idx + 1] =
                    (rgba[idx + 1] as f32 * (1.0 - a) + tg * a).clamp(0.0, 255.0) as u8;
                rgba[idx + 2] =
                    (rgba[idx + 2] as f32 * (1.0 - a) + tb * a).clamp(0.0, 255.0) as u8;

                fx += angle.cos() * 0.9;
                fy += angle.sin() * 0.9;
                angle += courbure;
            }
        }

        // Quelques fines mouchetures minérales/végétales naturelles (papier recyclé / artisanal)
        let nb_mouchetures = (220.0 * g) as usize;
        for _ in 0..nb_mouchetures {
            let px = (rng.suivant_u32() as usize) % n;
            let py = (rng.suivant_u32() as usize) % n;
            let a = (0.06 + rng.f32() * 0.12) * g;
            let (tr, tg, tb) = if mode == ModeTheme::Clair {
                (118.0_f32, 98.0, 74.0)
            } else {
                (18.0, 20.0, 25.0)
            };
            let idx = (py * n + px) * 4;
            rgba[idx] = (rgba[idx] as f32 * (1.0 - a) + tr * a).clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = (rgba[idx + 1] as f32 * (1.0 - a) + tg * a).clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = (rgba[idx + 2] as f32 * (1.0 - a) + tb * a).clamp(0.0, 255.0) as u8;
        }
    }

    (TAILLE_TUILE_PAPIER, TAILLE_TUILE_PAPIER, rgba)
}

/// Peint le fond texturé papier tuilé à l'échelle 1:1 (sans étirement ni couture) sur `zone`,
/// avec une teinte/alpha optionnelle (1.0 en fond principal, ou voile léger sur les cartes) et
/// un subtil vignettage théâtral sur les bords.
#[allow(clippy::too_many_arguments)]
pub fn peindre_fond_papier(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    tex: Texture,
    mode: ModeTheme,
    grain: f32,
    alpha: u8,
    avec_vignettage: bool,
) {
    if zone.l <= 1.0 || zone.h <= 1.0 || alpha == 0 {
        return;
    }
    let pas = TAILLE_TUILE_PAPIER as f32;
    let teinte = Couleur([255, 255, 255, alpha]);

    let mut y = zone.y;
    let y_fin = zone.bas();
    let x_fin = zone.droite();
    while y < y_fin {
        let th = (y_fin - y).min(pas);
        let uv_h = th / pas;
        let mut x = zone.x;
        while x < x_fin {
            let tw = (x_fin - x).min(pas);
            let uv_w = tw / pas;
            img.vignette(
                tex,
                Vignette {
                    rect: [x, y, tw, th],
                    uv: [0.0, 0.0, uv_w, uv_h],
                    teinte,
                    repere: rep,
                    lecture: Lecture::Image as u32,
                },
            );
            x += pas;
        }
        y += pas;
    }

    // Subtil vignettage théâtral de feuille éclairée (bords doucement ombrés)
    if avec_vignettage && grain > 0.05 {
        let c_bord = if mode == ModeTheme::Clair {
            Couleur([112, 92, 66, 255])
        } else {
            Couleur([8, 10, 14, 255])
        };
        let ep_max = (zone.l.min(zone.h) * 0.055).clamp(14.0, 44.0);
        let tranches = 4usize;
        for i in 0..tranches {
            let t = 1.0 - i as f32 / tranches as f32;
            let ep = ep_max * (i as f32 + 1.0) / tranches as f32;
            let a = (t * t * 14.0 * grain.clamp(0.0, 1.0)).round() as u8;
            if a == 0 {
                continue;
            }
            let c = Couleur([c_bord.0[0], c_bord.0[1], c_bord.0[2], a]);
            rect(img, rep, Zone::new(zone.x, zone.y, zone.l, ep), c);
            rect(img, rep, Zone::new(zone.x, zone.bas() - ep, zone.l, ep), c);
            rect(img, rep, Zone::new(zone.x, zone.y, ep, zone.h), c);
            rect(img, rep, Zone::new(zone.droite() - ep, zone.y, ep, zone.h), c);
        }
    }
}
