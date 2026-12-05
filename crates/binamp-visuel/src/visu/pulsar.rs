//! Visualisation « Orbite Pulsar » : quatre plans cinématographiques sur noir profond habité
//! — micro-dégradé vertical respirant, bokehs radiaux optiques doux en addition lumineuse,
//! réseau de filaments expulsés sur les impacts et cœur pulsar à 64 rayons en double passe
//! entourant une onde circulaire fine.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BANDES, NB_POINTS_OSCILLO};
use std::f32::consts::{FRAC_PI_2, TAU};
use toile::{Couleur, Disque, Image, Toile};

const MAX_BOKEHS: usize = 48;
const MAX_NOEUDS_RESEAU: usize = 24;

/// Bokeh optique dérivant lentement depuis le centre.
#[derive(Clone, Copy, Debug)]
struct BokehOptique {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    rayon_rel: f32,
    nuance: f32,
    est_accent: bool,
}

/// Nœud du réseau de filaments expulsé radialement sur les impacts.
#[derive(Clone, Copy, Debug)]
struct NoeudReseau {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

/// État persistant des quatre plans d'Orbite Pulsar.
#[derive(Clone, Debug)]
pub struct EtatPulsar {
    bokehs: Vec<BokehOptique>,
    noeuds: Vec<NoeudReseau>,
    bandes_lisses: [f32; NB_BANDES],
    phase_rot: f32,
    phase_fond: f32,
    energie_lisse: f32,
    beat_boost: f32,
    graine: u32,
}

impl Default for EtatPulsar {
    fn default() -> Self {
        let mut etat = Self {
            bokehs: Vec::with_capacity(MAX_BOKEHS),
            noeuds: Vec::with_capacity(MAX_NOEUDS_RESEAU),
            bandes_lisses: [0.0; NB_BANDES],
            phase_rot: 0.0,
            phase_fond: 0.4,
            energie_lisse: 0.24,
            beat_boost: 0.0,
            graine: 0x5EED_9019,
        };

        for i in 0..MAX_BOKEHS {
            let b = etat.nouveau_bokeh(true, i);
            etat.bokehs.push(b);
        }
        for _ in 0..MAX_NOEUDS_RESEAU {
            let n = etat.nouveau_noeud(true);
            etat.noeuds.push(n);
        }

        // Pré-chauffage doux pour une scène déjà habitée dès l'image 0
        let dt = 1.0 / 60.0;
        for pas in 0..90 {
            let t = pas as f32 * dt;
            let e = 0.22 + 0.12 * (t * 1.3).sin().abs();
            etat.integrer_mouvement(dt, e, 0.08);
        }
        etat
    }
}

impl EtatPulsar {
    #[inline]
    fn suivant_u32(&mut self) -> u32 {
        let mut x = self.graine;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.graine = x;
        x
    }

    #[inline]
    fn alea_01(&mut self) -> f32 {
        (self.suivant_u32() as f32) * (1.0 / u32::MAX as f32)
    }

    fn nouveau_bokeh(&mut self, initial: bool, indice: usize) -> BokehOptique {
        let ang = self.alea_01() * TAU;
        let vit = 0.055 + self.alea_01() * 0.135;
        let dist = if initial {
            0.08 + self.alea_01().sqrt() * 0.88
        } else {
            self.alea_01() * 0.05
        };
        BokehOptique {
            x: ang.cos() * dist,
            y: ang.sin() * dist,
            vx: ang.cos() * vit,
            vy: ang.sin() * vit,
            rayon_rel: 0.016 + self.alea_01() * 0.044,
            nuance: self.alea_01() * 2.0 - 1.0,
            est_accent: indice % 6 == 0,
        }
    }

    fn nouveau_noeud(&mut self, initial: bool) -> NoeudReseau {
        let ang = self.alea_01() * TAU;
        let vit = 0.04 + self.alea_01() * 0.10;
        let dist = if initial {
            0.14 + self.alea_01().sqrt() * 0.74
        } else {
            0.02 + self.alea_01() * 0.06
        };
        NoeudReseau {
            x: ang.cos() * dist,
            y: ang.sin() * dist,
            vx: ang.cos() * vit,
            vy: ang.sin() * vit,
        }
    }

    /// Fait avancer les bokehs, le réseau expulsé sur les impacts et le lissage spectral.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt = dt.clamp(0.001, 0.05);
        let energie = trame.energie_moyenne.clamp(0.0, 1.0);
        let beat = trame.beat_pulse.clamp(0.0, 1.0);

        let a_monte = 1.0 - (-dt * 24.0).exp();
        let a_desc = 1.0 - (-dt * 8.5).exp();
        for (lisse, &brut) in self.bandes_lisses.iter_mut().zip(trame.bandes.iter()) {
            let cible = brut.clamp(0.0, 1.0);
            let a = if cible > *lisse { a_monte } else { a_desc };
            *lisse = (*lisse + (cible - *lisse) * a).clamp(0.0, 1.0);
        }

        self.integrer_mouvement(dt, energie, beat);
    }

    fn integrer_mouvement(&mut self, dt: f32, energie: f32, beat: f32) {
        let a_e = 1.0 - (-dt * 9.0).exp();
        self.energie_lisse += (energie - self.energie_lisse) * a_e;

        // Impulsion rapide et décroissance souple pour l'expulsion du réseau
        if beat > self.beat_boost {
            self.beat_boost += (beat - self.beat_boost) * (1.0 - (-dt * 32.0).exp());
        } else {
            self.beat_boost *= (0.91_f32).powf(dt * 60.0);
        }

        // Dérives lentes des phases de rotation et de fond
        let v_phase = 0.14 + 0.85 * self.energie_lisse;
        self.phase_rot += dt * v_phase * 0.34;
        self.phase_fond += dt * v_phase * 0.62;
        if self.phase_rot > 10_000.0 {
            self.phase_rot -= 10_000.0;
        }
        if self.phase_fond > 10_000.0 {
            self.phase_fond -= 10_000.0;
        }

        // Mouvement non-linéaire des bokehs
        let facteur_bokeh = (self.energie_lisse.max(0.06)).powf(1.45) * 1.65;
        for i in 0..self.bokehs.len() {
            let b = &mut self.bokehs[i];
            b.x += b.vx * facteur_bokeh * dt;
            b.y += b.vy * facteur_bokeh * dt;
            if b.x.abs() > 1.06 || b.y.abs() > 1.06 {
                let neuf = self.nouveau_bokeh(false, i);
                self.bokehs[i] = neuf;
            }
        }

        // Expulsion radiale des nœuds du réseau sur les impacts
        let pulse = 0.36 + self.beat_boost * 4.2;
        let derive = 0.25 + self.energie_lisse * 1.15;
        for i in 0..self.noeuds.len() {
            let n = &mut self.noeuds[i];
            let push_x = n.x * 0.24 * pulse;
            let push_y = n.y * 0.24 * pulse;
            n.x += (n.vx * derive + push_x) * dt;
            n.y += (n.vy * derive + push_y) * dt;
            if n.x.abs() > 1.04 || n.y.abs() > 1.04 {
                let neuf = self.nouveau_noeud(false);
                self.noeuds[i] = neuf;
            }
        }
    }
}

/// Découpe un segment 2D dans le rectangle `z` (Liang-Barsky).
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

#[inline]
fn gris_optique(lum: f32, c: &CouleursVisu) -> Couleur {
    if c.clair {
        let t = lum.clamp(0.0, 1.0);
        return match c.palette {
            PaletteVisu::NoirEtBlanc => {
                let v = (172.0 * (1.0 - t)).round().clamp(0.0, 172.0) as u8;
                Couleur([v, v, v, 255])
            }
            _ => {
                let v = (156.0 - t * 142.0).round().clamp(10.0, 162.0) as u8;
                Couleur([v, v.saturating_add(2), v.saturating_add(6), 255])
            }
        };
    }
    let v = (lum.clamp(0.0, 1.0) * 255.0).round() as u8;
    match c.palette {
        PaletteVisu::NoirEtBlanc => Couleur([v, v, v, 255]),
        _ => Couleur([v, v, v.saturating_add(3), 255]),
    }
}

/// Plan 1 : micro-dégradé vertical habité respirant avec `energie_moyenne`.
fn peindre_plan_fond(
    img: &mut Image,
    rep: u32,
    c: &CouleursVisu,
    z: Zone,
    phase: f32,
    energie: f32,
) {
    if c.clair {
        let [fr, fg, fb, _] = c.fond.0;
        let nb_bandes = 20usize;
        let h_bande = z.h / nb_bandes as f32;
        let resp = 0.35 + 0.65 * energie;
        let delta_haut = (3.0 + (phase * 0.5).sin().abs() * 3.0) * resp;
        let delta_bas = -(2.0 + (phase * 0.4).cos().abs() * 4.0) * resp;

        for i in 0..nb_bandes {
            let t = (i as f32 + 0.5) / nb_bandes as f32;
            let d = (delta_haut * (1.0 - t) + delta_bas * t).clamp(-6.0, 6.0);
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
        return;
    }

    let nb_bandes = 20usize;
    let h_bande = z.h / nb_bandes as f32;
    let resp = 0.35 + 0.65 * energie;
    // Plage 0..7 % de luminance (0..18 sur 255)
    let lum_haut = (5.0 + (phase * 0.5).sin().abs() * 12.5) * resp;
    let lum_bas = (1.5 + (phase * 0.4).cos().abs() * 8.0) * resp;

    for i in 0..nb_bandes {
        let t = (i as f32 + 0.5) / nb_bandes as f32;
        let l = (lum_haut * (1.0 - t) + lum_bas * t).clamp(0.0, 18.0);
        let g = l.round() as u8;
        let col = match c.palette {
            PaletteVisu::NoirEtBlanc => Couleur([g / 2, g / 2, g / 2, 255]),
            PaletteVisu::Monochrome => Couleur([g, g, g, 255]),
            _ => Couleur([g, g, g.saturating_add(2), 255]),
        };
        rect(
            img,
            rep,
            Zone::new(z.x, z.y + i as f32 * h_bande, z.l, h_bande + 0.6),
            col,
        );
    }
}

/// Peint les quatre plans d'Orbite Pulsar : fond habité, bokehs optiques, réseau expulsé
/// et cœur spectral en double passe avec onde circulaire fine.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    trame: &TrameAnalyse,
    etat: &mut EtatPulsar,
    densite: f32,
) {
    if z.l < 28.0 || z.h < 28.0 {
        return;
    }

    let energie = (etat.energie_lisse * 0.72 + trame.energie_moyenne.clamp(0.0, 1.0) * 0.28).clamp(0.0, 1.0);
    let beat = etat.beat_boost.max(trame.beat_pulse.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let [cx, cy] = z.centre();
    let cote = z.l.min(z.h);
    let demi_l = z.l * 0.5;
    let demi_h = z.h * 0.5;

    // Plan 1 — Fond habité
    peindre_plan_fond(img, rep, c, z, etat.phase_fond, energie);

    // Plan 2 — Bokehs radiaux optiques très doux en Melange::Ajouter
    let nb_bokehs = match theme.budget {
        BudgetGraphique::Sobre => 28usize,
        BudgetGraphique::Equilibre => 38usize,
        BudgetGraphique::Riche => MAX_BOKEHS,
    }
    .min(etat.bokehs.len());

    let alpha_bokeh_base = (0.04 + 0.105 * energie + 0.03 * beat).clamp(0.035, 0.16);
    let mut disques_bokeh = Vec::with_capacity(nb_bokehs);
    for b in etat.bokehs.iter().take(nb_bokehs) {
        let px = cx + b.x * demi_l;
        let py = cy + b.y * demi_h;
        let r = (b.rayon_rel * cote).clamp(3.0, cote * 0.08);
        if px + r < z.x || px - r > z.droite() || py + r < z.y || py - r > z.bas() {
            continue;
        }
        // Atténuation douce près des bords de la zone
        let dist_bord = (px - z.x)
            .min(z.droite() - px)
            .min(py - z.y)
            .min(z.bas() - py);
        let fondu_bord = (dist_bord / (r * 1.4).max(8.0)).clamp(0.0, 1.0);
        if fondu_bord <= 0.02 {
            continue;
        }

        let lum = (0.56 + b.nuance * 0.10).clamp(0.42, 0.72);
        let base_col = match c.palette {
            PaletteVisu::Accent => {
                if b.est_accent && beat > 0.35 {
                    melanger(gris_optique(lum, c), c.primaire, (beat - 0.35) * 0.55)
                } else {
                    gris_optique(lum, c)
                }
            }
            PaletteVisu::Duo => {
                let teinte = if b.est_accent { c.primaire } else { c.secondaire };
                melanger(gris_optique(lum, c), teinte, 0.30)
            }
            PaletteVisu::HaloRealiste => {
                let teinte = if b.nuance > 0.0 { c.primaire } else { c.secondaire };
                melanger(gris_optique(lum, c), teinte, 0.36)
            }
            PaletteVisu::Gradient => melanger(gris_optique(lum, c), c.rampe(0.45 + 0.4 * energie), 0.28),
            PaletteVisu::Monochrome | PaletteVisu::NoirEtBlanc => gris_optique(lum, c),
        };

        let col_centre = base_col.alpha(alpha_bokeh_base * fondu_bord);
        disques_bokeh.push(
            Disque::plein([px, py], r, col_centre, rep)
                .degrade(col_centre, Couleur::TRANSPARENT, [0.0, 0.0], 1.55),
        );
    }
    if !disques_bokeh.is_empty() {
        img.disques(&disques_bokeh, c.melange());
    }

    // Plan 3 — Réseau de lignes expulsées sur les impacts
    let nb_noeuds = match theme.budget {
        BudgetGraphique::Sobre => 16usize,
        BudgetGraphique::Equilibre | BudgetGraphique::Riche => MAX_NOEUDS_RESEAU,
    }
    .min(etat.noeuds.len());

    let mut pos_noeuds: Vec<[f32; 2]> = Vec::with_capacity(nb_noeuds);
    for n in etat.noeuds.iter().take(nb_noeuds) {
        pos_noeuds.push([cx + n.x * demi_l, cy + n.y * demi_h]);
    }

    let dist_max = (cote * 0.27).clamp(38.0, 160.0);
    let dist_max_2 = dist_max * dist_max;
    let gain_reseau = (0.45 + 0.55 * (energie * energie + beat * 0.85)).clamp(0.35, 1.0);
    let mut points_reseau = Vec::with_capacity(nb_noeuds);

    for i in 0..nb_noeuds {
        let pa = pos_noeuds[i];
        let mut relie = false;
        for pb in pos_noeuds.iter().skip(i + 1) {
            let dx = pb[0] - pa[0];
            let dy = pb[1] - pa[1];
            let d2 = dx * dx + dy * dy;
            if d2 <= 1.0 || d2 >= dist_max_2 {
                continue;
            }
            let prox = 1.0 - d2.sqrt() / dist_max;
            // Seuil sec inspiré d'Orbite : disparaît vite à mi-distance
            let poids = ((prox - 0.30) / 0.70).clamp(0.0, 1.0);
            if poids <= 0.01 {
                continue;
            }
            relie = true;
            let alpha = (0.14 + 0.18 * poids * gain_reseau) * poids;
            let lum = 0.48 + 0.28 * prox;
            let col_base = match c.palette {
                PaletteVisu::Accent if beat > 0.45 => {
                    melanger(gris_optique(lum, c), c.primaire, ((beat - 0.45) * 0.65).clamp(0.0, 0.45))
                }
                PaletteVisu::Duo => melanger(gris_optique(lum, c), c.secondaire, 0.25),
                _ => gris_optique(lum, c),
            };
            if let Some((x0, y0, x1, y1)) = decouper_segment(z, pa[0], pa[1], pb[0], pb[1]) {
                ligne(img, rep, x0, y0, x1, y1, col_base.alpha(alpha), 0.70);
            }
        }
        if relie && theme.budget != BudgetGraphique::Sobre && z.contient(pa[0], pa[1]) {
            let a_pt = (0.14 + 0.26 * gain_reseau).clamp(0.08, 0.40);
            points_reseau.push(Disque::plein(pa, 0.95, c.crete.alpha(a_pt), rep));
        }
    }
    if !points_reseau.is_empty() {
        img.disques(&points_reseau, c.melange());
    }

    // Plan 4 — Cœur Pulsar : 64 rayons en double passe + onde circulaire blanche fine
    let r_base = cote * (0.165 + 0.032 * energie + 0.016 * beat);
    let rot_bruit = (etat.phase_rot * 1.7).sin() * 0.5 + (etat.phase_rot * 2.1).cos() * 0.5;
    let fact_silence = (0.34 + 0.66 * (energie * 0.8 + beat * 0.75).clamp(0.0, 1.0)).clamp(0.28, 1.0);
    let amp_nd = cote * 0.012;
    let mut foyers_additifs = Vec::with_capacity(NB_BANDES);

    for i in 0..NB_BANDES {
        let v = (etat.bandes_lisses[i] * 0.75 + trame.bandes[i].clamp(0.0, 1.0) * 0.25).clamp(0.0, 1.0);
        let angle = -FRAC_PI_2 + TAU * (i as f32 / NB_BANDES as f32) + rot_bruit;
        let ca = angle.cos();
        let sa = angle.sin();

        let x1_brut = cx + r_base * ca;
        let y1_brut = cy + r_base * sa;
        // Micro-ondulation organique par bande
        let ny = (y1_brut - cy) / (cote * 0.22).max(1.0);
        let nd = ((ny * 2.7 + etat.phase_fond * 1.9).sin() * 0.5
            + (ny * 1.4 - etat.phase_fond * 2.6).cos() * 0.5)
            * amp_nd;

        let x1 = x1_brut + nd;
        let y1 = y1_brut + nd;

        // Longueur linéaire (passe fine) et quadratique (passe foyer)
        let long_fine = (0.012 + v * 0.245) * cote;
        let long_foyer = (0.006 + v * v * 0.148) * cote;

        let x2 = x1 + long_fine * ca;
        let y2 = y1 + long_fine * sa;
        let x3 = x1 + long_foyer * ca;
        let y3 = y1 + long_foyer * sa;

        // Luminance quadratique 0.20 + (v * 1.4)^2
        let q = (v * 1.4) * (v * 1.4);
        let lum1 = (0.20 + q * 0.76).clamp(0.16, 0.96) * fact_silence;
        let lum2 = (0.28 + q * 0.72).clamp(0.20, 1.0) * fact_silence;

        // Passe 1 : rayon long et fin (ep = 1.0)
        let col_1 = match c.palette {
            PaletteVisu::NoirEtBlanc | PaletteVisu::Monochrome => gris_optique(lum1, c),
            PaletteVisu::Accent => {
                let neutre = gris_optique(lum1, c);
                if v > 0.68 {
                    melanger(neutre, c.primaire, ((v - 0.68) / 0.32 * 0.45).clamp(0.0, 0.45))
                } else {
                    neutre
                }
            }
            PaletteVisu::Duo => melanger(gris_optique(lum1, c), c.secondaire, 0.28 * v),
            PaletteVisu::Gradient => melanger(gris_optique(lum1, c), c.rampe(0.30 + 0.68 * v), 0.40),
            PaletteVisu::HaloRealiste => melanger(gris_optique(lum1, c), c.secondaire, 0.24 * v),
        };
        if let Some((ax, ay, bx, by)) = decouper_segment(z, x1, y1, x2, y2) {
            ligne(img, rep, ax, ay, bx, by, col_1.alpha((0.55 + 0.45 * lum1).clamp(0.22, 0.98)), 1.0);
        }

        // Passe 2 : foyer court et épais (ep = 3.4), crête nette ou c.primaire sur crêtes
        let est_crete = v > 0.52 || beat > 0.42;
        let col_2 = match c.palette {
            PaletteVisu::NoirEtBlanc => gris_optique(lum2, c),
            PaletteVisu::Monochrome => melanger(gris_optique(lum2, c), c.crete, v * v),
            PaletteVisu::Accent => {
                let base = gris_optique(lum2, c);
                if est_crete {
                    let t_acc = ((v - 0.48) / 0.34).clamp(0.0, 1.0).max(beat * 0.72);
                    let accentue = melanger(base, c.primaire, t_acc * 0.85);
                    let t_crete = ((v - 0.84) / 0.16).clamp(0.0, 1.0);
                    melanger(accentue, c.crete, t_crete * 0.75)
                } else {
                    base
                }
            }
            PaletteVisu::Duo => {
                let teinte = if est_crete { c.primaire } else { c.secondaire };
                melanger(gris_optique(lum2, c), teinte, (0.25 + 0.65 * v * v).clamp(0.0, 0.90))
            }
            PaletteVisu::Gradient => melanger(c.rampe((0.25 + 0.75 * v).clamp(0.0, 1.0)), c.crete, v * v * 0.55),
            PaletteVisu::HaloRealiste => {
                let teinte = if est_crete { c.primaire } else { c.secondaire };
                melanger(gris_optique(lum2, c), teinte, (0.20 + 0.55 * v).clamp(0.0, 0.78))
            }
        };
        if let Some((ax, ay, bx, by)) = decouper_segment(z, x1, y1, x3, y3) {
            ligne(img, rep, ax, ay, bx, by, col_2.alpha((0.62 + 0.38 * lum2).clamp(0.28, 1.0)), 3.4);
        }

        // Micro-point net au foyer sur les bandes actives
        if v > 0.42 && z.contient(x1, y1) {
            let a_f = ((v - 0.42) / 0.58 * 0.48 * fact_silence).clamp(0.05, 0.52);
            foyers_additifs.push(Disque::plein([x1, y1], 1.2 + 0.5 * v, c.crete.alpha(a_f), rep));
        }
    }
    if !foyers_additifs.is_empty() {
        img.disques(&foyers_additifs, c.melange());
    }

    // Onde circulaire blanche fine (trame.oscillo_g) dansant sur l'anneau central
    let nb_seg_onde: usize = match theme.budget {
        BudgetGraphique::Sobre => 64,
        BudgetGraphique::Equilibre => 96,
        BudgetGraphique::Riche => 128,
    };
    let amp_onde = cote * (0.022 + 0.036 * energie + 0.018 * beat);
    let alpha_onde = (0.24 + 0.58 * (energie * energie + beat * 0.65)).clamp(0.18, 0.92);
    let col_onde = c.crete.alpha(alpha_onde);

    let echantillon_ferme = |k: usize| -> f32 {
        let u = (k % nb_seg_onde) as f32 / nb_seg_onde as f32;
        let idx = ((u * (NB_POINTS_OSCILLO - 1) as f32).round() as usize).min(NB_POINTS_OSCILLO - 1);
        let val = trame.oscillo_g[idx].clamp(-1.0, 1.0);
        // Raccord doux sur les 8 % finaux pour fermer le cercle sans saut
        if u > 0.92 {
            let f = (u - 0.92) / 0.08;
            let debut = trame.oscillo_g[0].clamp(-1.0, 1.0);
            val * (1.0 - f) + debut * f
        } else {
            val
        }
    };

    let point_onde = |k: usize| -> [f32; 2] {
        let ang = -FRAC_PI_2 + TAU * ((k % nb_seg_onde) as f32 / nb_seg_onde as f32) + rot_bruit * 0.35;
        let r = r_base * 0.94 + echantillon_ferme(k) * amp_onde;
        [cx + r * ang.cos(), cy + r * ang.sin()]
    };

    let mut prec = point_onde(0);
    for k in 1..=nb_seg_onde {
        let cour = point_onde(k);
        if let Some((ax, ay, bx, by)) = decouper_segment(z, prec[0], prec[1], cour[0], cour[1]) {
            ligne(img, rep, ax, ay, bx, by, col_onde, 0.90);
        }
        prec = cour;
    }

    // Micro-légende discrète
    if z.l >= 140.0 && z.h >= 64.0 {
        texte(
            toile,
            img,
            rep,
            "[ ORBITE PULSAR ]",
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
