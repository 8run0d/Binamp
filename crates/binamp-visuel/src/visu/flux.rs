//! Visualisation « Flux » : champ de courant vectoriel analytique (sinusoïdes croisées dérivantes
//! à divergence nulle et tourbillon central subtil) parcouru par des particules fines à traînées
//! mémorisées de 7 points, réactives aux graves, médiums et aigus.

use crate::dessin::{ligne, rect, texte, Zone};
use crate::theme::{melanger, BudgetGraphique, ThemeBinamp};
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use binamp_audio::{TrameAnalyse, NB_BANDES};
use std::f32::consts::TAU;
use toile::{Couleur, Disque, Image, Melange, Toile};

const NB_PARTICULES_MAX: usize = 144;
const LONGUEUR_TRAINEE: usize = 7;
/// Cadence d'archivage des positions de traînée (indépendante de la fréquence d'écran 30/60/120 Hz).
const CADENCE_TRAINEE_HZ: f32 = 34.0;

/// Particule glissant le long des lignes de courant avec une mémoire de 7 positions.
#[derive(Clone, Copy, Debug)]
struct ParticuleFlux {
    /// Positions en coordonnées normalisées centrées (`-1..1`), `trainee[0]` étant la tête courante.
    trainee: [[f32; 2]; LONGUEUR_TRAINEE],
    /// Nombre de positions valides dans `trainee` (`1..=LONGUEUR_TRAINEE`).
    nb_valides: u8,
    /// Âge normalisé (`0.0..=1.0`) pour un fondu d'entrée/sortie sans coupure.
    age: f32,
    duree_vie: f32,
    vitesse_propre: f32,
    bande_idx: u8,
    phase_scint: f32,
    est_accent: bool,
}

/// État persistant du champ de courant et de son essaim de particules.
#[derive(Clone, Debug)]
pub struct EtatFlux {
    particules: Vec<ParticuleFlux>,
    temps: f32,
    angle_champ: f32,
    accum_trainee: f32,
    basses_lisses: f32,
    mediums_lisses: f32,
    aigus_lisses: f32,
    energie_lisse: f32,
    beat_lisse: f32,
    bandes_lisses: [f32; NB_BANDES],
    graine: u64,
}

impl Default for EtatFlux {
    fn default() -> Self {
        let mut etat = Self {
            particules: Vec::with_capacity(NB_PARTICULES_MAX),
            temps: 1.2,
            angle_champ: 0.35,
            accum_trainee: 0.0,
            basses_lisses: 0.16,
            mediums_lisses: 0.15,
            aigus_lisses: 0.12,
            energie_lisse: 0.16,
            beat_lisse: 0.0,
            bandes_lisses: [0.14; NB_BANDES],
            graine: 0xF100_C0DE_8247_5319,
        };

        for i in 0..NB_PARTICULES_MAX {
            let p = etat.nouvelle_particule(i, true);
            etat.particules.push(p);
        }

        // Pré-chauffage doux pour que les 7 positions de traînée forment déjà des courbes dès l'image 0
        let dt = 1.0 / 60.0;
        let mut trame = TrameAnalyse::default();
        trame.energie_basses = 0.18;
        trame.energie_mediums = 0.16;
        trame.energie_aigus = 0.12;
        trame.energie_moyenne = 0.16;
        trame.bandes.fill(0.16);
        for _ in 0..75 {
            etat.avancer(dt, &trame);
        }
        etat
    }
}

impl EtatFlux {
    #[inline]
    fn alea_01(&mut self) -> f32 {
        let mut x = self.graine;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.graine = x;
        ((x >> 40) as f32) / ((1u64 << 24) as f32)
    }

    fn nouvelle_particule(&mut self, indice: usize, age_etale: bool) -> ParticuleFlux {
        // Répartition homogène avec légère densité organique autour de la zone centrale
        let x = (self.alea_01() * 2.0 - 1.0) * 0.96;
        let y = (self.alea_01() * 2.0 - 1.0) * 0.96;
        let age = if age_etale { self.alea_01() * 0.85 } else { 0.0 };
        let duree_vie = 3.0 + self.alea_01() * 3.4;
        let vitesse_propre = 0.78 + self.alea_01() * 0.48;
        let bande_idx = ((indice * 17 + (self.alea_01() * 11.0) as usize) % NB_BANDES) as u8;
        let phase_scint = self.alea_01() * TAU;

        ParticuleFlux {
            trainee: [[x, y]; LONGUEUR_TRAINEE],
            nb_valides: 1,
            age,
            duree_vie,
            vitesse_propre,
            bande_idx,
            phase_scint,
            est_accent: indice % 5 == 0,
        }
    }

    /// Fait évoluer le champ vectoriel, advecte les particules en RK2 et archive leurs traînées.
    pub fn avancer(&mut self, dt: f32, trame: &TrameAnalyse) {
        let dt_s = dt.clamp(0.001, 0.05);

        let b_cible = trame.energie_basses.clamp(0.0, 1.0);
        let taux_b = if b_cible > self.basses_lisses { 18.0 } else { 5.8 };
        self.basses_lisses += (b_cible - self.basses_lisses) * (1.0 - (-dt_s * taux_b).exp());

        let m_cible = trame.energie_mediums.clamp(0.0, 1.0);
        let taux_m = if m_cible > self.mediums_lisses { 14.0 } else { 5.0 };
        self.mediums_lisses += (m_cible - self.mediums_lisses) * (1.0 - (-dt_s * taux_m).exp());

        let a_cible = trame.energie_aigus.clamp(0.0, 1.0);
        let taux_a = if a_cible > self.aigus_lisses { 20.0 } else { 7.5 };
        self.aigus_lisses += (a_cible - self.aigus_lisses) * (1.0 - (-dt_s * taux_a).exp());

        let e_cible = trame.energie_moyenne.clamp(0.0, 1.0);
        let taux_e = if e_cible > self.energie_lisse { 15.0 } else { 5.2 };
        self.energie_lisse += (e_cible - self.energie_lisse) * (1.0 - (-dt_s * taux_e).exp());

        let beat_cible = trame.beat_pulse.clamp(0.0, 1.0);
        let taux_beat = if beat_cible > self.beat_lisse { 28.0 } else { 7.5 };
        self.beat_lisse += (beat_cible - self.beat_lisse) * (1.0 - (-dt_s * taux_beat).exp());

        let a_bm = 1.0 - (-dt_s * 18.0).exp();
        let a_bd = 1.0 - (-dt_s * 6.5).exp();
        for (dst, &src) in self.bandes_lisses.iter_mut().zip(trame.bandes.iter()) {
            let cible = src.clamp(0.0, 1.0);
            let k = if cible > *dst { a_bm } else { a_bd };
            *dst = (*dst + (cible - *dst) * k).clamp(0.0, 1.0);
        }

        // Dérive temporelle douce + rotation lente du champ pilotée par les médiums
        self.temps += dt_s * (0.36 + 0.58 * self.energie_lisse + 0.30 * self.basses_lisses);
        if self.temps > 10_000.0 {
            self.temps -= 10_000.0;
        }
        self.angle_champ =
            (self.angle_champ + dt_s * (0.09 + 0.34 * self.mediums_lisses + 0.12 * self.beat_lisse))
                .rem_euclid(TAU);

        // Vitesse d'advection pilotée par les graves (pulsion de courant)
        let vitesse_advection =
            0.22 + 0.42 * self.basses_lisses + 0.34 * self.beat_lisse + 0.14 * self.energie_lisse;

        // Cadence fixe d'archivage pour garder une longueur de traînée constante à 30, 60 ou 120 Hz
        self.accum_trainee += dt_s * CADENCE_TRAINEE_HZ;
        let archiver_point = if self.accum_trainee >= 1.0 {
            self.accum_trainee = self.accum_trainee.fract();
            true
        } else {
            false
        };

        let temps = self.temps;
        let angle = self.angle_champ;
        let mediums = self.mediums_lisses;
        let beat = self.beat_lisse;
        let aigus = self.aigus_lisses;

        for i in 0..self.particules.len() {
            let mut p = self.particules[i];

            if archiver_point {
                let nb = (p.nb_valides as usize).min(LONGUEUR_TRAINEE);
                let limite = nb.min(LONGUEUR_TRAINEE - 1);
                for k in (1..=limite).rev() {
                    p.trainee[k] = p.trainee[k - 1];
                }
                if (p.nb_valides as usize) < LONGUEUR_TRAINEE {
                    p.nb_valides += 1;
                }
            }

            // Intégration RK2 (point milieu) pour des courbes lisses sans dérive angulaire
            let [x0, y0] = p.trainee[0];
            let pas = dt_s * vitesse_advection * p.vitesse_propre;
            let [vx1, vy1] = champ_vecteur(x0, y0, temps, angle, mediums, beat);
            let [vx2, vy2] = champ_vecteur(
                x0 + vx1 * pas * 0.5,
                y0 + vy1 * pas * 0.5,
                temps,
                angle,
                mediums,
                beat,
            );
            let nx = x0 + vx2 * pas;
            let ny = y0 + vy2 * pas;

            p.trainee[0] = [nx, ny];
            p.age += dt_s / p.duree_vie;
            p.phase_scint = (p.phase_scint + dt_s * (3.2 + 9.5 * aigus)).rem_euclid(TAU);

            let hors_zone = nx.abs() > 1.08 || ny.abs() > 1.08 || !nx.is_finite() || !ny.is_finite();
            if hors_zone || p.age >= 1.0 {
                self.particules[i] = self.nouvelle_particule(i, false);
            } else {
                self.particules[i] = p;
            }
        }
    }
}

/// Évalue le champ vectoriel fluide en `(x, y)` dans `[-1.08, 1.08]^2` :
/// fonction de courant à divergence nulle (sinusoïdes croisées) + tourbillon central subtil.
#[inline]
fn champ_vecteur(x: f32, y: f32, temps: f32, angle_champ: f32, mediums: f32, beat: f32) -> [f32; 2] {
    let (sa, ca) = angle_champ.sin_cos();
    let rx = x * ca + y * sa;
    let ry = -x * sa + y * ca;

    // 1. Sinusoïdes croisées dérivant lentement (v_rx = dψ/dry, v_ry = -dψ/drx -> div = 0)
    let k1 = 2.15_f32;
    let a1 = k1 * rx + temps * 0.42;
    let b1 = k1 * ry - temps * 0.31;
    let vx1 = -a1.sin() * b1.sin();
    let vy1 = -a1.cos() * b1.cos();

    let k2 = 3.25_f32;
    let arg2 = k2 * rx - k2 * 0.72 * ry + temps * 0.56 + 1.35;
    let s2 = arg2.sin();
    let vx2 = 0.50 * 0.72 * s2;
    let vy2 = 0.50 * s2;

    let k3 = 4.40_f32;
    let amp3 = 0.16 + 0.28 * mediums;
    let arg3 = k3 * 0.65 * rx + k3 * 0.85 * ry - temps * 0.48 + 2.40;
    let c3 = arg3.cos();
    let vx3 = amp3 * 0.85 * c3;
    let vy3 = -amp3 * 0.65 * c3;

    let vx_r = vx1 + vx2 + vx3;
    let vy_r = vy1 + vy2 + vy3;

    // Rotation inverse dans le repère de l'écran
    let vx_onde = vx_r * ca - vy_r * sa;
    let vy_onde = vx_r * sa + vy_r * ca;

    // 2. Tourbillon central subtil dont la courbure répond aux médiums
    let r2 = x * x + y * y;
    let force_vortex = (0.36 + 0.46 * mediums) / (0.34 + r2 * 1.45);
    let vx_vortex = -y * force_vortex;
    let vy_vortex = x * force_vortex;

    // 3. Pulsion radiale contenue sur les impacts de graves + légère dérive directionnelle
    let pulse = beat * 0.24 * (-r2 * 1.60).exp();
    let mut vx = vx_onde * 0.66 + vx_vortex + x * pulse + 0.08 * ca;
    let mut vy = vy_onde * 0.66 + vy_vortex + y * pulse + 0.08 * sa;

    let norm = (vx * vx + vy * vy).sqrt();
    if norm > 1.40 {
        let echelle = 1.40 / norm;
        vx *= echelle;
        vy *= echelle;
    }
    [vx, vy]
}

#[inline]
fn opaque(c: Couleur) -> Couleur {
    Couleur([c.0[0], c.0[1], c.0[2], 255])
}

/// Coupe un segment 2D dans le rectangle `z` (algorithme de Liang-Barsky).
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

/// Résout la teinte d'une ligne de courant selon la palette, l'énergie spectrale et son rôle d'accent.
#[inline]
fn couleur_flux(
    c: &CouleursVisu,
    est_accent: bool,
    energie_particule: f32,
    beat: f32,
    ratio_bande: f32,
) -> Couleur {
    let pri = opaque(c.primaire);
    let sec = opaque(c.secondaire);
    let crete = opaque(c.crete);

    let base_neutre = melanger(sec, crete, (0.32 + 0.56 * energie_particule + 0.16 * beat).clamp(0.0, 1.0));

    match c.palette {
        PaletteVisu::NoirEtBlanc => melanger(sec, crete, (0.45 + 0.55 * energie_particule).clamp(0.0, 1.0)),
        PaletteVisu::Monochrome => melanger(sec, pri, (0.35 + 0.55 * energie_particule).clamp(0.0, 1.0)),
        PaletteVisu::Accent => {
            if est_accent {
                let w = (0.48 + 0.46 * energie_particule + 0.18 * beat).clamp(0.0, 0.94);
                let col = melanger(base_neutre, pri, w);
                if energie_particule > 0.78 {
                    melanger(col, crete, ((energie_particule - 0.78) / 0.22 * 0.45).clamp(0.0, 0.45))
                } else {
                    col
                }
            } else if energie_particule > 0.65 || beat > 0.55 {
                let w = ((energie_particule - 0.65) / 0.35).max((beat - 0.55) / 0.45).clamp(0.0, 0.52);
                melanger(base_neutre, pri, w)
            } else {
                base_neutre
            }
        }
        PaletteVisu::Duo => {
            let teinte = if est_accent { pri } else { sec };
            let col = melanger(base_neutre, teinte, (0.38 + 0.50 * energie_particule).clamp(0.0, 0.88));
            melanger(col, crete, (beat * 0.32).clamp(0.0, 0.32))
        }
        PaletteVisu::Gradient => {
            let t = (0.22 + 0.48 * ratio_bande + 0.30 * energie_particule).clamp(0.0, 1.0);
            melanger(base_neutre, c.rampe(t), (0.46 + 0.46 * energie_particule).clamp(0.0, 0.92))
        }
        PaletteVisu::HaloRealiste => {
            let teinte = if est_accent { pri } else { sec };
            melanger(base_neutre, teinte, (0.36 + 0.48 * energie_particule).clamp(0.0, 0.84))
        }
    }
}

/// Peint le champ vectoriel « Flux » : repère polaire discret, traînées fines et têtes scintillantes.
#[allow(clippy::too_many_arguments)]
pub fn peindre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    c: &CouleursVisu,
    z: Zone,
    trame: &TrameAnalyse,
    etat: &EtatFlux,
    densite: f32,
) {
    rect(img, rep, z, c.fond);
    if z.l < 28.0 || z.h < 28.0 {
        return;
    }

    let [cx, cy] = z.centre();
    let demi_l = z.l * 0.5;
    let demi_h = z.h * 0.5;
    let cote = z.l.min(z.h);
    let saut_max_2 = (z.l.max(z.h) * 0.25).powi(2);

    let energie = (etat.energie_lisse * 0.78 + trame.energie_moyenne.clamp(0.0, 1.0) * 0.22).clamp(0.0, 1.0);
    let basses = (etat.basses_lisses * 0.75 + trame.energie_basses.clamp(0.0, 1.0) * 0.25).clamp(0.0, 1.0);
    let aigus = (etat.aigus_lisses * 0.72 + trame.energie_aigus.clamp(0.0, 1.0) * 0.28).clamp(0.0, 1.0);
    let beat = etat.beat_lisse.max(trame.beat_pulse.clamp(0.0, 1.0) * 0.90).clamp(0.0, 1.0);

    let col_grille = opaque(c.grille).alpha(if c.clair { 0.56 } else { 0.68 });
    let sec = opaque(c.secondaire);
    let crete = opaque(c.crete);

    // 1. Repères discrets du champ vectoriel (axes fins + anneau de tourbillon central)
    let m = 8.0_f32.min(cote * 0.08);
    ligne(img, rep, z.x + m, cy, z.droite() - m, cy, col_grille.alpha(0.55), 0.65);
    ligne(img, rep, cx, z.y + m, cx, z.bas() - m, col_grille.alpha(0.55), 0.65);

    if theme.budget != BudgetGraphique::Sobre {
        let r_repere = cote * (0.24 + 0.025 * basses);
        let anneau = Disque::plein([cx, cy], r_repere, Couleur::TRANSPARENT, rep)
            .lisere(col_grille.alpha(0.65), 0.70, 0.0, 0.0, 0.0)
            .lisere_seul();
        img.disque(anneau, Melange::Normal);
    }

    let nb_actives: usize = match theme.budget {
        BudgetGraphique::Sobre => 80,
        BudgetGraphique::Equilibre => 140,
        BudgetGraphique::Riche => NB_PARTICULES_MAX,
    }
    .min(etat.particules.len());

    // 2. Fines polylignes de traînées (regroupées en un seul lot de traits GPU)
    let mut tetes: Vec<Disque> = Vec::with_capacity(nb_actives * 2);
    let mult_alpha_theme = if c.clair { 1.24 } else { 1.0 };

    for p in etat.particules.iter().take(nb_actives) {
        let nb_pts = (p.nb_valides as usize).min(LONGUEUR_TRAINEE);
        if nb_pts == 0 {
            continue;
        }

        // Enveloppe douce de naissance et de disparition
        let env_entree = (p.age / 0.14).clamp(0.0, 1.0);
        let env_sortie = ((1.0 - p.age) / 0.18).clamp(0.0, 1.0);
        let env_vie = env_entree.min(env_sortie);
        if env_vie <= 0.02 {
            continue;
        }

        let idx_b = (p.bande_idx as usize).min(NB_BANDES - 1);
        let e_bande = etat.bandes_lisses[idx_b];
        let e_part = (0.45 * energie + 0.55 * e_bande).clamp(0.0, 1.0);
        let ratio_bande = idx_b as f32 / (NB_BANDES - 1) as f32;
        let col_base = couleur_flux(c, p.est_accent, e_part, beat, ratio_bande);

        // Finesse et luminosité modulées fluidement par les graves et l'énergie de bande
        let ep_tete = (0.82 + 0.42 * e_part + 0.24 * basses + 0.16 * beat).clamp(0.75, 1.55);
        let alpha_tete = (env_vie * (0.34 + 0.52 * e_part + 0.16 * beat) * mult_alpha_theme).clamp(0.05, 0.94);

        // Parcours de la queue (nb_pts - 1) vers la tête (0) pour un affinement naturel
        if nb_pts >= 2 {
            let nb_seg = (nb_pts - 1) as f32;
            for k in (1..nb_pts).rev() {
                let a = p.trainee[k];
                let b = p.trainee[k - 1];
                let x0 = cx + a[0] * demi_l;
                let y0 = cy + a[1] * demi_h;
                let x1 = cx + b[0] * demi_l;
                let y1 = cy + b[1] * demi_h;

                // Sécurité contre tout saut numérique éventuel
                let dx = x1 - x0;
                let dy = y1 - y0;
                let d2 = dx * dx + dy * dy;
                if d2 < 0.04 || d2 > saut_max_2 {
                    continue;
                }

                // Progression 0 (queue) -> 1 (tête)
                let prog = (nb_pts - k) as f32 / nb_seg;
                let alpha_seg = (alpha_tete * (0.14 + 0.86 * prog * prog)).clamp(0.03, 0.94);
                let ep_seg = (0.52 + (ep_tete - 0.52) * prog).clamp(0.50, 1.55);

                if let Some((cx0, cy0, cx1, cy1)) = decouper_segment(z, x0, y0, x1, y1) {
                    ligne(img, rep, cx0, cy0, cx1, cy1, col_base.alpha(alpha_seg), ep_seg);
                }
            }
        }

        // Collecte du micro-point de tête avec scintillement fin piloté par les aigus
        let hx = cx + p.trainee[0][0] * demi_l;
        let hy = cy + p.trainee[0][1] * demi_h;
        if z.contient(hx, hy) {
            let onde_scint = (p.phase_scint.sin() * 0.5 + 0.5).powf(2.4);
            let scint = aigus * onde_scint;

            let r_tete = (0.85 + 0.45 * e_part + 0.35 * scint + 0.22 * beat).clamp(0.85, 1.85);
            let alpha_pt = (env_vie * (0.42 + 0.48 * e_part + 0.32 * scint) * mult_alpha_theme)
                .clamp(0.08, 0.96);
            tetes.push(Disque::plein([hx, hy], r_tete, col_base.alpha(alpha_pt), rep));

            // Micro-éclat sec sur les têtes excitées par les aigus (aucun bloom néon)
            if theme.budget != BudgetGraphique::Sobre && (scint > 0.32 || (e_part > 0.62 && beat > 0.38)) {
                let force_eclat = scint.max(beat * 0.65).clamp(0.0, 1.0);
                let r_coeur = (0.68 + 0.42 * force_eclat).clamp(0.68, 1.15);
                let alpha_coeur = (env_vie * (0.30 + 0.58 * force_eclat)).clamp(0.10, 0.90);
                tetes.push(Disque::plein([hx, hy], r_coeur, crete.alpha(alpha_coeur), rep));
            }
        }
    }

    // 3. Rendu en lot unique des têtes de particules (Melange::Ajouter en sombre, Normal en clair)
    if !tetes.is_empty() {
        img.disques(&tetes, c.melange());
    }

    // 4. Micro-légende discrète
    if z.l >= 140.0 && z.h >= 68.0 {
        texte(
            toile,
            img,
            rep,
            "[ FLUX ]",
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
