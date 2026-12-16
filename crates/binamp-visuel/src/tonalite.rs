//! Rack studio Tonalité : accordeur chromatique temps réel (note fondamentale à l'instant t
//! avec écart en cents) + détecteur de tonalité globale du morceau (Krumhansl-Schmuckler) +
//! chromagramme clavier 12 demi-tons.

use crate::dessin::{
    bouton_texte, cadre, cadre_arrondi, ligne, lueur_rect, rect, texte, texte_centre, Zone,
};
use crate::hifi_pbr::{peindre_sprite, peindre_sprite_teinte, peindre_texte_dot_matrix, JeuSpritesHifi};
use crate::theme::{DispositionTonalite, ModeTheme, ModuleSkin, ThemeBinamp};
use binamp_audio::{TrameAnalyse, NOTES_FR, NOTES_INTL};
use toile::{Couleur, Disque, Image, Melange, Toile};

/// Géométrie interactive du rack Tonalité.
#[derive(Clone, Debug, Default)]
pub struct GeometrieTonalite {
    pub bouton_raz: Zone,
}

/// Peint le corps interne du rack studio Tonalité (écran OLED noir ébène, tonalité globale,
/// note fondamentale instantanée, accordeur -50/+50 cents et chromagramme 12 demi-tons).
#[allow(clippy::too_many_arguments)]
pub fn peindre_corps_tonalite(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: Option<&TrameAnalyse>,
    survol: Option<[f32; 2]>,
    densite: f32,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometrieTonalite {
    let mut geo = GeometrieTonalite::default();
    if z.l < 110.0 || z.h < 56.0 {
        return geo;
    }
    let theme_eff = theme.pour_module(ModuleSkin::Tonalite);
    let theme = &theme_eff;
    if theme.disposition_tonalite() == DispositionTonalite::GoldenHifi {
        if let Some(sprites_g) = sprites_hifi.and_then(|s| s.golden.as_ref()) {
            return crate::golden_hifi::peindre_tonalite_golden_hifi(
                toile, img, rep, theme, z, trame, survol, densite, sprites_g,
            );
        }
    }
    if theme.disposition_tonalite() == DispositionTonalite::Rack500 {
        if let Some(sprites) = sprites_hifi {
            return peindre_tonalite_rack500(toile, img, rep, theme, z, trame, survol, densite, sprites);
        }
    }

    let clair = theme.mode == ModeTheme::Clair;
    // Écran OLED haute lisibilité façon accordeur rack studio (Peterson / Pitchblack Pro)
    let fond_oled = if clair {
        Couleur([24, 28, 30, 255])
    } else {
        Couleur([7, 10, 12, 255])
    };
    let bord_oled = if clair {
        Couleur([56, 66, 70, 255])
    } else {
        Couleur([34, 46, 48, 255])
    };
    let c_emeraude = Couleur([46, 224, 146, 255]);
    let c_ambre = Couleur([245, 190, 56, 255]);
    let c_rouge = Couleur([238, 76, 76, 255]);
    let c_texte = Couleur([236, 242, 244, 255]);
    let c_sec = Couleur([148, 166, 172, 255]);

    let compact = z.h < 120.0;
    let portrait = z.l < 300.0 && z.h >= 150.0;
    let gap = if compact { 4.0 } else { 6.0 };
    let h_chroma = if compact { 32.0 } else { 44.0 };
    let h_haut = (z.h - h_chroma - gap).max(36.0);

    // En mode portrait étroit : Tonalité au-dessus de Fondamentale ; sinon côte à côte
    let (z_ton, z_note) = if portrait {
        let h_bloc = ((h_haut - gap) * 0.50).floor();
        (
            Zone::new(z.x, z.y, z.l, h_bloc),
            Zone::new(z.x, z.y + h_bloc + gap, z.l, (h_haut - gap - h_bloc).max(34.0)),
        )
    } else {
        let w_g = ((z.l - gap) * 0.48).round().max(64.0);
        let w_d = (z.l - gap - w_g).max(64.0);
        (
            Zone::new(z.x, z.y, w_g, h_haut),
            Zone::new(z.x + w_g + gap, z.y, w_d, h_haut),
        )
    };
    let z_chroma = Zone::new(z.x, z.y + h_haut + gap, z.l, h_chroma);

    // 1. Écran Tonalité globale du morceau
    cadre(img, rep, z_ton, fond_oled, bord_oled, 1.0);
    rect(
        img,
        rep,
        Zone::new(z_ton.x + 1.0, z_ton.y + 1.0, (z_ton.l - 2.0).max(0.0), 1.5),
        c_emeraude.alpha(0.75),
    );

    let ri_t = z_ton.retrait(6.0);
    if ri_t.l > 44.0 && ri_t.h > 24.0 {
        texte(
            toile,
            img,
            rep,
            if ri_t.l >= 112.0 { "TONALITÉ DU MORCEAU" } else { "TONALITÉ" },
            &theme.police_mono,
            7.5,
            700.0,
            ri_t.x,
            ri_t.y,
            c_emeraude,
            densite,
        );

        // Bouton RAZ en haut à droite de l'écran Tonalité
        let w_raz = 32.0;
        let h_raz = 15.0;
        if ri_t.l >= 120.0 {
            geo.bouton_raz = Zone::new(ri_t.droite() - w_raz, ri_t.y - 1.0, w_raz, h_raz);
            let s_raz = survol.is_some_and(|[x, y]| geo.bouton_raz.contient(x, y));
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                geo.bouton_raz,
                "RAZ",
                false,
                s_raz,
                true,
                7.5,
                densite,
            );
        }

        if let Some(ton) = trame.and_then(|t| t.tonalite_morceau) {
            let nom_fr = ton.libelle_fr();
            let nom_intl = ton.libelle_intl();
            let rel = ton.relative_fr();
            let pct = (ton.confiance * 100.0).round() as u32;
            let taille_principale = if compact || ri_t.l < 150.0 { 13.0 } else { 17.0 };
            let y_nom = ri_t.y + if compact { 12.0 } else { 17.0 };
            texte(
                toile,
                img,
                rep,
                &nom_fr,
                &theme.police_sans,
                taille_principale,
                700.0,
                ri_t.x,
                y_nom,
                c_texte,
                densite,
            );
            let y_sub = y_nom + taille_principale + 3.0;
            if y_sub + 10.0 <= ri_t.bas() {
                let info = if ri_t.l >= 155.0 {
                    format!("{nom_intl} · rel. {rel} · {pct}%")
                } else {
                    format!("{nom_intl} · {pct}%")
                };
                texte(
                    toile,
                    img,
                    rep,
                    &info,
                    &theme.police_mono,
                    8.0,
                    600.0,
                    ri_t.x,
                    y_sub,
                    c_sec,
                    densite,
                );
            }
            // Barre de confiance en bas de l'écran tonalité
            if !compact && ri_t.h >= 54.0 {
                let z_conf = Zone::new(ri_t.x, ri_t.bas() - 5.0, ri_t.l, 4.0);
                rect(img, rep, z_conf, Couleur([26, 34, 36, 255]));
                let z_remp = Zone::new(z_conf.x, z_conf.y, z_conf.l * ton.confiance.clamp(0.0, 1.0), z_conf.h);
                lueur_rect(img, rep, theme, z_remp, c_emeraude, 0.55);
                rect(img, rep, z_remp, c_emeraude);
            }
        } else {
            texte_centre(
                toile,
                img,
                rep,
                "ANALYSE EN COURS…",
                &theme.police_mono,
                8.5,
                600.0,
                Zone::new(ri_t.x, ri_t.y + 12.0, ri_t.l, (ri_t.h - 12.0).max(12.0)),
                c_sec,
                densite,
            );
        }
    }

    // 2. Écran Note fondamentale instantanée (instant t) + Accordeur -50/+50 cents
    cadre(img, rep, z_note, fond_oled, bord_oled, 1.0);
    rect(
        img,
        rep,
        Zone::new(z_note.x + 1.0, z_note.y + 1.0, (z_note.l - 2.0).max(0.0), 1.5),
        c_ambre.alpha(0.75),
    );
    let ri_n = z_note.retrait(6.0);
    if ri_n.l > 44.0 && ri_n.h > 24.0 {
        texte(
            toile,
            img,
            rep,
            if ri_n.l >= 140.0 {
                "FONDAMENTALE (INSTANT T)"
            } else {
                "FONDAMENTALE"
            },
            &theme.police_mono,
            7.5,
            700.0,
            ri_n.x,
            ri_n.y,
            c_ambre,
            densite,
        );

        let note = trame.and_then(|t| t.note_instantanee);
        if let Some(n) = note {
            let fr = n.libelle_fr();
            let intl = n.libelle_intl();
            let taille_n = if compact || ri_n.l < 150.0 { 13.0 } else { 17.0 };
            let y_nom = ri_n.y + if compact { 12.0 } else { 16.0 };
            let w_fr = texte(
                toile,
                img,
                rep,
                &fr,
                &theme.police_sans,
                taille_n,
                700.0,
                ri_n.x,
                y_nom,
                c_texte,
                densite,
            );
            let details = format!("({intl}) · {:.1} Hz", n.freq_hz);
            if ri_n.x + w_fr + 70.0 <= ri_n.droite() {
                texte(
                    toile,
                    img,
                    rep,
                    &details,
                    &theme.police_mono,
                    8.5,
                    600.0,
                    ri_n.x + w_fr + 8.0,
                    y_nom + (taille_n - 9.0) * 0.5,
                    c_sec,
                    densite,
                );
            }
        } else {
            let y_nom = ri_n.y + if compact { 12.0 } else { 18.0 };
            texte(
                toile,
                img,
                rep,
                "—",
                &theme.police_mono,
                14.0,
                700.0,
                ri_n.x,
                y_nom,
                c_sec,
                densite,
            );
        }

        // Barre accordeur LED -50c · 0 · +50c en bas de l'écran note
        let h_acc = if compact { 9.0 } else { 12.0 };
        let z_acc = Zone::new(ri_n.x, ri_n.bas() - h_acc, ri_n.l, h_acc);
        cadre(img, rep, z_acc, Couleur([14, 18, 20, 255]), bord_oled, 1.0);
        let cx = z_acc.x + z_acc.l * 0.5;
        ligne(img, rep, cx, z_acc.y + 1.0, cx, z_acc.bas() - 1.0, c_emeraude.alpha(0.6), 1.0);

        if let Some(n) = note {
            let norm = (n.cents / 50.0).clamp(-1.0, 1.0);
            let px = cx + norm * (z_acc.l * 0.5 - 4.0);
            let c_ind = if n.cents.abs() < 8.0 {
                c_emeraude
            } else if n.cents.abs() < 22.0 {
                c_ambre
            } else {
                c_rouge
            };
            let z_cur = Zone::new(px - 2.5, z_acc.y + 1.5, 5.0, (z_acc.h - 3.0).max(2.0));
            lueur_rect(img, rep, theme, z_cur, c_ind, 0.8);
            rect(img, rep, z_cur, c_ind);
        }
    }

    // 3. Chromagramme clavier 12 demi-tons (Do .. Si)
    cadre(img, rep, z_chroma, fond_oled, bord_oled, 1.0);
    let ri_c = z_chroma.retrait(4.0);
    if ri_c.l > 60.0 && ri_c.h > 16.0 {
        let chroma = trame.map(|t| t.chroma).unwrap_or([0.0; 12]);
        let tonalite = trame.and_then(|t| t.tonalite_morceau);
        let note_active = trame.and_then(|t| t.note_instantanee).map(|n| n.classe as usize);
        let gap_c = 2.0;
        let w_col = ((ri_c.l - 11.0 * gap_c) / 12.0).max(4.0);
        let h_lbl = 11.0;
        let h_bar_max = (ri_c.h - h_lbl - 2.0).max(6.0);

        for i in 0..12 {
            let x = ri_c.x + i as f32 * (w_col + gap_c);
            let val = chroma[i].clamp(0.0, 1.0);
            let dans_gamme = tonalite.is_some_and(|t| t.est_dans_gamme(i as u8));
            let est_tonique = tonalite.is_some_and(|t| (t.tonique as usize) == i);
            let est_note = note_active == Some(i);

            let z_piste = Zone::new(x, ri_c.y, w_col, h_bar_max);
            let fond_col = if est_tonique {
                Couleur([24, 46, 38, 255])
            } else if dans_gamme {
                Couleur([18, 28, 30, 255])
            } else {
                Couleur([12, 15, 18, 255])
            };
            rect(img, rep, z_piste, fond_col);

            let h_fill = (h_bar_max * val).max(if val > 0.04 { 2.0 } else { 0.0 });
            if h_fill > 0.5 {
                let c_bar = if est_note {
                    c_ambre
                } else if est_tonique {
                    c_emeraude
                } else if dans_gamme {
                    theme.accent
                } else {
                    c_sec.alpha(0.55)
                };
                let zb = Zone::new(x, z_piste.bas() - h_fill, w_col, h_fill);
                if est_note || est_tonique {
                    lueur_rect(img, rep, theme, zb, c_bar, 0.55);
                }
                rect(img, rep, zb, c_bar);
            }

            let etiquette = if w_col >= 22.0 {
                NOTES_FR[i]
            } else {
                NOTES_INTL[i]
            };
            let c_lbl = if est_note {
                c_ambre
            } else if est_tonique {
                c_emeraude
            } else if dans_gamme {
                c_texte
            } else {
                c_sec.alpha(0.65)
            };
            texte_centre(
                toile,
                img,
                rep,
                etiquette,
                &theme.police_mono,
                if w_col >= 26.0 { 7.5 } else { 6.8 },
                if est_tonique || est_note { 700.0 } else { 500.0 },
                Zone::new(x, z_piste.bas() + 1.0, w_col, h_lbl),
                c_lbl,
                densite,
            );
        }
    }

    geo
}

/// Peint une diode LED ronde dans sa collerette métallique (façon bargraph CP5176).
fn peindre_led_ronde(img: &mut Image, rep: u32, cx: f32, cy: f32, r: f32, couleur: Couleur, allumee: bool) {
    img.disque(
        Disque::plein([cx, cy], r + 1.3, Couleur([22, 26, 32, 235]), rep),
        Melange::Normal,
    );
    let c_corps = if allumee {
        couleur
    } else {
        Couleur([
            (couleur.0[0] as f32 * 0.20) as u8,
            (couleur.0[1] as f32 * 0.20) as u8,
            (couleur.0[2] as f32 * 0.20) as u8,
            235,
        ])
    };
    img.disque(Disque::plein([cx, cy], r, c_corps, rep), Melange::Normal);
    if allumee {
        img.disque(
            Disque::plein([cx, cy], r * 2.1, couleur.alpha(0.24), rep),
            Melange::Normal,
        );
        img.disque(
            Disque::plein(
                [cx - r * 0.30, cy - r * 0.30],
                (r * 0.34).max(0.8),
                Couleur([255, 255, 255, 210]),
                rep,
            ),
            Melange::Normal,
        );
    }
}

/// Module Tonalité façon série 500 (Sound Skulptor CP5176) :
/// façade bleu-ardoise anodisée + 4 vis cruciformes, deux fenêtres OLED matricielles LED
/// (Tonalité globale + Note fondamentale), bouton-poussoir rond blanc rétroéclairé RAZ,
/// accordeur à LED rondes vert/jaune/rouge et rampe chromatique 12 LED.
#[allow(clippy::too_many_arguments)]
fn peindre_tonalite_rack500(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: Option<&TrameAnalyse>,
    survol: Option<[f32; 2]>,
    densite: f32,
    sprites: &JeuSpritesHifi,
) -> GeometrieTonalite {
    let mut geo = GeometrieTonalite::default();
    let clair = theme.mode == ModeTheme::Clair;
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    // Façade série 500 + 4 vis cruciformes
    let teinte_fac = if sprites.a_jaquette {
        Couleur([255, 255, 255, 255])
    } else {
        theme.teinte_sprite_facade()
    };
    peindre_sprite_teinte(img, rep, sprites.facade_rack500, z, teinte_fac);
    cadre(
        img,
        rep,
        z,
        Couleur::TRANSPARENT,
        if theme.full_theme_actif() {
            theme.bord_fort
        } else if clair {
            Couleur([126, 138, 152, 220])
        } else {
            Couleur([68, 86, 106, 230])
        },
        1.0,
    );
    let d_vis = 10.5;
    let m_vis = 5.0;
    for zv in [
        Zone::new(z.x + m_vis, z.y + m_vis, d_vis, d_vis),
        Zone::new(z.droite() - m_vis - d_vis, z.y + m_vis, d_vis, d_vis),
        Zone::new(z.x + m_vis, z.bas() - m_vis - d_vis, d_vis, d_vis),
        Zone::new(z.droite() - m_vis - d_vis, z.bas() - m_vis - d_vis, d_vis, d_vis),
    ] {
        peindre_sprite(img, rep, sprites.vis_cruciforme, zv, 0.94);
    }

    let c_serig = if theme.full_theme_actif() {
        theme.texte
    } else if clair {
        Couleur([24, 34, 46, 240])
    } else {
        Couleur([232, 240, 248, 240])
    };
    let c_vert = Couleur([58, 226, 128, 255]);
    let c_jaune = Couleur([244, 196, 52, 255]);
    let c_rouge = Couleur([238, 66, 56, 255]);
    let c_led_blanc = Couleur([232, 240, 248, 245]);

    let ri = Zone::new(z.x + 17.0, z.y + 6.0, (z.l - 34.0).max(96.0), (z.h - 12.0).max(46.0));
    let gap = 6.0;
    let portrait = ri.l < 290.0 && ri.h >= 150.0;
    let h_eff = ri.h.min(if portrait { 230.0 } else { 160.0 });
    let y0 = ri.y + (ri.h - h_eff) * 0.5;
    let h_chroma = (h_eff * 0.30).clamp(28.0, 42.0);
    let h_haut = (h_eff - h_chroma - gap).max(34.0);
    let (z_ton, z_note) = if portrait {
        let h_bloc = ((h_haut - gap) * 0.5).floor().max(34.0);
        (
            Zone::new(ri.x, y0, ri.l, h_bloc),
            Zone::new(ri.x, y0 + h_bloc + gap, ri.l, (h_haut - gap - h_bloc).max(34.0)),
        )
    } else {
        let w_g = ((ri.l - gap) * 0.50).floor();
        let w_d = (ri.l - gap - w_g).max(48.0);
        (
            Zone::new(ri.x, y0, w_g, h_haut),
            Zone::new(ri.x + w_g + gap, y0, w_d, h_haut),
        )
    };
    let z_chroma = Zone::new(ri.x, y0 + h_haut + gap, ri.l, h_chroma);

    // 1. Fenêtre OLED Tonalité globale + bouton-poussoir rond blanc lumineux RAZ (façon Sound Skulptor)
    cadre_arrondi(
        img,
        rep,
        z_ton,
        Couleur([7, 10, 14, 255]),
        if clair { Couleur([82, 92, 104, 220]) } else { Couleur([42, 54, 68, 230]) },
        1.2,
        3.5,
    );
    texte(
        toile,
        img,
        rep,
        "TONALITÉ",
        &theme.police_sans,
        7.0,
        700.0,
        z_ton.x + 6.0,
        z_ton.y + 4.0,
        c_vert,
        densite,
    );

    // Bouton-poussoir rond blanc rétroéclairé RAZ en haut à droite de la fenêtre Tonalité
    let r_raz = 7.5;
    let cx_raz = z_ton.droite() - 14.0;
    let cy_raz = z_ton.y + 11.0;
    let z_raz = Zone::new(cx_raz - r_raz - 2.0, cy_raz - r_raz - 2.0, (r_raz + 2.0) * 2.0, (r_raz + 2.0) * 2.0);
    let surv_raz = sur(z_raz);
    img.disque(
        Disque::plein([cx_raz, cy_raz], r_raz + 1.5, Couleur([24, 28, 34, 240]), rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein(
            [cx_raz, cy_raz],
            r_raz,
            if surv_raz { Couleur([255, 255, 255, 255]) } else { Couleur([232, 236, 242, 245]) },
            rep,
        ),
        Melange::Normal,
    );
    texte_centre(
        toile,
        img,
        rep,
        "R",
        &theme.police_mono,
        7.0,
        800.0,
        Zone::new(cx_raz - r_raz, cy_raz - r_raz, r_raz * 2.0, r_raz * 2.0),
        Couleur([18, 22, 28, 255]),
        densite,
    );
    geo.bouton_raz = z_raz;

    let txt_ton = trame
        .and_then(|t| t.tonalite_morceau)
        .map(|t| t.libelle_fr().to_uppercase())
        .unwrap_or_else(|| "ANALYSE...".to_string());
    let pas_t = if z_ton.h >= 56.0 { 1.85 } else { 1.45 };
    peindre_texte_dot_matrix(
        img,
        rep,
        &txt_ton,
        z_ton.x + 8.0,
        z_ton.y + (z_ton.h * 0.44).max(16.0),
        pas_t,
        c_led_blanc,
        0.55,
        z_ton.l - 16.0,
    );

    // 2. Fenêtre OLED Note fondamentale + bargraph accordeur à 9 LED rondes (rouge/jaune/vert)
    cadre_arrondi(
        img,
        rep,
        z_note,
        Couleur([7, 10, 14, 255]),
        if clair { Couleur([82, 92, 104, 220]) } else { Couleur([42, 54, 68, 230]) },
        1.2,
        3.5,
    );
    texte(
        toile,
        img,
        rep,
        "FONDAMENTALE",
        &theme.police_sans,
        7.0,
        700.0,
        z_note.x + 6.0,
        z_note.y + 4.0,
        c_jaune,
        densite,
    );
    let note_inst = trame.and_then(|t| t.note_instantanee);
    let txt_note = note_inst
        .map(|n| format!("{}  {:+.0}C", n.libelle_fr().to_uppercase(), n.cents))
        .unwrap_or_else(|| "--".to_string());
    peindre_texte_dot_matrix(
        img,
        rep,
        &txt_note,
        z_note.x + 8.0,
        z_note.y + (z_note.h * 0.36).max(15.0),
        1.65,
        c_jaune,
        0.55,
        z_note.l - 16.0,
    );

    // 9 LED rondes d'accordeur (-50 .. 0 .. +50 cents)
    let nb_leds = 9usize;
    let y_leds = z_note.bas() - 9.0;
    let pas_l = ((z_note.l - 20.0) / (nb_leds - 1) as f32).max(6.0);
    let idx_actif = note_inst.map(|n| {
        let t = ((n.cents + 50.0) / 100.0).clamp(0.0, 1.0);
        (t * (nb_leds - 1) as f32).round() as usize
    });
    for i in 0..nb_leds {
        let lx = z_note.x + 10.0 + i as f32 * pas_l;
        let dist_c = (i as i32 - 4).abs();
        let col = if dist_c == 0 {
            c_vert
        } else if dist_c <= 2 {
            c_jaune
        } else {
            c_rouge
        };
        peindre_led_ronde(img, rep, lx, y_leds, 2.7, col, idx_actif == Some(i));
    }

    // 3. Rampe chromatique 12 demi-tons à LED rondes (façon bargraph CP5176)
    let chroma = trame.map(|t| t.chroma).unwrap_or([0.0; 12]);
    let tonalite = trame.and_then(|t| t.tonalite_morceau);
    let note_cls = note_inst.map(|n| n.classe as usize);
    let pas_c = z_chroma.l / 12.0;
    let r_led_c = (pas_c * 0.22).clamp(2.4, 4.4);
    let y_led_c = z_chroma.y + (z_chroma.h - 12.0) * 0.45;
    for i in 0..12 {
        let cx = z_chroma.x + (i as f32 + 0.5) * pas_c;
        let val = chroma[i].clamp(0.0, 1.0);
        let est_note = note_cls == Some(i);
        let est_ton = tonalite.is_some_and(|t| t.tonique as usize == i);
        let dans_g = tonalite.is_some_and(|t| t.est_dans_gamme(i as u8));
        let col = if est_note {
            c_rouge
        } else if est_ton {
            c_vert
        } else if dans_g {
            c_jaune
        } else {
            c_vert
        };
        peindre_led_ronde(img, rep, cx, y_led_c, r_led_c, col, est_note || est_ton || val > 0.35);
        let lbl = if pas_c >= 24.0 { NOTES_FR[i] } else { NOTES_INTL[i] };
        texte_centre(
            toile,
            img,
            rep,
            lbl,
            &theme.police_mono,
            if pas_c >= 24.0 { 7.2 } else { 6.4 },
            if est_ton || est_note { 700.0 } else { 500.0 },
            Zone::new(cx - pas_c * 0.5, z_chroma.bas() - 12.0, pas_c, 11.0),
            if est_note || est_ton { theme.accent } else { c_serig.alpha(0.86) },
            densite,
        );
    }

    geo
}
