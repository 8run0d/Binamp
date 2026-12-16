//! Matière métallique hyper-réaliste du thème Hi-Fi :
//! - texture GPU procédurale d'aluminium brossé anodisé sans couture (stries horizontales fines) ;
//! - plaques métalliques usinées avec chanfreins CNC, reflets spéculaires et visserie discrète ;
//! - boutons métalliques 3D en relief avec micro-LED encastrée ;
//! - écrans verre noir OLED/Marantz et cadre téléviseur Ultra HD contemporain.

use crate::dessin::{cadre, cadre_arrondi, ligne, rect, rect_arrondi, Zone};
use crate::hifi_pbr::{mettre_a_jour_sprites_hifi, peindre_sprite_teinte, JeuSpritesHifi, SourceJaquette};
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
    jaquette: Option<SourceJaquette<'_>>,
) -> JeuTexturesMetal {
    let n = TAILLE_TUILE_METAL;
    let sprites = mettre_a_jour_sprites_hifi(toile, existant.map(|j| j.sprites), mode, jaquette);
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
    peindre_fond_alu_alpha(img, rep, zone, jeu, mode, 1.0, densite);
}

/// Peint le fond aluminium brossé avec opacité réglable : lorsque `alpha < 0.99` (ex. `FullTheme`),
/// pose les stries de brossage par-dessus la jaquette de fond afin de conserver le motif métallique.
#[allow(clippy::too_many_arguments)]
pub fn peindre_fond_alu_alpha(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    jeu: JeuTexturesMetal,
    mode: ModeTheme,
    alpha: f32,
    densite: f32,
) {
    if alpha >= 0.99 {
        paver_metal(img, rep, jeu.plaque, zone, 1.0, 1.0, densite);
    } else {
        // En FullTheme : conserver la jaquette nette en dessous et appliquer uniquement les stries brossées
        paver_metal(img, rep, jeu.brossage, zone, 0.88, 1.0, densite);
    }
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
    let marge_bas_pied = if z_dispo.h >= 120.0 { 16.0 } else { 8.0 };
    let marge_lat = if z_dispo.l >= 220.0 { 10.0 } else { 5.0 };
    let z_tv = Zone::new(
        z_dispo.x + marge_lat,
        z_dispo.y + 6.0,
        (z_dispo.l - 2.0 * marge_lat).max(48.0),
        (z_dispo.h - 6.0 - marge_bas_pied).max(40.0),
    );

    // 1. Ombre portée murale réaliste en 3 plans derrière le téléviseur Ultra HD
    rect_arrondi(
        img,
        rep,
        Zone::new(z_tv.x + 4.0, z_tv.y + 6.5, z_tv.l, z_tv.h),
        Couleur([0, 0, 0, if clair { 46 } else { 115 }]),
        7.5,
    );
    rect_arrondi(
        img,
        rep,
        Zone::new(z_tv.x + 2.0, z_tv.y + 3.5, z_tv.l, z_tv.h),
        Couleur([0, 0, 0, if clair { 74 } else { 155 }]),
        6.0,
    );
    rect_arrondi(
        img,
        rep,
        Zone::new(z_tv.x + 0.5, z_tv.y + 1.5, z_tv.l, z_tv.h),
        Couleur([0, 0, 0, if clair { 96 } else { 190 }]),
        5.0,
    );

    // 2. Pied central contemporain en aluminium brossé (colonne + socle biseauté + ombre de contact)
    if marge_bas_pied >= 14.0 {
        let w_col = (z_tv.l * 0.11).clamp(32.0, 64.0);
        let z_col = Zone::new(z_tv.x + (z_tv.l - w_col) * 0.5, z_tv.bas() - 1.0, w_col, 9.0);
        cadre(
            img,
            rep,
            z_col,
            if clair { Couleur([64, 68, 76, 255]) } else { Couleur([34, 38, 46, 255]) },
            Couleur([14, 16, 20, 220]),
            0.9,
        );
        // Reflet vertical central sur le col du pied
        ligne(
            img,
            rep,
            z_col.x + z_col.l * 0.35,
            z_col.y + 1.0,
            z_col.x + z_col.l * 0.35,
            z_col.bas() - 1.0,
            Couleur([255, 255, 255, if clair { 65 } else { 38 }]),
            2.0,
        );
        let w_pied = (z_tv.l * 0.32).clamp(96.0, 210.0);
        let z_pied = Zone::new(z_tv.x + (z_tv.l - w_pied) * 0.5, z_tv.bas() + 7.5, w_pied, 5.0);
        // Ombre de contact sous le socle
        rect_arrondi(
            img,
            rep,
            Zone::new(z_pied.x - 4.0, z_pied.bas() - 1.0, z_pied.l + 8.0, 3.5),
            Couleur([0, 0, 0, if clair { 85 } else { 160 }]),
            2.0,
        );
        // Plateau du socle en aluminium brossé biseauté
        cadre_arrondi(
            img,
            rep,
            z_pied,
            if clair { Couleur([126, 132, 142, 255]) } else { Couleur([64, 70, 82, 255]) },
            if clair { Couleur([68, 74, 84, 240]) } else { Couleur([116, 124, 138, 220]) },
            0.9,
            2.0,
        );
        // Arête avant brillante du socle métallique
        ligne(
            img,
            rep,
            z_pied.x + 3.0,
            z_pied.y + 1.0,
            z_pied.droite() - 3.0,
            z_pied.y + 1.0,
            Couleur([255, 255, 255, if clair { 185 } else { 125 }]),
            1.1,
        );
    }

    // 3. Châssis extérieur métallique usiné du téléviseur UHD (tranche alu + bezel noir laqué visible)
    let c_tranche = if clair {
        Couleur([92, 98, 108, 255])
    } else {
        Couleur([112, 120, 136, 255])
    };
    cadre_arrondi(img, rep, z_tv, Couleur([16, 18, 22, 255]), c_tranche, 2.0, 5.5);
    // Filet de lumière métallique sur l'arête supérieure du châssis TV
    ligne(
        img,
        rep,
        z_tv.x + 6.0,
        z_tv.y + 1.1,
        z_tv.droite() - 6.0,
        z_tv.y + 1.1,
        Couleur([255, 255, 255, if clair { 150 } else { 110 }]),
        1.1,
    );
    // Bezel intérieur noir laqué profond (6 px sur 3 côtés, menton 13 px en bas)
    let ep_bord = 6.5;
    let h_menton = if z_tv.h >= 96.0 { 13.0 } else { 9.0 };
    let z_bezel_int = z_tv.retrait(2.0);
    rect_arrondi(img, rep, z_bezel_int, Couleur([10, 11, 14, 255]), 3.5);

    // Menton inférieur en aluminium anodisé brossé foncé (se détache nettement sous la dalle OLED)
    let z_menton = Zone::new(
        z_bezel_int.x + 1.0,
        z_tv.bas() - h_menton - 1.0,
        (z_bezel_int.l - 2.0).max(20.0),
        h_menton - 0.5,
    );
    rect_arrondi(
        img,
        rep,
        z_menton,
        if clair { Couleur([30, 33, 39, 255]) } else { Couleur([26, 29, 36, 255]) },
        2.0,
    );
    // Ligne chrome subtile entre la dalle verre noire et le menton inférieur
    ligne(
        img,
        rep,
        z_menton.x + 2.0,
        z_menton.y,
        z_menton.droite() - 2.0,
        z_menton.y,
        Couleur([148, 156, 172, 130]),
        1.0,
    );

    // Dalle OLED utile
    let z_ecran = Zone::new(
        z_tv.x + ep_bord,
        z_tv.y + ep_bord,
        (z_tv.l - 2.0 * ep_bord).max(28.0),
        (z_tv.h - ep_bord - h_menton - 2.0).max(24.0),
    );
    // Fin sillon encastrant la dalle OLED dans le bezel noir
    cadre(
        img,
        rep,
        z_ecran.retrait(-1.0),
        Couleur([4, 5, 7, 255]),
        Couleur([44, 48, 58, 190]),
        1.0,
    );
    z_ecran
}

/// Termine l'habillage du téléviseur UHD par-dessus la visualisation :
/// reflet vitreux anti-reflet discret sur les coins, bloc capteur IR central et micro-LED.
pub fn finaliser_cadre_tele_uhd(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z_ecran: Zone,
) {
    // Discret reflet de dalle verre OLED en haut à gauche et en haut à droite
    ligne(
        img,
        rep,
        z_ecran.x + 26.0,
        z_ecran.y + 1.5,
        z_ecran.x + 2.0,
        z_ecran.y + 30.0,
        Couleur([255, 255, 255, 18]),
        4.5,
    );
    ligne(
        img,
        rep,
        z_ecran.x + 42.0,
        z_ecran.y + 1.5,
        z_ecran.x + 2.0,
        z_ecran.y + 52.0,
        Couleur([255, 255, 255, 10]),
        3.0,
    );
    ligne(
        img,
        rep,
        z_ecran.x + 4.0,
        z_ecran.y + 0.8,
        z_ecran.droite() - 4.0,
        z_ecran.y + 0.8,
        Couleur([255, 255, 255, 26]),
        1.0,
    );

    // Bloc capteur IR en relief centré sous le menton inférieur + micro-LED lumineuse
    let cx = z_ecran.x + z_ecran.l * 0.5;
    let cy = z_ecran.bas() + 7.5;
    let z_capteur = Zone::new(cx - 22.0, z_ecran.bas() + 3.0, 44.0, 9.0);
    cadre_arrondi(
        img,
        rep,
        z_capteur,
        Couleur([14, 16, 20, 255]),
        Couleur([72, 78, 90, 180]),
        0.8,
        2.5,
    );
    let c_led = melanger(theme.accent, Couleur([232, 244, 255, 255]), 0.45);
    img.disque(
        Disque::plein([cx, cy], 4.2, c_led.alpha(0.32), rep)
            .degrade(c_led.alpha(0.36), Couleur::TRANSPARENT, [0.0, 0.0], 2.0),
        Melange::Normal,
    );
    img.disque(Disque::plein([cx, cy], 1.5, c_led, rep), Melange::Normal);
}

/// Cadre d'écran haute couture du thème **Golden Hi-Fi** :
/// châssis en or champagne brossé (Sombre) ou chrome poli aux filets d'or (Clair), double chanfrein
/// doré, verre biseauté noir profond et menton inférieur prêt pour la barre LED dorée centrée.
/// Retourne la zone écran intérieure où peindre le visualiseur.
pub fn preparer_cadre_visu_golden_hifi(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z_dispo: Zone,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> Zone {
    let clair = theme.mode == ModeTheme::Clair;
    let marge_lat = if z_dispo.l >= 220.0 { 7.0 } else { 4.0 };
    let marge_haut = 5.0;
    let marge_bas = if z_dispo.h >= 120.0 { 7.0 } else { 4.0 };
    let z_cadre = Zone::new(
        z_dispo.x + marge_lat,
        z_dispo.y + marge_haut,
        (z_dispo.l - 2.0 * marge_lat).max(48.0),
        (z_dispo.h - marge_haut - marge_bas).max(40.0),
    );

    // 1. Ombre portée douce derrière le châssis métallique
    rect_arrondi(
        img,
        rep,
        Zone::new(z_cadre.x + 2.5, z_cadre.y + 4.5, z_cadre.l, z_cadre.h),
        Couleur([2, 4, 10, if clair { 44 } else { 135 }]),
        7.0,
    );
    rect_arrondi(
        img,
        rep,
        Zone::new(z_cadre.x + 1.0, z_cadre.y + 2.0, z_cadre.l, z_cadre.h),
        Couleur([2, 4, 10, if clair { 66 } else { 175 }]),
        6.0,
    );

    // 2. Châssis métallique en or champagne brossé (Sombre) ou chrome poli (Clair)
    if let Some(tex) = sprites_hifi.and_then(|s| s.golden).map(|g| g.plaque_champagne) {
        peindre_sprite_teinte(img, rep, tex, z_cadre, Couleur([255, 255, 255, 255]));
    } else {
        rect_arrondi(
            img,
            rep,
            z_cadre,
            if clair {
                Couleur([204, 214, 232, 255])
            } else {
                Couleur([192, 172, 134, 255])
            },
            5.5,
        );
    }

    // 3. Double chanfrein doré haute finition
    let c_or_ext = if clair {
        Couleur([184, 144, 68, 245])
    } else {
        Couleur([242, 216, 158, 242])
    };
    let c_or_int = if clair {
        Couleur([255, 248, 228, 175])
    } else {
        Couleur([112, 86, 44, 200])
    };
    cadre_arrondi(img, rep, z_cadre, Couleur::TRANSPARENT, c_or_ext, 1.8, 5.5);
    cadre_arrondi(img, rep, z_cadre.retrait(2.2), Couleur::TRANSPARENT, c_or_int, 0.9, 4.0);
    // Arête supérieure spéculaire brillante
    ligne(
        img,
        rep,
        z_cadre.x + 7.0,
        z_cadre.y + 1.1,
        z_cadre.droite() - 7.0,
        z_cadre.y + 1.1,
        Couleur([255, 250, 232, if clair { 190 } else { 150 }]),
        1.1,
    );

    // 4. Encastrement verre biseauté noir profond + menton inférieur raffiné
    let ep_bord = if z_cadre.l >= 220.0 { 8.5 } else { 6.0 };
    let h_menton = if z_cadre.h >= 104.0 { 15.0 } else { 10.5 };
    let z_gorge = Zone::new(
        z_cadre.x + ep_bord - 2.0,
        z_cadre.y + ep_bord - 2.0,
        (z_cadre.l - 2.0 * (ep_bord - 2.0)).max(32.0),
        (z_cadre.h - (ep_bord - 2.0) - h_menton).max(28.0),
    );
    // Biseau sombre creusé autour du verre
    cadre_arrondi(
        img,
        rep,
        z_gorge,
        Couleur([6, 8, 12, 255]),
        if clair {
            Couleur([164, 130, 62, 235])
        } else {
            Couleur([218, 184, 112, 235])
        },
        1.5,
        3.5,
    );
    let z_ecran = z_gorge.retrait(2.0);
    cadre(
        img,
        rep,
        z_ecran.retrait(-0.8),
        Couleur([4, 5, 8, 255]),
        Couleur([88, 72, 42, 165]),
        0.9,
    );
    z_ecran
}

/// Termine l'habillage du cadre Visualisation **Golden Hi-Fi** par-dessus la scène :
/// reflets vitreux anti-reflet discrets, filet interne doré et petite barre LED d'état dorée
/// centrée dans le menton inférieur.
pub fn finaliser_cadre_visu_golden_hifi(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z_ecran: Zone,
) {
    // Discret reflet diagonal de dalle verre biseautée en haut-gauche
    ligne(
        img,
        rep,
        z_ecran.x + 28.0,
        z_ecran.y + 1.5,
        z_ecran.x + 2.0,
        z_ecran.y + 30.0,
        Couleur([255, 248, 230, 18]),
        4.2,
    );
    ligne(
        img,
        rep,
        z_ecran.x + 44.0,
        z_ecran.y + 1.5,
        z_ecran.x + 2.0,
        z_ecran.y + 52.0,
        Couleur([255, 248, 230, 10]),
        2.8,
    );
    ligne(
        img,
        rep,
        z_ecran.x + 3.0,
        z_ecran.y + 0.8,
        z_ecran.droite() - 3.0,
        z_ecran.y + 0.8,
        Couleur([255, 246, 222, 34]),
        0.9,
    );

    // Petite barre LED d'état dorée centrée en pied (dans le menton champagne/chrome)
    let cx = z_ecran.x + z_ecran.l * 0.5;
    let cy = z_ecran.bas() + 8.5;
    let w_cart = (z_ecran.l * 0.14).clamp(32.0, 62.0);
    let z_cart = Zone::new(cx - w_cart * 0.5, cy - 3.2, w_cart, 6.4);
    cadre_arrondi(
        img,
        rep,
        z_cart,
        Couleur([14, 12, 10, 245]),
        Couleur([178, 146, 84, 220]),
        0.9,
        2.5,
    );
    let w_led = (w_cart - 12.0).max(12.0);
    let z_led = Zone::new(cx - w_led * 0.5, cy - 1.0, w_led, 2.0);
    let c_led = melanger(Couleur([255, 232, 162, 255]), theme.accent, 0.40);
    if theme.glow_accent > 0.08 {
        rect_arrondi(
            img,
            rep,
            Zone::new(z_led.x - 3.0, z_led.y - 1.8, z_led.l + 6.0, z_led.h + 3.6),
            theme.accent.alpha(0.32 * theme.glow_accent),
            2.2,
        );
    }
    rect_arrondi(img, rep, z_led, c_led, 1.0);
}
