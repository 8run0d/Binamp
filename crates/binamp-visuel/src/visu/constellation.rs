//! Visualisation « Constellation » : spirale vivante émettant des nœuds sur un rayon oscillant,
//! reliés entre eux par un fin maillage optique dont les croisements s'illuminent en addition
//! lumineuse, avec respiration de zoom pilotée par les basses et les impacts.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::TrameAnalyse;
use std::collections::VecDeque;
use toile::{Couleur, Disque, Image, Toile};

const MAX_POINTS: usize = 180;
const RAYON_MIN: f32 = 0.14;
const RAYON_MAX: f32 = 0.86;
const DUREE_VIE_S: f32 = 3.0;
const CADENCE_EMISSION_HZ: f32 = 60.0;
const PAS_ANGLE_RAD: f32 = 1.0;

/// Nœud émis le long de la spirale en coordonnées normalisées centrées (`-1..1`).
#[derive(Clone, Copy, Debug)]
struct PointSpirale {
    nx: f32,
    ny: f32,
    age: f32,
    energie_naissance: f32,
}

/// État persistant de la spirale Constellation.
#[derive(Clone, Debug)]
pub struct EtatConstellation {
    points: VecDeque<PointSpirale>,
    rayon_emission: f32,
    rayon_monte: bool,
    compteur_emission: u64,
    accum_emission: f32,
    phase_fond: f32,
    basses_lisse: f32,
    energie_lisse: f32,
    beat_lisse: f32,
    zoom_lisse: f32,
}

impl Default for EtatConstellation {
    fn default() -> Self {
        let mut etat = Self {
            points: VecDeque::with_capacity(MAX_POINTS),
            rayon_emission: RAYON_MIN,
            rayon_monte: true,
            compteur_emission: 0,
            accum_emission: 0.0,
            phase_fond: 0.0,
            basses_lisse: 0.24,
            energie_lisse: 0.26,
            beat_lisse: 0.10,
            zoom_lisse: 0.94,
        };

        // Pré-chauffage sur 130 pas pour une spirale déjà étoffée dès l'image 0
        let dt = 1.0 / 60.0;
        for pas in 0..130 {
            let t = pas as f32 * dt;
            let respiration = 0.20 + 0.14 * (t * 1.4).sin().abs();
            etat.integrer_pas(dt, respiration, respiration, 0.0);
        }
        etat
    }
}

impl EtatConstellation {
    /// Fait évoluer la spirale, la file circulaire de nœuds et le pompage de zoom sur les basses.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt = dt.clamp(0.001, 0.05);
        let basses = trame.energie_basses.clamp(0.0, 1.0);
        let energie = trame.energie_moyenne.clamp(0.0, 1.0);
        let beat = trame.beat_pulse.clamp(0.0, 1.0);
        self.integrer_pas(dt, basses, energie, beat);
    }

    fn integrer_pas(&mut self, dt: f32, basses: f32, energie: f32, beat: f32) {
        let a_monte = 1.0 - (-dt * 18.0).exp();
        let a_desc = 1.0 - (-dt * 6.5).exp();

        let taux_b = if basses > self.basses_lisse { a_monte } else { a_desc };
        self.basses_lisse += (basses - self.basses_lisse) * taux_b;

        let taux_e = if energie > self.energie_lisse { a_monte } else { a_desc };
        self.energie_lisse += (energie - self.energie_lisse) * taux_e;

        let taux_p = if beat > self.beat_lisse {
            1.0 - (-dt * 28.0).exp()
        } else {
            1.0 - (-dt * 8.0).exp()
        };
        self.beat_lisse += (beat - self.beat_lisse) * taux_p;

        // Pompage de zoom sur les basses et transitoires
        let zoom_cible = (0.85 + 0.24 * self.basses_lisse + 0.15 * self.beat_lisse).clamp(0.82, 1.26);
        let a_zoom = 1.0 - (-dt * 11.0).exp();
        self.zoom_lisse += (zoom_cible - self.zoom_lisse) * a_zoom;

        self.phase_fond += dt * (0.28 + 0.55 * self.energie_lisse);
        if self.phase_fond > 10_000.0 {
            self.phase_fond -= 10_000.0;
        }

        // Vieillissement progressif des nœuds existants
        let vieillissement = dt / DUREE_VIE_S;
        for pt in &mut self.points {
            pt.age += vieillissement;
        }
        while self.points.front().is_some_and(|p| p.age >= 1.0) {
            self.points.pop_front();
        }

        // Oscillation continue du rayon d'émission
        let vitesse_rayon = 0.29 + 0.16 * self.energie_lisse + 0.10 * self.beat_lisse;
        if self.rayon_monte {
            self.rayon_emission += vitesse_rayon * dt;
            if self.rayon_emission >= RAYON_MAX {
                self.rayon_emission = RAYON_MAX;
                self.rayon_monte = false;
            }
        } else {
            self.rayon_emission -= vitesse_rayon * dt;
            if self.rayon_emission <= RAYON_MIN {
                self.rayon_emission = RAYON_MIN;
                self.rayon_monte = true;
            }
        }

        // Émission cadencée de nouveaux nœuds sur la spirale
        self.accum_emission += dt * CADENCE_EMISSION_HZ;
        let mut emis = 0usize;
        while self.accum_emission >= 1.0 && emis < 4 {
            self.accum_emission -= 1.0;
            emis += 1;
            self.compteur_emission = self.compteur_emission.wrapping_add(1);
            let angle = (self.compteur_emission as f32) * PAS_ANGLE_RAD;
            let nx = angle.sin() * self.rayon_emission;
            let ny = angle.cos() * self.rayon_emission;
            let energie_naissance = (self.energie_lisse * 0.55 + self.beat_lisse * 0.75).clamp(0.0, 1.0);
            if self.points.len() >= MAX_POINTS {
                self.points.pop_front();
            }
            self.points.push_back(PointSpirale {
                nx,
                ny,
                age: 0.0,
                energie_naissance,
            });
        }
    }
}

/// Découpe un segment 2D dans le rectangle `z` (algorithme de Liang-Barsky).
#[inline]
fn decouper_segment(z: Zone, x0: f32, y0: f32, x1: f32, y1: f32) -> Option<(f32, f32, f32, f32)> {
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

/// Peint un fond habité : noir profond (0..5 % de luminance) en mode sombre, ou papier technique
/// légèrement respirant autour de `c.fond` en mode clair.
fn peindre_fond_habite(
    img: &mut Image,
    rep: u32,
    c: &CouleursVisu,
    z: Zone,
    phase: f32,
    energie: f32,
) {
    if c.clair {
        rect(img, rep, z, c.fond);

        let [fr, fg, fb, _] = c.fond.0;
        let nb_bandes = 14usize;
        let h_bande = z.h / nb_bandes as f32;
        let resp = 0.35 + 0.65 * energie;
        let delta_haut = (2.5 + phase.sin().abs() * 2.5) * resp;
        let delta_bas = -(2.0 + (phase * 0.7).cos().abs() * 3.5) * resp;

        for i in 0..nb_bandes {
            let t = (i as f32 + 0.5) / nb_bandes as f32;
            let d = (delta_haut * (1.0 - t) + delta_bas * t).clamp(-6.0, 5.0);
            let col = Couleur([
                (fr as f32 + d).clamp(200.0, 232.0).round() as u8,
                (fg as f32 + d).clamp(196.0, 228.0).round() as u8,
                (fb as f32 + d).clamp(188.0, 222.0).round() as u8,
                255,
            ]);
            rect(
                img,
                rep,
                Zone::new(z.x, z.y + i as f32 * h_bande, z.l, h_bande + 0.6),
                col,
            );
        }

        // Très léger souffle radial sur papier au centre
        let [cx, cy] = z.centre();
        let r_souffle = z.l.min(z.h) * 0.48;
        let alpha_souffle = (0.015 + 0.032 * energie * energie).clamp(0.0, 0.05);
        let col_souffle = c.secondaire.alpha(alpha_souffle);
        let halo = Disque::plein([cx, cy], r_souffle, col_souffle, rep)
            .degrade(col_souffle, Couleur::TRANSPARENT, [0.0, 0.0], 2.2);
        img.disque(halo, c.melange());
        return;
    }

    let base = match c.palette {
        PaletteVisu::NoirEtBlanc => Couleur([0, 0, 0, 255]),
        _ => Couleur([2, 2, 4, 255]),
    };
    rect(img, rep, z, base);

    let nb_bandes = 14usize;
    let h_bande = z.h / nb_bandes as f32;
    let resp = 0.35 + 0.65 * energie;
    let lum_haut = (1.5 + phase.sin().abs() * 3.0) * resp;
    let lum_bas = (3.0 + (phase * 0.7).cos().abs() * 5.0) * resp;

    for i in 0..nb_bandes {
        let t = (i as f32 + 0.5) / nb_bandes as f32;
        let luma = (lum_haut * (1.0 - t) + lum_bas * t).clamp(0.0, 12.0);
        let g = luma.round() as u8;
        if g == 0 {
            continue;
        }
        let col = match c.palette {
            PaletteVisu::NoirEtBlanc | PaletteVisu::Monochrome => Couleur([g, g, g, 255]),
            _ => Couleur([g, g, g.saturating_add(2), 255]),
        };
        rect(
            img,
            rep,
            Zone::new(z.x, z.y + i as f32 * h_bande, z.l, h_bande + 0.6),
            col,
        );
    }

    // Très faible souffle optique centré (<= 4 % de luminance)
    let [cx, cy] = z.centre();
    let r_souffle = z.l.min(z.h) * 0.48;
    let alpha_souffle = (0.012 + 0.026 * energie * energie).clamp(0.0, 0.042);
    let col_souffle = Couleur([220, 226, 238, 255]).alpha(alpha_souffle);
    let halo = Disque::plein([cx, cy], r_souffle, col_souffle, rep)
        .degrade(col_souffle, Couleur::TRANSPARENT, [0.0, 0.0], 2.2);
    img.disque(halo, c.melange());
}

/// Résout la teinte optique d'un filament ou d'un nœud en préservant le trait neutre sec
/// (blanc en sombre, encre sombre en clair) et en réservant l'accent aux crêtes et impacts.
#[inline]
fn teinte_optique(c: &CouleursVisu, activite: f32, pic_accent: f32) -> Couleur {
    if c.clair {
        let encre_optique = Couleur([38, 42, 50, 255]);
        return match c.palette {
            PaletteVisu::NoirEtBlanc => c.crete,
            PaletteVisu::Monochrome => {
                melanger(c.secondaire.alpha(1.0), c.crete, (0.45 + 0.55 * activite).clamp(0.0, 1.0))
            }
            PaletteVisu::Accent => {
                let t_acc = ((pic_accent - 0.34) / 0.42).clamp(0.0, 0.72);
                let col = melanger(encre_optique, c.primaire, t_acc);
                melanger(col, c.crete, (activite * activite * 0.40).clamp(0.0, 1.0))
            }
            PaletteVisu::Duo => {
                let base = melanger(encre_optique, c.secondaire.alpha(1.0), 0.34);
                let t_acc = ((pic_accent - 0.30) / 0.45).clamp(0.0, 0.75);
                melanger(melanger(base, c.primaire, t_acc), c.crete, (activite * 0.35).clamp(0.0, 1.0))
            }
            PaletteVisu::Gradient => {
                let teinte = c.rampe((0.40 + 0.58 * pic_accent).clamp(0.0, 1.0));
                melanger(encre_optique, teinte, (0.30 + 0.48 * pic_accent).clamp(0.0, 0.80))
            }
            PaletteVisu::HaloRealiste => {
                let teinte = melanger(c.secondaire.alpha(1.0), c.primaire.alpha(1.0), pic_accent.clamp(0.0, 1.0));
                melanger(encre_optique, teinte, (0.28 + 0.42 * activite).clamp(0.0, 0.70))
            }
        };
    }

    let blanc_optique = Couleur([236, 240, 246, 255]);
    match c.palette {
        PaletteVisu::NoirEtBlanc => Couleur([255, 255, 255, 255]),
        PaletteVisu::Monochrome => melanger(c.secondaire, c.crete, (0.45 + 0.55 * activite).clamp(0.0, 1.0)),
        PaletteVisu::Accent => {
            // Structure blanche/argentée ; l'accent n'apparaît que sur crêtes franches et impacts
            let t_acc = ((pic_accent - 0.34) / 0.42).clamp(0.0, 0.68);
            let col = melanger(blanc_optique, c.primaire, t_acc);
            melanger(col, c.crete, (activite * activite * 0.55).clamp(0.0, 1.0))
        }
        PaletteVisu::Duo => {
            let base = melanger(blanc_optique, c.secondaire, 0.28);
            let t_acc = ((pic_accent - 0.30) / 0.45).clamp(0.0, 0.72);
            melanger(melanger(base, c.primaire, t_acc), c.crete, (activite * 0.45).clamp(0.0, 1.0))
        }
        PaletteVisu::Gradient => {
            let teinte = c.rampe((0.35 + 0.60 * pic_accent).clamp(0.0, 1.0));
            melanger(blanc_optique, teinte, (0.25 + 0.45 * pic_accent).clamp(0.0, 0.75))
        }
        PaletteVisu::HaloRealiste => {
            let teinte = melanger(c.secondaire, c.primaire, pic_accent.clamp(0.0, 1.0));
            melanger(blanc_optique, teinte, (0.22 + 0.38 * activite).clamp(0.0, 0.62))
        }
    }
}

/// Peint la spirale Constellation, ses fils ultra-fins et ses points incandescents additifs.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    trame: &TrameAnalyse,
    etat: &mut EtatConstellation,
    densite: f32,
) {
    if z.l < 24.0 || z.h < 24.0 {
        return;
    }

    let energie = (etat.energie_lisse * 0.72 + trame.energie_moyenne.clamp(0.0, 1.0) * 0.28).clamp(0.0, 1.0);
    let basses = (etat.basses_lisse * 0.70 + trame.energie_basses.clamp(0.0, 1.0) * 0.30).clamp(0.0, 1.0);
    let beat = etat.beat_lisse.max(trame.beat_pulse.clamp(0.0, 1.0) * 0.92).clamp(0.0, 1.0);

    // 1. Noir profond habité
    peindre_fond_habite(img, rep, c, z, etat.phase_fond, energie);

    let nb_max = match theme.budget {
        BudgetGraphique::Sobre => 90usize,
        BudgetGraphique::Equilibre => 140usize,
        BudgetGraphique::Riche => MAX_POINTS,
    };

    let total = etat.points.len();
    if total == 0 {
        return;
    }
    let debut = total.saturating_sub(nb_max);
    let nb = total - debut;

    let [cx, cy] = z.centre();
    let rayon_ref = z.l.min(z.h) * 0.45;
    let zoom = (etat.zoom_lisse + beat * 0.05 + basses * 0.03).clamp(0.82, 1.30);

    // Projection écran des nœuds actifs
    let mut ecrans: Vec<([f32; 2], f32, f32)> = Vec::with_capacity(nb);
    for pt in etat.points.iter().skip(debut) {
        let px = cx + pt.nx * rayon_ref * zoom;
        let py = cy + pt.ny * rayon_ref * zoom;
        ecrans.push(([px, py], pt.age.clamp(0.0, 1.0), pt.energie_naissance));
    }

    // Réponse non-linéaire au son : calme feutré -> claquement blanc sur crêtes et impacts
    let energie_q = energie * energie;
    let reponse_son = (0.20 + 0.60 * energie_q + 0.55 * beat).clamp(0.12, 1.0);
    let claquement = ((energie - 0.36) / 0.40).clamp(0.0, 1.0).max(beat);

    // Seuil de connexion adapté à la taille du cadre et au rayon courant de la spirale
    let frac_r = ((etat.rayon_emission - RAYON_MIN) / (RAYON_MAX - RAYON_MIN)).clamp(0.0, 1.0);
    let seuil = (rayon_ref * (0.19 + 0.15 * frac_r) * (0.94 + 0.14 * zoom))
        .clamp(6.0, (rayon_ref * 0.42).max(6.0));
    let seuil_2 = seuil * seuil;

    // 2. Fils ultra-fins entre nœuds proches + comptage de densité aux intersections
    let mut degres = vec![0u16; nb];
    let mut points_additifs: Vec<Disque> = Vec::with_capacity(nb * 2);
    let ajouter_etincelles_croisements = theme.budget != BudgetGraphique::Sobre;
    let max_etincelles = if theme.budget == BudgetGraphique::Riche { 96usize } else { 48usize };
    let mut nb_etincelles = 0usize;

    for i in 0..nb {
        let (pa, age_a, naiss_a) = ecrans[i];
        let vie_a = 1.0 - age_a;
        if vie_a <= 0.015 {
            continue;
        }
        for j in (i + 1)..nb {
            let (pb, age_b, naiss_b) = ecrans[j];
            let vie_b = 1.0 - age_b;
            if vie_b <= 0.015 {
                continue;
            }
            let dx = pb[0] - pa[0];
            let dy = pb[1] - pa[1];
            let d2 = dx * dx + dy * dy;
            if d2 <= 1.0 || d2 > seuil_2 {
                continue;
            }

            let dist = d2.sqrt();
            let prox = (1.0 - dist / seuil).clamp(0.0, 1.0);
            let vie = 0.5 * (vie_a + vie_b);
            let age_moy = 1.0 - vie;
            let pic_lien = (0.5 * (naiss_a + naiss_b) * 0.65 + beat * 0.70 + claquement * 0.35).clamp(0.0, 1.0);

            // Alpha fin (0.08..0.28 au calme, pointe nette sur crêtes)
            let alpha_base = ((1.0 - age_moy) * prox * (0.15 + 0.16 * reponse_son)).clamp(0.0, 0.34);
            let alpha = if c.clair {
                (alpha_base * 1.30).clamp(0.0, 0.50)
            } else {
                alpha_base
            };
            if alpha <= 0.018 {
                continue;
            }

            if let Some((x0, y0, x1, y1)) = decouper_segment(z, pa[0], pa[1], pb[0], pb[1]) {
                let col = teinte_optique(c, reponse_son, pic_lien).alpha(alpha);
                let ep = 0.60 + 0.25 * prox * (0.35 + 0.65 * claquement);
                ligne(img, rep, x0, y0, x1, y1, col, ep);
            }

            degres[i] = degres[i].saturating_add(1);
            degres[j] = degres[j].saturating_add(1);

            // Micro-point lumineux additif au cœur des croisements serrés
            if ajouter_etincelles_croisements
                && nb_etincelles < max_etincelles
                && prox > 0.56
                && vie > 0.32
                && (degres[i] >= 3 || degres[j] >= 3)
            {
                let mx = 0.5 * (pa[0] + pb[0]);
                let my = 0.5 * (pa[1] + pb[1]);
                if z.contient(mx, my) {
                    let a_spark = (prox * vie * (0.12 + 0.26 * reponse_son)).clamp(0.04, 0.36);
                    let col_s = c.crete.alpha(a_spark);
                    points_additifs.push(Disque::plein([mx, my], 0.85, col_s, rep));
                    nb_etincelles += 1;
                }
            }
        }
    }

    // 3. Points optiques nets et incandescence additive sur les nœuds actifs / denses
    for (&(p, age, naiss), &degre) in ecrans.iter().zip(&degres) {
        let vie = 1.0 - age;
        if vie <= 0.015 || !z.contient(p[0], p[1]) {
            continue;
        }
        let densite_noeud = (degre as f32 / 6.0).clamp(0.0, 1.0);
        let pic = (naiss * 0.60 + beat * 0.70 + densite_noeud * 0.30).clamp(0.0, 1.0);

        let r_pt = (0.80 + 0.50 * vie + 0.30 * claquement * densite_noeud).clamp(0.80, 1.60);
        let alpha_pt = (vie * (0.18 + 0.42 * reponse_son + 0.24 * densite_noeud)).clamp(0.05, 0.88);
        let col_pt = teinte_optique(c, reponse_son, pic).alpha(alpha_pt);
        points_additifs.push(Disque::plein(p, r_pt, col_pt, rep));

        // Second passage incandescent blanc pur sur les nœuds à forte convergence
        if degre >= 3 || (claquement > 0.45 && vie > 0.55) {
            let r_coeur = (0.85 + 0.55 * densite_noeud + 0.20 * beat).clamp(0.85, 1.60);
            let alpha_coeur = (vie * (0.16 + 0.34 * densite_noeud + 0.28 * claquement)).clamp(0.06, 0.72);
            points_additifs.push(Disque::plein(p, r_coeur, c.crete.alpha(alpha_coeur), rep));
        }
    }

    if !points_additifs.is_empty() {
        img.disques(&points_additifs, c.melange());
    }

    // 4. Micro-légende discrète
    if z.l >= 140.0 && z.h >= 64.0 {
        texte(
            toile,
            img,
            rep,
            "[ CONSTELLATION ]",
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
