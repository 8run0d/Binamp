//! Visualisation « Cosmos Bulle » : champ d'étoiles 3D radial en perspective à traînées
//! filaires fines, double anneau concentrique à bascule de régime énergétique et double forme
//! d'onde circulaire rotative dont le sens s'inverse doucement sur les forts impacts.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_POINTS_OSCILLO};
use std::f32::consts::TAU;
use toile::{Couleur, Disque, Image, Melange, Toile};

const MAX_ETOILES: usize = 340;
const SEUIL_ENERGIE: f32 = 0.38;

/// Étoile projetée en perspective radiale depuis le centre.
#[derive(Clone, Copy, Debug)]
struct Etoile3D {
    ux: f32,
    uy: f32,
    z: f32,
    z_prec: f32,
    vitesse: f32,
    classe: u8,
}

/// État persistant du champ d'étoiles 3D et de la bulle centrale.
#[derive(Clone, Debug)]
pub struct EtatCosmos {
    etoiles: Vec<Etoile3D>,
    rotation: f32,
    sens_courant: f32,
    sens_cible: f32,
    cooldown_inversion: f32,
    energie_lisse: f32,
    beat_lisse: f32,
    regime_fort: f32,
    phase_fond: f32,
    graine: u32,
}

impl Default for EtatCosmos {
    fn default() -> Self {
        let mut etat = Self {
            etoiles: Vec::with_capacity(MAX_ETOILES),
            rotation: 0.0,
            sens_courant: 1.0,
            sens_cible: 1.0,
            cooldown_inversion: 0.0,
            energie_lisse: 0.22,
            beat_lisse: 0.0,
            regime_fort: 0.0,
            phase_fond: 0.0,
            graine: 0xC050_A101,
        };

        for _ in 0..MAX_ETOILES {
            let e = etat.nouvelle_etoile(true);
            etat.etoiles.push(e);
        }

        // Pré-chauffage court pour des traînées déjà vivantes dès l'image 0
        let dt = 1.0 / 60.0;
        for _ in 0..30 {
            etat.integrer_pas(dt, 0.24, 0.06);
        }
        etat
    }
}

impl EtatCosmos {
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

    fn nouvelle_etoile(&mut self, repartition_profondeur: bool) -> Etoile3D {
        let angle = self.alea_01() * TAU;
        // Évite le point singulier exact au centre tout en peuplant tout le champ
        let rayon = 0.045 + self.alea_01().powf(0.72) * 0.78;
        let z = if repartition_profondeur {
            0.12 + self.alea_01() * 0.88
        } else {
            0.84 + self.alea_01() * 0.16
        };
        let tir = self.alea_01();
        let classe = if tir > 0.88 {
            2
        } else if tir > 0.48 {
            1
        } else {
            0
        };
        Etoile3D {
            ux: angle.cos() * rayon,
            uy: angle.sin() * rayon,
            z,
            z_prec: (z + 0.012).min(1.0),
            vitesse: 0.72 + self.alea_01() * 0.68,
            classe,
        }
    }

    /// Fait avancer le champ d'étoiles 3D, le seuil de régime et la rotation réversible.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt = dt.clamp(0.001, 0.05);
        let energie = trame.energie_moyenne.clamp(0.0, 1.0);
        let beat = trame.beat_pulse.clamp(0.0, 1.0);
        self.integrer_pas(dt, energie, beat);
    }

    fn integrer_pas(&mut self, dt: f32, energie: f32, beat: f32) {
        let a_monte = 1.0 - (-dt * 18.0).exp();
        let a_desc = 1.0 - (-dt * 7.0).exp();
        let taux_e = if energie > self.energie_lisse { a_monte } else { a_desc };
        self.energie_lisse += (energie - self.energie_lisse) * taux_e;

        let taux_b = if beat > self.beat_lisse {
            1.0 - (-dt * 30.0).exp()
        } else {
            1.0 - (-dt * 8.5).exp()
        };
        self.beat_lisse += (beat - self.beat_lisse) * taux_b;

        // Bascule franche au-dessus du seuil d'énergie (0.38) ou d'un fort impact
        let cible_regime = if self.energie_lisse > SEUIL_ENERGIE || self.beat_lisse > 0.45 {
            1.0_f32
        } else {
            0.0_f32
        };
        let taux_reg = if cible_regime > self.regime_fort { 22.0 } else { 9.5 };
        self.regime_fort += (cible_regime - self.regime_fort) * (1.0 - (-dt * taux_reg).exp());

        // Inversion douce du sens de rotation sur les forts impacts
        self.cooldown_inversion = (self.cooldown_inversion - dt).max(0.0);
        if self.cooldown_inversion <= 0.0 && (beat > 0.58 || (self.energie_lisse > 0.56 && beat > 0.38)) {
            self.sens_cible = -self.sens_cible;
            self.cooldown_inversion = 0.55;
        }
        self.sens_courant += (self.sens_cible - self.sens_courant) * (1.0 - (-dt * 4.5).exp());

        let vitesse_rot = 0.34 + 0.92 * self.regime_fort + 0.65 * self.beat_lisse;
        self.rotation = (self.rotation + self.sens_courant * vitesse_rot * dt).rem_euclid(TAU);

        self.phase_fond += dt * (0.22 + 0.48 * self.energie_lisse);
        if self.phase_fond > 10_000.0 {
            self.phase_fond -= 10_000.0;
        }

        // Progression 3D radiale des étoiles avec accélération sur beat_pulse
        let avance_base = 0.11 + 0.34 * self.energie_lisse + 0.28 * self.regime_fort + 0.96 * self.beat_lisse;
        for i in 0..self.etoiles.len() {
            let e = &mut self.etoiles[i];
            e.z_prec = e.z;
            e.z -= e.vitesse * avance_base * dt;
            let hors_champ = e.z <= 0.075
                || (e.ux / e.z).abs() > 1.08
                || (e.uy / e.z).abs() > 1.08;
            if hors_champ {
                self.etoiles[i] = self.nouvelle_etoile(false);
            }
        }
    }
}

/// Découpe un segment 2D dans `z` (Liang-Barsky).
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

/// Trace un anneau circulaire net via le liseré GPU de `Disque`.
#[inline]
fn anneau_optique(
    img: &mut Image,
    rep: u32,
    centre: [f32; 2],
    rayon: f32,
    couleur: Couleur,
    ep: f32,
    melange: Melange,
) {
    if rayon <= 1.0 || couleur.0[3] == 0 {
        return;
    }
    let d = Disque::plein(centre, rayon, Couleur::TRANSPARENT, rep)
        .lisere(couleur, ep, 0.0, 0.0, 0.0)
        .lisere_seul();
    img.disque(d, melange);
}

/// Peint le fond spatial : noir profond en sombre, papier teinté doux en clair.
fn peindre_fond_spatial(img: &mut Image, rep: u32, c: &CouleursVisu, z: Zone, energie: f32, phase: f32) {
    if c.clair {
        rect(img, rep, z, c.fond);
        let [fr, fg, fb, _] = c.fond.0;
        let nb_bandes = 12usize;
        let h_bande = z.h / nb_bandes as f32;
        let resp = 0.55 + 0.45 * energie + 0.12 * phase.sin().abs();

        for i in 0..nb_bandes {
            let t = (i as f32 + 0.5) / nb_bandes as f32;
            let delta = -(t * t * t * 6.0 * resp).clamp(0.0, 6.5);
            if delta.abs() < 0.5 {
                continue;
            }
            let col = Couleur([
                (fr as f32 + delta).clamp(198.0, 232.0).round() as u8,
                (fg as f32 + delta).clamp(194.0, 228.0).round() as u8,
                (fb as f32 + delta).clamp(188.0, 222.0).round() as u8,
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

    rect(img, rep, z, Couleur([0, 0, 0, 255]));

    // Dégradé très subtil vers le bas de l'écran (#000 -> #040404 -> #0a0a0a)
    let nb_bandes = 12usize;
    let h_bande = z.h / nb_bandes as f32;
    let resp = 0.55 + 0.45 * energie + 0.12 * phase.sin().abs();

    for i in 0..nb_bandes {
        let t = (i as f32 + 0.5) / nb_bandes as f32;
        // Concentration douce dans le tiers inférieur
        let luma = (t * t * t * 10.5 * resp).clamp(0.0, 12.0);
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
}

/// Résout la couleur optique d'un élément de Cosmos Bulle selon la palette et le régime.
#[inline]
fn teinte_cosmos(c: &CouleursVisu, regime: f32, beat: f32, accent_autorise: bool) -> Couleur {
    if c.clair {
        let encre_optique = Couleur([34, 38, 46, 255]);
        return match c.palette {
            PaletteVisu::NoirEtBlanc => c.crete,
            PaletteVisu::Monochrome => {
                melanger(c.secondaire.alpha(1.0), c.crete, (0.45 + 0.55 * regime).clamp(0.0, 1.0))
            }
            PaletteVisu::Accent => {
                if accent_autorise && (beat > 0.34 || regime > 0.60) {
                    let t = ((beat * 0.85).max((regime - 0.55) * 1.1)).clamp(0.0, 0.76);
                    melanger(encre_optique, c.primaire, t)
                } else {
                    melanger(encre_optique, c.crete, regime * 0.6)
                }
            }
            PaletteVisu::Duo => {
                let teinte = if accent_autorise && (regime > 0.5 || beat > 0.35) {
                    c.primaire
                } else {
                    c.secondaire.alpha(1.0)
                };
                melanger(encre_optique, teinte, (0.28 + 0.48 * regime.max(beat)).clamp(0.0, 0.78))
            }
            PaletteVisu::Gradient => {
                let teinte = c.rampe((0.38 + 0.58 * regime.max(beat)).clamp(0.0, 1.0));
                melanger(encre_optique, teinte, (0.30 + 0.46 * regime).clamp(0.0, 0.78))
            }
            PaletteVisu::HaloRealiste => {
                let teinte = if accent_autorise && regime > 0.45 {
                    c.primaire.alpha(1.0)
                } else {
                    c.secondaire.alpha(1.0)
                };
                melanger(encre_optique, teinte, (0.26 + 0.44 * regime).clamp(0.0, 0.70))
            }
        };
    }

    let blanc_optique = Couleur([238, 242, 248, 255]);
    match c.palette {
        PaletteVisu::NoirEtBlanc => Couleur([255, 255, 255, 255]),
        PaletteVisu::Monochrome => melanger(c.secondaire, c.crete, (0.45 + 0.55 * regime).clamp(0.0, 1.0)),
        PaletteVisu::Accent => {
            if accent_autorise && (beat > 0.34 || regime > 0.60) {
                let t = ((beat * 0.85).max((regime - 0.55) * 1.1)).clamp(0.0, 0.72);
                melanger(blanc_optique, c.primaire, t)
            } else {
                melanger(blanc_optique, c.crete, regime * 0.6)
            }
        }
        PaletteVisu::Duo => {
            let teinte = if accent_autorise && (regime > 0.5 || beat > 0.35) {
                c.primaire
            } else {
                c.secondaire
            };
            melanger(blanc_optique, teinte, (0.24 + 0.46 * regime.max(beat)).clamp(0.0, 0.72))
        }
        PaletteVisu::Gradient => {
            let teinte = c.rampe((0.35 + 0.60 * regime.max(beat)).clamp(0.0, 1.0));
            melanger(blanc_optique, teinte, (0.28 + 0.44 * regime).clamp(0.0, 0.75))
        }
        PaletteVisu::HaloRealiste => {
            let teinte = if accent_autorise && regime > 0.45 {
                c.primaire
            } else {
                c.secondaire
            };
            melanger(blanc_optique, teinte, (0.22 + 0.40 * regime).clamp(0.0, 0.64))
        }
    }
}

/// Peint le champ d'étoiles 3D radial, le double anneau central et la double forme d'onde rotative.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    trame: &TrameAnalyse,
    etat: &mut EtatCosmos,
    densite: f32,
) {
    if z.l < 28.0 || z.h < 28.0 {
        return;
    }

    let energie = (etat.energie_lisse * 0.72 + trame.energie_moyenne.clamp(0.0, 1.0) * 0.28).clamp(0.0, 1.0);
    let beat = etat.beat_lisse.max(trame.beat_pulse.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let regime = etat.regime_fort.clamp(0.0, 1.0);
    let fact_silence = (0.24 + 0.76 * (energie * 0.95 + beat * 0.75).clamp(0.0, 1.0)).clamp(0.20, 1.0);

    // 1. Fond spatial profond
    peindre_fond_spatial(img, rep, c, z, energie, etat.phase_fond);

    let centre = z.centre();
    let [cx, cy] = centre;
    let demi_l = z.l * 0.5;
    let demi_h = z.h * 0.5;
    let cote = z.l.min(z.h);

    // 2. Champ d'étoiles 3D radial avec traînées filaires fines et points optiques additifs
    let nb_etoiles = match theme.budget {
        BudgetGraphique::Sobre => 140usize,
        BudgetGraphique::Equilibre => 240usize,
        BudgetGraphique::Riche => MAX_ETOILES,
    }
    .min(etat.etoiles.len());

    let etirement_trainee = 1.6 + 2.8 * beat + 1.2 * regime;
    let mut points_etoiles: Vec<Disque> = Vec::with_capacity(nb_etoiles);

    for e in etat.etoiles.iter().take(nb_etoiles) {
        let inv_z = 1.0 / e.z.max(0.06);
        let px = cx + e.ux * inv_z * demi_l;
        let py = cy + e.uy * inv_z * demi_h;

        // Étirement optique de la traînée le long du rayon vers le centre
        let z_queue = (e.z + (e.z_prec - e.z).max(0.005) * etirement_trainee).min(1.0);
        let inv_zq = 1.0 / z_queue.max(0.06);
        let qx = cx + e.ux * inv_zq * demi_l;
        let qy = cy + e.uy * inv_zq * demi_h;

        let prox = (1.0 - e.z).clamp(0.0, 1.0);
        let prox_q = prox * prox;
        let mult_classe = match e.classe {
            2 => 1.0,
            1 => 0.72,
            _ => 0.44,
        };

        let alpha_etoile = ((0.14 + 0.82 * prox_q) * mult_classe * (0.45 + 0.55 * regime.max(fact_silence)))
            .clamp(0.04, 0.96);
        let col_etoile = teinte_cosmos(c, regime, beat, e.classe == 2);

        // Traînée filaire fine derrière l'étoile
        let dx = px - qx;
        let dy = py - qy;
        if dx * dx + dy * dy > 0.36 {
            let alpha_tr = (alpha_etoile * (0.30 + 0.34 * prox)).clamp(0.03, 0.58);
            let ep_tr = (0.55 + 0.42 * prox).clamp(0.55, 1.0);
            if let Some((x0, y0, x1, y1)) = decouper_segment(z, qx, qy, px, py) {
                ligne(img, rep, x0, y0, x1, y1, col_etoile.alpha(alpha_tr), ep_tr);
            }
        }

        // Point stellaire net en Melange::Ajouter
        if z.contient(px, py) {
            let r_pt = (0.62 + 1.28 * prox_q * mult_classe + 0.25 * beat * prox).clamp(0.62, 1.95);
            points_etoiles.push(Disque::plein([px, py], r_pt, col_etoile.alpha(alpha_etoile), rep));
        }
    }

    if !points_etoiles.is_empty() {
        img.disques(&points_etoiles, c.melange());
    }

    // 3. Double anneau concentrique central à bascule franche au-dessus du seuil d'énergie (> 0.38)
    let r_max_zone = (cote * 0.46).max(16.0);
    let r_principal = (cote * (0.115 + 0.155 * energie + 0.046 * beat)).min(r_max_zone * 0.82);
    let r_fantome = (r_principal * 1.12 + cote * 0.014).min(r_max_zone * 0.94);

    // Anneau fantôme fin (α ≈ 0.15)
    let alpha_fantome = (0.12 + 0.06 * regime + 0.04 * beat) * fact_silence.max(0.55);
    let col_fantome = teinte_cosmos(c, regime * 0.5, 0.0, false).alpha(alpha_fantome.clamp(0.08, 0.22));
    anneau_optique(img, rep, centre, r_fantome, col_fantome, 0.85, c.melange());

    // Anneau principal : épaisseur et éclat basculent franchement au-dessus du seuil
    let ep_principal = 0.95 + 1.25 * regime + 0.35 * beat;
    let alpha_principal = (0.26 + 0.70 * regime + 0.18 * beat).clamp(0.18, 0.98) * fact_silence.max(0.45);
    let col_principal = if regime > 0.55 && beat > 0.38 && c.palette == PaletteVisu::Accent {
        melanger(c.crete, c.primaire, (beat * 0.65).clamp(0.0, 0.60))
    } else {
        melanger(
            teinte_cosmos(c, regime, beat, true),
            c.crete,
            (regime * 0.75).clamp(0.0, 1.0),
        )
    };
    anneau_optique(
        img,
        rep,
        centre,
        r_principal,
        col_principal.alpha(alpha_principal),
        ep_principal,
        c.melange(),
    );

    // 4. Double forme d'onde circulaire rotative (couche diffuse + couche vive fine)
    let nb_pts: usize = match theme.budget {
        BudgetGraphique::Sobre => 72,
        BudgetGraphique::Equilibre => 112,
        BudgetGraphique::Riche => 144,
    };
    let r_base_onde = (cote * 0.115 + energie * cote * 0.052).min(r_max_zone * 0.55);
    let amp_onde = (cote * (0.045 + 0.165 * energie + 0.070 * beat)).min(r_max_zone - r_base_onde);

    let echantillon = |k: usize| -> f32 {
        let u = (k % nb_pts) as f32 / nb_pts as f32;
        let idx = ((u * (NB_POINTS_OSCILLO - 1) as f32).round() as usize).min(NB_POINTS_OSCILLO - 1);
        let g = trame.oscillo_g[idx].clamp(-1.0, 1.0);
        let d = trame.oscillo_d[idx].clamp(-1.0, 1.0);
        let val = 0.72 * g + 0.28 * d;
        // Raccord périodique doux sur les 8 % finaux pour une boucle parfaitement fermée
        if u > 0.92 {
            let f = (u - 0.92) / 0.08;
            let val0 = 0.72 * trame.oscillo_g[0].clamp(-1.0, 1.0)
                + 0.28 * trame.oscillo_d[0].clamp(-1.0, 1.0);
            val * (1.0 - f) + val0 * f
        } else {
            val
        }
    };

    let mut sommets: Vec<([f32; 2], f32)> = Vec::with_capacity(nb_pts);
    for k in 0..nb_pts {
        let ang = (k as f32 / nb_pts as f32) * TAU + etat.rotation;
        let ech = echantillon(k);
        // Déplacement radial modulé autour du cercle rotatif
        let r = (r_base_onde + ech * amp_onde).clamp(cote * 0.04, r_max_zone);
        sommets.push(([cx + r * ang.sin(), cy + r * ang.cos()], ech.abs()));
    }

    // Couche 1 : forme d'onde diffuse (ep = 1.8, α ≈ 0.22 modulé par le régime)
    let alpha_diffuse = (0.14 + 0.10 * regime + 0.06 * beat) * fact_silence.max(0.45);
    let col_diffuse = teinte_cosmos(c, regime, beat, true).alpha(alpha_diffuse.clamp(0.06, 0.28));

    // Couche 2 : forme d'onde vive et fine (ep = 0.95, α ≈ 0.80 au-dessus du seuil)
    let alpha_vive = (0.24 + 0.58 * regime + 0.18 * beat).clamp(0.16, 0.94) * fact_silence.max(0.42);
    let col_vive = melanger(
        teinte_cosmos(c, regime, beat, false),
        c.crete,
        (0.55 + 0.45 * regime).clamp(0.0, 1.0),
    )
    .alpha(alpha_vive);

    let mut etincelles_onde = Vec::new();
    for k in 0..nb_pts {
        let (pa, amp_a) = sommets[k];
        let (pb, _) = sommets[(k + 1) % nb_pts];
        if let Some((x0, y0, x1, y1)) = decouper_segment(z, pa[0], pa[1], pb[0], pb[1]) {
            ligne(img, rep, x0, y0, x1, y1, col_diffuse, 1.8);
            ligne(img, rep, x0, y0, x1, y1, col_vive, 0.95);
        }
        if theme.budget != BudgetGraphique::Sobre
            && amp_a > 0.56
            && (regime > 0.35 || beat > 0.35)
            && z.contient(pa[0], pa[1])
        {
            let a_sp = ((amp_a - 0.56) / 0.44 * 0.55 * fact_silence).clamp(0.06, 0.55);
            etincelles_onde.push(Disque::plein(pa, 1.05, c.crete.alpha(a_sp), rep));
        }
    }
    if !etincelles_onde.is_empty() {
        img.disques(&etincelles_onde, c.melange());
    }

    // 5. Micro-légende discrète
    if z.l >= 140.0 && z.h >= 64.0 {
        texte(
            toile,
            img,
            rep,
            "[ COSMOS BULLE ]",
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
