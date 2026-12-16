//! Univers graphique **Golden Hi-Fi** : façade matérielle en or champagne cannelé & brossé
//! (mode Sombre) et châssis chrome poli aux filets d'or (mode Clair), inspiré du matériel
//! audiophile de luxe :
//! - banque de textures PBR procédurales (aile cannelée verticale, plaque champagne/chrome brossée,
//!   bloc noir anodisé brossé, grand potentiomètre radial à anneau de 24 segments lumineux,
//!   petits knobs moletés dorés, capuchons de faders 3D dorés, glissière moletée dorée, verre écran) ;
//! - écran spectral micro-LED chaud (rouge-corail → ambre → or → vert-menthe/cyan) à crêtes flottantes ;
//! - façade de transport complète, égaliseur à faders dorés sur fentes graduées, cadre playlist
//!   en verre fumé et variante légère dédiée.

use crate::deco::TypeDecoration;
use crate::dessin::{
    cadre, cadre_arrondi, ligne, rect, rect_arrondi, texte as dessin_texte,
    texte_centre as dessin_texte_centre, texte_droite as dessin_texte_droite, tronquer, Zone,
};
use crate::disque::{peindre_disque_complet, EtatDisque};
use crate::effets::{valeur_norm_effet, CurseurEffetActif, GeometrieEffets};
use crate::eq::GeometrieEq;
use crate::hifi_pbr::{peindre_sprite_teinte, SourceJaquette};
use crate::theme::{melanger, BudgetGraphique, ModeTheme, ThemeBinamp};
use crate::tonalite::GeometrieTonalite;
use crate::transport::{DonneesTransport, GeometrieLegere, GeometrieTransport};
use crate::visu::ModeFormeOnde;
use binamp_audio::{
    courbe_compresseur, courbe_reponse_eq, EtatLecture, FormeOndePiste, ModeBandesEq,
    PresetCompresseur, ReglageCompresseur, ReglageEffets, ReglageEq, TrameAnalyse, NB_BANDES,
    NB_POINTS_OSCILLO, NOTES_FR, NOTES_INTL,
};
use binamp_biblio::{formater_duree, ModeRepetition};
use glam::Mat4;
use std::f32::consts::{PI, TAU};
use toile::{Couleur, Disque, FormatTexture, Image, Melange, Texture, Toile};

// =================================================================================================
// 1. BANQUE DE TEXTURES PBR PROCÉDURALES GOLDEN HI-FI
// =================================================================================================

/// Textures et sprites PBR photoréalistes du thème **Golden Hi-Fi**.
#[derive(Clone, Copy, Debug)]
pub struct JeuSpritesGoldenHifi {
    pub mode: ModeTheme,
    pub a_jaquette: bool,
    /// Aile gauche en métal cannelé vertical (or champagne en Sombre, chrome doré en Clair).
    pub aile_cannelee: Texture,
    /// Plaque satinée brossée horizontalement (or champagne en Sombre, chrome bleuté en Clair).
    pub plaque_champagne: Texture,
    /// Bloc encastré noir anodisé brossé verticalement (module droit du corps Or Champagne).
    pub bloc_noir_brosse: Texture,
    /// Grand potentiomètre rotatif doré à anisotropie radiale.
    pub gros_knob_or: Texture,
    /// Petit potentiomètre moleté doré (28 dents radiales).
    pub petit_knob_molete: Texture,
    /// Capuchon de fader 3D doré profilé à rainure centrale sombre.
    pub capuchon_fader_or: Texture,
    /// Curseur cylindrique horizontal moleté doré (barre `TRACK POSITION`).
    pub glissiere_moletee_or: Texture,
    /// Voile de verre d'écran CRT/OLED noir profond avec micro-grille LED et reflet subtil.
    pub verre_ecran: Texture,
}

#[inline]
fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
fn bruit_01(x: u32, y: u32, graine: u32) -> f32 {
    let h = hash_u32(x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ graine);
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}

#[inline]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn to_u8(v: f32) -> u8 {
    (v * 255.0).clamp(0.0, 255.0).round() as u8
}

#[inline]
fn poser_px(buf: &mut [u8], w: usize, x: usize, y: usize, r: f32, g: f32, b: f32, a: f32) {
    let i = (y * w + x) * 4;
    buf[i] = to_u8(r);
    buf[i + 1] = to_u8(g);
    buf[i + 2] = to_u8(b);
    buf[i + 3] = to_u8(a);
}

#[inline]
fn echantillonner_jaquette(src: SourceJaquette<'_>, u: f32, v: f32) -> [f32; 3] {
    let l = src.largeur.max(1) as usize;
    let h = src.hauteur.max(1) as usize;
    if src.rgba.len() < l * h * 4 {
        return [0.76, 0.66, 0.48];
    }
    let fx = (u.clamp(0.0, 1.0) * (l.saturating_sub(1)) as f32).clamp(0.0, (l - 1) as f32);
    let fy = (v.clamp(0.0, 1.0) * (h.saturating_sub(1)) as f32).clamp(0.0, (h - 1) as f32);
    let x0 = fx.floor() as usize;
    let y0 = fy.floor() as usize;
    let x1 = (x0 + 1).min(l - 1);
    let y1 = (y0 + 1).min(h - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let lire = |x: usize, y: usize| -> [f32; 3] {
        let i = (y * l + x) * 4;
        [
            src.rgba[i] as f32 / 255.0,
            src.rgba[i + 1] as f32 / 255.0,
            src.rgba[i + 2] as f32 / 255.0,
        ]
    };
    let c00 = lire(x0, y0);
    let c10 = lire(x1, y0);
    let c01 = lire(x0, y1);
    let c11 = lire(x1, y1);
    let mut out = [0.0_f32; 3];
    for k in 0..3 {
        let top = c00[k] + (c10[k] - c00[k]) * tx;
        let bot = c01[k] + (c11[k] - c01[k]) * tx;
        out[k] = top + (bot - top) * ty;
    }
    out
}

/// Génère l'aile gauche en métal cannelé vertical (28 cannelures prismatiques arrondies).
fn pixels_aile_cannelee(clair: bool, jaquette: Option<SourceJaquette<'_>>) -> Vec<u8> {
    let w = 256usize;
    let h = 256usize;
    let mut buf = vec![0u8; w * h * 4];
    let nb_cannelures = 26.0_f32;
    // Or champagne chaud (Sombre) ou chrome argent-azur doré (Clair)
    let base = if clair {
        [0.74_f32, 0.80, 0.88]
    } else {
        [0.78_f32, 0.69, 0.53]
    };
    let creux = if clair {
        [0.34_f32, 0.42, 0.54]
    } else {
        [0.36_f32, 0.29, 0.19]
    };
    let spec_col = if clair {
        [0.99_f32, 0.96, 0.90]
    } else {
        [1.0_f32, 0.95, 0.82]
    };

    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        // Lumière studio chaude venant du haut (légère retombée en bas)
        let lum_v = 1.07 - 0.18 * v + (0.08 * (-((v - 0.14) * 5.2).powi(2)).exp());
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let phase = (u * nb_cannelures).fract();
            let ang = phase * TAU;
            // Normale horizontale d'une cannelure cylindrique concave/convexe
            let nx = -ang.sin();
            let nz = (1.0 - nx * nx * 0.65).max(0.15).sqrt();
            // Profil de hauteur : arête vive à 0.5, creux net à 0.0 / 1.0
            let hauteur = 0.5 - 0.5 * ang.cos();
            let ao = lerp(0.54, 1.04, hauteur.powf(0.65));

            // Éclairage rasant venant de gauche-haut (lx = -0.62, lz = 0.78)
            let ndotl = (-0.62 * nx + 0.78 * nz).clamp(0.0, 1.0);
            let spec = (0.35 * nx + 0.93 * nz).clamp(0.0, 1.0).powf(18.0) * 0.48 * hauteur;
            let spec2 = (-0.75 * nx + 0.66 * nz).clamp(0.0, 1.0).powf(10.0) * 0.22;

            // Micro-brossage vertical fin le long de chaque cannelure
            let strie = (bruit_01(x as u32, (y / 4) as u32, 0x91A1) - 0.5) * 0.045;
            // Léger vignettage sur les bords gauche/droit de l'aile
            let bord = smoothstep(0.0, 0.05, u) * smoothstep(0.0, 0.04, 1.0 - u);
            let mult_bord = lerp(0.76, 1.0, bord);

            let mut col = [
                lerp(creux[0], base[0], hauteur * 0.65 + ndotl * 0.35) * ao * lum_v * mult_bord
                    + spec_col[0] * (spec + spec2)
                    + strie,
                lerp(creux[1], base[1], hauteur * 0.65 + ndotl * 0.35) * ao * lum_v * mult_bord
                    + spec_col[1] * (spec + spec2)
                    + strie,
                lerp(creux[2], base[2], hauteur * 0.65 + ndotl * 0.35) * ao * lum_v * mult_bord
                    + spec_col[2] * (spec + spec2)
                    + strie,
            ];

            if let Some(jq) = jaquette {
                let s = echantillonner_jaquette(jq, (u * 0.34 + nx * 0.012).clamp(0.0, 1.0), v);
                for k in 0..3 {
                    col[k] = lerp(col[k], s[k] * ao * lum_v + spec_col[k] * spec * 0.65, 0.52);
                }
            }

            poser_px(&mut buf, w, x, y, col[0], col[1], col[2], 1.0);
        }
    }
    buf
}

/// Génère la plaque principale en or champagne brossé horizontal (Sombre) ou chrome bleuté poli (Clair).
fn pixels_plaque_champagne(clair: bool, jaquette: Option<SourceJaquette<'_>>) -> Vec<u8> {
    let w = 512usize;
    let h = 256usize;
    let mut buf = vec![0u8; w * h * 4];
    let base = if clair {
        [0.76_f32, 0.83, 0.92]
    } else {
        [0.80_f32, 0.72, 0.57]
    };

    let mut profil_y = vec![0.0_f32; h];
    for y in 0..h {
        let b1 = bruit_01(0, y as u32, 0x3301) - 0.5;
        let b2 = bruit_01(1, (y / 2) as u32, 0x3302) - 0.5;
        profil_y[y] = (b1 * 0.65 + b2 * 0.35) * 0.042;
    }

    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let py = profil_y[y];
        // Reflet studio métallique anisotrope (large bande satinée en haut + douce réflexion en bas)
        let reflet_studio = if clair {
            // Reflet chrome ciel-azur / or en bande horizontale façon lloyd_1
            let b_haut = (-((v - 0.16) * 4.2).powi(2)).exp() * 0.22;
            let b_mid = (-((v - 0.54) * 5.0).powi(2)).exp() * 0.12;
            let b_bas = (-((v - 0.88) * 6.0).powi(2)).exp() * 0.14;
            0.84 + b_haut + b_mid + b_bas - 0.10 * v
        } else {
            // Or champagne doux satiné avec brillance en haut-droite et base chaude
            let b_haut = (-((v - 0.12) * 3.8).powi(2)).exp() * 0.18;
            let b_mid = (-((v - 0.62) * 4.0).powi(2)).exp() * 0.08;
            0.88 + b_haut + b_mid - 0.13 * v
        };

        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            // Gradient latéral subtil (lumière studio plus douce à gauche, reflet satiné à droite)
            let grad_x = if clair {
                0.95 + 0.10 * (u * PI).sin() - 0.04 * (u - 0.5).abs()
            } else {
                0.93 + 0.14 * (-((u - 0.72) * 2.1).powi(2)).exp()
            };
            let strie = (bruit_01((x / 10) as u32, y as u32, 0x4401) - 0.5) * 0.022;
            let grain = (bruit_01(x as u32, y as u32, 0x4402) - 0.5) * 0.012;
            let mod_lum = reflet_studio * grad_x + py + strie + grain;

            let mut col = if clair {
                // Subtil dégradé chrome-bleuté + éclat chaud doré en haut/bas
                let chaleur = (-((v - 0.05) * 9.0).powi(2)).exp() * 0.10
                    + (-((v - 0.95) * 9.0).powi(2)).exp() * 0.08;
                [
                    base[0] * mod_lum + chaleur * 0.95,
                    base[1] * mod_lum + chaleur * 0.78,
                    base[2] * mod_lum + chaleur * 0.42,
                ]
            } else {
                [
                    base[0] * mod_lum,
                    base[1] * mod_lum * 0.995,
                    base[2] * mod_lum * 0.985,
                ]
            };

            if let Some(jq) = jaquette {
                let s = echantillonner_jaquette(jq, 0.30 + u * 0.70, v);
                for k in 0..3 {
                    col[k] = lerp(col[k], s[k] * (0.72 + 0.28 * reflet_studio) + py + strie, 0.50);
                }
            }

            poser_px(&mut buf, w, x, y, col[0], col[1], col[2], 1.0);
        }
    }
    buf
}

/// Génère la plaque encastrée noir anodisé brossé verticalement (module droit de `lloyd_2`).
fn pixels_bloc_noir_brosse() -> Vec<u8> {
    let w = 256usize;
    let h = 256usize;
    let mut buf = vec![0u8; w * h * 4];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let lum_v = 0.85 + 0.25 * (-((v - 0.22) * 2.4).powi(2)).exp();
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let strie = (bruit_01(x as u32, (y / 8) as u32, 0x5511) - 0.5) * 0.028;
            let micro = (bruit_01(x as u32, y as u32, 0x5512) - 0.5) * 0.010;
            let bord = smoothstep(0.0, 0.04, u)
                * smoothstep(0.0, 0.04, 1.0 - u)
                * smoothstep(0.0, 0.04, v)
                * smoothstep(0.0, 0.04, 1.0 - v);
            let m = lerp(0.45, 1.0, bord) * lum_v;
            let r = (0.088 * m + strie + micro).clamp(0.0, 1.0);
            let g = (0.090 * m + strie + micro).clamp(0.0, 1.0);
            let b = (0.096 * m + strie + micro).clamp(0.0, 1.0);
            poser_px(&mut buf, w, x, y, r, g, b, 1.0);
        }
    }
    buf
}

/// Génère le grand potentiomètre rotatif doré champagne PBR à anisotropie radiale.
fn pixels_gros_knob_or(clair: bool) -> Vec<u8> {
    let n = 256usize;
    let mut buf = vec![0u8; n * n * 4];
    let c = (n as f32 - 1.0) * 0.5;
    let r_ext = c * 0.84;
    let r_face = r_ext * 0.84;
    let base = if clair {
        [0.84_f32, 0.78, 0.64]
    } else {
        [0.83_f32, 0.74, 0.56]
    };

    for y in 0..n {
        for x in 0..n {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let r = dx.hypot(dy);
            let ang = dy.atan2(dx);

            // Ombre portée douce vers bas-droite
            let sdx = dx - r_ext * 0.08;
            let sdy = dy - r_ext * 0.11;
            let sr = sdx.hypot(sdy);
            let ombre = (1.0 - smoothstep(r_ext * 0.82, r_ext * 1.18, sr)) * 0.55;

            if r > r_ext + 1.5 {
                poser_px(&mut buf, n, x, y, 0.06, 0.04, 0.02, ombre);
                continue;
            }

            let alpha_disque = 1.0 - smoothstep(r_ext - 1.2, r_ext + 0.8, r);
            let rn = (r / r_ext).clamp(0.0, 1.0);

            let (cr, cg, cb) = if r <= r_face {
                // Face supérieure : brossage circulaire concentrique + croix spéculaire anisotrope
                let aniso = (2.0 * (ang - 0.58)).cos();
                let croix = 0.5 + 0.5 * aniso;
                let brillance = 0.72 + 0.42 * croix.powf(1.6) + 0.16 * (1.0 - rn) * 0.4;
                // Micro-sillons circulaires de tournage CNC
                let sillon = ((r * 1.8).sin() * 0.5 + 0.5) * 0.055
                    + (bruit_01((r * 2.0) as u32, ((ang + PI) * 8.0) as u32, 0x6601) - 0.5) * 0.03;
                // Légère concavité/lumière haut-gauche
                let lum_dir = (-dx * 0.55 - dy * 0.68) / r_face.max(1.0) * 0.10;
                let k = (brillance + sillon + lum_dir).clamp(0.32, 1.32);
                (base[0] * k, base[1] * k, base[2] * k)
            } else {
                // Chanfrein périphérique biseauté brillant (or poli en haut-gauche, bronze en bas-droite)
                let t_chanf = ((r - r_face) / (r_ext - r_face).max(1.0)).clamp(0.0, 1.0);
                let dir = (-ang.cos() * 0.65 - ang.sin() * 0.76).clamp(-1.0, 1.0);
                let moletage = (ang * 72.0).sin() * 0.045 * smoothstep(0.35, 0.85, t_chanf);
                let spec_arete = (-((t_chanf - 0.16) * 7.5).powi(2)).exp() * (0.28 + 0.25 * dir.max(0.0));
                let omb_bord = smoothstep(0.70, 1.0, t_chanf) * 0.36;
                let k = (0.76 + 0.32 * dir + spec_arete + moletage - omb_bord).clamp(0.18, 1.38);
                (base[0] * k, base[1] * k, base[2] * k)
            };

            let a_fin = (alpha_disque + ombre * (1.0 - alpha_disque)).clamp(0.0, 1.0);
            let mel = if a_fin > 0.001 { alpha_disque / a_fin } else { 0.0 };
            poser_px(
                &mut buf,
                n,
                x,
                y,
                lerp(0.06, cr, mel),
                lerp(0.04, cg, mel),
                lerp(0.02, cb, mel),
                a_fin,
            );
        }
    }
    buf
}

/// Génère un petit potentiomètre moleté doré (28 dents radiales usinées, pour Balance / Vitesse).
fn pixels_petit_knob_molete() -> Vec<u8> {
    let n = 96usize;
    let mut buf = vec![0u8; n * n * 4];
    let c = (n as f32 - 1.0) * 0.5;
    let r_ext = c * 0.84;
    let r_face = r_ext * 0.72;
    let base = [0.85_f32, 0.75, 0.56];

    for y in 0..n {
        for x in 0..n {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let r = dx.hypot(dy);
            let ang = dy.atan2(dx);
            let dent = (ang * 28.0).sin() * 1.4;
            let r_bord = r_ext + dent;
            let ombre = (1.0 - smoothstep(r_ext * 0.78, r_ext * 1.20, (dx - 2.0).hypot(dy - 3.0))) * 0.62;

            if r > r_bord + 1.4 {
                poser_px(&mut buf, n, x, y, 0.02, 0.02, 0.02, ombre);
                continue;
            }
            let a_disque = 1.0 - smoothstep(r_bord - 1.1, r_bord + 0.7, r);
            let dir = (-ang.cos() * 0.55 - ang.sin() * 0.82).clamp(-1.0, 1.0);
            let k = if r <= r_face {
                let aniso = 0.5 + 0.5 * (2.0 * (ang - 0.55)).cos();
                let sillon = ((r * 2.2).sin() * 0.5 + 0.5) * 0.06;
                (0.68 + 0.44 * aniso + sillon + dir * 0.08).clamp(0.28, 1.32)
            } else {
                let crans = 0.5 + 0.5 * (ang * 28.0).cos();
                (0.42 + 0.52 * crans + 0.28 * dir).clamp(0.16, 1.30)
            };
            let a_fin = (a_disque + ombre * (1.0 - a_disque)).clamp(0.0, 1.0);
            let m = if a_fin > 0.001 { a_disque / a_fin } else { 0.0 };
            poser_px(
                &mut buf,
                n,
                x,
                y,
                lerp(0.02, base[0] * k, m),
                lerp(0.02, base[1] * k, m),
                lerp(0.02, base[2] * k, m),
                a_fin,
            );
        }
    }
    buf
}

/// Génère le capuchon de fader 3D doré profilé concave avec rainure centrale sombre.
fn pixels_capuchon_fader_or() -> Vec<u8> {
    let w = 64usize;
    let h = 48usize;
    let mut buf = vec![0u8; w * h * 4];
    let base = [0.88_f32, 0.76, 0.52];

    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            // Marge pour ombre portée douce
            let in_x = u >= 0.09 && u <= 0.91;
            let in_y = v >= 0.08 && v <= 0.84;
            if !in_x || !in_y {
                let dx = if u < 0.09 {
                    0.09 - u
                } else if u > 0.91 {
                    u - 0.91
                } else {
                    0.0
                };
                let dy = if v < 0.14 {
                    0.14 - v
                } else if v > 0.92 {
                    v - 0.92
                } else {
                    0.0
                };
                let dist = dx.hypot(dy * 0.85);
                let omb = (1.0 - smoothstep(0.0, 0.14, dist)) * 0.52;
                poser_px(&mut buf, w, x, y, 0.04, 0.03, 0.01, omb);
                continue;
            }
            let lu = ((u - 0.09) / 0.82).clamp(0.0, 1.0);
            let lv = ((v - 0.08) / 0.76).clamp(0.0, 1.0);

            // Profil vertical double biseau : brillant en haut, creux doux au centre, reflet bas
            let mut lum = if lv < 0.18 {
                lerp(1.30, 0.98, lv / 0.18)
            } else if lv < 0.44 {
                lerp(0.98, 0.70, (lv - 0.18) / 0.26)
            } else if lv < 0.56 {
                // Rainure centrale noire gravée nette
                0.14
            } else if lv < 0.82 {
                lerp(1.16, 0.82, (lv - 0.56) / 0.26)
            } else {
                lerp(0.82, 0.44, (lv - 0.82) / 0.18)
            };

            // Chanfreins latéraux brillants
            if lu < 0.10 {
                lum *= lerp(0.68, 1.15, lu / 0.10);
            } else if lu > 0.90 {
                lum *= lerp(1.0, 0.55, (lu - 0.90) / 0.10);
            }
            let strie = (bruit_01((x / 2) as u32, y as u32, 0x7711) - 0.5) * 0.03;
            let k = (lum + strie).clamp(0.08, 1.38);
            poser_px(&mut buf, w, x, y, base[0] * k, base[1] * k, base[2] * k, 1.0);
        }
    }
    buf
}

/// Génère la glissière cylindrique horizontale moletée dorée (barre `TRACK POSITION` de `lloyd_1`).
fn pixels_glissiere_moletee_or() -> Vec<u8> {
    let w = 128usize;
    let h = 28usize;
    let mut buf = vec![0u8; w * h * 4];
    let base = [0.90_f32, 0.75, 0.46];

    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let cy = (v - 0.5) * 2.0;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            // Capsule arrondie
            let r_cap = 0.09_f32;
            let dx = if u < r_cap {
                (r_cap - u) / r_cap
            } else if u > 1.0 - r_cap {
                (u - (1.0 - r_cap)) / r_cap
            } else {
                0.0
            };
            let dist = (dx * dx + cy * cy).sqrt();
            if dist > 1.02 {
                poser_px(&mut buf, w, x, y, 0.0, 0.0, 0.0, 0.0);
                continue;
            }
            let alpha = 1.0 - smoothstep(0.86, 1.02, dist);
            // Profil cylindrique vertical : reflet spéculaire vif à cy = -0.35
            let spec = (-((cy + 0.34) * 2.8).powi(2)).exp() * 0.52;
            let diff = (1.0 - cy * cy * 0.65).max(0.22);
            // Moletage fin en stries verticales sur la partie centrale
            let dans_moletage = u > 0.08 && u < 0.92;
            let molet = if dans_moletage {
                0.76 + 0.24 * (u * 56.0 * TAU).sin()
            } else {
                1.05
            };
            let k = ((diff * 0.88 + spec) * molet).clamp(0.18, 1.40);
            poser_px(&mut buf, w, x, y, base[0] * k, base[1] * k, base[2] * k, alpha);
        }
    }
    buf
}

/// Génère le voile vitreux d'écran CRT/OLED (vignettage doux, reflet diagonal, micro-grille LED).
fn pixels_verre_ecran() -> Vec<u8> {
    let w = 256usize;
    let h = 160usize;
    let mut buf = vec![0u8; w * h * 4];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let grille_y = if y % 4 == 0 { 0.08 } else { 0.0 };
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let grille_x = if x % 4 == 0 { 0.06 } else { 0.0 };
            let cx = (u - 0.5) * 2.0;
            let cy = (v - 0.5) * 2.0;
            let bord = (cx.powi(4) + cy.powi(4)).powf(0.25);
            let vig = smoothstep(0.66, 1.10, bord) * 0.45;
            // Reflet vitreux diagonal haut-gauche très subtil
            let diag = (-((u * 0.9 + v * 1.15 - 0.36) * 4.4).powi(2)).exp()
                * (1.0 - smoothstep(0.35, 0.85, u))
                * 0.085;
            let a_noir = (vig + grille_x + grille_y).clamp(0.0, 0.62);
            let a_tot = (diag + a_noir * (1.0 - diag)).clamp(0.0, 0.68);
            if a_tot <= 0.002 {
                poser_px(&mut buf, w, x, y, 0.0, 0.0, 0.0, 0.0);
            } else {
                let w_ref = (diag / a_tot).clamp(0.0, 1.0);
                poser_px(
                    &mut buf,
                    w,
                    x,
                    y,
                    lerp(0.01, 0.96, w_ref),
                    lerp(0.015, 0.94, w_ref),
                    lerp(0.02, 0.88, w_ref),
                    a_tot,
                );
            }
        }
    }
    buf
}

fn charger_tex(toile: &mut Toile, existant: Option<Texture>, w: u32, h: u32, px: &[u8]) -> Texture {
    let tex = existant.unwrap_or_else(|| toile.creer_texture(w, h, FormatTexture::Couleur, false));
    toile.ecrire_texture(tex, [0, 0, w, h], px);
    tex
}

/// Crée ou met à jour la banque complète de sprites PBR du thème **Golden Hi-Fi**.
pub fn mettre_a_jour_sprites_golden_hifi(
    toile: &mut Toile,
    existant: Option<JeuSpritesGoldenHifi>,
    mode: ModeTheme,
    jaquette: Option<SourceJaquette<'_>>,
) -> JeuSpritesGoldenHifi {
    let clair = mode == ModeTheme::Clair;
    let e = existant;
    let aile = pixels_aile_cannelee(clair, jaquette);
    let plaque = pixels_plaque_champagne(clair, jaquette);
    let bloc_noir = pixels_bloc_noir_brosse();
    let gros_knob = pixels_gros_knob_or(clair);
    let petit_knob = pixels_petit_knob_molete();
    let fader = pixels_capuchon_fader_or();
    let glissiere = pixels_glissiere_moletee_or();
    let verre = pixels_verre_ecran();

    JeuSpritesGoldenHifi {
        mode,
        a_jaquette: jaquette.is_some(),
        aile_cannelee: charger_tex(toile, e.map(|j| j.aile_cannelee), 256, 256, &aile),
        plaque_champagne: charger_tex(toile, e.map(|j| j.plaque_champagne), 512, 256, &plaque),
        bloc_noir_brosse: charger_tex(toile, e.map(|j| j.bloc_noir_brosse), 256, 256, &bloc_noir),
        gros_knob_or: charger_tex(toile, e.map(|j| j.gros_knob_or), 256, 256, &gros_knob),
        petit_knob_molete: charger_tex(toile, e.map(|j| j.petit_knob_molete), 96, 96, &petit_knob),
        capuchon_fader_or: charger_tex(toile, e.map(|j| j.capuchon_fader_or), 64, 48, &fader),
        glissiere_moletee_or: charger_tex(
            toile,
            e.map(|j| j.glissiere_moletee_or),
            128,
            28,
            &glissiere,
        ),
        verre_ecran: charger_tex(toile, e.map(|j| j.verre_ecran), 256, 160, &verre),
    }
}

// =================================================================================================
// 2. PRIMITIVES DE DESSIN GOLDEN HI-FI (BOUTONS BISEAUTÉS, SPECTRE MICRO-LED, ANNEAU 24 LED)
// =================================================================================================

/// Peint un sprite dans `z` (sans teinte).
#[inline]
fn peindre_tex(img: &mut Image, rep: u32, tex: Texture, z: Zone) {
    peindre_sprite_teinte(img, rep, tex, z, Couleur([255, 255, 255, 255]));
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn texte(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    contenu: &str,
    x: f32,
    y: f32,
    taille: f32,
    famille: &str,
    couleur: Couleur,
    densite: f32,
) {
    dessin_texte(toile, img, rep, contenu, famille, taille, 600.0, x, y - taille * 0.85, couleur, densite);
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn texte_centre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    contenu: &str,
    z: Zone,
    taille: f32,
    famille: &str,
    couleur: Couleur,
    densite: f32,
) {
    dessin_texte_centre(toile, img, rep, contenu, famille, taille, 600.0, z, couleur, densite);
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn texte_droite(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    contenu: &str,
    x_droite: f32,
    y: f32,
    taille: f32,
    famille: &str,
    couleur: Couleur,
    densite: f32,
) {
    let z = Zone::new(x_droite - 240.0, y - taille * 0.9, 240.0, taille * 1.25);
    dessin_texte_droite(toile, img, rep, contenu, famille, taille, 600.0, z, 0.0, couleur, densite);
}

/// Peint un bouton métallique doré/chrome biseauté avec reflet haut, ombre basse et voyant LED.
#[allow(clippy::too_many_arguments)]
fn peindre_touche_metallique(
    img: &mut Image,
    rep: u32,
    z: Zone,
    clair: bool,
    actif: bool,
    survole: bool,
    accent: Couleur,
    rayon: f32,
) {
    if z.l < 4.0 || z.h < 4.0 {
        return;
    }
    // Puits encastré sombre autour de la touche
    rect_arrondi(
        img,
        rep,
        Zone::new(z.x - 1.0, z.y - 1.0, z.l + 2.0, z.h + 2.5),
        Couleur([14, 11, 8, 210]),
        rayon + 1.0,
    );
    let fond = if clair {
        if survole {
            Couleur([224, 232, 244, 255])
        } else if actif {
            Couleur([204, 216, 234, 255])
        } else {
            Couleur([192, 206, 226, 255])
        }
    } else if survole {
        Couleur([224, 204, 166, 255])
    } else if actif {
        Couleur([210, 188, 146, 255])
    } else {
        Couleur([194, 174, 138, 255])
    };
    let bord = if clair {
        Couleur([158, 128, 72, 235])
    } else {
        Couleur([98, 82, 54, 235])
    };
    cadre_arrondi(img, rep, z, fond, bord, 1.0, rayon);

    // Reflet spéculaire supérieur (biseau haut brillant)
    let h_ref = (z.h * 0.42).clamp(2.0, 10.0);
    rect_arrondi(
        img,
        rep,
        Zone::new(z.x + 1.2, z.y + 1.0, (z.l - 2.4).max(1.0), h_ref),
        Couleur([255, 250, 236, if clair { 96 } else { 78 }]),
        (rayon - 0.8).max(0.5),
    );
    // Ombre de biseau bas
    rect(
        img,
        rep,
        Zone::new(z.x + 1.5, z.bas() - 2.4, (z.l - 3.0).max(1.0), 1.8),
        Couleur([28, 22, 12, if clair { 55 } else { 88 }]),
    );
    // Barre lumineuse ambre/accent lorsque la touche est active
    if actif {
        let lw = (z.l * 0.42).clamp(6.0, 22.0);
        let lx = z.x + (z.l - lw) * 0.5;
        let ly = z.bas() - 3.2;
        rect(
            img,
            rep,
            Zone::new(lx - 2.0, ly - 1.2, lw + 4.0, 4.0),
            accent.alpha(0.32),
        );
        rect_arrondi(
            img,
            rep,
            Zone::new(lx, ly, lw, 1.8),
            Couleur([255, 236, 176, 255]),
            0.9,
        );
    }
}

/// Peint une icône vectorielle gravée (Précédent, Lecture, Pause, Stop, Suivant, Ouvrir/Éjecter).
fn peindre_icone_gravee(img: &mut Image, rep: u32, z: Zone, icone: &str, couleur: Couleur) {
    let cx = z.x + z.l * 0.5;
    let cy = z.y + z.h * 0.5;
    let s = (z.l.min(z.h) * 0.28).clamp(3.2, 8.5);
    let ep = (s * 0.28).clamp(1.2, 2.1);

    match icone {
        "play" => {
            // Triangle plein simulé par tranches verticales propres
            let n = 8;
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let x = cx - s * 0.55 + t * s * 1.25;
                let demi_h = (1.0 - t) * s * 0.92;
                if demi_h > 0.3 {
                    ligne(img, rep, x, cy - demi_h, x, cy + demi_h, couleur, (s * 1.35 / n as f32).max(1.2));
                }
            }
        }
        "pause" => {
            let bw = (s * 0.42).max(1.8);
            let bh = s * 1.55;
            rect(img, rep, Zone::new(cx - s * 0.58, cy - bh * 0.5, bw, bh), couleur);
            rect(img, rep, Zone::new(cx + s * 0.16, cy - bh * 0.5, bw, bh), couleur);
        }
        "stop" => {
            let c = s * 1.36;
            rect(img, rep, Zone::new(cx - c * 0.5, cy - c * 0.5, c, c), couleur);
        }
        "prec" => {
            rect(img, rep, Zone::new(cx - s * 0.85, cy - s * 0.72, ep, s * 1.44), couleur);
            let n = 6;
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let x = cx + s * 0.75 - t * s * 1.15;
                let demi_h = (1.0 - t) * s * 0.75;
                if demi_h > 0.3 {
                    ligne(img, rep, x, cy - demi_h, x, cy + demi_h, couleur, (s * 1.2 / n as f32).max(1.1));
                }
            }
        }
        "suiv" => {
            rect(img, rep, Zone::new(cx + s * 0.85 - ep, cy - s * 0.72, ep, s * 1.44), couleur);
            let n = 6;
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let x = cx - s * 0.75 + t * s * 1.15;
                let demi_h = (1.0 - t) * s * 0.75;
                if demi_h > 0.3 {
                    ligne(img, rep, x, cy - demi_h, x, cy + demi_h, couleur, (s * 1.2 / n as f32).max(1.1));
                }
            }
        }
        "ouvrir" => {
            // Symbole Éjecter / Ouvrir : triangle vers le haut + barre dessous
            let n = 6;
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let y = cy + s * 0.18 - t * s * 0.92;
                let demi_l = (1.0 - t) * s * 0.86;
                if demi_l > 0.3 {
                    ligne(img, rep, cx - demi_l, y, cx + demi_l, y, couleur, (s * 1.0 / n as f32).max(1.1));
                }
            }
            rect(
                img,
                rep,
                Zone::new(cx - s * 0.84, cy + s * 0.44, s * 1.68, ep * 1.1),
                couleur,
            );
        }
        _ => {}
    }
}

/// Peint le spectre matriciel micro-LED signature de Golden Hi-Fi (dégradé chaud rouge-corail →
/// ambre-or → vert-menthe/cyan avec points de crêtes flottants, fidèle à `lloyd_2` & `lloyd_1`).
#[allow(clippy::too_many_arguments)]
fn peindre_spectre_golden_led(
    img: &mut Image,
    rep: u32,
    z: Zone,
    trame: &TrameAnalyse,
    forme: &FormeOndePiste,
    mode_onde: ModeFormeOnde,
    en_lecture: bool,
    position_part: f32,
    temps: f32,
    lueur: f32,
) {
    if z.l < 24.0 || z.h < 18.0 {
        return;
    }

    match mode_onde {
        ModeFormeOnde::OndeHorizontale | ModeFormeOnde::OndeStereo => {
            // Oscilloscope doré-menthe sur micro-grille sombre
            let mut pts = Vec::with_capacity(NB_POINTS_OSCILLO);
            for (i, &ech) in trame.oscillo_g.iter().enumerate() {
                let u = i as f32 / (NB_POINTS_OSCILLO.saturating_sub(1).max(1)) as f32;
                let x = z.x + u * z.l;
                let y = z.y + z.h * (0.5 - ech.clamp(-1.0, 1.0) * 0.42);
                pts.push((x, y, u));
            }
            for seg in pts.windows(2) {
                let c = couleur_spectre_golden(seg[0].2, 0.72);
                if lueur > 0.1 {
                    ligne(img, rep, seg[0].0, seg[0].1, seg[1].0, seg[1].1, c.alpha(0.28), 3.6);
                }
                ligne(img, rep, seg[0].0, seg[0].1, seg[1].0, seg[1].1, c, 1.6);
            }
        }
        ModeFormeOnde::Vumetre => {
            // Double barre VU-mètre stéréo L/R en micro-segments LED chauds
            let nb_seg = ((z.l / 6.0).floor() as usize).clamp(16, 42);
            let pas_x = z.l / nb_seg as f32;
            let seg_l = (pas_x * 0.72).max(2.0);
            let h_barre = (z.h * 0.34).clamp(6.0, 18.0);
            let y_g = z.y + z.h * 0.22;
            let y_d = z.y + z.h * 0.62;
            for (niv, cr, y_b) in [
                (trame.rms_g.clamp(0.0, 1.0), trame.crete_g.clamp(0.0, 1.0), y_g),
                (trame.rms_d.clamp(0.0, 1.0), trame.crete_d.clamp(0.0, 1.0), y_d),
            ] {
                let act = (niv * nb_seg as f32).round() as usize;
                let pic = (cr * nb_seg as f32).round() as usize;
                for s in 0..nb_seg {
                    let u = s as f32 / (nb_seg.saturating_sub(1).max(1)) as f32;
                    let x = z.x + s as f32 * pas_x;
                    let col = if s < act || s == pic {
                        couleur_spectre_golden(1.0 - u, 0.6)
                    } else {
                        Couleur([38, 34, 28, 120])
                    };
                    rect(img, rep, Zone::new(x, y_b, seg_l, h_barre), col);
                }
            }
            let _ = (forme, position_part);
        }
        _ => {
            // Spectre matriciel LED par défaut : fidèle à lloyd_2 & lloyd_1
            let _ = (forme, position_part);
            let nb_cols = ((z.l / 5.4).floor() as usize).clamp(20, 44);
            let pas_x = z.l / nb_cols as f32;
            let dot_l = (pas_x * 0.72).clamp(2.0, 4.6);
            let nb_rows = ((z.h / 4.2).floor() as usize).clamp(8, 22);
            let pas_y = z.h / nb_rows as f32;
            let dot_h = (pas_y * 0.64).clamp(1.6, 3.2);

            // Micro-matrice éteinte très discrète en fond (donne l'effet vrai panneau LED)
            let c_eteint = Couleur([34, 30, 26, 72]);
            for c in 0..nb_cols {
                let u = c as f32 / (nb_cols.saturating_sub(1).max(1)) as f32;
                let x = z.x + c as f32 * pas_x + (pas_x - dot_l) * 0.5;

                // Lecture lissée dans les 64 bandes d'analyse (basses à gauche → aigus à droite)
                let f_idx = (u.powf(1.22) * (NB_BANDES - 1) as f32).clamp(0.0, (NB_BANDES - 1) as f32);
                let i0 = f_idx.floor() as usize;
                let i1 = (i0 + 1).min(NB_BANDES - 1);
                let frac = f_idx - i0 as f32;
                let mut val = trame.bandes[i0] * (1.0 - frac) + trame.bandes[i1] * frac;
                let mut crete = trame.pics[i0] * (1.0 - frac) + trame.pics[i1] * frac;

                // Si aucune piste active, garder une très légère ligne de veille élégante
                if !en_lecture && val < 0.02 {
                    let veille = (0.08 + 0.05 * (u * 8.0 + temps * 0.8).sin().abs()) * (1.0 - 0.55 * u);
                    val = veille;
                    crete = veille + 0.06;
                } else {
                    val = (val * 1.18).clamp(0.0, 1.0);
                    crete = (crete * 1.22).clamp(val, 1.0);
                }

                let actives = (val * nb_rows as f32).round() as usize;
                let row_crete = ((crete * nb_rows as f32).round() as usize).clamp(1, nb_rows);

                for r in 0..nb_rows {
                    let y = z.bas() - (r + 1) as f32 * pas_y + (pas_y - dot_h) * 0.5;
                    let v_norm = r as f32 / (nb_rows.saturating_sub(1).max(1)) as f32;
                    if r < actives {
                        let col = couleur_spectre_golden(u, v_norm);
                        if lueur > 0.12 && v_norm > 0.45 {
                            rect(
                                img,
                                rep,
                                Zone::new(x - 0.8, y - 0.6, dot_l + 1.6, dot_h + 1.2),
                                col.alpha(0.24 * lueur),
                            );
                        }
                        rect(img, rep, Zone::new(x, y, dot_l, dot_h), col);
                    } else if r + 1 == row_crete && crete > 0.08 {
                        // Point de crête flottant chaud (signature visuelle de lloyd_2)
                        let col_crete = if u < 0.48 {
                            Couleur([255, 118, 56, 255])
                        } else if u < 0.72 {
                            Couleur([255, 206, 86, 255])
                        } else {
                            Couleur([116, 240, 186, 255])
                        };
                        rect(img, rep, Zone::new(x, y, dot_l, dot_h), col_crete);
                    } else if (c + r) % 2 == 0 {
                        rect(img, rep, Zone::new(x, y, dot_l, dot_h), c_eteint);
                    }
                }
            }
        }
    }
}

/// Couleur d'une LED du spectre Golden Hi-Fi :
/// gauche = orange-corail / rouge-braise → centre = or-ambre brillant → droite = vert-menthe / cyan.
fn couleur_spectre_golden(u_horiz: f32, v_haut: f32) -> Couleur {
    let base = if u_horiz < 0.34 {
        let t = u_horiz / 0.34;
        melanger(Couleur([255, 112, 46, 255]), Couleur([255, 194, 72, 255]), t)
    } else if u_horiz < 0.66 {
        let t = (u_horiz - 0.34) / 0.32;
        melanger(Couleur([255, 198, 78, 255]), Couleur([178, 232, 134, 255]), t)
    } else {
        let t = (u_horiz - 0.66) / 0.34;
        melanger(Couleur([142, 234, 166, 255]), Couleur([92, 218, 224, 255]), t)
    };
    // Les rangées hautes tirent vers le blanc-or incandescent ; la base est plus chaude/rouge
    if v_haut > 0.72 {
        melanger(base, Couleur([255, 102, 52, 255]), (v_haut - 0.72) / 0.28 * 0.55)
    } else if v_haut < 0.25 {
        melanger(Couleur([255, 236, 178, 255]), base, v_haut / 0.25)
    } else {
        base
    }
}

/// Peint l'anneau lumineux de 24 segments rayonnants autour du grand potentiomètre rotatif doré.
fn peindre_anneau_24_segments(
    img: &mut Image,
    rep: u32,
    centre: [f32; 2],
    r_int: f32,
    r_ext: f32,
    volume: f32,
    muet: bool,
    accent: Couleur,
    lueur: f32,
) {
    let nb = 24usize;
    let debut = 135.0_f32.to_radians();
    let plage = 270.0_f32.to_radians();
    let actifs = if muet {
        0
    } else {
        (volume.clamp(0.0, 1.0) * nb as f32).round() as usize
    };
    // Puits sombre circulaire biseauté derrière les segments
    img.disque(
        Disque::plein(centre, r_ext + 4.5, Couleur([38, 30, 18, 175]), rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein(centre, r_ext + 2.5, Couleur([74, 58, 36, 125]), rep),
        Melange::Normal,
    );

    for i in 0..nb {
        let t = i as f32 / (nb - 1) as f32;
        let ang = debut + t * plage;
        let (sa, ca) = ang.sin_cos();
        let x0 = centre[0] + ca * r_int;
        let y0 = centre[1] + sa * r_int;
        let x1 = centre[0] + ca * r_ext;
        let y1 = centre[1] + sa * r_ext;
        let allume = i < actifs;
        if allume {
            let c_led = melanger(Couleur([255, 240, 188, 255]), accent, 0.35);
            if lueur > 0.08 {
                ligne(img, rep, x0, y0, x1, y1, accent.alpha(0.32 * lueur), 5.6);
            }
            ligne(img, rep, x0, y0, x1, y1, c_led, 2.6);
        } else {
            ligne(img, rep, x0, y0, x1, y1, Couleur([92, 76, 52, 140]), 2.0);
        }
    }
}

/// Peint un petit potentiomètre moleté doré rotatif avec repère de position angulaire.
#[allow(clippy::too_many_arguments)]
fn peindre_petit_knob(
    img: &mut Image,
    rep: u32,
    tex_knob: Texture,
    centre: [f32; 2],
    rayon: f32,
    norm_01: f32,
    survole: bool,
    accent: Couleur,
) {
    let d = rayon * 2.0;
    let z = Zone::new(centre[0] - rayon, centre[1] - rayon, d, d);
    if survole {
        img.disque(
            Disque::plein(centre, rayon + 2.2, accent.alpha(0.35), rep),
            Melange::Normal,
        );
    }
    peindre_tex(img, rep, tex_knob, z);
    // Repère angulaire gravé (-135° .. +135°)
    let ang = (135.0_f32 + norm_01.clamp(0.0, 1.0) * 270.0).to_radians();
    let (sa, ca) = ang.sin_cos();
    ligne(
        img,
        rep,
        centre[0] + ca * rayon * 0.22,
        centre[1] + sa * rayon * 0.22,
        centre[0] + ca * rayon * 0.66,
        centre[1] + sa * rayon * 0.66,
        Couleur([26, 20, 12, 235]),
        1.6,
    );
}

// =================================================================================================
// 3. FAÇADE TRANSPORT GOLDEN HI-FI (SOMBRE = OR CHAMPAGNE `lloyd_2`, CLAIR = CHROME & OR `lloyd_1`)
// =================================================================================================

/// Peint le panneau Transport complet du thème **Golden Hi-Fi**.
#[allow(clippy::too_many_arguments)]
pub fn peindre_transport_golden_hifi(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    disque: &EtatDisque,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    sprites: &JeuSpritesGoldenHifi,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieTransport {
    if theme.mode == ModeTheme::Clair {
        peindre_transport_chrome_or(
            toile, img, rep, theme, z, d, forme, trame, sprites, survol, densite,
        )
    } else {
        peindre_transport_or_champagne(
            toile, img, rep, ecran_mat, theme, z, d, disque, forme, trame, sprites, survol, densite,
        )
    }
}

/// Mode Sombre (défaut) : **Or Champagne** — fidèle au boîtier horizontal cannelé `lloyd_2.jpg`.
#[allow(clippy::too_many_arguments)]
fn peindre_transport_or_champagne(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    disque: &EtatDisque,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    sprites: &JeuSpritesGoldenHifi,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieTransport {
    let mut geo = GeometrieTransport {
        zone_corps: z,
        volume_rotatif: true,
        balance_rotatif: true,
        ..Default::default()
    };
    let sur = |zone: Zone| survol.is_some_and(|[x, y]| zone.contient(x, y));
    let en_lecture = d.etat == EtatLecture::EnLecture;
    let prog = if d.duree_sec > 0.1 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    // 1. Châssis principal doré champagne brossé avec double chanfrein CNC
    let r_boitier = 8.0_f32;
    // Ombre portée sur le fond bleu nuit
    rect_arrondi(
        img,
        rep,
        Zone::new(z.x + 1.0, z.y + 3.0, z.l, z.h + 1.0),
        Couleur([2, 6, 14, 165]),
        r_boitier,
    );
    let inner = z.retrait(2.0);
    let h_bandeau = (inner.h * 0.245).clamp(44.0, 58.0);
    let y_sillon = inner.bas() - h_bandeau;
    let h_haut = (y_sillon - inner.y).max(80.0);
    let w_aile = (inner.l * 0.305).clamp(140.0, 270.0);

    // Plaque supérieure droite + bandeau bas en or champagne brossé
    peindre_tex(img, rep, sprites.plaque_champagne, inner);
    // Aile gauche cannelée verticale (au-dessus du sillon)
    let z_aile = Zone::new(inner.x, inner.y, w_aile, h_haut);
    peindre_tex(img, rep, sprites.aile_cannelee, z_aile);

    // Arête verticale usinée séparant l'aile cannelée de la plaque lisse
    ligne(img, rep, z_aile.droite(), inner.y, z_aile.droite(), y_sillon, Couleur([64, 52, 34, 210]), 1.4);
    ligne(
        img,
        rep,
        z_aile.droite() + 1.4,
        inner.y,
        z_aile.droite() + 1.4,
        y_sillon,
        Couleur([255, 246, 222, 145]),
        1.0,
    );

    // Sillon horizontal usiné sur toute la largeur entre corps supérieur et bandeau de commandes
    ligne(img, rep, inner.x, y_sillon, inner.droite(), y_sillon, Couleur([54, 42, 26, 225]), 1.6);
    ligne(
        img,
        rep,
        inner.x,
        y_sillon + 1.6,
        inner.droite(),
        y_sillon + 1.6,
        Couleur([255, 244, 218, 150]),
        1.1,
    );

    // Double chanfrein extérieur du châssis (reflet or clair en haut, bronze sombre en bas)
    cadre_arrondi(
        img,
        rep,
        z,
        Couleur::TRANSPARENT,
        Couleur([242, 224, 184, 225]),
        1.6,
        r_boitier,
    );
    cadre_arrondi(
        img,
        rep,
        z.retrait(1.5),
        Couleur::TRANSPARENT,
        Couleur([78, 62, 38, 180]),
        1.0,
        (r_boitier - 1.5).max(2.0),
    );

    let c_grave = Couleur([46, 36, 22, 235]);
    let c_grave_doux = Couleur([72, 58, 38, 210]);

    // 2. AILE GAUCHE CANNELÉE : logo embossé `BINAMP` + grand potentiomètre rotatif + anneau 24 LED
    let z_badge = Zone::new(z_aile.x + 12.0, z_aile.y + 9.0, 92.0, 18.0);
    // Petite plaque d'assise subtile derrière le logo pour qu'il soit net sur les cannelures
    rect_arrondi(img, rep, z_badge, Couleur([210, 190, 150, 175]), 3.0);
    texte(
        toile,
        img,
        rep,
        "⚡ BINAMP",
        z_badge.x + 5.0,
        z_badge.y + 13.0,
        11.5,
        &theme.police_sans,
        Couleur([34, 26, 14, 245]),
        densite,
    );

    let cx_knob = z_aile.x + z_aile.l * 0.5;
    let cy_knob = z_aile.y + h_haut * 0.54;
    let r_anneau_ext = (w_aile.min(h_haut) * 0.37).clamp(32.0, 62.0);
    let r_knob = r_anneau_ext * 0.76;

    // Si l'utilisateur choisit une décoration explicite (Disque), on peut la sertir ; par défaut = grand knob pur
    if d.decoration == TypeDecoration::Disque && theme.disposition_transport().afficher_deco {
        let z_disque = Zone::new(
            cx_knob - r_anneau_ext,
            cy_knob - r_anneau_ext,
            r_anneau_ext * 2.0,
            r_anneau_ext * 2.0,
        );
        geo.disque = peindre_disque_complet(
            toile,
            img,
            rep,
            ecran_mat,
            theme,
            z_disque,
            disque,
            "GOLDEN",
            d.titre,
            &d.options_disque,
            ((trame.rms_g + trame.rms_d) * 0.5).clamp(0.0, 1.0),
            sur(z_disque),
            densite,
        );
    } else {
        peindre_anneau_24_segments(
            img,
            rep,
            [cx_knob, cy_knob],
            r_knob + 2.5,
            r_anneau_ext,
            d.volume,
            d.muet,
            theme.accent,
            theme.glow_accent.max(0.45),
        );
        let z_knob = Zone::new(cx_knob - r_knob, cy_knob - r_knob, r_knob * 2.0, r_knob * 2.0);
        peindre_tex(img, rep, sprites.gros_knob_or, z_knob);
        // Repère gravé sur le gros potentiomètre de volume
        let ang_vol = (135.0_f32 + d.volume.clamp(0.0, 1.0) * 270.0).to_radians();
        let (sv, cv) = ang_vol.sin_cos();
        ligne(
            img,
            rep,
            cx_knob + cv * r_knob * 0.34,
            cy_knob + sv * r_knob * 0.34,
            cx_knob + cv * r_knob * 0.72,
            cy_knob + sv * r_knob * 0.72,
            Couleur([46, 36, 20, 235]),
            2.2,
        );
        if sur(z_knob) {
            texte_centre(
                toile,
                img,
                rep,
                &format!("{}%", (d.volume * 100.0).round() as i32),
                Zone::new(cx_knob - 28.0, cy_knob + r_anneau_ext + 3.0, 56.0, 12.0),
                9.0,
                &theme.police_mono,
                c_grave,
                densite,
            );
        }
        geo.barre_volume = Zone::new(
            cx_knob - r_anneau_ext,
            cy_knob - r_anneau_ext,
            r_anneau_ext * 2.0,
            r_anneau_ext * 2.0,
        );
    }

    // 3. PLAQUE SUPÉRIEURE DROITE : gravure modèle + écran noir biseauté + bloc noir brossé
    let x_droite = z_aile.droite() + 14.0;
    let w_droite = (inner.droite() - x_droite - 12.0).max(160.0);

    // Gravure haut droite façon `WINAMP AUDIO SYSTEM / HI-FI AUDIO`
    texte_droite(
        toile,
        img,
        rep,
        "BINAMP AUDIO SYSTEM",
        inner.droite() - 14.0,
        inner.y + 14.0,
        9.2,
        &theme.police_sans,
        c_grave,
        densite,
    );
    texte_droite(
        toile,
        img,
        rep,
        "GOLDEN HI-FI AUDIO",
        inner.droite() - 14.0,
        inner.y + 23.0,
        7.5,
        &theme.police_mono,
        c_grave_doux,
        densite,
    );

    let y_modules = inner.y + 29.0;
    let h_modules = (y_sillon - y_modules - 10.0).clamp(64.0, 160.0);
    let w_bloc_noir = (w_droite * 0.37).clamp(112.0, 178.0);
    let gap_ecran_bloc = 10.0;
    let w_ecran = (w_droite - w_bloc_noir - gap_ecran_bloc).max(120.0);

    // 3a. ÉCRAN NOIR BISEAUTÉ (spectre micro-LED + infos + barre position dorée)
    let z_cadre_ecran = Zone::new(x_droite, y_modules, w_ecran, h_modules);
    geo.zone_ecran_oled = z_cadre_ecran;
    // Chanfrein métallique creusé sombre autour de l'écran
    cadre_arrondi(
        img,
        rep,
        z_cadre_ecran,
        Couleur([14, 15, 18, 255]),
        Couleur([52, 42, 26, 240]),
        2.0,
        6.0,
    );
    let z_vitre = z_cadre_ecran.retrait(4.0);
    cadre_arrondi(
        img,
        rep,
        z_vitre,
        Couleur([6, 8, 10, 255]),
        Couleur([38, 36, 32, 220]),
        1.0,
        4.0,
    );

    // Bandeau haut dans l'écran : minutage | bitrate & stéréo
    let temps_txt = if d.minutage_restant && d.duree_sec > 0.1 {
        format!("-{}", formater_duree((d.duree_sec - d.position_sec).max(0.0)))
    } else {
        formater_duree(d.position_sec)
    };
    let debit = if let Some(kbps) = d.infos.debit_kbps.filter(|&k| k > 0) {
        format!("{kbps} kbps")
    } else {
        format!("{:.1} kHz", d.infos.frequence_hz as f32 / 1000.0)
    };
    let canaux = if d.infos.canaux >= 2 { "STEREO" } else { "MONO" };
    let entete_ecran = format!("{temps_txt}  |  {debit}  {canaux}");
    let z_entete_ecran = Zone::new(z_vitre.x + 6.0, z_vitre.y + 3.0, z_vitre.l - 12.0, 14.0);
    geo.zone_minutage = z_entete_ecran;
    texte_centre(
        toile,
        img,
        rep,
        &entete_ecran,
        z_entete_ecran,
        9.4,
        &theme.police_mono,
        Couleur([242, 228, 198, 240]),
        densite,
    );

    // Zone centrale de l'écran : spectre micro-LED chaud (ou forme d'onde / oscillo au clic droit)
    let h_bas_ecran = 26.0;
    let z_spectre = Zone::new(
        z_vitre.x + 8.0,
        z_vitre.y + 18.0,
        (z_vitre.l - 16.0).max(20.0),
        (z_vitre.h - 18.0 - h_bas_ecran).max(18.0),
    );
    peindre_spectre_golden_led(
        img,
        rep,
        z_spectre,
        trame,
        forme,
        d.mode_forme_onde,
        en_lecture,
        prog,
        d.temps_anim,
        theme.glow_accent.max(0.45),
    );

    // Piste de position dorée moletée fine intégrée dans le bas de l'écran (cliquable/glissable)
    let z_prog = Zone::new(z_vitre.x + 8.0, z_vitre.bas() - 22.0, (z_vitre.l - 16.0).max(20.0), 8.0);
    geo.forme_onde = z_prog;
    let y_rail = z_prog.y + z_prog.h * 0.5;
    rect_arrondi(
        img,
        rep,
        Zone::new(z_prog.x, y_rail - 1.5, z_prog.l, 3.0),
        Couleur([30, 26, 20, 240]),
        1.5,
    );
    if prog > 0.002 {
        rect_arrondi(
            img,
            rep,
            Zone::new(z_prog.x, y_rail - 1.5, z_prog.l * prog, 3.0),
            Couleur([246, 198, 102, 255]),
            1.5,
        );
    }
    let w_gliss = 24.0_f32.min(z_prog.l * 0.16);
    let x_gliss = (z_prog.x + prog * (z_prog.l - w_gliss)).clamp(z_prog.x, z_prog.droite() - w_gliss);
    peindre_tex(
        img,
        rep,
        sprites.glissiere_moletee_or,
        Zone::new(x_gliss, y_rail - 3.6, w_gliss, 7.2),
    );

    // Titre de la piste en bas de l'écran (cliquable pour Infos/Tags)
    let titre_complet = if d.artiste.is_empty() {
        d.titre.to_string()
    } else {
        format!("{} — {}", d.artiste, d.titre)
    };
    let z_titre = Zone::new(z_vitre.x + 6.0, z_vitre.bas() - 13.5, z_vitre.l - 12.0, 12.5);
    geo.zone_titre = z_titre;
    let max_ch = ((z_titre.l / 5.8).floor() as usize).max(10);
    texte_centre(
        toile,
        img,
        rep,
        &tronquer(&titre_complet, max_ch),
        z_titre,
        9.2,
        &theme.police_sans,
        Couleur([248, 242, 226, 245]),
        densite,
    );

    // Voile de verre CRT/OLED par-dessus l'écran
    peindre_tex(img, rep, sprites.verre_ecran, z_vitre);

    // 3b. MODULE ENCASTRÉ NOIR ANODISÉ BROSSÉ (knobs BALANCE & VITESSE, SHUFFLE/REPEAT, fader VOLUME)
    let z_bloc = Zone::new(z_cadre_ecran.droite() + gap_ecran_bloc, y_modules, w_bloc_noir, h_modules);
    peindre_tex(img, rep, sprites.bloc_noir_brosse, z_bloc);
    cadre_arrondi(
        img,
        rep,
        z_bloc,
        Couleur::TRANSPARENT,
        Couleur([46, 38, 24, 240]),
        1.4,
        4.0,
    );
    // Cloison verticale séparant la colonne des petits knobs (gauche) et le fader VOLUME (droite)
    let x_sep_bloc = z_bloc.x + z_bloc.l * 0.50;
    ligne(
        img,
        rep,
        x_sep_bloc,
        z_bloc.y + 4.0,
        x_sep_bloc,
        z_bloc.bas() - 4.0,
        Couleur([62, 54, 40, 180]),
        1.0,
    );

    // Colonne gauche du bloc noir : BALANCE (knob), VITESSE (knob cliquable), SHUFFLE & REPEAT
    let cx_kcol = z_bloc.x + (x_sep_bloc - z_bloc.x) * 0.5;
    let r_pk = (h_modules * 0.105).clamp(8.5, 13.5);

    // Petit knob 1 : BALANCE
    let y_k1 = z_bloc.y + 13.0 + r_pk;
    texte_centre(
        toile,
        img,
        rep,
        "BALANCE",
        Zone::new(z_bloc.x + 2.0, z_bloc.y + 3.0, x_sep_bloc - z_bloc.x - 4.0, 9.0),
        6.8,
        &theme.police_mono,
        Couleur([218, 206, 182, 225]),
        densite,
    );
    let z_bal = Zone::new(cx_kcol - r_pk - 2.0, y_k1 - r_pk - 2.0, (r_pk + 2.0) * 2.0, (r_pk + 2.0) * 2.0);
    geo.barre_balance = z_bal;
    peindre_petit_knob(
        img,
        rep,
        sprites.petit_knob_molete,
        [cx_kcol, y_k1],
        r_pk,
        (d.balance + 1.0) * 0.5,
        sur(z_bal),
        theme.accent,
    );

    // Petit knob 2 : PITCH / VITESSE (clic ouvre le popover vitesse)
    let y_k2 = y_k1 + r_pk * 2.0 + 13.0;
    if y_k2 + r_pk + 24.0 < z_bloc.bas() {
        texte_centre(
            toile,
            img,
            rep,
            &format!("PITCH {:.2}×", d.vitesse_lecture),
            Zone::new(z_bloc.x + 2.0, y_k2 - r_pk - 10.5, x_sep_bloc - z_bloc.x - 4.0, 9.0),
            6.6,
            &theme.police_mono,
            if (d.vitesse_lecture - 1.0).abs() > 0.01 {
                theme.accent
            } else {
                Couleur([218, 206, 182, 225])
            },
            densite,
        );
        let z_vit = Zone::new(cx_kcol - r_pk - 2.0, y_k2 - r_pk - 2.0, (r_pk + 2.0) * 2.0, (r_pk + 2.0) * 2.0);
        geo.badge_vitesse = z_vit;
        let norm_vit = ((d.vitesse_lecture - 0.25) / 1.75).clamp(0.0, 1.0);
        peindre_petit_knob(
            img,
            rep,
            sprites.petit_knob_molete,
            [cx_kcol, y_k2],
            r_pk,
            norm_vit,
            sur(z_vit),
            theme.accent,
        );
    }

    // Deux bascules SHUFFLE / REPEAT en bas de la colonne gauche du bloc noir
    let w_basc = ((x_sep_bloc - z_bloc.x - 10.0) * 0.5).max(16.0);
    let y_basc = z_bloc.bas() - 22.0;
    let z_shuf = Zone::new(z_bloc.x + 4.0, y_basc, w_basc, 15.0);
    let z_rep = Zone::new(z_shuf.droite() + 2.0, y_basc, w_basc, 15.0);
    geo.aleatoire = z_shuf;
    geo.repetition = z_rep;
    for (zb, lbl, act) in [
        (z_shuf, "SHUF", d.aleatoire),
        (z_rep, "REP", d.repetition != ModeRepetition::Aucune),
    ] {
        texte_centre(
            toile,
            img,
            rep,
            lbl,
            Zone::new(zb.x, zb.y - 9.0, zb.l, 8.5),
            6.2,
            &theme.police_mono,
            if act { theme.accent } else { Couleur([178, 168, 148, 210]) },
            densite,
        );
        cadre_arrondi(
            img,
            rep,
            zb,
            if sur(zb) {
                Couleur([54, 48, 38, 255])
            } else {
                Couleur([32, 30, 28, 255])
            },
            if act { theme.accent } else { Couleur([86, 76, 58, 210]) },
            1.0,
            2.5,
        );
        rect(
            img,
            rep,
            Zone::new(zb.x + 4.0, zb.bas() - 4.0, (zb.l - 8.0).max(4.0), 2.0),
            if act {
                Couleur([255, 206, 98, 255])
            } else {
                Couleur([70, 62, 48, 160])
            },
        );
    }

    // Colonne droite du bloc noir : Fader vertical gradué VOLUME (synchronisé avec le gros knob)
    let w_col_vol = z_bloc.droite() - x_sep_bloc;
    let cx_fader = x_sep_bloc + w_col_vol * 0.44;
    texte_centre(
        toile,
        img,
        rep,
        "VOLUME",
        Zone::new(x_sep_bloc + 2.0, z_bloc.y + 3.0, w_col_vol - 4.0, 9.0),
        7.0,
        &theme.police_mono,
        Couleur([226, 214, 188, 235]),
        densite,
    );
    let z_piste_vol = Zone::new(
        cx_fader - 16.0,
        z_bloc.y + 16.0,
        32.0,
        (z_bloc.h - 26.0).max(32.0),
    );
    geo.barre_volume_secondaire = z_piste_vol;

    // Fente noire profonde + graduations fines horizontales
    let fente = Zone::new(cx_fader - 2.2, z_piste_vol.y + 2.0, 4.4, (z_piste_vol.h - 4.0).max(16.0));
    rect_arrondi(img, rep, fente, Couleur([3, 4, 6, 255]), 2.0);
    for k in 0..=10 {
        let ty = fente.y + (k as f32 / 10.0) * fente.h;
        let long = if k % 2 == 0 { 6.5 } else { 4.0 };
        let col_t = if k == 0 || k == 5 || k == 10 {
            Couleur([228, 212, 178, 220])
        } else {
            Couleur([142, 132, 112, 175])
        };
        ligne(img, rep, cx_fader - 4.5 - long, ty, cx_fader - 4.5, ty, col_t, 0.9);
        ligne(img, rep, cx_fader + 4.5, ty, cx_fader + 4.5 + long, ty, col_t, 0.9);
    }
    // Capuchon 3D doré positionné selon `d.volume`
    let vol_eff = if d.muet { 0.0 } else { d.volume.clamp(0.0, 1.0) };
    let y_cap = fente.bas() - vol_eff * fente.h;
    let cw = 26.0_f32;
    let ch = 16.0_f32;
    peindre_tex(
        img,
        rep,
        sprites.capuchon_fader_or,
        Zone::new(cx_fader - cw * 0.5, y_cap - ch * 0.5, cw, ch),
    );

    // Fin VU-mètre vertical ambre à l'extrême droite du bloc noir
    let x_vu = z_bloc.droite() - 9.0;
    let h_vu = fente.h;
    rect(img, rep, Zone::new(x_vu, fente.y, 4.0, h_vu), Couleur([12, 14, 18, 235]));
    let niv_vu = ((trame.rms_g + trame.rms_d) * 0.5).clamp(0.0, 1.0);
    if niv_vu > 0.01 {
        let h_remp = h_vu * niv_vu;
        rect(
            img,
            rep,
            Zone::new(x_vu + 0.5, fente.bas() - h_remp, 3.0, h_remp),
            Couleur([248, 198, 92, 240]),
        );
    }

    // 4. BANDEAU INFÉRIEUR USINÉ : poussoirs + LEDs état (gauche), pavé doré (centre), touche ambre (droite)
    let y_bas = y_sillon + 6.0;
    let h_bas = (inner.bas() - y_bas - 5.0).max(26.0);

    // 4a. Gauche du bandeau : 2 boutons poussoirs plats (INFOS, MUTE) + micro-LEDs d'état
    let x_g_bas = inner.x + 12.0;
    let h_poussoir = (h_bas * 0.44).clamp(14.0, 20.0);
    let w_poussoir = 46.0_f32;
    let z_infos = Zone::new(x_g_bas, y_bas + 1.0, w_poussoir, h_poussoir);
    let z_mute = Zone::new(z_infos.droite() + 6.0, y_bas + 1.0, w_poussoir, h_poussoir);
    geo.bouton_tags = z_infos;
    geo.muet = z_mute;
    peindre_touche_metallique(img, rep, z_infos, false, false, sur(z_infos), theme.accent, 2.5);
    peindre_touche_metallique(img, rep, z_mute, false, d.muet, sur(z_mute), Couleur([248, 98, 66, 255]), 2.5);
    texte_centre(toile, img, rep, "INFOS", z_infos, 7.6, &theme.police_mono, c_grave, densite);
    texte_centre(toile, img, rep, "MUTE", z_mute, 7.6, &theme.police_mono, c_grave, densite);

    // Micro-LEDs d'état sous les deux poussoirs (style `POWER / PLAY / SHUF / REP`)
    let leds = [
        ("PLAY", en_lecture),
        ("MUTE", d.muet),
        ("SHUF", d.aleatoire),
        ("REP", d.repetition != ModeRepetition::Aucune),
    ];
    for (idx, (lbl, on)) in leds.iter().enumerate() {
        let col_i = idx / 2;
        let row_i = idx % 2;
        let lx = x_g_bas + col_i as f32 * 52.0;
        let ly = z_infos.bas() + 5.0 + row_i as f32 * 9.5;
        let c_led = if *on {
            Couleur([255, 198, 86, 255])
        } else {
            Couleur([96, 82, 58, 175])
        };
        if *on {
            img.disque(Disque::plein([lx + 3.0, ly + 3.5], 4.4, c_led.alpha(0.32), rep), Melange::Normal);
        }
        img.disque(Disque::plein([lx + 3.0, ly + 3.5], 2.1, c_led, rep), Melange::Normal);
        texte(toile, img, rep, lbl, lx + 9.0, ly + 6.5, 6.8, &theme.police_mono, c_grave_doux, densite);
    }

    // 4b. Centre du bandeau : pavé de 5 touches métalliques dorées biseautées (|<<, ▶/⏸, ■, >>|, ⏏)
    let w_pave_max = (inner.l - 230.0).max(170.0);
    let gap_t = 5.0;
    let nb_t = 5usize;
    let w_touche = ((w_pave_max - gap_t * (nb_t - 1) as f32) / nb_t as f32).clamp(32.0, 56.0);
    let w_pave = w_touche * nb_t as f32 + gap_t * (nb_t - 1) as f32;
    let x_pave = (inner.x + inner.l * 0.52 - w_pave * 0.5).max(z_mute.droite() + 18.0);
    let h_touche = (h_bas * 0.62).clamp(20.0, 28.0);

    let touches = [
        ("prec", "PREV", false),
        (if en_lecture { "pause" } else { "play" }, if en_lecture { "PAUSE" } else { "PLAY" }, en_lecture),
        ("stop", "STOP", d.etat == EtatLecture::Arrete),
        ("suiv", "NEXT", false),
        ("ouvrir", "EJECT", false),
    ];
    for (idx, (ico, lbl, act)) in touches.iter().enumerate() {
        let tx = x_pave + idx as f32 * (w_touche + gap_t);
        let zt = Zone::new(tx, y_bas + 1.0, w_touche, h_touche);
        match idx {
            0 => geo.precedent = zt,
            1 => geo.lecture = zt,
            2 => geo.stop = zt,
            3 => geo.suivant = zt,
            _ => geo.bouton_ouvrir = zt,
        }
        peindre_touche_metallique(img, rep, zt, false, *act, sur(zt), theme.accent, 3.0);
        let z_ico = if *act {
            Zone::new(zt.x, zt.y - 1.4, zt.l, zt.h)
        } else {
            zt
        };
        peindre_icone_gravee(img, rep, z_ico, ico, c_grave);
        texte_centre(
            toile,
            img,
            rep,
            lbl,
            Zone::new(zt.x, zt.bas() + 2.5, zt.l, 10.0),
            6.8,
            &theme.police_mono,
            c_grave_doux,
            densite,
        );
    }

    // 4c. Droite du bandeau : grande touche lumineuse signature (barre LED chaude ambre)
    let w_grosse = (inner.droite() - (x_pave + w_pave) - 24.0).clamp(44.0, 84.0);
    if w_grosse >= 42.0 {
        let z_lum = Zone::new(inner.droite() - 12.0 - w_grosse, y_bas + 4.0, w_grosse, (h_bas * 0.56).clamp(18.0, 24.0));
        peindre_touche_metallique(img, rep, z_lum, false, true, false, theme.accent, 3.5);
        // Fente lumineuse chaude centrale signature de `lloyd_2`
        let f_w = z_lum.l * 0.62;
        let f_x = z_lum.x + (z_lum.l - f_w) * 0.5;
        let f_y = z_lum.y + z_lum.h * 0.5 - 1.5;
        rect(img, rep, Zone::new(f_x - 3.0, f_y - 2.5, f_w + 6.0, 8.0), theme.accent.alpha(0.35));
        rect_arrondi(img, rep, Zone::new(f_x, f_y, f_w, 3.0), Couleur([255, 244, 200, 255]), 1.5);
        texte_centre(
            toile,
            img,
            rep,
            "HI-FI",
            Zone::new(z_lum.x, z_lum.bas() + 2.5, z_lum.l, 10.0),
            6.8,
            &theme.police_mono,
            c_grave_doux,
            densite,
        );
    }

    geo
}

/// Mode Clair : **Chrome & Or** — fidèle à la façade empilée chrome poli aux filets d'or `lloyd_1.jpg`.
#[allow(clippy::too_many_arguments)]
fn peindre_transport_chrome_or(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    sprites: &JeuSpritesGoldenHifi,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieTransport {
    let mut geo = GeometrieTransport {
        zone_corps: z,
        volume_rotatif: false,
        volume_vertical: false,
        balance_rotatif: false,
        ..Default::default()
    };
    let sur = |zone: Zone| survol.is_some_and(|[x, y]| zone.contient(x, y));
    let en_lecture = d.etat == EtatLecture::EnLecture;
    let prog = if d.duree_sec > 0.1 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    let r_boitier = 8.0_f32;
    let inner = z.retrait(2.0);
    // Plaque chrome poli argent-bleuté PBR
    peindre_tex(img, rep, sprites.plaque_champagne, inner);
    // Double cadre doré poli tout autour (signature visuelle de `lloyd_1`)
    cadre_arrondi(img, rep, z, Couleur::TRANSPARENT, Couleur([224, 192, 126, 245]), 2.0, r_boitier);
    cadre_arrondi(
        img,
        rep,
        z.retrait(2.0),
        Couleur::TRANSPARENT,
        Couleur([94, 78, 48, 210]),
        1.0,
        (r_boitier - 2.0).max(2.0),
    );

    let c_encre = Couleur([24, 28, 38, 240]);
    let c_encre_doux = Couleur([58, 66, 84, 220]);

    // 1. GRAND ÉCRAN MATRICIEL EN HAUT (encadré d'un double filet or brillant)
    let pad = 10.0;
    let h_prog = 24.0;
    let h_cmd = 44.0;
    let h_ecran = (inner.h - pad * 2.0 - h_prog - h_cmd - 12.0).clamp(64.0, 140.0);
    let z_cadre_ecran = Zone::new(inner.x + pad, inner.y + pad - 2.0, inner.l - pad * 2.0, h_ecran);
    geo.zone_ecran_oled = z_cadre_ecran;

    // Cadre doré biseauté autour de l'écran noir
    cadre_arrondi(
        img,
        rep,
        z_cadre_ecran,
        Couleur([8, 10, 13, 255]),
        Couleur([224, 192, 122, 245]),
        2.2,
        6.0,
    );
    let z_vitre = z_cadre_ecran.retrait(3.0);
    cadre_arrondi(
        img,
        rep,
        z_vitre,
        Couleur([6, 8, 10, 255]),
        Couleur([44, 38, 26, 220]),
        1.0,
        4.0,
    );

    // Spectre matriciel LED flamboyant sur les 65 % supérieurs de l'écran
    let z_spectre = Zone::new(
        z_vitre.x + 8.0,
        z_vitre.y + 6.0,
        (z_vitre.l - 16.0).max(20.0),
        (z_vitre.h - 34.0).max(20.0),
    );
    peindre_spectre_golden_led(
        img,
        rep,
        z_spectre,
        trame,
        forme,
        d.mode_forme_onde,
        en_lecture,
        prog,
        d.temps_anim,
        theme.glow_accent.max(0.45),
    );

    // Ligne d'état façon `01:24   [STEREO]  320 kbps   44.1 kHz`
    let y_infos = z_vitre.bas() - 25.0;
    let temps_txt = if d.minutage_restant && d.duree_sec > 0.1 {
        format!("-{}", formater_duree((d.duree_sec - d.position_sec).max(0.0)))
    } else {
        formater_duree(d.position_sec)
    };
    geo.zone_minutage = Zone::new(z_vitre.x + 8.0, y_infos - 2.0, 74.0, 13.0);
    texte(
        toile,
        img,
        rep,
        &temps_txt,
        z_vitre.x + 10.0,
        y_infos + 8.5,
        10.5,
        &theme.police_mono,
        Couleur([250, 246, 236, 250]),
        densite,
    );
    let canaux = if d.infos.canaux >= 2 { "STEREO" } else { "MONO" };
    let debit = if let Some(kbps) = d.infos.debit_kbps.filter(|&k| k > 0) {
        format!("{kbps} kbps")
    } else {
        "LOSSLESS".into()
    };
    let freq = format!("{:.1} kHz", d.infos.frequence_hz as f32 / 1000.0);
    texte_centre(
        toile,
        img,
        rep,
        &format!("[{canaux}]   {debit}"),
        Zone::new(z_vitre.x + 84.0, y_infos, (z_vitre.l - 168.0).max(60.0), 11.0),
        8.6,
        &theme.police_mono,
        Couleur([232, 224, 206, 235]),
        densite,
    );
    texte_droite(
        toile,
        img,
        rep,
        &freq,
        z_vitre.droite() - 10.0,
        y_infos + 8.0,
        8.6,
        &theme.police_mono,
        Couleur([232, 224, 206, 235]),
        densite,
    );

    // Titre de la piste tout en bas de l'écran
    let titre_complet = if d.artiste.is_empty() {
        d.titre.to_string()
    } else {
        format!("{} — {}", d.artiste, d.titre)
    };
    let z_titre = Zone::new(z_vitre.x + 8.0, z_vitre.bas() - 13.0, z_vitre.l - 16.0, 12.0);
    geo.zone_titre = z_titre;
    let max_ch = ((z_titre.l / 6.0).floor() as usize).max(12);
    texte(
        toile,
        img,
        rep,
        &tronquer(&titre_complet, max_ch),
        z_titre.x + 2.0,
        z_titre.y + 9.0,
        9.4,
        &theme.police_sans,
        Couleur([252, 248, 240, 250]),
        densite,
    );
    peindre_tex(img, rep, sprites.verre_ecran, z_vitre);

    // 2. BARRE `TRACK POSITION` PLEINE LARGEUR À GLISSIÈRE DORÉE MOLETÉE (`lloyd_1`)
    let z_bande_prog = Zone::new(inner.x + pad, z_cadre_ecran.bas() + 6.0, inner.l - pad * 2.0, h_prog);
    cadre_arrondi(
        img,
        rep,
        z_bande_prog,
        Couleur([212, 222, 236, 170]),
        Couleur([174, 146, 92, 220]),
        1.2,
        4.0,
    );
    texte_centre(
        toile,
        img,
        rep,
        "TRACK POSITION",
        Zone::new(z_bande_prog.x, z_bande_prog.y + 1.0, z_bande_prog.l, 9.0),
        7.0,
        &theme.police_mono,
        c_encre_doux,
        densite,
    );
    let z_rail = Zone::new(z_bande_prog.x + 12.0, z_bande_prog.y + 10.5, z_bande_prog.l - 24.0, 11.0);
    geo.forme_onde = z_rail;
    let y_mid = z_rail.y + z_rail.h * 0.5;
    rect_arrondi(img, rep, Zone::new(z_rail.x, y_mid - 2.0, z_rail.l, 4.0), Couleur([14, 18, 24, 245]), 2.0);
    // Graduations fines sous la fente
    let nb_ticks = ((z_rail.l / 12.0).floor() as usize).clamp(16, 48);
    for k in 0..=nb_ticks {
        let tx = z_rail.x + (k as f32 / nb_ticks as f32) * z_rail.l;
        ligne(img, rep, tx, y_mid + 3.2, tx, y_mid + 6.0, Couleur([68, 76, 92, 185]), 0.9);
    }
    // Glissière cylindrique moletée dorée
    let w_gliss = (z_rail.l * 0.14).clamp(44.0, 86.0);
    let x_gliss = (z_rail.x + prog * (z_rail.l - w_gliss)).clamp(z_rail.x, z_rail.droite() - w_gliss);
    peindre_tex(
        img,
        rep,
        sprites.glissiere_moletee_or,
        Zone::new(x_gliss, y_mid - 5.2, w_gliss, 10.4),
    );

    // 3. RANGÉE BASSE : 5 GROS BOUTONS CARRÉS CHROME & OR + CARTOUCHE VOLUME DORÉ
    let y_cmd = z_bande_prog.bas() + 6.0;
    let h_btn = (inner.bas() - y_cmd - 8.0).clamp(28.0, 42.0);
    let w_btn = (h_btn * 1.15).clamp(32.0, 48.0);
    let gap_b = 5.0;
    let btns = [
        ("prec", false),
        (if en_lecture { "pause" } else { "play" }, en_lecture),
        ("stop", d.etat == EtatLecture::Arrete),
        ("suiv", false),
        ("ouvrir", false),
    ];
    let mut cx = inner.x + pad;
    for (idx, (ico, act)) in btns.iter().enumerate() {
        let zb = Zone::new(cx, y_cmd, w_btn, h_btn);
        match idx {
            0 => geo.precedent = zb,
            1 => geo.lecture = zb,
            2 => geo.stop = zb,
            3 => geo.suivant = zb,
            _ => geo.bouton_ouvrir = zb,
        }
        peindre_touche_metallique(img, rep, zb, true, *act, sur(zb), theme.accent, 4.0);
        let z_ico = if *act {
            Zone::new(zb.x, zb.y - 1.4, zb.l, zb.h)
        } else {
            zb
        };
        peindre_icone_gravee(img, rep, z_ico, ico, c_encre);
        cx = zb.droite() + gap_b;
    }

    // Mini-colonne utilitaire (ALÉAT, RÉPÉT, INFOS, MUTE) entre transport et cartouche volume
    let w_util = 42.0_f32;
    let h_demi = (h_btn - 4.0) * 0.5;
    let z_al = Zone::new(cx + 2.0, y_cmd, w_util, h_demi);
    let z_rp = Zone::new(cx + 2.0, z_al.bas() + 4.0, w_util, h_demi);
    let z_inf = Zone::new(z_al.droite() + 4.0, y_cmd, w_util, h_demi);
    let z_mut = Zone::new(z_al.droite() + 4.0, z_al.bas() + 4.0, w_util, h_demi);
    geo.aleatoire = z_al;
    geo.repetition = z_rp;
    geo.bouton_tags = z_inf;
    geo.muet = z_mut;
    for (zb, lbl, act) in [
        (z_al, "SHUF", d.aleatoire),
        (z_rp, "REP", d.repetition != ModeRepetition::Aucune),
        (z_inf, "INFO", false),
        (z_mut, "MUTE", d.muet),
    ] {
        peindre_touche_metallique(img, rep, zb, true, act, sur(zb), theme.accent, 2.5);
        texte_centre(toile, img, rep, lbl, zb, 7.2, &theme.police_mono, c_encre, densite);
    }

    // Cartouche encastré doré VOLUME horizontal (fidèle à `lloyd_1`)
    let x_vol = z_inf.droite() + 8.0;
    let w_vol = (inner.droite() - pad - x_vol).max(84.0);
    let z_cart_vol = Zone::new(x_vol, y_cmd, w_vol, h_btn);
    cadre_arrondi(
        img,
        rep,
        z_cart_vol,
        Couleur([226, 204, 162, 235]),
        Couleur([158, 124, 62, 240]),
        1.5,
        4.0,
    );
    texte_centre(
        toile,
        img,
        rep,
        "VOLUME",
        Zone::new(z_cart_vol.x, z_cart_vol.y + 1.5, z_cart_vol.l, 9.5),
        7.4,
        &theme.police_mono,
        Couleur([52, 40, 20, 235]),
        densite,
    );
    let z_piste_v = Zone::new(z_cart_vol.x + 12.0, z_cart_vol.y + 13.0, z_cart_vol.l - 24.0, 14.0);
    geo.barre_volume = z_piste_v;
    let yv = z_piste_v.y + z_piste_v.h * 0.5;
    rect_arrondi(img, rep, Zone::new(z_piste_v.x, yv - 2.0, z_piste_v.l, 4.0), Couleur([18, 14, 10, 245]), 2.0);
    let vol_eff = if d.muet { 0.0 } else { d.volume.clamp(0.0, 1.0) };
    let cw = 18.0_f32;
    let xv = (z_piste_v.x + vol_eff * (z_piste_v.l - cw)).clamp(z_piste_v.x, z_piste_v.droite() - cw);
    peindre_tex(img, rep, sprites.capuchon_fader_or, Zone::new(xv, yv - 6.5, cw, 13.0));
    texte(
        toile,
        img,
        rep,
        "- dB",
        z_cart_vol.x + 8.0,
        z_cart_vol.bas() - 3.0,
        6.6,
        &theme.police_mono,
        Couleur([78, 62, 34, 210]),
        densite,
    );
    texte_droite(
        toile,
        img,
        rep,
        "+ dB",
        z_cart_vol.droite() - 8.0,
        z_cart_vol.bas() - 3.0,
        6.6,
        &theme.police_mono,
        Couleur([78, 62, 34, 210]),
        densite,
    );

    geo
}

// =================================================================================================
// 4. ÉGALISEUR GOLDEN HI-FI (FADERS DORÉS SUR FENTES NOIRES GRADUÉES, FIDÈLE À `lloyd_1`)
// =================================================================================================

/// Peint le rack Égaliseur du thème **Golden Hi-Fi** (faders 3D dorés, plaque satinée champagne/chrome).
#[allow(clippy::too_many_arguments)]
pub fn peindre_egaliseur_golden_hifi(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    eq: &ReglageEq,
    nom_preset: &str,
    presets_ouvert: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
    afficher_bouton_actif: bool,
    sprites: &JeuSpritesGoldenHifi,
) -> GeometrieEq {
    let mut geo = GeometrieEq::default();
    let clair = theme.mode == ModeTheme::Clair;
    if z.l < 140.0 || z.h < 90.0 {
        return geo;
    }
    let sur = |zone: Zone| survol.is_some_and(|[x, y]| zone.contient(x, y));

    // Plaque métallique satinée champagne (Sombre) ou chrome-bleuté (Clair) + double filet doré
    peindre_tex(img, rep, sprites.plaque_champagne, z);
    cadre_arrondi(
        img,
        rep,
        z,
        Couleur::TRANSPARENT,
        if clair { Couleur([218, 184, 112, 240]) } else { Couleur([238, 218, 174, 215]) },
        1.6,
        5.0,
    );

    let c_grave = if clair {
        Couleur([24, 30, 42, 240])
    } else {
        Couleur([46, 36, 20, 240])
    };
    let c_grad = if clair {
        Couleur([52, 62, 82, 210])
    } else {
        Couleur([78, 62, 38, 215])
    };

    let pad = 8.0;
    let inner = z.retrait(pad);

    // Barre d'outils discrète en haut : EQ ON/OFF, RAZ, PRESETS, 5B / 10B / 20B
    let h_barre = 20.0;
    let mut cx = inner.x;
    if afficher_bouton_actif {
        let zb = Zone::new(cx, inner.y, 54.0, h_barre);
        geo.bouton_actif = zb;
        peindre_touche_metallique(img, rep, zb, clair, eq.actif, sur(zb), theme.accent, 3.0);
        texte_centre(toile, img, rep, if eq.actif { "EQ ON" } else { "BYPASS" }, zb, 8.2, &theme.police_mono, c_grave, densite);
        cx = zb.droite() + 5.0;
    }
    let z_raz = Zone::new(cx, inner.y, 38.0, h_barre);
    geo.bouton_raz = z_raz;
    peindre_touche_metallique(img, rep, z_raz, clair, false, sur(z_raz), theme.accent, 3.0);
    texte_centre(toile, img, rep, "RAZ", z_raz, 8.2, &theme.police_mono, c_grave, densite);
    cx = z_raz.droite() + 5.0;

    let w_modes = 3.0 * 30.0 + 4.0;
    let w_pres = (inner.droite() - cx - w_modes - 8.0).clamp(56.0, 170.0);
    if w_pres >= 54.0 {
        let z_pres = Zone::new(cx, inner.y, w_pres, h_barre);
        geo.bouton_presets = z_pres;
        peindre_touche_metallique(img, rep, z_pres, clair, presets_ouvert, sur(z_pres), theme.accent, 3.0);
        let lbl = if nom_preset.trim().is_empty() || w_pres < 105.0 {
            "PRESETS ▾".to_string()
        } else {
            format!("{} ▾", tronquer(&nom_preset.to_uppercase(), 12))
        };
        texte_centre(toile, img, rep, &lbl, z_pres, 8.0, &theme.police_mono, c_grave, densite);
    }

    let x_modes = inner.droite() - w_modes;
    for (idx, mode) in [ModeBandesEq::Bandes5, ModeBandesEq::Bandes10, ModeBandesEq::Bandes20]
        .iter()
        .enumerate()
    {
        let zm = Zone::new(x_modes + idx as f32 * 32.0, inner.y, 30.0, h_barre);
        geo.boutons_mode_bandes[idx] = (zm, *mode);
        let act = eq.mode_bandes == *mode;
        peindre_touche_metallique(img, rep, zm, clair, act, sur(zm), theme.accent, 3.0);
        texte_centre(toile, img, rep, mode.etiquette(), zm, 7.8, &theme.police_mono, c_grave, densite);
    }

    // Zone faders (PREAMP à gauche + séparateur + 5/10/20 bandes à droite)
    let y_faders = inner.y + h_barre + 8.0;
    let h_lbl = 14.0;
    let h_faders = (inner.bas() - y_faders - h_lbl).max(40.0);
    let gains = eq.gains_actifs();
    let freqs = eq.mode_bandes.frequences();
    let nb_bandes = gains.len().max(1);

    let w_pre = (inner.l * 0.10).clamp(28.0, 44.0);
    let x_bandes = inner.x + w_pre + 14.0;
    let w_bandes = (inner.droite() - x_bandes).max(60.0);
    let col_w = w_bandes / nb_bandes as f32;

    // Courbe de réponse fréquentielle lumineuse subtile derrière les faders
    let grille_f: Vec<f32> = (0..48)
        .map(|i| {
            let t = i as f32 / 47.0;
            20.0 * (20_000.0_f32 / 20.0).powf(t)
        })
        .collect();
    let reponse = courbe_reponse_eq(eq, 48_000, &grille_f);
    let mut pts = Vec::with_capacity(reponse.len());
    for (i, &db) in reponse.iter().enumerate() {
        let t = i as f32 / (reponse.len().saturating_sub(1).max(1)) as f32;
        let x = x_bandes + t * w_bandes;
        let norm = ((db + 12.0) / 24.0).clamp(0.0, 1.0);
        let y = y_faders + h_faders - norm * h_faders;
        pts.push((x, y));
    }
    let c_courbe = if eq.actif {
        Couleur([242, 168, 42, 110])
    } else {
        Couleur([96, 84, 66, 75])
    };
    for seg in pts.windows(2) {
        ligne(img, rep, seg[0].0, seg[0].1, seg[1].0, seg[1].1, c_courbe, 1.8);
    }

    // Peinture d'un fader vertical Golden Hi-Fi (fente noire + graduations + capuchon 3D doré)
    let peindre_col_fader = |toile: &mut Toile,
                             img: &mut Image,
                             zf: Zone,
                             db: f32,
                             lbl: &str,
                             etroit: bool| {
        let cx = zf.x + zf.l * 0.5;
        let rail = Zone::new(cx - 2.2, zf.y + 4.0, 4.4, (zf.h - 8.0).max(16.0));
        // Fente noire creusée + bord haut brillant
        rect_arrondi(img, rep, rail, Couleur([12, 14, 18, 245]), 2.0);
        // Graduations horizontales fines de part et d'autre de la fente (façon `lloyd_1`)
        let demi_grad = if etroit { 4.0 } else { 6.5 };
        for k in 0..=8 {
            let gy = rail.y + (k as f32 / 8.0) * rail.h;
            let l_t = if k == 4 { demi_grad + 2.0 } else { demi_grad };
            let ep = if k == 4 { 1.2 } else { 0.85 };
            ligne(img, rep, cx - 3.6 - l_t, gy, cx - 3.6, gy, c_grad, ep);
            ligne(img, rep, cx + 3.6, gy, cx + 3.6 + l_t, gy, c_grad, ep);
        }
        // Capuchon 3D doré
        let norm = ((db + 12.0) / 24.0).clamp(0.0, 1.0);
        let cy = rail.bas() - norm * rail.h;
        let cw = (zf.l * 0.72).clamp(14.0, 26.0);
        let ch = (cw * 0.68).clamp(11.0, 18.0);
        peindre_tex(
            img,
            rep,
            sprites.capuchon_fader_or,
            Zone::new(cx - cw * 0.5, cy - ch * 0.5, cw, ch),
        );
        // Étiquette fréquence gravée en pied
        if !lbl.is_empty() {
            texte_centre(
                toile,
                img,
                rep,
                lbl,
                Zone::new(zf.x - 4.0, zf.bas() + 2.0, zf.l + 8.0, 12.0),
                if etroit { 6.8 } else { 7.8 },
                &theme.police_mono,
                c_grave,
                densite,
            );
        }
    };

    // Fader PREAMP à gauche
    let z_pre = Zone::new(inner.x, y_faders, w_pre, h_faders);
    geo.piste_preampli = z_pre;
    peindre_col_fader(toile, img, z_pre, eq.preampli_db, "PREAMP", false);

    // Filet vertical de séparation entre PREAMP et les bandes
    let x_sep = z_pre.droite() + 7.0;
    ligne(img, rep, x_sep, y_faders + 2.0, x_sep, y_faders + h_faders - 2.0, c_grad.alpha(0.55), 1.0);

    // Bandes de fréquences
    geo.pistes_bandes = Vec::with_capacity(nb_bandes);
    let etroit = nb_bandes > 12;
    for i in 0..nb_bandes {
        let zf = Zone::new(x_bandes + i as f32 * col_w, y_faders, col_w, h_faders);
        geo.pistes_bandes.push(zf);
        let f = freqs.get(i).copied().unwrap_or(1000.0);
        let lbl = if etroit && i % 2 == 1 {
            String::new()
        } else if f >= 1000.0 {
            let khz = f / 1000.0;
            if (khz - khz.round()).abs() < 0.05 {
                format!("{}kHz", khz.round() as i32)
            } else {
                format!("{khz:.1}k")
            }
        } else {
            format!("{}Hz", f.round() as i32)
        };
        peindre_col_fader(toile, img, zf, gains[i], &lbl, etroit);
    }

    geo
}

// =================================================================================================
// 5. CADRE PLAYLIST GOLDEN HI-FI (VERRE FUMÉ NOIR ENCASTRÉ DANS CHÂSSIS DORÉ / CHROME)
// =================================================================================================

/// Peint le châssis métallique doré/chrome et le verre fumé encastré de la Playlist Golden Hi-Fi.
/// Retourne la zone utile intérieure où peindre les contrôles et les pistes.
pub fn peindre_cadre_playlist_golden_hifi(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    sprites: Option<&JeuSpritesGoldenHifi>,
    densite: f32,
) -> Zone {
    let clair = theme.mode == ModeTheme::Clair;
    if let Some(sp) = sprites {
        peindre_tex(img, rep, sp.plaque_champagne, z);
    } else {
        rect(
            img,
            rep,
            z,
            if clair {
                Couleur([198, 210, 228, 255])
            } else {
                Couleur([186, 166, 130, 255])
            },
        );
    }
    cadre_arrondi(
        img,
        rep,
        z,
        Couleur::TRANSPARENT,
        Couleur([224, 192, 122, 235]),
        1.6,
        5.0,
    );

    // Gravure discrète `BINAMP PLAYLIST` centrée dans le bandeau supérieur métallique
    let h_ent = 16.0;
    texte_centre(
        toile,
        img,
        rep,
        "BINAMP PLAYLIST",
        Zone::new(z.x, z.y + 2.0, z.l, h_ent - 2.0),
        8.2,
        &theme.police_mono,
        if clair {
            Couleur([26, 32, 44, 235])
        } else {
            Couleur([46, 36, 20, 235])
        },
        densite,
    );

    // Fenêtre encastrée en verre noir fumé profond (fidèle au bas de `lloyd_1`)
    let z_verre = Zone::new(
        z.x + 8.0,
        z.y + h_ent + 2.0,
        (z.l - 16.0).max(40.0),
        (z.h - h_ent - 10.0).max(40.0),
    );
    cadre_arrondi(
        img,
        rep,
        z_verre,
        Couleur([7, 9, 13, 255]),
        Couleur([178, 148, 88, 220]),
        1.4,
        4.0,
    );
    z_verre.retrait(5.0)
}

// =================================================================================================
// 6. VARIANTE LÉGÈRE / MINI-BARRE GOLDEN HI-FI
// =================================================================================================

/// Peint la barre légère / compacte du thème **Golden Hi-Fi**.
#[allow(clippy::too_many_arguments)]
pub fn peindre_barre_legere_golden_hifi(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    trame: &TrameAnalyse,
    sprites: Option<&JeuSpritesGoldenHifi>,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieLegere {
    let mut geo = GeometrieLegere::default();
    let clair = theme.mode == ModeTheme::Clair;
    let sur = |zone: Zone| survol.is_some_and(|[x, y]| zone.contient(x, y));
    let en_lecture = d.etat == EtatLecture::EnLecture;

    if let Some(sp) = sprites {
        peindre_tex(img, rep, sp.plaque_champagne, z);
        let z_can = Zone::new(z.x, z.y, (z.h * 1.1).clamp(44.0, 66.0), z.h);
        peindre_tex(img, rep, sp.aile_cannelee, z_can);
    } else {
        rect(
            img,
            rep,
            z,
            if clair {
                Couleur([202, 214, 232, 255])
            } else {
                Couleur([192, 172, 136, 255])
            },
        );
    }
    cadre_arrondi(img, rep, z, Couleur::TRANSPARENT, Couleur([232, 204, 140, 240]), 1.6, 6.0);

    let c_grave = if clair { Couleur([24, 30, 42, 240]) } else { Couleur([42, 32, 18, 240]) };

    // Petit knob à anneau lumineux à gauche
    let r_k = (z.h * 0.34).clamp(12.0, 20.0);
    let cx_k = z.x + r_k + 12.0;
    let cy_k = z.y + z.h * 0.5;
    peindre_anneau_24_segments(
        img,
        rep,
        [cx_k, cy_k],
        r_k * 0.78,
        r_k,
        d.volume,
        d.muet,
        theme.accent,
        0.5,
    );
    if let Some(sp) = sprites {
        let rk = r_k * 0.72;
        peindre_tex(img, rep, sp.gros_knob_or, Zone::new(cx_k - rk, cy_k - rk, rk * 2.0, rk * 2.0));
    }

    // 4 touches métalliques biseautées (|<<, ▶/⏸, ■, >>|)
    let mut cx = cx_k + r_k + 14.0;
    let bh = (z.h - 14.0).clamp(22.0, 30.0);
    let bw = (bh * 1.1).clamp(24.0, 34.0);
    let by = z.y + (z.h - bh) * 0.5;
    for (idx, (ico, act)) in [
        ("prec", false),
        (if en_lecture { "pause" } else { "play" }, en_lecture),
        ("stop", d.etat == EtatLecture::Arrete),
        ("suiv", false),
    ]
    .iter()
    .enumerate()
    {
        let zb = Zone::new(cx, by, bw, bh);
        match idx {
            0 => geo.precedent = zb,
            1 => geo.lecture = zb,
            2 => geo.stop = zb,
            _ => geo.suivant = zb,
        }
        peindre_touche_metallique(img, rep, zb, clair, *act, sur(zb), theme.accent, 3.0);
        peindre_icone_gravee(img, rep, zb, ico, c_grave);
        cx = zb.droite() + 4.0;
    }

    // Bouton retour complet à l'extrême droite + volume horizontal
    let w_ret = 62.0;
    geo.bouton_complet = Zone::new(z.droite() - w_ret - 8.0, by, w_ret, bh);
    peindre_touche_metallique(img, rep, geo.bouton_complet, clair, false, sur(geo.bouton_complet), theme.accent, 3.0);
    texte_centre(toile, img, rep, "COMPLET", geo.bouton_complet, 7.8, &theme.police_mono, c_grave, densite);

    let w_vol = 68.0_f32.min((geo.bouton_complet.x - cx - 140.0).max(0.0));
    let x_fin_ecran = if w_vol >= 42.0 {
        let zv = Zone::new(geo.bouton_complet.x - w_vol - 8.0, by + 4.0, w_vol, bh - 8.0);
        geo.barre_volume = zv;
        cadre_arrondi(img, rep, zv, Couleur([14, 14, 16, 240]), Couleur([174, 146, 92, 220]), 1.0, 3.0);
        let fill = if d.muet { 0.0 } else { d.volume.clamp(0.0, 1.0) };
        rect_arrondi(
            img,
            rep,
            Zone::new(zv.x + 2.0, zv.y + 2.0, ((zv.l - 4.0) * fill).max(2.0), zv.h - 4.0),
            Couleur([242, 198, 108, 245]),
            2.0,
        );
        zv.x - 8.0
    } else {
        geo.bouton_complet.x - 8.0
    };

    // Mini écran noir central (titre + micro-spectre + barre de progression dorée)
    let w_ecr = (x_fin_ecran - cx - 4.0).max(80.0);
    let z_ecr = Zone::new(cx + 4.0, z.y + 5.0, w_ecr, z.h - 10.0);
    cadre_arrondi(img, rep, z_ecr, Couleur([7, 9, 12, 255]), Couleur([178, 148, 88, 220]), 1.2, 4.0);
    geo.zone_titre = Zone::new(z_ecr.x + 6.0, z_ecr.y + 2.0, z_ecr.l - 12.0, 14.0);
    let max_ch = ((geo.zone_titre.l / 5.8).floor() as usize).max(8);
    let lbl = if d.artiste.is_empty() {
        d.titre.to_string()
    } else {
        format!("{} — {}", d.artiste, d.titre)
    };
    texte(
        toile,
        img,
        rep,
        &tronquer(&lbl, max_ch),
        geo.zone_titre.x,
        geo.zone_titre.y + 10.5,
        8.8,
        &theme.police_sans,
        Couleur([248, 240, 220, 245]),
        densite,
    );
    // Mini-spectre dans la moitié droite de l'écran ou barre de progression dessous
    let z_prog = Zone::new(z_ecr.x + 6.0, z_ecr.bas() - 9.0, z_ecr.l - 12.0, 5.0);
    geo.barre_prog = z_prog;
    let prog = if d.duree_sec > 0.1 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    rect_arrondi(img, rep, z_prog, Couleur([34, 30, 24, 240]), 2.0);
    rect_arrondi(
        img,
        rep,
        Zone::new(z_prog.x, z_prog.y, (z_prog.l * prog).max(2.0), z_prog.h),
        Couleur([248, 202, 102, 255]),
        2.0,
    );
    // Micro-barres de spectre segmentées LED au-dessus de la barre de progression
    let z_sp = Zone::new(z_ecr.x + 6.0, z_ecr.y + 16.0, z_ecr.l - 12.0, (z_prog.y - z_ecr.y - 18.0).max(4.0));
    if z_sp.h >= 6.0 {
        let nb = ((z_sp.l / 5.0).floor() as usize).clamp(12, 34);
        let pas = z_sp.l / nb as f32;
        let nb_r = ((z_sp.h / 3.2).floor() as usize).clamp(3, 8);
        let pas_y = z_sp.h / nb_r as f32;
        let dh = (pas_y * 0.65).max(1.4);
        for i in 0..nb {
            let u = i as f32 / (nb.saturating_sub(1).max(1)) as f32;
            let b_idx = ((u * (NB_BANDES - 1) as f32) as usize).min(NB_BANDES - 1);
            let v = (trame.bandes[b_idx] * 1.2).clamp(0.08, 1.0);
            let act = (v * nb_r as f32).round() as usize;
            let x = z_sp.x + i as f32 * pas;
            let dl = (pas * 0.70).max(2.0);
            for r in 0..act {
                let y = z_sp.bas() - (r + 1) as f32 * pas_y;
                let vn = r as f32 / (nb_r.saturating_sub(1).max(1)) as f32;
                rect(img, rep, Zone::new(x, y, dl, dh), couleur_spectre_golden(u, vn));
            }
        }
    }

    // Garde l'usage propre si besoin
    let _ = (BudgetGraphique::Equilibre, cadre);
    geo
}

// =================================================================================================
// 7. PRIMITIVES COMMUNES DES RACKS FX GOLDEN HI-FI (FAÇADE, POTARDS, BOÎTIERS ENCASTRÉS)
// =================================================================================================

/// Peint la façade métallique d'un rack FX Golden Hi-Fi (`plaque_champagne`, aile gauche cannelée
/// discrète sur les racks larges, double chanfrein doré) et retourne la zone intérieure utile.
fn peindre_facade_rack_golden(
    img: &mut Image,
    rep: u32,
    clair: bool,
    z: Zone,
    sprites: &JeuSpritesGoldenHifi,
    avec_aile: bool,
) -> Zone {
    peindre_tex(img, rep, sprites.plaque_champagne, z);

    let w_aile = if avec_aile && z.l >= 280.0 {
        (z.l * 0.036).clamp(11.0, 18.0).round()
    } else {
        0.0
    };
    if w_aile > 0.0 {
        let z_aile = Zone::new(z.x + 1.5, z.y + 1.5, w_aile, (z.h - 3.0).max(2.0));
        peindre_tex(img, rep, sprites.aile_cannelee, z_aile);
        ligne(
            img,
            rep,
            z_aile.droite(),
            z.y + 3.0,
            z_aile.droite(),
            z.bas() - 3.0,
            if clair {
                Couleur([146, 114, 52, 220])
            } else {
                Couleur([82, 62, 32, 220])
            },
            1.2,
        );
        ligne(
            img,
            rep,
            z_aile.droite() + 1.2,
            z.y + 3.0,
            z_aile.droite() + 1.2,
            z.bas() - 3.0,
            Couleur([255, 244, 210, if clair { 150 } else { 115 }]),
            0.9,
        );
    }

    // Double filet doré périphérique (biseau externe brillant + filet gravé interne)
    let c_or_ext = if clair {
        Couleur([184, 146, 72, 240])
    } else {
        Couleur([240, 216, 162, 232])
    };
    let c_or_int = if clair {
        Couleur([255, 248, 228, 165])
    } else {
        Couleur([126, 98, 52, 185])
    };
    cadre_arrondi(img, rep, z, Couleur::TRANSPARENT, c_or_ext, 1.6, 5.0);
    cadre_arrondi(img, rep, z.retrait(2.3), Couleur::TRANSPARENT, c_or_int, 0.85, 3.6);

    let x_deb = z.x + w_aile + 8.0;
    Zone::new(
        x_deb,
        z.y + 6.0,
        (z.droite() - 8.0 - x_deb).max(80.0),
        (z.h - 12.0).max(40.0),
    )
}

/// Peint un boîtier écran noir encastré biseauté or (pour VU-mètre, courbe DYN, goniomètre, tonalité).
fn peindre_boitier_ecran_golden(
    img: &mut Image,
    rep: u32,
    clair: bool,
    z: Zone,
    avec_bloc_brosse: Option<&JeuSpritesGoldenHifi>,
    rayon: f32,
) {
    if z.l < 8.0 || z.h < 8.0 {
        return;
    }
    // Chanfrein d'encastrement creusé dans le métal
    rect_arrondi(
        img,
        rep,
        Zone::new(z.x - 1.2, z.y - 1.2, z.l + 2.4, z.h + 2.4),
        Couleur([18, 14, 8, if clair { 110 } else { 190 }]),
        rayon + 1.2,
    );
    if let Some(sp) = avec_bloc_brosse {
        peindre_tex(img, rep, sp.bloc_noir_brosse, z);
        cadre_arrondi(
            img,
            rep,
            z,
            Couleur::TRANSPARENT,
            if clair {
                Couleur([178, 142, 74, 240])
            } else {
                Couleur([218, 184, 114, 235])
            },
            1.4,
            rayon,
        );
    } else {
        cadre_arrondi(
            img,
            rep,
            z,
            Couleur([7, 9, 13, 255]),
            if clair {
                Couleur([178, 142, 74, 240])
            } else {
                Couleur([218, 184, 114, 235])
            },
            1.4,
            rayon,
        );
    }
    // Fin filet intérieur lumineux
    cadre_arrondi(
        img,
        rep,
        z.retrait(1.8),
        Couleur::TRANSPARENT,
        Couleur([255, 238, 192, 42]),
        0.75,
        (rayon - 1.0).max(0.8),
    );
}

/// Peint un séparateur gravé vertical doré sur la façade champagne/chrome.
fn peindre_separateur_grave_v(img: &mut Image, rep: u32, x: f32, y0: f32, y1: f32, clair: bool) {
    if y1 <= y0 + 6.0 {
        return;
    }
    ligne(
        img,
        rep,
        x,
        y0,
        x,
        y1,
        if clair {
            Couleur([112, 92, 54, 125])
        } else {
            Couleur([68, 52, 26, 150])
        },
        1.0,
    );
    ligne(
        img,
        rep,
        x + 1.1,
        y0,
        x + 1.1,
        y1,
        Couleur([255, 246, 218, if clair { 140 } else { 95 }]),
        0.85,
    );
}

/// Peint un potentiomètre Golden Hi-Fi (`gros_knob_or` ou `petit_knob_molete`) avec anneau LED
/// segmenté ambre/or, repère gravé net, étiquette supérieure et valeur chiffrée gravée dessous.
#[allow(clippy::too_many_arguments)]
fn peindre_potard_golden(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    sprites: &JeuSpritesGoldenHifi,
    z: Zone,
    nom: &str,
    valeur: &str,
    norm: f32,
    neutre: Option<f32>,
    grand: bool,
    actif: bool,
    survol: bool,
    densite: f32,
) {
    if z.l < 26.0 || z.h < 34.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let h_lbl = if z.h < 62.0 { 9.5 } else { 10.5 };
    let h_val = if z.h < 62.0 { 9.5 } else { 10.5 };
    let h_zone = (z.h - h_lbl - h_val - 4.0).max(14.0);
    let serre = h_zone < 42.0;
    let r_max = (z.l * 0.44).min(h_zone * if serre { 0.42 } else { 0.47 });
    let r_ext = r_max.clamp(10.0, if grand { 32.0 } else { 21.0 });
    let ep_anneau = if grand {
        (r_ext * 0.21).clamp(3.2, 6.0)
    } else {
        (r_ext * 0.20).clamp(2.2, 4.0)
    };
    let r_int = (r_ext - ep_anneau).max(6.5);
    let r_knob = (r_int - 1.2).max(6.0);

    let cx = z.x + z.l * 0.5;
    let cy = z.y + z.h * 0.5;
    let marge_txt = if serre { 1.0 } else { 2.4 };
    let y_lbl = (cy - r_ext - h_lbl - marge_txt).max(z.y);
    let y_val = (cy + r_ext + marge_txt).min(z.bas() - h_val);

    // Puits sombre circulaire biseauté derrière l'anneau LED
    img.disque(
        Disque::plein(
            [cx, cy],
            r_ext + 1.8,
            Couleur([24, 18, 10, if clair { 155 } else { 195 }]),
            rep,
        ),
        Melange::Normal,
    );
    if survol {
        img.disque(
            Disque::plein([cx, cy], r_ext + 3.4, theme.accent.alpha(0.32), rep),
            Melange::Normal,
        );
    }

    // Anneau segmenté lumineux 270° (20 segments sur gros knob, 15 sur petit)
    let nb_seg = if grand { 20usize } else { 15usize };
    let a_min = 135.0_f32.to_radians();
    let a_span = 270.0_f32.to_radians();
    let n_norm = norm.clamp(0.0, 1.0);
    let (t_lo, t_hi) = match neutre {
        Some(n0) => (n0.min(n_norm), n0.max(n_norm)),
        None => (0.0, n_norm),
    };
    let c_led_on = melanger(Couleur([255, 224, 134, 255]), theme.accent, 0.45);
    let c_led_off = Couleur([76, 62, 42, 135]);
    let ep_seg = if grand { 2.1 } else { 1.5 };

    for i in 0..nb_seg {
        let t = i as f32 / (nb_seg - 1) as f32;
        let ang = a_min + t * a_span;
        let (sa, ca) = ang.sin_cos();
        let x0 = cx + ca * r_int;
        let y0 = cy + sa * r_int;
        let x1 = cx + ca * r_ext;
        let y1 = cy + sa * r_ext;
        let allume = actif
            && if neutre.is_some() {
                t >= t_lo - 0.025 && t <= t_hi + 0.025 && (t_hi - t_lo) > 0.015
            } else {
                t <= n_norm + 0.015 && n_norm > 0.01
            };
        if allume {
            if theme.glow_accent > 0.1 {
                ligne(
                    img,
                    rep,
                    x0,
                    y0,
                    x1,
                    y1,
                    theme.accent.alpha(0.28 * theme.glow_accent),
                    ep_seg + 2.2,
                );
            }
            ligne(img, rep, x0, y0, x1, y1, c_led_on, ep_seg);
        } else {
            ligne(img, rep, x0, y0, x1, y1, c_led_off, ep_seg * 0.8);
        }
    }

    // Sprite PBR du potentiomètre doré
    let tex = if grand {
        sprites.gros_knob_or
    } else {
        sprites.petit_knob_molete
    };
    let z_k = Zone::new(cx - r_knob, cy - r_knob, r_knob * 2.0, r_knob * 2.0);
    peindre_tex(img, rep, tex, z_k);

    // Repère angulaire gravé net sur la face du knob
    let ang_v = a_min + n_norm * a_span;
    let (sa, ca) = ang_v.sin_cos();
    let r_deb = r_knob * 0.22;
    let r_fin = r_knob * 0.70;
    let c_rep = if survol {
        Couleur([255, 236, 174, 255])
    } else {
        Couleur([26, 18, 10, 240])
    };
    ligne(
        img,
        rep,
        cx + ca * r_deb,
        cy + sa * r_deb,
        cx + ca * r_fin,
        cy + sa * r_fin,
        Couleur([255, 248, 224, 95]),
        if grand { 2.8 } else { 2.2 },
    );
    ligne(
        img,
        rep,
        cx + ca * r_deb,
        cy + sa * r_deb,
        cx + ca * r_fin,
        cy + sa * r_fin,
        c_rep,
        if grand { 2.0 } else { 1.5 },
    );

    // Étiquette supérieure et valeur inférieure gravées sur la plaque
    let c_encre = if clair {
        Couleur([20, 26, 38, 245])
    } else {
        Couleur([36, 26, 12, 245])
    };
    let c_encre_val = if survol {
        if clair {
            Couleur([146, 94, 18, 255])
        } else {
            Couleur([18, 12, 4, 255])
        }
    } else if actif {
        c_encre
    } else {
        c_encre.alpha(0.65)
    };
    texte_centre(
        toile,
        img,
        rep,
        nom,
        Zone::new(z.x - 4.0, y_lbl, z.l + 8.0, h_lbl),
        if z.l >= 56.0 { 7.5 } else { 6.6 },
        &theme.police_mono,
        if actif { c_encre } else { c_encre.alpha(0.68) },
        densite,
    );
    texte_centre(
        toile,
        img,
        rep,
        valeur,
        Zone::new(z.x - 4.0, y_val, z.l + 8.0, h_val),
        if z.l >= 56.0 { 7.2 } else { 6.5 },
        &theme.police_mono,
        c_encre_val,
        densite,
    );
}

// =================================================================================================
// 8. COMPRESSEUR GOLDEN HI-FI (FAÇADE OR CHAMPAGNE / CHROME, VU-MÈTRE AMBRE & COURBE DYN)
// =================================================================================================

/// Peint le VU-mètre analogique de réduction de gain Golden Hi-Fi :
/// boîtier noir biseauté or, cadran rétroéclairé ambre/champagne chaud, graduations et aiguille fine.
#[allow(clippy::too_many_arguments)]
fn peindre_vu_metre_golden(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    sprites: &JeuSpritesGoldenHifi,
    z: Zone,
    reduction_gain_db: f32,
    actif: bool,
    densite: f32,
) {
    let clair = theme.mode == ModeTheme::Clair;
    peindre_boitier_ecran_golden(img, rep, clair, z, None, 4.0);
    let ri = z.retrait(3.5);
    if ri.l < 36.0 || ri.h < 22.0 {
        return;
    }

    // Cadran rétroéclairé ambre/champagne chaud lorsque actif, bronze sombre sinon
    let c_cadran = if actif {
        Couleur([244, 214, 148, 255])
    } else {
        Couleur([46, 38, 26, 255])
    };
    let c_cadran_bord = if actif {
        Couleur([188, 142, 66, 255])
    } else {
        Couleur([28, 22, 16, 255])
    };
    cadre_arrondi(img, rep, ri, c_cadran, c_cadran_bord, 1.0, 2.5);
    if actif {
        // Douce lueur de rétroéclairage tungstène au centre haut du cadran
        img.disque(
            Disque::plein(
                [ri.x + ri.l * 0.5, ri.y + ri.h * 0.25],
                ri.l.max(ri.h) * 0.58,
                Couleur([255, 246, 210, 120]),
                rep,
            )
            .degrade(
                Couleur([255, 246, 210, 130]),
                Couleur::TRANSPARENT,
                [0.0, 0.0],
                1.6,
            ),
            Melange::Normal,
        );
    }

    let c_encre = if actif {
        Couleur([38, 26, 12, 240])
    } else {
        Couleur([170, 152, 120, 180])
    };
    let c_corail = Couleur([210, 56, 42, 255]);

    // Pivot centré en bas + arc gradué (-20 dB à gauche → 0 dB à droite)
    let cx = ri.x + ri.l * 0.5;
    let y_pied_bande = ri.bas() - 10.0;
    let h_cadran_utile = (y_pied_bande - ri.y - 2.0).max(16.0);
    let pivot_y = y_pied_bande + h_cadran_utile * 0.42;
    let r_arc = (h_cadran_utile * 1.10).min(ri.l * 0.54);
    let a_gauche = -126.0_f32.to_radians();
    let a_droite = -54.0_f32.to_radians();

    for s in 0..16 {
        let f0 = s as f32 / 16.0;
        let f1 = (s + 1) as f32 / 16.0;
        let a0 = a_gauche + f0 * (a_droite - a_gauche);
        let a1 = a_gauche + f1 * (a_droite - a_gauche);
        let c = if f0 < 0.36 { c_corail } else { c_encre };
        ligne(
            img,
            rep,
            cx + r_arc * a0.cos(),
            pivot_y + r_arc * a0.sin(),
            cx + r_arc * a1.cos(),
            pivot_y + r_arc * a1.sin(),
            c,
            1.4,
        );
    }

    // Graduations (-20, -10, -5, 0)
    for &(db, frac) in &[("-20", 0.0_f32), ("-10", 0.5), ("-5", 0.75), ("0", 1.0)] {
        let a = a_gauche + frac * (a_droite - a_gauche);
        let c_t = if frac < 0.4 { c_corail } else { c_encre };
        ligne(
            img,
            rep,
            cx + (r_arc - 2.8) * a.cos(),
            pivot_y + (r_arc - 2.8) * a.sin(),
            cx + (r_arc + 2.4) * a.cos(),
            pivot_y + (r_arc + 2.4) * a.sin(),
            c_t,
            1.1,
        );
        if ri.l >= 96.0 && ri.h >= 46.0 {
            let r_txt = (r_arc - 10.5).max(8.0);
            let tx = cx + r_txt * a.cos() - 7.0;
            let ty = (pivot_y + r_txt * a.sin() + 2.0).min(y_pied_bande - 2.0);
            texte(
                toile,
                img,
                rep,
                db,
                tx,
                ty,
                6.3,
                &theme.police_mono,
                c_t,
                densite,
            );
        }
    }

    // Aiguille fine réactive strictement bornée à l'intérieur du cadran + ombre portée
    let gr = if actif { reduction_gain_db.abs().clamp(0.0, 20.0) } else { 0.0 };
    let frac_aig = 1.0 - (gr / 20.0);
    let ang = a_gauche + frac_aig * (a_droite - a_gauche);
    let r_tip = (r_arc + 1.8).min((pivot_y - (ri.y + 3.0)) / (-ang.sin()).max(0.25));
    let r_base_bord = (pivot_y - (ri.bas() - 2.5)) / (-ang.sin()).max(0.25);
    let r_base = r_base_bord.max(r_arc * 0.22).min(r_tip - 4.0);
    let p0 = [cx + r_base * ang.cos(), pivot_y + r_base * ang.sin()];
    let p1 = [cx + r_tip * ang.cos(), pivot_y + r_tip * ang.sin()];
    ligne(
        img,
        rep,
        p0[0] + 1.1,
        p0[1] + 1.2,
        p1[0] + 1.1,
        p1[1] + 1.2,
        Couleur([38, 24, 10, 68]),
        2.0,
    );
    ligne(
        img,
        rep,
        p0[0],
        p0[1],
        p1[0],
        p1[1],
        if actif {
            Couleur([24, 16, 8, 250])
        } else {
            Couleur([198, 168, 110, 210])
        },
        1.55,
    );
    // Petit cabochon de pivot discret en pied centré du cadran
    img.disque(
        Disque::plein([cx, ri.bas() - 1.5], 3.2, Couleur([34, 24, 12, 220]), rep),
        Melange::Normal,
    );

    // Libellé GR en pied de cadran
    let y_pied = ri.bas() - 2.0;
    texte(
        toile,
        img,
        rep,
        "VU · GR",
        ri.x + 3.0,
        y_pied,
        6.6,
        &theme.police_mono,
        c_encre,
        densite,
    );
    let val_gr = if gr >= 0.1 {
        format!("-{gr:.1}dB")
    } else {
        "0.0dB".to_string()
    };
    texte_droite(
        toile,
        img,
        rep,
        &val_gr,
        ri.droite() - 3.0,
        y_pied,
        6.8,
        &theme.police_mono,
        if gr > 3.0 { c_corail } else { c_encre },
        densite,
    );

    // Voile de vitre très léger sur le cadran
    peindre_sprite_teinte(img, rep, sprites.verre_ecran, ri, Couleur([255, 255, 255, 110]));
}

/// Peint le mini-écran noir biseauté or de courbe de transfert du Compresseur Golden Hi-Fi.
#[allow(clippy::too_many_arguments)]
fn peindre_courbe_golden(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    sprites: &JeuSpritesGoldenHifi,
    z: Zone,
    comp: &ReglageCompresseur,
    actif: bool,
    densite: f32,
) {
    let clair = theme.mode == ModeTheme::Clair;
    peindre_boitier_ecran_golden(img, rep, clair, z, None, 4.0);
    let ri = z.retrait(4.5);
    if ri.l < 28.0 || ri.h < 20.0 {
        return;
    }

    // Grille 4×4 bronze très discrète
    let c_grille = Couleur([58, 48, 30, 145]);
    for i in 1..4 {
        let f = i as f32 / 4.0;
        let gx = ri.x + ri.l * f;
        let gy = ri.y + ri.h * f;
        ligne(img, rep, gx, ri.y, gx, ri.bas(), c_grille, 0.85);
        ligne(img, rep, ri.x, gy, ri.droite(), gy, c_grille, 0.85);
    }

    // Diagonale de référence 1:1
    ligne(
        img,
        rep,
        ri.x,
        ri.bas(),
        ri.droite(),
        ri.y,
        Couleur([116, 98, 66, 155]),
        0.9,
    );

    let c_courbe = if actif {
        melanger(Couleur([255, 206, 92, 255]), theme.accent, 0.35)
    } else {
        Couleur([132, 122, 102, 185])
    };

    // Repère vertical du seuil
    let f_seuil = ((comp.seuil_db + 48.0) / 48.0).clamp(0.0, 1.0);
    let x_seuil = ri.x + ri.l * f_seuil;
    ligne(img, rep, x_seuil, ri.y, x_seuil, ri.bas(), c_courbe.alpha(0.35), 1.0);

    // Courbe entrée → sortie (-48..0 dB)
    const N: usize = 24;
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=N {
        let fx = i as f32 / N as f32;
        let in_db = -48.0 + fx * 48.0;
        let out_db = courbe_compresseur(comp, in_db).clamp(-48.0, 0.0);
        let fy = ((out_db + 48.0) / 48.0).clamp(0.0, 1.0);
        let px = ri.x + ri.l * fx;
        let py = ri.bas() - ri.h * fy;
        if let Some((lx, ly)) = prev {
            if actif && theme.glow_accent > 0.1 {
                ligne(img, rep, lx, ly, px, py, c_courbe.alpha(0.26), 3.6);
            }
            ligne(img, rep, lx, ly, px, py, c_courbe, 1.8);
        }
        prev = Some((px, py));
    }

    // Point brillant sur le seuil
    let out_seuil = courbe_compresseur(comp, comp.seuil_db).clamp(-48.0, 0.0);
    let y_seuil = ri.bas() - ri.h * ((out_seuil + 48.0) / 48.0).clamp(0.0, 1.0);
    if actif {
        img.disque(
            Disque::plein([x_seuil, y_seuil], 5.0, c_courbe.alpha(0.28), rep),
            Melange::Normal,
        );
    }
    img.disque(Disque::plein([x_seuil, y_seuil], 2.5, Couleur([255, 242, 196, 255]), rep), Melange::Normal);

    texte(
        toile,
        img,
        rep,
        "DYN",
        ri.x + 2.0,
        ri.y + 7.5,
        6.5,
        &theme.police_mono,
        Couleur([216, 184, 118, 220]),
        densite,
    );
    peindre_sprite_teinte(img, rep, sprites.verre_ecran, z.retrait(1.5), Couleur([255, 255, 255, 130]));
}

/// Peint le rack Compresseur du thème **Golden Hi-Fi** :
/// façade or champagne / chrome à double filet doré et aile cannelée, 6 touches presets dorées,
/// 2 gros knobs `gros_knob_or` (SEUIL, GAIN), 4 petits knobs `petit_knob_molete` (ATTAQ., RELÂCH.,
/// KNEE, MIX), colonne de poussoirs métalliques dorés RATIO (20/12/8/4), VU-mètre GR ambre chaud
/// et courbe de transfert encastrés.
#[allow(clippy::too_many_arguments)]
pub fn peindre_compresseur_golden_hifi(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    effets: &ReglageEffets,
    reduction_gain_db: f32,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometrieEffets,
    sprites: &JeuSpritesGoldenHifi,
) {
    let clair = theme.mode == ModeTheme::Clair;
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let ri = peindre_facade_rack_golden(img, rep, clair, z, sprites, true);
    let c = &effets.compresseur;
    let actif = c.actif;

    let c_grave = if clair {
        Couleur([22, 28, 40, 245])
    } else {
        Couleur([38, 28, 14, 245])
    };

    // 1. Rangée supérieure des 6 préréglages en touches métalliques dorées biseautées
    let h_pre = 18.0;
    let gap_p = 3.5;
    let nb_p = PresetCompresseur::TOUS.len();
    let bw_p = ((ri.l - (nb_p as f32 - 1.0) * gap_p) / nb_p as f32).max(24.0);
    for (i, preset) in PresetCompresseur::TOUS.into_iter().enumerate() {
        let zp = Zone::new(ri.x + i as f32 * (bw_p + gap_p), ri.y, bw_p, h_pre);
        geo.comp_presets[i] = (zp, preset);
        let sel = c.preset == Some(preset);
        let lbl = if bw_p < 46.0 {
            match preset {
                PresetCompresseur::Neutre => "NEUT.",
                PresetCompresseur::Limiteur => "LIM.",
                autre => autre.etiquette(),
            }
        } else {
            preset.etiquette()
        };
        peindre_touche_metallique(img, rep, zp, clair, sel, sur(zp), theme.accent, 3.0);
        let z_txt = if sel {
            Zone::new(zp.x, zp.y - 1.0, zp.l, zp.h - 2.0)
        } else {
            zp
        };
        texte_centre(
            toile,
            img,
            rep,
            lbl,
            z_txt,
            if bw_p >= 56.0 { 7.4 } else { 6.6 },
            &theme.police_mono,
            c_grave,
            densite,
        );
    }

    // 2. Corps adaptatif Portrait ou Paysage
    let y_corps_brut = ri.y + h_pre + 6.0;
    let h_corps_brut = (ri.bas() - y_corps_brut).max(46.0);
    let mode_portrait = (ri.h > ri.l * 0.92 || ri.l < 330.0) && h_corps_brut >= 176.0;

    let (z_seuil, z_gain, petits_zones, z_ratio, z_vu, z_courbe, sep_x1, sep_x2) = if mode_portrait {
        let h_tot = h_corps_brut.min(350.0);
        let y0 = y_corps_brut + (h_corps_brut - h_tot) * 0.5;
        let h_mes = (h_tot * 0.30).clamp(54.0, 92.0);
        let w_vu = ((ri.l - 6.0) * 0.54).floor();
        let w_cb = (ri.l - 6.0 - w_vu).max(52.0);
        let z_vu = Zone::new(ri.x, y0, w_vu, h_mes);
        let z_courbe = Some(Zone::new(z_vu.droite() + 6.0, y0, w_cb, h_mes));

        let y1 = z_vu.bas() + 8.0;
        let h_gros = ((h_tot - h_mes - 16.0) * 0.44).clamp(64.0, 98.0);
        let w_demi = ((ri.l - 8.0) * 0.5).floor();
        let z_seuil = Zone::new(ri.x, y1, w_demi, h_gros);
        let z_gain = Zone::new(ri.x + w_demi + 8.0, y1, w_demi, h_gros);

        let y2 = z_seuil.bas() + 6.0;
        let h_bas = (y0 + h_tot - y2).clamp(72.0, 126.0);
        let w_rat = (ri.l * 0.24).clamp(44.0, 66.0);
        let w_p_tot = (ri.l - w_rat - 8.0).max(80.0);
        let w_col = ((w_p_tot - 4.0) * 0.5).floor();
        let h_demi_p = ((h_bas - 4.0) * 0.5).max(34.0);
        let p_zones = [
            Zone::new(ri.x, y2, w_col, h_demi_p),
            Zone::new(ri.x, y2 + h_demi_p + 4.0, w_col, h_demi_p),
            Zone::new(ri.x + w_col + 4.0, y2, w_col, h_demi_p),
            Zone::new(ri.x + w_col + 4.0, y2 + h_demi_p + 4.0, w_col, h_demi_p),
        ];
        let z_ratio = Zone::new(ri.droite() - w_rat, y2, w_rat, h_bas.min(118.0));
        (z_seuil, z_gain, p_zones, z_ratio, z_vu, z_courbe, None, None)
    } else {
        let h_corps = h_corps_brut.min(188.0);
        let y_corps = y_corps_brut + (h_corps_brut - h_corps) * 0.5;
        let compact = ri.l < 420.0;

        let w_mes = (ri.l * if compact { 0.27 } else { 0.30 }).clamp(88.0, 260.0);
        let w_ratio = (ri.l * 0.10).clamp(42.0, 74.0);
        let w_rest = (ri.l - w_mes - w_ratio - 26.0).max(120.0);
        let w_gros = (w_rest * 0.27).clamp(44.0, 128.0);
        let w_col_petit = ((w_rest - 2.0 * w_gros - 14.0) * 0.5).clamp(34.0, 102.0);
        let w_gauche_tot = 2.0 * w_gros + 2.0 * w_col_petit + w_ratio + 26.0;
        let espace_libre = (ri.l - w_mes - w_gauche_tot).max(0.0);
        let pad_g = (espace_libre * 0.28).round();

        let x_seuil = ri.x + pad_g;
        let x_gain = x_seuil + w_gros + 4.0;
        let sep1 = x_gain + w_gros + 5.0;
        let x_col1 = sep1 + 6.0;
        let x_col2 = x_col1 + w_col_petit + 4.0;
        let x_ratio = (x_col2 + w_col_petit + 7.0).min(ri.droite() - w_mes - w_ratio - 9.0);
        let sep2 = ri.droite() - w_mes - 5.0;
        let x_mes = ri.droite() - w_mes;

        let z_seuil = Zone::new(x_seuil, y_corps, w_gros, h_corps);
        let z_gain = Zone::new(x_gain, y_corps, w_gros, h_corps);
        let h_demi = ((h_corps - 3.0) * 0.5).max(34.0);
        let p_zones = [
            Zone::new(x_col1, y_corps, w_col_petit, h_demi),
            Zone::new(x_col1, y_corps + h_demi + 3.0, w_col_petit, h_demi),
            Zone::new(x_col2, y_corps, w_col_petit, h_demi),
            Zone::new(x_col2, y_corps + h_demi + 3.0, w_col_petit, h_demi),
        ];
        let h_rat = h_corps.min(134.0);
        let z_ratio = Zone::new(x_ratio, y_corps + (h_corps - h_rat) * 0.5, w_ratio, h_rat);

        let (z_vu, z_courbe) = if h_corps >= 108.0 {
            let h_vu = ((h_corps - 5.0) * 0.52).clamp(46.0, 88.0).round();
            let h_cb = (h_corps - h_vu - 5.0).max(40.0);
            (
                Zone::new(x_mes, y_corps, w_mes, h_vu),
                Some(Zone::new(x_mes, y_corps + h_vu + 5.0, w_mes, h_cb)),
            )
        } else if w_mes >= 148.0 {
            let w_v = ((w_mes - 4.0) * 0.55).round();
            let w_c = (w_mes - 4.0 - w_v).max(46.0);
            (
                Zone::new(x_mes, y_corps, w_v, h_corps),
                Some(Zone::new(x_mes + w_v + 4.0, y_corps, w_c, h_corps)),
            )
        } else {
            (Zone::new(x_mes, y_corps, w_mes, h_corps), None)
        };
        (
            z_seuil,
            z_gain,
            p_zones,
            z_ratio,
            z_vu,
            z_courbe,
            Some((sep1, y_corps + 4.0, y_corps + h_corps - 4.0)),
            Some((sep2, y_corps + 4.0, y_corps + h_corps - 4.0)),
        )
    };

    if let Some((sx, y0, y1)) = sep_x1 {
        peindre_separateur_grave_v(img, rep, sx, y0, y1, clair);
    }
    if let Some((sx, y0, y1)) = sep_x2 {
        peindre_separateur_grave_v(img, rep, sx, y0, y1, clair);
    }

    // 3. Gros potentiomètres dorés SEUIL et GAIN
    peindre_potard_golden(
        toile,
        img,
        rep,
        theme,
        sprites,
        z_seuil,
        "SEUIL",
        &format!("{:+.0} dB", c.seuil_db),
        valeur_norm_effet(effets, CurseurEffetActif::CompSeuil),
        None,
        true,
        actif,
        sur(z_seuil),
        densite,
    );
    geo.curseurs.push((z_seuil, CurseurEffetActif::CompSeuil));

    peindre_potard_golden(
        toile,
        img,
        rep,
        theme,
        sprites,
        z_gain,
        "GAIN",
        &format!("{:+.1} dB", c.gain_db),
        valeur_norm_effet(effets, CurseurEffetActif::CompGain),
        Some(12.0 / 36.0),
        true,
        actif,
        sur(z_gain),
        densite,
    );
    geo.curseurs.push((z_gain, CurseurEffetActif::CompGain));

    // 4. Quatre petits potentiomètres moletés dorés (ATTAQ., RELÂCH., KNEE, MIX)
    let att_txt = if c.attaque_ms < 10.0 {
        format!("{:.1}ms", c.attaque_ms)
    } else {
        format!("{:.0}ms", c.attaque_ms)
    };
    let petits: &[(Zone, &str, String, CurseurEffetActif)] = &[
        (petits_zones[0], "ATTAQ.", att_txt, CurseurEffetActif::CompAttaque),
        (
            petits_zones[1],
            "RELÂCH.",
            format!("{:.0}ms", c.relachement_ms),
            CurseurEffetActif::CompRelachement,
        ),
        (
            petits_zones[2],
            "KNEE",
            format!("{:.0}dB", c.knee_db),
            CurseurEffetActif::CompKnee,
        ),
        (
            petits_zones[3],
            "MIX",
            format!("{:.0}%", c.mix * 100.0),
            CurseurEffetActif::CompMix,
        ),
    ];
    for (zk, nom, val, cur) in petits {
        peindre_potard_golden(
            toile,
            img,
            rep,
            theme,
            sprites,
            *zk,
            nom,
            val,
            valeur_norm_effet(effets, *cur),
            None,
            false,
            actif,
            sur(*zk),
            densite,
        );
        geo.curseurs.push((*zk, *cur));
    }

    // 5. Colonne RATIO en poussoirs métalliques dorés biseautés (avec barre LED ambre sur actif)
    texte_centre(
        toile,
        img,
        rep,
        "RATIO",
        Zone::new(z_ratio.x - 4.0, z_ratio.y, z_ratio.l + 8.0, 10.5),
        7.0,
        &theme.police_mono,
        if actif { c_grave } else { c_grave.alpha(0.68) },
        densite,
    );
    let ratios = [20.0_f32, 12.0, 8.0, 4.0];
    let y_r0 = z_ratio.y + 12.0;
    let h_r_dispo = (z_ratio.h - 24.0).max(36.0);
    let h_btn_r = ((h_r_dispo - 9.0) / 4.0).max(8.0);
    let idx_sel = ratios
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| ((*a - c.ratio).abs()).total_cmp(&((*b - c.ratio).abs())))
        .map(|(i, _)| i)
        .unwrap_or(3);
    for (i, &r_val) in ratios.iter().enumerate() {
        let yr = y_r0 + i as f32 * (h_btn_r + 3.0);
        let z_touche = Zone::new(z_ratio.x + 2.0, yr, (z_ratio.l - 4.0).max(20.0), h_btn_r);
        let enfonce = i == idx_sel && actif;
        peindre_touche_metallique(
            img,
            rep,
            z_touche,
            clair,
            enfonce,
            sur(z_touche),
            theme.accent,
            2.5,
        );
        let lbl_r = if r_val >= 19.5 {
            "20:1".to_string()
        } else {
            format!("{:.0}:1", r_val)
        };
        let z_tr = if enfonce {
            Zone::new(z_touche.x, z_touche.y - 1.0, z_touche.l, z_touche.h - 1.5)
        } else {
            z_touche
        };
        texte_centre(
            toile,
            img,
            rep,
            &lbl_r,
            z_tr,
            6.8,
            &theme.police_mono,
            c_grave,
            densite,
        );
    }
    let ratio_bas = if c.ratio >= 19.5 {
        "∞:1".to_string()
    } else {
        format!("{:.1}:1", c.ratio)
    };
    texte_centre(
        toile,
        img,
        rep,
        &ratio_bas,
        Zone::new(z_ratio.x - 4.0, z_ratio.bas() - 10.5, z_ratio.l + 8.0, 10.5),
        6.8,
        &theme.police_mono,
        if actif { c_grave } else { c_grave.alpha(0.68) },
        densite,
    );
    geo.curseurs.push((z_ratio, CurseurEffetActif::CompRatio));

    // 6. VU-mètre GR ambre chaud + mini-écran courbe de transfert
    peindre_vu_metre_golden(
        toile,
        img,
        rep,
        theme,
        sprites,
        z_vu,
        reduction_gain_db,
        actif,
        densite,
    );
    if let Some(zc) = z_courbe {
        peindre_courbe_golden(toile, img, rep, theme, sprites, zc, c, actif, densite);
    }
}

// =================================================================================================
// 9. IMAGERIE STÉRÉO GOLDEN HI-FI (BLOC NOIR BROSSÉ, GONIOMÈTRE DORÉ-MENTHE & 3 KNOBS DORÉS)
// =================================================================================================

/// Peint le rack Imagerie Stéréo du thème **Golden Hi-Fi** :
/// façade `plaque_champagne` à double chanfrein doré, bloc encastré `bloc_noir_brosse` portant le
/// goniomètre Lissajous (trace doré-menthe chaud sur `verre_ecran`) + corrélateur de phase à
/// segments LED, et 3 potentiomètres dorés (`gros_knob_or` pour LARGEUR, `petit_knob_molete` pour
/// MONO GRAVES et ESPACE).
#[allow(clippy::too_many_arguments)]
pub fn peindre_spatial_golden_hifi(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    effets: &ReglageEffets,
    trame: Option<&TrameAnalyse>,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometrieEffets,
    sprites: &JeuSpritesGoldenHifi,
) {
    let clair = theme.mode == ModeTheme::Clair;
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let ri = peindre_facade_rack_golden(img, rep, clair, z, sprites, true);
    let sp = &effets.spatial;
    let actif = sp.actif;

    let portrait = (ri.h > ri.l * 0.92 || ri.l < 290.0) && ri.h >= 145.0;
    let (z_bloc, z_knobs, sep_x) = if portrait {
        let h_tot = ri.h.min(310.0);
        let y0 = ri.y + (ri.h - h_tot) * 0.5;
        let h_g = (h_tot * 0.50).min(ri.l * 0.72).clamp(74.0, 156.0);
        let w_g = ri.l.min(h_g * 1.55);
        let zg = Zone::new(ri.x + (ri.l - w_g) * 0.5, y0, w_g, h_g);
        let zk = Zone::new(ri.x, zg.bas() + 8.0, ri.l, (y0 + h_tot - zg.bas() - 8.0).max(62.0));
        (zg, zk, None)
    } else {
        let h_eff = ri.h.min(176.0);
        let y0 = ri.y + (ri.h - h_eff) * 0.5;
        let w_g = (ri.l * 0.38).clamp(84.0, 194.0);
        let zg = Zone::new(ri.x, y0, w_g, h_eff);
        let sx = zg.droite() + 6.0;
        let x_k = sx + 7.0;
        let zk = Zone::new(x_k, y0, (ri.droite() - x_k).max(90.0), h_eff);
        (zg, zk, Some((sx, y0 + 4.0, y0 + h_eff - 4.0)))
    };

    if let Some((sx, y0, y1)) = sep_x {
        peindre_separateur_grave_v(img, rep, sx, y0, y1, clair);
    }

    // 1. Bloc encastré noir anodisé brossé (goniomètre Lissajous + corrélateur LED)
    peindre_boitier_ecran_golden(img, rep, clair, z_bloc, Some(sprites), 4.5);
    let in_b = z_bloc.retrait(5.0);
    let h_corr = 16.0;
    let z_scope = Zone::new(in_b.x, in_b.y, in_b.l, (in_b.h - h_corr - 5.0).max(30.0));
    let z_corr = Zone::new(in_b.x, z_scope.bas() + 5.0, in_b.l, h_corr);

    // Vitre noire du goniomètre
    cadre_arrondi(
        img,
        rep,
        z_scope,
        Couleur([5, 7, 10, 255]),
        Couleur([148, 122, 72, 185]),
        1.0,
        3.0,
    );
    let rs = z_scope.retrait(4.0);
    if rs.l > 22.0 && rs.h > 22.0 {
        let cx = rs.x + rs.l * 0.5;
        let cy = rs.y + rs.h * 0.5;
        let r = (rs.l.min(rs.h) * 0.46).max(10.0);

        // Cercle de référence & axes dorés très discrets
        img.disque(
            Disque::plein([cx, cy], r, Couleur::TRANSPARENT, rep).lisere(
                Couleur([128, 106, 66, 90]),
                0.9,
                0.0,
                0.0,
                0.0,
            ),
            Melange::Normal,
        );
        let c_axe = Couleur([126, 106, 68, 115]);
        ligne(img, rep, cx, cy - r, cx, cy + r, c_axe, 0.9);
        ligne(img, rep, cx - r, cy, cx + r, cy, c_axe, 0.9);
        let d45 = r * std::f32::consts::FRAC_1_SQRT_2;
        ligne(img, rep, cx - d45, cy - d45, cx + d45, cy + d45, c_axe.alpha(0.65), 0.85);
        ligne(img, rep, cx + d45, cy - d45, cx - d45, cy + d45, c_axe.alpha(0.65), 0.85);

        let c_rep = Couleur([212, 182, 118, 210]);
        texte(toile, img, rep, "G", rs.x + 1.5, rs.y + 7.0, 6.6, &theme.police_mono, c_rep, densite);
        texte(
            toile,
            img,
            rep,
            "D",
            rs.droite() - 6.5,
            rs.y + 7.0,
            6.6,
            &theme.police_mono,
            c_rep,
            densite,
        );

        // Nuage/trace Lissajous doré-menthe chaud
        if let Some(t) = trame {
            let pas = 3;
            let mut prev: Option<(f32, f32)> = None;
            let n_ech = t.oscillo_g.len().min(t.oscillo_d.len());
            for i in (0..n_ech).step_by(pas) {
                let g = t.oscillo_g[i];
                let d = t.oscillo_d[i];
                let mid = (g + d) * 0.5;
                let side = (d - g) * 0.5;
                let px = cx + (side * r * 1.15).clamp(-r, r);
                let py = cy - (mid * r * 1.15).clamp(-r, r);
                if let Some((lx, ly)) = prev {
                    let c_seg = if actif {
                        let mix_side = (side.abs() * 1.7).clamp(0.0, 1.0);
                        melanger(
                            Couleur([252, 206, 98, 230]),
                            Couleur([114, 236, 178, 235]),
                            mix_side,
                        )
                    } else {
                        Couleur([148, 138, 118, 145])
                    };
                    if actif && theme.glow_accent > 0.1 {
                        ligne(img, rep, lx, ly, px, py, c_seg.alpha(0.24), 3.0);
                    }
                    ligne(img, rep, lx, ly, px, py, c_seg, 1.25);
                }
                prev = Some((px, py));
            }
        }
    }
    peindre_sprite_teinte(img, rep, sprites.verre_ecran, z_scope.retrait(1.0), Couleur([255, 255, 255, 135]));

    // Corrélateur de phase en segments LED (-1 .. 0 .. +1)
    cadre_arrondi(
        img,
        rep,
        z_corr,
        Couleur([6, 8, 12, 255]),
        Couleur([148, 122, 72, 185]),
        1.0,
        2.5,
    );
    let rc = z_corr.retrait(2.5);
    if rc.l > 36.0 && rc.h > 6.0 {
        let marge_lbl = 15.0;
        let z_segs = Zone::new(
            rc.x + marge_lbl,
            rc.y + 1.5,
            (rc.l - 2.0 * marge_lbl).max(18.0),
            (rc.h - 3.0).max(4.0),
        );
        let corr = trame.map(|t| t.correlation_stereo).unwrap_or(1.0).clamp(-1.0, 1.0);
        let nb_seg = 15usize;
        let mid_idx = nb_seg / 2; // 7
        let pas = z_segs.l / nb_seg as f32;
        let seg_w = (pas * 0.72).max(1.8);
        let idx_val = (((corr + 1.0) * 0.5) * (nb_seg - 1) as f32).round() as usize;
        let lo = mid_idx.min(idx_val);
        let hi = mid_idx.max(idx_val);

        for i in 0..nb_seg {
            let sx = z_segs.x + i as f32 * pas + (pas - seg_w) * 0.5;
            let allume = i >= lo && i <= hi;
            let c_base = if i < mid_idx {
                Couleur([246, 98, 66, 255]) // corail hors-phase
            } else if i <= mid_idx + 2 {
                Couleur([250, 198, 86, 255]) // or-ambre
            } else {
                Couleur([114, 236, 178, 255]) // vert menthe en phase
            };
            let col = if allume {
                if actif { c_base } else { c_base.alpha(0.55) }
            } else {
                Couleur([38, 34, 28, 145])
            };
            let zs = Zone::new(sx, z_segs.y, seg_w, z_segs.h);
            if allume && actif && theme.glow_accent > 0.1 {
                rect(
                    img,
                    rep,
                    Zone::new(zs.x - 0.8, zs.y - 0.8, zs.l + 1.6, zs.h + 1.6),
                    c_base.alpha(0.24),
                );
            }
            rect(img, rep, zs, col);
        }
        let c_lb = Couleur([212, 186, 128, 220]);
        texte(toile, img, rep, "-1", rc.x + 1.0, rc.bas() - 2.0, 6.4, &theme.police_mono, c_lb, densite);
        texte_droite(
            toile,
            img,
            rep,
            "+1",
            rc.droite() - 1.0,
            rc.bas() - 2.0,
            6.4,
            &theme.police_mono,
            c_lb,
            densite,
        );
    }

    // 2. Trois potentiomètres dorés (LARGEUR en gros knob, MONO GRAV. & ESPACE en petits knobs)
    let mono_txt = if sp.mono_basses_hz < 1.0 {
        "OFF".to_string()
    } else {
        format!("{:.0} Hz", sp.mono_basses_hz)
    };
    let w_larg = (z_knobs.l * 0.38).max(44.0);
    let w_petit = ((z_knobs.l - w_larg - 8.0) * 0.5).max(34.0);
    let z_larg = Zone::new(z_knobs.x, z_knobs.y, w_larg, z_knobs.h);
    let z_mono = Zone::new(z_larg.droite() + 4.0, z_knobs.y, w_petit, z_knobs.h);
    let z_esp = Zone::new(z_mono.droite() + 4.0, z_knobs.y, w_petit, z_knobs.h);

    peindre_potard_golden(
        toile,
        img,
        rep,
        theme,
        sprites,
        z_larg,
        "LARGEUR",
        &format!("{:.0}%", sp.largeur * 100.0),
        valeur_norm_effet(effets, CurseurEffetActif::SpatialLargeur),
        Some(0.5),
        true,
        actif,
        sur(z_larg),
        densite,
    );
    geo.curseurs.push((z_larg, CurseurEffetActif::SpatialLargeur));

    peindre_potard_golden(
        toile,
        img,
        rep,
        theme,
        sprites,
        z_mono,
        "MONO GRAV.",
        &mono_txt,
        valeur_norm_effet(effets, CurseurEffetActif::SpatialMonoBasses),
        None,
        false,
        actif,
        sur(z_mono),
        densite,
    );
    geo.curseurs.push((z_mono, CurseurEffetActif::SpatialMonoBasses));

    peindre_potard_golden(
        toile,
        img,
        rep,
        theme,
        sprites,
        z_esp,
        "ESPACE",
        &format!("{:.0}%", sp.espace * 100.0),
        valeur_norm_effet(effets, CurseurEffetActif::SpatialEspace),
        None,
        false,
        actif,
        sur(z_esp),
        densite,
    );
    geo.curseurs.push((z_esp, CurseurEffetActif::SpatialEspace));
}

// =================================================================================================
// 10. TONALITÉ GOLDEN HI-FI (GRAND AFFICHEUR VERRE NOIR BISEAUTÉ OR, ACCORDEUR LED & CHROMAGRAMME)
// =================================================================================================

/// Peint le rack Tonalité du thème **Golden Hi-Fi** :
/// façade `plaque_champagne` à double filet doré et grand afficheur central encastré en verre noir
/// biseauté or (tonalité globale en doré lumineux, note fondamentale, accordeur LED à segments
/// chauds corail → ambre → vert menthe, et chromagramme 12 demi-tons en colonnettes micro-LED).
#[allow(clippy::too_many_arguments)]
pub fn peindre_tonalite_golden_hifi(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: Option<&TrameAnalyse>,
    survol: Option<[f32; 2]>,
    densite: f32,
    sprites: &JeuSpritesGoldenHifi,
) -> GeometrieTonalite {
    let mut geo = GeometrieTonalite::default();
    let clair = theme.mode == ModeTheme::Clair;
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let ri = peindre_facade_rack_golden(img, rep, clair, z, sprites, true);

    // Grand afficheur central encastré en verre noir biseauté or
    peindre_boitier_ecran_golden(img, rep, clair, ri, None, 4.5);
    let ecran = ri.retrait(6.0);
    if ecran.l < 70.0 || ecran.h < 42.0 {
        return geo;
    }

    let c_or_vif = Couleur([255, 224, 138, 255]);
    let c_or_doux = Couleur([218, 184, 114, 225]);
    let c_ivoire = Couleur([250, 244, 228, 248]);
    let c_ambre = Couleur([252, 168, 56, 255]);
    let c_corail = Couleur([248, 98, 62, 255]);
    let c_menthe = Couleur([114, 236, 178, 255]);
    let c_filet = Couleur([148, 122, 74, 145]);

    let compact = ecran.h < 108.0;
    let portrait = ecran.l < 270.0 && ecran.h >= 136.0;
    let gap = if compact { 5.0 } else { 7.0 };
    let h_chroma = if compact { 32.0 } else { (ecran.h * 0.36).clamp(38.0, 56.0) };
    let h_haut = (ecran.h - h_chroma - gap - 2.0).max(34.0);

    let (z_ton, z_note) = if portrait {
        let h_b = ((h_haut - gap) * 0.50).floor();
        (
            Zone::new(ecran.x, ecran.y, ecran.l, h_b),
            Zone::new(ecran.x, ecran.y + h_b + gap, ecran.l, (h_haut - gap - h_b).max(30.0)),
        )
    } else {
        let w_g = ((ecran.l - gap) * 0.48).round().max(58.0);
        let w_d = (ecran.l - gap - w_g).max(58.0);
        (
            Zone::new(ecran.x, ecran.y, w_g, h_haut),
            Zone::new(ecran.x + w_g + gap, ecran.y, w_d, h_haut),
        )
    };
    let y_sep_h = ecran.y + h_haut + gap * 0.5;
    let z_chroma = Zone::new(ecran.x, y_sep_h + gap * 0.5, ecran.l, (ecran.bas() - y_sep_h - gap * 0.5).max(24.0));

    // Filets intérieurs dorés séparant les zones de l'afficheur
    ligne(img, rep, ecran.x, y_sep_h, ecran.droite(), y_sep_h, c_filet, 0.9);
    if !portrait {
        let x_sep = z_ton.droite() + gap * 0.5;
        ligne(img, rep, x_sep, ecran.y, x_sep, y_sep_h - 3.0, c_filet, 0.9);
    } else {
        let y_sep_p = z_ton.bas() + gap * 0.5;
        ligne(img, rep, ecran.x, y_sep_p, ecran.droite(), y_sep_p, c_filet, 0.9);
    }

    // 1. Bloc Tonalité globale + bouton métallique doré RAZ
    texte(
        toile,
        img,
        rep,
        if z_ton.l >= 168.0 { "TONALITÉ DU MORCEAU" } else { "TONALITÉ" },
        z_ton.x,
        z_ton.y + 7.5,
        7.2,
        &theme.police_mono,
        c_or_doux,
        densite,
    );

    let w_raz = 34.0;
    let h_raz = 15.0;
    let z_raz = Zone::new(z_ton.droite() - w_raz, z_ton.y - 1.0, w_raz, h_raz);
    geo.bouton_raz = z_raz;
    peindre_touche_metallique(img, rep, z_raz, clair, false, sur(z_raz), theme.accent, 2.5);
    texte_centre(
        toile,
        img,
        rep,
        "RAZ",
        z_raz,
        7.0,
        &theme.police_mono,
        if clair { Couleur([22, 28, 40, 245]) } else { Couleur([38, 28, 14, 245]) },
        densite,
    );

    if let Some(ton) = trame.and_then(|t| t.tonalite_morceau) {
        let nom_fr = ton.libelle_fr();
        let nom_intl = ton.libelle_intl();
        let rel = ton.relative_fr();
        let pct = (ton.confiance * 100.0).round() as u32;
        let taille_p = if compact || z_ton.l < 150.0 { 13.5 } else { 17.5 };
        let y_nom = z_ton.y + if compact { 21.0 } else { 29.0 };
        texte(
            toile,
            img,
            rep,
            &nom_fr,
            z_ton.x,
            y_nom,
            taille_p,
            &theme.police_sans,
            c_or_vif,
            densite,
        );
        let y_sub = y_nom + if compact { 12.0 } else { 14.5 };
        if y_sub <= z_ton.bas() - 7.0 {
            let info = if z_ton.l >= 150.0 {
                format!("{nom_intl} · rel. {rel} · {pct}%")
            } else {
                format!("{nom_intl} · {pct}%")
            };
            texte(
                toile,
                img,
                rep,
                &info,
                z_ton.x,
                y_sub,
                7.6,
                &theme.police_mono,
                c_ivoire.alpha(0.76),
                densite,
            );
        }
        // Barre de confiance en micro-LED dorées → menthe en bas du bloc tonalité
        if z_ton.h >= 44.0 {
            let z_conf = Zone::new(z_ton.x, z_ton.bas() - 5.5, z_ton.l, 4.5);
            let nb_c = ((z_conf.l / 6.0).floor() as usize).clamp(8, 24);
            let pas_c = z_conf.l / nb_c as f32;
            let seg_l = (pas_c * 0.72).max(2.0);
            let act_c = (ton.confiance.clamp(0.0, 1.0) * nb_c as f32).round() as usize;
            for i in 0..nb_c {
                let u = i as f32 / (nb_c.saturating_sub(1).max(1)) as f32;
                let col = if i < act_c {
                    melanger(c_or_vif, c_menthe, u)
                } else {
                    Couleur([38, 34, 28, 130])
                };
                rect(img, rep, Zone::new(z_conf.x + i as f32 * pas_c, z_conf.y, seg_l, z_conf.h), col);
            }
        }
    } else {
        texte_centre(
            toile,
            img,
            rep,
            "ANALYSE EN COURS…",
            Zone::new(z_ton.x, z_ton.y + 14.0, z_ton.l, (z_ton.h - 14.0).max(12.0)),
            8.2,
            &theme.police_mono,
            c_or_doux.alpha(0.78),
            densite,
        );
    }

    // 2. Bloc Note fondamentale + Accordeur LED à segments chauds (corail → ambre → vert menthe)
    texte(
        toile,
        img,
        rep,
        if z_note.l >= 148.0 {
            "FONDAMENTALE · INSTANT T"
        } else {
            "FONDAMENTALE"
        },
        z_note.x,
        z_note.y + 7.5,
        7.2,
        &theme.police_mono,
        c_ambre,
        densite,
    );
    let note = trame.and_then(|t| t.note_instantanee);
    if let Some(n) = note {
        let fr = n.libelle_fr();
        let intl = n.libelle_intl();
        let taille_n = if compact || z_note.l < 150.0 { 13.5 } else { 17.5 };
        let y_nom = z_note.y + if compact { 21.0 } else { 29.0 };
        texte(
            toile,
            img,
            rep,
            &fr,
            z_note.x,
            y_nom,
            taille_n,
            &theme.police_sans,
            c_ivoire,
            densite,
        );
        let det = format!("{intl} · {:.1} Hz · {:+.0}c", n.freq_hz, n.cents);
        if z_note.l >= 120.0 {
            texte_droite(
                toile,
                img,
                rep,
                &det,
                z_note.droite(),
                y_nom - 1.5,
                7.6,
                &theme.police_mono,
                c_or_doux,
                densite,
            );
        }
    } else {
        texte(
            toile,
            img,
            rep,
            "—",
            z_note.x,
            z_note.y + if compact { 21.0 } else { 28.0 },
            14.0,
            &theme.police_mono,
            c_or_doux.alpha(0.7),
            densite,
        );
    }

    // Accordeur LED à 15 segments chauds en pied du bloc fondamentale
    let h_acc = if compact { 9.0 } else { 11.5 };
    let z_acc = Zone::new(z_note.x, z_note.bas() - h_acc, z_note.l, h_acc);
    cadre_arrondi(
        img,
        rep,
        z_acc,
        Couleur([10, 12, 16, 255]),
        Couleur([96, 78, 46, 175]),
        0.9,
        2.0,
    );
    let ra = z_acc.retrait(2.0);
    if ra.l > 28.0 && ra.h > 3.0 {
        let nb_seg = 15usize;
        let centre_i = nb_seg / 2;
        let pas_a = ra.l / nb_seg as f32;
        let seg_w = (pas_a * 0.74).max(1.8);
        let idx_act = note.map(|n| {
            let t = ((n.cents + 50.0) / 100.0).clamp(0.0, 1.0);
            (t * (nb_seg - 1) as f32).round() as usize
        });
        for i in 0..nb_seg {
            let dist = (i as i32 - centre_i as i32).abs();
            let c_seg = if dist == 0 {
                c_menthe
            } else if dist <= 2 {
                c_or_vif
            } else if dist <= 4 {
                c_ambre
            } else {
                c_corail
            };
            let actif_i = idx_act == Some(i);
            let voisin = idx_act.is_some_and(|a| (a as i32 - i as i32).abs() == 1);
            let sx = ra.x + i as f32 * pas_a + (pas_a - seg_w) * 0.5;
            let zs = Zone::new(sx, ra.y, seg_w, ra.h);
            if actif_i {
                if theme.glow_accent > 0.1 {
                    rect(
                        img,
                        rep,
                        Zone::new(zs.x - 1.2, zs.y - 1.0, zs.l + 2.4, zs.h + 2.0),
                        c_seg.alpha(0.32),
                    );
                }
                rect(img, rep, zs, c_seg);
            } else if voisin {
                rect(img, rep, zs, c_seg.alpha(0.45));
            } else if dist == 0 {
                rect(img, rep, zs, c_menthe.alpha(0.24));
            } else {
                rect(img, rep, zs, Couleur([36, 32, 26, 150]));
            }
        }
    }

    // 3. Chromagramme 12 demi-tons en colonnettes micro-LED (or / ambre / menthe)
    let chroma = trame.map(|t| t.chroma).unwrap_or([0.0; 12]);
    let tonalite = trame.and_then(|t| t.tonalite_morceau);
    let note_active = note.map(|n| n.classe as usize);
    let gap_c = 2.5;
    let w_col = ((z_chroma.l - 11.0 * gap_c) / 12.0).max(4.0);
    let h_lbl = 11.0;
    let h_bars = (z_chroma.h - h_lbl - 2.0).max(8.0);
    let nb_r = ((h_bars / 4.0).floor() as usize).clamp(4, 10);
    let pas_y = h_bars / nb_r as f32;
    let dot_h = (pas_y * 0.68).clamp(1.6, 3.2);

    for i in 0..12 {
        let x = z_chroma.x + i as f32 * (w_col + gap_c);
        let val = chroma[i].clamp(0.0, 1.0);
        let dans_gamme = tonalite.is_some_and(|t| t.est_dans_gamme(i as u8));
        let est_tonique = tonalite.is_some_and(|t| (t.tonique as usize) == i);
        let est_note = note_active == Some(i);

        let actives = (val * nb_r as f32).round() as usize;
        let actives = if actives == 0 && (est_note || est_tonique) { 1 } else { actives };

        for r in 0..nb_r {
            let y = z_chroma.y + h_bars - (r + 1) as f32 * pas_y + (pas_y - dot_h) * 0.5;
            let v_n = r as f32 / (nb_r.saturating_sub(1).max(1)) as f32;
            let z_dot = Zone::new(x, y, w_col, dot_h);
            if r < actives {
                let col = if est_note {
                    melanger(c_ambre, c_corail, v_n * 0.65)
                } else if est_tonique {
                    melanger(c_or_vif, c_menthe, 0.45 + v_n * 0.55)
                } else if dans_gamme {
                    melanger(c_or_vif, c_ambre, v_n * 0.45)
                } else {
                    Couleur([146, 128, 94, 170])
                };
                if (est_note || est_tonique) && theme.glow_accent > 0.1 {
                    rect(
                        img,
                        rep,
                        Zone::new(z_dot.x - 0.6, z_dot.y - 0.5, z_dot.l + 1.2, z_dot.h + 1.0),
                        col.alpha(0.22),
                    );
                }
                rect(img, rep, z_dot, col);
            } else {
                let c_off = if est_tonique {
                    Couleur([28, 46, 38, 125])
                } else if dans_gamme {
                    Couleur([40, 34, 24, 115])
                } else {
                    Couleur([24, 22, 20, 95])
                };
                rect(img, rep, z_dot, c_off);
            }
        }

        let etiq = if w_col >= 22.0 {
            NOTES_FR[i]
        } else {
            NOTES_INTL[i]
        };
        let c_lbl = if est_note {
            c_ambre
        } else if est_tonique {
            c_menthe
        } else if dans_gamme {
            c_or_vif
        } else {
            c_or_doux.alpha(0.58)
        };
        texte_centre(
            toile,
            img,
            rep,
            etiq,
            Zone::new(x - 1.0, z_chroma.y + h_bars + 1.5, w_col + 2.0, h_lbl),
            if w_col >= 26.0 { 7.4 } else { 6.6 },
            &theme.police_mono,
            c_lbl,
            densite,
        );
    }

    // Voile de verre subtil uniquement sur le bas (chromagramme) et sans obscurcir le bouton RAZ
    peindre_sprite_teinte(
        img,
        rep,
        sprites.verre_ecran,
        z_chroma,
        Couleur([255, 255, 255, 85]),
    );
    geo
}
