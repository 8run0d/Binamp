//! Matière métallique hyper-réaliste du thème Hi-Fi :
//! - texture GPU procédurale d'aluminium brossé anodisé sans couture (stries horizontales fines) ;
//! - plaques métalliques usinées avec chanfreins CNC, reflets spéculaires et visserie discrète ;
//! - boutons métalliques 3D en relief avec micro-LED encastrée ;
//! - écrans verre noir OLED/Marantz et cadre téléviseur Ultra HD contemporain.

use crate::dessin::{cadre_arrondi, ligne, rect, rect_arrondi, Zone};
use crate::hifi_pbr::{mettre_a_jour_sprites_hifi, JeuSpritesHifi};
use crate::theme::{melanger, ModeTheme, ThemeBinamp};
use toile::{Couleur, Disque, FormatTexture, Image, Melange, Texture, Toile, Vignette};

/// Taille de la tuile procédurale d'aluminium brossé sans couture.
pub const TAILLE_TUILE_METAL: u32 = 512;

/// Textures GPU d'aluminium brossé anodisé et sprites PBR générés une seule fois par climat.
#[derive(Clone, Copy, Debug)]
pub struct JeuTexturesMetal {
    /// Plaque de base en aluminium brossé opaque (fond général).
    pub plaque: Texture,
    /// Voile de micro-stries horizontales semi-transparentes (à superposer aux plaques et boutons).
    pub brossage: Texture,
    /// Banque complète de sprites PBR photoréalistes (Marantz, BRIK, 1176LN, série 500, CRT).
    pub sprites: JeuSpritesHifi,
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

/// Génère la tuile 512×512 d'aluminium brossé anodisé (stries horizontales fines sans couture).
fn pixels_alu_plaque(base: Couleur, mode: ModeTheme) -> Vec<u8> {
    let n = TAILLE_TUILE_METAL as usize;
    let mut pixels = vec![0u8; n * n * 4];
    let [br, bg, bb, _] = base.0;
    let est_clair = mode == ModeTheme::Clair;
    let amp_ligne = if est_clair { 9.5_f32 } else { 7.2_f32 };
    let amp_grain = if est_clair { 3.5_f32 } else { 2.8_f32 };

    // Profil horizontal périodique par rangée (stries continues du brossage mécanique)
    let mut profil_y = vec![0.0_f32; n];
    for y in 0..n {
        let b1 = bruit_01(0, y as u32, 0xA101) - 0.5;
        let b2 = bruit_01(1, (y / 2) as u32, 0xA202) - 0.5;
        let onde = ((y as f32 / n as f32) * std::f32::consts::TAU * 6.0).sin() * 0.18;
        profil_y[y] = b1 * 0.65 + b2 * 0.35 + onde;
    }

    for y in 0..n {
        let py = profil_y[y];
        let phase_x = bruit_01(2, y as u32, 0xB303) * std::f32::consts::TAU;
        for x in 0..n {
            // Modulation très douce le long de chaque strie (rayures longues, pas de bruit sableux)
            let u = x as f32 / n as f32;
            let strie = (u * std::f32::consts::TAU * 2.0 + phase_x).sin() * 0.28
                + (u * std::f32::consts::TAU * 5.0 + phase_x * 1.7).cos() * 0.16;
            let fin = (bruit_01((x / 8) as u32, y as u32, 0xC404) - 0.5) * 0.55;
            let micro = (bruit_01(x as u32, y as u32, 0xD505) - 0.5) * amp_grain;
            let d = (py + strie * 0.45 + fin * 0.40) * amp_ligne + micro;

            // Légère teinte froide argentée sur les arêtes brillantes
            let r = (br as f32 + d * 0.96).clamp(0.0, 255.0).round() as u8;
            let g = (bg as f32 + d * 0.99).clamp(0.0, 255.0).round() as u8;
            let b = (bb as f32 + d * 1.04).clamp(0.0, 255.0).round() as u8;
            let i = (y * n + x) * 4;
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
            pixels[i + 3] = 255;
        }
    }
    pixels
}

/// Génère la tuile 512×512 de voile de brossage transparent (stries claires/sombres à superposer).
fn pixels_alu_brossage(mode: ModeTheme) -> Vec<u8> {
    let n = TAILLE_TUILE_METAL as usize;
    let mut pixels = vec![0u8; n * n * 4];
    let clair = mode == ModeTheme::Clair;
    let col_haut: [u8; 3] = if clair { [255, 255, 255] } else { [215, 224, 240] };
    let col_bas: [u8; 3] = if clair { [62, 68, 78] } else { [4, 6, 10] };

    for y in 0..n {
        let ligne_b = (bruit_01(7, y as u32, 0xE606) - 0.5) * 2.0;
        let phase = bruit_01(11, y as u32, 0xF707) * std::f32::consts::TAU;
        for x in 0..n {
            let u = x as f32 / n as f32;
            let mod_x = 0.7 + 0.3 * (u * std::f32::consts::TAU * 3.0 + phase).sin();
            let v = ligne_b * mod_x;
            let a = (v.abs() * if clair { 24.0 } else { 18.0 })
                .clamp(0.0, 32.0)
                .round() as u8;
            let rgb = if v >= 0.0 { col_haut } else { col_bas };
            let i = (y * n + x) * 4;
            pixels[i..i + 3].copy_from_slice(&rgb);
            pixels[i + 3] = a;
        }
    }
    pixels
}

/// Crée ou met à jour les textures GPU d'aluminium brossé et les sprites PBR Hi-Fi.
pub fn mettre_a_jour_textures_metal(
    toile: &mut Toile,
    existant: Option<JeuTexturesMetal>,
    base: Couleur,
    mode: ModeTheme,
) -> JeuTexturesMetal {
    let n = TAILLE_TUILE_METAL;
    let sprites = mettre_a_jour_sprites_hifi(toile, existant.map(|j| j.sprites), mode);
    let jeu = match existant {
        Some(mut j) => {
            j.sprites = sprites;
            j
        }
        None => JeuTexturesMetal {
            plaque: toile.creer_texture(n, n, FormatTexture::Couleur, false),
            brossage: toile.creer_texture(n, n, FormatTexture::Couleur, false),
            sprites,
        },
    };
    let p_plaque = pixels_alu_plaque(base, mode);
    let p_bross = pixels_alu_brossage(mode);
    toile.ecrire_texture(jeu.plaque, [0, 0, n, n], &p_plaque);
    toile.ecrire_texture(jeu.brossage, [0, 0, n, n], &p_bross);
    jeu
}

/// Pave une texture métallique sans couture sur `zone`, ancrée à la fenêtre.
#[allow(clippy::too_many_arguments)]
fn paver_metal(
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
    let pas = (TAILLE_TUILE_METAL as f32) * zoom.clamp(0.4, 2.0);
    let teinte = Couleur([255, 255, 255, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8]);

    img.decouper(Some([
        zone.x * densite,
        zone.y * densite,
        zone.l * densite,
        zone.h * densite,
    ]));

    let ix0 = (zone.x / pas).floor() as i32;
    let iy0 = (zone.y / pas).floor() as i32;
    let ix1 = ((zone.droite()) / pas).ceil() as i32;
    let iy1 = ((zone.bas()) / pas).ceil() as i32;

    for iy in iy0..iy1 {
        let ty = iy as f32 * pas;
        for ix in ix0..ix1 {
            let tx = ix as f32 * pas;
            img.vignette(
                tex,
                Vignette {
                    rect: [tx, ty, pas, pas],
                    uv: [0.0, 0.0, 1.0, 1.0],
                    teinte,
                    repere: rep,
                    lecture: 0,
                },
            );
        }
    }
    img.decouper(None);
}

/// Peint le châssis de fond en aluminium brossé anodisé sur toute la fenêtre.
pub fn peindre_fond_alu(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    jeu: JeuTexturesMetal,
    mode: ModeTheme,
    densite: f32,
) {
    paver_metal(img, rep, jeu.plaque, zone, 1.0, 1.0, densite);
    // Reflet spéculaire rasant subtil traversant la façade (lumière studio haut-gauche)
    let a_reflet = if mode == ModeTheme::Clair { 26 } else { 15 };
    let r_hal = zone.l.max(zone.h) * 0.72;
    img.disque(
        Disque::plein(
            [zone.x + zone.l * 0.22, zone.y - zone.h * 0.10],
            r_hal,
            Couleur([255, 255, 255, a_reflet]),
            rep,
        )
        .degrade(
            Couleur([255, 255, 255, a_reflet]),
            Couleur::TRANSPARENT,
            [0.0, 0.0],
            1.7,
        ),
        Melange::Normal,
    );
}

/// Pose les micro-stries d'aluminium brossé et le reflet satiné **sous** le contenu d'une plaque
/// (afin de préserver un verre noir parfaitement net sur les écrans OLED / TV UHD / Marantz).
pub fn peindre_brossage_plaque_hifi(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    jeu: JeuTexturesMetal,
    densite: f32,
) {
    if zone.l < 24.0 || zone.h < 24.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    paver_metal(
        img,
        rep,
        jeu.brossage,
        zone.retrait(1.0),
        0.85,
        if clair { 0.88 } else { 0.80 },
        densite,
    );
    let z_bande_haut = Zone::new(
        zone.x + 1.5,
        zone.y + 1.0,
        (zone.l - 3.0).max(0.0),
        (zone.h * 0.14).clamp(6.0, 22.0),
    );
    rect(
        img,
        rep,
        z_bande_haut,
        Couleur([255, 255, 255, if clair { 24 } else { 10 }]),
    );
    let z_ombre_bas = Zone::new(zone.x + 1.5, zone.bas() - 5.0, (zone.l - 3.0).max(0.0), 4.0);
    rect(
        img,
        rep,
        z_ombre_bas,
        Couleur([0, 0, 0, if clair { 16 } else { 42 }]),
    );
}

/// Peint les chanfreins CNC usinés et les 4 vis fraisées discrètes **par-dessus** une plaque de module.
pub fn peindre_finition_plaque_hifi(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    _jeu: JeuTexturesMetal,
    avec_vis: bool,
    _densite: f32,
) {
    if zone.l < 24.0 || zone.h < 24.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let r = theme.rayon_boite(zone.l, zone.h, 4.0);

    // 1. Chanfreins CNC usinés (arête haut/gauche lumineuse, bas/droite sombre)
    let c_biseau_haut = if clair {
        Couleur([255, 255, 255, 195])
    } else {
        Couleur([148, 158, 176, 95])
    };
    let c_biseau_bas = if clair {
        Couleur([78, 86, 98, 145])
    } else {
        Couleur([4, 5, 8, 210])
    };
    ligne(
        img,
        rep,
        zone.x + r.max(2.0),
        zone.y + 1.0,
        zone.droite() - r.max(2.0),
        zone.y + 1.0,
        c_biseau_haut,
        1.0,
    );
    ligne(
        img,
        rep,
        zone.x + 1.0,
        zone.y + r.max(2.0),
        zone.x + 1.0,
        zone.bas() - r.max(2.0),
        c_biseau_haut.alpha(0.65),
        1.0,
    );
    ligne(
        img,
        rep,
        zone.x + r.max(2.0),
        zone.bas() - 1.0,
        zone.droite() - r.max(2.0),
        zone.bas() - 1.0,
        c_biseau_bas,
        1.0,
    );
    ligne(
        img,
        rep,
        zone.droite() - 1.0,
        zone.y + r.max(2.0),
        zone.droite() - 1.0,
        zone.bas() - r.max(2.0),
        c_biseau_bas.alpha(0.75),
        1.0,
    );

    // 4. Visserie discrète d'amplificateur de qualité aux 4 angles de la plaque
    if avec_vis && zone.l >= 140.0 && zone.h >= 72.0 {
        let m = 7.5;
        let rv = 2.6;
        peindre_vis_hifi(img, rep, zone.x + m, zone.y + m, rv, theme.mode);
        peindre_vis_hifi(img, rep, zone.droite() - m, zone.y + m, rv, theme.mode);
        peindre_vis_hifi(img, rep, zone.x + m, zone.bas() - m, rv, theme.mode);
        peindre_vis_hifi(img, rep, zone.droite() - m, zone.bas() - m, rv, theme.mode);
    }
}

/// Vis fraisée hexagonale (Allen/Torx) ultra-discrète de matériel hi-fi.
pub fn peindre_vis_hifi(img: &mut Image, rep: u32, cx: f32, cy: f32, r: f32, mode: ModeTheme) {
    let clair = mode == ModeTheme::Clair;
    // Lamage usiné encastré (ombre en haut, reflet en bas)
    let c_lamage = if clair {
        Couleur([92, 98, 108, 170])
    } else {
        Couleur([8, 10, 14, 220])
    };
    let c_reflet_lamage = if clair {
        Couleur([255, 255, 255, 165])
    } else {
        Couleur([120, 128, 144, 75])
    };
    let c_tete = if clair {
        Couleur([186, 192, 200, 255])
    } else {
        Couleur([54, 59, 68, 255])
    };
    let c_bord_tete = if clair {
        Couleur([116, 122, 132, 220])
    } else {
        Couleur([90, 98, 112, 180])
    };
    let c_empreinte = if clair {
        Couleur([62, 66, 74, 235])
    } else {
        Couleur([12, 14, 18, 245])
    };

    img.disque(
        Disque::plein([cx, cy + 0.5], r + 0.8, c_reflet_lamage, rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx, cy - 0.3], r + 0.7, c_lamage, rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx, cy], r, c_tete, rep).lisere(c_bord_tete, 0.55, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    // Micro-empreinte hexagonale (Allen) au centre
    img.disque(
        Disque::plein([cx, cy], (r * 0.44).max(0.9), c_empreinte, rep),
        Melange::Normal,
    );
    // Fin éclat spéculaire sur la tête de vis
    img.disque(
        Disque::plein([cx - r * 0.28, cy - r * 0.28], (r * 0.24).max(0.6), Couleur([255, 255, 255, if clair { 170 } else { 95 }]), rep),
        Melange::Normal,
    );
}

/// Bouton métallique hi-fi usiné 3D en relief (encadrement fraisé, biseau alu, état enfoncé et micro-LED).
#[allow(clippy::too_many_arguments)]
pub fn peindre_corps_bouton_hifi(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    actif: bool,
    survol: bool,
    avec_led: bool,
) {
    let clair = theme.mode == ModeTheme::Clair;
    let r = theme.rayon_boite(z.l, z.h, 3.0);

    // 1. Encadrement fraisé encastré dans la façade alu
    let c_puit = if clair {
        Couleur([112, 118, 128, 200])
    } else {
        Couleur([6, 8, 11, 240])
    };
    rect_arrondi(
        img,
        rep,
        Zone::new(z.x - 0.6, z.y - 0.6, z.l + 1.2, z.h + 1.6),
        c_puit,
        r + 0.6,
    );

    // 2. Face métallique usinée (légèrement plus lumineuse en haut, plus dense en bas)
    let (base_haut, base_bas) = if clair {
        if actif {
            (Couleur([218, 223, 230, 255]), Couleur([192, 198, 208, 255]))
        } else if survol {
            (Couleur([242, 245, 249, 255]), Couleur([214, 220, 228, 255]))
        } else {
            (Couleur([232, 236, 241, 255]), Couleur([204, 210, 219, 255]))
        }
    } else if actif {
        (Couleur([44, 49, 58, 255]), Couleur([32, 36, 44, 255]))
    } else if survol {
        (Couleur([66, 72, 84, 255]), Couleur([46, 51, 61, 255]))
    } else {
        (Couleur([54, 59, 70, 255]), Couleur([38, 42, 50, 255]))
    };

    let face = if actif {
        Zone::new(z.x + 0.5, z.y + 0.8, (z.l - 1.0).max(2.0), (z.h - 1.2).max(2.0))
    } else {
        z
    };
    let col_moy = melanger(base_haut, base_bas, 0.5);
    let bord_btn = if survol {
        melanger(theme.bord_fort, theme.accent, 0.35)
    } else if actif {
        melanger(theme.bord_fort, theme.accent, 0.48)
    } else {
        theme.bord_fort
    };
    cadre_arrondi(img, rep, face, col_moy, bord_btn, 0.9, r);

    // Dégradé métallique haut (reflet) / bas (ombre douce)
    let h_ref = (face.h * 0.44).max(2.0);
    rect(
        img,
        rep,
        Zone::new(face.x + 1.0, face.y + 1.0, (face.l - 2.0).max(0.0), h_ref),
        Couleur([
            base_haut.0[0],
            base_haut.0[1],
            base_haut.0[2],
            if clair { 175 } else { 155 },
        ]),
    );
    rect(
        img,
        rep,
        Zone::new(
            face.x + 1.0,
            face.y + face.h * 0.54,
            (face.l - 2.0).max(0.0),
            (face.h * 0.42).max(1.5),
        ),
        Couleur([
            base_bas.0[0],
            base_bas.0[1],
            base_bas.0[2],
            if clair { 150 } else { 145 },
        ]),
    );

    // Chanfrein supérieur lumineux & arête inférieure sombre
    let c_ar_haut = if actif {
        Couleur([0, 0, 0, if clair { 32 } else { 95 }])
    } else {
        Couleur([255, 255, 255, if clair { 215 } else { 88 }])
    };
    let c_ar_bas = if actif {
        Couleur([255, 255, 255, if clair { 115 } else { 42 }])
    } else {
        Couleur([0, 0, 0, if clair { 55 } else { 165 }])
    };
    ligne(
        img,
        rep,
        face.x + 2.0,
        face.y + 1.0,
        face.droite() - 2.0,
        face.y + 1.0,
        c_ar_haut,
        1.0,
    );
    ligne(
        img,
        rep,
        face.x + 2.0,
        face.bas() - 1.0,
        face.droite() - 2.0,
        face.bas() - 1.0,
        c_ar_bas,
        1.0,
    );

    // Micro-LED d'état encastrée (façon ampli hi-fi)
    if avec_led && actif && face.l >= 24.0 && face.h >= 16.0 {
        let led_x = face.x + 6.5;
        let led_y = face.y + face.h * 0.5;
        img.disque(
            Disque::plein([led_x, led_y], 4.2, theme.accent.alpha(0.32), rep)
                .degrade(theme.accent.alpha(0.36), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([led_x, led_y], 2.0, theme.accent, rep)
                .lisere(Couleur([0, 0, 0, 120]), 0.6, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }
}

/// Cadre d'écran verre noir encastré (OLED / Marantz tactile / courbe EQ).
pub fn peindre_ecran_verre_hifi(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    rayon: f32,
) {
    let clair = theme.mode == ModeTheme::Clair;
    let r = rayon.min(z.l * 0.5).min(z.h * 0.5);

    // Biseau extérieur fraisé (ombre haut, lumière bas = creux dans le métal)
    ligne(
        img,
        rep,
        z.x + r,
        z.y - 0.8,
        z.droite() - r,
        z.y - 0.8,
        Couleur([0, 0, 0, if clair { 75 } else { 190 }]),
        1.1,
    );
    ligne(
        img,
        rep,
        z.x + r,
        z.bas() + 0.8,
        z.droite() - r,
        z.bas() + 0.8,
        Couleur([255, 255, 255, if clair { 185 } else { 78 }]),
        1.1,
    );

    // Dalle verre noir OLED profonde
    cadre_arrondi(
        img,
        rep,
        z,
        Couleur([9, 11, 15, 255]),
        if clair {
            Couleur([46, 52, 62, 255])
        } else {
            Couleur([62, 68, 80, 255])
        },
        1.4,
        r,
    );
    // Filet verre intérieur très subtil
    cadre_arrondi(
        img,
        rep,
        z.retrait(1.5),
        Couleur::TRANSPARENT,
        Couleur([255, 255, 255, 16]),
        0.75,
        (r - 1.0).max(0.0),
    );
    // Léger reflet de vitre dans le quart supérieur
    rect(
        img,
        rep,
        Zone::new(
            z.x + 2.5,
            z.y + 2.0,
            (z.l - 5.0).max(0.0),
            (z.h * 0.16).clamp(4.0, 22.0),
        ),
        Couleur([255, 255, 255, 8]),
    );
}

/// Cadre **Téléviseur Ultra HD contemporain** ultra-fin entourant la visualisation en thème Hi-Fi.
/// Retourne la zone écran intérieure où peindre le visualiseur.
pub fn preparer_cadre_tele_uhd(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z_dispo: Zone,
) -> Zone {
    let clair = theme.mode == ModeTheme::Clair;
    let marge_bas_pied = if z_dispo.h >= 160.0 { 11.0 } else { 4.0 };
    let z_tv = Zone::new(
        z_dispo.x + 6.0,
        z_dispo.y + 5.0,
        (z_dispo.l - 12.0).max(40.0),
        (z_dispo.h - 5.0 - marge_bas_pied).max(36.0),
    );

    // 1. Ombre portée murale douce derrière la dalle TV UHD
    rect_arrondi(
        img,
        rep,
        Zone::new(z_tv.x + 2.5, z_tv.y + 4.0, z_tv.l, z_tv.h),
        Couleur([0, 0, 0, if clair { 58 } else { 135 }]),
        5.5,
    );
    rect_arrondi(
        img,
        rep,
        Zone::new(z_tv.x + 1.0, z_tv.y + 2.0, z_tv.l, z_tv.h),
        Couleur([0, 0, 0, if clair { 74 } else { 165 }]),
        4.5,
    );

    // 2. Discret socle central en aluminium brossé si la hauteur le permet
    if marge_bas_pied >= 10.0 {
        let w_col = (z_tv.l * 0.08).clamp(22.0, 44.0);
        let z_col = Zone::new(z_tv.x + (z_tv.l - w_col) * 0.5, z_tv.bas() - 1.0, w_col, 7.0);
        rect(
            img,
            rep,
            z_col,
            if clair {
                Couleur([92, 98, 108, 255])
            } else {
                Couleur([38, 42, 50, 255])
            },
        );
        let w_pied = (z_tv.l * 0.28).clamp(76.0, 170.0);
        let z_pied = Zone::new(z_tv.x + (z_tv.l - w_pied) * 0.5, z_tv.bas() + 5.0, w_pied, 3.2);
        cadre_arrondi(
            img,
            rep,
            z_pied,
            if clair {
                Couleur([158, 165, 176, 255])
            } else {
                Couleur([62, 68, 78, 255])
            },
            Couleur([0, 0, 0, 110]),
            0.7,
            1.5,
        );
        ligne(
            img,
            rep,
            z_pied.x + 3.0,
            z_pied.y + 0.7,
            z_pied.droite() - 3.0,
            z_pied.y + 0.7,
            Couleur([255, 255, 255, if clair { 170 } else { 90 }]),
            0.8,
        );
    }

    // 3. Bezel TV UHD contemporain ultra-fin (filet alu sombre + cadre noir mat)
    cadre_arrondi(
        img,
        rep,
        z_tv,
        Couleur([8, 10, 13, 255]),
        if clair {
            Couleur([66, 72, 82, 255])
        } else {
            Couleur([86, 94, 108, 255])
        },
        1.25,
        4.0,
    );
    // Menton ultra-fin en bas du téléviseur (4 px) avec micro-LED de signal centrée
    let z_ecran = Zone::new(
        z_tv.x + 3.5,
        z_tv.y + 3.5,
        (z_tv.l - 7.0).max(28.0),
        (z_tv.h - 9.0).max(24.0),
    );
    z_ecran
}

/// Termine l'habillage du téléviseur UHD par-dessus la visualisation (reflet vitre ultra-subtil + micro-LED).
pub fn finaliser_cadre_tele_uhd(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z_ecran: Zone,
) {
    // Très discret reflet vitre en diagonale dans l'angle supérieur gauche (façon dalle OLED anti-reflet)
    ligne(
        img,
        rep,
        z_ecran.x + 18.0,
        z_ecran.y + 1.5,
        z_ecran.x + 2.0,
        z_ecran.y + 22.0,
        Couleur([255, 255, 255, 16]),
        3.0,
    );
    ligne(
        img,
        rep,
        z_ecran.x + 30.0,
        z_ecran.y + 1.5,
        z_ecran.x + 2.0,
        z_ecran.y + 38.0,
        Couleur([255, 255, 255, 9]),
        2.0,
    );
    // Micro-LED centrale sur le menton inférieur du téléviseur
    let cx = z_ecran.x + z_ecran.l * 0.5;
    let cy = z_ecran.bas() + 2.8;
    let c_led = melanger(theme.accent, Couleur([220, 236, 255, 255]), 0.55);
    img.disque(
        Disque::plein([cx, cy], 3.2, c_led.alpha(0.30), rep)
            .degrade(c_led.alpha(0.32), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
        Melange::Normal,
    );
    img.disque(Disque::plein([cx, cy], 1.25, c_led, rep), Melange::Normal);
}
