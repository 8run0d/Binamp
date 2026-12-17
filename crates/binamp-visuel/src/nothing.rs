//! Univers graphique **Nothing** (Nothing OS × design industriel dot-matrix en mode portrait) :
//! - Police matricielle **NDot** (points circulaires sur grille 5×7) pour les chiffres, badges et titres courts ;
//! - Banque d'icônes pixel dot-matrix (grille 7×7) pour toutes les commandes de transport ;
//! - Grand **lecteur circulaire rouge tournant** (couronne 48 points LED de progression, disque rouge
//!   signature `#D71921` avec ergots mécaniques, perforations rotatives et médaillon pochette) ;
//! - Forme d'onde et curseurs Volume / Pan entièrement rendus en matrices de points LED ;
//! - Façade complète organisée en **orientation portrait** façon appareil audio / téléphone Nothing.

use crate::carte_perforee::{peindre_carte_perforee, EtatCartePerforee};
use crate::cassette::peindre_cassette;
use crate::deco::TypeDecoration;
use crate::dessin::{cadre_arrondi, ligne, texte, Zone};
use crate::disque::{EtatDisque, GeometrieDisque};
use crate::lecteur_vertical::peindre_lecteur_vertical;
use crate::theme::{BudgetGraphique, ModeTheme, ThemeBinamp};
use crate::transport::{DonneesTransport, GeometrieLegere, GeometrieTransport};
use crate::visu::{courbe_dynamique_onde, ModeFormeOnde};
use binamp_audio::{EtatLecture, FormeOndePiste, TrameAnalyse, NB_BANDES, NB_POINTS_OSCILLO};
use binamp_biblio::ModeRepetition;
use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use toile::{Couleur, Disque, Image, Lecture, Melange, Texture, Toile, Vignette};

// =================================================================================================
// 1. POLICE MATRICIELLE NDOT (GRILLE 5×7 DE POINTS CIRCULAIRES)
// =================================================================================================

/// Retourne le motif bitmap 5×7 (bit 4 = colonne gauche .. bit 0 = colonne droite) d'un caractère.
fn glyphe_ndot_5x7(ch: char) -> [u8; 7] {
    let c = match ch {
        'a'..='z' => ch.to_ascii_uppercase(),
        'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => 'A',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'î' | 'ï' | 'Î' | 'Ï' => 'I',
        'ô' | 'ö' | 'Ô' | 'Ö' => 'O',
        'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' | 'Ç' => 'C',
        other => other,
    };
    match c {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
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
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b01000],
        '-' | '—' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '·' | '•' => [0b00000, 0b00000, 0b00000, 0b00100, 0b00000, 0b00000, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100],
        '(' | '[' => [0b00110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b00110],
        ')' | ']' => [0b01100, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01100],
        '|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        '×' => [0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000],
        _ => [0; 7],
    }
}

/// Largeur logique en pixels d'une chaîne rendue en police matricielle NDot (`pas` = pas de grille).
pub fn largeur_texte_ndot(txt: &str, pas: f32) -> f32 {
    let n = txt.chars().count();
    if n == 0 {
        return 0.0;
    }
    let avance = pas * 6.3;
    (n as f32 - 1.0) * avance + pas * 5.0
}

/// Peint une chaîne en police matricielle **NDot** (vrais points ronds sur grille 5×7).
/// Retourne la largeur effectivement tracée.
#[allow(clippy::too_many_arguments)]
pub fn peindre_texte_ndot(
    img: &mut Image,
    rep: u32,
    txt: &str,
    x: f32,
    y: f32,
    pas: f32,
    couleur: Couleur,
    max_largeur: f32,
) -> f32 {
    let rayon = (pas * 0.41).max(0.65);
    let avance = pas * 6.3;
    let mut cx = x;
    let mut points = Vec::with_capacity(txt.len() * 14);
    for ch in txt.chars() {
        if cx + pas * 5.0 > x + max_largeur + 0.5 {
            break;
        }
        let g = glyphe_ndot_5x7(ch);
        for (row, &bits) in g.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            let py = y + (row as f32 + 0.5) * pas;
            for col in 0..5 {
                if (bits & (1 << (4 - col))) != 0 {
                    let px = cx + (col as f32 + 0.5) * pas;
                    points.push(Disque::plein([px, py], rayon, couleur, rep));
                }
            }
        }
        cx += avance;
    }
    if !points.is_empty() {
        img.disques(&points, Melange::Normal);
    }
    (cx - x).max(0.0)
}

/// Peint un texte NDot aligné à droite dans `z`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_texte_ndot_droite(
    img: &mut Image,
    rep: u32,
    txt: &str,
    z: Zone,
    pas: f32,
    couleur: Couleur,
) {
    let w = largeur_texte_ndot(txt, pas).min(z.l);
    let h = pas * 7.0;
    let x = (z.droite() - w).max(z.x);
    let y = z.y + (z.h - h) * 0.5;
    peindre_texte_ndot(img, rep, txt, x, y, pas, couleur, z.l);
}

/// Peint un texte NDot centré dans `z`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_texte_ndot_centre(
    img: &mut Image,
    rep: u32,
    txt: &str,
    z: Zone,
    pas: f32,
    couleur: Couleur,
) {
    let w = largeur_texte_ndot(txt, pas).min(z.l);
    let h = pas * 7.0;
    let x = z.x + (z.l - w) * 0.5;
    let y = z.y + (z.h - h) * 0.5;
    peindre_texte_ndot(img, rep, txt, x, y, pas, couleur, z.l);
}

// =================================================================================================
// 2. BANQUE D'ICÔNES PIXEL DOT-MATRIX (7×7 POINTS CIRCULAIRES)
// =================================================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconePixelNothing {
    Play,
    Pause,
    Precedent,
    Suivant,
    Stop,
    Aleatoire,
    Repeter,
    Volume,
    Muet,
    Ouvrir,
    Infos,
}

fn matrice_icone_7x7(icone: IconePixelNothing) -> [u8; 7] {
    match icone {
        IconePixelNothing::Play => [
            0b0010000,
            0b0011000,
            0b0011100,
            0b0011110,
            0b0011100,
            0b0011000,
            0b0010000,
        ],
        IconePixelNothing::Pause => [
            0b0110110,
            0b0110110,
            0b0110110,
            0b0110110,
            0b0110110,
            0b0110110,
            0b0110110,
        ],
        IconePixelNothing::Precedent => [
            0b1000010,
            0b1000110,
            0b1001110,
            0b1011110,
            0b1001110,
            0b1000110,
            0b1000010,
        ],
        IconePixelNothing::Suivant => [
            0b0100001,
            0b0110001,
            0b0111001,
            0b0111101,
            0b0111001,
            0b0110001,
            0b0100001,
        ],
        IconePixelNothing::Stop => [
            0b0000000,
            0b0111110,
            0b0111110,
            0b0111110,
            0b0111110,
            0b0111110,
            0b0000000,
        ],
        IconePixelNothing::Aleatoire => [
            0b0000010,
            0b1100111,
            0b0011010,
            0b0001000,
            0b0010110,
            0b1100111,
            0b0000010,
        ],
        IconePixelNothing::Repeter => [
            0b0001000,
            0b0111110,
            0b1001001,
            0b1000001,
            0b1000001,
            0b0111110,
            0b0000000,
        ],
        IconePixelNothing::Volume => [
            0b0001001,
            0b0011010,
            0b1111001,
            0b1111010,
            0b1111001,
            0b0011010,
            0b0001001,
        ],
        IconePixelNothing::Muet => [
            0b0001000,
            0b0011000,
            0b1111101,
            0b1111010,
            0b1111101,
            0b0011000,
            0b0001000,
        ],
        IconePixelNothing::Ouvrir => [
            0b0001000,
            0b0011100,
            0b0111110,
            0b1111111,
            0b0000000,
            0b1111111,
            0b1111111,
        ],
        IconePixelNothing::Infos => [
            0b0011100,
            0b0011100,
            0b0000000,
            0b0011100,
            0b0001100,
            0b0001100,
            0b0011110,
        ],
    }
}

/// Peint une icône pixel dot-matrix 7×7 centrée dans `(cx, cy)` avec un pas `pas`.
pub fn peindre_icone_pixel_nothing(
    img: &mut Image,
    rep: u32,
    icone: IconePixelNothing,
    cx: f32,
    cy: f32,
    pas: f32,
    couleur: Couleur,
) {
    let mat = matrice_icone_7x7(icone);
    let rayon = (pas * 0.42).max(0.75);
    let x0 = cx - 3.5 * pas;
    let y0 = cy - 3.5 * pas;
    let mut pts = Vec::with_capacity(28);
    for (r, &bits) in mat.iter().enumerate() {
        let py = y0 + (r as f32 + 0.5) * pas;
        for c in 0..7 {
            if (bits & (1 << (6 - c))) != 0 {
                let px = x0 + (c as f32 + 0.5) * pas;
                pts.push(Disque::plein([px, py], rayon, couleur, rep));
            }
        }
    }
    if !pts.is_empty() {
        img.disques(&pts, Melange::Normal);
    }
}

// =================================================================================================
// 3. MOTIFS & COMPOSANTS INDUSTRIELS NOTHING OS
// =================================================================================================

/// Peint le fond matriciel discret Nothing OS (micro-grille de points technique).
pub fn peindre_fond_nothing(img: &mut Image, rep: u32, theme: &ThemeBinamp, z: Zone) {
    if theme.budget == BudgetGraphique::Sobre || z.l < 80.0 || z.h < 80.0 {
        return;
    }
    let pas = 16.0_f32;
    let c_pt = match theme.mode {
        ModeTheme::Sombre => Couleur([255, 255, 255, 16]),
        ModeTheme::Clair => Couleur([12, 14, 18, 22]),
    };
    let mut pts = Vec::new();
    let mut y = z.y + 10.0;
    while y < z.bas() - 6.0 {
        let mut x = z.x + 10.0;
        while x < z.droite() - 6.0 {
            pts.push(Disque::plein([x, y], 0.85, c_pt, rep));
            x += pas;
        }
        y += pas;
    }
    if !pts.is_empty() {
        img.disques(&pts, Melange::Normal);
    }
}

/// Peint un séparateur horizontal en pointillés de micro-disques (signature visuelle Nothing OS).
pub fn peindre_ligne_pointillee_nothing(
    img: &mut Image,
    rep: u32,
    x0: f32,
    x1: f32,
    y: f32,
    couleur: Couleur,
) {
    let pas = 6.0_f32;
    let mut pts = Vec::new();
    let mut x = x0 + 2.0;
    while x <= x1 - 2.0 {
        pts.push(Disque::plein([x, y], 0.9, couleur, rep));
        x += pas;
    }
    if !pts.is_empty() {
        img.disques(&pts, Melange::Normal);
    }
}

/// Peint une micro-vis industrielle minimaliste (boîtier transparent Nothing / Teenage Engineering).
fn peindre_vis_nothing(img: &mut Image, rep: u32, cx: f32, cy: f32, theme: &ThemeBinamp) {
    let c_ext = theme.bord_fort.alpha(0.55);
    let c_int = theme.surface_ecran;
    img.disque(
        Disque::plein([cx, cy], 2.8, c_int, rep).lisere(c_ext, 0.9, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    ligne(img, rep, cx - 1.5, cy - 1.5, cx + 1.5, cy + 1.5, c_ext, 0.85);
}

/// Petit vu-mètre vertical stéréo L/R en matrice de points LED (lié au volume de sortie et pics de saturation).
fn peindre_vumetre_points_nothing(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: &TrameAnalyse,
) {
    let nb_rangs = 6usize;
    let pas_y = z.h / nb_rangs as f32;
    let r_pt = (pas_y * 0.34).clamp(1.2, 2.2);
    let x_g = z.x + z.l * 0.28;
    let x_d = z.x + z.l * 0.72;
    let c_off = theme.bord.alpha(0.45);
    let c_haut = if theme.mode == ModeTheme::Clair {
        Couleur([14, 16, 20, 255])
    } else {
        Couleur([255, 255, 255, 255])
    };
    let mut pts = Vec::with_capacity(nb_rangs * 2);
    for (cx, rms, clip) in [
        (x_g, trame.sortie_rms_g.clamp(0.0, 1.0), trame.sortie_clip_g),
        (x_d, trame.sortie_rms_d.clamp(0.0, 1.0), trame.sortie_clip_d),
    ] {
        for i in 0..nb_rangs {
            let frac = (i as f32 + 0.5) / nb_rangs as f32;
            let py = z.bas() - (i as f32 + 0.5) * pas_y;
            let allume = rms >= frac * 0.92;
            let col = if allume {
                if i + 1 == nb_rangs && clip {
                    c_haut
                } else {
                    theme.accent
                }
            } else {
                c_off
            };
            pts.push(Disque::plein([cx, py], r_pt, col, rep));
        }
    }
    img.disques(&pts, Melange::Normal);
}

// =================================================================================================
// 4. ASSET HÉROS : LECTEUR CIRCULAIRE ROUGE NOTHING QUI TOURNE
// =================================================================================================

/// Peint le grand lecteur circulaire rouge Nothing qui tourne :
/// - Couronne extérieure de 48 points LED affichant la progression du morceau ;
/// - Disque rouge signature (`theme.accent`, `#D71921` par défaut) avec sillons fins,
///   3 ergots mécaniques rotatifs à 120°, 12 micro-perforations et index blanc tournant ;
/// - Médaillon central pochette ou moyeu industriel réactif aux basses ;
/// - Pointeur fixe en haut à midi.
#[allow(clippy::too_many_arguments)]
pub fn peindre_lecteur_rouge_nothing(
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    z: Zone,
    disque: &EtatDisque,
    progression: f32,
    en_lecture: bool,
    trame: &TrameAnalyse,
    texture_pochette: Option<Texture>,
    survol: bool,
) -> GeometrieDisque {
    let cote = z.l.min(z.h).max(60.0);
    let cx = z.x + z.l * 0.5;
    let cy = z.y + z.h * 0.5;
    let r_couronne = cote * 0.475;
    let r_disque = cote * 0.415;
    let prog = progression.clamp(0.0, 1.0);
    let basses = if en_lecture {
        trame.energie_basses.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let clair = theme.mode == ModeTheme::Clair;
    let c_rouge = theme.accent;
    let c_rouge_sombre = Couleur([
        (c_rouge.0[0] as f32 * 0.72) as u8,
        (c_rouge.0[1] as f32 * 0.72) as u8,
        (c_rouge.0[2] as f32 * 0.72) as u8,
        255,
    ]);
    let c_encre_forte = if clair {
        Couleur([14, 15, 18, 255])
    } else {
        Couleur([246, 247, 250, 255])
    };
    let c_noyau = Couleur([12, 13, 16, 255]);
    let c_led_off = if clair {
        Couleur([164, 168, 176, 170])
    } else {
        Couleur([62, 66, 76, 175])
    };

    // 1. Couronne extérieure de points LED (48 en portrait, 24 en miniature / barre légère)
    let nb_leds = if r_couronne < 32.0 { 24usize } else { 48usize };
    let idx_tete = ((prog * nb_leds as f32).floor() as usize).min(nb_leds.saturating_sub(1));
    let mut leds = Vec::with_capacity(nb_leds);
    let pas_repere = if nb_leds == 24 { 6 } else { 12 };
    let k_led = if r_couronne < 32.0 { 0.72 } else { 1.0 };
    for i in 0..nb_leds {
        let frac = i as f32 / nb_leds as f32;
        let ang = -FRAC_PI_2 + frac * TAU;
        let lx = cx + r_couronne * ang.cos();
        let ly = cy + r_couronne * ang.sin();
        let est_tete = prog > 0.002 && i == idx_tete;
        let passe = frac <= prog && prog > 0.002;
        let (col, rad) = if est_tete {
            (c_encre_forte, 2.5 * k_led)
        } else if passe {
            (c_rouge, 1.85 * k_led)
        } else if i % pas_repere == 0 {
            (theme.texte_discret.alpha(0.75), 1.65 * k_led)
        } else {
            (c_led_off, 1.35 * k_led)
        };
        leds.push(Disque::plein([lx, ly], rad, col, rep));
    }
    img.disques(&leds, Melange::Normal);

    // 2. Cuve circulaire industrielle + léger halo dynamique en lecture
    let r_cuve = r_disque + 4.0;
    img.disque(
        Disque::plein([cx, cy], r_cuve, theme.surface_ecran, rep)
            .lisere(if survol { c_rouge } else { theme.bord_fort.alpha(0.75) }, 1.2, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    if en_lecture && basses > 0.05 {
        img.disque(
            Disque::plein([cx, cy], r_disque * (1.01 + basses * 0.03), c_rouge.alpha(0.16), rep),
            Melange::Normal,
        );
    }

    // 3. Grand corps de disque ROUGE Nothing qui tourne
    let ang = disque.angle_rad;
    img.disque(
        Disque::plein([cx, cy], r_disque, c_rouge, rep)
            .lisere(c_rouge_sombre, 2.0, 0.0, 0.0, 0.0),
        Melange::Normal,
    );

    // Sillons fins concentriques (rendu vinyle/bobine industriel)
    for &f in &[0.90_f32, 0.80, 0.70, 0.58] {
        img.disque(
            Disque::plein([cx, cy], r_disque * f, Couleur::TRANSPARENT, rep)
                .lisere(Couleur([0, 0, 0, 44]), 0.85, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }

    // 12 perforations matricielles rotatives sur le pourtour rouge (dont 1 repère blanc net)
    let r_perf = r_disque * 0.84;
    let mut perfs = Vec::with_capacity(12);
    for k in 0..12 {
        let a = ang + k as f32 * (TAU / 12.0);
        let px = cx + r_perf * a.cos();
        let py = cy + r_perf * a.sin();
        let col = if k == 0 {
            Couleur([255, 255, 255, 245])
        } else if k % 3 == 0 {
            c_noyau.alpha(0.72)
        } else {
            c_noyau.alpha(0.36)
        };
        let rad = if k == 0 {
            (r_disque * 0.052).clamp(2.8, 5.2)
        } else if k % 3 == 0 {
            (r_disque * 0.040).clamp(2.2, 4.0)
        } else {
            (r_disque * 0.024).clamp(1.4, 2.5)
        };
        perfs.push(Disque::plein([px, py], rad, col, rep));
    }
    img.disques(&perfs, Melange::Normal);

    // 3 branches / repères radiaux rotatifs à 120° façon bobine Nothing Recorder
    for k in 0..3 {
        let a = ang + k as f32 * (TAU / 3.0);
        let x0 = cx + r_disque * 0.48 * a.cos();
        let y0 = cy + r_disque * 0.48 * a.sin();
        let x1 = cx + r_disque * 0.74 * a.cos();
        let y1 = cy + r_disque * 0.74 * a.sin();
        let col_br = if k == 0 {
            Couleur([255, 255, 255, 235])
        } else {
            Couleur([14, 15, 18, 130])
        };
        ligne(img, rep, x0, y0, x1, y1, col_br, if k == 0 { 3.0 } else { 2.0 });
    }

    // 4. Médaillon central (pochette tournante sertie ou moyeu mécanique 3 ergots)
    let r_centre = r_disque * 0.46;
    img.disque(
        Disque::plein([cx, cy], r_centre + 3.0, c_noyau, rep)
            .lisere(Couleur([255, 255, 255, 160]), 1.0, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    if let Some(tex) = texture_pochette {
        // Pochette circulaire rotative sertie au cœur du disque rouge
        let mat_rot = ecran_mat
            * Mat4::from_translation(Vec3::new(cx, cy, 0.0))
            * Mat4::from_rotation_z(ang);
        let rep_rot = img.repere(mat_rot);
        img.vignette(
            tex,
            Vignette {
                rect: [-r_centre, -r_centre, r_centre * 2.0, r_centre * 2.0],
                uv: [0.0, 0.0, 1.0, 1.0],
                teinte: Couleur([255, 255, 255, 255]),
                repere: rep_rot,
                lecture: Lecture::Image as u32,
            },
        );
        // Bague centrale mécanique noire + axe rouge
        img.disque(
            Disque::plein([cx, cy], (r_centre * 0.24).clamp(6.0, 11.0), c_noyau, rep)
                .lisere(Couleur([255, 255, 255, 200]), 1.0, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([cx, cy], (r_centre * 0.10).clamp(2.5, 4.5), c_rouge, rep),
            Melange::Normal,
        );
    } else {
        // Moyeu industriel Nothing Recorder : 3 ergots blancs + anneau interne + axe rouge réactif
        img.disque(
            Disque::plein([cx, cy], r_centre * 0.72, Couleur([22, 24, 28, 255]), rep)
                .lisere(Couleur([90, 94, 104, 170]), 1.0, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        for k in 0..3 {
            let a = ang + k as f32 * (TAU / 3.0) + PI / 6.0;
            let ex0 = cx + r_centre * 0.30 * a.cos();
            let ey0 = cy + r_centre * 0.30 * a.sin();
            let ex1 = cx + r_centre * 0.62 * a.cos();
            let ey1 = cy + r_centre * 0.62 * a.sin();
            ligne(img, rep, ex0, ey0, ex1, ey1, Couleur([242, 244, 248, 235]), 2.6);
        }
        let r_axe = (r_centre * (0.20 + basses * 0.05)).clamp(5.0, 11.0);
        img.disque(Disque::plein([cx, cy], r_axe, c_rouge, rep), Melange::Normal);
        img.disque(
            Disque::plein([cx, cy], (r_axe * 0.42).max(2.0), Couleur([255, 255, 255, 245]), rep),
            Melange::Normal,
        );
    }

    // 5. Pointeur fixe en haut à midi (repère industriel de lecture, masqué en format miniature)
    if r_disque >= 28.0 {
        let py_top = cy - r_cuve - 1.0;
        img.polygone(
            rep,
            &[
                [cx, py_top + 6.0, 0.0],
                [cx - 4.2, py_top - 1.5, 0.0],
                [cx + 4.2, py_top - 1.5, 0.0],
            ],
            c_encre_forte,
        );
    }

    GeometrieDisque {
        centre: [cx, cy],
        rayon: r_disque,
    }
}

// =================================================================================================
// 5. FORME D'ONDE & BARRE DE NAVIGATION EN MATRICE DE POINTS LED
// =================================================================================================

#[allow(clippy::too_many_arguments)]
fn peindre_onde_pixel_nothing(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    mode: ModeFormeOnde,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    progression: f32,
    survol_part: Option<f32>,
) {
    cadre_arrondi(img, rep, z, theme.surface_ecran, theme.bord, 1.0, 10.0);
    let inner = z.retrait(5.0);
    if inner.l < 24.0 || inner.h < 14.0 {
        return;
    }
    let prog = progression.clamp(0.0, 1.0);
    let clair = theme.mode == ModeTheme::Clair;
    let c_lu = theme.accent;
    let c_futur = if clair {
        Couleur([146, 150, 158, 220])
    } else {
        Couleur([78, 82, 92, 225])
    };
    let c_eteint = if clair {
        Couleur([200, 204, 212, 110])
    } else {
        Couleur([34, 37, 44, 150])
    };
    let c_tete = if clair {
        Couleur([14, 15, 18, 255])
    } else {
        Couleur([255, 255, 255, 255])
    };

    let nb_col = ((inner.l / 5.4).floor() as usize).clamp(28, 72);
    let pas_x = inner.l / nb_col as f32;
    let nb_rangs = ((inner.h / 4.2).floor() as usize).clamp(5, 9);
    let pas_y = inner.h / nb_rangs as f32;
    let r_pt = (pas_x.min(pas_y) * 0.36).clamp(1.0, 1.85);
    let col_tete = (prog * (nb_col.saturating_sub(1)) as f32).round() as usize;
    let col_survol = survol_part.map(|p| (p.clamp(0.0, 1.0) * (nb_col.saturating_sub(1)) as f32).round() as usize);

    let mut pts = Vec::with_capacity(nb_col * nb_rangs);
    match mode {
        ModeFormeOnde::PisteComplete => {
            let mid = nb_rangs as f32 * 0.5;
            for c in 0..nb_col {
                let amp = if !forme.pics.is_empty() {
                    let idx = (c * forme.pics.len()) / nb_col.max(1);
                    forme.pics.get(idx).copied().unwrap_or(0.2).clamp(0.08, 1.0)
                } else {
                    0.16 + 0.14 * ((c as f32 * 0.55).sin().abs())
                };
                let demi = (amp * mid).max(0.55);
                let est_tete = c == col_tete && prog > 0.002;
                let est_surv = col_survol == Some(c);
                let lu = c < col_tete;
                let px = inner.x + (c as f32 + 0.5) * pas_x;
                for r in 0..nb_rangs {
                    let py = inner.y + (r as f32 + 0.5) * pas_y;
                    let d_mid = ((r as f32 + 0.5) - mid).abs();
                    let allume = d_mid <= demi || est_tete;
                    let col = if est_tete {
                        c_tete
                    } else if est_surv && allume {
                        c_tete.alpha(0.75)
                    } else if allume {
                        if lu { c_lu } else { c_futur }
                    } else {
                        c_eteint
                    };
                    pts.push(Disque::plein([px, py], r_pt, col, rep));
                }
            }
        }
        ModeFormeOnde::OndeHorizontale => {
            let mid_r = (nb_rangs as f32 - 1.0) * 0.5;
            for c in 0..nb_col {
                let t = c as f32 / (nb_col.saturating_sub(1)).max(1) as f32;
                let f = t * (NB_POINTS_OSCILLO - 1) as f32;
                let i0 = (f.floor() as usize).min(NB_POINTS_OSCILLO - 1);
                let i1 = (i0 + 1).min(NB_POINTS_OSCILLO - 1);
                let fr = f - i0 as f32;
                let g = trame.oscillo_g[i0] + (trame.oscillo_g[i1] - trame.oscillo_g[i0]) * fr;
                let d = trame.oscillo_d[i0] + (trame.oscillo_d[i1] - trame.oscillo_d[i0]) * fr;
                let v = courbe_dynamique_onde(0.5 * (g + d));
                let cible_r = (mid_r - v * mid_r).clamp(0.0, (nb_rangs - 1) as f32);
                let r_idx = cible_r.round() as usize;
                let r_min = r_idx.min(nb_rangs / 2);
                let r_max = r_idx.max(nb_rangs / 2);
                let lu = c <= col_tete;
                let est_tete = c == col_tete && prog > 0.002;
                let px = inner.x + (c as f32 + 0.5) * pas_x;
                for r in 0..nb_rangs {
                    let py = inner.y + (r as f32 + 0.5) * pas_y;
                    let col = if est_tete {
                        c_tete
                    } else if r == r_idx {
                        if lu { c_lu } else { c_tete.alpha(0.85) }
                    } else if r >= r_min && r <= r_max {
                        if lu { c_lu.alpha(0.45) } else { c_futur.alpha(0.55) }
                    } else {
                        c_eteint
                    };
                    pts.push(Disque::plein([px, py], r_pt, col, rep));
                }
            }
        }
        ModeFormeOnde::OndeStereo => {
            let demi_r = (nb_rangs / 2).max(2);
            for c in 0..nb_col {
                let t = c as f32 / (nb_col.saturating_sub(1)).max(1) as f32;
                let idx = ((t * (NB_POINTS_OSCILLO - 1) as f32).round() as usize).min(NB_POINTS_OSCILLO - 1);
                let vg = courbe_dynamique_onde(trame.oscillo_g[idx]).abs();
                let vd = courbe_dynamique_onde(trame.oscillo_d[idx]).abs();
                let hg = (vg * demi_r as f32).round() as usize;
                let hd = (vd * demi_r as f32).round() as usize;
                let lu = c <= col_tete;
                let px = inner.x + (c as f32 + 0.5) * pas_x;
                for r in 0..nb_rangs {
                    let py = inner.y + (r as f32 + 0.5) * pas_y;
                    let allume = if r < demi_r {
                        (demi_r - 1 - r) < hg
                    } else {
                        (r - demi_r) < hd
                    };
                    let col = if c == col_tete && prog > 0.002 {
                        c_tete
                    } else if allume {
                        if lu { c_lu } else { c_futur }
                    } else {
                        c_eteint
                    };
                    pts.push(Disque::plein([px, py], r_pt, col, rep));
                }
            }
        }
        ModeFormeOnde::BarresDynamiques => {
            for c in 0..nb_col {
                let bi = (c * NB_BANDES) / nb_col.max(1);
                let val = trame.bandes[bi.min(NB_BANDES - 1)].clamp(0.0, 1.0);
                let pic = trame.pics[bi.min(NB_BANDES - 1)].clamp(0.0, 1.0);
                let n_all = (val * nb_rangs as f32).round() as usize;
                let r_pic = ((pic * nb_rangs as f32).round() as usize).min(nb_rangs);
                let lu = c <= col_tete;
                let px = inner.x + (c as f32 + 0.5) * pas_x;
                for r in 0..nb_rangs {
                    let etage = nb_rangs - 1 - r;
                    let py = inner.y + (r as f32 + 0.5) * pas_y;
                    let col = if r_pic > 0 && etage + 1 == r_pic && pic > 0.05 {
                        c_tete
                    } else if etage < n_all {
                        if lu { c_lu } else { c_futur }
                    } else {
                        c_eteint
                    };
                    pts.push(Disque::plein([px, py], r_pt, col, rep));
                }
            }
        }
        ModeFormeOnde::Vumetre => {
            let n_g = (trame.rms_g.clamp(0.0, 1.0) * nb_col as f32).round() as usize;
            let n_d = (trame.rms_d.clamp(0.0, 1.0) * nb_col as f32).round() as usize;
            let p_g = ((trame.crete_g.clamp(0.0, 1.0) * nb_col as f32).round() as usize)
                .min(nb_col.saturating_sub(1));
            let p_d = ((trame.crete_d.clamp(0.0, 1.0) * nb_col as f32).round() as usize)
                .min(nb_col.saturating_sub(1));
            let mid_r = nb_rangs / 2;
            for c in 0..nb_col {
                let px = inner.x + (c as f32 + 0.5) * pas_x;
                for r in 0..nb_rangs {
                    let py = inner.y + (r as f32 + 0.5) * pas_y;
                    if nb_rangs >= 5 && r == mid_r {
                        continue;
                    }
                    let (n_c, p_c, cr_val) = if r < mid_r {
                        (n_g, p_g, trame.crete_g)
                    } else {
                        (n_d, p_d, trame.crete_d)
                    };
                    let col = if cr_val > 0.03 && c == p_c {
                        c_tete
                    } else if c < n_c {
                        c_lu
                    } else {
                        c_eteint
                    };
                    pts.push(Disque::plein([px, py], r_pt, col, rep));
                }
            }
        }
    }
    img.disques(&pts, Melange::Normal);
}

// =================================================================================================
// 6. BOUTONS & CURSEURS MATRICIELS NOTHING
// =================================================================================================

/// Bouton circulaire industriel Nothing avec icône pixel 7×7 (Play rouge héros ou commandes satellites).
#[allow(clippy::too_many_arguments)]
fn peindre_bouton_rond_nothing(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    icone: IconePixelNothing,
    primaire: bool,
    actif: bool,
    survol: bool,
) {
    let cx = z.x + z.l * 0.5;
    let cy = z.y + z.h * 0.5;
    let r = z.l.min(z.h) * 0.5;
    let clair = theme.mode == ModeTheme::Clair;

    let (fond, bord, encre) = if primaire {
        let f = if survol {
            theme.accent_vif
        } else {
            theme.accent
        };
        (f, f, Couleur([255, 255, 255, 255]))
    } else if actif {
        (
            theme.accent_sombre_fond,
            theme.accent,
            theme.accent,
        )
    } else if survol {
        (
            theme.surface_haute,
            theme.accent,
            if clair { Couleur([12, 14, 18, 255]) } else { Couleur([255, 255, 255, 255]) },
        )
    } else {
        (
            theme.surface_ecran,
            theme.bord_fort.alpha(0.75),
            theme.texte,
        )
    };

    img.disque(
        Disque::plein([cx, cy], r, fond, rep).lisere(bord, if primaire || actif || survol { 1.4 } else { 1.0 }, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    let pas_ic = if primaire { (r * 0.135).clamp(2.4, 3.6) } else { (r * 0.13).clamp(1.8, 2.6) };
    peindre_icone_pixel_nothing(img, rep, icone, cx, cy, pas_ic, encre);
}

/// Pilule utilitaire Nothing avec petite icône pixel à gauche et texte NDot / mono à droite.
#[allow(clippy::too_many_arguments)]
fn peindre_pilule_nothing(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    icone: IconePixelNothing,
    libelle: &str,
    actif: bool,
    survol: bool,
    densite: f32,
) {
    let r = (z.h * 0.5).min(14.0);
    let fond = if actif {
        theme.accent
    } else if survol {
        theme.surface_haute
    } else {
        theme.surface_ecran
    };
    let bord = if actif || survol {
        theme.accent
    } else {
        theme.bord
    };
    let encre = if actif {
        Couleur([255, 255, 255, 255])
    } else if survol {
        theme.texte
    } else {
        theme.texte_secondaire
    };
    cadre_arrondi(img, rep, z, fond, bord, if actif { 1.3 } else { 1.0 }, r);
    let pas_ic = 1.45_f32;
    peindre_icone_pixel_nothing(img, rep, icone, z.x + 12.0, z.y + z.h * 0.5, pas_ic, encre);
    texte(
        toile,
        img,
        rep,
        libelle,
        &theme.police_mono,
        8.2,
        700.0,
        z.x + 22.0,
        z.y + (z.h - 10.5) * 0.5,
        encre,
        densite,
    );
}

/// Curseur segmenté en points LED (Volume 0..1.5 ou Pan -1..+1).
#[allow(clippy::too_many_arguments)]
fn peindre_rail_points_nothing(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    valeur_norm: f32,
    bipolaire: bool,
    survol: bool,
) {
    cadre_arrondi(
        img,
        rep,
        z,
        theme.surface_ecran,
        if survol { theme.accent } else { theme.bord },
        1.0,
        z.h * 0.5,
    );
    let inner = z.retrait(5.0);
    let nb = ((inner.l / 7.5).floor() as usize).clamp(11, 28);
    let pas = inner.l / (nb.saturating_sub(1)).max(1) as f32;
    let cy = z.y + z.h * 0.5;
    let c_off = theme.bord.alpha(0.55);
    let c_tete = if theme.mode == ModeTheme::Clair {
        Couleur([14, 15, 18, 255])
    } else {
        Couleur([255, 255, 255, 255])
    };
    let mut pts = Vec::with_capacity(nb);
    if bipolaire {
        let centre_idx = nb / 2;
        let cur_idx = ((valeur_norm.clamp(0.0, 1.0) * (nb - 1) as f32).round() as usize).min(nb - 1);
        let a = cur_idx.min(centre_idx);
        let b = cur_idx.max(centre_idx);
        for i in 0..nb {
            let px = inner.x + i as f32 * pas;
            let (col, rad) = if i == cur_idx {
                (c_tete, 2.7)
            } else if i >= a && i <= b {
                (theme.accent, 1.8)
            } else if i == centre_idx {
                (theme.texte_discret, 1.8)
            } else {
                (c_off, 1.35)
            };
            pts.push(Disque::plein([px, cy], rad, col, rep));
        }
    } else {
        let v = valeur_norm.clamp(0.0, 1.0);
        let n_all = (v * nb as f32).round() as usize;
        let idx_tete = ((v * (nb - 1) as f32).round() as usize).min(nb - 1);
        for i in 0..nb {
            let px = inner.x + i as f32 * pas;
            let (col, rad) = if v > 0.01 && i == idx_tete {
                (c_tete, 2.8)
            } else if i < n_all {
                (theme.accent, 1.9)
            } else {
                (c_off, 1.35)
            };
            pts.push(Disque::plein([px, cy], rad, col, rep));
        }
    }
    img.disques(&pts, Melange::Normal);
}

// =================================================================================================
// 7. FAÇADE COMPLÈTE DU CORPS EN MODE PORTRAIT (NOTHING OS)
// =================================================================================================

fn formater_chrono_nothing(sec: f64, avec_ms: bool) -> String {
    let s = sec.max(0.0);
    let tot = s.floor() as u64;
    let m = tot / 60;
    let r = tot % 60;
    if avec_ms {
        let cs = ((s - tot as f64) * 100.0).floor().min(99.0) as u64;
        format!("{m:02}:{r:02}.{cs:02}")
    } else {
        format!("{m:02}:{r:02}")
    }
}

fn tronquer_court(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else if max > 1 {
        let mut out: String = s.chars().take(max - 1).collect();
        out.push('…');
        out
    } else {
        String::new()
    }
}

/// Peint le panneau de transport complet du thème **Nothing** en **orientation portrait** :
/// châssis industriel vertical, bandeau télémétrie NDot + VU points, grand lecteur rouge tournant,
/// titre & chronomètre NDot, forme d'onde en matrice de points, boutons ronds pixel, pilules
/// utilitaires et curseurs Volume / Pan en points LED.
#[allow(clippy::too_many_arguments)]
pub fn peindre_transport_nothing(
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
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieTransport {
    let mut geo = GeometrieTransport {
        zone_corps: z,
        ..Default::default()
    };
    if z.l < 220.0 || z.h < 280.0 {
        return geo;
    }

    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let en_lecture = d.etat == EtatLecture::EnLecture;
    let prog = if d.duree_sec > 0.01 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    // Châssis industriel portrait aux coins généreux + micro-grille + 4 vis aux coins
    cadre_arrondi(img, rep, z, theme.surface, theme.bord_fort.alpha(0.70), 1.2, 18.0);
    peindre_fond_nothing(img, rep, theme, z.retrait(4.0));
    peindre_vis_nothing(img, rep, z.x + 11.0, z.y + 11.0, theme);
    peindre_vis_nothing(img, rep, z.droite() - 11.0, z.y + 11.0, theme);
    peindre_vis_nothing(img, rep, z.x + 11.0, z.bas() - 11.0, theme);
    peindre_vis_nothing(img, rep, z.droite() - 11.0, z.bas() - 11.0, theme);

    let inner = z.retrait(16.0);
    let mut cy = inner.y;

    // ——— 1. Bandeau télémétrie NDot + LED d'état rouge + mini VU-mètre sortie à droite ———
    let h_tete = 26.0;
    let led_allumee = en_lecture && ((d.temps_anim * 2.2).sin() > -0.35);
    let col_led = if en_lecture {
        if led_allumee {
            theme.accent
        } else {
            theme.accent.alpha(0.40)
        }
    } else {
        theme.texte_discret
    };
    img.disque(Disque::plein([inner.x + 5.0, cy + 12.0], 4.0, col_led, rep), Melange::Normal);
    let tag_etat = match d.etat {
        EtatLecture::EnLecture => "PLAY",
        EtatLecture::EnPause => "PAUSE",
        EtatLecture::Arrete => "IDLE",
    };
    peindre_texte_ndot(
        img,
        rep,
        tag_etat,
        inner.x + 15.0,
        cy + 5.0,
        2.0,
        if en_lecture { theme.accent } else { theme.texte_secondaire },
        90.0,
    );

    let badge_audio = if d.infos.frequence_hz > 0 {
        format!(
            "{} {:.0}K",
            d.infos.codec.to_ascii_uppercase(),
            d.infos.frequence_hz as f32 / 1000.0
        )
    } else {
        "N·OS // AUDIO".into()
    };
    let z_vu = Zone::new(inner.droite() - 18.0, cy + 1.0, 18.0, h_tete - 2.0);
    peindre_vumetre_points_nothing(img, rep, theme, z_vu, trame);
    peindre_texte_ndot_droite(
        img,
        rep,
        &badge_audio,
        Zone::new(inner.x + 96.0, cy, (z_vu.x - inner.x - 104.0).max(40.0), h_tete),
        1.75,
        theme.texte_discret,
    );
    cy += h_tete + 4.0;
    peindre_ligne_pointillee_nothing(img, rep, inner.x, inner.droite(), cy, theme.bord);
    cy += 8.0;

    // Calcul de la hauteur réservée aux commandes du bas pour donner le maximum de place au lecteur rouge
    let h_meta = 48.0;
    let h_onde = 44.0;
    let h_transport_btns = 58.0;
    let h_pilules = 26.0;
    let h_vol_pan = 52.0;
    let h_bas_fixe = h_meta + 8.0 + h_onde + 12.0 + h_transport_btns + 10.0 + h_pilules + 10.0 + h_vol_pan;
    let h_heros = (inner.bas() - cy - h_bas_fixe - 12.0).clamp(112.0, 250.0);

    // ——— 2. HÉROS : Grand lecteur circulaire rouge Nothing (ou décoration choisie) ———
    let z_heros = Zone::new(inner.x, cy, inner.l, h_heros);
    if d.decoration.occupe_emplacement_corps() {
        match d.decoration {
            TypeDecoration::Cassette => {
                let w_c = (z_heros.l * 0.86).min(z_heros.h * 1.48).clamp(150.0, 240.0);
                let h_c = (w_c / 1.48).min(z_heros.h - 6.0);
                let zc = Zone::new(
                    z_heros.x + (z_heros.l - w_c) * 0.5,
                    z_heros.y + (z_heros.h - h_c) * 0.5,
                    w_c,
                    h_c,
                );
                let gc = peindre_cassette(
                    toile,
                    img,
                    rep,
                    theme,
                    zc,
                    disque,
                    d.style_cassette,
                    prog,
                    d.titre,
                    d.artiste,
                    if d.infos.codec.is_empty() { "N-90" } else { &d.infos.codec },
                    d.options_disque.texture_jaquette,
                    d.palette_deco,
                    survol,
                    densite,
                );
                geo.zone_cassette = gc.boite;
                geo.disque = gc.bobine_gauche;
                geo.disque_secondaire = Some(gc.bobine_droite);
            }
            TypeDecoration::LecteurVertical => {
                let h_l = (z_heros.h - 6.0).clamp(108.0, 200.0);
                let w_l = (h_l * 0.94).min(z_heros.l - 12.0);
                let zl = Zone::new(
                    z_heros.x + (z_heros.l - w_l) * 0.5,
                    z_heros.y + (z_heros.h - h_l) * 0.5,
                    w_l,
                    h_l,
                );
                let gl = peindre_lecteur_vertical(
                    toile,
                    img,
                    rep,
                    ecran_mat,
                    theme,
                    zl,
                    disque,
                    d.style_lecteur_vertical,
                    &d.options_disque,
                    d.palette_deco,
                    en_lecture,
                    survol,
                    densite,
                );
                geo.zone_cassette = gl.boite;
                geo.disque = gl.disque;
            }
            TypeDecoration::CartePerforee => {
                let h_cp = (z_heros.h - 6.0).clamp(112.0, 200.0);
                let w_cp = (h_cp * 0.96).min(z_heros.l - 12.0);
                let zcp = Zone::new(
                    z_heros.x + (z_heros.l - w_cp) * 0.5,
                    z_heros.y + (z_heros.h - h_cp) * 0.5,
                    w_cp,
                    h_cp,
                );
                let etat_cp = EtatCartePerforee {
                    phase: d.temps_anim * 0.72 + disque.angle_rad * 0.14,
                    progression: prog,
                    en_lecture,
                    energie: trame.rms_g.max(trame.rms_d),
                    bandes: &trame.bandes,
                    titre: d.titre,
                    format_audio: &d.infos.codec,
                };
                let gcp = peindre_carte_perforee(
                    img,
                    rep,
                    zcp,
                    &etat_cp,
                    d.style_carte,
                    theme,
                    d.palette_deco,
                    densite,
                );
                geo.zone_cassette = gcp.cadre;
            }
            TypeDecoration::ImageFixe => {
                let cote = (z_heros.h - 10.0).min(z_heros.l - 24.0).clamp(104.0, 210.0);
                let zq = Zone::new(
                    z_heros.x + (z_heros.l - cote) * 0.5,
                    z_heros.y + (z_heros.h - cote) * 0.5,
                    cote,
                    cote,
                );
                cadre_arrondi(
                    img,
                    rep,
                    zq,
                    theme.surface_ecran,
                    if sur(zq) { theme.accent } else { theme.bord_fort },
                    1.2,
                    14.0,
                );
                if let Some(tex) = d.options_disque.texture_jaquette {
                    let iz = zq.retrait(4.0);
                    img.vignette(
                        tex,
                        Vignette {
                            rect: [iz.x, iz.y, iz.l, iz.h],
                            uv: [0.0, 0.0, 1.0, 1.0],
                            teinte: Couleur([255, 255, 255, 255]),
                            repere: rep,
                            lecture: Lecture::Image as u32,
                        },
                    );
                } else {
                    peindre_texte_ndot_centre(img, rep, "N·OS", zq, 3.0, theme.accent);
                }
                geo.zone_cassette = zq;
            }
            TypeDecoration::Disque | TypeDecoration::Aucune | TypeDecoration::FullTheme => {
                let surv_d = survol.is_some_and(|[px, py]| {
                    let c = z_heros.centre();
                    let r = z_heros.l.min(z_heros.h) * 0.45;
                    (px - c[0]).powi(2) + (py - c[1]).powi(2) <= r * r
                });
                geo.disque = peindre_lecteur_rouge_nothing(
                    img,
                    rep,
                    ecran_mat,
                    theme,
                    z_heros,
                    disque,
                    prog,
                    en_lecture,
                    trame,
                    d.options_disque.texture_pochette,
                    surv_d,
                );
            }
        }
    } else {
        // Même en Aucune / FullTheme, garder le compteur NDot géant en héros portrait
        let txt_hero = formater_chrono_nothing(d.position_sec, false);
        peindre_texte_ndot_centre(img, rep, &txt_hero, z_heros, 5.2, theme.accent);
    }
    cy += h_heros + 6.0;
    peindre_ligne_pointillee_nothing(img, rep, inner.x, inner.droite(), cy, theme.bord);
    cy += 8.0;

    // ——— 3. Bloc Identité piste (gauche) + Chronomètre NDot (droite) ———
    let w_chrono = if d.minutage_millisecondes { 132.0 } else { 104.0 };
    let z_chrono = Zone::new(inner.droite() - w_chrono, cy, w_chrono, h_meta);
    geo.zone_minutage = z_chrono;
    let z_meta = Zone::new(inner.x, cy, (z_chrono.x - inner.x - 10.0).max(90.0), h_meta);

    let titre_aff = if d.titre.is_empty() {
        "AUCUNE PISTE"
    } else {
        d.titre
    };
    let max_t = ((z_meta.l / 7.8) as usize).max(12);
    let titre_tr = tronquer_court(titre_aff, max_t);
    let z_titre = Zone::new(z_meta.x, z_meta.y, z_meta.l, 22.0);
    let surv_t = !d.titre.is_empty() && sur(z_titre);
    texte(
        toile,
        img,
        rep,
        &titre_tr,
        &theme.police_sans,
        15.0,
        700.0,
        z_meta.x,
        z_meta.y + 1.0,
        if surv_t { theme.accent } else { theme.texte },
        densite,
    );
    if !d.titre.is_empty() {
        geo.zone_titre = z_titre;
    }
    let sous = match (d.artiste.is_empty(), d.album.is_empty()) {
        (false, false) => format!("{} · {}", d.artiste, d.album),
        (false, true) => d.artiste.to_string(),
        (true, false) => d.album.to_string(),
        (true, true) => "Glisser ou ouvrir un fichier audio".into(),
    };
    texte(
        toile,
        img,
        rep,
        &tronquer_court(&sous, ((z_meta.l / 6.0) as usize).max(14)),
        &theme.police_sans,
        11.2,
        500.0,
        z_meta.x,
        z_meta.y + 24.0,
        theme.texte_secondaire,
        densite,
    );

    let surv_c = sur(z_chrono);
    let (temps_p, temps_s) = if d.minutage_restant && d.duree_sec > 0.01 {
        let rest = (d.duree_sec - d.position_sec).max(0.0);
        (
            format!("-{}", formater_chrono_nothing(rest, d.minutage_millisecondes)),
            format!("/ {}", formater_chrono_nothing(d.duree_sec, false)),
        )
    } else {
        (
            formater_chrono_nothing(d.position_sec, d.minutage_millisecondes),
            format!("/ {}", formater_chrono_nothing(d.duree_sec, false)),
        )
    };
    let pas_ch = if d.minutage_millisecondes { 2.15 } else { 2.85 };
    peindre_texte_ndot_droite(
        img,
        rep,
        &temps_p,
        Zone::new(z_chrono.x, z_chrono.y + 1.0, z_chrono.l, 24.0),
        pas_ch,
        if surv_c { theme.accent } else { theme.texte },
    );
    peindre_texte_ndot_droite(
        img,
        rep,
        &temps_s,
        Zone::new(z_chrono.x, z_chrono.y + 27.0, z_chrono.l, 16.0),
        1.7,
        theme.texte_discret,
    );
    cy += h_meta + 8.0;

    // ——— 4. Forme d'onde pixel LED interactive ———
    geo.forme_onde = Zone::new(inner.x, cy, inner.l, h_onde);
    let survol_part = survol.and_then(|[px, py]| {
        if geo.forme_onde.contient(px, py) {
            Some(((px - geo.forme_onde.x) / geo.forme_onde.l.max(1.0)).clamp(0.0, 1.0))
        } else {
            None
        }
    });
    peindre_onde_pixel_nothing(
        img,
        rep,
        theme,
        geo.forme_onde,
        d.mode_forme_onde,
        forme,
        trame,
        prog,
        survol_part,
    );
    cy += h_onde + 12.0;

    // ——— 5. Transport principal en portrait : boutons ronds pixel + gros PLAY ROUGE au centre ———
    let d_play = 54.0_f32;
    let d_sat = 38.0_f32;
    let gap_b = ((inner.l - d_play - 3.0 * d_sat) / 4.0).clamp(10.0, 26.0);
    let tot_b = d_sat + gap_b + d_play + gap_b + d_sat + gap_b + d_sat;
    let x0_b = inner.x + ((inner.l - tot_b) * 0.5).max(0.0);
    let cy_b = cy + h_transport_btns * 0.5;

    geo.precedent = Zone::new(x0_b, cy_b - d_sat * 0.5, d_sat, d_sat);
    geo.lecture = Zone::new(geo.precedent.droite() + gap_b, cy_b - d_play * 0.5, d_play, d_play);
    geo.stop = Zone::new(geo.lecture.droite() + gap_b, cy_b - d_sat * 0.5, d_sat, d_sat);
    geo.suivant = Zone::new(geo.stop.droite() + gap_b, cy_b - d_sat * 0.5, d_sat, d_sat);

    peindre_bouton_rond_nothing(
        img,
        rep,
        theme,
        geo.precedent,
        IconePixelNothing::Precedent,
        false,
        false,
        sur(geo.precedent),
    );
    peindre_bouton_rond_nothing(
        img,
        rep,
        theme,
        geo.lecture,
        if en_lecture {
            IconePixelNothing::Pause
        } else {
            IconePixelNothing::Play
        },
        true,
        en_lecture,
        sur(geo.lecture),
    );
    if (d.vitesse_lecture - 1.0).abs() >= 0.015 {
        let lbl_v = format!("{:.2}X", d.vitesse_lecture);
        let z_bv = Zone::new(geo.lecture.x - 10.0, geo.lecture.bas() + 1.0, geo.lecture.l + 20.0, 11.0);
        geo.badge_vitesse = z_bv;
        peindre_texte_ndot_centre(img, rep, &lbl_v, z_bv, 1.25, theme.accent);
    }
    peindre_bouton_rond_nothing(
        img,
        rep,
        theme,
        geo.stop,
        IconePixelNothing::Stop,
        false,
        false,
        sur(geo.stop),
    );
    peindre_bouton_rond_nothing(
        img,
        rep,
        theme,
        geo.suivant,
        IconePixelNothing::Suivant,
        false,
        false,
        sur(geo.suivant),
    );
    cy += h_transport_btns + 10.0;

    // ——— 6. Rangée utilitaire : 4 pilules pixel (ALÉAT · RÉP · INFOS · OUVRIR) ———
    let gap_p = 6.0;
    let w_p = ((inner.l - 3.0 * gap_p) / 4.0).floor();
    let w_p_der = (inner.l - 3.0 * gap_p - 3.0 * w_p).max(52.0);
    geo.aleatoire = Zone::new(inner.x, cy, w_p, h_pilules);
    geo.repetition = Zone::new(geo.aleatoire.droite() + gap_p, cy, w_p, h_pilules);
    geo.bouton_tags = Zone::new(geo.repetition.droite() + gap_p, cy, w_p, h_pilules);
    geo.bouton_ouvrir = Zone::new(geo.bouton_tags.droite() + gap_p, cy, w_p_der, h_pilules);

    let (rep_lib, rep_act) = match d.repetition {
        ModeRepetition::Aucune => ("RÉP", false),
        ModeRepetition::Liste => ("RÉP ∞", true),
        ModeRepetition::Piste => ("RÉP 1", true),
    };

    peindre_pilule_nothing(
        toile,
        img,
        rep,
        theme,
        geo.aleatoire,
        IconePixelNothing::Aleatoire,
        "ALÉAT",
        d.aleatoire,
        sur(geo.aleatoire),
        densite,
    );
    peindre_pilule_nothing(
        toile,
        img,
        rep,
        theme,
        geo.repetition,
        IconePixelNothing::Repeter,
        rep_lib,
        rep_act,
        sur(geo.repetition),
        densite,
    );
    peindre_pilule_nothing(
        toile,
        img,
        rep,
        theme,
        geo.bouton_tags,
        IconePixelNothing::Infos,
        "INFOS",
        false,
        sur(geo.bouton_tags),
        densite,
    );
    peindre_pilule_nothing(
        toile,
        img,
        rep,
        theme,
        geo.bouton_ouvrir,
        IconePixelNothing::Ouvrir,
        "OUVRIR",
        false,
        sur(geo.bouton_ouvrir),
        densite,
    );
    cy += h_pilules + 10.0;
    peindre_ligne_pointillee_nothing(img, rep, inner.x, inner.droite(), cy, theme.bord);
    cy += 8.0;

    // ——— 7. Sliders Volume & Pan en matrice de points LED ———
    let h_ligne_v = 20.0;
    geo.muet = Zone::new(inner.x, cy, 26.0, h_ligne_v);
    let surv_m = sur(geo.muet);
    cadre_arrondi(
        img,
        rep,
        geo.muet,
        if d.muet { theme.accent } else { theme.surface_ecran },
        if d.muet || surv_m { theme.accent } else { theme.bord },
        1.0,
        10.0,
    );
    peindre_icone_pixel_nothing(
        img,
        rep,
        if d.muet || d.volume <= 0.005 {
            IconePixelNothing::Muet
        } else {
            IconePixelNothing::Volume
        },
        geo.muet.x + 13.0,
        geo.muet.y + h_ligne_v * 0.5,
        1.5,
        if d.muet { Couleur([255, 255, 255, 255]) } else { theme.texte },
    );
    let w_pct = 42.0;
    let x_rail_v = geo.muet.droite() + 7.0;
    geo.barre_volume = Zone::new(x_rail_v, cy, (inner.droite() - x_rail_v - w_pct - 6.0).max(80.0), h_ligne_v);
    let v_norm = if d.muet { 0.0 } else { (d.volume / 1.5).clamp(0.0, 1.0) };
    peindre_rail_points_nothing(img, rep, theme, geo.barre_volume, v_norm, false, sur(geo.barre_volume));
    let pct_v = if d.muet {
        "MUTE".to_string()
    } else {
        format!("{}%", (d.volume * 100.0).round() as i32)
    };
    peindre_texte_ndot_droite(
        img,
        rep,
        &pct_v,
        Zone::new(inner.droite() - w_pct, cy, w_pct, h_ligne_v),
        1.65,
        if d.muet { theme.accent } else { theme.texte_secondaire },
    );

    cy += h_ligne_v + 6.0;
    let h_ligne_p = 18.0;
    peindre_texte_ndot(img, rep, "PAN", inner.x + 1.0, cy + 3.0, 1.55, theme.texte_discret, 32.0);
    let x_rail_p = inner.x + 33.0;
    geo.barre_balance = Zone::new(x_rail_p, cy, (inner.droite() - x_rail_p - w_pct - 6.0).max(80.0), h_ligne_p);
    let pan_norm = ((d.balance + 1.0) * 0.5).clamp(0.0, 1.0);
    peindre_rail_points_nothing(img, rep, theme, geo.barre_balance, pan_norm, true, sur(geo.barre_balance));
    let pan_txt = if d.balance.abs() < 0.03 {
        "C".to_string()
    } else if d.balance < 0.0 {
        format!("L{}", (-d.balance * 100.0).round() as i32)
    } else {
        format!("R{}", (d.balance * 100.0).round() as i32)
    };
    peindre_texte_ndot_droite(
        img,
        rep,
        &pan_txt,
        Zone::new(inner.droite() - w_pct, cy, w_pct, h_ligne_p),
        1.55,
        theme.texte_discret,
    );

    geo
}

/// Peint la barre compacte (mode léger / shade) dans l'esthétique Nothing OS.
#[allow(clippy::too_many_arguments)]
pub fn peindre_barre_legere_nothing(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    disque: &EtatDisque,
    trame: &TrameAnalyse,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieLegere {
    let mut geo = GeometrieLegere::default();
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let en_lecture = d.etat == EtatLecture::EnLecture;
    let prog = if d.duree_sec > 0.01 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    cadre_arrondi(img, rep, z, theme.surface, theme.bord_fort.alpha(0.75), 1.1, 14.0);
    let mut cx = z.x + 8.0;
    let cote_d = (z.h - 10.0).clamp(26.0, 38.0);
    let z_d = Zone::new(cx, z.y + (z.h - cote_d) * 0.5, cote_d, cote_d);
    geo.disque = peindre_lecteur_rouge_nothing(
        img,
        rep,
        ecran_mat,
        theme,
        z_d,
        disque,
        prog,
        en_lecture,
        trame,
        d.options_disque.texture_pochette,
        sur(z_d),
    );
    cx = z_d.droite() + 8.0;

    let d_btn = (z.h - 14.0).clamp(22.0, 28.0);
    let d_play = (z.h - 10.0).clamp(26.0, 34.0);
    let cy_m = z.y + z.h * 0.5;
    geo.precedent = Zone::new(cx, cy_m - d_btn * 0.5, d_btn, d_btn);
    cx = geo.precedent.droite() + 5.0;
    geo.lecture = Zone::new(cx, cy_m - d_play * 0.5, d_play, d_play);
    cx = geo.lecture.droite() + 5.0;
    geo.stop = Zone::new(cx, cy_m - d_btn * 0.5, d_btn, d_btn);
    cx = geo.stop.droite() + 5.0;
    geo.suivant = Zone::new(cx, cy_m - d_btn * 0.5, d_btn, d_btn);
    cx = geo.suivant.droite() + 10.0;

    peindre_bouton_rond_nothing(img, rep, theme, geo.precedent, IconePixelNothing::Precedent, false, false, sur(geo.precedent));
    peindre_bouton_rond_nothing(
        img,
        rep,
        theme,
        geo.lecture,
        if en_lecture { IconePixelNothing::Pause } else { IconePixelNothing::Play },
        true,
        en_lecture,
        sur(geo.lecture),
    );
    peindre_bouton_rond_nothing(img, rep, theme, geo.stop, IconePixelNothing::Stop, false, false, sur(geo.stop));
    peindre_bouton_rond_nothing(img, rep, theme, geo.suivant, IconePixelNothing::Suivant, false, false, sur(geo.suivant));

    // Droite : bouton complet + volume points
    let w_comp = 58.0;
    geo.bouton_complet = Zone::new(z.droite() - w_comp - 8.0, cy_m - 11.0, w_comp, 22.0);
    cadre_arrondi(
        img,
        rep,
        geo.bouton_complet,
        if sur(geo.bouton_complet) { theme.accent } else { theme.surface_ecran },
        if sur(geo.bouton_complet) { theme.accent } else { theme.bord },
        1.0,
        11.0,
    );
    peindre_texte_ndot_centre(
        img,
        rep,
        "FULL",
        geo.bouton_complet,
        1.5,
        if sur(geo.bouton_complet) { Couleur([255, 255, 255, 255]) } else { theme.texte },
    );

    let w_vol = 84.0;
    geo.barre_volume = Zone::new(geo.bouton_complet.x - w_vol - 8.0, cy_m - 8.0, w_vol, 16.0);
    let v_norm = if d.muet { 0.0 } else { (d.volume / 1.5).clamp(0.0, 1.0) };
    peindre_rail_points_nothing(img, rep, theme, geo.barre_volume, v_norm, false, sur(geo.barre_volume));

    // Centre : titre + rail de progression en points LED
    let w_centre = (geo.barre_volume.x - cx - 10.0).max(60.0);
    geo.zone_titre = Zone::new(cx, z.y + 5.0, w_centre, 16.0);
    let titre_aff = if d.titre.is_empty() { "AUCUNE PISTE" } else { d.titre };
    texte(
        toile,
        img,
        rep,
        &tronquer_court(titre_aff, ((w_centre / 6.8) as usize).max(10)),
        &theme.police_sans,
        11.5,
        700.0,
        geo.zone_titre.x,
        geo.zone_titre.y,
        if sur(geo.zone_titre) { theme.accent } else { theme.texte },
        densite,
    );
    geo.barre_prog = Zone::new(cx, z.bas() - 19.0, w_centre, 13.0);
    peindre_rail_points_nothing(img, rep, theme, geo.barre_prog, prog, false, sur(geo.barre_prog));

    geo
}
