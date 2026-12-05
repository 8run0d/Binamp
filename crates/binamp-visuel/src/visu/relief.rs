//! Visualisation « Relief » : nappe topographique spectrale en perspective cavalière.
//! Un anneau circulaire conserve les 28 derniers profils spectraux (48 points par ligne),
//! dessinés de l'horizon vers le premier plan avec occlusion par trapèzes convexes.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BANDES};
use toile::{Disque, Image, Toile};

const NB_LIGNES: usize = 28;
const NB_POINTS: usize = 48;
/// Cadence d'empilement des coupes dans l'anneau (secondes entre deux lignes).
const PAS_EMPILEMENT: f32 = 1.0 / 20.0;

/// Mémoire circulaire des 28 dernières coupes spectrales (48 points chacune).
#[derive(Clone, Debug)]
pub struct EtatRelief {
    anneau: [[f32; NB_POINTS]; NB_LIGNES],
    courante: [f32; NB_POINTS],
    tete: usize,
    accumulateur: f32,
    energie: f32,
}

impl Default for EtatRelief {
    fn default() -> Self {
        Self {
            anneau: [[0.0; NB_POINTS]; NB_LIGNES],
            courante: [0.0; NB_POINTS],
            tete: 0,
            accumulateur: 0.0,
            energie: 0.0,
        }
    }
}

impl EtatRelief {
    /// Met à jour le profil courant et empile une nouvelle ligne dans l'anneau à cadence régulière.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt_s = dt.clamp(0.0, 0.1);
        let rms = ((trame.rms_g + trame.rms_d) * 0.5).clamp(0.0, 1.0);
        self.energie += (rms - self.energie) * (1.0 - (-dt_s * 10.0).exp());

        let profil = echantillonner_profil(&trame.bandes);
        let a_monte = 1.0 - (-dt_s * 24.0).exp();
        let a_descend = 1.0 - (-dt_s * 10.0).exp();
        for (dst, &cible) in self.courante.iter_mut().zip(profil.iter()) {
            let a = if cible > *dst { a_monte } else { a_descend };
            *dst = (*dst + (cible - *dst) * a).clamp(0.0, 1.0);
        }

        self.accumulateur += dt_s;
        if self.accumulateur >= PAS_EMPILEMENT {
            let pas = (self.accumulateur / PAS_EMPILEMENT).floor().min(3.0) as usize;
            self.accumulateur -= pas as f32 * PAS_EMPILEMENT;
            for _ in 0..pas {
                self.tete = (self.tete + 1) % NB_LIGNES;
                self.anneau[self.tete] = self.courante;
            }
        }
    }
}

/// Rééchantillonne les 64 bandes sur 48 points avec lissage spatial léger et amortissement aux bords.
fn echantillonner_profil(bandes: &[f32; NB_BANDES]) -> [f32; NB_POINTS] {
    let mut brut = [0.0_f32; NB_POINTS];
    for (i, dst) in brut.iter_mut().enumerate() {
        let u = i as f32 / (NB_POINTS - 1) as f32;
        let pos = u * (NB_BANDES - 1) as f32;
        let idx0 = (pos.floor() as usize).min(NB_BANDES - 1);
        let idx1 = (idx0 + 1).min(NB_BANDES - 1);
        let frac = pos - idx0 as f32;
        let val = bandes[idx0] * (1.0 - frac) + bandes[idx1] * frac;

        // Flancs abaissés aux extrémités pour poser proprement la nappe sur son plan de base
        let d_bord = (u * 2.0 - 1.0).abs();
        let fenetre = (1.0 - d_bord.powf(3.4)).clamp(0.06, 1.0);
        *dst = (val * fenetre).clamp(0.0, 1.0);
    }

    // Lissage 3 points [0.2, 0.6, 0.2] pour une silhouette topographique nette
    let mut lisse = [0.0_f32; NB_POINTS];
    for i in 0..NB_POINTS {
        let g = if i > 0 { brut[i - 1] } else { brut[0] };
        let c = brut[i];
        let d = if i + 1 < NB_POINTS { brut[i + 1] } else { brut[NB_POINTS - 1] };
        lisse[i] = (0.20 * g + 0.60 * c + 0.20 * d).clamp(0.0, 1.0);
    }
    lisse
}

/// Peint la nappe topographique du fond horizon vers le premier plan avec occlusion propre.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    _trame: &TrameAnalyse,
    etat: &mut EtatRelief,
    densite: f32,
) {
    rect(img, rep, z, c.fond);
    if z.l < 32.0 || z.h < 32.0 {
        return;
    }

    let nb_visibles: usize = match theme.budget {
        BudgetGraphique::Sobre => 16,
        BudgetGraphique::Equilibre => 22,
        BudgetGraphique::Riche => NB_LIGNES,
    };

    let y_horizon = z.y + z.h * 0.20;
    let y_avant = z.bas() - (z.h * 0.10).clamp(12.0, 28.0);
    let y_occl_bas = z.bas() - 1.0;
    let cx = z.x + z.l * 0.5;
    let largeur_avant = (z.l - 24.0).max(16.0);
    let largeur_horizon = largeur_avant * 0.62;
    let decalage_cavalier = z.l * 0.035;

    // Ligne d'horizon et rails latéraux de perspective
    let x_hg = cx - largeur_horizon * 0.5 + decalage_cavalier;
    let x_hd = cx + largeur_horizon * 0.5 + decalage_cavalier;
    let x_ag = cx - largeur_avant * 0.5 - decalage_cavalier * 0.35;
    let x_ad = cx + largeur_avant * 0.5 - decalage_cavalier * 0.35;
    ligne(
        img,
        rep,
        x_hg,
        y_horizon,
        x_hd,
        y_horizon,
        c.grille.alpha(if c.clair { 0.85 } else { 0.70 }),
        1.0,
    );
    if theme.budget != BudgetGraphique::Sobre {
        let a_rail = if c.clair { 0.62 } else { 0.42 };
        ligne(img, rep, x_hg, y_horizon, x_ag, y_avant, c.grille.alpha(a_rail), 1.0);
        ligne(img, rep, x_hd, y_horizon, x_ad, y_avant, c.grille.alpha(a_rail), 1.0);
        // Repère médian en profondeur
        ligne(
            img,
            rep,
            cx + decalage_cavalier,
            y_horizon,
            cx - decalage_cavalier * 0.35,
            y_avant,
            c.grille.alpha(if c.clair { 0.45 } else { 0.28 }),
            1.0,
        );
    }

    let halos_cretes = theme.budget == BudgetGraphique::Riche
        || (theme.budget == BudgetGraphique::Equilibre && c.palette == PaletteVisu::HaloRealiste);

    let mut xs = [0.0_f32; NB_POINTS];
    let mut ys = [0.0_f32; NB_POINTS];

    // Tracé strict de l'arrière (ligne la plus ancienne) vers l'avant (ligne courante)
    for rang in 0..nb_visibles {
        let prof = if nb_visibles > 1 {
            rang as f32 / (nb_visibles - 1) as f32
        } else {
            1.0
        };
        let p_persp = prof.powf(1.32);

        // Sélection du profil : la toute dernière ligne lit la trame courante pour une latence nulle
        let profil: &[f32; NB_POINTS] = if rang + 1 == nb_visibles {
            &etat.courante
        } else {
            let age_norm = 1.0 - prof;
            let age_anneau = ((age_norm * (NB_LIGNES - 1) as f32).round() as usize).min(NB_LIGNES - 1);
            let idx = (etat.tete + NB_LIGNES - age_anneau) % NB_LIGNES;
            &etat.anneau[idx]
        };

        let y_plan = y_horizon + (y_avant - y_horizon) * p_persp;
        let largeur_ligne = largeur_horizon + (largeur_avant - largeur_horizon) * p_persp;
        let x_centre = cx + decalage_cavalier * (1.0 - 1.35 * p_persp);
        let x_gauche = x_centre - largeur_ligne * 0.5;
        let h_max = z.h * (0.20 + 0.17 * p_persp);

        for i in 0..NB_POINTS {
            let u = i as f32 / (NB_POINTS - 1) as f32;
            xs[i] = x_gauche + u * largeur_ligne;
            let elev = profil[i] * h_max;
            ys[i] = (y_plan - elev).max(z.y + 6.0);
        }

        // 1. Occlusion par trapèzes convexes jointifs de la couleur du fond
        for i in 0..(NB_POINTS - 1) {
            let x0 = xs[i];
            let y0 = ys[i];
            let x1 = xs[i + 1];
            let y1 = ys[i + 1];
            // Légère extension horizontale pour éviter toute fente de lissage entre trapèzes voisins
            let (x1_occ, y1_occ) = if i + 2 < NB_POINTS {
                let dx = (x1 - x0).max(0.5);
                let pente = (y1 - y0) / dx;
                (x1 + 0.45, (y1 + pente * 0.45).min(y_occl_bas - 0.5))
            } else {
                (x1, y1)
            };
            if (y_occl_bas - y0) > 0.5 || (y_occl_bas - y1_occ) > 0.5 {
                img.polygone(
                    rep,
                    &[
                        [x0, y0, 0.0],
                        [x1_occ, y1_occ, 0.0],
                        [x1_occ, y_occl_bas, 0.0],
                        [x0, y_occl_bas, 0.0],
                    ],
                    c.fond,
                );
            }
        }

        // 2. Trait de crête optique sec, atténué dans le noir à l'horizon et brillant devant
        let lum_prof = 0.14 + 0.86 * prof.powf(1.35);
        let ep_base = 0.65 + 0.65 * prof;

        for i in 0..(NB_POINTS - 1) {
            let v_seg = 0.5 * (profil[i] + profil[i + 1]);
            let col_rampe = if c.palette == PaletteVisu::Accent {
                if v_seg > 0.62 && prof > 0.55 {
                    melanger(c.crete, c.primaire, ((v_seg - 0.62) / 0.38).clamp(0.0, 1.0))
                } else {
                    melanger(c.fond, c.crete, (0.28 + 0.72 * v_seg * v_seg).clamp(0.0, 1.0))
                }
            } else {
                c.rampe((0.18 + 0.82 * v_seg).clamp(0.0, 1.0))
            };
            let col = melanger(c.fond, col_rampe, lum_prof * (0.35 + 0.65 * v_seg))
                .alpha((0.28 + 0.72 * prof).clamp(0.0, 1.0));
            let ep = ep_base + 0.35 * v_seg * prof;
            ligne(img, rep, xs[i], ys[i], xs[i + 1], ys[i + 1], col, ep);
        }

        // 3. Micro-étincelle nette sur les crêtes de premier plan (aucun halo néon flou)
        if halos_cretes && rang + 2 >= nb_visibles {
            let poids_avant = 1.0 - (nb_visibles - 1 - rang) as f32 * 0.40;
            for i in 1..(NB_POINTS - 1) {
                let v = profil[i];
                if v > 0.68 && v >= profil[i - 1] && v >= profil[i + 1] {
                    let col_pt = c.crete.alpha(0.55 * v * poids_avant);
                    img.disque(Disque::plein([xs[i], ys[i]], 1.4, col_pt, rep), c.melange());
                }
            }
        }
    }

    // Repères de télémétrie et fréquences en pied
    if z.l >= 180.0 && z.h >= 96.0 {
        let col_txt = c.secondaire.alpha(0.62);
        texte(
            toile,
            img,
            rep,
            "[RELIEF]",
            &theme.police_mono,
            9.0,
            600.0,
            z.x + 10.0,
            z.y + 8.0,
            col_txt,
            densite,
        );
        let y_pied = z.bas() - 13.0;
        texte(toile, img, rep, "24Hz", &theme.police_mono, 8.5, 500.0, x_ag, y_pied, col_txt, densite);
        texte(
            toile,
            img,
            rep,
            "1kHz",
            &theme.police_mono,
            8.5,
            500.0,
            cx - 12.0,
            y_pied,
            col_txt,
            densite,
        );
        texte(
            toile,
            img,
            rep,
            "20kHz",
            &theme.police_mono,
            8.5,
            500.0,
            (x_ad - 30.0).max(x_ag + 60.0),
            y_pied,
            col_txt,
            densite,
        );
    }
}
