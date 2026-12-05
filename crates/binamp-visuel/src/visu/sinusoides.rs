//! Visualisation « Sinusoïdes » : faisceau de courbes harmoniques en dérive de phase, ponctuées
//! de nœuds incandescents nets et reliées par des filaments ultra-fins sur un fond noir habité.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BANDES};
use std::f32::consts::TAU;
use toile::{Couleur, Disque, Image, Toile};

const NB_COURBES_MAX: usize = 9;
const NB_NOEUDS_PAR_COURBE: usize = 6;

/// Paramètres géométriques et spectraux fixes d'une courbe du faisceau.
#[derive(Clone, Copy)]
struct DefCourbe {
    phase_base: f32,
    vitesse: f32,
    frequence: f32,
    vitesse_noeud: f32,
    /// Deux courbes maîtresses seulement prennent la couleur d'accent en palette `Accent`.
    est_maitresse: bool,
    bande_debut: usize,
    bande_fin: usize,
}

const DEFS_COURBES: [DefCourbe; NB_COURBES_MAX] = [
    DefCourbe {
        phase_base: 0.00,
        vitesse: 0.44,
        frequence: 1.08,
        vitesse_noeud: 0.036,
        est_maitresse: false,
        bande_debut: 0,
        bande_fin: 6,
    },
    DefCourbe {
        phase_base: 0.17,
        vitesse: 0.58,
        frequence: 1.24,
        vitesse_noeud: -0.044,
        est_maitresse: false,
        bande_debut: 5,
        bande_fin: 12,
    },
    DefCourbe {
        phase_base: 0.31,
        vitesse: 0.52,
        frequence: 1.15,
        vitesse_noeud: 0.048,
        est_maitresse: true,
        bande_debut: 10,
        bande_fin: 18,
    },
    DefCourbe {
        phase_base: 0.46,
        vitesse: 0.72,
        frequence: 1.38,
        vitesse_noeud: -0.052,
        est_maitresse: false,
        bande_debut: 16,
        bande_fin: 26,
    },
    DefCourbe {
        phase_base: 0.58,
        vitesse: 0.60,
        frequence: 1.20,
        vitesse_noeud: 0.042,
        est_maitresse: false,
        bande_debut: 24,
        bande_fin: 34,
    },
    DefCourbe {
        phase_base: 0.71,
        vitesse: 0.84,
        frequence: 1.46,
        vitesse_noeud: -0.056,
        est_maitresse: false,
        bande_debut: 32,
        bande_fin: 42,
    },
    DefCourbe {
        phase_base: 0.83,
        vitesse: 0.66,
        frequence: 1.28,
        vitesse_noeud: 0.046,
        est_maitresse: true,
        bande_debut: 40,
        bande_fin: 50,
    },
    DefCourbe {
        phase_base: 0.11,
        vitesse: 0.94,
        frequence: 1.56,
        vitesse_noeud: -0.060,
        est_maitresse: false,
        bande_debut: 48,
        bande_fin: 57,
    },
    DefCourbe {
        phase_base: 0.64,
        vitesse: 0.76,
        frequence: 1.34,
        vitesse_noeud: 0.050,
        est_maitresse: false,
        bande_debut: 54,
        bande_fin: NB_BANDES,
    },
];

/// Position écran et intensité spectrale d'un nœud dérivant sur une courbe.
#[derive(Clone, Copy)]
struct NoeudCourbe {
    x: f32,
    y: f32,
    alpha_bord: f32,
    intensite: f32,
}

/// État temporel des courbes sinusoïdales et du lissage spectral par bande.
#[derive(Clone, Debug)]
pub struct EtatSinusoides {
    temps: f32,
    bandes_lisses: [f32; NB_COURBES_MAX],
    energie_lisse: f32,
    basses_lisses: f32,
    aigus_lisses: f32,
    beat_lisse: f32,
}

impl Default for EtatSinusoides {
    fn default() -> Self {
        Self {
            temps: 1.8,
            bandes_lisses: [0.16, 0.14, 0.24, 0.15, 0.18, 0.14, 0.22, 0.13, 0.15],
            energie_lisse: 0.18,
            basses_lisses: 0.16,
            aigus_lisses: 0.14,
            beat_lisse: 0.0,
        }
    }
}

impl EtatSinusoides {
    /// Fait progresser la dérive de phase et lisse les enveloppes spectrales par courbe.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt_s = dt.clamp(0.0, 0.08);

        let e_cible = trame.energie_moyenne.clamp(0.0, 1.0);
        let taux_e = if e_cible > self.energie_lisse { 14.0 } else { 5.2 };
        self.energie_lisse += (e_cible - self.energie_lisse) * (1.0 - (-dt_s * taux_e).exp());

        let b_cible = trame.energie_basses.clamp(0.0, 1.0);
        let taux_b = if b_cible > self.basses_lisses { 18.0 } else { 6.2 };
        self.basses_lisses += (b_cible - self.basses_lisses) * (1.0 - (-dt_s * taux_b).exp());

        let a_cible = trame.energie_aigus.clamp(0.0, 1.0);
        let taux_a = if a_cible > self.aigus_lisses { 16.0 } else { 6.0 };
        self.aigus_lisses += (a_cible - self.aigus_lisses) * (1.0 - (-dt_s * taux_a).exp());

        let beat_cible = trame.beat_pulse.clamp(0.0, 1.0);
        let taux_beat = if beat_cible > self.beat_lisse { 28.0 } else { 7.5 };
        self.beat_lisse += (beat_cible - self.beat_lisse) * (1.0 - (-dt_s * taux_beat).exp());

        // Avance lente et posée au calme, tendue sur les crêtes
        self.temps += dt_s * (0.54 + 0.62 * self.energie_lisse + 0.42 * self.beat_lisse);
        if self.temps > 10_000.0 {
            self.temps -= 10_000.0;
        }

        for (i, def) in DEFS_COURBES.iter().enumerate() {
            let cible = moyenne_plage(&trame.bandes, def.bande_debut, def.bande_fin);
            let cur = self.bandes_lisses[i];
            let taux = if cible > cur { 18.0 } else { 5.5 };
            let a = 1.0 - (-dt_s * taux).exp();
            self.bandes_lisses[i] = (cur + (cible - cur) * a).clamp(0.0, 1.0);
        }
    }
}

#[inline]
fn moyenne_plage(bandes: &[f32; NB_BANDES], debut: usize, fin: usize) -> f32 {
    let a = debut.min(NB_BANDES);
    let b = fin.min(NB_BANDES).max(a + 1).min(NB_BANDES);
    let mut somme = 0.0_f32;
    let mut compte = 0usize;
    for &v in &bandes[a..b] {
        somme += v;
        compte += 1;
    }
    if compte == 0 {
        0.0
    } else {
        (somme / compte as f32).clamp(0.0, 1.0)
    }
}

#[inline]
fn pseudo_aleatoire(graine: f32) -> f32 {
    let x = (graine * 127.1 + 311.7).sin() * 43_758.545;
    x - x.floor()
}

/// Évalue l'ordonnée écran d'une courbe sinusoïdale à la position normalisée `u` dans `0..=1`.
#[inline]
fn evaluer_y(
    u: f32,
    y_centre: f32,
    z: Zone,
    def: &DefCourbe,
    temps: f32,
    energie_courbe: f32,
) -> f32 {
    let enveloppe = 0.72 + 0.28 * ((u - 0.5) * TAU).cos();
    let derive_phase = if def.est_maitresse {
        (temps * 0.075 + def.phase_base).fract()
    } else {
        def.phase_base + temps * 0.024 * def.vitesse
    };
    let phase = derive_phase * TAU;
    let amp_base = z.h * (0.040 + 0.098 * energie_courbe);

    let principale = (u * TAU * def.frequence + temps * def.vitesse + phase).sin() * amp_base;
    let harmonique_2 = (u * TAU * (def.frequence * 1.86) - temps * def.vitesse * 0.62 + phase * 1.3)
        .sin()
        * amp_base
        * (0.14 + 0.28 * energie_courbe);
    let harmonique_3 = (u * TAU * (def.frequence * 3.10) + temps * def.vitesse * 1.28)
        .sin()
        * amp_base
        * (0.12 * energie_courbe * energie_courbe);

    (y_centre + (principale + harmonique_2 + harmonique_3) * enveloppe)
        .clamp(z.y + 3.0, z.bas() - 3.0)
}

/// Peint un fond habité avec un micro-dégradé vertical discret.
fn peindre_fond_habite(img: &mut Image, rep: u32, z: Zone, c: &CouleursVisu, energie: f32) {
    if c.clair {
        rect(img, rep, z, c.fond);
        if c.palette == PaletteVisu::NoirEtBlanc {
            return;
        }
        let [fr, fg, fb, _] = c.fond.0;
        let nb_bandes = 8usize;
        let h_bande = z.h / nb_bandes as f32;
        let pic_delta = 3.5 + 2.5 * energie.clamp(0.0, 1.0);
        for i in 0..nb_bandes {
            let frac = (i as f32 + 0.5) / nb_bandes as f32;
            let cloche = (1.0 - (frac * 2.0 - 1.0).abs()).powf(1.8);
            let d = cloche * pic_delta;
            if d > 0.6 {
                rect(
                    img,
                    rep,
                    Zone::new(z.x, z.y + i as f32 * h_bande, z.l, h_bande + 0.5),
                    Couleur([
                        (fr as f32 + d).clamp(200.0, 230.0).round() as u8,
                        (fg as f32 + d).clamp(196.0, 226.0).round() as u8,
                        (fb as f32 + d).clamp(188.0, 220.0).round() as u8,
                        255,
                    ]),
                );
            }
        }
        return;
    }

    let noir_base = match c.palette {
        PaletteVisu::NoirEtBlanc => Couleur([0, 0, 0, 255]),
        _ => Couleur([2, 2, 4, 255]),
    };
    rect(img, rep, z, noir_base);

    if c.palette == PaletteVisu::NoirEtBlanc {
        return;
    }

    let nb_bandes = 8usize;
    let h_bande = z.h / nb_bandes as f32;
    let pic_lum = 10.0 + 5.0 * energie.clamp(0.0, 1.0);
    for i in 0..nb_bandes {
        let frac = (i as f32 + 0.5) / nb_bandes as f32;
        // Cloche verticale très douce, maximale vers le centre (≤ 6 %), retombant à 0 % aux bords
        let cloche = (1.0 - (frac * 2.0 - 1.0).abs()).powf(1.8);
        let l = (cloche * pic_lum).round() as u8;
        if l > 2 {
            rect(
                img,
                rep,
                Zone::new(z.x, z.y + i as f32 * h_bande, z.l, h_bande + 0.5),
                Couleur([l, l.saturating_add(1), l.saturating_add(3), 255]),
            );
        }
    }
}

/// Résout la couleur optique d'une courbe selon la palette, le rôle de la courbe et son énergie.
#[inline]
fn couleur_courbe(
    c: &CouleursVisu,
    est_maitresse: bool,
    energie: f32,
    beat: f32,
    frac_y: f32,
) -> Couleur {
    let optique = if c.clair {
        let graphite = Couleur([74, 78, 88, 255]);
        melanger(graphite, c.crete, (energie * 0.85 + beat * 0.25).clamp(0.0, 1.0))
    } else {
        let argent = Couleur([210, 216, 226, 255]);
        let blanc = Couleur([252, 253, 255, 255]);
        melanger(argent, blanc, (energie * 0.85 + beat * 0.25).clamp(0.0, 1.0))
    };

    // Réponse non-linéaire : courbes feutrées dans les silences, nettes et vives sur les crêtes
    let e_nl = energie.powf(1.25);
    let alpha_base = if est_maitresse {
        0.28 + 0.58 * e_nl + 0.14 * beat
    } else {
        0.16 + 0.46 * e_nl + 0.10 * beat
    }
    .clamp(if c.clair { 0.22 } else { 0.14 }, 0.94);

    let teinte = match c.palette {
        PaletteVisu::Accent => {
            if est_maitresse {
                let w = (0.38 + 0.54 * energie + 0.18 * beat).clamp(0.0, 0.92);
                let col = melanger(optique, c.primaire, w);
                if energie > 0.84 {
                    melanger(col, c.crete, ((energie - 0.84) / 0.16) * 0.50)
                } else {
                    col
                }
            } else if energie > 0.68 {
                let w = ((energie - 0.68) / 0.32) * 0.45;
                melanger(optique, c.primaire, w)
            } else {
                optique
            }
        }
        PaletteVisu::Monochrome => optique,
        PaletteVisu::NoirEtBlanc => {
            if c.clair {
                c.crete
            } else {
                Couleur([255, 255, 255, 255])
            }
        }
        PaletteVisu::Duo => {
            if est_maitresse {
                melanger(optique, c.primaire, (0.42 + 0.48 * energie).clamp(0.0, 0.90))
            } else if energie > 0.42 {
                melanger(optique, c.secondaire.alpha(1.0), ((energie - 0.42) / 0.58) * 0.65)
            } else {
                optique
            }
        }
        PaletteVisu::Gradient => {
            let w = if est_maitresse {
                0.45 + 0.50 * energie
            } else {
                (0.20 + 0.55 * energie) * (0.45 + 0.55 * frac_y)
            }
            .clamp(0.0, 0.92);
            melanger(optique, c.rampe(0.28 + 0.72 * energie), w)
        }
        PaletteVisu::HaloRealiste => {
            if est_maitresse {
                melanger(optique, c.primaire.alpha(1.0), (0.36 + 0.48 * energie).clamp(0.0, 0.85))
            } else {
                melanger(optique, c.secondaire.alpha(1.0), (0.18 + 0.42 * energie).clamp(0.0, 0.65))
            }
        }
    };

    teinte.alpha(alpha_base)
}

/// Peint le faisceau de courbes sinusoïdales, les filaments fins et les nœuds optiques secs.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    trame: &TrameAnalyse,
    etat: &mut EtatSinusoides,
    densite: f32,
) {
    if z.l < 24.0 || z.h < 24.0 {
        rect(img, rep, z, if c.clair { c.fond } else { Couleur([0, 0, 0, 255]) });
        return;
    }

    let energie_eff = (etat.energie_lisse * 0.84 + trame.energie_moyenne * 0.16).clamp(0.0, 1.0);
    let beat_eff = etat.beat_lisse.max(trame.beat_pulse * 0.85).clamp(0.0, 1.0);

    peindre_fond_habite(img, rep, z, c, energie_eff);

    // Fin axe médian discret
    let y_mid = z.y + z.h * 0.5;
    let col_axe = if c.clair {
        c.grille.alpha(0.55 + 0.20 * energie_eff)
    } else {
        Couleur([190, 198, 212, 255]).alpha(0.06 + 0.06 * energie_eff)
    };
    ligne(
        img,
        rep,
        z.x + 8.0,
        y_mid,
        z.droite() - 8.0,
        y_mid,
        col_axe,
        0.7,
    );

    let indices_actifs: &[usize] = match theme.budget {
        BudgetGraphique::Sobre => &[0, 2, 4, 6, 8],
        BudgetGraphique::Equilibre => &[0, 1, 2, 4, 5, 6, 8],
        BudgetGraphique::Riche => &[0, 1, 2, 3, 4, 5, 6, 7, 8],
    };
    let nb_courbes = indices_actifs.len();
    let nb_segments: usize = match theme.budget {
        BudgetGraphique::Sobre => 60,
        BudgetGraphique::Equilibre => 88,
        BudgetGraphique::Riche => 112,
    };

    let marge_x = 10.0_f32.min(z.l * 0.04);
    let marge_y = (z.h * 0.16).clamp(12.0, 48.0);
    let x0 = z.x + marge_x;
    let largeur = (z.l - 2.0 * marge_x).max(4.0);
    let hauteur_utile = (z.h - 2.0 * marge_y).max(8.0);

    // 1. Calcul des nœuds dérivants pour chaque courbe active
    let mut noeuds_par_courbe: Vec<Vec<NoeudCourbe>> = Vec::with_capacity(nb_courbes);
    for (rang, &idx) in indices_actifs.iter().enumerate() {
        let def = &DEFS_COURBES[idx];
        let energie = etat.bandes_lisses[idx];
        let frac_y = if nb_courbes > 1 {
            rang as f32 / (nb_courbes - 1) as f32
        } else {
            0.5
        };
        let y_base = z.y + marge_y + frac_y * hauteur_utile;

        let nb_noeuds = if theme.budget == BudgetGraphique::Sobre {
            4
        } else {
            NB_NOEUDS_PAR_COURBE
        };
        let mut liste = Vec::with_capacity(nb_noeuds);
        for n in 0..nb_noeuds {
            let decalage = (n as f32 + pseudo_aleatoire(idx as f32 * 19.0 + n as f32 * 7.3) * 0.55)
                / nb_noeuds as f32;
            let u = (decalage + etat.temps * def.vitesse_noeud).rem_euclid(1.0);
            let alpha_bord = (u / 0.08).min((1.0 - u) / 0.08).clamp(0.0, 1.0);
            let px = x0 + u * largeur;
            let py = evaluer_y(u, y_base, z, def, etat.temps, energie);
            liste.push(NoeudCourbe {
                x: px,
                y: py,
                alpha_bord,
                intensite: energie,
            });
        }
        noeuds_par_courbe.push(liste);
    }

    // 2. Filaments ultra-fins (0.65 px, α = 0.12..0.28) entre nœuds voisins
    let dist_max = (largeur * 0.24).clamp(48.0, 210.0);
    let dist_max_2 = dist_max * dist_max;
    let liens_max_par_noeud = match theme.budget {
        BudgetGraphique::Sobre => 1,
        BudgetGraphique::Equilibre => 2,
        BudgetGraphique::Riche => 3,
    };

    for k in 0..nb_courbes.saturating_sub(1) {
        let courante = &noeuds_par_courbe[k];
        let suivante = &noeuds_par_courbe[k + 1];
        let est_lien_accent = DEFS_COURBES[indices_actifs[k]].est_maitresse
            || DEFS_COURBES[indices_actifs[k + 1]].est_maitresse;

        for a in courante {
            if a.alpha_bord <= 0.02 {
                continue;
            }
            let mut candidats: [(f32, usize); 3] = [(f32::INFINITY, 0); 3];
            let mut nb_cand = 0usize;

            for (j, b) in suivante.iter().enumerate() {
                if b.alpha_bord <= 0.02 {
                    continue;
                }
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let d2 = dx * dx + dy * dy;
                if d2 > dist_max_2 {
                    continue;
                }
                if nb_cand < liens_max_par_noeud {
                    candidats[nb_cand] = (d2, j);
                    nb_cand += 1;
                } else {
                    let mut pire = 0usize;
                    for m in 1..nb_cand {
                        if candidats[m].0 > candidats[pire].0 {
                            pire = m;
                        }
                    }
                    if d2 < candidats[pire].0 {
                        candidats[pire] = (d2, j);
                    }
                }
            }

            for &(d2, j) in &candidats[..nb_cand] {
                let b = &suivante[j];
                let prox = (1.0 - d2.sqrt() / dist_max).clamp(0.0, 1.0);
                let energie_lien = 0.5 * (a.intensite + b.intensite);
                let brillance = (energie_lien * 0.65 + beat_eff * 0.20 + etat.aigus_lisses * 0.20).clamp(0.0, 1.0);
                let base_alpha = 0.12 + 0.16 * brillance;
                let alpha_base = (prox.powf(1.4) * a.alpha_bord.min(b.alpha_bord) * base_alpha).clamp(0.0, 0.28);
                let alpha = if c.clair {
                    (alpha_base * 1.30).clamp(0.0, 0.42)
                } else {
                    alpha_base
                };
                if alpha > 0.015 {
                    let base_col = if c.clair {
                        c.secondaire.alpha(1.0)
                    } else {
                        Couleur([212, 220, 232, 255])
                    };
                    let teinte = if est_lien_accent
                        && matches!(c.palette, PaletteVisu::Accent | PaletteVisu::Duo | PaletteVisu::Gradient)
                        && energie_lien > 0.45
                    {
                        melanger(base_col, c.primaire, ((energie_lien - 0.45) / 0.55) * 0.55)
                    } else {
                        base_col
                    };
                    ligne(img, rep, a.x, a.y, b.x, b.y, teinte.alpha(alpha), 0.65);
                }
            }
        }
    }

    // 3. Tracé des courbes sinusoïdales fines (0.8..1.25 px)
    for (rang, &idx) in indices_actifs.iter().enumerate() {
        let def = &DEFS_COURBES[idx];
        let energie = etat.bandes_lisses[idx];
        let frac_y = if nb_courbes > 1 {
            rang as f32 / (nb_courbes - 1) as f32
        } else {
            0.5
        };
        let y_base = z.y + marge_y + frac_y * hauteur_utile;
        let col_courbe = couleur_courbe(c, def.est_maitresse, energie, beat_eff, frac_y);

        let ep = if def.est_maitresse {
            (0.95 + 0.24 * energie + 0.08 * beat_eff).clamp(0.80, 1.25)
        } else {
            (0.80 + 0.28 * energie + 0.06 * beat_eff).clamp(0.80, 1.15)
        };

        let mut prev_x = x0;
        let mut prev_y = evaluer_y(0.0, y_base, z, def, etat.temps, energie);
        for s in 1..=nb_segments {
            let u = s as f32 / nb_segments as f32;
            let px = x0 + u * largeur;
            let py = evaluer_y(u, y_base, z, def, etat.temps, energie);
            ligne(img, rep, prev_x, prev_y, px, py, col_courbe, ep);
            prev_x = px;
            prev_y = py;
        }
    }

    // 4. Nœuds optiques secs : point net incandescent (1.6..2.5 px) + micro-couronne (4.5..7 px)
    let mut couronnes: Vec<Disque> = Vec::with_capacity(nb_courbes * NB_NOEUDS_PAR_COURBE);
    let mut coeurs: Vec<Disque> = Vec::with_capacity(nb_courbes * NB_NOEUDS_PAR_COURBE);

    for (rang, liste) in noeuds_par_courbe.iter().enumerate() {
        let idx = indices_actifs[rang];
        let est_maitresse = DEFS_COURBES[idx].est_maitresse;
        for noeud in liste {
            if noeud.alpha_bord <= 0.02 {
                continue;
            }
            let actif = (noeud.intensite * 0.82 + beat_eff * 0.26 + etat.basses_lisses * 0.12).clamp(0.0, 1.0);
            // Réponse quadratique à la bande audio pour la micro-couronne optique
            let quad = (actif * actif).clamp(0.0, 1.0);

            if quad > 0.04 {
                let r_couronne = (4.5 + 2.5 * quad).clamp(4.5, 7.0);
                let alpha_couronne = noeud.alpha_bord * (0.09 + 0.09 * quad);
                let base_couronne = if c.clair {
                    c.secondaire.alpha(1.0)
                } else {
                    Couleur([245, 248, 255, 255])
                };
                let teinte_couronne = if est_maitresse
                    && matches!(
                        c.palette,
                        PaletteVisu::Accent | PaletteVisu::Duo | PaletteVisu::Gradient | PaletteVisu::HaloRealiste
                    ) {
                    melanger(base_couronne, c.primaire, 0.58)
                } else if c.palette == PaletteVisu::HaloRealiste {
                    melanger(base_couronne, c.secondaire.alpha(1.0), 0.40)
                } else if c.clair {
                    c.secondaire.alpha(1.0)
                } else {
                    Couleur([248, 250, 255, 255])
                };
                let col_c = teinte_couronne.alpha(alpha_couronne);
                couronnes.push(
                    Disque::plein([noeud.x, noeud.y], r_couronne, col_c, rep)
                        .degrade(col_c, Couleur::TRANSPARENT, [0.0, 0.0], 2.4),
                );
            }

            let r_coeur = (1.6 + 0.9 * (actif * 0.78 + beat_eff * 0.22).clamp(0.0, 1.0)).clamp(1.6, 2.5);
            let alpha_coeur = noeud.alpha_bord * (0.24 + 0.76 * actif.powf(0.85));
            let teinte_coeur = if est_maitresse
                && c.palette == PaletteVisu::Accent
                && actif > 0.35
                && actif < 0.82
            {
                melanger(c.crete, c.primaire, 0.32)
            } else {
                c.crete
            };
            coeurs.push(Disque::plein(
                [noeud.x, noeud.y],
                r_coeur,
                teinte_coeur.alpha(alpha_coeur),
                rep,
            ));
        }
    }

    if !couronnes.is_empty() {
        img.disques(&couronnes, c.melange());
    }
    if !coeurs.is_empty() {
        img.disques(&coeurs, c.melange());
    }

    // 5. Micro-légende discrète
    if z.l >= 140.0 && z.h >= 72.0 {
        texte(
            toile,
            img,
            rep,
            "[ SINUSOÏDES ]",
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
