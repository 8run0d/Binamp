//! Visualisation « Polygones » : polygones réguliers concentriques dont le nombre de côtés et la
//! rotation répondent à la dynamique audio, avec persistance lumineuse multi-images, loi radiale
//! inverse (`1 / r`) et montée chromatique sur les anneaux extérieurs.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BANDES};
use std::f32::consts::{FRAC_PI_2, TAU};
use toile::{Couleur, Disque, Image, Melange, Toile};

const MAX_ANNEAUX: usize = 20;
const NB_HISTO: usize = 4;
const CADENCE_HISTO: f32 = 0.038;
const MAX_SOMMETS: usize = 10;

/// Instantané géométrique conservé pour la traînée de rémanence multi-images.
#[derive(Clone, Copy, Debug)]
struct InstantanePolygones {
    rotation: f32,
    cotes: f32,
    rayon_pulse: f32,
    energie: f32,
    beat: f32,
    bandes: [f32; MAX_ANNEAUX],
}

impl Default for InstantanePolygones {
    fn default() -> Self {
        let mut bandes = [0.0_f32; MAX_ANNEAUX];
        for (i, b) in bandes.iter_mut().enumerate() {
            let r = i as f32 / (MAX_ANNEAUX - 1) as f32;
            *b = 0.16 * (1.0 - r * 0.45);
        }
        Self {
            rotation: 0.0,
            cotes: 3.15,
            rayon_pulse: 0.14,
            energie: 0.22,
            beat: 0.0,
            bandes,
        }
    }
}

/// État persistant des polygones concentriques et de leur historique de rémanence.
#[derive(Clone, Debug)]
pub struct EtatPolygones {
    rotation: f32,
    vitesse_rot: f32,
    cotes: f32,
    energie: f32,
    basses: f32,
    beat: f32,
    rayon_pulse: f32,
    bandes: [f32; MAX_ANNEAUX],
    historique: [InstantanePolygones; NB_HISTO],
    tete_histo: usize,
    accum_histo: f32,
}

impl Default for EtatPolygones {
    fn default() -> Self {
        let base = InstantanePolygones::default();
        let mut historique = [base; NB_HISTO];
        for (k, snap) in historique.iter_mut().enumerate() {
            let recul = (NB_HISTO - 1 - k) as f32;
            snap.rotation = -recul * 0.035;
            snap.rayon_pulse = (base.rayon_pulse - recul * 0.012).max(0.05);
        }

        Self {
            rotation: 0.0,
            vitesse_rot: 0.02,
            cotes: base.cotes,
            energie: base.energie,
            basses: 0.18,
            beat: 0.0,
            rayon_pulse: base.rayon_pulse,
            bandes: base.bandes,
            historique,
            tete_histo: NB_HISTO - 1,
            accum_histo: 0.0,
        }
    }
}

impl EtatPolygones {
    /// Met à jour le nombre de côtés, la rotation, la pulsation radiale et la mémoire des 4 instantanés.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt_s = dt.clamp(0.0, 0.08);

        let e_cible = trame.energie_moyenne.clamp(0.0, 1.0);
        let taux_e = if e_cible > self.energie { 14.0 } else { 5.0 };
        self.energie += (e_cible - self.energie) * (1.0 - (-dt_s * taux_e).exp());

        let b_cible = trame.energie_basses.clamp(0.0, 1.0);
        let taux_b = if b_cible > self.basses { 18.0 } else { 6.0 };
        self.basses += (b_cible - self.basses) * (1.0 - (-dt_s * taux_b).exp());

        let beat_cible = trame.beat_pulse.clamp(0.0, 1.0);
        let taux_beat = if beat_cible > self.beat { 28.0 } else { 7.2 };
        self.beat += (beat_cible - self.beat) * (1.0 - (-dt_s * taux_beat).exp());

        // Transition fluide du nombre de côtés : 3 triangles au calme jusqu'à 8..10 sur les forts
        let e_cotes = ((self.energie - 0.12) / 0.88).clamp(0.0, 1.0);
        let cotes_cible = (3.0 + e_cotes.powf(0.92) * 6.4 + self.beat * 0.65).clamp(3.0, 10.0);
        let liss_cotes = 1.0 - (-dt_s * 3.6).exp();
        self.cotes += (cotes_cible - self.cotes) * liss_cotes;

        // Rotation quasi nulle au calme, vive sur les crêtes (energie_moyenne > 0.32)
        if self.energie <= 0.32 {
            let frein = (0.76_f32).powf(dt_s * 60.0);
            self.vitesse_rot *= frein;
            let derive_calme = 0.035 * (self.energie / 0.32);
            self.vitesse_rot += (derive_calme - self.vitesse_rot) * (1.0 - (-dt_s * 3.5).exp());
        } else {
            let exces = ((self.energie - 0.32) / 0.68).clamp(0.0, 1.0);
            let accel = exces * 4.8 + self.beat * 5.6;
            self.vitesse_rot += accel * dt_s;
            let amort = (0.93_f32).powf(dt_s * 60.0);
            self.vitesse_rot = (self.vitesse_rot * amort).clamp(0.0, 3.8);
        }
        self.rotation = (self.rotation + self.vitesse_rot * dt_s).rem_euclid(TAU);

        let pulse_cible = (self.basses * 0.55 + self.beat * 0.55 + self.energie * 0.25).clamp(0.0, 1.2);
        let taux_p = if pulse_cible > self.rayon_pulse { 20.0 } else { 6.5 };
        self.rayon_pulse += (pulse_cible - self.rayon_pulse) * (1.0 - (-dt_s * taux_p).exp());

        // Répartition spectrale du centre (basses) vers l'extérieur (médiums et aigus)
        let liss_m = 1.0 - (-dt_s * 18.0).exp();
        let liss_d = 1.0 - (-dt_s * 7.0).exp();
        for (i, dst) in self.bandes.iter_mut().enumerate() {
            let ratio = i as f32 / (MAX_ANNEAUX - 1) as f32;
            let idx = ((ratio * (NB_BANDES - 1) as f32).round() as usize).min(NB_BANDES - 1);
            let cible = (trame.bandes[idx] * 0.80 + trame.pics[idx] * 0.20).clamp(0.0, 1.0);
            let a = if cible > *dst { liss_m } else { liss_d };
            *dst = (*dst + (cible - *dst) * a).clamp(0.0, 1.0);
        }

        // Capture cadencée des 4 instantanés pour une rémanence régulière à 30, 60 ou 120 Hz
        self.accum_histo += dt_s;
        if self.accum_histo >= CADENCE_HISTO {
            self.accum_histo = (self.accum_histo - CADENCE_HISTO).min(CADENCE_HISTO);
            self.tete_histo = (self.tete_histo + 1) % NB_HISTO;
            self.historique[self.tete_histo] = self.instantane_courant();
        }
    }

    #[inline]
    fn instantane_courant(&self) -> InstantanePolygones {
        InstantanePolygones {
            rotation: self.rotation,
            cotes: self.cotes,
            rayon_pulse: self.rayon_pulse,
            energie: self.energie,
            beat: self.beat,
            bandes: self.bandes,
        }
    }
}

/// Coupe un segment 2D au rectangle `z` (Liang-Barsky) afin qu'aucun anneau ne déborde.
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

/// Calcule les sommets d'un polygone à nombre de côtés continu `cotes` (`3.0..=10.0`), en dépliant
/// progressivement le sommet suivant sans saut géométrique.
fn sommets_polygone(
    cx: f32,
    cy: f32,
    rayon: f32,
    cotes: f32,
    angle_depart: f32,
    sortie: &mut [[f32; 2]; MAX_SOMMETS],
) -> usize {
    let c_clamp = cotes.clamp(3.0, MAX_SOMMETS as f32);
    let n_bas = (c_clamp.floor() as usize).clamp(3, MAX_SOMMETS);
    let frac = (c_clamp - n_bas as f32).clamp(0.0, 1.0);
    let n_haut = if frac > 0.01 && n_bas < MAX_SOMMETS {
        n_bas + 1
    } else {
        n_bas
    };

    for (k, dst) in sortie.iter_mut().take(n_haut).enumerate() {
        let ang = if n_haut == n_bas {
            TAU * (k as f32 / n_bas as f32)
        } else {
            let a_bas = TAU * (k.min(n_bas) as f32 / n_bas as f32);
            let a_haut = TAU * (k as f32 / n_haut as f32);
            a_bas + (a_haut - a_bas) * frac
        };
        let theta = angle_depart + ang;
        let (s, c) = theta.sin_cos();
        *dst = [cx + c * rayon, cy + s * rayon];
    }
    n_haut
}

/// Couleur d'un anneau selon la loi radiale inverse et la montée d'accent sur les anneaux externes.
#[inline]
fn couleur_anneau(
    c: &CouleursVisu,
    ratio: f32,
    rayon_norm: f32,
    energie: f32,
    beat: f32,
    poids_couche: f32,
) -> Couleur {
    // Loi radiale inverse : le cœur brûle en blanc pur, les grands anneaux s'estompent
    let a_radial = (0.28 / rayon_norm).clamp(0.14, 1.0);

    // Assombrissement réel au calme, embrasement sec au-dessus du seuil d'énergie
    let dyn_lum = if energie < 0.24 {
        0.30 + (energie / 0.24) * 0.30
    } else {
        (0.60 + ((energie - 0.24) / 0.76) * 0.40 + beat * 0.24).clamp(0.60, 1.15)
    };

    let alpha = (a_radial * dyn_lum * poids_couche).clamp(0.0, 1.0);
    if alpha <= 0.015 {
        return Couleur::TRANSPARENT;
    }

    let neutre = if c.clair {
        c.crete
    } else {
        Couleur([255, 255, 255, 255])
    };
    // Le centre reste toujours optique neutre pur ; l'accent monte vers les anneaux externes sur les pics
    let masque_centre = ((ratio - 0.10) / 0.90).clamp(0.0, 1.0);
    let poids_accent = if energie < 0.26 {
        (masque_centre * 0.16).clamp(0.0, 0.14)
    } else {
        let e_pic = ((energie - 0.26) / 0.74).clamp(0.0, 1.0);
        (masque_centre * (0.48 + 0.36 * e_pic) + e_pic * 0.18 + beat * 0.16 * masque_centre)
            .clamp(0.0, 0.88)
    };

    let teinte = match c.palette {
        PaletteVisu::Accent => melanger(neutre, c.primaire, poids_accent),
        PaletteVisu::Monochrome => melanger(neutre, c.secondaire.alpha(1.0), masque_centre * 0.50),
        PaletteVisu::NoirEtBlanc => neutre,
        PaletteVisu::Duo => {
            let cible = melanger(c.secondaire.alpha(1.0), c.primaire, ratio);
            melanger(neutre, cible, poids_accent * 0.92)
        }
        PaletteVisu::Gradient => melanger(neutre, c.rampe(0.32 + 0.68 * ratio), poids_accent),
        PaletteVisu::HaloRealiste => {
            let cible = melanger(c.primaire.alpha(1.0), c.secondaire.alpha(1.0), ratio);
            melanger(neutre, cible, poids_accent * 0.85)
        }
    };

    teinte.alpha(alpha)
}

/// Peint un fond habité (noir profond en sombre, papier teinté doux en clair).
fn peindre_fond_profond(img: &mut Image, rep: u32, z: Zone, c: &CouleursVisu, energie: f32) {
    if c.clair {
        rect(img, rep, z, c.fond);
        if c.palette == PaletteVisu::NoirEtBlanc {
            return;
        }
        let [cx, cy] = z.centre();
        let r_fond = z.l.min(z.h) * 0.56;
        let [fr, fg, fb, _] = c.fond.0;
        let d = 4.0 + 3.0 * energie.clamp(0.0, 1.0);
        let col_centre = Couleur([
            (fr as f32 + d).clamp(200.0, 230.0).round() as u8,
            (fg as f32 + d).clamp(196.0, 226.0).round() as u8,
            (fb as f32 + d).clamp(188.0, 220.0).round() as u8,
            255,
        ]);
        let halo_fond = Disque::plein([cx, cy], r_fond, col_centre, rep).degrade(
            col_centre,
            Couleur::TRANSPARENT,
            [0.0, 0.0],
            1.9,
        );
        img.disque(halo_fond, Melange::Normal);
        return;
    }

    let fond = match c.palette {
        PaletteVisu::NoirEtBlanc => Couleur([0, 0, 0, 255]),
        _ => Couleur([2, 2, 4, 255]),
    };
    rect(img, rep, z, fond);

    if c.palette == PaletteVisu::NoirEtBlanc {
        return;
    }

    let [cx, cy] = z.centre();
    let r_fond = z.l.min(z.h) * 0.56;
    let lum = (7.0 + 5.0 * energie.clamp(0.0, 1.0)).round() as u8;
    let halo_fond = Disque::plein([cx, cy], r_fond, Couleur([lum, lum, lum.saturating_add(3), 255]), rep)
        .degrade(
            Couleur([lum, lum, lum.saturating_add(3), 255]),
            Couleur::TRANSPARENT,
            [0.0, 0.0],
            1.9,
        );
    img.disque(halo_fond, Melange::Normal);
}

/// Peint la famille de polygones concentriques, leur traînée de rémanence et les sommets centraux.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    _trame: &TrameAnalyse,
    etat: &mut EtatPolygones,
    densite: f32,
) {
    if z.l < 28.0 || z.h < 28.0 {
        rect(img, rep, z, if c.clair { c.fond } else { Couleur([0, 0, 0, 255]) });
        return;
    }

    peindre_fond_profond(img, rep, z, c, etat.energie);

    let [cx, cy] = z.centre();
    let cote = z.l.min(z.h);
    let rayon_max = cote * 0.47;
    let rayon_min = (rayon_max * 0.068).max(5.5);

    let nb_anneaux: usize = match theme.budget {
        BudgetGraphique::Sobre => 14,
        BudgetGraphique::Equilibre => 17,
        BudgetGraphique::Riche => MAX_ANNEAUX,
    };

    // Ordre des couches : des instantanés anciens (α × 0.14) jusqu'au courant (α × 1.0)
    let couches_histo: &[(usize, f32)] = match theme.budget {
        BudgetGraphique::Sobre => &[(0, 0.14), (2, 0.34)],
        BudgetGraphique::Equilibre => &[(0, 0.14), (1, 0.26), (3, 0.48)],
        BudgetGraphique::Riche => &[(0, 0.14), (1, 0.24), (2, 0.38), (3, 0.56)],
    };

    let courant = etat.instantane_courant();
    let mut sommets = [[0.0_f32; 2]; MAX_SOMMETS];
    let mut points_centre: Vec<Disque> = Vec::with_capacity(48);

    // 1. Passes de rémanence (des plus anciennes vers la plus récente)
    for &(age_idx, poids) in couches_histo {
        let slot = (etat.tete_histo + 1 + age_idx) % NB_HISTO;
        let snap = &etat.historique[slot];
        tracer_instantane(
            img,
            rep,
            c,
            z,
            cx,
            cy,
            rayon_min,
            rayon_max,
            nb_anneaux,
            snap,
            poids,
            false,
            &mut sommets,
            &mut points_centre,
        );
    }

    // 2. Passe courante nette (α × 1.0) avec collecte des sommets centraux additifs
    tracer_instantane(
        img,
        rep,
        c,
        z,
        cx,
        cy,
        rayon_min,
        rayon_max,
        nb_anneaux,
        &courant,
        1.0,
        true,
        &mut sommets,
        &mut points_centre,
    );

    // Minuscules points de sommets nets au centre
    if etat.energie > 0.08 || etat.beat > 0.05 {
        let a_coeur = (0.28 + 0.52 * etat.energie + 0.35 * etat.beat).clamp(0.0, 0.95);
        let r_coeur = 1.25 + 0.95 * etat.beat;
        let col_coeur = if c.clair { c.crete } else { Couleur([255, 255, 255, 255]) };
        points_centre.push(Disque::plein(
            [cx, cy],
            r_coeur,
            col_coeur.alpha(a_coeur),
            rep,
        ));
    }
    if !points_centre.is_empty() {
        img.disques(&points_centre, c.melange());
    }

    if z.l >= 140.0 && z.h >= 72.0 {
        texte(
            toile,
            img,
            rep,
            "[ POLYGONES ]",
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

/// Dessine l'ensemble des anneaux concentriques d'un instantané (fantôme de traînée ou courant).
#[allow(clippy::too_many_arguments)]
fn tracer_instantane(
    img: &mut Image,
    rep: u32,
    c: &CouleursVisu,
    z: Zone,
    cx: f32,
    cy: f32,
    rayon_min: f32,
    rayon_max: f32,
    nb_anneaux: usize,
    snap: &InstantanePolygones,
    poids_couche: f32,
    est_courant: bool,
    sommets: &mut [[f32; 2]; MAX_SOMMETS],
    points_centre: &mut Vec<Disque>,
) {
    let expansion = 0.68 + 0.32 * snap.energie + 0.16 * snap.rayon_pulse;
    let torsion = 0.05 + 0.24 * snap.energie + 0.14 * snap.beat;
    let echelle_ep = if est_courant { 1.0_f32 } else { 0.84_f32 };

    // Tracé de l'extérieur vers l'intérieur pour que le cœur blanc brûle par-dessus les grands anneaux
    for i in (0..nb_anneaux).rev() {
        let ratio = if nb_anneaux > 1 {
            i as f32 / (nb_anneaux - 1) as f32
        } else {
            0.0
        };
        let idx_bande = ((ratio * (MAX_ANNEAUX - 1) as f32).round() as usize).min(MAX_ANNEAUX - 1);
        let e_bande = snap.bandes[idx_bande];

        let rayon_base = rayon_min + ratio * (rayon_max - rayon_min) * expansion;
        let rayon = (rayon_base + e_bande * rayon_max * 0.08 * (0.22 + ratio)).min(rayon_max * 1.15);
        let rayon_norm = (rayon / rayon_max).clamp(0.05, 1.15);

        let col = couleur_anneau(c, ratio, rayon_norm, snap.energie, snap.beat, poids_couche);
        if col.0[3] <= 2 {
            continue;
        }

        // Petits polygones du centre à 1.1 px, anneaux externes affinés vers 0.72 px
        let ep = (1.10 - 0.36 * ratio + 0.12 * snap.beat * (1.0 - ratio)) * echelle_ep;
        let cotes_anneau = if snap.energie < 0.24 {
            snap.cotes
        } else {
            (snap.cotes + e_bande * 1.35 * snap.energie).clamp(3.0, MAX_SOMMETS as f32)
        };
        let angle = -FRAC_PI_2 + snap.rotation + ratio * torsion;

        let n = sommets_polygone(cx, cy, rayon, cotes_anneau, angle, sommets);
        for k in 0..n {
            let a = sommets[k];
            let b = sommets[(k + 1) % n];
            if let Some((x0, y0, x1, y1)) = clipper_segment(a[0], a[1], b[0], b[1], z) {
                ligne(img, rep, x0, y0, x1, y1, col, ep);
            }
        }

        // Points de sommets nets en mélange additif sur les anneaux intérieurs de la passe courante
        if est_courant && i < 5 {
            let prox_centre = 1.0 - (i as f32 / 5.0);
            let a_pt = (prox_centre * (0.34 + 0.54 * snap.energie + 0.32 * snap.beat)).clamp(0.0, 0.92);
            if a_pt > 0.06 {
                let r_pt = 0.95 + 0.75 * prox_centre + 0.35 * snap.beat;
                let col_pt = (if c.clair { c.crete } else { Couleur([255, 255, 255, 255]) }).alpha(a_pt);
                for &pt in sommets.iter().take(n) {
                    if pt[0] >= z.x + 1.0
                        && pt[0] <= z.droite() - 1.0
                        && pt[1] >= z.y + 1.0
                        && pt[1] <= z.bas() - 1.0
                    {
                        points_centre.push(Disque::plein(pt, r_pt, col_pt, rep));
                    }
                }
            }
        }
    }
}
