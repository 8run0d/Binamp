//! Matière papier réaliste inspirée de Timplanning :
//! - une **pâte** douce (couleur du papier légèrement nuageuse, posée sous le fond) ;
//! - **deux textures de relief transparentes** (lumière rasante haut-gauche en blanc chaud / encre,
//!   posées *par-dessus tout* — panneaux, cartes, boutons, texte — comme l'encre sur la feuille) :
//!   1. **Vélin fin** (feutre de fibres fondues sans direction), utilisé à deux niveaux de zoom ;
//!   2. **Toilé gaufré** (fin tissage chaîne/trame + feutre), utilisé sur les zones secondaires
//!      (panneaux, barres, modales) afin qu'aucune surface ne soit jamais unie et que chaque
//!      changement de zone se sente au toucher ;
//! - une **lumière chaude** douce (flaque haut-gauche + vignettage multiplié) pour le côté théâtral.

use crate::dessin::{ligne, Zone};
use crate::paquet::decoder_image_rgba;
use crate::theme::{ModeTheme, ThemeBinamp};
use std::f32::consts::PI;
use toile::{Couleur, Disque, FormatTexture, Image, Lecture, Melange, Texture, Toile, Vignette};

const POSTIT_JAUNE_PNG: &[u8] = include_bytes!("../assets/postit-jaune.png");
const POSTIT_KRAFT_PNG: &[u8] = include_bytes!("../assets/postit-kraft.png");

/// Côté en pixels des tuiles périodiques sans couture (multiples du pas de tissage).
pub const TAILLE_TUILE_PAPIER: u32 = 384;

/// Style de matière d'écriture appliqué aux textes et tracés sur le papier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureEcriture {
    /// Encre d'imprimerie typographique : micro-absorption dans les fibres, léger grain mat.
    EncreImprimerie,
    /// Mine de crayon à papier (graphite / craie) : grain plus marqué sur les crêtes du papier.
    CrayonPapier,
}

/// Niveau de matière appliqué à une zone d'interface afin que chaque fond de couleur différente
/// possède sa propre texture de papier réaliste et reconnaissable :
/// - `Marge` : sous-main carton kraft fibreux à grosses vergeures horizontales (marges de la fenêtre) ;
/// - `Page` : vélin coton fin aux micro-fibres organiques (corps principal / Transport) ;
/// - `Barre` / `Section` : bristol vergé vertical serré (barre supérieure, pied de page, modales) ;
/// - `Visu` : papier aquarelle pressé à froid (grain torchon Canson sur les zones d'animation/visu) ;
/// - `Panneau` : papier toilé gaufré (tissage lin chaîne/trame sur le Rack FX et panneaux secondaires) ;
/// - `Calepin` : papier cahier satiné fin (Playlist) ;
/// - `Ecran` : papier recyclé moucheté à micro-inclusions (forme d'onde, barres internes, champs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NiveauPapier {
    /// Fond extérieur / marges de la fenêtre : carton kraft fibreux à grosses vergeures.
    Marge,
    /// Corps principal / Transport : vélin coton fin à l'échelle 1,0×.
    Page,
    /// Panneaux de contenu (Rack FX, panneaux secondaires) : toilé gaufré lin.
    Panneau,
    /// Barre supérieure, pied de page et modales : bristol vergé vertical serré.
    Section,
    /// Fond de visualisation et zones d'animations : papier aquarelle pressé à froid (grain torchon).
    Visu,
    /// Feuille de calepin Playlist : papier cahier satiné à fines vergeures douces.
    Calepin,
    /// Zones internes de couleur contrastée (`surface_ecran`, forme d'onde, barres, filtres) : papier recyclé moucheté.
    Ecran,
}

/// Jeu complet de textures GPU papier : 1 pâte + 7 reliefs distincts + grain d'encre/crayon + 2 Post-it photo réels.
#[derive(Clone, Copy, Debug)]
pub struct JeuTexturesPapier {
    pub pate: Texture,
    pub relief_marge: Texture,
    pub relief_velin: Texture,
    pub relief_toile: Texture,
    pub relief_bristol: Texture,
    pub relief_aquarelle: Texture,
    pub relief_calepin: Texture,
    pub relief_recycle: Texture,
    pub grain_encre: Texture,
    pub postit_jaune: Texture,
    pub postit_kraft: Texture,
}

#[inline]
fn hache(x: i32, y: i32, graine: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ graine.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Bruit de valeur 2D périodique sur [0, 1), retourne [-1, 1].
#[inline]
fn bruit(u: f32, v: f32, n: i32, graine: u32) -> f32 {
    let (x, y) = (u * n as f32, v * n as f32);
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - ix as f32, y - iy as f32);
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let h = |i: i32, j: i32| hache(i.rem_euclid(n), j.rem_euclid(n), graine);
    let a = h(ix, iy) + (h(ix + 1, iy) - h(ix, iy)) * sx;
    let b = h(ix, iy + 1) + (h(ix + 1, iy + 1) - h(ix, iy + 1)) * sx;
    (a + (b - a) * sy) * 2.0 - 1.0
}

/// Génère la pâte de fond (couleur papier nuageuse très douce + léger tramage la nuit).
fn pixels_pate(base: Couleur, mode: ModeTheme, grain: f32) -> Vec<u8> {
    let n = TAILLE_TUILE_PAPIER as usize;
    let g = grain.clamp(0.0, 1.0);
    let amp = if mode == ModeTheme::Clair { 0.042 * g } else { 0.065 * g };
    let [br, bg, bb, _] = base.0;
    let mut pixels = vec![0_u8; n * n * 4];
    for y in 0..n {
        let v = (y as f32 + 0.5) / n as f32;
        for x in 0..n {
            let u = (x as f32 + 0.5) / n as f32;
            let nuage = 0.55 * bruit(u, v, 4, 1) + 0.30 * bruit(u, v, 12, 2) + 0.15 * bruit(u, v, 28, 3);
            let f = 1.0 + amp * nuage;
            // Chaleur très subtile dans les nuages de pâte coton
            let chaud = if mode == ModeTheme::Clair {
                (-nuage).max(0.0) * 4.0 * g
            } else {
                0.0
            };
            let tram = if mode == ModeTheme::Sombre {
                (hache(x as i32, y as i32, 77) - 0.5) * 1.8
            } else {
                0.0
            };
            let i = (y * n + x) * 4;
            pixels[i] = (br as f32 * f + chaud * 0.4 + tram).round().clamp(0.0, 255.0) as u8;
            pixels[i + 1] = (bg as f32 * f + tram).round().clamp(0.0, 255.0) as u8;
            pixels[i + 2] = (bb as f32 * f - chaud * 0.8 + tram).round().clamp(0.0, 255.0) as u8;
            pixels[i + 3] = 255;
        }
    }
    pixels
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FamilleRelief {
    /// Sous-main kraft fibreux : grosses vergeures horizontales + longues fibres brutes (marges).
    MargeKraft,
    /// Vélin coton fin : feutre doux multi-échelles + micro-fibres fines (corps).
    Velin,
    /// Toilé gaufré : tissage chaîne/trame lin (Rack FX / panneaux).
    Toile,
    /// Bristol vergé vertical serré : fin striage vertical nerveux (barre haute, pied, modales).
    BristolVertical,
    /// Papier aquarelle pressé à froid (grain torchon) : alvéoles organiques profondes (Visu / animations).
    AquarelleTorchon,
    /// Papier cahier satiné : grain fin très doux et régulier + fines vergeures (Playlist calepin).
    CalepinSatine,
    /// Papier recyclé moucheté : grain dense + petites inclusions de fibres contrastées (forme d'onde, barres internes).
    RecycleMouchete,
}

/// Génère une carte de relief transparente RGBA (lumière rasante haut-gauche) propre à chaque famille de papier.
fn pixels_relief_famille(mode: ModeTheme, grain: f32, famille: FamilleRelief) -> Vec<u8> {
    let n = TAILLE_TUILE_PAPIER as usize;
    let g = grain.clamp(0.0, 1.0);
    let mut hauteur = vec![0.0_f32; n * n];
    let fil: u32 = 4; // 384 est multiple exact de 4
    let fils = (TAILLE_TUILE_PAPIER / fil) as i32;

    for y in 0..n {
        let v = (y as f32 + 0.5) / n as f32;
        for x in 0..n {
            let u = (x as f32 + 0.5) / n as f32;
            let feutre = 0.52 * bruit(u, v, 192, 11)
                + 0.34 * bruit(u, v, 96, 12)
                + 0.14 * bruit(u, v, 32, 13);
            hauteur[y * n + x] = match famille {
                FamilleRelief::MargeKraft => {
                    // Carton sous-main kraft : grosses vergeures horizontales (pas 8 px) + pontuseaux verticaux discrets + grain brut
                    let vergeure_grosse = (2.0 * PI * (y as f32 + 0.5) / 8.0).sin() * 0.42;
                    let pontuseau = (2.0 * PI * (x as f32 + 0.5) / 64.0).cos().powi(6) * 0.28;
                    let grain_brut = 0.55 * bruit(u, v, 64, 41) + 0.45 * bruit(u, v, 128, 42);
                    vergeure_grosse + pontuseau + grain_brut * 0.85
                }
                FamilleRelief::Velin => {
                    let vergeure = (2.0 * PI * (y as f32 + 0.5) / 6.0).sin() * 0.14;
                    feutre + vergeure
                }
                FamilleRelief::Toile => {
                    // Gaufrage toilé lin : fil pris, fil laissé, chaque fil rond et légèrement irrégulier
                    let (cx, cy) = ((x as u32 / fil) as i32, (y as u32 / fil) as i32);
                    let fx = ((x as u32 % fil) as f32 + 0.5) / fil as f32;
                    let fy = ((y as u32 % fil) as f32 + 0.5) / fil as f32;
                    let chaine = (cx + cy).rem_euclid(2) == 0;
                    let (travers, inegal) = if chaine {
                        (fx, hache(cx.rem_euclid(fils), 0, 21))
                    } else {
                        (fy, hache(0, cy.rem_euclid(fils), 22))
                    };
                    (travers * PI).sin() * (0.78 + 0.42 * inegal) * 0.72 + 0.48 * feutre
                }
                FamilleRelief::BristolVertical => {
                    // Bristol vergé vertical serré (pas 3 px, 384/3 = 128 exact) + léger grain sec
                    let strie_v = (2.0 * PI * (x as f32 + 0.5) / 3.0).sin() * 0.46;
                    let onde_douce = bruit(u, v, 48, 53) * 0.35;
                    strie_v + onde_douce + feutre * 0.38
                }
                FamilleRelief::AquarelleTorchon => {
                    // Papier aquarelle pressé à froid : alvéoles organiques fines type Canson torchon
                    let alveole1 = bruit(u, v, 32, 61);
                    let alveole2 = bruit(u, v, 64, 62);
                    let grain_canson = bruit(u, v, 128, 63);
                    let cuvette = (alveole1 * 0.55 + alveole2 * 0.45).abs();
                    cuvette * 1.15 + grain_canson * 0.58 + feutre * 0.34
                }
                FamilleRelief::CalepinSatine => {
                    // Papier cahier satiné : grain fin très doux et homogène + trame horizontale légère (pas 4 px)
                    let verge_fine = (2.0 * PI * (y as f32 + 0.5) / 4.0).sin() * 0.16;
                    let grain_doux = 0.60 * bruit(u, v, 192, 71) + 0.40 * bruit(u, v, 64, 72);
                    verge_fine + grain_doux * 0.62
                }
                FamilleRelief::RecycleMouchete => {
                    // Papier recyclé pressé : micro-grain serré diagonal + rugosité nerveuse
                    let diag = (2.0 * PI * ((x + y) as f32 + 0.5) / 6.0).sin() * 0.22;
                    let nerf = 0.62 * bruit(u, v, 192, 81) + 0.38 * bruit(u, v, 128, 82);
                    diag + nerf * 0.95
                }
            };
        }
    }

    let sombre = if mode == ModeTheme::Clair {
        [44_u8, 40, 34]
    } else {
        [6_u8, 6, 8]
    };
    let clair = if mode == ModeTheme::Clair {
        [255_u8, 253, 246]
    } else {
        [244_u8, 238, 214]
    };
    let force_base = match (famille, mode) {
        (FamilleRelief::MargeKraft, ModeTheme::Clair) => 0.175,
        (FamilleRelief::MargeKraft, ModeTheme::Sombre) => 0.145,
        (FamilleRelief::Velin, ModeTheme::Clair) => 0.115,
        (FamilleRelief::Velin, ModeTheme::Sombre) => 0.10,
        (FamilleRelief::Toile, ModeTheme::Clair) => 0.155,
        (FamilleRelief::Toile, ModeTheme::Sombre) => 0.13,
        (FamilleRelief::BristolVertical, ModeTheme::Clair) => 0.14,
        (FamilleRelief::BristolVertical, ModeTheme::Sombre) => 0.12,
        (FamilleRelief::AquarelleTorchon, ModeTheme::Clair) => 0.165,
        (FamilleRelief::AquarelleTorchon, ModeTheme::Sombre) => 0.105,
        (FamilleRelief::CalepinSatine, ModeTheme::Clair) => 0.088,
        (FamilleRelief::CalepinSatine, ModeTheme::Sombre) => 0.082,
        (FamilleRelief::RecycleMouchete, ModeTheme::Clair) => 0.15,
        (FamilleRelief::RecycleMouchete, ModeTheme::Sombre) => 0.125,
    };

    let mut pixels = vec![0_u8; n * n * 4];
    for y in 0..n {
        let ym = (y + n - 1) % n;
        let yp = (y + 1) % n;
        for x in 0..n {
            let xm = (x + n - 1) % n;
            let xp = (x + 1) % n;
            let pente = ((hauteur[y * n + xm] - hauteur[y * n + xp])
                + (hauteur[ym * n + x] - hauteur[yp * n + x]))
                * 0.5;
            let s = (pente * force_base * g * 2.0).clamp(-0.38, 0.38);
            let i = (y * n + x) * 4;
            let (rgb, a) = if s >= 0.0 { (clair, s) } else { (sombre, -s) };
            pixels[i..i + 3].copy_from_slice(&rgb);
            pixels[i + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    // Fibres et inclusions spécifiques à chaque papier pour signer visuellement la matière
    if g > 0.08 {
        let graine = match famille {
            FamilleRelief::MargeKraft => 0xA1B2_2026_u64,
            FamilleRelief::Velin => 0x51A7_2026_u64,
            FamilleRelief::RecycleMouchete => 0x9C4E_2026_u64,
            FamilleRelief::CalepinSatine => 0x3D8F_2026_u64,
            _ => 0,
        };
        if graine != 0 {
            let mut s = graine;
            let mut next = || -> f32 {
                s = s
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((s >> 32) & 0x00ff_ffff) as f32 / 16_777_215.0
            };
            match famille {
                FamilleRelief::MargeKraft => {
                    // Longues fibres kraft brutes visibles dans le carton des marges
                    let nb = (540.0 * g) as usize;
                    for _ in 0..nb {
                        let mut fx = next() * n as f32;
                        let mut fy = next() * n as f32;
                        let mut ang = (next() - 0.5) * 0.75; // majoritairement horizontales
                        if next() > 0.72 {
                            ang = next() * std::f32::consts::TAU;
                        }
                        let courb = (next() - 0.5) * 0.14;
                        let len = (8.0 + next() * 16.0) as usize;
                        let a_fib = ((20.0 + next() * 26.0) * g).round() as u8;
                        let rgb_fib = if mode == ModeTheme::Clair {
                            [112_u8, 86, 58]
                        } else {
                            [16_u8, 14, 12]
                        };
                        for _ in 0..len {
                            let px = (fx.floor() as i32).rem_euclid(n as i32) as usize;
                            let py = (fy.floor() as i32).rem_euclid(n as i32) as usize;
                            let i = (py * n + px) * 4;
                            if a_fib > pixels[i + 3] {
                                pixels[i..i + 3].copy_from_slice(&rgb_fib);
                                pixels[i + 3] = a_fib;
                            }
                            fx += ang.cos() * 0.85;
                            fy += ang.sin() * 0.85;
                            ang += courb;
                        }
                    }
                }
                FamilleRelief::Velin | FamilleRelief::CalepinSatine => {
                    let nb = if famille == FamilleRelief::Velin {
                        (380.0 * g) as usize
                    } else {
                        (180.0 * g) as usize
                    };
                    for _ in 0..nb {
                        let mut fx = next() * n as f32;
                        let mut fy = next() * n as f32;
                        let mut ang = next() * std::f32::consts::TAU;
                        let courb = (next() - 0.5) * 0.22;
                        let len = (4.0 + next() * 9.0) as usize;
                        let a_fib = ((12.0 + next() * 18.0) * g).round() as u8;
                        let rgb_fib = if mode == ModeTheme::Clair {
                            [132_u8, 108, 82]
                        } else {
                            [18_u8, 20, 24]
                        };
                        for _ in 0..len {
                            let px = (fx.floor() as i32).rem_euclid(n as i32) as usize;
                            let py = (fy.floor() as i32).rem_euclid(n as i32) as usize;
                            let i = (py * n + px) * 4;
                            if a_fib > pixels[i + 3] {
                                pixels[i..i + 3].copy_from_slice(&rgb_fib);
                                pixels[i + 3] = a_fib;
                            }
                            fx += ang.cos() * 0.85;
                            fy += ang.sin() * 0.85;
                            ang += courb;
                        }
                    }
                }
                FamilleRelief::RecycleMouchete => {
                    // Petites mouchetures et éclats de pâte recyclée très reconnaissables
                    let nb = (820.0 * g) as usize;
                    for _ in 0..nb {
                        let cx = (next() * n as f32) as usize % n;
                        let cy = (next() * n as f32) as usize % n;
                        let a_m = ((24.0 + next() * 36.0) * g).round() as u8;
                        let est_clair = next() > 0.72;
                        let rgb_m = match (mode, est_clair) {
                            (ModeTheme::Clair, false) => [92_u8, 76, 56],
                            (ModeTheme::Clair, true) => [252_u8, 247, 232],
                            (ModeTheme::Sombre, false) => [12_u8, 11, 10],
                            (ModeTheme::Sombre, true) => [196_u8, 186, 162],
                        };
                        let taille_m = if next() > 0.65 { 2usize } else { 1usize };
                        for dy in 0..taille_m {
                            for dx in 0..taille_m {
                                let i = (((cy + dy) % n) * n + ((cx + dx) % n)) * 4;
                                if a_m > pixels[i + 3] {
                                    pixels[i..i + 3].copy_from_slice(&rgb_m);
                                    pixels[i + 3] = a_m;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pixels
}

/// Génère une tuile haute fréquence de grain d'encre d'imprimerie et de mine de crayon :
/// minuscules porosités de la couleur du papier qui percent les traits/lettres + micro-points
/// d'encre/graphite pour rompre l'aspect vectoriel numérique lisse et faire sentir le grain.
fn pixels_grain_ecriture(base: Couleur, mode: ModeTheme, grain: f32) -> Vec<u8> {
    let n = TAILLE_TUILE_PAPIER as usize;
    let g = grain.clamp(0.0, 1.0);
    let [br, bg, bb, _] = base.0;
    let encre = if mode == ModeTheme::Clair {
        [34_u8, 31, 27]
    } else {
        [240_u8, 234, 214]
    };
    let mut pixels = vec![0_u8; n * n * 4];
    for y in 0..n {
        let v = (y as f32 + 0.5) / n as f32;
        for x in 0..n {
            let u = (x as f32 + 0.5) / n as f32;
            // Grain de porosité très fin (1 à 2 px) + micro-stries obliques de mine graphite
            let p1 = hache(x as i32, y as i32, 313);
            let p2 = bruit(u, v, 192, 419);
            let strie = bruit(u * 0.7 + v * 0.35, v * 0.9 - u * 0.25, 128, 521);
            let i = (y * n + x) * 4;
            if p1 > 0.72 && p2 > 0.05 {
                // Micro-porosité couleur papier qui laisse respirer les fibres dans l'encre
                let a = ((p1 - 0.72) * 3.5 * (0.48 + 0.42 * g) * 0.42).clamp(0.0, 0.34);
                pixels[i] = br;
                pixels[i + 1] = bg;
                pixels[i + 2] = bb;
                pixels[i + 3] = (a * 255.0).round() as u8;
            } else if p1 < 0.14 && strie > 0.12 {
                // Micro-grain d'encre / poudre de graphite
                let a = ((0.14 - p1) * 4.0 * (0.35 + 0.45 * g) * 0.18).clamp(0.0, 0.14);
                pixels[i..i + 3].copy_from_slice(&encre);
                pixels[i + 3] = (a * 255.0).round() as u8;
            }
        }
    }
    pixels
}

fn charger_texture_png_embarquee(toile: &mut Toile, octets: &[u8]) -> Texture {
    if let Ok((w, h, rgba)) = decoder_image_rgba(octets) {
        let tex = toile.creer_texture(w, h, FormatTexture::Couleur, false);
        toile.ecrire_texture(tex, [0, 0, w, h], &rgba);
        return tex;
    }
    let tex = toile.creer_texture(2, 2, FormatTexture::Couleur, false);
    toile.ecrire_texture(tex, [0, 0, 2, 2], &[244, 232, 152, 255].repeat(4));
    tex
}

/// Crée ou met à jour sur le GPU le jeu complet de textures papier (pâte + 7 reliefs distincts + grain d'écriture + 2 Post-it photo).
pub fn mettre_a_jour_textures_papier(
    toile: &mut Toile,
    existant: Option<JeuTexturesPapier>,
    base: Couleur,
    mode: ModeTheme,
    grain: f32,
) -> JeuTexturesPapier {
    let n = TAILLE_TUILE_PAPIER;
    let jeu = existant.unwrap_or_else(|| JeuTexturesPapier {
        pate: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        relief_marge: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        relief_velin: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        relief_toile: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        relief_bristol: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        relief_aquarelle: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        relief_calepin: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        relief_recycle: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        grain_encre: toile.creer_texture(n, n, FormatTexture::Couleur, false),
        postit_jaune: charger_texture_png_embarquee(toile, POSTIT_JAUNE_PNG),
        postit_kraft: charger_texture_png_embarquee(toile, POSTIT_KRAFT_PNG),
    });
    let p_pate = pixels_pate(base, mode, grain);
    let p_marge = pixels_relief_famille(mode, grain, FamilleRelief::MargeKraft);
    let p_velin = pixels_relief_famille(mode, grain, FamilleRelief::Velin);
    let p_toile = pixels_relief_famille(mode, grain, FamilleRelief::Toile);
    let p_bristol = pixels_relief_famille(mode, grain, FamilleRelief::BristolVertical);
    let p_aqua = pixels_relief_famille(mode, grain, FamilleRelief::AquarelleTorchon);
    let p_cal = pixels_relief_famille(mode, grain, FamilleRelief::CalepinSatine);
    let p_rec = pixels_relief_famille(mode, grain, FamilleRelief::RecycleMouchete);
    let p_encre = pixels_grain_ecriture(base, mode, grain);
    toile.ecrire_texture(jeu.pate, [0, 0, n, n], &p_pate);
    toile.ecrire_texture(jeu.relief_marge, [0, 0, n, n], &p_marge);
    toile.ecrire_texture(jeu.relief_velin, [0, 0, n, n], &p_velin);
    toile.ecrire_texture(jeu.relief_toile, [0, 0, n, n], &p_toile);
    toile.ecrire_texture(jeu.relief_bristol, [0, 0, n, n], &p_bristol);
    toile.ecrire_texture(jeu.relief_aquarelle, [0, 0, n, n], &p_aqua);
    toile.ecrire_texture(jeu.relief_calepin, [0, 0, n, n], &p_cal);
    toile.ecrire_texture(jeu.relief_recycle, [0, 0, n, n], &p_rec);
    toile.ecrire_texture(jeu.grain_encre, [0, 0, n, n], &p_encre);
    jeu
}

/// Pave une texture tuilable sur `zone` à l'échelle `zoom`, ancrée sur l'origine de la fenêtre
/// (un panneau déplacé ne fait pas glisser son grain) et proprement découpée à `zone`.
#[allow(clippy::too_many_arguments)]
fn paver_zone(
    img: &mut Image,
    rep: u32,
    tex: Texture,
    zone: Zone,
    zoom: f32,
    alpha: f32,
    densite: f32,
) {
    if zone.l <= 0.5 || zone.h <= 0.5 || alpha <= 0.005 {
        return;
    }
    let cote = (TAILLE_TUILE_PAPIER as f32 * zoom.max(0.4)).max(64.0);
    let teinte = Couleur([255, 255, 255, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8]);
    img.decouper(Some([
        zone.x * densite,
        zone.y * densite,
        zone.l * densite,
        zone.h * densite,
    ]));
    let i0 = (zone.x / cote).floor() as i32;
    let j0 = (zone.y / cote).floor() as i32;
    let i1 = (zone.droite() / cote).ceil() as i32;
    let j1 = (zone.bas() / cote).ceil() as i32;
    for j in j0..j1 {
        for i in i0..i1 {
            img.vignette(
                tex,
                Vignette {
                    rect: [i as f32 * cote, j as f32 * cote, cote, cote],
                    uv: [0.0, 0.0, 1.0, 1.0],
                    teinte,
                    repere: rep,
                    lecture: Lecture::Image as u32,
                },
            );
        }
    }
    img.decouper(None);
}

/// Pave une texture tuilable sur `zone` à l'échelle `zoom`, découpée aux coins arrondis `rayon`.
#[allow(clippy::too_many_arguments)]
fn paver_zone_arrondie(
    img: &mut Image,
    rep: u32,
    tex: Texture,
    zone: Zone,
    rayon: f32,
    zoom: f32,
    alpha: f32,
    densite: f32,
) {
    if zone.l <= 0.5 || zone.h <= 0.5 || alpha <= 0.005 {
        return;
    }
    let r = rayon.min(zone.l * 0.5).min(zone.h * 0.5).max(0.0);
    if r <= 1.0 {
        paver_zone(img, rep, tex, zone, zoom, alpha, densite);
        return;
    }
    let pas = (1.5 / densite.max(0.5)).max(1.0);
    let n = (r / pas).ceil() as usize;
    let retrait = |dy: f32| r - (r * r - (r - dy.clamp(0.0, r)).powi(2)).max(0.0).sqrt();
    for i in 0..n {
        let dy = (i as f32 + 0.5) * pas;
        let d = retrait(dy);
        paver_zone(
            img,
            rep,
            tex,
            Zone::new(zone.x + d, zone.y + i as f32 * pas, (zone.l - 2.0 * d).max(0.0), pas),
            zoom,
            alpha,
            densite,
        );
    }
    let bande = n as f32 * pas;
    paver_zone(
        img,
        rep,
        tex,
        Zone::new(zone.x, zone.y + bande, zone.l, (zone.h - 2.0 * bande).max(0.0)),
        zoom,
        alpha,
        densite,
    );
    for i in (0..n).rev() {
        let dy = (i as f32 + 0.5) * pas;
        let d = retrait(dy);
        paver_zone(
            img,
            rep,
            tex,
            Zone::new(
                zone.x + d,
                zone.bas() - (i as f32 + 1.0) * pas,
                (zone.l - 2.0 * d).max(0.0),
                pas,
            ),
            zoom,
            alpha,
            densite,
        );
    }
}

/// Peint la pâte nuageuse du papier sur tout le fond de la fenêtre (sous tout le reste).
pub fn peindre_pate_papier(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    jeu: JeuTexturesPapier,
    densite: f32,
) {
    peindre_pate_papier_alpha(img, rep, zone, jeu, 1.0, densite);
}

/// Peint la pâte nuageuse du papier avec opacité réglable (ex. en `FullTheme` par-dessus la jaquette).
pub fn peindre_pate_papier_alpha(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    jeu: JeuTexturesPapier,
    alpha: f32,
    densite: f32,
) {
    paver_zone(img, rep, jeu.pate, zone, 1.0, alpha, densite);
}

/// Pose le relief papier transparent *par-dessus* une zone (y compris les cartes, boutons et texte)
/// en choisissant la texture (vélin ou toilé) et le niveau de zoom selon `niveau`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_relief_papier(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    rayon: f32,
    jeu: JeuTexturesPapier,
    niveau: NiveauPapier,
    grain: f32,
    densite: f32,
) {
    let g = grain.clamp(0.0, 1.0);
    if g <= 0.01 {
        return;
    }
    let (tex, zoom, alpha) = match niveau {
        NiveauPapier::Marge => (jeu.relief_marge, 1.05, (0.78 + 0.22 * g).min(1.0)),
        NiveauPapier::Page => (jeu.relief_velin, 1.0, (0.66 + 0.28 * g).min(0.94)),
        NiveauPapier::Panneau => (jeu.relief_toile, 1.15, (0.76 + 0.24 * g).min(1.0)),
        NiveauPapier::Section => (jeu.relief_bristol, 0.95, (0.74 + 0.24 * g).min(0.98)),
        NiveauPapier::Visu => (jeu.relief_aquarelle, 1.25, (0.82 + 0.18 * g).min(1.0)),
        NiveauPapier::Calepin => (jeu.relief_calepin, 1.0, (0.62 + 0.26 * g).min(0.88)),
        NiveauPapier::Ecran => (jeu.relief_recycle, 0.85, (0.76 + 0.24 * g).min(1.0)),
    };
    paver_zone_arrondie(img, rep, tex, zone, rayon, zoom, alpha, densite);
}

/// Peint la lumière douce théâtrale de Timplanning par-dessus toute la page :
/// flaque chaude haut-gauche (`Ajouter`) + ombre douce des bords (`Multiplier`).
pub fn peindre_lumiere_papier(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    mode: ModeTheme,
    grain: f32,
) {
    let g = grain.clamp(0.0, 1.0);
    if g <= 0.02 || zone.l < 40.0 || zone.h < 40.0 {
        return;
    }
    let [l, h] = [zone.l, zone.h];
    let diag = l.hypot(h);
    let (lampe, force_lampe, ombre_bords) = match mode {
        ModeTheme::Clair => (
            Couleur([255, 250, 236, 255]),
            0.032 * g,
            Couleur([232, 224, 208, 255]),
        ),
        ModeTheme::Sombre => (
            Couleur([255, 244, 220, 255]),
            0.038 * g,
            Couleur([158, 155, 148, 255]),
        ),
    };
    img.disque(
        Disque::plein([zone.x + l * 0.12, zone.y - h * 0.28], diag * 1.05, lampe, rep)
            .degrade(lampe.alpha(force_lampe), lampe.alpha(0.0), [0.0, 0.0], 1.1),
        Melange::Ajouter,
    );
    let centre = [zone.x + l * 0.46, zone.y + h * 0.42];
    let loin = [
        [zone.x, zone.y],
        [zone.droite(), zone.y],
        [zone.x, zone.bas()],
        [zone.droite(), zone.bas()],
    ]
    .iter()
    .map(|c| (c[0] - centre[0]).hypot(c[1] - centre[1]))
    .fold(0.0, f32::max);
    let blanc = Couleur([255, 255, 255, 255]);
    img.disque(
        Disque::plein(centre, loin * 1.02, blanc, rep).degrade(
            blanc,
            ombre_bords,
            [0.0, 0.0],
            2.6,
        ),
        Melange::Multiplier,
    );
}

/// Applique la micro-texture d'encre d'imprimerie ou de crayon à papier par-dessus une zone
/// (textes, titres, tracés) pour faire sentir le grain de la fibre dans l'écriture.
#[allow(clippy::too_many_arguments)]
pub fn peindre_grain_ecriture_papier(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    jeu: JeuTexturesPapier,
    grain: f32,
    style: TextureEcriture,
    densite: f32,
) {
    let g = grain.clamp(0.0, 1.0);
    if g <= 0.02 || zone.l <= 1.0 || zone.h <= 1.0 {
        return;
    }
    let (zoom, alpha) = match style {
        TextureEcriture::EncreImprimerie => (0.68, (0.58 + 0.34 * g).min(0.95)),
        TextureEcriture::CrayonPapier => (0.52, (0.76 + 0.24 * g).min(1.0)),
    };
    paver_zone(img, rep, jeu.grain_encre, zone, zoom, alpha, densite);
}

/// Peint un véritable Post-it photographique réaliste (angles droits nets, grain papier mat,
/// coin bas-droit subtilement relevé et ombre portée photographique transparente) recouvrant `zone`.
/// L'ombre portée dépasse légèrement sur la droite et le bas de `zone` pour un rendu posé sur la feuille.
pub fn peindre_postit_photo(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    jeu: JeuTexturesPapier,
    kraft: bool,
    alpha: f32,
) {
    if zone.l <= 4.0 || zone.h <= 4.0 || alpha <= 0.01 {
        return;
    }
    let tex = if kraft {
        jeu.postit_kraft
    } else {
        jeu.postit_jaune
    };
    // Les PNG détourés incluent ~1,5% de marge haut/gauche et ~6,5%/7,5% d'ombre douce droite/bas
    let debord_g = zone.l * 0.015;
    let debord_h = zone.h * 0.015;
    let debord_d = zone.l * 0.072;
    let debord_b = zone.h * 0.082;
    let rect = [
        zone.x - debord_g,
        zone.y - debord_h,
        zone.l + debord_g + debord_d,
        zone.h + debord_h + debord_b,
    ];
    let teinte = Couleur([255, 255, 255, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8]);
    img.vignette(
        tex,
        Vignette {
            rect,
            uv: [0.0, 0.0, 1.0, 1.0],
            teinte,
            repere: rep,
            lecture: Lecture::Image as u32,
        },
    );
}

/// Peint une vraie réglure de calepin / carnet (lignes horizontales fines + marge verticale carmin)
/// dans une zone de liste défilable.
pub fn peindre_reglure_calepin(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    h_ligne: f32,
    defilement: f32,
    theme: &ThemeBinamp,
) {
    if zone.l < 20.0 || zone.h < 20.0 || h_ligne < 8.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let c_ligne = if clair {
        Couleur([142, 158, 178, 86]) // réglure bleu-gris clair de carnet
    } else {
        Couleur([152, 146, 134, 42]) // fine réglure graphite sur papier noir
    };
    let c_marge = if clair {
        Couleur([194, 72, 56, 108]) // marge verticale carmin de cahier
    } else {
        Couleur([224, 98, 72, 86])
    };
    let decal = defilement.rem_euclid(h_ligne);
    let mut y = zone.y + h_ligne - decal;
    while y < zone.bas() - 1.0 {
        ligne(img, rep, zone.x + 2.0, y, zone.droite() - 2.0, y, c_ligne, 0.75);
        y += h_ligne;
    }
    // Double filet de marge verticale gauche séparant les numéros de pistes des titres
    let x_marge = (zone.x + 32.0).min(zone.droite() - 16.0);
    ligne(img, rep, x_marge, zone.y + 1.0, x_marge, zone.bas() - 1.0, c_marge, 0.85);
    ligne(
        img,
        rep,
        x_marge + 2.0,
        zone.y + 1.0,
        x_marge + 2.0,
        zone.bas() - 1.0,
        c_marge.alpha(0.45),
        0.65,
    );
}

/// Peint un quadrillage discret de papier millimétré / papier à musique derrière la forme d'onde.
pub fn peindre_papier_millimetre(img: &mut Image, rep: u32, zone: Zone, theme: &ThemeBinamp) {
    if zone.l < 24.0 || zone.h < 16.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let c_fin = if clair {
        Couleur([152, 142, 122, 48])
    } else {
        Couleur([148, 142, 130, 32])
    };
    let c_fort = if clair {
        Couleur([132, 120, 100, 78])
    } else {
        Couleur([174, 168, 154, 54])
    };
    let pas = 10.0_f32;
    let mut ix = 1;
    let mut x = zone.x + pas;
    while x < zone.droite() - 1.0 {
        let c = if ix % 5 == 0 { c_fort } else { c_fin };
        ligne(img, rep, x, zone.y + 1.0, x, zone.bas() - 1.0, c, 0.65);
        x += pas;
        ix += 1;
    }
    let mut iy = 1;
    let mut y = zone.y + pas;
    while y < zone.bas() - 1.0 {
        let c = if iy % 3 == 0 { c_fort } else { c_fin };
        ligne(img, rep, zone.x + 1.0, y, zone.droite() - 1.0, y, c, 0.65);
        y += pas;
        iy += 1;
    }
}
