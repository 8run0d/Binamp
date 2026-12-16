//! Génération procédurale PBR (rendu basé sur la physique) des matériaux, commandes et
//! afficheurs photoréalistes du thème Hi-Fi, ainsi qu'une police matricielle pixel LED 5×7.
//!
//! Chaque texture et sprite est calculé une seule fois au chargement (ou au changement de
//! climat Sombre/Clair) avec normales de surface, anisotropie métallique radiale, occlusion
//! ambiante et ombres portées douces.

use crate::dessin::Zone;
use crate::theme::ModeTheme;
use std::f32::consts::{PI, TAU};
use toile::{Couleur, FormatTexture, Image, Texture, Toile, Vignette};

/// Source pixels RGBA de la jaquette de la piste courante, incrustée dans les façades PBR en `FullTheme`.
#[derive(Clone, Copy)]
pub struct SourceJaquette<'a> {
    pub rgba: &'a [u8],
    pub largeur: u32,
    pub hauteur: u32,
}

/// Échantillonnage bilinéaire propre d'une jaquette RGBA normalisée dans `(0.0..=1.0, 0.0..=1.0)`.
#[inline]
fn echantillonner_jaquette(src: SourceJaquette<'_>, u: f32, v: f32) -> [f32; 3] {
    let l = src.largeur.max(1) as usize;
    let h = src.hauteur.max(1) as usize;
    if src.rgba.len() < l * h * 4 {
        return [0.25, 0.25, 0.28];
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

/// Banque complète de textures et sprites photoréalistes du thème Hi-Fi.
#[derive(Clone, Copy, Debug)]
pub struct JeuSpritesHifi {
    pub mode: ModeTheme,
    /// Vrai lorsque la jaquette de la piste courante est directement incrustée dans les façades PBR.
    pub a_jaquette: bool,
    /// Aile gauche guillochée diamant façon Marantz CD 70.
    pub aile_marantz_g: Texture,
    /// Aile droite guillochée diamant façon Marantz CD 70.
    pub aile_marantz_d: Texture,
    /// Façade centrale lisse microbillée Marantz CD 70.
    pub plaque_marantz: Texture,
    /// Gros potentiomètre cylindrique de volume (façon Marantz PM6007, anisotropie radiale).
    pub knob_marantz_vol: Texture,
    /// Petit potentiomètre de panoramique (façon PHONES LEVEL du Marantz CD 70).
    pub knob_marantz_pan: Texture,
    /// Gros bouton rond encastré dans son puits biseauté (bouton Ouvrir sur l'aile droite).
    pub bouton_marantz_gros: Texture,
    /// Petit bouton rond encastré (commandes de façade CD 70).
    pub bouton_marantz_petit: Texture,
    /// Façade aluminium brossé horizontal façon BRIK Equalizer Stage.
    pub facade_brik: Texture,
    /// Capuchon de fader cubique 3D à rainure centrale et ombre portée (façon BRIK).
    pub fader_brik: Texture,
    /// Gros potentiomètre cylindrique en aluminium massif (préampli à droite du BRIK).
    pub knob_brik_pre: Texture,
    /// Façade rack 19" anodisée brossée façon Universal Audio 1176LN.
    pub facade_1176: Texture,
    /// Gros knob bakélite flûté à capuchon aluminium tourné (1176LN).
    pub knob_1176_grand: Texture,
    /// Petit knob bakélite à capuchon aluminium tourné (Attaque/Relâchement 1176LN).
    pub knob_1176_petit: Texture,
    /// VU-mètre analogique vintage rétroéclairé crème/ambre dans son boîtier biseauté (1176LN).
    pub vu_1176: Texture,
    /// Façade anodisée bleu-ardoise façon module série 500 (Sound Skulptor).
    pub facade_rack500: Texture,
    /// Potentiomètre série 500 rouge studio (Largeur / Seuil).
    pub knob_skulptor_rouge: Texture,
    /// Potentiomètre série 500 noir à capuchon métal (Espace / Mono graves).
    pub knob_skulptor_noir: Texture,
    /// Vis cruciforme (Phillips) 3D réaliste dans son fraisage.
    pub vis_cruciforme: Texture,
    /// Voile de verre CRT bombé (vignettage doux de bord, reflet vitreux haut-droit et scanlines).
    pub crt_verre: Texture,
    /// Banque dédiée du thème Golden Hi-Fi (chargée uniquement lorsque ce thème est actif).
    pub golden: Option<crate::golden_hifi::JeuSpritesGoldenHifi>,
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
fn melanger_sur_px(buf: &mut [u8], w: usize, x: i32, y: i32, h: usize, r: f32, g: f32, b: f32, a: f32) {
    if x < 0 || y < 0 || x as usize >= w || y as usize >= h || a <= 0.001 {
        return;
    }
    let i = (y as usize * w + x as usize) * 4;
    let a_c = a.clamp(0.0, 1.0);
    let inv = 1.0 - a_c;
    let dr = buf[i] as f32 / 255.0;
    let dg = buf[i + 1] as f32 / 255.0;
    let db = buf[i + 2] as f32 / 255.0;
    let da = buf[i + 3] as f32 / 255.0;
    buf[i] = to_u8(r * a_c + dr * inv);
    buf[i + 1] = to_u8(g * a_c + dg * inv);
    buf[i + 2] = to_u8(b * a_c + db * inv);
    buf[i + 3] = to_u8((a_c + da * inv).min(1.0));
}

/// Génère une aile guillochée diamant façon Marantz CD 70 (gauche ou droite).
/// Le relief en vagues soyeuses de facettes losanges douces s'estompe vers le bord externe
/// arrondi et reçoit l'ombre portée de la façade centrale flottante sur son bord intérieur.
/// Génère une aile latérale guillochée diamant Marantz CD 70 (256×256) avec normales 3D et spéculaire.
/// Lorsque `jaquette` est fournie (`FullTheme`), l'image de la piste est échantillonnée et réellement
/// déformée optiquement par la normale 3D de chaque facette diamant, puis illuminée par les reflets.
fn pixels_aile_marantz(clair: bool, cote_droit: bool, jaquette: Option<SourceJaquette<'_>>) -> Vec<u8> {
    let w = 256usize;
    let h = 256usize;
    let mut buf = vec![0u8; w * h * 4];

    let hauteur_diamant = |u: f32, v: f32| -> f32 {
        // u_int = 0 au bord extérieur, 1 contre la façade centrale
        let u_int = if cote_droit { 1.0 - u } else { u };
        // Enveloppe soyeuse : fondu progressif vers le bord extérieur arrondi et les bords haut/bas
        let env_x = smoothstep(0.06, 0.42, u_int) * (1.0 - 0.18 * smoothstep(0.86, 1.0, u_int));
        let env_y = 0.55 + 0.45 * (1.0 - ((v - 0.5) * 2.0).powi(2)).clamp(0.0, 1.0);
        // Déformation radiale subtile en éventail centrée sur le bouton/knob de l'aile
        let cx = if cote_droit { 0.48 } else { 0.52 };
        let dx = u - cx;
        let dy = v - 0.5;
        let dist = (dx * dx + dy * dy).sqrt();
        // Atténuation douce juste sous le centre du bouton/knob
        let creux_centre = smoothstep(0.16, 0.36, dist);
        // Vraie grille de losanges inclinés à 45° en quinconce (coordonnées diagonales u±v)
        let warp = 1.0 + 0.14 * (dist * 4.5).sin();
        let pd = (u * 8.2 * warp) + (v * 7.4);
        let qd = (u * 8.2 * warp) - (v * 7.4);
        let fx = (pd - pd.floor()) - 0.5;
        let fy = (qd - qd.floor()) - 0.5;
        // Cuvette losange soyeuse (profil cosinus² doux sans arête vive)
        let d2 = (fx * fx + fy * fy) * 2.6;
        let cuvette = (1.0 - d2).max(0.0);
        let fossette = -(cuvette * cuvette);
        // Grande onde radiale douce caractéristique du guillochage Marantz CD 70
        let vague = (dist * 9.5 - 0.7).cos() * 0.22;
        (fossette * 0.78 + vague * 0.22) * env_x * env_y * (0.30 + 0.70 * creux_centre)
    };

    let (base_r, base_g, base_b) = if clair {
        (0.790_f32, 0.796, 0.806)
    } else {
        (0.175_f32, 0.181, 0.194)
    };
    let eps = 1.5 / 256.0;

    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let u_int = if cote_droit { 1.0 - u } else { u };

            // Normales douces par différences finies
            let h_c = hauteur_diamant(u, v);
            let hx = (hauteur_diamant((u + eps).min(1.0), v) - h_c) / eps;
            let hy = (hauteur_diamant(u, (v + eps).min(1.0)) - h_c) / eps;
            let echelle_n = if clair { 0.032 } else { 0.044 };
            let mut nx = -hx * echelle_n;
            let mut ny = -hy * echelle_n;
            // Courbure cylindrique satinée vers le bord extérieur
            let bord_ext = 1.0 - smoothstep(0.0, 0.28, u_int);
            nx += (if cote_droit { 0.34 } else { -0.34 }) * bord_ext;
            let nz = 1.0_f32;
            let inv_l = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
            nx *= inv_l;
            ny *= inv_l;
            let nz = nz * inv_l;

            // Éclairage studio diffus + reflet rasant soyeux (fidèle au CD 70)
            let l1 = (nx * -0.36 + ny * -0.56 + nz * 0.74).clamp(0.0, 1.0);
            let l2 = (nx * 0.40 + ny * -0.22 + nz * 0.89).clamp(0.0, 1.0);
            let h1 = (nx * -0.18 + ny * -0.32 + nz * 0.93).clamp(0.0, 1.0);
            let spec = h1.powf(14.0) * if clair { 0.13 } else { 0.16 };

            // Reflet de bande horizontale douce (plus clair en haut et en bas, satiné au milieu)
            let studio_y = 1.06 - 0.14 * v + 0.10 * (1.0 - ((v - 0.14) * 3.8).abs()).clamp(0.0, 1.0);
            let grain = (bruit_01(x as u32, y as u32, 0x1101) - 0.5) * if clair { 0.012 } else { 0.010 };

            // Ombre portée douce de la façade centrale flottante sur le bord intérieur de l'aile
            let ombre_facade = 1.0 - smoothstep(0.82, 1.0, u_int) * if clair { 0.28 } else { 0.54 };
            let ar_haut = (1.0 - smoothstep(0.0, 0.025, v)) * if clair { 0.14 } else { 0.12 };
            let ar_bas = (1.0 - smoothstep(0.0, 0.03, 1.0 - v)) * if clair { 0.11 } else { 0.14 };

            let lum = (0.54 + 0.36 * l1 + 0.22 * l2) * studio_y * ombre_facade;
            let (surf_r, surf_g, surf_b, mul_spec) = if let Some(src) = jaquette {
                // Tranche continue gauche (0.00..0.16) ou droite (0.84..1.00) de la jaquette,
                // réellement déformée par les normales 3D des facettes diamant guillochées.
                let u_base = if cote_droit {
                    0.84 + u * 0.16
                } else {
                    u * 0.16
                };
                let v_base = 0.16 + v * 0.68;
                let u_def = (u_base + nx * 0.095).clamp(0.0, 1.0);
                let v_def = (v_base + ny * 0.175).clamp(0.0, 1.0);
                let [jr, jg, jb] = echantillonner_jaquette(src, u_def, v_def);
                if clair {
                    (0.28 + 0.66 * jr, 0.28 + 0.66 * jg, 0.28 + 0.66 * jb, 1.30)
                } else {
                    (0.10 + 0.74 * jr, 0.10 + 0.74 * jg, 0.10 + 0.74 * jb, 1.60)
                }
            } else {
                (base_r, base_g, base_b, 1.0)
            };
            let r = (surf_r * lum + spec * mul_spec + ar_haut - ar_bas + grain).clamp(0.0, 1.0);
            let g = (surf_g * lum + spec * mul_spec + ar_haut - ar_bas + grain).clamp(0.0, 1.0);
            let b = (surf_b * lum + spec * mul_spec * 1.02 + ar_haut - ar_bas + grain).clamp(0.0, 1.0);
            poser_px(&mut buf, w, x, y, r, g, b, 1.0);
        }
    }
    buf
}

/// Génère la façade centrale lisse microbillée du Marantz CD 70 (Noir mat profond ou Argent clair).
/// Lorsque `jaquette` est fournie (`FullTheme`), la tranche centrale de l'image passe directement
/// sous tous les boutons et autour de l'écran OLED en continuité exacte avec les deux ailes diamant.
fn pixels_plaque_marantz(clair: bool, jaquette: Option<SourceJaquette<'_>>) -> Vec<u8> {
    let w = 256usize;
    let h = 128usize;
    let mut buf = vec![0u8; w * h * 4];
    let (br, bg, bb) = if clair {
        (0.855_f32, 0.862, 0.870)
    } else {
        (0.118_f32, 0.123, 0.133)
    };
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let grad_y = 1.04 - 0.11 * v;
        let ar_haut = (1.0 - smoothstep(0.0, 0.028, v)) * if clair { 0.12 } else { 0.11 };
        let ar_bas = (1.0 - smoothstep(0.0, 0.035, 1.0 - v)) * if clair { 0.09 } else { 0.10 };
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            // Très légère lumière centrale de studio
            let centre_x = 1.0 + (1.0 - ((u - 0.5) * 2.0).powi(2)) * if clair { 0.035 } else { 0.045 };
            // Fin microbillage anodisé
            let micro = (bruit_01(x as u32, y as u32, 0x2202) - 0.5) * if clair { 0.015 } else { 0.012 };
            let (sr, sg, sb) = if let Some(src) = jaquette {
                // Tranche centrale continue [0.15..0.85] × [0.16..0.84], alignée avec les deux ailes
                let u_j = 0.15 + u * 0.70;
                let v_j = 0.16 + v * 0.68;
                let [jr, jg, jb] = echantillonner_jaquette(src, u_j, v_j);
                if clair {
                    (0.36 + 0.54 * jr, 0.36 + 0.54 * jg, 0.36 + 0.54 * jb)
                } else {
                    (0.07 + 0.58 * jr, 0.07 + 0.58 * jg, 0.07 + 0.58 * jb)
                }
            } else {
                (br, bg, bb)
            };
            let r = (sr * grad_y * centre_x + ar_haut - ar_bas + micro).clamp(0.0, 1.0);
            let g = (sg * grad_y * centre_x + ar_haut - ar_bas + micro).clamp(0.0, 1.0);
            let b = (sb * grad_y * centre_x + ar_haut - ar_bas + micro).clamp(0.0, 1.0);
            poser_px(&mut buf, w, x, y, r, g, b, 1.0);
        }
    }
    buf
}

/// Génère le gros potentiomètre cylindrique de Volume Marantz PM6007 avec anisotropie radiale
/// (reflet en croix métallique caractéristique), chanfrein chrome et ombre portée douce.
fn pixels_knob_marantz_vol(clair: bool) -> Vec<u8> {
    let n = 256usize;
    let mut buf = vec![0u8; n * n * 4];
    let half = n as f32 * 0.5;

    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);

            // Ombre portée douce vers le bas-droit (y + 0.11, x + 0.05)
            let sdx = dx - 0.04;
            let sdy = dy - 0.11;
            let sr = (sdx * sdx + sdy * sdy).sqrt();
            let alpha_ombre = (1.0 - smoothstep(0.62, 0.98, sr)) * if clair { 0.42 } else { 0.68 };

            if r > 0.84 {
                if alpha_ombre > 0.002 {
                    poser_px(&mut buf, n, x, y, 0.02, 0.025, 0.035, alpha_ombre);
                }
                continue;
            }

            // Puits extérieur encastré (0.76..0.84)
            let (cr, cg, cb, ca) = if r > 0.76 {
                let t = (r - 0.76) / 0.08;
                // Gorge noire profonde puis reflet subtil sur l'arête basse du puits
                let rim_bas = smoothstep(0.2, 0.9, dy / r.max(0.001)) * 0.25 * t;
                let base = if clair { 0.20 + rim_bas } else { 0.05 + rim_bas * 0.45 };
                let a = 1.0 - smoothstep(0.81, 0.84, r);
                (base, base * 1.01, base * 1.03, a.max(alpha_ombre))
            } else if r > 0.69 {
                // Bague chanfreinée métallique extérieure (liseré chrome/anodisé brillant)
                let t = (r - 0.69) / 0.07;
                let aniso = 0.5 + 0.5 * ((ang + 0.65) * 2.0).cos();
                let lum_haut = (-dy / r.max(0.001) * 0.5 + 0.5).clamp(0.0, 1.0);
                let l = if clair {
                    0.56 + 0.34 * lum_haut + 0.14 * aniso - 0.22 * t
                } else {
                    0.18 + 0.36 * lum_haut + 0.16 * aniso - 0.14 * t
                };
                (l * 0.98, l * 0.99, l * 1.02, 1.0)
            } else if r > 0.62 {
                // Fût cylindrique biseauté à 45° (reflet net en haut, sombre en bas)
                let lum_h = (-dy / r.max(0.001) * 0.5 + 0.5).clamp(0.0, 1.0);
                let l = if clair {
                    0.46 + 0.50 * lum_h
                } else {
                    0.12 + 0.42 * lum_h
                };
                (l, l * 1.005, l * 1.02, 1.0)
            } else {
                // Face avant en aluminium tourné radialement : croix de lumière anisotrope exacte du PM6007 !
                let croix = ((ang - 0.68) * 2.0).cos();
                let croix2 = ((ang - 0.68) * 4.0).cos();
                let stries = (r * 96.0).sin() * 0.015;
                let grain = (bruit_01(x as u32, y as u32, 0x3303) - 0.5) * 0.014;
                // Léger dôme central et dégradé de lumière studio haut-gauche
                let grad = -0.14 * dy - 0.06 * dx;
                let l = if clair {
                    0.76 + 0.17 * croix + 0.03 * croix2 + grad + stries + grain
                } else {
                    0.22 + 0.17 * croix + 0.03 * croix2 + grad * 0.7 + stries + grain
                };
                // Fine arête lumineuse au bord de la face (0.58..0.62)
                let bord_face = smoothstep(0.57, 0.62, r) * (-dy / r.max(0.001)).max(0.0) * 0.22;
                let v = (l + bord_face).clamp(0.0, 1.0);
                (v * 0.99, v * 0.995, v * 1.01, 1.0)
            };

            poser_px(&mut buf, n, x, y, cr, cg, cb, ca);
        }
    }
    buf
}

/// Génère le petit potentiomètre rond de Panoramique (façon PHONES LEVEL du CD 70).
fn pixels_knob_marantz_pan(clair: bool) -> Vec<u8> {
    let n = 128usize;
    let mut buf = vec![0u8; n * n * 4];
    let half = n as f32 * 0.5;
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);
            let sdx = dx - 0.04;
            let sdy = dy - 0.10;
            let sr = (sdx * sdx + sdy * sdy).sqrt();
            let ombre = (1.0 - smoothstep(0.64, 0.98, sr)) * if clair { 0.36 } else { 0.60 };
            if r > 0.84 {
                if ombre > 0.002 {
                    poser_px(&mut buf, n, x, y, 0.02, 0.02, 0.03, ombre);
                }
                continue;
            }
            let (cr, cg, cb, ca) = if r > 0.72 {
                // Bague extérieure noire mate caractéristique du PHONES LEVEL
                let lum = (-dy / r.max(0.001) * 0.5 + 0.5) * 0.14 + 0.06;
                let a = 1.0 - smoothstep(0.80, 0.84, r);
                (lum, lum, lum * 1.03, a.max(ombre))
            } else if r > 0.64 {
                // Fine bague chromée intérieure
                let l = 0.58 + 0.36 * (-dy / r.max(0.001) * 0.5 + 0.5);
                (l, l, l * 1.02, 1.0)
            } else {
                let croix = ((ang - 0.72) * 2.0).cos() * 0.12;
                let base = if clair { 0.82 } else { 0.17 };
                let l = (base + croix - 0.08 * dy).clamp(0.0, 1.0);
                (l, l, l * 1.02, 1.0)
            };
            poser_px(&mut buf, n, x, y, cr, cg, cb, ca);
        }
    }
    buf
}

/// Génère le gros bouton rond encastré du Marantz CD 70 (format bouton Power, utilisé pour Ouvrir).
fn pixels_bouton_marantz(clair: bool, grand: bool) -> Vec<u8> {
    let n = if grand { 128usize } else { 96usize };
    let mut buf = vec![0u8; n * n * 4];
    let half = n as f32 * 0.5;
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            if r > 0.94 {
                continue;
            }
            let lum_h = (-dy / r.max(0.001) * 0.5 + 0.5).clamp(0.0, 1.0);
            let (cr, cg, cb, ca) = if grand && r > 0.76 {
                // Puits conique biseauté du gros bouton (sombre en haut, reflet doux en bas)
                let ref_bas = (1.0 - lum_h) * if clair { 0.45 } else { 0.22 };
                let base = if clair { 0.36 + ref_bas } else { 0.07 + ref_bas };
                let a = 1.0 - smoothstep(0.88, 0.94, r);
                (base, base * 1.005, base * 1.02, a)
            } else if r > 0.68 {
                // Rainure sombre autour du bouton encastré
                let a = 1.0 - smoothstep(0.84, 0.92, r);
                let base = if clair { 0.14 + (1.0 - lum_h) * 0.20 } else { 0.04 + (1.0 - lum_h) * 0.08 };
                (base, base, base * 1.02, if grand { 1.0 } else { a })
            } else if r > 0.61 {
                // Arête métallique chanfreinée du bouton (reflet fin en haut)
                let l = if clair {
                    0.66 + 0.30 * lum_h
                } else {
                    0.20 + 0.34 * lum_h
                };
                (l, l, l * 1.02, 1.0)
            } else {
                // Face du bouton légèrement concave/satinée avec très subtil reflet radial
                let grain = (bruit_01(x as u32, y as u32, 0x4404) - 0.5) * 0.015;
                let base = if clair { 0.84 } else { 0.21 };
                let l = (base + 0.09 * (0.5 - dy) - 0.06 * r * r + grain).clamp(0.0, 1.0);
                (l, l * 1.005, l * 1.015, 1.0)
            };
            poser_px(&mut buf, n, x, y, cr, cg, cb, ca);
        }
    }
    buf
}

/// Génère une façade aluminium brossé horizontal de studio (BRIK Argent/Noir, 1176LN, ou Rack 500).
fn pixels_facade_brossee(
    base: [f32; 3],
    amp_stries: f32,
    reflet_studio: f32,
    graine: u32,
    clair: bool,
    jaquette: Option<SourceJaquette<'_>>,
) -> Vec<u8> {
    let w = 256usize;
    let h = 128usize;
    let mut buf = vec![0u8; w * h * 4];
    let mut prof_y = vec![0.0_f32; h];
    for y in 0..h {
        let b1 = bruit_01(0, y as u32, graine) - 0.5;
        let b2 = bruit_01(3, (y / 2) as u32, graine ^ 0x55) - 0.5;
        prof_y[y] = b1 * 0.68 + b2 * 0.32;
    }
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let py = prof_y[y];
        let phase = bruit_01(5, y as u32, graine ^ 0xAA) * TAU;
        let ar_haut = (1.0 - smoothstep(0.0, 0.025, v)) * 0.14;
        let ar_bas = (1.0 - smoothstep(0.0, 0.03, 1.0 - v)) * 0.11;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let strie = (u * TAU * 3.0 + phase).sin() * 0.25
                + (bruit_01((x / 6) as u32, y as u32, graine ^ 0xFF) - 0.5) * 0.65;
            let d = (py + strie * 0.55) * amp_stries;
            // Douce lumière de studio horizontale (légèrement plus claire au centre-gauche comme le BRIK)
            let lum_x = 1.0 + reflet_studio * (1.0 - ((u - 0.44) * 1.8).powi(2)).clamp(-0.3, 1.0);
            let lum_y = 1.04 - 0.09 * v;
            let l = lum_x * lum_y;
            let surf = if let Some(src) = jaquette {
                // Jaquette brossée dans l'aluminium (léger cisaillement le long des stries horizontales)
                let u_j = (u + d * 0.42).clamp(0.0, 1.0);
                let v_j = 0.20 + v * 0.60;
                let [jr, jg, jb] = echantillonner_jaquette(src, u_j, v_j);
                if clair {
                    [0.34 + 0.54 * jr, 0.34 + 0.54 * jg, 0.34 + 0.54 * jb]
                } else {
                    [0.08 + 0.54 * jr, 0.08 + 0.54 * jg, 0.08 + 0.54 * jb]
                }
            } else {
                base
            };
            let r = (surf[0] * l + d * 1.30 + ar_haut - ar_bas).clamp(0.0, 1.0);
            let g = (surf[1] * l + d * 1.30 + ar_haut - ar_bas).clamp(0.0, 1.0);
            let b = (surf[2] * l + d * 1.30 + ar_haut - ar_bas).clamp(0.0, 1.0);
            poser_px(&mut buf, w, x, y, r, g, b, 1.0);
        }
    }
    buf
}

/// Génère le capuchon de fader cubique 3D façon BRIK Equalizer Stage (avec rainure centrale
/// horizontale ombrée, biseaux métalliques brillants et ombre portée sur la plaque brossée).
fn pixels_fader_brik(clair: bool) -> Vec<u8> {
    let w = 64usize;
    let h = 96usize;
    let mut buf = vec![0u8; w * h * 4];
    // Le corps du fader occupe x=[10..50], y=[16..76] ; ombre portée douce autour (vers bas-droite)
    for y in 0..h {
        for x in 0..w {
            let fx = x as f32;
            let fy = y as f32;
            // Distance au rectangle d'ombre (décalé +4 en X, +7 en Y)
            let odx = (fx - 34.0).abs() - 18.0;
            let ody = (fy - 53.0).abs() - 28.0;
            let od = (odx.max(0.0).powi(2) + ody.max(0.0).powi(2)).sqrt();
            let ombre = (1.0 - smoothstep(0.0, 11.0, od)) * if clair { 0.44 } else { 0.65 };

            let dans_corps = fx >= 10.0 && fx <= 49.0 && fy >= 15.0 && fy <= 75.0;
            if !dans_corps {
                if ombre > 0.002 {
                    poser_px(&mut buf, w, x, y, 0.02, 0.025, 0.03, ombre);
                }
                continue;
            }
            let u = (fx - 10.0) / 39.0;
            let v = (fy - 15.0) / 60.0;
            let grain = (bruit_01(x as u32, y as u32, 0x5505) - 0.5) * 0.025;
            // Volume 3D cubique : facette haute inclinée (0..0.18), plateau supérieur (0.18..0.44),
            // rainure horizontale centrale profonde (0.44..0.56), plateau inférieur (0.56..0.84),
            // biseau bas sombre (0.84..1.0)
            let base = if clair { 0.76 } else { 0.34 };
            let mut l = if v < 0.16 {
                // Dessus éclairé
                base + 0.16 - 0.06 * u
            } else if v < 0.44 {
                // Face supérieure brossée
                base + 0.04 - 0.08 * (v - 0.16) / 0.28 - 0.05 * u
            } else if v < 0.56 {
                // Rainure horizontale centrale encastrée (très sombre en haut, filet lumineux en bas)
                let tv = (v - 0.44) / 0.12;
                if tv < 0.65 {
                    base * 0.24
                } else {
                    base + 0.14
                }
            } else if v < 0.85 {
                // Face inférieure
                base - 0.03 - 0.06 * (v - 0.56) / 0.29 - 0.05 * u
            } else {
                // Tranche inférieure dans l'ombre
                base * 0.58
            };
            // Tranche lumineuse sur le bord gauche, ombrée sur le bord droit (volume cubique)
            if u < 0.09 {
                l += 0.10;
            } else if u > 0.90 {
                l *= 0.68;
            }
            l = (l + grain).clamp(0.0, 1.0);
            // Teinte légèrement champagne/acier brossé du BRIK
            poser_px(&mut buf, w, x, y, l * 1.01, l * 1.00, l * 0.97, 1.0);
        }
    }
    buf
}

/// Génère le gros knob cylindrique en aluminium satiné massif du BRIK (préampli à droite).
fn pixels_knob_brik_pre(clair: bool) -> Vec<u8> {
    let n = 160usize;
    let mut buf = vec![0u8; n * n * 4];
    let half = n as f32 * 0.5;
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);
            // Ombre portée marquée vers le bas-droit
            let sdx = dx - 0.12;
            let sdy = dy - 0.16;
            let sr = (sdx * sdx + sdy * sdy).sqrt();
            let ombre = (1.0 - smoothstep(0.55, 0.96, sr)) * if clair { 0.40 } else { 0.65 };

            // Fût cylindrique légèrement visible en haut-gauche (léger décalage de perspective)
            let fdx = dx + 0.04;
            let fdy = dy + 0.04;
            let fr = (fdx * fdx + fdy * fdy).sqrt();

            if r <= 0.66 {
                // Face avant circulaire satinée
                let croix = ((ang - 0.5) * 2.0).cos() * 0.07;
                let grain = (bruit_01(x as u32, y as u32, 0x6606) - 0.5) * 0.018;
                let base = if clair { 0.84 } else { 0.30 };
                let chanf = smoothstep(0.60, 0.66, r) * (-dy / r.max(0.001)).clamp(-0.5, 1.0) * 0.16;
                let l = (base + croix - 0.08 * dy + chanf + grain).clamp(0.0, 1.0);
                poser_px(&mut buf, n, x, y, l, l, l * 1.01, 1.0);
            } else if fr <= 0.74 {
                // Fût cylindrique brossé
                let lum = (-dy / r.max(0.001) * 0.5 + 0.5).clamp(0.0, 1.0);
                let l = if clair {
                    0.46 + 0.42 * lum
                } else {
                    0.12 + 0.34 * lum
                };
                let a = 1.0 - smoothstep(0.71, 0.74, fr);
                poser_px(&mut buf, n, x, y, l, l, l * 1.02, a.max(ombre));
            } else if ombre > 0.002 {
                poser_px(&mut buf, n, x, y, 0.02, 0.025, 0.035, ombre);
            }
        }
    }
    buf
}

/// Génère un knob Universal Audio 1176LN : jupe bakélite noire flûtée à 16 crans
/// et capuchon central en aluminium brillant tourné radialement.
fn pixels_knob_1176(grand: bool) -> Vec<u8> {
    let n = if grand { 192usize } else { 128usize };
    let mut buf = vec![0u8; n * n * 4];
    let half = n as f32 * 0.5;
    let flutes = if grand { 16.0_f32 } else { 12.0_f32 };

    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);

            let sdx = dx - 0.05;
            let sdy = dy - 0.10;
            let sr = (sdx * sdx + sdy * sdy).sqrt();
            let ombre = (1.0 - smoothstep(0.58, 0.96, sr)) * 0.62;

            // Rayon flûté de la jupe bakélite
            let r_jupe = 0.80 + 0.036 * (ang * flutes).cos();
            let r_corps = if grand { 0.54 } else { 0.62 };
            let r_cap = if grand { 0.44 } else { 0.54 };

            if r > r_jupe + 0.02 {
                if ombre > 0.002 {
                    poser_px(&mut buf, n, x, y, 0.01, 0.01, 0.015, ombre);
                }
                continue;
            }

            let lum_h = (-dy / r.max(0.001) * 0.5 + 0.5).clamp(0.0, 1.0);
            let (cr, cg, cb, ca) = if r > r_corps {
                // Jupe bakélite noire moulée avec crêtes spéculaires sur les flûtes
                let crete = (ang * flutes).cos() * 0.5 + 0.5;
                let spec_flute = crete.powf(4.0) * (0.08 + 0.16 * lum_h);
                let l = (0.055 + 0.075 * lum_h + spec_flute).clamp(0.0, 1.0);
                let a = 1.0 - smoothstep(r_jupe - 0.015, r_jupe + 0.015, r);
                (l, l, l * 1.04, a.max(ombre))
            } else if r > r_cap {
                // Biseau noir brillant autour du capuchon alu
                let l = 0.08 + 0.24 * lum_h;
                (l, l, l * 1.04, 1.0)
            } else {
                // Capuchon aluminium brillant tourné radialement (croix spéculaire intense 1176)
                let croix = ((ang - 0.62) * 2.0).cos();
                let stries = (r * 80.0).sin() * 0.02;
                let bord = smoothstep(r_cap - 0.06, r_cap, r) * (0.14 * lum_h - 0.08);
                let l = (0.76 + 0.20 * croix - 0.10 * dy + stries + bord).clamp(0.0, 1.0);
                (l * 0.99, l, l * 1.02, 1.0)
            };
            poser_px(&mut buf, n, x, y, cr, cg, cb, ca);
        }
    }
    buf
}

/// Génère un knob série 500 façon Sound Skulptor (rouge studio brique ou noir bakélite à capuchon métal).
fn pixels_knob_skulptor(rouge: bool) -> Vec<u8> {
    let n = 160usize;
    let mut buf = vec![0u8; n * n * 4];
    let half = n as f32 * 0.5;
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);
            let sdx = dx - 0.05;
            let sdy = dy - 0.11;
            let sr = (sdx * sdx + sdy * sdy).sqrt();
            let ombre = (1.0 - smoothstep(0.56, 0.95, sr)) * 0.58;

            let r_ext = 0.78 + 0.025 * (ang * 10.0).cos();
            if r > r_ext + 0.02 {
                if ombre > 0.002 {
                    poser_px(&mut buf, n, x, y, 0.01, 0.01, 0.015, ombre);
                }
                continue;
            }
            let lum_h = (-dy / r.max(0.001) * 0.5 + 0.5).clamp(0.0, 1.0);
            let a = 1.0 - smoothstep(r_ext - 0.015, r_ext + 0.015, r);
            if rouge {
                let (br, bg, bb) = (0.64_f32, 0.14, 0.11);
                let l = if r > 0.54 {
                    0.58 + 0.44 * lum_h + 0.12 * ((ang * 10.0).cos() * 0.5 + 0.5)
                } else {
                    0.82 + 0.24 * (-dy * 0.7 - dx * 0.3)
                };
                let spec = (1.0 - smoothstep(0.0, 0.35, ((dx + 0.16).powi(2) + (dy + 0.22).powi(2)).sqrt())) * 0.24;
                poser_px(
                    &mut buf,
                    n,
                    x,
                    y,
                    (br * l + spec).clamp(0.0, 1.0),
                    (bg * l + spec * 0.85).clamp(0.0, 1.0),
                    (bb * l + spec * 0.85).clamp(0.0, 1.0),
                    a.max(ombre),
                );
            } else if r > 0.54 {
                let l = 0.07 + 0.12 * lum_h + 0.08 * ((ang * 10.0).cos() * 0.5 + 0.5);
                poser_px(&mut buf, n, x, y, l, l, l * 1.04, a.max(ombre));
            } else {
                let croix = ((ang - 0.65) * 2.0).cos() * 0.18;
                let l = (0.66 + croix - 0.08 * dy).clamp(0.0, 1.0);
                poser_px(&mut buf, n, x, y, l, l, l * 1.03, 1.0);
            }
        }
    }
    buf
}

/// Génère le VU-mètre analogique vintage rétroéclairé crème/ambre du Universal Audio 1176LN.
fn pixels_vu_1176() -> Vec<u8> {
    let w = 320usize;
    let h = 200usize;
    let mut buf = vec![0u8; w * h * 4];

    let bx0 = 14usize;
    let by0 = 14usize;
    let bx1 = w - 14;
    let by1 = h - 22;

    for y in 0..h {
        for x in 0..w {
            let fx = x as f32;
            let fy = y as f32;
            if x < bx0 || x >= bx1 || y < by0 || y >= by1 {
                // Boîtier plastique noir moulé biseauté 3D autour du cadran
                let dist_ext = x.min(w - 1 - x).min(y).min(h - 1 - y) as f32;
                let haut = if y < by0 { 0.16 - y as f32 * 0.008 } else { 0.0 };
                let bas = if y >= by1 { 0.04 } else { 0.0 };
                let bevel = if dist_ext < 3.0 { 0.08 } else { 0.0 };
                let l = (0.065 + haut + bas + bevel).clamp(0.02, 0.24);
                poser_px(&mut buf, w, x, y, l, l, l * 1.04, 1.0);
                continue;
            }
            // Intérieur du cadran rétroéclairé crème/ambre chaud (lampe incandescente)
            let u = (fx - bx0 as f32) / (bx1 - bx0) as f32;
            let v = (fy - by0 as f32) / (by1 - by0) as f32;
            // Halo chaud rayonnant depuis le centre-bas du cadran
            let dx = u - 0.5;
            let dy = v - 0.62;
            let dist = (dx * dx * 1.1 + dy * dy * 1.4).sqrt();
            let lampe = (1.0 - dist * 0.56).clamp(0.45, 1.08);
            // Ombre portée interne sous le bord supérieur du boîtier
            let ombre_haut = smoothstep(0.0, 0.17, v) * 0.34 + 0.66;
            let ombre_cotes = (smoothstep(0.0, 0.08, u) * smoothstep(0.0, 0.08, 1.0 - u)) * 0.24 + 0.76;
            let vig = lampe * ombre_haut * ombre_cotes;

            let mut r = (0.97 * vig).clamp(0.0, 1.0);
            let mut g = (0.86 * vig).clamp(0.0, 1.0);
            let mut b = (0.61 * vig).clamp(0.0, 1.0);

            // Reflet de verre diagonal subtil en haut à gauche
            let diag = u * 0.75 + v * 0.95;
            if diag < 0.62 {
                let sheen = (1.0 - diag / 0.62) * 0.09;
                r = (r + sheen).min(1.0);
                g = (g + sheen).min(1.0);
                b = (b + sheen * 0.9).min(1.0);
            }
            poser_px(&mut buf, w, x, y, r, g, b, 1.0);
        }
    }

    // Arc gradué -20 .. 0 .. +3 et zone rouge (pivot en bas au centre du cadran)
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 1.24;
    let r_arc = h as f32 * 0.92;
    let a_min = -PI * 0.66;
    let a_max = -PI * 0.34;
    let a_zero = lerp(a_min, a_max, 0.71);

    for step in 0..=420 {
        let t = step as f32 / 420.0;
        let a = lerp(a_min, a_max, t);
        let est_rouge = a >= a_zero;
        let ep = if est_rouge { 5.5 } else { 1.6 };
        let mut dr = -ep * 0.5;
        while dr <= ep * 0.5 {
            let rr = r_arc + dr;
            let px = (cx + a.cos() * rr).round() as i32;
            let py = (cy + a.sin() * rr).round() as i32;
            if est_rouge {
                melanger_sur_px(&mut buf, w, px, py, h, 0.80, 0.14, 0.10, 0.92);
            } else {
                melanger_sur_px(&mut buf, w, px, py, h, 0.14, 0.12, 0.10, 0.85);
            }
            dr += 0.7;
        }
    }
    // Graduations radiales principales (-20, -10, -7, -5, -3, -2, -1, 0, +1, +2, +3)
    let crans: &[(f32, bool)] = &[
        (0.00, true),
        (0.14, true),
        (0.26, true),
        (0.38, true),
        (0.50, true),
        (0.58, false),
        (0.64, true),
        (0.71, true),
        (0.80, true),
        (0.90, true),
        (1.00, true),
    ];
    for &(t, grand) in crans {
        let a = lerp(a_min, a_max, t);
        let est_rouge = t >= 0.71;
        let len = if grand { 14.0 } else { 8.0 };
        let mut s = 0.0_f32;
        while s <= len {
            let rr = r_arc - 2.0 + s;
            let px = (cx + a.cos() * rr).round() as i32;
            let py = (cy + a.sin() * rr).round() as i32;
            if est_rouge {
                melanger_sur_px(&mut buf, w, px, py, h, 0.78, 0.12, 0.08, 0.90);
            } else {
                melanger_sur_px(&mut buf, w, px, py, h, 0.12, 0.11, 0.09, 0.85);
            }
            s += 0.8;
        }
    }

    // Capot noir demi-circulaire du pivot en bas du cadran
    for y in (by1.saturating_sub(24))..by1 {
        for x in (w / 2 - 28)..(w / 2 + 28) {
            let dx = x as f32 - cx;
            let dy = y as f32 - (by1 as f32 + 4.0);
            let d = (dx * dx + dy * dy).sqrt();
            if d < 22.0 {
                let l = 0.06 + (1.0 - d / 22.0) * 0.10;
                poser_px(&mut buf, w, x, y, l, l, l * 1.03, 1.0);
            }
        }
    }
    buf
}

/// Génère une vis cruciforme (Phillips) 3D réaliste dans son fraisage.
fn pixels_vis_cruciforme(clair: bool) -> Vec<u8> {
    let n = 64usize;
    let mut buf = vec![0u8; n * n * 4];
    let half = n as f32 * 0.5;
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            if r > 0.94 {
                continue;
            }
            let a = 1.0 - smoothstep(0.84, 0.94, r);
            if r > 0.78 {
                // Puits fraisé sombre autour de la tête
                let l = if clair { 0.25 } else { 0.04 };
                poser_px(&mut buf, n, x, y, l, l, l * 1.02, a);
                continue;
            }
            // Tête bombée hémisphérique
            let nz = (1.0 - (r / 0.82).powi(2)).max(0.05).sqrt();
            let lum = (-dx * 0.42 - dy * 0.58 + nz * 0.70).clamp(0.0, 1.0);
            let spec = lum.powf(12.0) * 0.42;
            // Fente cruciforme inclinée légèrement (+14°) pour le naturel
            let c = 0.97_f32;
            let s = 0.24_f32;
            let rx = dx * c - dy * s;
            let ry = dx * s + dy * c;
            let dans_croix = (rx.abs() < 0.13 && ry.abs() < 0.50) || (ry.abs() < 0.13 && rx.abs() < 0.50);
            let base = if clair { 0.54 } else { 0.16 };
            let l = if dans_croix {
                if clair { 0.10 } else { 0.02 }
            } else {
                (base * (0.45 + 0.85 * lum) + spec).clamp(0.0, 1.0)
            };
            poser_px(&mut buf, n, x, y, l, l, l * 1.02, a);
        }
    }
    buf
}

/// Génère le voile de verre bombé d'un moniteur CRT (vignettage courbé continu, reflet vitreux
/// très progressif haut-droit sans aucune cassure et trame de balayage imperceptible).
fn pixels_crt_verre(clair: bool) -> Vec<u8> {
    let w = 256usize;
    let h = 192usize;
    let mut buf = vec![0u8; w * h * 4];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        let scan = if y % 3 == 0 { 0.028 } else { 0.0 };
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            // Vignettage courbé doux du tube cathodique
            let cx = (u - 0.5) * 2.0;
            let cy = (v - 0.5) * 2.0;
            let edge = (cx.powi(4) + cy.powi(4)).powf(0.25);
            let vig = smoothstep(0.62, 1.12, edge) * if clair { 0.30 } else { 0.42 };
            let a_noir = (vig + scan).clamp(0.0, 0.58);

            // Reflet vitreux gaussien très doux haut-droit (fondu continu, zéro frontière nette)
            let rdx = (u - 0.72) * 1.45;
            let rdy = (v - 0.22) * 1.85;
            let a_reflet = (-2.6 * (rdx * rdx + rdy * rdy)).exp() * if clair { 0.085 } else { 0.095 };

            // Composition continue (reflet clair par-dessus l'ombre courbée) + léger dithering 1 LSB
            let dither = (bruit_01(x as u32, y as u32, 0xCC11) - 0.5) * (1.0 / 255.0);
            let a_tot = (a_reflet + a_noir * (1.0 - a_reflet)).clamp(0.0, 0.65);
            if a_tot <= 0.002 {
                poser_px(&mut buf, w, x, y, 0.0, 0.0, 0.0, 0.0);
            } else {
                let w_ref = (a_reflet / a_tot).clamp(0.0, 1.0);
                let r = (0.86 * w_ref + 0.015 * (1.0 - w_ref) + dither).clamp(0.0, 1.0);
                let g = (0.91 * w_ref + 0.020 * (1.0 - w_ref) + dither).clamp(0.0, 1.0);
                let b = (0.89 * w_ref + 0.022 * (1.0 - w_ref) + dither).clamp(0.0, 1.0);
                poser_px(&mut buf, w, x, y, r, g, b, (a_tot + dither * 0.5).clamp(0.0, 1.0));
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

/// Crée ou met à jour l'ensemble des sprites PBR du thème Hi-Fi pour le climat donné.
/// Si `jaquette` est fournie (`FullTheme`), la jaquette est directement incrustée dans les façades
/// (ailes diamant réfractives, plaque centrale satinée et façades brossées des racks).
pub fn mettre_a_jour_sprites_hifi(
    toile: &mut Toile,
    existant: Option<JeuSpritesHifi>,
    mode: ModeTheme,
    jaquette: Option<SourceJaquette<'_>>,
) -> JeuSpritesHifi {
    let clair = mode == ModeTheme::Clair;
    let e = existant;

    let aile_g = pixels_aile_marantz(clair, false, jaquette);
    let aile_d = pixels_aile_marantz(clair, true, jaquette);
    let plaque_m = pixels_plaque_marantz(clair, jaquette);
    let knob_vol = pixels_knob_marantz_vol(clair);
    let knob_pan = pixels_knob_marantz_pan(clair);
    let btn_gros = pixels_bouton_marantz(clair, true);
    let btn_petit = pixels_bouton_marantz(clair, false);

    // Façade BRIK : aluminium argenté clair brossé (mode Clair) ou anodisé noir brossé (mode Sombre)
    let facade_brik = if clair {
        pixels_facade_brossee([0.80, 0.81, 0.82], 0.042, 0.09, 0x7101, clair, jaquette)
    } else {
        pixels_facade_brossee([0.155, 0.165, 0.180], 0.032, 0.10, 0x7102, clair, jaquette)
    };
    let fader_brik = pixels_fader_brik(clair);
    let knob_brik = pixels_knob_brik_pre(clair);

    // Façade 1176LN : aluminium noir brossé profond (ou argent brossé en mode Clair)
    let facade_1176 = if clair {
        pixels_facade_brossee([0.74, 0.755, 0.775], 0.038, 0.08, 0x8101, clair, jaquette)
    } else {
        pixels_facade_brossee([0.115, 0.120, 0.130], 0.036, 0.09, 0x8102, clair, jaquette)
    };
    let knob_1176_g = pixels_knob_1176(true);
    let knob_1176_p = pixels_knob_1176(false);
    let vu_1176 = pixels_vu_1176();

    // Façade série 500 façon Sound Skulptor CP554 / CP4500 (bleu-ardoise anodisé studio)
    let facade_r500 = if clair {
        pixels_facade_brossee([0.74, 0.78, 0.82], 0.028, 0.07, 0x9101, clair, jaquette)
    } else {
        pixels_facade_brossee([0.145, 0.205, 0.265], 0.026, 0.09, 0x9102, clair, jaquette)
    };
    let knob_sk_r = pixels_knob_skulptor(true);
    let knob_sk_n = pixels_knob_skulptor(false);
    let vis = pixels_vis_cruciforme(clair);
    let crt = pixels_crt_verre(clair);

    JeuSpritesHifi {
        mode,
        a_jaquette: jaquette.is_some(),
        aile_marantz_g: charger_tex(toile, e.map(|j| j.aile_marantz_g), 256, 256, &aile_g),
        aile_marantz_d: charger_tex(toile, e.map(|j| j.aile_marantz_d), 256, 256, &aile_d),
        plaque_marantz: charger_tex(toile, e.map(|j| j.plaque_marantz), 256, 128, &plaque_m),
        knob_marantz_vol: charger_tex(toile, e.map(|j| j.knob_marantz_vol), 256, 256, &knob_vol),
        knob_marantz_pan: charger_tex(toile, e.map(|j| j.knob_marantz_pan), 128, 128, &knob_pan),
        bouton_marantz_gros: charger_tex(toile, e.map(|j| j.bouton_marantz_gros), 128, 128, &btn_gros),
        bouton_marantz_petit: charger_tex(toile, e.map(|j| j.bouton_marantz_petit), 96, 96, &btn_petit),
        facade_brik: charger_tex(toile, e.map(|j| j.facade_brik), 256, 128, &facade_brik),
        fader_brik: charger_tex(toile, e.map(|j| j.fader_brik), 64, 96, &fader_brik),
        knob_brik_pre: charger_tex(toile, e.map(|j| j.knob_brik_pre), 160, 160, &knob_brik),
        facade_1176: charger_tex(toile, e.map(|j| j.facade_1176), 256, 128, &facade_1176),
        knob_1176_grand: charger_tex(toile, e.map(|j| j.knob_1176_grand), 192, 192, &knob_1176_g),
        knob_1176_petit: charger_tex(toile, e.map(|j| j.knob_1176_petit), 128, 128, &knob_1176_p),
        vu_1176: charger_tex(toile, e.map(|j| j.vu_1176), 320, 200, &vu_1176),
        facade_rack500: charger_tex(toile, e.map(|j| j.facade_rack500), 256, 128, &facade_r500),
        knob_skulptor_rouge: charger_tex(toile, e.map(|j| j.knob_skulptor_rouge), 160, 160, &knob_sk_r),
        knob_skulptor_noir: charger_tex(toile, e.map(|j| j.knob_skulptor_noir), 160, 160, &knob_sk_n),
        vis_cruciforme: charger_tex(toile, e.map(|j| j.vis_cruciforme), 64, 64, &vis),
        crt_verre: charger_tex(toile, e.map(|j| j.crt_verre), 256, 192, &crt),
        golden: e.and_then(|j| j.golden),
    }
}

/// Peint un sprite PBR dans `zone` avec opacité `alpha`.
#[inline]
pub fn peindre_sprite(img: &mut Image, rep: u32, tex: Texture, zone: Zone, alpha: f32) {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    peindre_sprite_teinte(img, rep, tex, zone, Couleur([255, 255, 255, a]));
}

/// Peint un sprite PBR dans `zone` en multipliant sa couleur par `teinte` (utile pour l'anodisation `FullTheme`).
#[inline]
pub fn peindre_sprite_teinte(img: &mut Image, rep: u32, tex: Texture, zone: Zone, teinte: Couleur) {
    if zone.l <= 0.5 || zone.h <= 0.5 || teinte.0[3] == 0 {
        return;
    }
    img.vignette(
        tex,
        Vignette {
            rect: [zone.x, zone.y, zone.l, zone.h],
            uv: [0.0, 0.0, 1.0, 1.0],
            teinte,
            repere: rep,
            lecture: 0,
        },
    );
}

/* ——— Police matricielle pixel LED 5×7 (affichage OLED Marantz CD 70) ——— */

/// Retourne les 7 lignes (5 bits chacune, MSB à gauche) du glyphe matriciel LED 5×7.
fn glyphe_dot_5x7(c: char) -> [u8; 7] {
    let ch = match c {
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => 'A',
        'î' | 'ï' | 'Î' | 'Ï' => 'I',
        'ô' | 'ö' | 'Ô' | 'Ö' => 'O',
        'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' | 'Ç' => 'C',
        '—' | '–' => '-',
        '’' | '‘' => '\'',
        autre => autre.to_ascii_uppercase(),
    };
    match ch {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '.' | '·' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '(' | '[' => [0b00110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b00110],
        ')' | ']' => [0b01100, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01100],
        '\'' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100],
        '&' => [0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '#' => [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0b00000],
        '×' => [0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000],
        '▶' | '>' => [0b10000, 0b11000, 0b11100, 0b11110, 0b11100, 0b11000, 0b10000],
        '■' => [0b00000, 0b11111, 0b11111, 0b11111, 0b11111, 0b11111, 0b00000],
        '‖' => [0b00000, 0b11011, 0b11011, 0b11011, 0b11011, 0b11011, 0b00000],
        ' ' => [0; 7],
        _ => [0b00000, 0b00000, 0b00100, 0b01010, 0b00100, 0b00000, 0b00000],
    }
}

/// Largeur logique en pixels d'un texte matriciel LED 5×7.
#[inline]
pub fn largeur_texte_dot_matrix(texte: &str, pas_px: f32) -> f32 {
    let n = texte.chars().count();
    if n == 0 {
        return 0.0;
    }
    (n as f32 * 6.0 - 1.0) * pas_px
}

/// Peint un texte en véritable police matricielle LED 5×7 (points carrés lumineux espacés
/// avec léger halo OLED, dans l'esprit exact de l'afficheur du Marantz CD 70).
#[allow(clippy::too_many_arguments)]
pub fn peindre_texte_dot_matrix(
    img: &mut Image,
    rep: u32,
    texte: &str,
    x: f32,
    y: f32,
    pas_px: f32,
    couleur: Couleur,
    lueur: f32,
    max_largeur: f32,
) {
    let pas = pas_px.max(1.2);
    let taille_dot = (pas * 0.72).max(1.0);
    let avance = pas * 6.0;
    let max_chars = ((max_largeur + pas) / avance).floor().max(1.0) as usize;
    let total_chars = texte.chars().count();
    let tronque = total_chars > max_chars && max_chars >= 3;
    let lim = if tronque { max_chars - 1 } else { max_chars };
    let halo = couleur.alpha((0.24 * lueur).clamp(0.0, 0.35));

    let mut cx = x;
    for (idx, ch) in texte.chars().take(lim).enumerate() {
        let g = glyphe_dot_5x7(ch);
        for (row, &bits) in g.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            let py = y + row as f32 * pas;
            for col in 0..5 {
                if (bits & (1 << (4 - col))) != 0 {
                    let px = cx + col as f32 * pas;
                    if lueur > 0.05 {
                        crate::dessin::rect(
                            img,
                            rep,
                            Zone::new(px - 0.8, py - 0.8, taille_dot + 1.6, taille_dot + 1.6),
                            halo,
                        );
                    }
                    crate::dessin::rect(
                        img,
                        rep,
                        Zone::new(px, py, taille_dot, taille_dot),
                        couleur,
                    );
                }
            }
        }
        cx += avance;
        if tronque && idx + 1 == lim {
            // Trois petits points en fin de chaîne tronquée
            for k in 0..3 {
                let px = cx + k as f32 * pas * 1.4;
                let py = y + 5.0 * pas;
                crate::dessin::rect(img, rep, Zone::new(px, py, taille_dot, taille_dot), couleur);
            }
        }
    }
}
