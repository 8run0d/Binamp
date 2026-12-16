//! Composant BVue de l'égaliseur multi-bandes (5, 10 ou 20 bandes) + préampli + courbe de réponse
//! fréquentielle temps réel.

use crate::dessin::{
    bouton_texte, cadre, cadre_arrondi, ligne, lueur_rect, onglet_minimal, rect, rect_arrondi,
    texte_centre, texte_droite, tronquer, Zone,
};
use crate::hifi_pbr::{peindre_sprite_teinte, JeuSpritesHifi};
use crate::kinetik::{encre_contour_kinetik, encre_sur_aplat};
use crate::metal::peindre_ecran_verre_hifi;
use crate::theme::{
    melanger, BudgetGraphique, DispositionEq, ModeTheme, ModuleSkin, StyleTheme, ThemeBinamp,
};
use binamp_audio::{courbe_reponse_eq, ModeBandesEq, ReglageEq, TrameAnalyse, NB_BANDES};
use toile::{Couleur, Disque, Image, Melange, Toile};

/// Géométrie calculée lors de la peinture, utilisée pour la détection des clics et glissers.
#[derive(Clone, Debug)]
pub struct GeometrieEq {
    pub bouton_actif: Zone,
    pub bouton_raz: Zone,
    pub bouton_presets: Zone,
    pub boutons_mode_bandes: [(Zone, ModeBandesEq); 3],
    pub piste_preampli: Zone,
    pub pistes_bandes: Vec<Zone>,
}

impl Default for GeometrieEq {
    fn default() -> Self {
        Self {
            bouton_actif: Zone::default(),
            bouton_raz: Zone::default(),
            bouton_presets: Zone::default(),
            boutons_mode_bandes: [
                (Zone::default(), ModeBandesEq::Bandes5),
                (Zone::default(), ModeBandesEq::Bandes10),
                (Zone::default(), ModeBandesEq::Bandes20),
            ],
            piste_preampli: Zone::default(),
            pistes_bandes: Vec::new(),
        }
    }
}

/// Résultat d'une interaction sur l'égaliseur.
#[derive(Clone, Debug)]
pub enum ActionEq {
    Aucune,
    Modifie(ReglageEq),
    BasculerMenuPresets,
}

/// Glisser en cours sur un curseur de l'égaliseur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurseurEqActif {
    Preampli,
    Bande(usize),
}

/// Peint le panneau d'égaliseur (5, 10 ou 20 bandes) + courbe de réponse dans `z`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_egaliseur(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    eq: &ReglageEq,
    nom_preset: &str,
    presets_ouvert: bool,
    trame: Option<&TrameAnalyse>,
    survol: Option<[f32; 2]>,
    densite: f32,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometrieEq {
    peindre_egaliseur_interne(
        toile,
        img,
        rep,
        theme,
        z,
        eq,
        nom_preset,
        presets_ouvert,
        trame,
        survol,
        densite,
        true,
        sprites_hifi,
    )
}

/// Peint l'égaliseur dans `z` avec contrôle de l'affichage du bouton `EQ: ON / BYPASS`.
///
/// Lorsque `afficher_bouton_actif` vaut `false` (par exemple dans le panneau FX unifié où
/// l'en-tête de rack porte déjà la bascule `ON/OFF`), la barre d'outils commence directement par
/// `RAZ`, `PRESETS`, `5B | 10B | 20B` et l'indicateur de préampli.
#[allow(clippy::too_many_arguments)]
pub fn peindre_egaliseur_interne(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    eq: &ReglageEq,
    nom_preset: &str,
    presets_ouvert: bool,
    trame: Option<&TrameAnalyse>,
    survol: Option<[f32; 2]>,
    densite: f32,
    afficher_bouton_actif: bool,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometrieEq {
    let theme_eff = theme.pour_module(ModuleSkin::Egaliseur);
    let theme = &theme_eff;
    if theme.disposition_eq() == DispositionEq::GoldenHifi {
        if let Some(sprites_g) = sprites_hifi.and_then(|s| s.golden.as_ref()) {
            return crate::golden_hifi::peindre_egaliseur_golden_hifi(
                toile,
                img,
                rep,
                theme,
                z,
                eq,
                nom_preset,
                presets_ouvert,
                survol,
                densite,
                afficher_bouton_actif,
                sprites_g,
            );
        }
    }
    if theme.disposition_eq() == DispositionEq::BrikStage {
        if let Some(sprites) = sprites_hifi {
            return peindre_egaliseur_brik(
                toile,
                img,
                rep,
                theme,
                z,
                eq,
                nom_preset,
                presets_ouvert,
                survol,
                densite,
                afficher_bouton_actif,
                sprites,
            );
        }
    }
    let mut geo = GeometrieEq::default();
    let pad = if afficher_bouton_actif {
        10.0
    } else if z.h < 145.0 || z.l < 260.0 {
        5.0
    } else {
        7.0
    };
    let inner = z.retrait(pad);
    let min_l = if afficher_bouton_actif { 120.0 } else { 96.0 };
    let min_h = if afficher_bouton_actif { 90.0 } else { 68.0 };
    if inner.l < min_l || inner.h < min_h {
        return geo;
    }

    // Barre supérieure : (EQ: ON optionnel), RAZ, PRESETS ▾, onglets 5B | 10B | 20B et préampli
    let h_barre = if inner.h < 130.0 { 20.0 } else { 22.0 };
    let barre = Zone::new(inner.x, inner.y, inner.l, h_barre);
    let x_raz = if afficher_bouton_actif {
        geo.bouton_actif = Zone::new(barre.x, barre.y, 60.0, barre.h);
        let s_act = survol.is_some_and(|[x, y]| geo.bouton_actif.contient(x, y));
        if eq.actif {
            lueur_rect(img, rep, theme, geo.bouton_actif, theme.accent, 0.55);
        }
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_actif,
            if eq.actif { "EQ: ON" } else { "BYPASS" },
            eq.actif,
            s_act,
            true,
            10.0,
            densite,
        );
        geo.bouton_actif.droite() + 6.0
    } else {
        barre.x
    };

    let w_raz = if inner.l < 250.0 { 34.0 } else { 40.0 };
    geo.bouton_raz = Zone::new(x_raz, barre.y, w_raz, barre.h);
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
        if inner.l < 250.0 { 9.0 } else { 10.0 },
        densite,
    );

    // Bouton unique de menu des préréglages (intégrés + utilisateur)
    let w_onglet = if inner.l < 280.0 { 27.0 } else { 32.0 };
    let gap_onglet = 2.0;
    let w_groupe_modes = 3.0 * w_onglet + 2.0 * gap_onglet;
    let gap_barre = if inner.l < 260.0 { 4.0 } else { 6.0 };
    let px = geo.bouton_raz.droite() + gap_barre;
    let w_dispo_total = (barre.droite() - px).max(0.0);
    let reserve_modes = if w_dispo_total >= w_groupe_modes + 52.0 {
        w_groupe_modes + gap_barre
    } else {
        0.0
    };
    let w_dispo_presets = (w_dispo_total - reserve_modes).max(0.0);

    let nom_propre = nom_preset.trim();
    let libelle_presets = if nom_propre.is_empty() || w_dispo_presets < 126.0 {
        if w_dispo_presets >= 74.0 {
            "PRESETS ▾".to_string()
        } else {
            "PRS ▾".to_string()
        }
    } else {
        let max_ch = (((w_dispo_presets - 76.0) / 6.2).floor() as usize).clamp(4, 14);
        format!("PRESETS : {} ▾", tronquer(&nom_propre.to_uppercase(), max_ch))
    };
    let w_estimee = libelle_presets.chars().count() as f32 * 6.2 + 16.0;
    let w_min_presets = if w_dispo_presets >= 136.0 { 136.0 } else { 46.0 };
    let w_presets = w_estimee.clamp(w_min_presets, 190.0).min(w_dispo_presets);
    if w_presets >= 44.0 {
        geo.bouton_presets = Zone::new(px, barre.y, w_presets, barre.h);
        let s_pres = survol.is_some_and(|[x, y]| geo.bouton_presets.contient(x, y));
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_presets,
            &libelle_presets,
            presets_ouvert,
            s_pres,
            true,
            if inner.l < 260.0 { 8.5 } else { 9.5 },
            densite,
        );
    }

    // Trois petits onglets 5B | 10B | 20B pour basculer instantanément le nombre de bandes
    let x_depart_modes = if geo.bouton_presets.l > 0.0 {
        geo.bouton_presets.droite() + gap_barre
    } else {
        geo.bouton_raz.droite() + gap_barre
    };
    let mut x_fin_gauche = x_depart_modes - gap_barre;
    if x_depart_modes + w_groupe_modes <= barre.droite() + 0.5 {
        let z_groupe = Zone::new(x_depart_modes, barre.y, w_groupe_modes, barre.h);
        cadre(img, rep, z_groupe, theme.surface_ecran, theme.bord, 1.0);
        let mut mx = x_depart_modes;
        for (idx, &mode) in ModeBandesEq::TOUS.iter().enumerate() {
            let zm = Zone::new(mx, barre.y + 1.0, w_onglet, (barre.h - 2.0).max(12.0));
            geo.boutons_mode_bandes[idx] = (zm, mode);
            let s_m = survol.is_some_and(|[x, y]| zm.contient(x, y));
            let est_actif = eq.mode_bandes == mode;
            if est_actif && !s_m {
                lueur_rect(
                    img,
                    rep,
                    theme,
                    Zone::new(zm.x, zm.bas() - 2.0, zm.l, 2.0),
                    theme.accent,
                    0.5,
                );
            }
            onglet_minimal(
                toile,
                img,
                rep,
                theme,
                zm,
                mode.etiquette(),
                est_actif,
                s_m,
                densite,
            );
            mx += w_onglet + gap_onglet;
        }
        x_fin_gauche = z_groupe.droite();
    }

    // Discret indicateur de préampli à droite si l'espace le permet
    if barre.droite() - x_fin_gauche >= 98.0 {
        let info = format!("[ PRÉ {:+.1} dB ]", eq.preampli_db);
        texte_droite(
            toile,
            img,
            rep,
            &info,
            &theme.police_mono,
            9.0,
            500.0,
            barre,
            2.0,
            theme.texte_discret,
            densite,
        );
    }

    // Courbe de réponse fréquentielle détaillée au-dessus des faders (s'adapte en mode compact et zoomé)
    let h_courbe = if inner.h < 130.0 {
        (inner.h * 0.27).clamp(26.0, 38.0)
    } else if inner.h < 170.0 {
        (inner.h * 0.30).clamp(38.0, 54.0)
    } else {
        (inner.h * 0.31).clamp(52.0, 96.0)
    };
    let gap_courbe = if inner.h < 130.0 { 4.0 } else { 5.0 };
    let z_courbe = Zone::new(inner.x, barre.bas() + gap_courbe, inner.l, h_courbe);
    peindre_courbe_eq(toile, img, rep, theme, z_courbe, eq, trame, densite);

    // Zone des faders (PRÉ + 5, 10 ou 20 bandes)
    let y_faders = z_courbe.bas() + if inner.h < 130.0 { 5.0 } else { 7.0 };
    let h_faders = (inner.bas() - y_faders - 15.0).max(20.0);
    let z_faders = Zone::new(inner.x, y_faders, inner.l, h_faders);

    let gains = eq.gains_actifs();
    let etiquettes = eq.mode_bandes.etiquettes();
    let nb_bandes = eq
        .mode_bandes
        .nb_bandes()
        .min(gains.len())
        .min(etiquettes.len());
    let nb_cols = 1 + nb_bandes;
    let col_w = z_faders.l / nb_cols as f32;
    let mid_y = z_faders.y + z_faders.h * 0.5;

    // Ligne 0 dB commune
    ligne(
        img,
        rep,
        z_faders.x,
        mid_y,
        z_faders.droite(),
        mid_y,
        theme.bord_fort,
        1.0,
    );

    // Préampli (colonne 0)
    let marge_pre = if col_w < 24.0 { 1.0 } else { 2.0 };
    let z_pre = Zone::new(
        z_faders.x + marge_pre,
        z_faders.y,
        (col_w - marge_pre * 2.0 - 2.0).max(6.0),
        z_faders.h,
    );
    geo.piste_preampli = z_pre;
    let pre_survole = survol.is_some_and(|[x, y]| z_pre.contient(x, y));

    // Calcul préalable des zones de bandes pour connaître la bande survolée avant peinture
    geo.pistes_bandes = Vec::with_capacity(nb_bandes);
    let marge = if col_w < 24.0 { 1.0 } else { 2.0 };
    let mut bande_survolee: Option<usize> = None;
    for i in 0..nb_bandes {
        let zx = z_faders.x + (i + 1) as f32 * col_w + marge;
        let zb = Zone::new(zx, z_faders.y, (col_w - 2.0 * marge).max(6.0), z_faders.h);
        if survol.is_some_and(|[x, y]| zb.contient(x, y)) {
            bande_survolee = Some(i);
        }
        geo.pistes_bandes.push(zb);
    }

    peindre_fader(
        toile,
        img,
        rep,
        theme,
        z_pre,
        col_w,
        eq.preampli_db,
        "PRÉ",
        true,
        true,
        pre_survole || (col_w >= 26.0 && eq.preampli_db.abs() >= 0.4 && bande_survolee != Some(0)),
        eq.actif,
        pre_survole,
        densite,
    );

    // Séparateur vertical entre PRÉ et les bandes
    let x_sep = z_faders.x + col_w - 1.5;
    ligne(
        img,
        rep,
        x_sep,
        z_faders.y,
        x_sep,
        z_faders.bas(),
        theme.bord,
        1.0,
    );

    // Bandes (5, 10 ou 20)
    let compact = col_w < 26.0;
    let pas_etiq = if col_w < 14.0 {
        3
    } else if compact {
        2
    } else {
        1
    };
    for i in 0..nb_bandes {
        let zb = geo.pistes_bandes[i];
        let surv = bande_survolee == Some(i);
        let voisin_survole =
            bande_survolee.is_some_and(|s| s != i && s.abs_diff(i) == 1) || (i == 0 && pre_survole);
        let afficher_etiquette = if !compact {
            true
        } else if surv {
            true
        } else if voisin_survole {
            false
        } else {
            i % pas_etiq == 0
        };
        let afficher_valeur = if surv {
            true
        } else if compact {
            false
        } else {
            gains[i].abs() >= 0.4 && !voisin_survole
        };

        peindre_fader(
            toile,
            img,
            rep,
            theme,
            zb,
            col_w,
            gains[i],
            etiquettes[i],
            false,
            afficher_etiquette,
            afficher_valeur,
            eq.actif,
            surv,
            densite,
        );
    }

    geo
}

/// Peint un segment de remplissage entre la courbe `(x0, y0)-(x1, y1)` et la ligne `mid` (0 dB),
/// en découpant proprement au passage à zéro pour garantir des polygones convexes, avec une
/// seconde passe plus dense contre la courbe pour un rendu volumique doux.
#[allow(clippy::too_many_arguments)]
fn remplir_segment_eq(
    img: &mut Image,
    rep: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    mid: f32,
    c_boost: Couleur,
    c_boost_bord: Couleur,
    c_cut: Couleur,
    c_cut_bord: Couleur,
) {
    let d0 = y0 - mid;
    let d1 = y1 - mid;
    if d0.abs() < 0.35 && d1.abs() < 0.35 {
        return;
    }

    let peindre_cote = |img: &mut Image, xa: f32, ya: f32, xb: f32, yb: f32, est_boost: bool| {
        let da = (ya - mid).abs();
        let db = (yb - mid).abs();
        if da < 0.35 && db < 0.35 {
            return;
        }
        let (c_base, c_bord) = if est_boost {
            (c_boost, c_boost_bord)
        } else {
            (c_cut, c_cut_bord)
        };
        if da < 0.35 {
            img.polygone(rep, &[[xa, mid, 0.0], [xb, yb, 0.0], [xb, mid, 0.0]], c_base);
            if c_bord.0[3] > 0 && db > 2.2 {
                let yb_r = yb + (mid - yb) * 0.36;
                img.polygone(rep, &[[xa, mid, 0.0], [xb, yb, 0.0], [xb, yb_r, 0.0]], c_bord);
            }
        } else if db < 0.35 {
            img.polygone(rep, &[[xa, ya, 0.0], [xb, mid, 0.0], [xa, mid, 0.0]], c_base);
            if c_bord.0[3] > 0 && da > 2.2 {
                let ya_r = ya + (mid - ya) * 0.36;
                img.polygone(rep, &[[xa, ya, 0.0], [xb, mid, 0.0], [xa, ya_r, 0.0]], c_bord);
            }
        } else {
            img.polygone(
                rep,
                &[
                    [xa, ya, 0.0],
                    [xb, yb, 0.0],
                    [xb, mid, 0.0],
                    [xa, mid, 0.0],
                ],
                c_base,
            );
            if c_bord.0[3] > 0 && (da > 2.2 || db > 2.2) {
                let ya_r = ya + (mid - ya) * 0.36;
                let yb_r = yb + (mid - yb) * 0.36;
                img.polygone(
                    rep,
                    &[
                        [xa, ya, 0.0],
                        [xb, yb, 0.0],
                        [xb, yb_r, 0.0],
                        [xa, ya_r, 0.0],
                    ],
                    c_bord,
                );
            }
        }
    };

    if (d0 < 0.0 && d1 > 0.0) || (d0 > 0.0 && d1 < 0.0) {
        let t = -d0 / (d1 - d0);
        let xm = x0 + (x1 - x0) * t;
        peindre_cote(img, x0, y0, xm, mid, d0 < 0.0);
        peindre_cote(img, xm, mid, x1, y1, d1 < 0.0);
    } else {
        peindre_cote(img, x0, y0, x1, y1, d0 <= 0.0 && d1 <= 0.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn peindre_courbe_eq(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    eq: &ReglageEq,
    trame: Option<&TrameAnalyse>,
    densite: f32,
) {
    let theme_oled_stock;
    let theme_courbe: &ThemeBinamp = if theme.style == StyleTheme::Hifi {
        peindre_ecran_verre_hifi(img, rep, theme, z, 4.0);
        if theme.mode == ModeTheme::Clair {
            theme_oled_stock = theme.avec_mode(ModeTheme::Sombre);
            &theme_oled_stock
        } else {
            theme
        }
    } else {
        cadre(img, rep, z, theme.surface_ecran, theme.bord, 1.0);
        theme
    };
    let theme = theme_courbe;
    let inner = z.retrait(3.0);
    if inner.l < 72.0 || inner.h < 18.0 {
        return;
    }

    let clair = theme.mode == ModeTheme::Clair;
    let marge_bas_plot = if inner.h >= 38.0 { 14.0 } else { 4.0 };
    let plot = Zone::new(
        inner.x + 22.0,
        inner.y + 3.0,
        (inner.l - 26.0).max(24.0),
        (inner.h - marge_bas_plot - 3.0).max(14.0),
    );
    let mid = plot.y + plot.h * 0.5;
    let demi_h = plot.h * 0.5;
    let db_vers_y = |db: f32| -> f32 {
        (mid - (db / 14.0).clamp(-1.0, 1.0) * demi_h).clamp(plot.y, plot.bas())
    };

    const F_MIN: f32 = 20.0;
    const F_MAX: f32 = 20_000.0;
    let ln_ratio = (F_MAX / F_MIN).ln();
    let freq_vers_t = |f: f32| -> f32 { ((f / F_MIN).ln() / ln_ratio).clamp(0.0, 1.0) };

    // 1. Spectre fantôme temps réel en arrière-plan
    if let Some(tr) = trame {
        let col_spec = theme.texte_discret.alpha(if clair { 0.15 } else { 0.16 });
        let pas = plot.l / NB_BANDES as f32;
        let bw = (pas - 0.8).max(1.0);
        for b in 0..NB_BANDES {
            let v = tr.bandes[b].clamp(0.0, 1.0);
            if v > 0.015 {
                let bh = (v * plot.h * 0.90).max(1.0);
                let bx = plot.x + b as f32 * pas;
                rect(img, rep, Zone::new(bx, plot.bas() - bh, bw, bh), col_spec);
            }
        }
    }

    // 2. Grille de mesure détaillée : niveaux dB (+12, +6, 0, -6, -12) et repères log de fréquence
    let c_grille_h = theme.grille.alpha(if clair { 0.68 } else { 0.72 });
    let c_grille_v = theme.grille.alpha(if clair { 0.58 } else { 0.65 });
    let c_zero = theme.bord_fort.alpha(if clair { 0.88 } else { 0.92 });
    let c_repere = theme.texte_discret.alpha(if clair { 0.92 } else { 0.84 });

    for (db, etiquette) in [
        (12.0_f32, Some("+12")),
        (6.0, None),
        (0.0, Some("0")),
        (-6.0, None),
        (-12.0, Some("-12")),
    ] {
        let y = db_vers_y(db);
        let est_zero = db.abs() < 0.01;
        ligne(
            img,
            rep,
            plot.x,
            y,
            plot.droite(),
            y,
            if est_zero { c_zero } else { c_grille_h },
            if est_zero { 1.0 } else { 0.8 },
        );
        if let Some(lbl) = etiquette {
            if est_zero || plot.h >= 28.0 {
                texte_droite(
                    toile,
                    img,
                    rep,
                    lbl,
                    &theme.police_mono,
                    7.5,
                    500.0,
                    Zone::new(inner.x, y - 5.0, 19.0, 10.0),
                    1.0,
                    c_repere,
                    densite,
                );
            }
        }
    }

    for (freq, lbl) in [
        (60.0_f32, "60"),
        (250.0, "250"),
        (1_000.0, "1k"),
        (4_000.0, "4k"),
        (16_000.0, "16k"),
    ] {
        let fx = plot.x + freq_vers_t(freq) * plot.l;
        ligne(img, rep, fx, plot.y, fx, plot.bas(), c_grille_v, 0.8);
        if inner.h >= 38.0 {
            let z_lbl = Zone::new(
                (fx - 12.0).clamp(plot.x, (plot.droite() - 24.0).max(plot.x)),
                plot.bas() + 1.5,
                24.0,
                10.0,
            );
            texte_centre(
                toile,
                img,
                rep,
                lbl,
                &theme.police_mono,
                7.5,
                500.0,
                z_lbl,
                c_repere,
                densite,
            );
        }
    }

    // 3. Calcul haute résolution (128 points log de 20 Hz à 20 kHz) avec cache thread-local
    const NB: usize = 128;
    type CleCacheEq = (ModeBandesEq, f32, usize, [f32; 20]);
    std::thread_local! {
        static CACHE_EQ: std::cell::RefCell<Option<(CleCacheEq, [f32; NB])>> =
            const { std::cell::RefCell::new(None) };
    }

    let gains = eq.gains_actifs();
    let est_plat = eq.preampli_db.abs() < 0.01 && gains.iter().all(|g| g.abs() < 0.01);
    let reponse: [f32; NB] = if est_plat {
        [0.0; NB]
    } else {
        let mut gains_cle = [0.0_f32; 20];
        let nb_c = gains.len().min(20);
        gains_cle[..nb_c].copy_from_slice(&gains[..nb_c]);
        let cle_eq: CleCacheEq = (eq.mode_bandes, eq.preampli_db, nb_c, gains_cle);
        CACHE_EQ.with(|cell| {
            let mut garde = cell.borrow_mut();
            if let Some((ref cle, ref vals)) = *garde {
                if *cle == cle_eq {
                    return *vals;
                }
            }
            let mut freqs = [0.0_f32; NB];
            for (i, f) in freqs.iter_mut().enumerate() {
                *f = F_MIN * (ln_ratio * (i as f32 / (NB - 1) as f32)).exp();
            }
            let mut reg_calc = eq.clone();
            reg_calc.actif = true;
            let calc = courbe_reponse_eq(&reg_calc, 48_000, &freqs);
            let mut arr = [0.0_f32; NB];
            arr.copy_from_slice(&calc[..NB]);
            *garde = Some((cle_eq, arr));
            arr
        })
    };

    let mut pts = [(0.0_f32, 0.0_f32); NB];
    for (i, &db) in reponse.iter().enumerate() {
        let x = plot.x + (i as f32 / (NB - 1) as f32) * plot.l;
        let y = db_vers_y(db);
        pts[i] = (x, y);
    }

    // 4. Remplissage plein dégradé vers la ligne 0 dB
    let (c_boost, c_boost_bord, c_cut, c_cut_bord) = if !eq.actif {
        let gris = theme.texte_discret.alpha(0.10);
        (gris, Couleur::TRANSPARENT, gris, Couleur::TRANSPARENT)
    } else {
        (
            theme.accent.alpha(if clair { 0.22 } else { 0.28 }),
            theme.accent.alpha(if clair { 0.14 } else { 0.16 }),
            theme.accent.alpha(if clair { 0.14 } else { 0.16 }),
            theme.accent.alpha(if clair { 0.07 } else { 0.09 }),
        )
    };
    if !est_plat {
        for seg in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
            remplir_segment_eq(
                img,
                rep,
                x0,
                y0,
                x1,
                y1,
                mid,
                c_boost,
                c_boost_bord,
                c_cut,
                c_cut_bord,
            );
        }
    }

    // 5. Courbe lissée avec halo modulé par `theme.glow_accent` (+ 2e passe douce hors mode Sobre)
    let c_courbe = if eq.actif {
        theme.accent_vif
    } else {
        theme.texte_discret
    };
    let glow = if eq.actif {
        theme.glow_accent.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if eq.actif && glow > 0.2 && theme.budget != BudgetGraphique::Sobre {
        let alpha_large = (0.06 + 0.14 * glow).min(0.28);
        let ep_large = 7.5 + 4.5 * glow;
        let c_halo_large = c_courbe.alpha(alpha_large);
        for seg in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
            ligne(img, rep, x0, y0, x1, y1, c_halo_large, ep_large);
        }
    }
    let alpha_halo = (0.14 + 0.32 * glow).min(0.65);
    let ep_halo = 3.6 + 2.4 * glow;
    let c_halo = c_courbe.alpha(alpha_halo);
    for seg in pts.windows(2) {
        let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
        ligne(img, rep, x0, y0, x1, y1, c_halo, ep_halo);
    }
    for seg in pts.windows(2) {
        let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
        ligne(img, rep, x0, y0, x1, y1, c_courbe, 2.0);
    }

    // 6. Les 5, 10 ou 20 nœuds de bande positionnés exactement sur la courbe
    let freqs_bandes = eq.mode_bandes.frequences();
    let nb_noeuds = freqs_bandes.len().min(gains.len());
    let compact = nb_noeuds > 12;
    let r_ext = if compact { 2.7 } else { 3.4 };
    let r_int = if compact { 1.9 } else { 2.6 };
    let mut disques = Vec::with_capacity(nb_noeuds * 3);
    for idx in 0..nb_noeuds {
        let freq = freqs_bandes[idx];
        let t = freq_vers_t(freq);
        let nx = plot.x + t * plot.l;
        let f_idx = t * (NB - 1) as f32;
        let i0 = (f_idx.floor() as usize).min(NB - 1);
        let i1 = (i0 + 1).min(NB - 1);
        let frac = f_idx - i0 as f32;
        let db = reponse[i0] + (reponse[i1] - reponse[i0]) * frac;
        let ny = db_vers_y(db);

        let modifie = gains[idx].abs() >= 0.05;
        if modifie && eq.actif {
            if glow > 0.15 {
                disques.push(Disque::plein(
                    [nx, ny],
                    r_ext + 2.2 * glow,
                    theme.accent_vif.alpha((0.16 + 0.24 * glow).min(0.5)),
                    rep,
                ));
            }
            disques.push(Disque::plein(
                [nx, ny],
                r_ext,
                theme.surface_ecran.alpha(0.85),
                rep,
            ));
            disques.push(Disque::plein([nx, ny], r_int, theme.accent_vif, rep));
        } else {
            disques.push(Disque::plein([nx, ny], r_ext - 0.3, c_courbe, rep));
            disques.push(Disque::plein(
                [nx, ny],
                (r_int - 0.5).max(1.3),
                theme.surface_ecran,
                rep,
            ));
        }
    }
    img.disques(&disques, Melange::Normal);
}

#[allow(clippy::too_many_arguments)]
fn peindre_fader(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    col_w: f32,
    db: f32,
    etiquette: &str,
    est_preampli: bool,
    afficher_etiquette: bool,
    afficher_valeur: bool,
    actif: bool,
    survole: bool,
    densite: f32,
) {
    let cx = z.x + z.l * 0.5;
    let rail_w = if z.l < 18.0 { 3.0 } else { 4.0 };
    let rail = Zone::new(cx - rail_w * 0.5, z.y + 4.0, rail_w, (z.h - 8.0).max(16.0));
    let norm = ((db + 12.0) / 24.0).clamp(0.0, 1.0);
    let mid_y = rail.y + rail.h * 0.5;
    let curseur_y = rail.bas() - norm * rail.h;

    if theme.style == StyleTheme::Kinetik {
        // Faders EQ en colonnes-pilules polychromes façon Okazz avec tête disque contrastée
        let pal = theme.couleurs_kinetik();
        let c_encre = encre_contour_kinetik(theme);
        let idx_col = etiquette.bytes().fold(0usize, |acc, b| acc.wrapping_add(b as usize)) % 4;
        let col_bande = if est_preampli { pal[0] } else { pal[idx_col] };
        let pw = (z.l * 0.44).clamp(6.0, 13.0);
        let z_tube = Zone::new(cx - pw * 0.5, rail.y, pw, rail.h);
        cadre_arrondi(img, rep, z_tube, theme.surface_ecran, c_encre.alpha(0.75), 1.4, pw * 0.5);
        // Remplissage depuis le bas jusqu'à curseur_y
        let h_remp = (z_tube.bas() - curseur_y).clamp(0.0, z_tube.h);
        if h_remp > 2.0 {
            let z_remp = Zone::new(z_tube.x + 1.5, curseur_y, (z_tube.l - 3.0).max(2.0), h_remp);
            rect_arrondi(
                img,
                rep,
                z_remp,
                if actif { col_bande } else { theme.texte_discret.alpha(0.45) },
                (z_remp.l * 0.5).min(h_remp * 0.5),
            );
        }
        // Repère 0 dB
        ligne(img, rep, z_tube.x - 3.0, mid_y, z_tube.droite() + 3.0, mid_y, c_encre.alpha(0.4), 1.0);
        // Pastille tête de fader
        let r_tete = (pw * 0.62).clamp(4.5, 8.2);
        img.disque(Disque::plein([cx, curseur_y], r_tete + 1.6, c_encre, rep), Melange::Normal);
        img.disque(
            Disque::plein([cx, curseur_y], r_tete, if survole { pal[1] } else { col_bande }, rep),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([cx, curseur_y], r_tete * 0.34, encre_sur_aplat(col_bande), rep),
            Melange::Normal,
        );
        if afficher_valeur {
            let v_txt = if db.abs() < 0.05 { "0".to_string() } else { format!("{db:+.0}") };
            texte_centre(
                toile,
                img,
                rep,
                &v_txt,
                &theme.police_mono,
                7.6,
                700.0,
                Zone::new(cx - col_w * 0.5, z.y - 12.0, col_w, 11.0),
                if survole { col_bande } else { theme.texte_secondaire },
                densite,
            );
        }
        if afficher_etiquette {
            texte_centre(
                toile,
                img,
                rep,
                etiquette,
                &theme.police_mono,
                7.6,
                700.0,
                Zone::new(cx - col_w * 0.5, z.bas() + 2.0, col_w, 11.0),
                theme.texte_discret,
                densite,
            );
        }
        return;
    }

    if theme.style == StyleTheme::Hifi {
        // Vrai fader linéaire hi-fi : graduations gravées au laser, fente fraisée noire et capuchon alu 3D concave
        let clair = theme.mode == ModeTheme::Clair;
        let c_grad = if clair {
            Couleur([78, 84, 94, 155])
        } else {
            Couleur([148, 156, 172, 115])
        };
        if z.l >= 16.0 {
            let tick_ext = (z.l * 0.38).min(11.0);
            let tick_int = rail_w * 0.5 + 2.0;
            for step in 0..=8 {
                let t = step as f32 / 8.0;
                let gy = rail.y + t * rail.h;
                let long = step == 0 || step == 4 || step == 8;
                let l_t = if long { tick_ext } else { tick_int + (tick_ext - tick_int) * 0.55 };
                let c_t = if step == 4 { theme.accent.alpha(0.75) } else { c_grad };
                ligne(img, rep, cx - l_t, gy, cx - tick_int, gy, c_t, if long { 1.0 } else { 0.7 });
                ligne(img, rep, cx + tick_int, gy, cx + l_t, gy, c_t, if long { 1.0 } else { 0.7 });
            }
        }
        // Fente noire encastrée avec biseau métallique
        rect_arrondi(
            img,
            rep,
            Zone::new(rail.x - 0.6, rail.y - 0.6, rail.l + 1.2, rail.h + 1.2),
            if clair { Couleur([255, 255, 255, 165]) } else { Couleur([90, 98, 114, 110]) },
            2.0,
        );
        rect_arrondi(img, rep, rail, Couleur([7, 9, 12, 255]), 1.5);
        // Fine LED de course depuis le 0 dB
        let (ry, rh) = if curseur_y < mid_y {
            (curseur_y, mid_y - curseur_y)
        } else {
            (mid_y, curseur_y - mid_y)
        };
        if rh > 0.6 && actif {
            let c_led = if est_preampli { theme.texte } else { theme.accent };
            rect(img, rep, Zone::new(cx - 0.9, ry, 1.8, rh), c_led.alpha(0.85));
        }

        // Capuchon de fader 3D concave usiné en aluminium (type console / ampli motorisé)
        let kw = (z.l * 0.74).clamp(10.0, 24.0);
        let kh = if z.l < 18.0 { 11.0 } else { 15.0 };
        let kz = Zone::new(cx - kw * 0.5, curseur_y - kh * 0.5, kw, kh);
        // Double ombre portée décalée vers le bas
        rect_arrondi(
            img,
            rep,
            Zone::new(kz.x + 1.0, kz.y + 2.6, kz.l, kz.h),
            Couleur([0, 0, 0, if clair { 75 } else { 155 }]),
            2.2,
        );
        rect_arrondi(
            img,
            rep,
            Zone::new(kz.x + 0.4, kz.y + 1.2, kz.l, kz.h),
            Couleur([0, 0, 0, if clair { 90 } else { 190 }]),
            2.0,
        );
        let c_cap_haut = if clair {
            Couleur([236, 240, 246, 255])
        } else {
            Couleur([118, 126, 140, 255])
        };
        let c_cap_creux = if clair {
            Couleur([174, 180, 190, 255])
        } else {
            Couleur([46, 51, 60, 255])
        };
        let c_cap_bas = if clair {
            Couleur([204, 210, 220, 255])
        } else {
            Couleur([78, 84, 96, 255])
        };
        let bord_cap = if survole {
            theme.accent
        } else if clair {
            Couleur([82, 88, 98, 255])
        } else {
            Couleur([16, 18, 24, 255])
        };
        cadre_arrondi(img, rep, kz, melanger(c_cap_haut, c_cap_bas, 0.5), bord_cap, 1.0, 2.0);
        // Pente concave supérieure (claire) + gorge centrale (sombre) + pente inférieure
        rect(
            img,
            rep,
            Zone::new(kz.x + 1.0, kz.y + 1.0, (kz.l - 2.0).max(0.0), (kh * 0.30).max(1.5)),
            c_cap_haut,
        );
        rect(
            img,
            rep,
            Zone::new(kz.x + 1.0, curseur_y - kh * 0.18, (kz.l - 2.0).max(0.0), (kh * 0.36).max(2.0)),
            c_cap_creux,
        );
        rect(
            img,
            rep,
            Zone::new(kz.x + 1.0, kz.bas() - kh * 0.30 - 1.0, (kz.l - 2.0).max(0.0), (kh * 0.28).max(1.5)),
            c_cap_bas,
        );
        // Ligne repère gravée lumineuse au centre exact du capuchon
        let c_rep = if survole || (actif && db.abs() >= 0.35) {
            theme.accent
        } else if clair {
            Couleur([25, 28, 34, 235])
        } else {
            Couleur([242, 245, 250, 240])
        };
        ligne(img, rep, kz.x + 1.8, curseur_y, kz.droite() - 1.8, curseur_y, c_rep, 1.6);
    } else {
        let fond_rail = if theme.mode == ModeTheme::Clair {
            theme.bord
        } else {
            theme.surface_ecran
        };
        rect(img, rep, rail, fond_rail);

        let c_rempl = if !actif {
            theme.texte_discret
        } else if est_preampli {
            theme.texte
        } else {
            theme.accent
        };

        // Remplissage depuis le 0 dB central vers la valeur courante
        let (ry, rh) = if curseur_y < mid_y {
            (curseur_y, mid_y - curseur_y)
        } else {
            (mid_y, curseur_y - mid_y)
        };
        if rh > 0.5 {
            let z_rempl = Zone::new(rail.x, ry, rail.l, rh);
            if actif && !est_preampli {
                lueur_rect(img, rep, theme, z_rempl, c_rempl, 0.45);
            }
            rect(img, rep, z_rempl, c_rempl);
        }

        // Curseur rectangulaire adapté à la densité de colonnes (5, 10 ou 20 bandes)
        let kw = (z.l * 0.72).clamp(8.0, 22.0);
        let kh = if z.l < 18.0 { 7.0 } else { 8.0 };
        let kz = Zone::new(cx - kw * 0.5, curseur_y - kh * 0.5, kw, kh);
        let c_curseur = if survole {
            theme.accent_vif
        } else if actif {
            theme.texte
        } else {
            theme.texte_discret
        };
        if survole && actif {
            lueur_rect(img, rep, theme, kz, theme.accent_vif, 0.7);
        }
        cadre(img, rep, kz, c_curseur, theme.fond, 1.0);
        if kw >= 10.0 {
            ligne(
                img,
                rep,
                kz.x + 2.0,
                curseur_y,
                kz.droite() - 2.0,
                curseur_y,
                theme.fond,
                1.0,
            );
        }
    }

    // Étiquette fréquence dessous (taille réduite et espacée en 20 bandes pour zéro chevauchement)
    if afficher_etiquette {
        let taille_lbl = if col_w < 26.0 {
            7.5
        } else if col_w < 32.0 {
            8.0
        } else {
            9.0
        };
        let w_lbl = if col_w < 26.0 {
            (col_w * 1.9).max(26.0)
        } else {
            z.l
        };
        let z_lbl = Zone::new(cx - w_lbl * 0.5, z.bas() + 3.0, w_lbl, 14.0);
        let c_lbl = if survole {
            theme.accent_vif
        } else if est_preampli {
            theme.accent
        } else {
            theme.texte_secondaire
        };
        texte_centre(
            toile,
            img,
            rep,
            etiquette,
            &theme.police_mono,
            taille_lbl,
            if est_preampli || survole { 700.0 } else { 500.0 },
            z_lbl,
            c_lbl,
            densite,
        );
    }

    // Valeur dB au-dessus du fader (toujours au survol, sinon uniquement si assez large)
    if afficher_valeur {
        let val = if survole && (db.fract().abs() > 0.05) {
            format!("{:+.1}", db)
        } else {
            format!("{:+.0}", db)
        };
        let z_val = Zone::new(cx - 18.0, z.y - 11.0, 36.0, 10.0);
        texte_centre(
            toile,
            img,
            rep,
            &val,
            &theme.police_mono,
            if col_w < 26.0 { 7.5 } else { 8.0 },
            600.0,
            z_val,
            if survole {
                theme.accent_vif
            } else {
                theme.texte_discret
            },
            densite,
        );
    }
}

/// Convertit une ordonnée `y` dans la piste d'un fader en gain dB (`-12.0..=12.0`).
pub fn db_depuis_y(piste: Zone, y: f32) -> f32 {
    let rail_y = piste.y + 4.0;
    let rail_h = (piste.h - 8.0).max(16.0);
    let norm = (1.0 - (y - rail_y) / rail_h).clamp(0.0, 1.0);
    let brut = norm * 24.0 - 12.0;
    // Aimantation douce près de 0 dB
    if brut.abs() < 0.45 {
        0.0
    } else {
        (brut * 2.0).round() * 0.5
    }
}

/// Gère un appui sur l'égaliseur ; retourne l'action éventuelle et le curseur saisi pour le glisser.
pub fn clic_egaliseur(
    geo: &GeometrieEq,
    eq: &ReglageEq,
    x: f32,
    y: f32,
) -> (ActionEq, Option<CurseurEqActif>) {
    if geo.bouton_actif.l > 0.0 && geo.bouton_actif.contient(x, y) {
        let mut n = eq.clone();
        n.actif = !n.actif;
        return (ActionEq::Modifie(n), None);
    }
    if geo.bouton_raz.l > 0.0 && geo.bouton_raz.contient(x, y) {
        let mut n = eq.clone();
        n.preampli_db = 0.0;
        n.raz_bandes();
        return (ActionEq::Modifie(n), None);
    }
    if geo.bouton_presets.l > 0.0 && geo.bouton_presets.contient(x, y) {
        return (ActionEq::BasculerMenuPresets, None);
    }
    for (zm, mode) in geo.boutons_mode_bandes {
        if zm.l > 0.0 && zm.contient(x, y) {
            if eq.mode_bandes == mode {
                return (ActionEq::Aucune, None);
            }
            let mut n = eq.clone();
            n.changer_mode_bandes(mode);
            return (ActionEq::Modifie(n), None);
        }
    }
    if geo.piste_preampli.l > 0.0 && geo.piste_preampli.contient(x, y) {
        let mut n = eq.clone();
        n.preampli_db = db_depuis_y(geo.piste_preampli, y);
        return (ActionEq::Modifie(n), Some(CurseurEqActif::Preampli));
    }
    for (i, zb) in geo.pistes_bandes.iter().enumerate() {
        if zb.l > 0.0 && zb.contient(x, y) {
            let mut n = eq.clone();
            let gains = n.gains_actifs_mut();
            if i < gains.len() {
                gains[i] = db_depuis_y(*zb, y);
                return (ActionEq::Modifie(n), Some(CurseurEqActif::Bande(i)));
            }
        }
    }
    (ActionEq::Aucune, None)
}

/// Met à jour le curseur tenu lors d'un glisser.
pub fn glisser_egaliseur(
    geo: &GeometrieEq,
    eq: &ReglageEq,
    actif: CurseurEqActif,
    y: f32,
) -> ReglageEq {
    let mut n = eq.clone();
    match actif {
        CurseurEqActif::Preampli => {
            n.preampli_db = db_depuis_y(geo.piste_preampli, y);
        }
        CurseurEqActif::Bande(i) => {
            if let Some(&zb) = geo.pistes_bandes.get(i) {
                let gains = n.gains_actifs_mut();
                if i < gains.len() {
                    gains[i] = db_depuis_y(zb, y);
                }
            }
        }
    }
    n
}

/// Ajuste un curseur d'égaliseur à la molette de la souris (`dy < 0.0` monte les dB).
pub fn molette_egaliseur(
    geo: &GeometrieEq,
    eq: &ReglageEq,
    x: f32,
    y: f32,
    dy: f32,
) -> Option<ReglageEq> {
    if dy == 0.0 {
        return None;
    }
    let pas = if dy < 0.0 { 1.0 } else { -1.0 };
    if geo.piste_preampli.l > 0.0 && geo.piste_preampli.contient(x, y) {
        let mut n = eq.clone();
        n.preampli_db = (n.preampli_db + pas).clamp(-12.0, 12.0);
        return Some(n);
    }
    for (i, zb) in geo.pistes_bandes.iter().enumerate() {
        if zb.l > 0.0 && zb.contient(x, y) {
            let mut n = eq.clone();
            let gains = n.gains_actifs_mut();
            if i < gains.len() {
                gains[i] = (gains[i] + pas).clamp(-12.0, 12.0);
                return Some(n);
            }
        }
    }
    None
}

/// Façade photoréaliste façon BRIK Equalizer Stage :
/// plaque d'aluminium brossé horizontal, fentes noires profondes, faders cubiques 3D à rainure
/// centrale et ombre portée (motorisés au changement de préréglage), gros knob cylindrique
/// aluminium à droite pour le préampli, LED Power à gauche et sérigraphie fine des fréquences.
#[allow(clippy::too_many_arguments)]
fn peindre_egaliseur_brik(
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
    sprites: &JeuSpritesHifi,
) -> GeometrieEq {
    let mut geo = GeometrieEq::default();
    if z.l < 150.0 || z.h < 90.0 {
        return geo;
    }

    let clair = theme.mode == ModeTheme::Clair;
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    // 1. Plaque aluminium brossé horizontal façon BRIK Equalizer Stage
    let teinte_fac = if sprites.a_jaquette {
        Couleur([255, 255, 255, 255])
    } else {
        theme.teinte_sprite_facade()
    };
    peindre_sprite_teinte(img, rep, sprites.facade_brik, z, teinte_fac);
    cadre(
        img,
        rep,
        z,
        Couleur::TRANSPARENT,
        if theme.full_theme_actif() {
            theme.bord_fort
        } else if clair {
            Couleur([142, 146, 152, 220])
        } else {
            Couleur([56, 60, 70, 220])
        },
        1.0,
    );

    let c_serig = if theme.full_theme_actif() {
        theme.texte
    } else if clair {
        Couleur([58, 44, 52, 235]) // Sérigraphie prune/anthracite subtile fidèle au BRIK Silver
    } else {
        Couleur([212, 218, 228, 230])
    };
    let c_serig_doux = if clair {
        Couleur([82, 76, 80, 200])
    } else {
        Couleur([156, 164, 178, 200])
    };

    let pad_x = 10.0;
    let pad_y = 6.0;
    let ri = Zone::new(z.x + pad_x, z.y + pad_y, (z.l - 2.0 * pad_x).max(120.0), (z.h - 2.0 * pad_y).max(70.0));

    // 2. Barre supérieure intégrée à la façade brossée (RAZ, PRESETS, 5B|10B|20B + signature Equalizer Stage)
    let h_outils = 19.0;
    let mut bx = ri.x;
    if afficher_bouton_actif {
        let z_act = Zone::new(bx, ri.y, 44.0, h_outils);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            z_act,
            if eq.actif { "ON" } else { "OFF" },
            eq.actif,
            sur(z_act),
            true,
            7.8,
            densite,
        );
        geo.bouton_actif = z_act;
        bx += 48.0;
    }

    let z_raz = Zone::new(bx, ri.y, 34.0, h_outils);
    bouton_texte(toile, img, rep, theme, z_raz, "RAZ", false, sur(z_raz), true, 7.6, densite);
    geo.bouton_raz = z_raz;
    bx += 38.0;

    let w_pre = (ri.l * 0.28).clamp(84.0, 146.0);
    let z_pre = Zone::new(bx, ri.y, w_pre, h_outils);
    let lbl_pre = format!("{} ▾", tronquer(nom_preset, 11));
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        z_pre,
        &lbl_pre,
        presets_ouvert,
        sur(z_pre),
        true,
        7.6,
        densite,
    );
    geo.bouton_presets = z_pre;
    bx += w_pre + 6.0;

    let modes = [
        (ModeBandesEq::Bandes5, "5B"),
        (ModeBandesEq::Bandes10, "10B"),
        (ModeBandesEq::Bandes20, "20B"),
    ];
    for (idx, (m, lbl)) in modes.into_iter().enumerate() {
        let zm = Zone::new(bx, ri.y, 26.0, h_outils);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zm,
            lbl,
            eq.mode_bandes == m,
            sur(zm),
            true,
            7.4,
            densite,
        );
        geo.boutons_mode_bandes[idx] = (zm, m);
        bx += 28.0;
    }

    if ri.droite() - bx > 86.0 {
        texte_droite(
            toile,
            img,
            rep,
            "Equalizer Stage",
            &theme.police_sans,
            9.2,
            600.0,
            Zone::new(bx + 4.0, ri.y + 2.0, ri.droite() - bx - 4.0, 15.0),
            2.0,
            c_serig,
            densite,
        );
    }

    // 3. Corps BRIK : [ LED Power à gauche ] [ Fentes noires + Faders cubiques 3D ] [ Gros knob alu PRÉ à droite ]
    // Hauteur des fentes plafonnée et centrée verticalement pour garder des proportions naturelles en fenêtre haute
    let y_corps_brut = ri.y + h_outils + 7.0;
    let h_corps_brut = (ri.bas() - y_corps_brut).max(46.0);
    let h_corps = h_corps_brut.min(185.0);
    let y_corps = y_corps_brut + (h_corps_brut - h_corps) * 0.5;
    let h_lbl_bas = if h_corps >= 76.0 { 22.0 } else { 14.0 };
    let h_fente = (h_corps - h_lbl_bas - 4.0).max(30.0);

    // Colonne gauche : LED Power encastrée (comme sur le BRIK)
    let w_led = if ri.l >= 340.0 { 30.0 } else { 0.0 };
    if w_led > 1.0 {
        let cx_l = ri.x + w_led * 0.44;
        let cy_l = y_corps + h_fente * 0.72;
        img.disque(
            Disque::plein([cx_l, cy_l], 4.8, Couleur([24, 26, 30, 240]), rep),
            Melange::Normal,
        );
        let c_led = if eq.actif {
            theme.accent
        } else {
            Couleur([58, 62, 70, 220])
        };
        img.disque(Disque::plein([cx_l, cy_l], 3.2, c_led, rep), Melange::Normal);
        if eq.actif {
            img.disque(
                Disque::plein([cx_l, cy_l], 7.5, theme.accent.alpha(0.24), rep),
                Melange::Normal,
            );
        }
        texte_centre(
            toile,
            img,
            rep,
            "Power",
            &theme.police_sans,
            6.8,
            500.0,
            Zone::new(ri.x - 4.0, cy_l + 8.0, w_led + 8.0, 11.0),
            c_serig_doux,
            densite,
        );
    }

    // Colonne droite : GROS KNOB CYLINDRIQUE EN ALUMINIUM MASSIF pour PRÉAMPLI (fidèle au BRIK)
    let w_knob_col = (ri.l * 0.145).clamp(48.0, 82.0);
    let x_knob_col = ri.droite() - w_knob_col;
    let diam_k = (w_knob_col * 0.88).min(h_fente * 0.82).clamp(36.0, 68.0);
    let cx_k = x_knob_col + w_knob_col * 0.52;
    let cy_k = y_corps + h_fente * 0.56;
    let z_knob = Zone::new(cx_k - diam_k * 0.5, cy_k - diam_k * 0.5, diam_k, diam_k);

    // Puits sombre sous le fût cylindrique + sprite PBR knob_brik_pre
    peindre_sprite_teinte(img, rep, sprites.knob_brik_pre, z_knob, theme.teinte_sprite_controle());
    let norm_pre = ((eq.preampli_db + 12.0) / 24.0).clamp(0.0, 1.0);
    let a_pre = (135.0 + norm_pre * 270.0).to_radians();
    let rk = diam_k * 0.28;
    let c_rep = if sur(z_knob) || eq.preampli_db.abs() > 0.25 {
        theme.accent
    } else if clair {
        Couleur([46, 50, 56, 235])
    } else {
        Couleur([232, 236, 244, 235])
    };
    ligne(
        img,
        rep,
        cx_k + a_pre.cos() * (rk * 0.32),
        cy_k + a_pre.sin() * (rk * 0.32),
        cx_k + a_pre.cos() * (rk * 0.92),
        cy_k + a_pre.sin() * (rk * 0.92),
        c_rep,
        2.0,
    );
    let lbl_pre_val = if sur(z_knob) || eq.preampli_db.abs() > 0.2 {
        format!("{:+.1}dB", eq.preampli_db)
    } else {
        "GAIN".to_string()
    };
    texte_centre(
        toile,
        img,
        rep,
        &lbl_pre_val,
        &theme.police_mono,
        7.2,
        600.0,
        Zone::new(x_knob_col, y_corps + h_fente + 3.0, w_knob_col, 12.0),
        if sur(z_knob) { theme.accent } else { c_serig_doux },
        densite,
    );
    // Zone interactive verticale pour glisser/molette sur le préampli
    geo.piste_preampli = Zone::new(x_knob_col, y_corps, w_knob_col, h_fente);

    // 4. Faders cubiques 3D BRIK dans leurs fentes noires profondes
    let x_faders = ri.x + w_led + 4.0;
    let w_faders = (x_knob_col - x_faders - 6.0).max(80.0);
    let gains = eq.gains_actifs();
    let nb = gains.len().max(1);
    let freqs = eq.mode_bandes.frequences();
    let pas_col = w_faders / nb as f32;
    let l_fente = (pas_col * 0.16).clamp(3.2, 6.2);
    let l_cap = (pas_col * 0.62).clamp(11.0, 24.0);
    let h_cap = (l_cap * 1.46).clamp(18.0, 34.0);
    let marge_cap = h_cap * 0.42;

    geo.pistes_bandes = Vec::with_capacity(nb);
    for (i, &g_db) in gains.iter().enumerate() {
        let cx = x_faders + (i as f32 + 0.5) * pas_col;
        let z_piste = Zone::new(
            cx - pas_col * 0.46,
            y_corps,
            pas_col * 0.92,
            h_fente,
        );
        geo.pistes_bandes.push(z_piste);

        // Longue fente noire profonde (caractéristique visuelle du BRIK)
        let z_fente = Zone::new(cx - l_fente * 0.5, y_corps + 2.0, l_fente, h_fente - 4.0);
        rect_arrondi(img, rep, z_fente, Couleur([8, 10, 12, 255]), 1.2);
        // Fin reflet clair sur le bord droit/bas de la fente usinée
        ligne(
            img,
            rep,
            z_fente.droite() + 0.6,
            z_fente.y + 1.0,
            z_fente.droite() + 0.6,
            z_fente.bas() - 1.0,
            if clair {
                Couleur([255, 255, 255, 165])
            } else {
                Couleur([130, 138, 152, 70])
            },
            0.9,
        );
        // Discret repère 0 dB gravé de part et d'autre de la fente
        let y_zero = y_corps + h_fente * 0.5;
        let c_tick = c_serig_doux.alpha(0.45);
        ligne(img, rep, cx - l_fente * 0.5 - 3.0, y_zero, cx - l_fente * 0.5 - 1.0, y_zero, c_tick, 1.0);
        ligne(img, rep, cx + l_fente * 0.5 + 1.0, y_zero, cx + l_fente * 0.5 + 3.0, y_zero, c_tick, 1.0);

        // Position verticale du capuchon cubique 3D (avec motorisation fluide déjà interpolée dans eq!)
        let norm = ((g_db + 12.0) / 24.0).clamp(0.0, 1.0);
        let y_centre_cap = y_corps + marge_cap + (1.0 - norm) * (h_fente - 2.0 * marge_cap).max(4.0);
        let z_cap = Zone::new(cx - l_cap * 0.5, y_centre_cap - h_cap * 0.5, l_cap, h_cap);
        peindre_sprite_teinte(img, rep, sprites.fader_brik, z_cap, theme.teinte_sprite_controle());
        // Fine lueur sur la rainure centrale si survolé ou non-nul
        if sur(z_piste) || (eq.actif && g_db.abs() > 0.35) {
            ligne(
                img,
                rep,
                z_cap.x + l_cap * 0.18,
                y_centre_cap,
                z_cap.droite() - l_cap * 0.18,
                y_centre_cap,
                if sur(z_piste) { theme.accent } else { theme.accent.alpha(0.70) },
                1.5,
            );
        }

        // Fréquences sérigraphiées en bas en quinconce léger (comme sur la vraie photo du BRIK !)
        if nb <= 10 || i % 2 == 0 {
            let f_hz = freqs[i];
            let lbl_f = if f_hz >= 1000.0 {
                let k = f_hz / 1000.0;
                if (k - k.round()).abs() < 0.05 {
                    format!("{}K", k.round() as u32)
                } else {
                    format!("{:.1}K", k)
                }
            } else {
                format!("{}Hz", f_hz.round() as u32)
            };
            let decal_y = if h_lbl_bas >= 20.0 && nb <= 10 && i % 2 == 1 { 7.5 } else { 0.0 };
            texte_centre(
                toile,
                img,
                rep,
                &lbl_f,
                &theme.police_sans,
                if nb <= 10 { 7.4 } else { 6.4 },
                500.0,
                Zone::new(cx - pas_col * 0.65, y_corps + h_fente + 2.0 + decal_y, pas_col * 1.30, 11.0),
                if sur(z_piste) { theme.accent } else { c_serig },
                densite,
            );
        }
    }

    geo
}
