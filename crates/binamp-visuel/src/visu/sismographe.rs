//! Visualisation « Sismographe » : sept strates d'ondes sismiques horizontales superposées en
//! perspective et parallaxe légère, défilant continûment de droite à gauche au sous-pixel, avec
//! aiguilles d'impact verticales et micro-blocs nets sur les transitoires.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BANDES, NB_POINTS_OSCILLO};
use std::f32::consts::TAU;
use toile::{Couleur, Disque, Image, Toile};

const NB_STRATES: usize = 7;
const CAP_RUBAN: usize = 168;

/// Paramètres fréquentiels et cinématiques fixes d'une strate sismique (du fond aigu vers l'avant grave).
#[derive(Clone, Copy)]
struct DefStrate {
    bande_debut: usize,
    bande_fin: usize,
    /// Cadence d'échantillonnage du ruban en Hz : plus lente au fond, plus rapide au premier plan.
    vitesse_hz: f32,
    /// Profondeur normalisée (`0.0` = fond haut/aigus, `1.0` = premier plan bas/sub-graves).
    profondeur: f32,
    /// Gain vertical propre à la strate.
    amplitude: f32,
    /// Incrément de phase de la porteuse sismique par pas d'échantillon.
    pulsation: f32,
    /// Poids du détecteur global `beat_pulse` sur les transitoires de cette strate.
    poids_beat: f32,
    /// Repère fréquentiel affiché sur la marge gauche.
    etiquette: &'static str,
}

const DEFS_STRATES: [DefStrate; NB_STRATES] = [
    DefStrate {
        bande_debut: 50,
        bande_fin: NB_BANDES,
        vitesse_hz: 26.0,
        profondeur: 0.00,
        amplitude: 0.56,
        pulsation: 1.42,
        poids_beat: 0.04,
        etiquette: "12k",
    },
    DefStrate {
        bande_debut: 38,
        bande_fin: 52,
        vitesse_hz: 31.0,
        profondeur: 0.167,
        amplitude: 0.66,
        pulsation: 1.18,
        poids_beat: 0.06,
        etiquette: "6k",
    },
    DefStrate {
        bande_debut: 28,
        bande_fin: 40,
        vitesse_hz: 36.5,
        profondeur: 0.333,
        amplitude: 0.78,
        pulsation: 0.96,
        poids_beat: 0.10,
        etiquette: "3k",
    },
    DefStrate {
        bande_debut: 19,
        bande_fin: 30,
        vitesse_hz: 43.0,
        profondeur: 0.500,
        amplitude: 0.90,
        pulsation: 0.78,
        poids_beat: 0.16,
        etiquette: "1k",
    },
    DefStrate {
        bande_debut: 11,
        bande_fin: 21,
        vitesse_hz: 50.0,
        profondeur: 0.667,
        amplitude: 1.00,
        pulsation: 0.62,
        poids_beat: 0.28,
        etiquette: "400",
    },
    DefStrate {
        bande_debut: 5,
        bande_fin: 13,
        vitesse_hz: 58.0,
        profondeur: 0.833,
        amplitude: 1.12,
        pulsation: 0.48,
        poids_beat: 0.42,
        etiquette: "140",
    },
    DefStrate {
        bande_debut: 0,
        bande_fin: 6,
        vitesse_hz: 67.0,
        profondeur: 1.000,
        amplitude: 1.24,
        pulsation: 0.36,
        poids_beat: 0.56,
        etiquette: "40",
    },
];

/// Échantillon mémorisé dans le ruban circulaire d'une strate sismique.
#[derive(Clone, Copy, Debug, Default)]
struct EchantillonSismo {
    /// Déplacement signé autour de la ligne de base (`-1.0..=1.0`).
    deplacement: f32,
    /// Enveloppe énergétique instantanée de la tranche fréquentielle (`0.0..=1.0`).
    enveloppe: f32,
    /// Intensité de transitoire/attaque (`0.0..=1.0`), pilote aiguilles et micro-blocs.
    attaque: f32,
}

/// Ruban temporel individuel d'une strate, avec accumulateur fractionnaire sous-pixel.
#[derive(Clone, Debug)]
struct StrateSismo {
    ruban: Vec<EchantillonSismo>,
    tete: usize,
    accum_pas: f32,
    niveau_lisse: f32,
    niveau_lent: f32,
    phase_porteuse: f32,
    compteur_ech: u64,
}

impl StrateSismo {
    fn nouveau(phase_init: f32) -> Self {
        Self {
            ruban: vec![EchantillonSismo::default(); CAP_RUBAN],
            tete: 0,
            accum_pas: 0.0,
            niveau_lisse: 0.04,
            niveau_lent: 0.04,
            phase_porteuse: phase_init,
            compteur_ech: 0,
        }
    }

    #[inline]
    fn echantillon(&self, age_depuis_gauche: usize) -> EchantillonSismo {
        // age_depuis_gauche = 0 -> le plus ancien (bord gauche)
        // age_depuis_gauche = CAP_RUBAN - 1 -> le plus récent (bord droit)
        let idx = (self.tete + age_depuis_gauche) % CAP_RUBAN;
        self.ruban[idx]
    }
}

/// État persistant des sept rubans sismiques en parallaxe.
#[derive(Clone, Debug)]
pub struct EtatSismographe {
    strates: Vec<StrateSismo>,
    energie_lisse: f32,
    beat_lisse: f32,
    graine: u64,
}

impl Default for EtatSismographe {
    fn default() -> Self {
        let mut strates = Vec::with_capacity(NB_STRATES);
        for i in 0..NB_STRATES {
            strates.push(StrateSismo::nouveau(i as f32 * 0.91));
        }
        let mut etat = Self {
            strates,
            energie_lisse: 0.14,
            beat_lisse: 0.0,
            graine: 0x5150_9A7E_3141_5927,
        };

        // Pré-chauffage léger pour disposer de courbes continues sur toute la largeur dès l'image 0
        let dt = 1.0 / 60.0;
        for pas in 0..140 {
            let t = pas as f32 * dt;
            let mut trame = TrameAnalyse::default();
            let onde_calme = 0.09 + 0.07 * (t * 1.9).sin().abs();
            for (b, val) in trame.bandes.iter_mut().enumerate() {
                let u = b as f32 / NB_BANDES as f32;
                *val = (onde_calme * (0.65 + 0.35 * (t * 2.4 + u * 8.0).cos().abs())).clamp(0.0, 0.35);
            }
            trame.energie_moyenne = onde_calme;
            trame.beat_pulse = 0.0;
            etat.avancer(dt, &trame);
        }
        etat
    }
}

impl EtatSismographe {
    #[inline]
    fn alea_sym(&mut self) -> f32 {
        let mut x = self.graine;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.graine = x;
        let u = ((x >> 40) as f32) / ((1u64 << 24) as f32);
        u * 2.0 - 1.0
    }

    /// Fait défiler les sept rubans fréquentiels à leur vitesse parallaxe propre.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt_s = dt.clamp(0.001, 0.05);

        let e_cible = trame.energie_moyenne.clamp(0.0, 1.0);
        let taux_e = if e_cible > self.energie_lisse { 16.0 } else { 5.5 };
        self.energie_lisse += (e_cible - self.energie_lisse) * (1.0 - (-dt_s * taux_e).exp());

        let beat_cible = trame.beat_pulse.clamp(0.0, 1.0);
        let taux_beat = if beat_cible > self.beat_lisse { 30.0 } else { 8.0 };
        self.beat_lisse += (beat_cible - self.beat_lisse) * (1.0 - (-dt_s * taux_beat).exp());

        // Légère accélération globale sur les passages denses, sans rompre la parallaxe
        let facteur_vitesse = 0.90 + 0.24 * self.energie_lisse + 0.14 * self.beat_lisse;

        for idx_s in 0..NB_STRATES {
            let def = DEFS_STRATES[idx_s];
            let brut = moyenne_tranche(&trame.bandes, def.bande_debut, def.bande_fin);
            let pic_tranche = max_tranche(&trame.pics, def.bande_debut, def.bande_fin);

            let (a_monte, a_desc) = (1.0 - (-dt_s * 26.0).exp(), 1.0 - (-dt_s * 9.5).exp());
            let a_lent = 1.0 - (-dt_s * 3.2).exp();

            let niveau_lisse;
            let niveau_lent;
            {
                let strate = &mut self.strates[idx_s];
                let k = if brut > strate.niveau_lisse { a_monte } else { a_desc };
                strate.niveau_lisse = (strate.niveau_lisse + (brut - strate.niveau_lisse) * k).clamp(0.0, 1.0);
                strate.niveau_lent = (strate.niveau_lent + (brut - strate.niveau_lent) * a_lent).clamp(0.0, 1.0);
                niveau_lisse = strate.niveau_lisse;
                niveau_lent = strate.niveau_lent;

                strate.accum_pas += dt_s * def.vitesse_hz * facteur_vitesse;
            }

            let mut pas_faits = 0usize;
            while self.strates[idx_s].accum_pas >= 1.0 && pas_faits < 4 {
                let bruit = self.alea_sym();
                let strate = &mut self.strates[idx_s];
                strate.accum_pas -= 1.0;
                pas_faits += 1;
                strate.compteur_ech = strate.compteur_ech.wrapping_add(1);

                // Détection de transitoire propre à la tranche + renfort beat sur les graves
                let saut = (brut - niveau_lent).max(0.0);
                let saut_rapide = (brut - niveau_lisse).max(0.0);
                let attaque = (saut * 3.1 + saut_rapide * 2.4 + beat_cible * def.poids_beat)
                    .clamp(0.0, 1.0);

                // Porteuse sismique combinée avec un extrait réel de l'oscilloscope stéréo
                strate.phase_porteuse =
                    (strate.phase_porteuse + def.pulsation * (0.85 + 0.55 * niveau_lisse + 0.35 * attaque))
                        .rem_euclid(TAU * 64.0);
                let osc_idx = ((strate.compteur_ech as usize) * (5 + idx_s * 3)) % NB_POINTS_OSCILLO;
                let osc_ech = if idx_s % 2 == 0 {
                    trame.oscillo_g[osc_idx]
                } else {
                    trame.oscillo_d[osc_idx]
                }
                .clamp(-1.0, 1.0);

                let porteuse = strate.phase_porteuse.sin() * 0.68
                    + (strate.phase_porteuse * 2.13 + 0.7).sin() * 0.24
                    + bruit * 0.08;
                let onde = (0.58 * porteuse + 0.42 * osc_ech).clamp(-1.0, 1.0);

                // Enveloppe nette : micro-frémissement de ligne au silence, ample excursion sur le signal
                let enveloppe = (niveau_lisse * 0.78 + pic_tranche * 0.22).clamp(0.0, 1.0);
                let amp = (0.018 + enveloppe.powf(0.92) * 0.88 + attaque * 0.26).clamp(0.0, 1.0);
                let deplacement = (onde * amp).clamp(-1.0, 1.0);

                let slot = strate.tete;
                strate.ruban[slot] = EchantillonSismo {
                    deplacement,
                    enveloppe,
                    attaque,
                };
                strate.tete = (slot + 1) % CAP_RUBAN;
            }
        }
    }
}

#[inline]
fn opaque(c: Couleur) -> Couleur {
    Couleur([c.0[0], c.0[1], c.0[2], 255])
}

#[inline]
fn moyenne_tranche(bandes: &[f32; NB_BANDES], debut: usize, fin: usize) -> f32 {
    let a = debut.min(NB_BANDES);
    let b = fin.min(NB_BANDES).max(a + 1).min(NB_BANDES);
    let mut somme = 0.0_f32;
    for &v in &bandes[a..b] {
        somme += v;
    }
    (somme / (b - a).max(1) as f32).clamp(0.0, 1.0)
}

#[inline]
fn max_tranche(pics: &[f32; NB_BANDES], debut: usize, fin: usize) -> f32 {
    let a = debut.min(NB_BANDES);
    let b = fin.min(NB_BANDES).max(a + 1).min(NB_BANDES);
    let mut pic = 0.0_f32;
    for &v in &pics[a..b] {
        if v > pic {
            pic = v;
        }
    }
    pic.clamp(0.0, 1.0)
}

/// Résout la couleur d'un segment de strate selon la palette, la profondeur, l'enveloppe et l'attaque.
#[inline]
fn couleur_strate(
    c: &CouleursVisu,
    profondeur: f32,
    enveloppe: f32,
    attaque: f32,
) -> Couleur {
    let pri = opaque(c.primaire);
    let sec = opaque(c.secondaire);
    let crete = opaque(c.crete);
    let fond = opaque(c.fond);

    // Profondeur visuelle : strates du fond plus discrètes, premier plan net et contrasté
    let poids_prof = 0.42 + 0.58 * profondeur.powf(1.10);
    let alpha_base = (poids_prof * (0.42 + 0.52 * enveloppe + 0.24 * attaque)).clamp(0.20, 0.96);
    let alpha = if c.clair {
        (alpha_base * 1.15).clamp(0.28, 0.98)
    } else {
        alpha_base
    };

    let base_neutre = melanger(melanger(fond, sec, 0.62 + 0.38 * profondeur), crete, profondeur * 0.48 + enveloppe * 0.34);

    let teinte = match c.palette {
        PaletteVisu::NoirEtBlanc => melanger(sec, crete, (0.35 + 0.45 * profondeur + 0.30 * enveloppe).clamp(0.0, 1.0)),
        PaletteVisu::Monochrome => melanger(base_neutre, crete, (0.25 + 0.55 * enveloppe + 0.25 * attaque).clamp(0.0, 1.0)),
        PaletteVisu::Accent => {
            // Traits secs neutres, bascule franche vers c.primaire puis c.crete sur attaques et fortes crêtes
            let w_acc = ((enveloppe - 0.44) * 1.45).max(attaque * 0.95).clamp(0.0, 0.88);
            let col = melanger(base_neutre, pri, w_acc * (0.55 + 0.45 * profondeur));
            if attaque > 0.62 || enveloppe > 0.82 {
                melanger(col, crete, ((attaque.max(enveloppe) - 0.62) / 0.38 * 0.55).clamp(0.0, 0.55))
            } else {
                col
            }
        }
        PaletteVisu::Duo => {
            let teinte_prof = melanger(sec, pri, profondeur);
            let col = melanger(base_neutre, teinte_prof, (0.38 + 0.46 * enveloppe).clamp(0.0, 0.86));
            melanger(col, crete, (attaque * 0.45).clamp(0.0, 0.45))
        }
        PaletteVisu::Gradient => {
            let t = (0.18 + 0.50 * profondeur + 0.32 * enveloppe).clamp(0.0, 1.0);
            melanger(base_neutre, c.rampe(t), (0.45 + 0.48 * enveloppe.max(attaque)).clamp(0.0, 0.92))
        }
        PaletteVisu::HaloRealiste => {
            let teinte_prof = melanger(sec, pri, (0.20 + 0.80 * profondeur).clamp(0.0, 1.0));
            let col = melanger(base_neutre, teinte_prof, (0.34 + 0.46 * enveloppe).clamp(0.0, 0.82));
            melanger(col, crete, (attaque * 0.42).clamp(0.0, 0.42))
        }
    };

    teinte.alpha(alpha)
}

/// Peint les sept strates sismiques en parallaxe, leur grille fine et leurs marqueurs d'impact.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    _trame: &TrameAnalyse,
    etat: &EtatSismographe,
    densite: f32,
) {
    rect(img, rep, z, c.fond);
    if z.l < 36.0 || z.h < 36.0 {
        return;
    }

    let haute_densite = theme.budget != BudgetGraphique::Sobre;
    let pas_ech: usize = if haute_densite { 1 } else { 2 };
    let nb_vis = CAP_RUBAN - 2;

    let marge_haut = (z.h * 0.12).clamp(18.0, 38.0);
    let marge_bas = (z.h * 0.11).clamp(16.0, 34.0);
    let h_utile = (z.h - marge_haut - marge_bas).max(24.0);
    let marge_gauche_base = if z.l >= 220.0 { 32.0 } else { 10.0 };
    let marge_droite_base = 12.0_f32;
    let l_avant = (z.l - marge_gauche_base - marge_droite_base).max(20.0);
    let cx = z.x + marge_gauche_base + l_avant * 0.5;

    let col_grille_v = opaque(c.grille).alpha(if c.clair { 0.58 } else { 0.72 });
    let col_grille_h = opaque(c.grille).alpha(if c.clair { 0.72 } else { 0.84 });

    // 1. Très fine grille de mesure en arrière-plan (divisions temporelles + rails latéraux de perspective)
    let nb_div_x: usize = if z.l >= 320.0 { 8 } else { 4 };
    for d in 0..=nb_div_x {
        let u = d as f32 / nb_div_x as f32;
        let x_haut = cx + (u - 0.5) * l_avant * 0.88;
        let x_bas = cx + (u - 0.5) * l_avant;
        let alpha_div = if d == 0 || d == nb_div_x { 1.0 } else { 0.58 };
        ligne(
            img,
            rep,
            x_haut,
            z.y + marge_haut * 0.75,
            x_bas,
            z.bas() - marge_bas * 0.55,
            col_grille_v.alpha(alpha_div),
            0.70,
        );
    }

    let pri = opaque(c.primaire);
    let crete = opaque(c.crete);
    let sec = opaque(c.secondaire);

    let mut impacts_aiguilles: Vec<(f32, f32, f32, Couleur)> = Vec::with_capacity(64);
    let mut impacts_blocs: Vec<(Zone, Couleur)> = Vec::with_capacity(96);
    let mut impacts_points: Vec<Disque> = Vec::with_capacity(64);
    let mut tete_stylets: Vec<Disque> = Vec::with_capacity(NB_STRATES);
    let mut etiquettes_strates: Vec<(f32, &'static str)> = Vec::with_capacity(NB_STRATES);

    // 2. Tracé des 7 strates du fond (aigus, haut) vers le premier plan (sub-graves, bas)
    for (idx_s, def) in DEFS_STRATES.iter().enumerate() {
        let strate = &etat.strates[idx_s];
        let prof = def.profondeur;
        // Perspective verticale douce : les strates s'espacent légèrement vers le premier plan
        let prof_persp = prof.powf(1.16);
        let y_base = z.y + marge_haut + prof_persp * h_utile;

        // Légère convergence perspective horizontale (88 % au fond -> 100 % devant)
        let echelle_x = 0.88 + 0.12 * prof_persp;
        let l_strate = l_avant * echelle_x;
        let x_debut = cx - l_strate * 0.5;
        let x_fin = x_debut + l_strate;

        // Ligne de base calibrée + amorces de graduation aux extrémités
        ligne(img, rep, x_debut, y_base, x_fin, y_base, col_grille_h, 0.65);
        ligne(img, rep, x_debut - 4.0, y_base, x_debut, y_base, sec.alpha(0.38), 0.80);
        ligne(img, rep, x_fin, y_base, x_fin + 4.0, y_base, sec.alpha(0.38), 0.80);

        if z.l >= 220.0 && z.h >= 120.0 {
            etiquettes_strates.push((y_base - 4.5, def.etiquette));
        }

        // Hauteur maximale autorisée par strate (proportionnelle à l'interligne et à la profondeur)
        let amp_px = (h_utile / NB_STRATES as f32) * (0.48 + 0.42 * prof_persp) * def.amplitude;
        let pas_x = l_strate / (nb_vis - 1) as f32;
        let decal_sous_px = strate.accum_pas.clamp(0.0, 1.0) * pas_x;
        let ep_base = 0.68 + 0.52 * prof_persp;

        // Collecte des sommets de la strate pour tracer le fil sismique + ses impacts nets
        let mut prec: Option<(f32, f32, EchantillonSismo)> = None;
        let mut dernier_x_impact = f32::NEG_INFINITY;
        let ecart_min_impact = (l_strate * 0.042).clamp(12.0, 28.0);
        let mut dernier_pt = [x_fin, y_base];
        let mut derniere_env = 0.0_f32;

        let mut i = 0usize;
        while i < nb_vis {
            let ech = strate.echantillon(i + 1);
            let x_brut = x_debut + i as f32 * pas_x - decal_sous_px;
            let x = x_brut.clamp(x_debut, x_fin);
            let u = ((x - x_debut) / l_strate.max(1.0)).clamp(0.0, 1.0);
            // Atténuation douce en sortie gauche pour éviter toute coupure sèche
            let env_bord = (u / 0.065).clamp(0.0, 1.0);
            let py = (y_base - ech.deplacement * amp_px * env_bord)
                .clamp(z.y + 4.0, z.bas() - 4.0);

            if let Some((px0, py0, ech0)) = prec {
                if x > px0 + 0.05 {
                    let env_seg = 0.5 * (ech0.enveloppe + ech.enveloppe);
                    let att_seg = ech0.attaque.max(ech.attaque);
                    let col = couleur_strate(c, prof, env_seg, att_seg);

                    // Léger écho de profondeur en mode Riche (filet fantôme discret sous la courbe)
                    if theme.budget == BudgetGraphique::Riche && env_seg > 0.14 {
                        let dec_echo = 1.6 + 1.2 * prof_persp;
                        ligne(
                            img,
                            rep,
                            px0,
                            (py0 + dec_echo).min(z.bas() - 3.0),
                            x,
                            (py + dec_echo).min(z.bas() - 3.0),
                            col.alpha(if c.clair { 0.24 } else { 0.18 }),
                            0.60,
                        );
                    }

                    let ep = ep_base + 0.28 * env_seg * (0.45 + 0.55 * prof_persp);
                    ligne(img, rep, px0, py0, x, py, col, ep);
                }
            }

            // Marqueurs d'attaque / transitoire : aiguille verticale fine + micro-bloc rectangulaire net
            let seuil_attaque = if haute_densite { 0.34 } else { 0.44 };
            if ech.attaque > seuil_attaque
                && env_bord > 0.35
                && x - dernier_x_impact >= ecart_min_impact
                && x < x_fin - 4.0
            {
                dernier_x_impact = x;
                let force = ((ech.attaque - seuil_attaque) / (1.0 - seuil_attaque)).clamp(0.0, 1.0);
                let est_fort = force > 0.46 || ech.enveloppe > 0.66;
                let col_imp = if est_fort { pri } else { crete };

                // Fin trait vertical d'impact de la ligne de base jusqu'au-delà de la crête
                let signe = if py <= y_base { -1.0 } else { 1.0 };
                let elan = (4.0 + 10.0 * force * (0.55 + 0.45 * prof_persp)).min(amp_px * 0.72);
                let y_pointe = (py + signe * elan).clamp(z.y + 4.0, z.bas() - 4.0);
                impacts_aiguilles.push((
                    x,
                    y_base,
                    y_pointe,
                    col_imp.alpha((0.26 + 0.48 * force).clamp(0.20, 0.78)),
                ));

                // Micro-bloc rectangulaire net à la pointe de l'impact (clin d'œil à Décibel)
                let bw = (2.0 + 1.4 * prof_persp).clamp(2.0, 3.4);
                let bh = (2.0 + 3.4 * force).clamp(2.0, 5.4);
                impacts_blocs.push((
                    Zone::new(x - bw * 0.5, py - bh * 0.5, bw, bh),
                    col_imp.alpha((0.68 + 0.30 * force).clamp(0.60, 0.98)),
                ));

                // Micro-repère carré sur la ligne de base pour ancrer la mesure
                if haute_densite {
                    impacts_blocs.push((
                        Zone::new(x - 1.0, y_base - 1.0, 2.0, 2.0),
                        crete.alpha(0.45 + 0.35 * force),
                    ));
                }

                // Point optique sec en lot (additif en sombre, normal en clair)
                if force > 0.30 {
                    let r_pt = (0.95 + 0.65 * force * (0.6 + 0.4 * prof_persp)).clamp(0.95, 1.65);
                    impacts_points.push(Disque::plein(
                        [x, py],
                        r_pt,
                        col_imp.alpha((0.35 + 0.50 * force).clamp(0.28, 0.88)),
                        rep,
                    ));
                }
            }

            dernier_pt = [x, py];
            derniere_env = ech.enveloppe;
            prec = Some((x, py, ech));
            i += pas_ech;
        }

        // Stylet d'inscription actif au bord droit de chaque strate
        let col_stylet = if derniere_env > 0.48 { pri } else { crete };
        tete_stylets.push(Disque::plein(
            dernier_pt,
            (1.15 + 0.65 * prof_persp + 0.40 * derniere_env).clamp(1.15, 2.20),
            col_stylet.alpha((0.55 + 0.42 * derniere_env).clamp(0.50, 0.96)),
            rep,
        ));
    }

    // 3. Lots regroupés par primitive GPU : aiguilles, micro-blocs, points optiques puis légendes
    for &(x, y0, y1, col) in &impacts_aiguilles {
        ligne(img, rep, x, y0, x, y1, col, 0.72);
    }
    for &(zb, col) in &impacts_blocs {
        rect(img, rep, zb, col);
    }
    if !impacts_points.is_empty() {
        img.disques(&impacts_points, c.melange());
    }
    if !tete_stylets.is_empty() {
        img.disques(&tete_stylets, c.melange());
    }

    // 4. Repères fréquentiels discrets et micro-légende
    let col_etiquette = sec.alpha(if c.clair { 0.62 } else { 0.48 });
    for &(y_et, lbl) in &etiquettes_strates {
        texte(
            toile,
            img,
            rep,
            lbl,
            &theme.police_mono,
            7.2,
            500.0,
            z.x + 8.0,
            y_et,
            col_etiquette,
            densite,
        );
    }
    if z.l >= 140.0 && z.h >= 68.0 {
        texte(
            toile,
            img,
            rep,
            "[ SISMOGRAPHE ]",
            &theme.police_mono,
            9.0,
            600.0,
            z.x + 10.0,
            z.y + 8.0,
            sec.alpha(0.65),
            densite,
        );
    }
}
