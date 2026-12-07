//! Composants de mesure partagés : barre de navigation multi-modes (forme d'onde piste, ondes
//! temps réel, vumètre fluide, barres spectrales), vumètres L/R et micro-spectre.

use crate::dessin::{cadre_theme, ligne, lueur_rect, rect, texte, Zone};
use crate::theme::{ModeTheme, ThemeBinamp};
use binamp_audio::{FormeOndePiste, TrameAnalyse, NB_BANDES, NB_POINTS_OSCILLO};
use toile::{Couleur, Image, Toile};

/// Modes d'affichage de la barre de navigation principale (commutables par clic droit).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ModeFormeOnde {
    #[default]
    PisteComplete,
    OndeHorizontale,
    OndeStereo,
    Vumetre,
    BarresDynamiques,
}

impl ModeFormeOnde {
    pub const TOUS: [ModeFormeOnde; 5] = [
        Self::PisteComplete,
        Self::OndeHorizontale,
        Self::OndeStereo,
        Self::Vumetre,
        Self::BarresDynamiques,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::PisteComplete => "FORME D'ONDE PISTE",
            Self::OndeHorizontale => "ONDE DYNAMIQUE",
            Self::OndeStereo => "STÉRÉO DÉDOUBLÉ",
            Self::Vumetre => "VUMÈTRE L/R",
            Self::BarresDynamiques => "BARRES DYNAMIQUES",
        }
    }
}

/// Peint la ligne de survol et le curseur vertical de lecture par-dessus la barre de navigation.
fn peindre_curseur_navigation(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    inner: Zone,
    prog: f32,
    survol_part: Option<f32>,
) {
    let clair = theme.mode == ModeTheme::Clair;
    if let Some(sp) = survol_part {
        let sx = inner.x + sp.clamp(0.0, 1.0) * inner.l;
        let c_survol = if clair {
            Couleur([24, 26, 30, 130])
        } else {
            Couleur([240, 244, 250, 140])
        };
        ligne(img, rep, sx, z.y + 1.0, sx, z.bas() - 1.0, c_survol, 1.0);
    }

    let tx = inner.x + prog * inner.l;
    let c_tete = if clair {
        Couleur([18, 20, 24, 245])
    } else {
        Couleur([255, 255, 255, 245])
    };
    ligne(img, rep, tx, z.y + 1.0, tx, z.bas() - 1.0, c_tete, 1.8);
    let z_rep_tete = Zone::new(tx - 3.0, z.y + 1.0, 6.0, 4.0);
    lueur_rect(img, rep, theme, z_rep_tete, theme.accent_vif, 0.85);
    rect(img, rep, z_rep_tete, theme.accent_vif);
}

/// Remplit un segment entre `(x0, y0)` et `(x1, y1)` jusqu'à l'axe horizontal `axe_y`
/// par des polygones strictement convexes (découpés en deux triangles en cas de passage à zéro).
#[allow(clippy::too_many_arguments)]
fn remplir_vers_axe(
    img: &mut Image,
    rep: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    axe_y: f32,
    couleur: Couleur,
) {
    let d0 = y0 - axe_y;
    let d1 = y1 - axe_y;
    if d0.abs() < 0.3 && d1.abs() < 0.3 {
        return;
    }
    if (d0 < 0.0 && d1 > 0.0) || (d0 > 0.0 && d1 < 0.0) {
        let t = -d0 / (d1 - d0);
        let xm = x0 + (x1 - x0) * t;
        if d0.abs() >= 0.3 {
            img.polygone(
                rep,
                &[[x0, y0, 0.0], [xm, axe_y, 0.0], [x0, axe_y, 0.0]],
                couleur,
            );
        }
        if d1.abs() >= 0.3 {
            img.polygone(
                rep,
                &[[xm, axe_y, 0.0], [x1, y1, 0.0], [x1, axe_y, 0.0]],
                couleur,
            );
        }
    } else if d0.abs() < 0.3 {
        img.polygone(
            rep,
            &[[x0, axe_y, 0.0], [x1, y1, 0.0], [x1, axe_y, 0.0]],
            couleur,
        );
    } else if d1.abs() < 0.3 {
        img.polygone(
            rep,
            &[[x0, y0, 0.0], [x1, axe_y, 0.0], [x0, axe_y, 0.0]],
            couleur,
        );
    } else {
        img.polygone(
            rep,
            &[
                [x0, y0, 0.0],
                [x1, y1, 0.0],
                [x1, axe_y, 0.0],
                [x0, axe_y, 0.0],
            ],
            couleur,
        );
    }
}

/// Échantillonne une table d'oscilloscope par interpolation linéaire pour `t` dans `0..=1`.
#[inline]
fn echantillon_oscillo(tab: &[f32; NB_POINTS_OSCILLO], t: f32) -> f32 {
    let f = t.clamp(0.0, 1.0) * (NB_POINTS_OSCILLO - 1) as f32;
    let i0 = (f.floor() as usize).min(NB_POINTS_OSCILLO - 1);
    let i1 = (i0 + 1).min(NB_POINTS_OSCILLO - 1);
    let frac = f - i0 as f32;
    tab[i0] + (tab[i1] - tab[i0]) * frac
}

/// Peint la barre de navigation principale selon le mode actif (forme d'onde piste ou 4 modes dynamiques).
#[allow(clippy::too_many_arguments)]
pub fn peindre_barre_navigation(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    mode: ModeFormeOnde,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    progression: f32,
    survol_part: Option<f32>,
    densite: f32,
) {
    if mode == ModeFormeOnde::PisteComplete {
        peindre_forme_onde_piste(img, rep, theme, z, forme, progression, survol_part);
        return;
    }

    cadre_theme(img, rep, theme, z, theme.surface_ecran, theme.bord, 1.0, 14.0);
    let inner = z.retrait(3.0);
    if inner.l < 8.0 || inner.h < 8.0 {
        return;
    }

    let prog = progression.clamp(0.0, 1.0);
    let tx = inner.x + prog * inner.l;
    let clair = theme.mode == ModeTheme::Clair;

    // Très léger voile de progression à gauche du curseur
    let w_prog = (tx - inner.x).clamp(0.0, inner.l);
    if w_prog > 0.5 {
        rect(
            img,
            rep,
            Zone::new(inner.x, inner.y, w_prog, inner.h),
            theme.accent.alpha(if clair { 0.09 } else { 0.11 }),
        );
    }

    let c_futur_trait = if clair {
        Couleur([38, 42, 48, 225])
    } else {
        Couleur([212, 218, 230, 220])
    };
    let c_futur_rempl = if clair {
        Couleur([46, 50, 58, 36])
    } else {
        Couleur([184, 192, 208, 36])
    };
    let c_lu_rempl = theme.accent.alpha(if clair { 0.22 } else { 0.26 });

    match mode {
        ModeFormeOnde::PisteComplete => unreachable!(),
        ModeFormeOnde::OndeHorizontale => {
            let mid = inner.y + inner.h * 0.5;
            let amp = inner.h * 0.45;
            ligne(img, rep, inner.x, mid, inner.droite(), mid, theme.grille, 0.85);

            // Gain adaptatif doux : rend l'onde vive et lisible même sur un passage calme,
            // sans jamais amplifier le bruit de fond sous le seuil de silence.
            let mut pic_osc = 0.0_f32;
            for (&g, &d) in trame.oscillo_g.iter().zip(trame.oscillo_d.iter()) {
                pic_osc = pic_osc.max((0.5 * (g + d)).abs());
            }
            let gain = if pic_osc > 0.006 {
                (0.84 / pic_osc.max(0.14)).clamp(1.0, 4.5)
            } else {
                1.0
            };

            let nb = ((inner.l / 2.0) as usize).clamp(64, NB_POINTS_OSCILLO);
            let mut pts = Vec::with_capacity(nb);
            for i in 0..nb {
                let t = i as f32 / (nb - 1) as f32;
                let g = echantillon_oscillo(&trame.oscillo_g, t);
                let d = echantillon_oscillo(&trame.oscillo_d, t);
                let v = (0.5 * (g + d) * gain).clamp(-1.0, 1.0);
                let x = inner.x + t * inner.l;
                let y = (mid - v * amp).clamp(inner.y + 1.0, inner.bas() - 1.0);
                pts.push((x, y));
            }

            // Remplissage très subtil vers l'axe médian
            let c_lu_doux = c_lu_rempl.alpha(0.65);
            let c_fut_doux = c_futur_rempl.alpha(0.65);
            for seg in pts.windows(2) {
                let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
                let lu = 0.5 * (x0 + x1) <= tx;
                remplir_vers_axe(
                    img,
                    rep,
                    x0,
                    y0,
                    x1,
                    y1,
                    mid,
                    if lu { c_lu_doux } else { c_fut_doux },
                );
            }

            // Halo fin puis tracé continu ciselé
            for seg in pts.windows(2) {
                let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
                let lu = 0.5 * (x0 + x1) <= tx;
                let c = if lu { theme.accent_vif } else { c_futur_trait };
                ligne(img, rep, x0, y0, x1, y1, c.alpha(0.16), 2.0);
            }
            for seg in pts.windows(2) {
                let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
                let lu = 0.5 * (x0 + x1) <= tx;
                let c = if lu { theme.accent_vif } else { c_futur_trait };
                ligne(img, rep, x0, y0, x1, y1, c, 1.05);
            }
        }
        ModeFormeOnde::OndeStereo => {
            let y_sep = inner.y + inner.h * 0.5;
            let demi = inner.h * 0.5;
            let mid_g = inner.y + demi * 0.5;
            let mid_d = y_sep + demi * 0.5;
            let amp = demi * 0.44;

            ligne(img, rep, inner.x, y_sep, inner.droite(), y_sep, theme.grille, 0.9);
            ligne(
                img,
                rep,
                inner.x,
                mid_g,
                inner.droite(),
                mid_g,
                theme.grille.alpha(0.55),
                0.75,
            );
            ligne(
                img,
                rep,
                inner.x,
                mid_d,
                inner.droite(),
                mid_d,
                theme.grille.alpha(0.55),
                0.75,
            );

            let mut pic_st = 0.0_f32;
            for (&g, &d) in trame.oscillo_g.iter().zip(trame.oscillo_d.iter()) {
                pic_st = pic_st.max(g.abs()).max(d.abs());
            }
            let gain = if pic_st > 0.006 {
                (0.84 / pic_st.max(0.14)).clamp(1.0, 4.5)
            } else {
                1.0
            };

            let nb = ((inner.l / 2.2) as usize).clamp(64, NB_POINTS_OSCILLO);
            let mut pts_g = Vec::with_capacity(nb);
            let mut pts_d = Vec::with_capacity(nb);
            for i in 0..nb {
                let t = i as f32 / (nb - 1) as f32;
                let x = inner.x + t * inner.l;
                let vg = (echantillon_oscillo(&trame.oscillo_g, t) * gain).clamp(-1.0, 1.0);
                let vd = (echantillon_oscillo(&trame.oscillo_d, t) * gain).clamp(-1.0, 1.0);
                let yg = (mid_g - vg * amp).clamp(inner.y + 1.0, y_sep - 1.0);
                let yd = (mid_d - vd * amp).clamp(y_sep + 1.0, inner.bas() - 1.0);
                pts_g.push((x, yg));
                pts_d.push((x, yd));
            }

            for (pts, mid_c, c_lu_trait) in [
                (&pts_g, mid_g, theme.accent_vif),
                (&pts_d, mid_d, theme.accent),
            ] {
                for seg in pts.windows(2) {
                    let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
                    let lu = 0.5 * (x0 + x1) <= tx;
                    remplir_vers_axe(
                        img,
                        rep,
                        x0,
                        y0,
                        x1,
                        y1,
                        mid_c,
                        if lu { c_lu_rempl.alpha(0.65) } else { c_futur_rempl.alpha(0.65) },
                    );
                }
                for seg in pts.windows(2) {
                    let ((x0, y0), (x1, y1)) = (seg[0], seg[1]);
                    let lu = 0.5 * (x0 + x1) <= tx;
                    let c = if lu { c_lu_trait } else { c_futur_trait };
                    ligne(img, rep, x0, y0, x1, y1, c, 1.0);
                }
            }

            // Étiquettes discrètes L et R à gauche
            let c_lbl = theme.texte_discret.alpha(if clair { 0.92 } else { 0.85 });
            texte(
                toile,
                img,
                rep,
                "L",
                &theme.police_mono,
                8.0,
                700.0,
                inner.x + 3.0,
                inner.y + 1.0,
                c_lbl,
                densite,
            );
            texte(
                toile,
                img,
                rep,
                "R",
                &theme.police_mono,
                8.0,
                700.0,
                inner.x + 3.0,
                y_sep + 2.0,
                c_lbl,
                densite,
            );
        }
        ModeFormeOnde::Vumetre => {
            let gap_y = 4.0_f32;
            let h_piste = ((inner.h - gap_y) * 0.5).max(6.0);
            let x_barre = inner.x + 14.0;
            let w_barre = (inner.droite() - x_barre - 2.0).max(16.0);

            let fond_piste = if clair {
                Couleur([192, 188, 180, 215])
            } else {
                Couleur([22, 25, 32, 215])
            };
            let col_clip = if clair {
                Couleur([18, 20, 24, 245])
            } else {
                Couleur([255, 245, 245, 245])
            };
            let col_crete = if clair {
                Couleur([20, 22, 26, 235])
            } else {
                Couleur([252, 252, 255, 240])
            };

            let canaux = [
                ("L", trame.rms_g, trame.crete_g, trame.clip_g, inner.y),
                (
                    "R",
                    trame.rms_d,
                    trame.crete_d,
                    trame.clip_d,
                    inner.y + h_piste + gap_y,
                ),
            ];

            for (nom, rms, crete, clip, y) in canaux {
                texte(
                    toile,
                    img,
                    rep,
                    nom,
                    &theme.police_mono,
                    8.5,
                    700.0,
                    inner.x + 2.0,
                    y + (h_piste - 10.0) * 0.5,
                    theme.texte_secondaire,
                    densite,
                );

                rect(img, rep, Zone::new(x_barre, y, w_barre, h_piste), fond_piste);

                // Remplissage continu au sous-pixel sans saut par palier
                let w_tot = (rms.clamp(0.0, 1.0) * w_barre).clamp(0.0, w_barre);
                if w_tot > 0.4 {
                    let seuil_haut = w_barre * 0.72;
                    let w_bas = w_tot.min(seuil_haut);
                    rect(
                        img,
                        rep,
                        Zone::new(x_barre, y, w_bas, h_piste),
                        theme.accent.alpha(if clair { 0.88 } else { 0.85 }),
                    );
                    if w_tot > seuil_haut {
                        let w_sup = w_tot - seuil_haut;
                        let col_sup = if clip { col_clip } else { theme.accent_vif };
                        rect(
                            img,
                            rep,
                            Zone::new(x_barre + seuil_haut, y, w_sup, h_piste),
                            col_sup,
                        );
                    }
                }

                // Fines encoches de graduation pour la lecture précise
                let nb_grad = 20usize;
                let pas = w_barre / nb_grad as f32;
                for g in 1..nb_grad {
                    let gx = x_barre + g as f32 * pas;
                    let alpha_g = if g % 5 == 0 { 0.85 } else { 0.55 };
                    rect(
                        img,
                        rep,
                        Zone::new(gx, y, 0.8, h_piste),
                        theme.surface_ecran.alpha(alpha_g),
                    );
                }

                // Crête glissante
                if crete > 0.02 {
                    let cx = (x_barre + crete.clamp(0.0, 1.0) * (w_barre - 2.0))
                        .clamp(x_barre, x_barre + w_barre - 2.0);
                    rect(img, rep, Zone::new(cx, y, 2.0, h_piste), col_crete);
                }
            }
        }
        ModeFormeOnde::BarresDynamiques => {
            let nb = 48usize;
            let pas = inner.l / nb as f32;
            let gap = if pas > 5.0 { 1.4 } else { 0.9 };
            let bw = (pas - gap).max(1.2);
            let h_utile = (inner.h - 2.0).max(4.0);

            let c_futur_barre = if clair {
                Couleur([92, 90, 86, 220])
            } else {
                Couleur([94, 102, 118, 220])
            };
            let c_futur_pic = if clair {
                Couleur([24, 26, 30, 230])
            } else {
                Couleur([244, 248, 255, 225])
            };
            let c_lu_pic = if clair {
                Couleur([20, 22, 26, 240])
            } else {
                Couleur([255, 248, 242, 240])
            };

            for i in 0..nb {
                let f = i as f32 * (NB_BANDES - 1) as f32 / (nb - 1) as f32;
                let b0 = (f.floor() as usize).min(NB_BANDES - 1);
                let b1 = (b0 + 1).min(NB_BANDES - 1);
                let frac = f - b0 as f32;

                let v = (trame.bandes[b0] + (trame.bandes[b1] - trame.bandes[b0]) * frac)
                    .clamp(0.0, 1.0);
                let p = (trame.pics[b0] + (trame.pics[b1] - trame.pics[b0]) * frac)
                    .clamp(0.0, 1.0);

                let x = inner.x + i as f32 * pas + gap * 0.5;
                let lu = x + bw * 0.5 <= tx;
                let bh = (v * h_utile).max(1.2);
                let by = inner.bas() - bh;

                if lu {
                    rect(img, rep, Zone::new(x, by, bw, bh), theme.accent);
                    if v > 0.65 && bh > 6.0 {
                        let h_sommet = (bh * 0.28).max(2.0);
                        rect(img, rep, Zone::new(x, by, bw, h_sommet), theme.accent_vif);
                    }
                } else {
                    rect(img, rep, Zone::new(x, by, bw, bh), c_futur_barre);
                }

                if p > 0.03 {
                    let py = (inner.bas() - p * h_utile).clamp(inner.y, inner.bas() - 1.6);
                    rect(
                        img,
                        rep,
                        Zone::new(x, py, bw, 1.6),
                        if lu { c_lu_pic } else { c_futur_pic },
                    );
                }
            }
        }
    }

    peindre_curseur_navigation(img, rep, theme, z, inner, prog, survol_part);
}

/// Peint la forme d'onde complète interactive d'un morceau (barre de lecture cliquable/glissable).
#[allow(clippy::too_many_arguments)]
pub fn peindre_forme_onde_piste(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    forme: &FormeOndePiste,
    progression: f32,
    survol_part: Option<f32>,
) {
    cadre_theme(img, rep, theme, z, theme.surface_ecran, theme.bord, 1.0, 14.0);
    let inner = z.retrait(3.0);
    if inner.l < 8.0 || inner.h < 8.0 {
        return;
    }

    let mid = inner.y + inner.h * 0.5;
    let demi_h = inner.h * 0.46;
    ligne(img, rep, inner.x, mid, inner.droite(), mid, theme.grille, 1.0);

    let prog = progression.clamp(0.0, 1.0);
    let nb = if forme.pics.is_empty() {
        120
    } else {
        forme.pics.len().min((inner.l / 2.2) as usize).max(32)
    };
    let pas = inner.l / nb as f32;
    let bw = (pas - 0.8).max(1.2);

    let clair = theme.mode == ModeTheme::Clair;
    let (c_futur_pic, c_futur_rms) = if clair {
        (
            Couleur([132, 129, 122, 225]),
            Couleur([78, 76, 72, 240]),
        )
    } else {
        (
            Couleur([74, 80, 92, 220]),
            Couleur([108, 114, 126, 235]),
        )
    };
    let c_lu_pic = theme.accent.alpha(if clair { 0.80 } else { 0.75 });
    let c_lu_rms = theme.accent_vif;

    for i in 0..nb {
        let part = (i as f32 + 0.5) / nb as f32;
        let (pic, rms) = if forme.pics.is_empty() {
            let p = 0.14 + 0.10 * (i as f32 * 0.35).sin().abs();
            (p, p * 0.55)
        } else {
            let idx = (i * forme.pics.len() / nb).min(forme.pics.len() - 1);
            (forme.pics[idx], forme.rms[idx])
        };

        let x = inner.x + i as f32 * pas;
        let hp = (pic * demi_h).max(1.0);
        let hr = (rms * demi_h).max(1.0);
        let lu = part <= prog;

        rect(
            img,
            rep,
            Zone::new(x, mid - hp, bw, hp * 2.0),
            if lu { c_lu_pic } else { c_futur_pic },
        );
        rect(
            img,
            rep,
            Zone::new(x, mid - hr, bw, hr * 2.0),
            if lu { c_lu_rms } else { c_futur_rms },
        );
    }

    peindre_curseur_navigation(img, rep, theme, z, inner, prog, survol_part);
}

/// Peint les vumètres stéréo G/D gradués avec crête et témoin CLIP.
pub fn peindre_vumetres(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: &TrameAnalyse,
    densite: f32,
) {
    cadre_theme(img, rep, theme, z, theme.surface_ecran, theme.bord, 1.0, 14.0);
    let inner = z.retrait(4.0);
    if inner.l < 40.0 || inner.h < 12.0 {
        return;
    }

    let h_piste = ((inner.h - 4.0) * 0.5).max(8.0);
    let canaux = [
        ("L", trame.rms_g, trame.crete_g, trame.clip_g, inner.y),
        (
            "R",
            trame.rms_d,
            trame.crete_d,
            trame.clip_d,
            inner.y + h_piste + 4.0,
        ),
    ];

    let clair = theme.mode == ModeTheme::Clair;
    let (fond_piste_h, seg_eteint, c_crete_h, c_clip_haut, clip_inactif_f, clip_inactif_t) =
        if clair {
            (
                Couleur([194, 190, 182, 255]),
                Couleur([174, 170, 162, 185]),
                Couleur([20, 22, 26, 235]),
                Couleur([24, 24, 28, 255]),
                Couleur([190, 186, 178, 255]),
                Couleur([108, 110, 116, 255]),
            )
        } else {
            (
                Couleur([20, 22, 27, 255]),
                Couleur([30, 34, 42, 160]),
                Couleur([255, 255, 255, 240]),
                Couleur([255, 240, 220, 255]),
                Couleur([24, 27, 33, 255]),
                Couleur([82, 88, 98, 255]),
            )
        };

    for (nom, rms, crete, clip, y) in canaux {
        texte(
            toile,
            img,
            rep,
            nom,
            &theme.police_mono,
            9.5,
            700.0,
            inner.x,
            y + (h_piste - 11.0) * 0.5,
            theme.texte_secondaire,
            densite,
        );

        let z_clip = Zone::new(inner.droite() - 32.0, y, 32.0, h_piste);
        let z_barre = Zone::new(inner.x + 14.0, y, (z_clip.x - inner.x - 18.0).max(16.0), h_piste);

        rect(img, rep, z_barre, fond_piste_h);

        let nb_seg = 28usize;
        let pas = z_barre.l / nb_seg as f32;
        let sw = (pas - 1.2).max(1.5);
        for s in 0..nb_seg {
            let seuil = (s + 1) as f32 / nb_seg as f32;
            let sx = z_barre.x + s as f32 * pas;
            if rms >= seuil - 0.02 {
                let c = if seuil > 0.88 {
                    c_clip_haut
                } else if seuil > 0.68 {
                    theme.accent_vif
                } else {
                    theme.accent
                };
                rect(img, rep, Zone::new(sx, z_barre.y + 1.0, sw, z_barre.h - 2.0), c);
            } else {
                rect(
                    img,
                    rep,
                    Zone::new(sx, z_barre.y + 1.0, sw, z_barre.h - 2.0),
                    seg_eteint,
                );
            }
        }

        if crete > 0.02 {
            let cx = z_barre.x + crete.clamp(0.0, 1.0) * (z_barre.l - 2.0);
            rect(img, rep, Zone::new(cx, z_barre.y, 2.0, z_barre.h), c_crete_h);
        }

        let (f_clip, t_clip) = if clip {
            (theme.accent, theme.bouton_texte_survol)
        } else {
            (clip_inactif_f, clip_inactif_t)
        };
        rect(img, rep, z_clip, f_clip);
        texte(
            toile,
            img,
            rep,
            "CLIP",
            &theme.police_mono,
            8.0,
            700.0,
            z_clip.x + 5.0,
            z_clip.y + (z_clip.h - 10.0) * 0.5,
            t_clip,
            densite,
        );
    }
}

/// Petit vumètre stéréo vertical fluide (2 colonnes L/R à remplissage continu, micro-graduations
/// discrètes et crêtes glissantes) placé à droite du minutage quand l'espace le permet.
pub fn peindre_vumetres_verticaux(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: &TrameAnalyse,
) {
    cadre_theme(img, rep, theme, z, theme.surface_ecran, theme.bord, 1.0, 14.0);
    let inner = z.retrait(3.0);
    if inner.l < 8.0 || inner.h < 18.0 {
        return;
    }

    let clair = theme.mode == ModeTheme::Clair;
    let gap_col = 2.5_f32;
    let col_w = ((inner.l - gap_col) * 0.5).max(3.0);
    let fond_piste = if clair {
        Couleur([192, 188, 180, 235])
    } else {
        Couleur([24, 27, 34, 225])
    };
    let col_clip = if clair {
        Couleur([18, 20, 24, 245])
    } else {
        Couleur([255, 245, 245, 245])
    };
    let col_crete = if clair {
        Couleur([20, 22, 26, 235])
    } else {
        Couleur([252, 252, 255, 235])
    };
    let canaux = [
        (trame.rms_g, trame.crete_g, trame.clip_g),
        (trame.rms_d, trame.crete_d, trame.clip_d),
    ];

    for (c_idx, (rms, crete, clip)) in canaux.into_iter().enumerate() {
        let cx = inner.x + c_idx as f32 * (col_w + gap_col);
        // Fond continu de la colonne
        rect(img, rep, Zone::new(cx, inner.y, col_w, inner.h), fond_piste);

        // Remplissage continu au sous-pixel pour une montée/descente parfaitement fluide
        let h_tot = (rms.clamp(0.0, 1.0) * inner.h).clamp(0.0, inner.h);
        if h_tot > 0.4 {
            let z_col = Zone::new(cx, inner.bas() - h_tot, col_w, h_tot);
            lueur_rect(img, rep, theme, z_col, theme.accent, 0.60);
            let seuil_haut = inner.h * 0.72;
            let h_bas = h_tot.min(seuil_haut);
            rect(
                img,
                rep,
                Zone::new(cx, inner.bas() - h_bas, col_w, h_bas),
                theme.accent.alpha(if clair { 0.88 } else { 0.84 }),
            );
            if h_tot > seuil_haut {
                let h_sup = h_tot - seuil_haut;
                let col_sup = if clip { col_clip } else { theme.accent_vif };
                rect(
                    img,
                    rep,
                    Zone::new(cx, inner.bas() - h_tot, col_w, h_sup),
                    col_sup,
                );
            }
        }

        // Fines encoches de graduation subtiles (lecture précise sans saut par palier)
        let nb_grad = 10usize;
        let pas = inner.h / nb_grad as f32;
        for g in 1..nb_grad {
            let gy = inner.y + g as f32 * pas;
            rect(img, rep, Zone::new(cx, gy, col_w, 0.8), theme.surface_ecran.alpha(0.75));
        }

        // Trait de crête glissant
        if crete > 0.03 {
            let cy = (inner.bas() - crete.clamp(0.0, 1.0) * inner.h)
                .clamp(inner.y, inner.bas() - 1.4);
            rect(img, rep, Zone::new(cx, cy, col_w, 1.4), col_crete);
        }
    }
}

/// Micro-spectre 24 barres pour la variante légère / compacte et les aperçus de Fichiers / Eiko.
pub fn peindre_mini_spectre(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    trame: &TrameAnalyse,
) {
    cadre_theme(img, rep, theme, z, theme.surface_ecran, theme.bord, 1.0, 14.0);
    let inner = z.retrait(2.0);
    if inner.l < 16.0 || inner.h < 6.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let col_pic = if clair {
        Couleur([22, 24, 28, 230])
    } else {
        Couleur([255, 245, 240, 230])
    };
    let nb = 24usize;
    let pas = inner.l / nb as f32;
    let bw = (pas - 1.0).max(1.2);
    for i in 0..nb {
        let b = (i * NB_BANDES / nb).min(NB_BANDES - 1);
        let v = trame.bandes[b].clamp(0.0, 1.0);
        let p = trame.pics[b].clamp(0.0, 1.0);
        let bh = (v * inner.h).max(1.0);
        let x = inner.x + i as f32 * pas;
        rect(img, rep, Zone::new(x, inner.bas() - bh, bw, bh), theme.accent);
        if p > 0.05 {
            let py = (inner.bas() - p * inner.h).clamp(inner.y, inner.bas() - 1.5);
            rect(img, rep, Zone::new(x, py, bw, 1.5), col_pic);
        }
    }
}
