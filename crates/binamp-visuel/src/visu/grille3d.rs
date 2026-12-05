//! Visualisation « Grille 3D » : double grille filaire en perspective (ciel en miroir au-dessus
//! et sol au-dessous) défilant vers la caméra, déformée par le spectre FFT et guidée par une
//! dérive autonome du point de fuite.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BANDES};
use toile::{Couleur, Disque, Image, Toile};

const MAX_RANGEES: usize = 22;
const NB_COLONNES: usize = 24;
const Z_LOIN: f32 = 15.5;
const Z_PROCHE: f32 = 1.15;

/// État persistant de la double grille perspective et de son anneau de profondeur spectrale.
#[derive(Clone, Debug)]
pub struct EtatGrille3d {
    anneau: [[f32; NB_COLONNES]; MAX_RANGEES],
    courante: [f32; NB_COLONNES],
    tete: usize,
    decalage_z: f32,
    temps: f32,
    energie: f32,
    basses: f32,
    aigus: f32,
    beat: f32,
    fuite_x_norm: f32,
    fuite_y_norm: f32,
}

impl Default for EtatGrille3d {
    fn default() -> Self {
        let mut anneau = [[0.0_f32; NB_COLONNES]; MAX_RANGEES];
        for (r, rangee) in anneau.iter_mut().enumerate() {
            let phase_r = r as f32 * 0.36;
            for (j, cellule) in rangee.iter_mut().enumerate() {
                let u = j as f32 / (NB_COLONNES - 1) as f32;
                let dist_centre = (u * 2.0 - 1.0).abs();
                let onde = ((u * 6.28 + phase_r).sin() * 0.5 + 0.5) * 0.14
                    + ((dist_centre * 4.5 - phase_r * 0.7).cos() * 0.5 + 0.5) * 0.10;
                *cellule = (onde * (0.45 + 0.55 * (1.0 - dist_centre * 0.5))).clamp(0.0, 0.32);
            }
        }
        let courante = anneau[0];

        Self {
            anneau,
            courante,
            tete: 0,
            decalage_z: 0.35,
            temps: 1.4,
            energie: 0.18,
            basses: 0.16,
            aigus: 0.12,
            beat: 0.0,
            fuite_x_norm: 0.12,
            fuite_y_norm: -0.05,
        }
    }
}

impl EtatGrille3d {
    /// Fait avancer le défilement en profondeur, la dérive du point de fuite et l'anneau spectral.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt_s = dt.clamp(0.0, 0.08);

        let e_cible = trame.energie_moyenne.clamp(0.0, 1.0);
        let taux_e = if e_cible > self.energie { 14.0 } else { 5.2 };
        self.energie += (e_cible - self.energie) * (1.0 - (-dt_s * taux_e).exp());

        let b_cible = trame.energie_basses.clamp(0.0, 1.0);
        let taux_b = if b_cible > self.basses { 18.0 } else { 6.0 };
        self.basses += (b_cible - self.basses) * (1.0 - (-dt_s * taux_b).exp());

        let a_cible = trame.energie_aigus.clamp(0.0, 1.0);
        let taux_a = if a_cible > self.aigus { 16.0 } else { 6.5 };
        self.aigus += (a_cible - self.aigus) * (1.0 - (-dt_s * taux_a).exp());

        let beat_cible = trame.beat_pulse.clamp(0.0, 1.0);
        let taux_beat = if beat_cible > self.beat { 28.0 } else { 7.5 };
        self.beat += (beat_cible - self.beat) * (1.0 - (-dt_s * taux_beat).exp());

        self.temps += dt_s * (0.52 + 0.90 * self.energie + 0.65 * self.beat);
        if self.temps > 10_000.0 {
            self.temps -= 10_000.0;
        }

        // Dérive autonome du point de fuite : somme de 3 sinusoïdes incommensurables
        let t = self.temps;
        let amp = 0.68 + 0.34 * self.energie + 0.58 * self.beat;
        let derive_x = (0.50 * (t * 0.83).sin()
            + 0.32 * (t * 1.37 + 1.15).sin()
            + 0.18 * (t * 2.11 + 2.40).sin())
            * amp;
        let derive_y = (0.52 * (t * 0.83 * 0.71 + 0.65).sin()
            + 0.30 * (t * 1.37 * 0.64 + 1.95).sin()
            + 0.18 * (t * 2.11 * 0.58 + 0.40).sin())
            * amp;

        let liss_fuite = 1.0 - (-dt_s * (2.6 + 3.2 * self.beat)).exp();
        self.fuite_x_norm = (self.fuite_x_norm + (derive_x - self.fuite_x_norm) * liss_fuite).clamp(-1.25, 1.25);
        self.fuite_y_norm = (self.fuite_y_norm + (derive_y - self.fuite_y_norm) * liss_fuite).clamp(-1.25, 1.25);

        // Échantillonnage de la rangée spectrale entrante avec lissage spatial léger
        let profil = echantillonner_rangee(&trame.bandes);
        let liss_m = 1.0 - (-dt_s * 22.0).exp();
        let liss_d = 1.0 - (-dt_s * 9.0).exp();
        for (dst, &cible) in self.courante.iter_mut().zip(profil.iter()) {
            let a = if cible > *dst { liss_m } else { liss_d };
            *dst = (*dst + (cible - *dst) * a).clamp(0.0, 1.0);
        }

        // Avance continue des rangées de l'horizon vers le spectateur
        let vitesse_z = 2.1 + 4.6 * self.energie + 3.2 * self.beat;
        self.decalage_z += dt_s * vitesse_z;
        while self.decalage_z >= 1.0 {
            self.decalage_z -= 1.0;
            self.tete = (self.tete + 1) % MAX_RANGEES;
            self.anneau[self.tete] = self.courante;
        }
    }
}

/// Projette les 64 bandes spectrales sur 24 colonnes équilibrées autour de l'axe central.
fn echantillonner_rangee(bandes: &[f32; NB_BANDES]) -> [f32; NB_COLONNES] {
    let mut brut = [0.0_f32; NB_COLONNES];
    for (j, dst) in brut.iter_mut().enumerate() {
        let u = j as f32 / (NB_COLONNES - 1) as f32;
        let dist_centre = (u * 2.0 - 1.0).abs();
        // Légère asymétrie gauche/droite pour préserver le relief vivant du spectre
        let decalage_cote = if u < 0.5 { 0.0 } else { 0.045 };
        let pos = ((dist_centre * 0.84 + decalage_cote).clamp(0.0, 1.0)) * (NB_BANDES - 1) as f32;
        let i0 = (pos.floor() as usize).min(NB_BANDES - 1);
        let i1 = (i0 + 1).min(NB_BANDES - 1);
        let frac = pos - i0 as f32;
        *dst = (bandes[i0] * (1.0 - frac) + bandes[i1] * frac).clamp(0.0, 1.0);
    }

    let mut lisse = [0.0_f32; NB_COLONNES];
    for (j, dst) in lisse.iter_mut().enumerate() {
        let g = if j > 0 { brut[j - 1] } else { brut[0] };
        let m = brut[j];
        let d = if j + 1 < NB_COLONNES { brut[j + 1] } else { brut[NB_COLONNES - 1] };
        *dst = (0.20 * g + 0.60 * m + 0.20 * d).clamp(0.0, 1.0);
    }
    lisse
}

/// Coupe un segment 2D au rectangle `z` (algorithme de Liang-Barsky).
#[inline]
fn clipper_segment(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    z: Zone,
) -> Option<(f32, f32, f32, f32)> {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let mut t0 = 0.0_f32;
    let mut t1 = 1.0_f32;

    let bords = [
        (-dx, x0 - z.x),
        (dx, z.droite() - x0),
        (-dy, y0 - z.y),
        (dy, z.bas() - y0),
    ];

    for (p, q) in bords {
        if p.abs() < 1e-6 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }

    if t0 > t1 {
        return None;
    }
    Some((x0 + t0 * dx, y0 + t0 * dy, x0 + t1 * dx, y0 + t1 * dy))
}

#[derive(Clone, Copy)]
struct NoeudProj {
    sx: f32,
    sy: f32,
    val: f32,
}

/// Peint un fond habité avec un très léger voile atmosphérique centré sur l'horizon.
fn peindre_fond_habite(img: &mut Image, rep: u32, z: Zone, c: &CouleursVisu, fuite_y: f32, dyn_lum: f32) {
    if c.clair {
        rect(img, rep, z, c.fond);
        if c.palette == PaletteVisu::NoirEtBlanc {
            return;
        }
        let [fr, fg, fb, _] = c.fond.0;
        let nb_bandes = 8usize;
        let h_bande = z.h / nb_bandes as f32;
        let max_delta = 4.0 + 2.5 * dyn_lum.clamp(0.0, 1.0);
        for i in 0..nb_bandes {
            let y0 = z.y + i as f32 * h_bande;
            let ym = y0 + h_bande * 0.5;
            let dist = ((ym - fuite_y).abs() / (z.h * 0.55)).clamp(0.0, 1.0);
            let poids = (1.0 - dist).powf(2.2);
            let d = poids * max_delta;
            if d > 0.6 {
                rect(
                    img,
                    rep,
                    Zone::new(z.x, y0, z.l, h_bande + 0.5),
                    Couleur([
                        (fr as f32 + d).clamp(200.0, 232.0).round() as u8,
                        (fg as f32 + d).clamp(196.0, 228.0).round() as u8,
                        (fb as f32 + d).clamp(188.0, 222.0).round() as u8,
                        255,
                    ]),
                );
            }
        }
        return;
    }

    let base = match c.palette {
        PaletteVisu::NoirEtBlanc => Couleur([0, 0, 0, 255]),
        _ => Couleur([2, 3, 5, 255]),
    };
    rect(img, rep, z, base);

    if c.palette == PaletteVisu::NoirEtBlanc {
        return;
    }

    // Micro-dégradé vertical discret (0..6 % de luminance) autour de la ligne d'horizon
    let nb_bandes = 8usize;
    let h_bande = z.h / nb_bandes as f32;
    let max_lum = 11.0 + 5.0 * dyn_lum.clamp(0.0, 1.0);
    for i in 0..nb_bandes {
        let y0 = z.y + i as f32 * h_bande;
        let ym = y0 + h_bande * 0.5;
        let dist = ((ym - fuite_y).abs() / (z.h * 0.55)).clamp(0.0, 1.0);
        let poids = (1.0 - dist).powf(2.2);
        let l = (poids * max_lum).round() as u8;
        if l > 2 {
            rect(
                img,
                rep,
                Zone::new(z.x, y0, z.l, h_bande + 0.5),
                Couleur([l, l.saturating_add(1), l.saturating_add(3), 255]),
            );
        }
    }
}

/// Calcule la couleur optique d'un segment de grille selon la profondeur, le plan (ciel/sol) et la crête.
#[inline]
fn couleur_segment(
    c: &CouleursVisu,
    est_ciel: bool,
    prof_lum: f32,
    val_seg: f32,
    dyn_lum: f32,
    beat: f32,
) -> Couleur {
    // Asymétrie cinématographique : ciel jusqu'à pleine encre/blanc optique, sol plafonné à 60 %
    let (plafond_lum, plafond_alpha) = if est_ciel { (1.0_f32, 0.92_f32) } else { (0.60_f32, 0.58_f32) };

    let alpha = (prof_lum * plafond_alpha * dyn_lum).clamp(0.0, plafond_alpha);
    if alpha <= 0.015 {
        return Couleur::TRANSPARENT;
    }

    let base_optique = if c.clair {
        let encre = (155.0 - 140.0 * plafond_lum * (0.45 + 0.55 * prof_lum))
            .round()
            .clamp(8.0, 165.0) as u8;
        match c.palette {
            PaletteVisu::NoirEtBlanc => Couleur([encre, encre, encre, 255]),
            _ if est_ciel => Couleur([
                encre,
                encre.saturating_add(2),
                encre.saturating_add(5),
                255,
            ]),
            _ => Couleur([
                encre.saturating_add(4),
                encre.saturating_add(6),
                encre.saturating_add(10),
                255,
            ]),
        }
    } else {
        let lum = (255.0 * plafond_lum * (0.55 + 0.45 * prof_lum)).round().clamp(0.0, 255.0) as u8;
        match c.palette {
            PaletteVisu::NoirEtBlanc => Couleur([lum, lum, lum, 255]),
            _ if est_ciel => Couleur([
                lum.saturating_sub(2),
                lum,
                lum.saturating_add(2),
                255,
            ]),
            _ => Couleur([
                lum.saturating_sub(6),
                lum.saturating_sub(2),
                lum.saturating_add(6),
                255,
            ]),
        }
    };

    // Rares crêtes d'accent sur les sommets d'énergie haute devant l'horizon
    let seuil_crete = if est_ciel { 0.54 } else { 0.62 };
    let poids_crete = if val_seg > seuil_crete && prof_lum > 0.14 {
        (((val_seg - seuil_crete) / (1.0 - seuil_crete)) * (0.68 + 0.32 * beat)).clamp(0.0, 0.90)
    } else {
        0.0
    };

    let teinte = if poids_crete <= 0.01 {
        base_optique
    } else {
        match c.palette {
            PaletteVisu::Accent => {
                let acc = melanger(base_optique, c.primaire, poids_crete);
                if val_seg > 0.86 && est_ciel {
                    melanger(acc, c.crete, ((val_seg - 0.86) / 0.14) * 0.55)
                } else {
                    acc
                }
            }
            PaletteVisu::Duo => {
                let cible = if est_ciel { c.primaire } else { c.secondaire };
                melanger(base_optique, cible, poids_crete * 0.92)
            }
            PaletteVisu::Gradient => melanger(base_optique, c.rampe(0.32 + 0.68 * val_seg), poids_crete),
            PaletteVisu::HaloRealiste => {
                let cible = if est_ciel { c.primaire } else { c.secondaire };
                melanger(base_optique, cible, poids_crete * 0.82)
            }
            PaletteVisu::Monochrome | PaletteVisu::NoirEtBlanc => {
                melanger(base_optique, c.crete, poids_crete * if est_ciel { 0.65 } else { 0.35 })
            }
        }
    };

    teinte.alpha(alpha)
}

/// Peint la double grille perspective 3D (ciel et sol) dans la zone `z`.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    trame: &TrameAnalyse,
    etat: &mut EtatGrille3d,
    densite: f32,
) {
    if z.l < 28.0 || z.h < 28.0 {
        rect(img, rep, z, if c.clair { c.fond } else { Couleur([0, 0, 0, 255]) });
        return;
    }

    let [cx, cy] = z.centre();
    let fuite_x = cx + etat.fuite_x_norm * z.l * 0.14;
    let fuite_y = cy + etat.fuite_y_norm * z.h * 0.06;

    // Réponse non-linéaire : calme feutré dans les silences, embrasement sec sur les impacts
    let energie_eff = (etat.energie * 0.82 + trame.energie_moyenne * 0.18).clamp(0.0, 1.0);
    let beat_eff = etat.beat.max(trame.beat_pulse * 0.85).clamp(0.0, 1.0);
    let dyn_lum = (0.34 + 0.66 * energie_eff.powf(0.85) + 0.26 * beat_eff).clamp(0.28, 1.18);

    peindre_fond_habite(img, rep, z, c, fuite_y, energie_eff);

    // Trait d'horizon très discret au centre
    let alpha_hor = (0.05 + 0.09 * energie_eff + 0.05 * beat_eff).clamp(0.04, 0.18);
    let col_hor = if c.clair {
        c.secondaire.alpha((alpha_hor * 1.45).clamp(0.08, 0.28))
    } else {
        Couleur([210, 218, 232, 255]).alpha(alpha_hor)
    };
    ligne(
        img,
        rep,
        z.x + 6.0,
        fuite_y,
        z.droite() - 6.0,
        fuite_y,
        col_hor,
        0.7,
    );

    let nb_rangees: usize = match theme.budget {
        BudgetGraphique::Sobre => 14,
        BudgetGraphique::Equilibre => 18,
        BudgetGraphique::Riche => MAX_RANGEES,
    };

    let focale = z.l.min(z.h) * 0.96;
    let ratio_aspect = (z.l / z.h).clamp(1.0, 2.3);
    let demi_x_monde = 5.2 * ratio_aspect;
    let hauteur_plan = 1.62_f32;
    let gain_relief = 0.72 + 0.28 * energie_eff + 0.24 * etat.basses + 0.20 * beat_eff;

    let mut rangee_prec = [NoeudProj { sx: 0.0, sy: 0.0, val: 0.0 }; NB_COLONNES];
    let mut rangee_cour = [NoeudProj { sx: 0.0, sy: 0.0, val: 0.0 }; NB_COLONNES];
    let mut eclats: Vec<Disque> = Vec::with_capacity(32);

    // Deux passes : sol en bas (plafonné à 60 % gris acier), puis ciel en haut (jusqu'à 100 % blanc optique)
    for est_ciel in [false, true] {
        let dir = if est_ciel { -1.0_f32 } else { 1.0_f32 };
        let mult_ep = if est_ciel { 1.0_f32 } else { 0.88_f32 };

        for r in 0..nb_rangees {
            let u = (r as f32 + etat.decalage_z) / nb_rangees as f32;
            let prof = u.clamp(0.0, 1.0);
            let prof_lum = prof.powf(1.48);
            let z_cam = Z_LOIN * (1.0 - prof) + Z_PROCHE * prof;
            let echelle = focale / z_cam;

            let slot = (etat.tete + MAX_RANGEES - r) % MAX_RANGEES;
            let spectre = &etat.anneau[slot];

            // Projection de la rangée courante
            for (j, dst) in rangee_cour.iter_mut().enumerate() {
                let frac_x = j as f32 / (NB_COLONNES - 1) as f32;
                let x_monde = (frac_x * 2.0 - 1.0) * demi_x_monde;
                // Moduler légèrement le premier plan par l'impact temps réel sans casser la vague
                let val_base = spectre[j];
                let val = (val_base + beat_eff * 0.10 * prof * (0.4 + val_base)).clamp(0.0, 1.0);
                // Le relief s'élève depuis le plan vers l'horizon, formant un canyon acoustique lisible
                let y_monde = (hauteur_plan - val * gain_relief).max(0.20);

                *dst = NoeudProj {
                    sx: fuite_x + x_monde * echelle,
                    sy: fuite_y + dir * y_monde * echelle,
                    val,
                };
            }

            if prof_lum > 0.015 {
                let ep_base = (0.68 + 0.44 * prof) * mult_ep;

                // Arêtes transversales (le long de X)
                for paire in rangee_cour.windows(2) {
                    let a = paire[0];
                    let b = paire[1];
                    let val_seg = 0.5 * (a.val + b.val);
                    let col = couleur_segment(c, est_ciel, prof_lum, val_seg, dyn_lum, beat_eff);
                    if col.0[3] > 2 {
                        if let Some((x0, y0, x1, y1)) = clipper_segment(a.sx, a.sy, b.sx, b.sy, z) {
                            ligne(img, rep, x0, y0, x1, y1, col, ep_base);
                        }
                    }
                }

                // Arêtes longitudinales (de la rangée précédente vers la courante, fuyant vers l'horizon)
                if r > 0 {
                    let prof_moy = ((r as f32 - 0.5 + etat.decalage_z) / nb_rangees as f32)
                        .clamp(0.0, 1.0)
                        .powf(1.48);
                    let ep_long = ep_base * 0.90;
                    for (&a, &b) in rangee_prec.iter().zip(rangee_cour.iter()) {
                        let val_seg = 0.5 * (a.val + b.val);
                        let col = couleur_segment(c, est_ciel, prof_moy, val_seg, dyn_lum, beat_eff);
                        if col.0[3] > 2 {
                            if let Some((x0, y0, x1, y1)) = clipper_segment(a.sx, a.sy, b.sx, b.sy, z) {
                                ligne(img, rep, x0, y0, x1, y1, col, ep_long);
                            }
                        }
                    }
                }

                // Minuscules éclats optiques nets sur les plus hautes crêtes du ciel au premier plan
                if est_ciel && theme.budget != BudgetGraphique::Sobre && prof > 0.42 {
                    let seuil_eclat = (0.68 - 0.10 * etat.aigus).clamp(0.56, 0.70);
                    for p in &rangee_cour {
                        if p.val > seuil_eclat
                            && p.sx >= z.x + 2.0
                            && p.sx <= z.droite() - 2.0
                            && p.sy >= z.y + 2.0
                            && p.sy <= z.bas() - 2.0
                        {
                            let force = ((p.val - seuil_eclat) / (1.0 - seuil_eclat)).clamp(0.0, 1.0) * prof;
                            let col_pt = match c.palette {
                                PaletteVisu::Accent | PaletteVisu::Duo | PaletteVisu::Gradient => {
                                    melanger(c.primaire, c.crete, 0.55)
                                }
                                _ => c.crete,
                            }
                            .alpha((0.28 + 0.62 * force).clamp(0.0, 0.92));
                            let r_pt = 1.0 + 0.75 * force;
                            eclats.push(Disque::plein([p.sx, p.sy], r_pt, col_pt, rep));
                        }
                    }
                }
            }

            rangee_prec = rangee_cour;
        }
    }

    if !eclats.is_empty() {
        img.disques(&eclats, c.melange());
    }

    if z.l >= 140.0 && z.h >= 72.0 {
        texte(
            toile,
            img,
            rep,
            "[ GRILLE 3D ]",
            &theme.police_mono,
            9.0,
            600.0,
            z.x + 10.0,
            z.y + 8.0,
            c.secondaire.alpha(0.62),
            densite,
        );
    }
}
