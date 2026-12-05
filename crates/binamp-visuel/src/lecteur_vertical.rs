//! Lecteur CD vertical métallique minimaliste (style Teenage Engineering BC-1 / Muji / TP-7)
//! **sans aucun bouton** :
//! - châssis vertical CNC en aluminium brossé (Aluminium Satiné, Titane Noir, Champagne Hi-Fi, ou `.binampdeco`) ;
//! - 4 micro-vis fraisées discrètes aux coins ;
//! - cavité circulaire fraisée accueillant le CD rotatif (pochette d'album ou surface polycarbonate irisée) ;
//! - palet presseur magnétique usiné en aluminium moleté qui tourne avec le disque ;
//! - manipulable directement à la souris ou au tactile (comme le disque CD).

use crate::deco::{PaletteDecoPerso, StyleLecteurVertical};
use crate::dessin::{cadre_arrondi, ligne, rect, rect_arrondi, texte_centre, Zone};
use crate::disque::{EtatDisque, GeometrieDisque, OptionsDisque, StyleDisque};
use crate::metal::peindre_vis_hifi;
use crate::theme::{melanger, ModeTheme, ThemeBinamp};
use glam::{Mat4, Vec3};
use std::f32::consts::TAU;
use toile::{Couleur, Disque, Image, Lecture, Melange, Toile, Vignette};

/// Géométrie interactive du lecteur CD vertical (boîtier + zone de manipulation du CD).
#[derive(Clone, Copy, Debug, Default)]
pub struct GeometrieLecteurVertical {
    pub boite: Zone,
    pub disque: GeometrieDisque,
}

struct PaletteLecteurVertical {
    chassis_haut: Couleur,
    chassis_bas: Couleur,
    bord: Couleur,
    biseau_haut: Couleur,
    biseau_bas: Couleur,
    cavite: Couleur,
    palet: Couleur,
    palet_bord: Couleur,
    led: Couleur,
    mode_vis: ModeTheme,
}

fn palette_lecteur(
    style: StyleLecteurVertical,
    theme: &ThemeBinamp,
    perso: Option<&PaletteDecoPerso>,
) -> PaletteLecteurVertical {
    let mut pal = match style {
        StyleLecteurVertical::AluminiumSatin => PaletteLecteurVertical {
            chassis_haut: Couleur([228, 232, 238, 255]),
            chassis_bas: Couleur([194, 200, 210, 255]),
            bord: Couleur([116, 122, 134, 255]),
            biseau_haut: Couleur([255, 255, 255, 220]),
            biseau_bas: Couleur([84, 90, 102, 180]),
            cavite: Couleur([20, 23, 28, 255]),
            palet: Couleur([218, 223, 230, 255]),
            palet_bord: Couleur([108, 114, 126, 255]),
            led: theme.accent,
            mode_vis: ModeTheme::Clair,
        },
        StyleLecteurVertical::TitaneNoir => PaletteLecteurVertical {
            chassis_haut: Couleur([58, 63, 73, 255]),
            chassis_bas: Couleur([34, 38, 45, 255]),
            bord: Couleur([18, 20, 25, 255]),
            biseau_haut: Couleur([154, 164, 180, 125]),
            biseau_bas: Couleur([6, 7, 10, 225]),
            cavite: Couleur([10, 12, 15, 255]),
            palet: Couleur([76, 82, 94, 255]),
            palet_bord: Couleur([132, 140, 154, 220]),
            led: theme.accent,
            mode_vis: ModeTheme::Sombre,
        },
        StyleLecteurVertical::ChampagneHifi => PaletteLecteurVertical {
            chassis_haut: Couleur([226, 218, 198, 255]),
            chassis_bas: Couleur([192, 182, 158, 255]),
            bord: Couleur([122, 112, 92, 255]),
            biseau_haut: Couleur([255, 252, 242, 215]),
            biseau_bas: Couleur([96, 88, 70, 185]),
            cavite: Couleur([24, 22, 20, 255]),
            palet: Couleur([214, 204, 180, 255]),
            palet_bord: Couleur([118, 108, 88, 255]),
            led: theme.accent,
            mode_vis: ModeTheme::Clair,
        },
    };
    if let Some(p) = perso {
        if let Some(c) = p.coque_couleur() {
            pal.chassis_haut = melanger(c, Couleur([255, 255, 255, 255]), 0.14);
            pal.chassis_bas = melanger(c, Couleur([0, 0, 0, 255]), 0.16);
        }
        if let Some(b) = p.biseau_couleur() {
            pal.biseau_haut = b;
        }
        if let Some(m) = p.moyeu_couleur() {
            pal.palet = m;
        }
        if let Some(l) = p.led_couleur().or_else(|| p.accent_couleur()) {
            pal.led = l;
        }
    }
    pal
}

/// Peint le lecteur CD vertical métallique (sans boutons) dans `zone`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_lecteur_vertical(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    zone: Zone,
    etat: &EtatDisque,
    style: StyleLecteurVertical,
    opts: &OptionsDisque,
    perso: Option<&PaletteDecoPerso>,
    en_lecture: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieLecteurVertical {
    let mut geo = GeometrieLecteurVertical::default();
    if zone.l < 72.0 || zone.h < 72.0 {
        return geo;
    }

    // Proportion quasi-carrée verticale (0,92:1) façon lecteur CD vertical mural / de bureau
    let ratio = 0.92_f32;
    let (cw, ch) = if zone.l / zone.h > ratio {
        let h = zone.h;
        (h * ratio, h)
    } else {
        let w = zone.l;
        (w, w / ratio)
    };
    let boite = Zone::new(
        (zone.x + (zone.l - cw) * 0.5).floor(),
        (zone.y + (zone.h - ch) * 0.5).floor(),
        cw.floor(),
        ch.floor(),
    );
    geo.boite = boite;

    let pal = palette_lecteur(style, theme, perso);
    let r_coin = (ch * 0.055).clamp(4.0, 8.0);
    let clair_fond = theme.mode == ModeTheme::Clair;

    // 1. Double ombre portée réaliste sur la façade alu
    rect_arrondi(
        img,
        rep,
        Zone::new(boite.x + 3.5, boite.y + 5.0, boite.l, boite.h),
        Couleur([0, 0, 0, if clair_fond { 44 } else { 118 }]),
        r_coin + 1.5,
    );
    rect_arrondi(
        img,
        rep,
        Zone::new(boite.x + 1.2, boite.y + 2.0, boite.l, boite.h),
        Couleur([0, 0, 0, if clair_fond { 62 } else { 155 }]),
        r_coin,
    );

    // 2. Châssis métallique CNC vertical (dégradé alu brossé vertical + fines stries horizontales)
    let fond_moy = melanger(pal.chassis_haut, pal.chassis_bas, 0.5);
    cadre_arrondi(img, rep, boite, fond_moy, pal.bord, 1.25, r_coin);

    img.decouper(Some([
        (boite.x + 1.0) * densite,
        (boite.y + 1.0) * densite,
        (boite.l - 2.0) * densite,
        (boite.h - 2.0) * densite,
    ]));
    // Dégradé métallique haut → bas
    let nb_bandes = 10usize;
    let hb = boite.h / nb_bandes as f32;
    for i in 0..nb_bandes {
        let t = i as f32 / (nb_bandes - 1) as f32;
        let col = melanger(pal.chassis_haut, pal.chassis_bas, t);
        rect(
            img,
            rep,
            Zone::new(boite.x, boite.y + i as f32 * hb, boite.l, hb + 0.6),
            col,
        );
    }
    // Micro-stries horizontales d'aluminium brossé sur la face avant du lecteur
    let nb_stries = (boite.h / 2.6).floor() as usize;
    for i in 0..nb_stries {
        let sy = boite.y + i as f32 * 2.6;
        let col_s = if i % 2 == 0 {
            Couleur([255, 255, 255, 13])
        } else {
            Couleur([0, 0, 0, 10])
        };
        ligne(img, rep, boite.x + 1.5, sy, boite.droite() - 1.5, sy, col_s, 0.7);
    }
    // Reflet spéculaire oblique sur la façade métallique
    ligne(
        img,
        rep,
        boite.x + cw * 0.24,
        boite.y,
        boite.x - cw * 0.08,
        boite.y + ch * 0.52,
        Couleur([255, 255, 255, if pal.mode_vis == ModeTheme::Clair { 42 } else { 22 }]),
        cw * 0.14,
    );
    img.decouper(None);

    // Chanfreins CNC nets sur tout le périmètre
    cadre_arrondi(img, rep, boite, Couleur::TRANSPARENT, pal.bord, 1.25, r_coin);
    ligne(
        img,
        rep,
        boite.x + r_coin,
        boite.y + 1.3,
        boite.droite() - r_coin,
        boite.y + 1.3,
        pal.biseau_haut,
        1.0,
    );
    ligne(
        img,
        rep,
        boite.x + r_coin,
        boite.bas() - 1.3,
        boite.droite() - r_coin,
        boite.bas() - 1.3,
        pal.biseau_bas,
        1.1,
    );

    // 3. Cavité circulaire fraisée + CD rotatif réel (exactement centré façon BC-1 / Muji)
    let cx = boite.x + cw * 0.5;
    let cy = boite.y + ch * 0.485;
    let r_cavite = (cw.min(ch) * 0.415).max(24.0);
    let r_cd = (r_cavite - 2.6).max(20.0);

    geo.disque = GeometrieDisque {
        centre: [cx, cy],
        rayon: r_cd,
    };
    let surv_cd = survol.is_some_and(|[px, py]| geo.disque.contient(px, py));

    // Lamage circulaire fraisé (ombre interne haut, reflet métallique bas)
    img.disque(
        Disque::plein([cx, cy + 0.9], r_cavite + 1.1, pal.biseau_haut.alpha(0.75), rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx, cy - 0.6], r_cavite + 0.9, pal.biseau_bas.alpha(0.85), rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx, cy], r_cavite, pal.cavite, rep),
        Melange::Normal,
    );

    // CD en rotation : pochette d'album si disponible et en mode AlbumAuto, sinon disque CD métallique irisé
    let a_pochette = opts.style == StyleDisque::AlbumAuto && opts.texture_pochette.is_some();
    if let (StyleDisque::AlbumAuto, Some(tex)) = (opts.style, opts.texture_pochette) {
        let mat_disque = ecran_mat
            * Mat4::from_translation(Vec3::new(cx, cy, 0.0))
            * Mat4::from_rotation_z(etat.angle_rad);
        let rep_disque = img.repere(mat_disque);
        img.disque(
            Disque::plein([cx, cy + 1.0], r_cd, Couleur([0, 0, 0, 120]), rep),
            Melange::Normal,
        );
        img.vignette(
            tex,
            Vignette {
                rect: [-r_cd, -r_cd, r_cd * 2.0, r_cd * 2.0],
                uv: [0.0, 0.0, 1.0, 1.0],
                teinte: Couleur([248, 250, 254, 255]),
                repere: rep_disque,
                lecture: Lecture::Image as u32,
            },
        );
        // Fin reflet de vernis CD qui tourne doucement
        let a_ref = etat.angle_rad;
        for k in 0..2 {
            let ang = a_ref + (k as f32) * std::f32::consts::PI + 0.5;
            ligne(
                img,
                rep,
                cx + ang.cos() * (r_cd * 0.34),
                cy + ang.sin() * (r_cd * 0.34),
                cx + ang.cos() * (r_cd - 1.5),
                cy + ang.sin() * (r_cd - 1.5),
                Couleur([255, 255, 255, 36]),
                (r_cd * 0.14).clamp(3.0, 8.0),
            );
        }
    } else {
        // Surface polycarbonate CD argenté irisé haute précision
        img.disque(
            Disque::plein([cx, cy], r_cd, Couleur([202, 208, 218, 255]), rep)
                .degrade(
                    Couleur([232, 236, 244, 255]),
                    Couleur([156, 164, 178, 255]),
                    [-0.35, -0.35],
                    1.2,
                ),
            Melange::Normal,
        );
        // Reflets prismatiques irisés qui tournent avec le CD
        let teintes_iris = [
            (0.0_f32, Couleur([120, 210, 255, 52])),
            (0.28, Couleur([255, 175, 110, 44])),
            (0.56, Couleur([185, 255, 195, 42])),
            (std::f32::consts::PI, Couleur([130, 200, 255, 48])),
            (std::f32::consts::PI + 0.30, Couleur([255, 160, 210, 40])),
        ];
        for (off, col) in teintes_iris {
            let ang = etat.angle_rad + off;
            ligne(
                img,
                rep,
                cx + ang.cos() * (r_cd * 0.36),
                cy + ang.sin() * (r_cd * 0.36),
                cx + ang.cos() * (r_cd - 2.0),
                cy + ang.sin() * (r_cd - 2.0),
                col,
                (r_cd * 0.22).clamp(4.0, 11.0),
            );
        }
        // Fins sillons optiques concentriques
        for part in [0.46_f32, 0.62, 0.78, 0.92] {
            img.disque(
                Disque::plein([cx, cy], r_cd * part, Couleur::TRANSPARENT, rep)
                    .lisere(Couleur([255, 255, 255, 45]), 0.6, 0.0, 0.0, 0.0),
                Melange::Normal,
            );
        }
    }

    // Fin rebord translucide du CD + couronne polycarbonate interne
    img.disque(
        Disque::plein([cx, cy], r_cd, Couleur::TRANSPARENT, rep)
            .lisere(
                if surv_cd || etat.saisi {
                    pal.led
                } else {
                    Couleur([255, 255, 255, 130])
                },
                if surv_cd || etat.saisi { 1.6 } else { 0.9 },
                0.0,
                0.0,
                0.0,
            ),
        Melange::Normal,
    );
    if !a_pochette {
        img.disque(
            Disque::plein([cx, cy], r_cd * 0.35, Couleur([148, 156, 168, 190]), rep)
                .lisere(Couleur([255, 255, 255, 110]), 0.8, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }

    // 4. Palet presseur magnétique central usiné en aluminium moleté (tourne avec `etat.angle_rad`)
    let r_palet = (r_cd * 0.265).clamp(9.0, 19.0);
    img.disque(
        Disque::plein([cx + 0.8, cy + 1.4], r_palet + 1.0, Couleur([0, 0, 0, 125]), rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx, cy], r_palet, pal.palet, rep)
            .lisere(pal.palet_bord, 1.0, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    // Couronne moletée + 3 encoches usinées qui rendent la rotation immédiatement visible
    let r_inner = r_palet * 0.66;
    img.disque(
        Disque::plein([cx, cy], r_inner, melanger(pal.palet, pal.cavite, 0.18), rep)
            .lisere(Couleur([255, 255, 255, 120]), 0.7, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    for k in 0..3 {
        let a = etat.angle_rad + (k as f32) * (TAU / 3.0);
        let c_enc = if k == 0 {
            pal.led
        } else {
            melanger(pal.palet_bord, pal.cavite, 0.45)
        };
        ligne(
            img,
            rep,
            cx + a.cos() * (r_inner * 0.45),
            cy + a.sin() * (r_inner * 0.45),
            cx + a.cos() * (r_palet - 1.5),
            cy + a.sin() * (r_palet - 1.5),
            c_enc,
            if k == 0 { 1.7 } else { 1.1 },
        );
    }
    // Axe central acier
    img.disque(
        Disque::plein([cx, cy], (r_palet * 0.20).max(2.0), pal.cavite, rep)
            .lisere(Couleur([255, 255, 255, 110]), 0.55, 0.0, 0.0, 0.0),
        Melange::Normal,
    );

    // 5. Discret faisceau optique / bras laser très sobre en bas du logement (zéro bouton !)
    let y_led = boite.bas() - (ch * 0.068).clamp(5.5, 9.0);
    let x_led = boite.droite() - (cw * 0.095).clamp(7.5, 12.0);
    if en_lecture {
        img.disque(
            Disque::plein([x_led, y_led], 4.5, pal.led.alpha(0.36), rep)
                .degrade(pal.led.alpha(0.40), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([x_led, y_led], 1.75, pal.led, rep)
                .lisere(Couleur([0, 0, 0, 110]), 0.5, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    } else {
        img.disque(
            Disque::plein([x_led, y_led], 1.65, pal.cavite.alpha(0.75), rep)
                .lisere(pal.biseau_haut.alpha(0.55), 0.5, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }

    // 6. Quatre micro-vis fraisées discrètes aux angles du boîtier métallique
    let m_vis = (ch * 0.055).clamp(4.5, 7.0);
    let r_vis = (ch * 0.020).clamp(1.6, 2.5);
    peindre_vis_hifi(img, rep, boite.x + m_vis, boite.y + m_vis, r_vis, pal.mode_vis);
    peindre_vis_hifi(img, rep, boite.droite() - m_vis, boite.y + m_vis, r_vis, pal.mode_vis);
    peindre_vis_hifi(img, rep, boite.x + m_vis, boite.bas() - m_vis, r_vis, pal.mode_vis);
    peindre_vis_hifi(img, rep, boite.droite() - m_vis, boite.bas() - m_vis, r_vis, pal.mode_vis);

    if surv_cd && !etat.saisi {
        texte_centre(
            toile,
            img,
            rep,
            "CD · GLISSER",
            &theme.police_mono,
            7.4,
            600.0,
            Zone::new(boite.x, boite.bas() + 2.0, boite.l, 11.0),
            theme.texte_discret,
            densite,
        );
    }

    geo
}
