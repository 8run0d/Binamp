//! Racks matériels studio pour l'Imagerie Stéréo et le Compresseur (style Pro Tools Dyn3 +
//! presets dont Vulf) : potentiomètres rotatifs crantés, courbe de transfert dynamique,
//! VU-mètre analogique de réduction de gain (GR) et goniomètre / corrélateur de phase stéréo.

use crate::dessin::{
    cadre, ligne, lueur_rect, onglet_minimal, rect, texte, texte_centre, Zone,
};
use crate::theme::{ModeTheme, StyleTheme, ThemeBinamp};
use binamp_audio::{courbe_compresseur, PresetCompresseur, ReglageEffets, TrameAnalyse};
use toile::{Couleur, Disque, Image, Melange, Toile};

/// Potentiomètre d'effet actuellement saisi au glisser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurseurEffetActif {
    SpatialLargeur,
    SpatialMonoBasses,
    SpatialEspace,
    CompSeuil,
    CompRatio,
    CompAttaque,
    CompRelachement,
    CompKnee,
    CompGain,
    CompMix,
}

/// Géométrie calculée lors de la peinture des racks Compresseur et Imagerie Stéréo.
#[derive(Clone, Debug)]
pub struct GeometrieEffets {
    pub comp_presets: [(Zone, PresetCompresseur); 6],
    pub curseurs: Vec<(Zone, CurseurEffetActif)>,
}

impl Default for GeometrieEffets {
    fn default() -> Self {
        Self {
            comp_presets: [
                (Zone::default(), PresetCompresseur::Neutre),
                (Zone::default(), PresetCompresseur::Vulf),
                (Zone::default(), PresetCompresseur::Voix),
                (Zone::default(), PresetCompresseur::Bus),
                (Zone::default(), PresetCompresseur::Punch),
                (Zone::default(), PresetCompresseur::Limiteur),
            ],
            curseurs: Vec::new(),
        }
    }
}

/* ——— Primitives matérielles studio : potentiomètre rotatif, VU-mètre, courbe Dyn3, goniomètre ——— */

/// Potentiomètre rotatif studio (arc gradué 270°, capuchon métallique usiné, repère net,
/// étiquette et valeur chiffrée). Glisser verticalement (haut = +, bas = -) ou molette.
#[allow(clippy::too_many_arguments)]
fn peindre_potentiometre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    nom: &str,
    valeur: &str,
    norm: f32,
    neutre: Option<f32>,
    couleur_arc: Couleur,
    actif: bool,
    survol: bool,
    densite: f32,
) {
    if z.l < 30.0 || z.h < 38.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let h_lbl = 11.0;
    let h_val = 11.0;
    let y_lbl = z.y;
    let y_val = z.bas() - h_val;
    let zone_cercle_h = (y_val - (y_lbl + h_lbl)).max(16.0);
    let rayon = ((z.l * 0.44).min(zone_cercle_h * 0.46)).clamp(10.0, 26.0);
    let cx = z.x + z.l * 0.5;
    let cy = y_lbl + h_lbl + zone_cercle_h * 0.5;

    // Étiquette supérieure
    texte_centre(
        toile,
        img,
        rep,
        nom,
        &theme.police_mono,
        if z.l >= 58.0 { 7.6 } else { 6.8 },
        700.0,
        Zone::new(z.x, y_lbl, z.l, h_lbl),
        if survol {
            theme.texte
        } else if actif {
            theme.texte_secondaire
        } else {
            theme.texte_discret
        },
        densite,
    );

    // Arc de course 270° (-225° .. +45° en repère écran Y vers le bas : 135° .. 405°)
    let a_min = 135.0_f32.to_radians();
    let a_span = 270.0_f32.to_radians();
    let n_norm = norm.clamp(0.0, 1.0);
    let r_arc = rayon + 3.2;

    let c_piste = if clair {
        Couleur([115, 118, 126, 150])
    } else {
        Couleur([56, 62, 72, 210])
    };
    let c_act = if actif {
        couleur_arc
    } else {
        theme.texte_discret.alpha(0.65)
    };

    let (t_lo, t_hi) = match neutre {
        Some(n0) => (n0.min(n_norm), n0.max(n_norm)),
        None => (0.0, n_norm),
    };

    const SEGS: usize = 24;
    for s in 0..SEGS {
        let f0 = s as f32 / SEGS as f32;
        let f1 = (s + 1) as f32 / SEGS as f32;
        let a0 = a_min + f0 * a_span;
        let a1 = a_min + f1 * a_span;
        let x0 = cx + r_arc * a0.cos();
        let y0 = cy + r_arc * a0.sin();
        let x1 = cx + r_arc * a1.cos();
        let y1 = cy + r_arc * a1.sin();
        let milieu = 0.5 * (f0 + f1);
        let allume = milieu >= t_lo && milieu <= t_hi && (t_hi - t_lo) > 0.008;
        ligne(
            img,
            rep,
            x0,
            y0,
            x1,
            y1,
            if allume { c_act } else { c_piste },
            if allume { 2.2 } else { 1.4 },
        );
    }

    // Repères fins autour du cadran (11 crans laser façon ampli hi-fi en thème Hi-Fi, 3 sinon)
    if theme.style == StyleTheme::Hifi {
        for k in 0..=10 {
            let f = k as f32 / 10.0;
            let a = a_min + f * a_span;
            let r0 = r_arc + 1.4;
            let r1 = r_arc + if k == 0 || k == 5 || k == 10 { 4.2 } else { 2.7 };
            ligne(
                img,
                rep,
                cx + r0 * a.cos(),
                cy + r0 * a.sin(),
                cx + r1 * a.cos(),
                cy + r1 * a.sin(),
                if k == 5 { couleur_arc.alpha(0.75) } else { theme.texte_discret.alpha(0.75) },
                if k == 0 || k == 5 || k == 10 { 1.1 } else { 0.8 },
            );
        }
    } else {
        for &f in &[0.0_f32, 0.5, 1.0] {
            let a = a_min + f * a_span;
            let r0 = r_arc + 1.5;
            let r1 = r_arc + 3.5;
            ligne(
                img,
                rep,
                cx + r0 * a.cos(),
                cy + r0 * a.sin(),
                cx + r1 * a.cos(),
                cy + r1 * a.sin(),
                theme.texte_discret.alpha(0.7),
                1.0,
            );
        }
    }

    // Corps du bouton rotatif usiné (vrai knob métallique tourné + moleté en thème Hi-Fi)
    let angle = a_min + n_norm * a_span;
    if theme.style == StyleTheme::Hifi {
        img.disque(
            Disque::plein([cx + 1.6, cy + 3.0], rayon + 1.4, Couleur([0, 0, 0, if clair { 52 } else { 135 }]), rep),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([cx + 0.7, cy + 1.6], rayon + 0.8, Couleur([0, 0, 0, if clair { 75 } else { 175 }]), rep),
            Melange::Normal,
        );
        let c_flanc = if clair { Couleur([126, 132, 144, 255]) } else { Couleur([34, 38, 46, 255]) };
        let c_chanfrein = if survol {
            couleur_arc
        } else if clair {
            Couleur([242, 246, 252, 255])
        } else {
            Couleur([132, 140, 156, 255])
        };
        let c_face_haut = if clair { Couleur([226, 231, 238, 255]) } else { Couleur([74, 80, 92, 255]) };
        let c_face_bas = if clair { Couleur([178, 185, 196, 255]) } else { Couleur([38, 42, 50, 255]) };
        img.disque(Disque::plein([cx, cy], rayon, c_flanc, rep), Melange::Normal);
        for k in 0..20 {
            let a_m = angle + (k as f32) * (std::f32::consts::TAU / 20.0);
            let c_m = if k % 2 == 0 {
                Couleur([255, 255, 255, if clair { 90 } else { 42 }])
            } else {
                Couleur([0, 0, 0, if clair { 48 } else { 115 }])
            };
            ligne(
                img,
                rep,
                cx + (rayon - 2.4).max(3.0) * a_m.cos(),
                cy + (rayon - 2.4).max(3.0) * a_m.sin(),
                cx + (rayon - 0.3) * a_m.cos(),
                cy + (rayon - 0.3) * a_m.sin(),
                c_m,
                1.0,
            );
        }
        let r_face = (rayon - 2.0).max(4.0);
        img.disque(
            Disque::plein([cx, cy], r_face, c_face_haut, rep)
                .degrade(c_face_haut, c_face_bas, [-0.35, -0.35], 1.15)
                .lisere(c_chanfrein, 1.0, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([cx, cy], r_face * 0.64, Couleur::TRANSPARENT, rep)
                .lisere(Couleur([255, 255, 255, if clair { 80 } else { 32 }]), 0.65, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        let r_deb = rayon * 0.24;
        let r_fin = (r_face - 1.2).max(r_deb + 2.0);
        let c_trait = if actif || survol {
            couleur_arc
        } else if clair {
            Couleur([34, 38, 46, 240])
        } else {
            Couleur([210, 216, 228, 230])
        };
        ligne(
            img,
            rep,
            cx + r_deb * angle.cos(),
            cy + r_deb * angle.sin(),
            cx + r_fin * angle.cos(),
            cy + r_fin * angle.sin(),
            Couleur([0, 0, 0, 145]),
            2.6,
        );
        ligne(
            img,
            rep,
            cx + r_deb * angle.cos(),
            cy + r_deb * angle.sin(),
            cx + r_fin * angle.cos(),
            cy + r_fin * angle.sin(),
            c_trait,
            1.7,
        );
    } else {
        let c_ombre = Couleur([0, 0, 0, if clair { 55 } else { 145 }]);
        let c_bague = if survol {
            couleur_arc
        } else if clair {
            Couleur([142, 148, 158, 255])
        } else {
            Couleur([78, 86, 98, 255])
        };
        let c_corps = if clair {
            Couleur([54, 58, 66, 255])
        } else {
            Couleur([24, 28, 34, 255])
        };
        let c_centre = if clair {
            Couleur([68, 72, 82, 255])
        } else {
            Couleur([34, 39, 47, 255])
        };

        img.disque(Disque::plein([cx, cy + 1.8], rayon + 0.8, c_ombre, rep), Melange::Normal);
        img.disque(Disque::plein([cx, cy], rayon, c_bague, rep), Melange::Normal);
        img.disque(Disque::plein([cx, cy], (rayon - 1.4).max(4.0), c_corps, rep), Melange::Normal);
        img.disque(Disque::plein([cx, cy - 0.5], (rayon * 0.72).max(3.0), c_centre, rep), Melange::Normal);

        let r_deb = rayon * 0.22;
        let r_fin = (rayon - 2.2).max(r_deb + 2.0);
        let c_trait = if actif || survol {
            Couleur([252, 252, 255, 255])
        } else {
            Couleur([175, 180, 190, 220])
        };
        ligne(
            img,
            rep,
            cx + r_deb * angle.cos(),
            cy + r_deb * angle.sin(),
            cx + r_fin * angle.cos(),
            cy + r_fin * angle.sin(),
            c_trait,
            2.0,
        );
    }

    // Valeur chiffrée inférieure
    texte_centre(
        toile,
        img,
        rep,
        valeur,
        &theme.police_mono,
        if z.l >= 58.0 { 7.8 } else { 7.0 },
        600.0,
        Zone::new(z.x, y_val, z.l, h_val),
        if survol {
            theme.texte
        } else if actif {
            couleur_arc
        } else {
            theme.texte_discret
        },
        densite,
    );
}

/* ——— Rack 1 : Compresseur Studio (Pro Tools Dyn3 + presets dont Vulf) ——— */

/// Peint le corps interne du rack Compresseur : bandeau presets, graphe courbe de transfert Dyn3,
/// VU-mètre analogique GR et 7 potentiomètres rotatifs (Seuil, Ratio, Attaque, Relâch., Knee, Gain, Mix).
#[allow(clippy::too_many_arguments)]
pub fn peindre_corps_compresseur(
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
) {
    if z.l < 120.0 || z.h < 64.0 {
        return;
    }

    let comp = &effets.compresseur;
    let actif = comp.actif;
    let c_acier = if theme.mode == ModeTheme::Clair {
        Couleur([42, 108, 178, 255])
    } else {
        Couleur([92, 176, 255, 255])
    };
    let c_ambre = if theme.mode == ModeTheme::Clair {
        Couleur([164, 108, 0, 255])
    } else {
        Couleur([245, 188, 56, 255])
    };
    let c_accent_comp = if comp.preset == Some(PresetCompresseur::Vulf) {
        c_ambre
    } else {
        c_acier
    };

    // 1. Bandeau de 6 presets studio (NEUTRE, VULF, VOIX, BUS, PUNCH, LIMITEUR)
    let h_pre = 18.0;
    let gap_p = 3.0;
    let nb_p = PresetCompresseur::TOUS.len();
    let bw_p = ((z.l - (nb_p as f32 - 1.0) * gap_p) / nb_p as f32).max(24.0);
    for (i, preset) in PresetCompresseur::TOUS.into_iter().enumerate() {
        let zp = Zone::new(z.x + i as f32 * (bw_p + gap_p), z.y, bw_p, h_pre);
        geo.comp_presets[i] = (zp, preset);
        let sel = comp.preset == Some(preset);
        let surv = survol.is_some_and(|[x, y]| zp.contient(x, y));
        let lbl = if bw_p < 46.0 {
            match preset {
                PresetCompresseur::Neutre => "NEUT.",
                PresetCompresseur::Limiteur => "LIM.",
                autre => autre.etiquette(),
            }
        } else {
            preset.etiquette()
        };
        onglet_minimal(
            toile,
            img,
            rep,
            theme,
            zp,
            lbl,
            sel,
            surv,
            densite,
        );
    }

    let y_corps = z.y + h_pre + 5.0;
    let h_corps = (z.bas() - y_corps).max(40.0);
    let gap = 7.0;

    // 2. Courbe de transfert Dyn3 + VU-mètre GR analogique :
    //    - en mode portrait étroit (l < 350 et h >= 170) : au-dessus des potards
    //    - en mode paysage (l >= 270) : à gauche des potards
    let mode_portrait = z.l < 350.0 && h_corps >= 170.0;
    let afficher_visu = mode_portrait || z.l >= 270.0;
    let (z_visu, z_potards) = if mode_portrait {
        let h_v = (h_corps * 0.36).clamp(58.0, 96.0).round();
        (
            Some(Zone::new(z.x, y_corps, z.l, h_v)),
            Zone::new(z.x, y_corps + h_v + gap, z.l, (h_corps - h_v - gap).max(70.0)),
        )
    } else if afficher_visu {
        let w_visu = (z.l * 0.34).clamp(108.0, 210.0).round();
        (
            Some(Zone::new(z.x, y_corps, w_visu, h_corps)),
            Zone::new(z.x + w_visu + gap, y_corps, (z.l - w_visu - gap).max(90.0), h_corps),
        )
    } else {
        (None, Zone::new(z.x, y_corps, z.l, h_corps))
    };

    if let Some(zv) = z_visu {
        if mode_portrait && zv.l >= 200.0 {
            let w_vu = ((zv.l - 5.0) * 0.52).round();
            let w_cb = (zv.l - 5.0 - w_vu).max(60.0);
            peindre_vu_metre_gr(
                toile,
                img,
                rep,
                theme,
                Zone::new(zv.x, zv.y, w_vu, zv.h),
                reduction_gain_db,
                actif,
                densite,
            );
            peindre_courbe_dyn3(
                toile,
                img,
                rep,
                theme,
                Zone::new(zv.x + w_vu + 5.0, zv.y, w_cb, zv.h),
                comp,
                c_accent_comp,
                actif,
                densite,
            );
        } else if zv.h >= 112.0 {
            let h_vu = (zv.h * 0.42).clamp(44.0, 74.0).round();
            let h_courbe = (zv.h - h_vu - 5.0).max(48.0);
            peindre_vu_metre_gr(
                toile,
                img,
                rep,
                theme,
                Zone::new(zv.x, zv.y, zv.l, h_vu),
                reduction_gain_db,
                actif,
                densite,
            );
            peindre_courbe_dyn3(
                toile,
                img,
                rep,
                theme,
                Zone::new(zv.x, zv.y + h_vu + 5.0, zv.l, h_courbe),
                comp,
                c_accent_comp,
                actif,
                densite,
            );
        } else {
            peindre_vu_metre_gr(toile, img, rep, theme, zv, reduction_gain_db, actif, densite);
        }
    }

    // 3. Partie droite : 7 potentiomètres rotatifs classiques Pro Tools Dyn3 (2 rangées : 4 + 3)
    let ratio_txt = if comp.ratio >= 19.5 {
        "∞:1".to_string()
    } else if comp.ratio >= 10.0 {
        format!("{:.0}:1", comp.ratio)
    } else {
        format!("{:.1}:1", comp.ratio)
    };
    let att_txt = if comp.attaque_ms < 10.0 {
        format!("{:.1}ms", comp.attaque_ms)
    } else {
        format!("{:.0}ms", comp.attaque_ms)
    };
    let rel_txt = format!("{:.0}ms", comp.relachement_ms);

    let potards: [(&str, String, f32, Option<f32>, CurseurEffetActif); 7] = [
        (
            "SEUIL",
            format!("{:.0} dB", comp.seuil_db),
            ((comp.seuil_db + 48.0) / 48.0).clamp(0.0, 1.0),
            None,
            CurseurEffetActif::CompSeuil,
        ),
        (
            "RATIO",
            ratio_txt,
            norm_ratio(comp.ratio),
            None,
            CurseurEffetActif::CompRatio,
        ),
        (
            "ATTAQUE",
            att_txt,
            norm_log(comp.attaque_ms, 0.1, 100.0),
            None,
            CurseurEffetActif::CompAttaque,
        ),
        (
            "RELÂCH.",
            rel_txt,
            norm_log(comp.relachement_ms, 10.0, 1000.0),
            None,
            CurseurEffetActif::CompRelachement,
        ),
        (
            "KNEE",
            format!("{:.0} dB", comp.knee_db),
            (comp.knee_db / 24.0).clamp(0.0, 1.0),
            None,
            CurseurEffetActif::CompKnee,
        ),
        (
            "GAIN",
            format!("{:+.1} dB", comp.gain_db),
            ((comp.gain_db + 12.0) / 36.0).clamp(0.0, 1.0),
            Some(12.0 / 36.0),
            CurseurEffetActif::CompGain,
        ),
        (
            "MIX",
            format!("{:.0}%", comp.mix * 100.0),
            comp.mix.clamp(0.0, 1.0),
            None,
            CurseurEffetActif::CompMix,
        ),
    ];

    let gap_k = 4.0;
    if z_potards.h >= 92.0 {
        // 2 rangées : 4 potards en haut, 3 potards centrés en bas
        let h_row = ((z_potards.h - gap_k) * 0.5).floor();
        let w_col4 = ((z_potards.l - 3.0 * gap_k) / 4.0).max(28.0);
        for (i, (nom, val, norm, neutre, id)) in potards.into_iter().enumerate() {
            let (col, row, w_c, x_off) = if i < 4 {
                (i, 0, w_col4, z_potards.x)
            } else {
                let w_tot3 = 3.0 * w_col4 + 2.0 * gap_k;
                let x0 = z_potards.x + (z_potards.l - w_tot3) * 0.5;
                (i - 4, 1, w_col4, x0)
            };
            let zk = Zone::new(
                x_off + col as f32 * (w_c + gap_k),
                z_potards.y + row as f32 * (h_row + gap_k),
                w_c,
                h_row,
            );
            let surv = survol.is_some_and(|[x, y]| zk.contient(x, y));
            peindre_potentiometre(
                toile,
                img,
                rep,
                theme,
                zk,
                nom,
                &val,
                norm,
                neutre,
                c_accent_comp,
                actif,
                surv,
                densite,
            );
            geo.curseurs.push((zk, id));
        }
    } else {
        // 1 rangée compacte de 7 potards
        let w_c = ((z_potards.l - 6.0 * gap_k) / 7.0).max(26.0);
        for (i, (nom, val, norm, neutre, id)) in potards.into_iter().enumerate() {
            let zk = Zone::new(z_potards.x + i as f32 * (w_c + gap_k), z_potards.y, w_c, z_potards.h);
            let surv = survol.is_some_and(|[x, y]| zk.contient(x, y));
            peindre_potentiometre(
                toile,
                img,
                rep,
                theme,
                zk,
                nom,
                &val,
                norm,
                neutre,
                c_accent_comp,
                actif,
                surv,
                densite,
            );
            geo.curseurs.push((zk, id));
        }
    }
}

/// VU-mètre analogique rétroéclairé de réduction de gain (GR) avec aiguille mobile façon 1176 / SSL.
#[allow(clippy::too_many_arguments)]
fn peindre_vu_metre_gr(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    reduction_gain_db: f32,
    actif: bool,
    densite: f32,
) {
    // Cadran ambre chaud rétroéclairé façon vrai VU-mètre analogique
    let fond_vu = if actif {
        Couleur([38, 30, 18, 255])
    } else {
        Couleur([18, 20, 24, 255])
    };
    let bord_vu = Couleur([74, 68, 56, 255]);
    cadre(img, rep, z, fond_vu, bord_vu, 1.0);
    let ri = z.retrait(4.0);
    if ri.l < 40.0 || ri.h < 22.0 {
        return;
    }

    let c_grad = if actif {
        Couleur([242, 208, 132, 220])
    } else {
        Couleur([120, 124, 132, 160])
    };
    let c_rouge = Couleur([238, 72, 62, 255]);

    // Pivot bas centré + arc gradué (-20 dB à gauche → 0 dB à droite)
    let cx = ri.x + ri.l * 0.5;
    let pivot_y = ri.bas() + ri.h * 0.42;
    let r_arc = (ri.h * 1.15).min(ri.l * 0.62);
    let a_gauche = -126.0_f32.to_radians();
    let a_droite = -54.0_f32.to_radians();

    for s in 0..16 {
        let f0 = s as f32 / 16.0;
        let f1 = (s + 1) as f32 / 16.0;
        let a0 = a_gauche + f0 * (a_droite - a_gauche);
        let a1 = a_gauche + f1 * (a_droite - a_gauche);
        let c = if f0 < 0.35 { c_rouge } else { c_grad };
        ligne(
            img,
            rep,
            cx + r_arc * a0.cos(),
            pivot_y + r_arc * a0.sin(),
            cx + r_arc * a1.cos(),
            pivot_y + r_arc * a1.sin(),
            c,
            1.3,
        );
    }

    // Graduations chiffrées (-20, -10, -5, 0)
    for &(db, frac) in &[("-20", 0.0_f32), ("-10", 0.5), ("-5", 0.75), ("0", 1.0)] {
        let a = a_gauche + frac * (a_droite - a_gauche);
        let x0 = cx + (r_arc - 3.0) * a.cos();
        let y0 = pivot_y + (r_arc - 3.0) * a.sin();
        let x1 = cx + (r_arc + 2.5) * a.cos();
        let y1 = pivot_y + (r_arc + 2.5) * a.sin();
        ligne(img, rep, x0, y0, x1, y1, c_grad, 1.0);
        if ri.l >= 96.0 && ri.h >= 38.0 {
            let tx = cx + (r_arc - 10.0) * a.cos() - 9.0;
            let ty = pivot_y + (r_arc - 10.0) * a.sin() - 3.0;
            texte(
                toile,
                img,
                rep,
                db,
                &theme.police_mono,
                6.5,
                600.0,
                tx,
                ty,
                c_grad,
                densite,
            );
        }
    }

    // Aiguille mobile (0 dB à droite → -20 dB à gauche)
    let gr = if actif { (-reduction_gain_db).clamp(0.0, 20.0) } else { 0.0 };
    let frac_aig = 1.0 - (gr / 20.0);
    let ang = a_gauche + frac_aig * (a_droite - a_gauche);
    let r_tip = r_arc + 1.5;
    let r_base = (r_arc - ri.h * 0.85).max(4.0);
    ligne(
        img,
        rep,
        cx + r_base * ang.cos(),
        pivot_y + r_base * ang.sin(),
        cx + r_tip * ang.cos(),
        pivot_y + r_tip * ang.sin(),
        if actif { c_rouge } else { c_grad },
        1.8,
    );

    // Libellé discret GR en bas gauche + valeur dB en bas droite
    texte(
        toile,
        img,
        rep,
        "VU · GR",
        &theme.police_mono,
        7.0,
        700.0,
        ri.x + 2.0,
        ri.bas() - 10.0,
        c_grad,
        densite,
    );
    let val_gr = if gr >= 0.1 {
        format!("-{gr:.1} dB")
    } else {
        "0.0 dB".to_string()
    };
    texte(
        toile,
        img,
        rep,
        &val_gr,
        &theme.police_mono,
        7.5,
        700.0,
        (ri.droite() - 40.0).max(ri.x + 42.0),
        ri.bas() - 10.0,
        if gr > 3.0 { c_rouge } else { c_grad },
        densite,
    );
}

/// Graphe de courbe de transfert entrée/sortie (-48 dB .. 0 dB) façon Pro Tools Dyn3.
#[allow(clippy::too_many_arguments)]
fn peindre_courbe_dyn3(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    comp: &binamp_audio::ReglageCompresseur,
    couleur: Couleur,
    actif: bool,
    densite: f32,
) {
    let fond = Couleur([10, 14, 20, 255]);
    let bord = Couleur([44, 54, 68, 255]);
    cadre(img, rep, z, fond, bord, 1.0);
    let ri = z.retrait(5.0);
    if ri.l < 32.0 || ri.h < 28.0 {
        return;
    }

    // Grille 4×4 (-48, -36, -24, -12, 0 dB)
    let c_grille = Couleur([30, 38, 50, 255]);
    for i in 1..4 {
        let f = i as f32 / 4.0;
        let gx = ri.x + ri.l * f;
        let gy = ri.y + ri.h * f;
        ligne(img, rep, gx, ri.y, gx, ri.bas(), c_grille, 1.0);
        ligne(img, rep, ri.x, gy, ri.droite(), gy, c_grille, 1.0);
    }

    // Diagonale de référence 1:1
    ligne(
        img,
        rep,
        ri.x,
        ri.bas(),
        ri.droite(),
        ri.y,
        Couleur([62, 74, 92, 180]),
        1.0,
    );

    // Repère vertical du seuil
    let f_seuil = ((comp.seuil_db + 48.0) / 48.0).clamp(0.0, 1.0);
    let x_seuil = ri.x + ri.l * f_seuil;
    ligne(
        img,
        rep,
        x_seuil,
        ri.y,
        x_seuil,
        ri.bas(),
        couleur.alpha(0.35),
        1.0,
    );

    // Courbe réelle de transfert entrée → sortie
    let c_courbe = if actif { couleur } else { theme.texte_discret };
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
            ligne(img, rep, lx, ly, px, py, c_courbe, 1.8);
        }
        prev = Some((px, py));
    }

    // Point sur le seuil
    let out_seuil = courbe_compresseur(comp, comp.seuil_db).clamp(-48.0, 0.0);
    let y_seuil = ri.bas() - ri.h * ((out_seuil + 48.0) / 48.0).clamp(0.0, 1.0);
    img.disque(Disque::plein([x_seuil, y_seuil], 2.8, c_courbe, rep), Melange::Normal);

    texte(
        toile,
        img,
        rep,
        "DYN",
        &theme.police_mono,
        6.8,
        700.0,
        ri.x + 2.0,
        ri.y + 1.0,
        Couleur([130, 146, 168, 220]),
        densite,
    );
}

/* ——— Rack 2 : Imagerie Stéréo unifiée (Goniomètre + Corrélateur + 3 potards) ——— */

/// Peint le corps interne du rack Imagerie Stéréo : goniomètre temps réel, corrélateur de phase
/// `-1 · 0 · +1` et 3 potentiomètres rotatifs unifiés (`LARGEUR`, `MONO GRAVES`, `ESPACE`).
#[allow(clippy::too_many_arguments)]
pub fn peindre_corps_spatial(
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
) {
    if z.l < 110.0 || z.h < 54.0 {
        return;
    }

    let sp = &effets.spatial;
    let actif = sp.actif;
    let c_bronze = if theme.mode == ModeTheme::Clair {
        Couleur([178, 108, 24, 255])
    } else {
        Couleur([242, 166, 62, 255])
    };
    let gap = 8.0;

    // Goniomètre + corrélateur : au-dessus si portrait étroit, à gauche si paysage
    let (z_gonio, z_potards) = if z.l < 300.0 && z.h >= 165.0 {
        let h_g = (z.h * 0.46).clamp(72.0, 140.0).round();
        (
            Some(Zone::new(z.x, z.y, z.l, h_g)),
            Zone::new(z.x, z.y + h_g + gap, z.l, (z.h - h_g - gap).max(60.0)),
        )
    } else if z.l >= 240.0 {
        let w_g = (z.l * 0.38).clamp(96.0, 185.0).round();
        (
            Some(Zone::new(z.x, z.y, w_g, z.h)),
            Zone::new(z.x + w_g + gap, z.y, (z.l - w_g - gap).max(90.0), z.h),
        )
    } else {
        (None, z)
    };

    if let Some(zg) = z_gonio {
        peindre_goniometre(toile, img, rep, theme, zg, trame, c_bronze, actif, densite);
    }

    // 3 gros potentiomètres rotatifs unifiés : LARGEUR, MONO GRAVES, ESPACE
    let mono_txt = if sp.mono_basses_hz < 1.0 {
        "OFF".to_string()
    } else {
        format!("{:.0} Hz", sp.mono_basses_hz)
    };
    let potards: [(&str, String, f32, Option<f32>, CurseurEffetActif); 3] = [
        (
            "LARGEUR",
            format!("{:.0}%", sp.largeur * 100.0),
            (sp.largeur / 2.0).clamp(0.0, 1.0),
            Some(0.5),
            CurseurEffetActif::SpatialLargeur,
        ),
        (
            "MONO GRAVES",
            mono_txt,
            (sp.mono_basses_hz / 250.0).clamp(0.0, 1.0),
            None,
            CurseurEffetActif::SpatialMonoBasses,
        ),
        (
            "ESPACE",
            format!("{:.0}%", sp.espace * 100.0),
            sp.espace.clamp(0.0, 1.0),
            None,
            CurseurEffetActif::SpatialEspace,
        ),
    ];

    let gap_k = 6.0;
    let w_k = ((z_potards.l - 2.0 * gap_k) / 3.0).max(34.0);
    let h_k = z_potards.h.min(110.0);
    let y_k = z_potards.y + (z_potards.h - h_k) * 0.5;
    for (i, (nom, val, norm, neutre, id)) in potards.into_iter().enumerate() {
        let zk = Zone::new(z_potards.x + i as f32 * (w_k + gap_k), y_k, w_k, h_k);
        let surv = survol.is_some_and(|[x, y]| zk.contient(x, y));
        peindre_potentiometre(
            toile,
            img,
            rep,
            theme,
            zk,
            nom,
            &val,
            norm,
            neutre,
            c_bronze,
            actif,
            surv,
            densite,
        );
        geo.curseurs.push((zk, id));
    }
}

/// Goniomètre stéréo (vecteurscope Lissajous M/S) + barre de corrélation de phase `-1 · 0 · +1`.
#[allow(clippy::too_many_arguments)]
fn peindre_goniometre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: Option<&TrameAnalyse>,
    couleur: Couleur,
    actif: bool,
    densite: f32,
) {
    let h_corr = 15.0;
    let z_scope = Zone::new(z.x, z.y, z.l, (z.h - h_corr - 4.0).max(32.0));
    let z_corr = Zone::new(z.x, z_scope.bas() + 4.0, z.l, h_corr);

    // 1. Cadran vecteurscope sombre
    let fond = Couleur([10, 12, 14, 255]);
    let bord = Couleur([56, 48, 38, 255]);
    cadre(img, rep, z_scope, fond, bord, 1.0);
    let ri = z_scope.retrait(5.0);
    if ri.l > 24.0 && ri.h > 24.0 {
        let cx = ri.x + ri.l * 0.5;
        let cy = ri.y + ri.h * 0.5;
        let r = (ri.l.min(ri.h) * 0.46).max(10.0);

        // Axes Mid (vertical), Side (horizontal) et diagonales G / D
        let c_axe = Couleur([42, 46, 52, 220]);
        ligne(img, rep, cx, cy - r, cx, cy + r, c_axe, 1.0);
        ligne(img, rep, cx - r, cy, cx + r, cy, c_axe, 1.0);
        let d45 = r * std::f32::consts::FRAC_1_SQRT_2;
        ligne(img, rep, cx - d45, cy - d45, cx + d45, cy + d45, c_axe.alpha(0.65), 1.0);
        ligne(img, rep, cx + d45, cy - d45, cx - d45, cy + d45, c_axe.alpha(0.65), 1.0);

        // Repères G / M / D
        texte(toile, img, rep, "G", &theme.police_mono, 6.8, 600.0, ri.x + 1.0, ri.y, c_axe, densite);
        texte(toile, img, rep, "D", &theme.police_mono, 6.8, 600.0, ri.droite() - 7.0, ri.y, c_axe, densite);

        // Nuage Lissajous en temps réel depuis oscillo_g / oscillo_d
        if let Some(t) = trame {
            let c_trace = if actif {
                couleur
            } else {
                Couleur([148, 156, 168, 180])
            };
            let pas = 4;
            let mut prev: Option<(f32, f32)> = None;
            for i in (0..t.oscillo_g.len().min(t.oscillo_d.len())).step_by(pas) {
                let g = t.oscillo_g[i];
                let d = t.oscillo_d[i];
                // Rotation 45° : vertical = Mid (L+R), horizontal = Side (R-L)
                let mid = (g + d) * 0.5;
                let side = (d - g) * 0.5;
                let px = cx + (side * r * 1.15).clamp(-r, r);
                let py = cy - (mid * r * 1.15).clamp(-r, r);
                if let Some((lx, ly)) = prev {
                    ligne(img, rep, lx, ly, px, py, c_trace.alpha(0.75), 1.2);
                }
                prev = Some((px, py));
            }
        }
    }

    // 2. Corrélateur de phase (-1 · 0 · +1)
    cadre(img, rep, z_corr, fond, bord, 1.0);
    let rc = z_corr.retrait(2.0);
    if rc.l > 30.0 && rc.h > 6.0 {
        let cx = rc.x + rc.l * 0.5;
        ligne(img, rep, cx, rc.y, cx, rc.bas(), Couleur([70, 74, 82, 200]), 1.0);
        let corr = trame.map(|t| t.correlation_stereo).unwrap_or(1.0).clamp(-1.0, 1.0);
        let c_phase = if corr < -0.1 {
            Couleur([238, 72, 62, 255])
        } else if actif {
            couleur
        } else {
            Couleur([92, 196, 134, 210])
        };
        let px = cx + corr * (rc.l * 0.5 - 3.0);
        let x0 = cx.min(px);
        let w_bar = (px - cx).abs().max(2.0);
        let zb = Zone::new(x0, rc.y + 1.5, w_bar, (rc.h - 3.0).max(2.0));
        if actif {
            lueur_rect(img, rep, theme, zb, c_phase, 0.5);
        }
        rect(img, rep, zb, c_phase);

        texte(toile, img, rep, "-1", &theme.police_mono, 6.5, 600.0, rc.x + 2.0, rc.y + 1.0, Couleur([155, 160, 170, 200]), densite);
        texte(toile, img, rep, "+1", &theme.police_mono, 6.5, 600.0, rc.droite() - 13.0, rc.y + 1.0, Couleur([155, 160, 170, 200]), densite);
    }
}

/* ——— Conversions normalisées & interactions souris/molette ——— */

fn norm_ratio(ratio: f32) -> f32 {
    ((ratio.clamp(1.0, 20.0).ln()) / 20.0_f32.ln()).clamp(0.0, 1.0)
}

fn denorm_ratio(t: f32) -> f32 {
    (t.clamp(0.0, 1.0) * 20.0_f32.ln()).exp().clamp(1.0, 20.0)
}

fn norm_log(val: f32, min: f32, max: f32) -> f32 {
    let v = val.clamp(min, max);
    ((v / min).ln() / (max / min).ln()).clamp(0.0, 1.0)
}

fn denorm_log(t: f32, min: f32, max: f32) -> f32 {
    min * (max / min).powf(t.clamp(0.0, 1.0))
}

/// Lit la valeur normalisée (`0..1`) courante d'un potentiomètre d'effet.
pub fn valeur_norm_effet(effets: &ReglageEffets, c: CurseurEffetActif) -> f32 {
    match c {
        CurseurEffetActif::SpatialLargeur => (effets.spatial.largeur / 2.0).clamp(0.0, 1.0),
        CurseurEffetActif::SpatialMonoBasses => (effets.spatial.mono_basses_hz / 250.0).clamp(0.0, 1.0),
        CurseurEffetActif::SpatialEspace => effets.spatial.espace.clamp(0.0, 1.0),
        CurseurEffetActif::CompSeuil => ((effets.compresseur.seuil_db + 48.0) / 48.0).clamp(0.0, 1.0),
        CurseurEffetActif::CompRatio => norm_ratio(effets.compresseur.ratio),
        CurseurEffetActif::CompAttaque => norm_log(effets.compresseur.attaque_ms, 0.1, 100.0),
        CurseurEffetActif::CompRelachement => norm_log(effets.compresseur.relachement_ms, 10.0, 1000.0),
        CurseurEffetActif::CompKnee => (effets.compresseur.knee_db / 24.0).clamp(0.0, 1.0),
        CurseurEffetActif::CompGain => ((effets.compresseur.gain_db + 12.0) / 36.0).clamp(0.0, 1.0),
        CurseurEffetActif::CompMix => effets.compresseur.mix.clamp(0.0, 1.0),
    }
}

fn appliquer_norm_effet(effets: &mut ReglageEffets, c: CurseurEffetActif, t: f32) {
    let t = t.clamp(0.0, 1.0);
    match c {
        CurseurEffetActif::SpatialLargeur => {
            effets.spatial.actif = true;
            let mut v = t * 2.0;
            if (v - 1.0).abs() < 0.04 {
                v = 1.0;
            }
            effets.spatial.largeur = v;
        }
        CurseurEffetActif::SpatialMonoBasses => {
            effets.spatial.actif = true;
            let v = t * 250.0;
            effets.spatial.mono_basses_hz = if v < 15.0 { 0.0 } else { v.round() };
        }
        CurseurEffetActif::SpatialEspace => {
            effets.spatial.actif = true;
            effets.spatial.espace = t;
        }
        CurseurEffetActif::CompSeuil => {
            effets.compresseur.actif = true;
            effets.compresseur.preset = None;
            effets.compresseur.seuil_db = (-48.0 + t * 48.0).round();
        }
        CurseurEffetActif::CompRatio => {
            effets.compresseur.actif = true;
            effets.compresseur.preset = None;
            effets.compresseur.ratio = denorm_ratio(t);
        }
        CurseurEffetActif::CompAttaque => {
            effets.compresseur.actif = true;
            effets.compresseur.preset = None;
            effets.compresseur.attaque_ms = denorm_log(t, 0.1, 100.0);
        }
        CurseurEffetActif::CompRelachement => {
            effets.compresseur.actif = true;
            effets.compresseur.preset = None;
            effets.compresseur.relachement_ms = denorm_log(t, 10.0, 1000.0);
        }
        CurseurEffetActif::CompKnee => {
            effets.compresseur.actif = true;
            effets.compresseur.preset = None;
            effets.compresseur.knee_db = (t * 24.0).round();
        }
        CurseurEffetActif::CompGain => {
            effets.compresseur.actif = true;
            effets.compresseur.preset = None;
            let mut v = -12.0 + t * 36.0;
            if v.abs() < 0.4 {
                v = 0.0;
            }
            effets.compresseur.gain_db = (v * 2.0).round() * 0.5;
        }
        CurseurEffetActif::CompMix => {
            effets.compresseur.actif = true;
            effets.compresseur.preset = None;
            effets.compresseur.mix = t;
        }
    }
    effets.borner();
}

/// Traite un clic gauche sur les presets du compresseur ou sur un potentiomètre d'effet.
/// Retourne `(nouveau_reglage, potentiometre_saisi)` si une zone a été cliquée.
pub fn clic_rack_effets(
    geo: &GeometrieEffets,
    effets: &ReglageEffets,
    x: f32,
    y: f32,
) -> Option<(ReglageEffets, Option<CurseurEffetActif>)> {
    for &(zp, preset) in &geo.comp_presets {
        if zp.l > 0.0 && zp.contient(x, y) {
            let mut n = effets.clone();
            n.compresseur = preset.reglage(true);
            return Some((n, None));
        }
    }
    for &(zk, c) in &geo.curseurs {
        if zk.contient(x, y) {
            // Sur un potentiomètre rotatif, le clic saisit sans faire sauter brutalement la valeur
            return Some((effets.clone(), Some(c)));
        }
    }
    None
}

/// Met à jour la valeur d'un potentiomètre saisi au glisser vertical (haut = +, bas = -, façon DAW).
pub fn glisser_potard_effet(
    effets: &ReglageEffets,
    curseur: CurseurEffetActif,
    norm_init: f32,
    delta_y: f32,
) -> ReglageEffets {
    let mut n = effets.clone();
    // 140 px de glisser vertical pour toute la course 0..100 %
    let t = (norm_init - delta_y / 140.0).clamp(0.0, 1.0);
    appliquer_norm_effet(&mut n, curseur, t);
    n
}

/// Ajustement fin d'un potentiomètre d'effet à la molette de souris.
pub fn molette_rack_effets(
    geo: &GeometrieEffets,
    effets: &ReglageEffets,
    x: f32,
    y: f32,
    dy: f32,
) -> Option<ReglageEffets> {
    if dy.abs() < 1e-4 {
        return None;
    }
    let pas = if dy < 0.0 { 0.04 } else { -0.04 };
    for &(zk, c) in &geo.curseurs {
        if zk.contient(x, y) {
            let mut n = effets.clone();
            let cur = valeur_norm_effet(&n, c);
            appliquer_norm_effet(&mut n, c, cur + pas);
            return Some(n);
        }
    }
    None
}
