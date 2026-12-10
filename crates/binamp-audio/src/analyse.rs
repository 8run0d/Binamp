//! Analyse audio temps réel (FFT 2048 points, bandes logarithmiques, pics tombants,
//! spectrogramme, oscilloscope déclenché, vumètres) et calcul de forme d'onde de piste.

use crate::decodeur::{effacer_octets, DecodeurAudio};
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::f32::consts::PI;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const TAILLE_FFT: usize = 2048;
pub const NB_BANDES: usize = 64;
pub const NB_BINS_SPECTRO: usize = 128;
pub const NB_POINTS_OSCILLO: usize = 256;

/// Noms des 12 classes de hauteurs en notation française.
pub const NOTES_FR: [&str; 12] = [
    "Do", "Do#", "Ré", "Mib", "Mi", "Fa", "Fa#", "Sol", "Lab", "La", "Sib", "Si",
];

/// Noms des 12 classes de hauteurs en notation internationale.
pub const NOTES_INTL: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

/// Note fondamentale détectée à l'instant t (algorithme YIN + interpolation parabolique).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteDetectee {
    pub midi: u8,
    /// Classe de hauteur (`0 = Do`, `9 = La`, `11 = Si`).
    pub classe: u8,
    pub octave: i8,
    pub freq_hz: f32,
    /// Écart par rapport au tempérament égal (La4 = 440 Hz), en cents (`-50..+50`).
    pub cents: f32,
    /// Indice de confiance (`0..1`).
    pub confiance: f32,
}

impl NoteDetectee {
    pub fn libelle_fr(self) -> String {
        format!("{} {}", NOTES_FR[(self.classe as usize) % 12], self.octave)
    }

    pub fn libelle_intl(self) -> String {
        format!("{}{}", NOTES_INTL[(self.classe as usize) % 12], self.octave)
    }
}

/// Tonalité globale estimée sur le morceau (profils de Krumhansl-Schmuckler).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TonaliteDetectee {
    /// Classe de hauteur de la tonique (`0 = Do .. 11 = Si`).
    pub tonique: u8,
    pub mineure: bool,
    /// Confiance normalisée (`0..1`).
    pub confiance: f32,
}

impl TonaliteDetectee {
    pub fn libelle_fr(self) -> String {
        let nom = NOTES_FR[(self.tonique as usize) % 12];
        if self.mineure {
            format!("{nom} mineur")
        } else {
            format!("{nom} majeur")
        }
    }

    pub fn libelle_intl(self) -> String {
        let nom = NOTES_INTL[(self.tonique as usize) % 12];
        if self.mineure {
            format!("{nom}m")
        } else {
            nom.to_string()
        }
    }

    pub fn relative_fr(self) -> String {
        if self.mineure {
            let maj = ((self.tonique as usize) + 3) % 12;
            format!("{} majeur", NOTES_FR[maj])
        } else {
            let min = ((self.tonique as usize) + 9) % 12;
            format!("{} mineur", NOTES_FR[min])
        }
    }

    pub fn est_dans_gamme(self, classe: u8) -> bool {
        const MAJ: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
        const MIN: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];
        let delta = (classe + 12 - (self.tonique % 12)) % 12;
        if self.mineure {
            MIN.contains(&delta)
        } else {
            MAJ.contains(&delta)
        }
    }
}

/// Instantané des mesures temps réel transmis sans blocage à l'interface.
///
/// Tous les champs d'analyse musicale (`bandes`, `pics`, `colonne_spectro`, `oscillo_*`,
/// `rms_*`, `crete_*`, `energie_*`, `beat_pulse`, `chroma`, tonalité) sont mesurés **pré-volume**
/// (après le rack FX, mais avant le réglage d'écoute utilisateur) pour refléter fidèlement la
/// dynamique du morceau quel que soit le volume choisi.
/// Les champs `sortie_*` reflètent le signal réel **post-volume / post-limiteur** (pour le
/// vumètre de sortie et les témoins de saturation).
#[derive(Clone, Debug)]
pub struct TrameAnalyse {
    /// 64 bandes spectrales logarithmiques (24 Hz → 20 kHz), normalisées 0..1.
    pub bandes: [f32; NB_BANDES],
    /// Pics tombants avec gravité sur les 64 bandes, normalisés 0..1.
    pub pics: [f32; NB_BANDES],
    /// Nouvelle colonne de spectrogramme haute résolution (128 bandes log, 0..1).
    pub colonne_spectro: [f32; NB_BINS_SPECTRO],
    /// Oscilloscope temps réel déclenché (canal gauche et droit, -1..1).
    pub oscillo_g: [f32; NB_POINTS_OSCILLO],
    pub oscillo_d: [f32; NB_POINTS_OSCILLO],
    /// Niveaux RMS gauche/droit pré-volume normalisés 0..1 (-60 dBFS à 0 dBFS).
    pub rms_g: f32,
    pub rms_d: f32,
    /// Crêtes instantanées pré-volume avec retenue, 0..1.
    pub crete_g: f32,
    pub crete_d: f32,
    /// Niveaux bruts pré-volume en dBFS.
    pub db_g: f32,
    pub db_d: f32,
    /// Témoins de saturation récente pré-volume.
    pub clip_g: bool,
    pub clip_d: bool,
    /// Niveaux RMS gauche/droit de sortie (post-volume / balance / muet) normalisés 0..1.
    pub sortie_rms_g: f32,
    pub sortie_rms_d: f32,
    /// Crêtes de sortie (post-volume) avec retenue, 0..1.
    pub sortie_crete_g: f32,
    pub sortie_crete_d: f32,
    /// Niveaux bruts de sortie (post-volume) en dBFS.
    pub sortie_db_g: f32,
    pub sortie_db_d: f32,
    /// Témoins de saturation récente en sortie (liés au réglage de volume utilisateur).
    pub sortie_clip_g: bool,
    pub sortie_clip_d: bool,
    /// Corrélation de phase stéréo L/R (`-1.0` opposition de phase .. `+1.0` mono/en phase).
    pub correlation_stereo: f32,
    /// Rapport d'énergie latérale Side / (Mid + Side) (`0..1`).
    pub largeur_stereo: f32,
    /// Chromagramme instantané sur les 12 demi-tons (`Do..Si`, normalisé `0..1`).
    pub chroma: [f32; 12],
    /// Note fondamentale détectée à l'instant t (accordeur / analyse harmonique).
    pub note_instantanee: Option<NoteDetectee>,
    /// Tonalité globale estimée sur la piste en cours.
    pub tonalite_morceau: Option<TonaliteDetectee>,
    /// Énergies synthétiques (0..1) et détecteur de transitoire basses (0..1).
    pub energie_basses: f32,
    pub energie_mediums: f32,
    pub energie_aigus: f32,
    pub energie_moyenne: f32,
    pub beat_pulse: f32,
    /// Numéro de séquence incrémenté à chaque trame audio analysée.
    pub sequence: u64,
}

impl Default for TrameAnalyse {
    fn default() -> Self {
        Self {
            bandes: [0.0; NB_BANDES],
            pics: [0.0; NB_BANDES],
            colonne_spectro: [0.0; NB_BINS_SPECTRO],
            oscillo_g: [0.0; NB_POINTS_OSCILLO],
            oscillo_d: [0.0; NB_POINTS_OSCILLO],
            rms_g: 0.0,
            rms_d: 0.0,
            crete_g: 0.0,
            crete_d: 0.0,
            db_g: -60.0,
            db_d: -60.0,
            clip_g: false,
            clip_d: false,
            sortie_rms_g: 0.0,
            sortie_rms_d: 0.0,
            sortie_crete_g: 0.0,
            sortie_crete_d: 0.0,
            sortie_db_g: -60.0,
            sortie_db_d: -60.0,
            sortie_clip_g: false,
            sortie_clip_d: false,
            correlation_stereo: 1.0,
            largeur_stereo: 0.0,
            chroma: [0.0; 12],
            note_instantanee: None,
            tonalite_morceau: None,
            energie_basses: 0.0,
            energie_mediums: 0.0,
            energie_aigus: 0.0,
            energie_moyenne: 0.0,
            beat_pulse: 0.0,
            sequence: 0,
        }
    }
}

/// Enveloppe complète d'une piste audio, pré-calculée en tâche de fond pour la barre de lecture
/// et les aperçus de fichiers.
#[derive(Clone, Debug, Default)]
pub struct FormeOndePiste {
    /// Pics absolus par tranche (0..1).
    pub pics: Vec<f32>,
    /// Valeurs RMS par tranche (0..1).
    pub rms: Vec<f32>,
    /// Indique si le calcul est terminé.
    pub prete: bool,
}

/// Mesure agrégée d'un ou plusieurs blocs de sortie (post-volume / post-limiteur)
/// transmise sans allocation depuis le callback temps réel vers le fil d'analyse.
#[derive(Clone, Copy, Debug, Default)]
pub struct MesureSortie {
    pub somme_g: f32,
    pub somme_d: f32,
    pub max_g: f32,
    pub max_d: f32,
    pub trames: u32,
}

/// Analyseur temps réel exécuté côté fil audio.
pub struct AnalyseurTempsReel {
    fft: Arc<dyn Fft<f32>>,
    fenetre: Vec<f32>,
    anneau_g: Vec<f32>,
    anneau_d: Vec<f32>,
    pos_ecriture: usize,
    tampon_fft: Vec<Complex<f32>>,
    bandes_lissees: [f32; NB_BANDES],
    pics: [f32; NB_BANDES],
    vitesses_pics: [f32; NB_BANDES],
    rms_lisse_g: f32,
    rms_lisse_d: f32,
    crete_g: f32,
    crete_d: f32,
    clip_compte_g: u32,
    clip_compte_d: u32,
    sortie_rms_lisse_g: f32,
    sortie_rms_lisse_d: f32,
    sortie_crete_g: f32,
    sortie_crete_d: f32,
    sortie_db_g: f32,
    sortie_db_d: f32,
    sortie_clip_compte_g: u32,
    sortie_clip_compte_d: u32,
    basses_lentes: f32,
    basses_prec: f32,
    beat_pulse: f32,
    correlation_lissee: f32,
    largeur_lissee: f32,
    chroma_lisse: [f32; 12],
    chroma_cumule: [f64; 12],
    poids_tonalite: f64,
    // Anneau mono décimé ×4 (~12 kHz) : FFT 2048 → résolution ~5,86 Hz pour séparer les accords graves/médiums
    anneau_chroma: Vec<f32>,
    pos_chroma: usize,
    accum_decim: f32,
    compte_decim: u8,
    tampon_fft_chroma: Vec<Complex<f32>>,
    tampon_mono_yin: Vec<f32>,
    tampon_diff_yin: Vec<f32>,
    derniere_note: Option<NoteDetectee>,
    retenue_note: u32,
    tonalite_courante: Option<TonaliteDetectee>,
    sequence: u64,
}

impl AnalyseurTempsReel {
    pub fn nouveau() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(TAILLE_FFT);
        let fenetre = (0..TAILLE_FFT)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (TAILLE_FFT - 1) as f32).cos()))
            .collect();
        Self {
            fft,
            fenetre,
            anneau_g: vec![0.0; TAILLE_FFT],
            anneau_d: vec![0.0; TAILLE_FFT],
            pos_ecriture: 0,
            tampon_fft: vec![Complex::new(0.0, 0.0); TAILLE_FFT],
            bandes_lissees: [0.0; NB_BANDES],
            pics: [0.0; NB_BANDES],
            vitesses_pics: [0.0; NB_BANDES],
            rms_lisse_g: 0.0,
            rms_lisse_d: 0.0,
            crete_g: 0.0,
            crete_d: 0.0,
            clip_compte_g: 0,
            clip_compte_d: 0,
            sortie_rms_lisse_g: 0.0,
            sortie_rms_lisse_d: 0.0,
            sortie_crete_g: 0.0,
            sortie_crete_d: 0.0,
            sortie_db_g: -60.0,
            sortie_db_d: -60.0,
            sortie_clip_compte_g: 0,
            sortie_clip_compte_d: 0,
            basses_lentes: 0.0,
            basses_prec: 0.0,
            beat_pulse: 0.0,
            correlation_lissee: 1.0,
            largeur_lissee: 0.0,
            chroma_lisse: [0.0; 12],
            chroma_cumule: [0.0; 12],
            poids_tonalite: 0.0,
            anneau_chroma: vec![0.0; TAILLE_FFT],
            pos_chroma: 0,
            accum_decim: 0.0,
            compte_decim: 0,
            tampon_fft_chroma: vec![Complex::new(0.0, 0.0); TAILLE_FFT],
            tampon_mono_yin: vec![0.0; 1024],
            tampon_diff_yin: vec![0.0; 512],
            derniere_note: None,
            retenue_note: 0,
            tonalite_courante: None,
            sequence: 0,
        }
    }

    /// Réinitialise uniquement l'accumulateur de tonalité (changement de piste ou bouton RAZ).
    pub fn raz_tonalite(&mut self) {
        self.chroma_cumule = [0.0; 12];
        self.poids_tonalite = 0.0;
        self.anneau_chroma.fill(0.0);
        self.pos_chroma = 0;
        self.accum_decim = 0.0;
        self.compte_decim = 0;
        self.tonalite_courante = None;
        self.derniere_note = None;
        self.retenue_note = 0;
    }

    /// Remet à zéro (silence) l'analyseur.
    pub fn raz(&mut self) {
        self.anneau_g.fill(0.0);
        self.anneau_d.fill(0.0);
        self.bandes_lissees.fill(0.0);
        self.pics.fill(0.0);
        self.vitesses_pics.fill(0.0);
        self.rms_lisse_g = 0.0;
        self.rms_lisse_d = 0.0;
        self.crete_g = 0.0;
        self.crete_d = 0.0;
        self.clip_compte_g = 0;
        self.clip_compte_d = 0;
        self.sortie_rms_lisse_g = 0.0;
        self.sortie_rms_lisse_d = 0.0;
        self.sortie_crete_g = 0.0;
        self.sortie_crete_d = 0.0;
        self.sortie_db_g = -60.0;
        self.sortie_db_d = -60.0;
        self.sortie_clip_compte_g = 0;
        self.sortie_clip_compte_d = 0;
        self.basses_lentes = 0.0;
        self.basses_prec = 0.0;
        self.beat_pulse = 0.0;
        self.correlation_lissee = 1.0;
        self.largeur_lissee = 0.0;
        self.chroma_lisse = [0.0; 12];
        self.raz_tonalite();
    }

    /// Ingère un bloc stéréo entrelacé et produit la nouvelle trame d'analyse
    /// (les niveaux de sortie suivent le même bloc lorsqu'aucune mesure post-volume séparée n'est fournie).
    pub fn alimenter(&mut self, stereo: &[f32], fs: u32) -> TrameAnalyse {
        let mut somme_g = 0.0_f32;
        let mut somme_d = 0.0_f32;
        let mut max_g = 0.0_f32;
        let mut max_d = 0.0_f32;
        let mut trames = 0u32;
        for paire in stereo.chunks_exact(2) {
            let g = paire[0];
            let d = paire[1];
            somme_g += g * g;
            somme_d += d * d;
            max_g = max_g.max(g.abs());
            max_d = max_d.max(d.abs());
            trames = trames.saturating_add(1);
        }
        self.alimenter_avec_sortie(
            stereo,
            fs,
            Some(MesureSortie {
                somme_g,
                somme_d,
                max_g,
                max_d,
                trames,
            }),
        )
    }

    /// Ingère un bloc stéréo entrelacé pré-volume pour les visualisations et une mesure séparée
    /// du signal de sortie post-volume pour le vumètre de saturation.
    pub fn alimenter_avec_sortie(
        &mut self,
        stereo: &[f32],
        fs: u32,
        mesure_sortie: Option<MesureSortie>,
    ) -> TrameAnalyse {
        let mut somme_g = 0.0_f32;
        let mut somme_d = 0.0_f32;
        let mut somme_gd = 0.0_f32;
        let mut somme_m2 = 0.0_f32;
        let mut somme_s2 = 0.0_f32;
        let mut max_g = 0.0_f32;
        let mut max_d = 0.0_f32;
        let mut n = 0usize;

        for paire in stereo.chunks_exact(2) {
            let g = paire[0];
            let d = paire[1];
            self.anneau_g[self.pos_ecriture] = g;
            self.anneau_d[self.pos_ecriture] = d;
            self.pos_ecriture = (self.pos_ecriture + 1) % TAILLE_FFT;

            somme_g += g * g;
            somme_d += d * d;
            somme_gd += g * d;
            let m = 0.5 * (g + d);
            let s = 0.5 * (g - d);
            somme_m2 += m * m;
            somme_s2 += s * s;
            self.accum_decim += m;
            self.compte_decim += 1;
            if self.compte_decim >= 4 {
                self.anneau_chroma[self.pos_chroma] = self.accum_decim * 0.25;
                self.pos_chroma = (self.pos_chroma + 1) % TAILLE_FFT;
                self.accum_decim = 0.0;
                self.compte_decim = 0;
            }
            max_g = max_g.max(g.abs());
            max_d = max_d.max(d.abs());
            n += 1;
        }

        let denom_corr = (somme_g * somme_d).sqrt();
        if denom_corr > 1e-6 {
            let corr = (somme_gd / denom_corr).clamp(-1.0, 1.0);
            self.correlation_lissee += (corr - self.correlation_lissee) * 0.22;
            let larg = (somme_s2 / (somme_m2 + somme_s2 + 1e-9)).sqrt().clamp(0.0, 1.0);
            self.largeur_lissee += (larg - self.largeur_lissee) * 0.22;
        }

        let inv_n = 1.0 / n.max(1) as f32;
        let rms_g_lin = (somme_g * inv_n).sqrt();
        let rms_d_lin = (somme_d * inv_n).sqrt();
        let db_g = lin_vers_db(rms_g_lin);
        let db_d = lin_vers_db(rms_d_lin);
        let rms_g_brut = normaliser_db(db_g, -60.0, 0.0);
        let rms_d_brut = normaliser_db(db_d, -60.0, 0.0);
        // Balistique VU-mètre fluide (attaque souple, retombée douce sans saccade)
        let kg = if rms_g_brut > self.rms_lisse_g { 0.34 } else { 0.11 };
        let kd = if rms_d_brut > self.rms_lisse_d { 0.34 } else { 0.11 };
        self.rms_lisse_g += (rms_g_brut - self.rms_lisse_g) * kg;
        self.rms_lisse_d += (rms_d_brut - self.rms_lisse_d) * kd;
        let rms_g = self.rms_lisse_g;
        let rms_d = self.rms_lisse_d;

        let cr_g = normaliser_db(lin_vers_db(max_g), -60.0, 0.0);
        let cr_d = normaliser_db(lin_vers_db(max_d), -60.0, 0.0);
        self.crete_g = if cr_g >= self.crete_g { cr_g } else { (self.crete_g - 0.008).max(cr_g) };
        self.crete_d = if cr_d >= self.crete_d { cr_d } else { (self.crete_d - 0.008).max(cr_d) };

        if max_g >= 0.985 {
            self.clip_compte_g = 28;
        } else {
            self.clip_compte_g = self.clip_compte_g.saturating_sub(1);
        }
        if max_d >= 0.985 {
            self.clip_compte_d = 28;
        } else {
            self.clip_compte_d = self.clip_compte_d.saturating_sub(1);
        }

        // Niveaux de sortie réels (post-volume / balance / muet / limiteur) pour le vumètre de saturation
        if let Some(m) = mesure_sortie {
            if m.trames > 0 {
                let inv_ns = 1.0 / m.trames as f32;
                let s_rms_g_lin = (m.somme_g * inv_ns).sqrt();
                let s_rms_d_lin = (m.somme_d * inv_ns).sqrt();
                self.sortie_db_g = lin_vers_db(s_rms_g_lin);
                self.sortie_db_d = lin_vers_db(s_rms_d_lin);
                let s_rms_g_brut = normaliser_db(self.sortie_db_g, -60.0, 0.0);
                let s_rms_d_brut = normaliser_db(self.sortie_db_d, -60.0, 0.0);
                let skg = if s_rms_g_brut > self.sortie_rms_lisse_g {
                    0.34
                } else {
                    0.11
                };
                let skd = if s_rms_d_brut > self.sortie_rms_lisse_d {
                    0.34
                } else {
                    0.11
                };
                self.sortie_rms_lisse_g += (s_rms_g_brut - self.sortie_rms_lisse_g) * skg;
                self.sortie_rms_lisse_d += (s_rms_d_brut - self.sortie_rms_lisse_d) * skd;

                let s_cr_g = normaliser_db(lin_vers_db(m.max_g), -60.0, 0.0);
                let s_cr_d = normaliser_db(lin_vers_db(m.max_d), -60.0, 0.0);
                self.sortie_crete_g = if s_cr_g >= self.sortie_crete_g {
                    s_cr_g
                } else {
                    (self.sortie_crete_g - 0.008).max(s_cr_g)
                };
                self.sortie_crete_d = if s_cr_d >= self.sortie_crete_d {
                    s_cr_d
                } else {
                    (self.sortie_crete_d - 0.008).max(s_cr_d)
                };

                if m.max_g >= 0.985 {
                    self.sortie_clip_compte_g = 28;
                } else {
                    self.sortie_clip_compte_g = self.sortie_clip_compte_g.saturating_sub(1);
                }
                if m.max_d >= 0.985 {
                    self.sortie_clip_compte_d = 28;
                } else {
                    self.sortie_clip_compte_d = self.sortie_clip_compte_d.saturating_sub(1);
                }
            }
        }

        // Fenêtrage mono (L+R)/2 dans le tampon FFT
        for i in 0..TAILLE_FFT {
            let idx = (self.pos_ecriture + i) % TAILLE_FFT;
            let mono = 0.5 * (self.anneau_g[idx] + self.anneau_d[idx]);
            self.tampon_fft[i] = Complex::new(mono * self.fenetre[i], 0.0);
        }
        self.fft.process(&mut self.tampon_fft);

        // Extraction des 64 bandes log + 128 bins spectrogramme
        let fs_f = fs.max(8_000) as f32;
        let nyquist = (fs_f * 0.5).min(20_000.0);
        let f_min = 24.0_f32;
        let moitie = TAILLE_FFT / 2;
        let echelle_fft = 2.0 / (TAILLE_FFT as f32 * 0.5);

        let mut bandes = [0.0_f32; NB_BANDES];
        extraire_bandes_log(
            &self.tampon_fft[..moitie],
            fs_f,
            f_min,
            nyquist,
            echelle_fft,
            &mut bandes,
        );

        let mut colonne_spectro = [0.0_f32; NB_BINS_SPECTRO];
        extraire_bandes_log(
            &self.tampon_fft[..moitie],
            fs_f,
            f_min,
            nyquist,
            echelle_fft,
            &mut colonne_spectro,
        );

        for i in 0..NB_BANDES {
            let cible = bandes[i];
            let cur = self.bandes_lissees[i];
            let lisse = if cible > cur {
                cur + (cible - cur) * 0.68
            } else {
                cur + (cible - cur) * 0.24
            };
            self.bandes_lissees[i] = lisse;
            bandes[i] = lisse;

            if lisse >= self.pics[i] {
                self.pics[i] = lisse;
                self.vitesses_pics[i] = 0.0;
            } else {
                self.vitesses_pics[i] += 0.0018;
                self.pics[i] = (self.pics[i] - self.vitesses_pics[i]).max(lisse);
            }
        }

        // Oscilloscope déclenché sur passage à zéro montant (canal gauche), couvrant une fenêtre
        // de 1024 échantillons (~23 ms à 44,1 kHz, pas de 4) pour afficher plusieurs périodes
        // musicales vivantes même sur les basses fréquences.
        let mut oscillo_g = [0.0_f32; NB_POINTS_OSCILLO];
        let mut oscillo_d = [0.0_f32; NB_POINTS_OSCILLO];
        let fenetre_osc = (NB_POINTS_OSCILLO * 4).min(TAILLE_FFT);
        let depart_recherche = TAILLE_FFT.saturating_sub(fenetre_osc + 512);
        let fin_recherche = TAILLE_FFT.saturating_sub(fenetre_osc + 1);
        let mut declenchement = depart_recherche;
        for k in depart_recherche..fin_recherche {
            let i0 = (self.pos_ecriture + k) % TAILLE_FFT;
            let i1 = (self.pos_ecriture + k + 1) % TAILLE_FFT;
            if self.anneau_g[i0] <= 0.0 && self.anneau_g[i1] > 0.0 {
                declenchement = k;
                break;
            }
        }
        let pas = (fenetre_osc / NB_POINTS_OSCILLO).max(1);
        for i in 0..NB_POINTS_OSCILLO {
            let idx = (self.pos_ecriture + declenchement + i * pas) % TAILLE_FFT;
            oscillo_g[i] = self.anneau_g[idx].clamp(-1.0, 1.0);
            oscillo_d[i] = self.anneau_d[idx].clamp(-1.0, 1.0);
        }

        let energie_basses: f32 = bandes[..8].iter().sum::<f32>() / 8.0;
        let energie_mediums: f32 = bandes[8..28].iter().sum::<f32>() / 20.0;
        let energie_aigus: f32 = bandes[28..].iter().sum::<f32>() / (NB_BANDES - 28) as f32;
        let energie_moyenne: f32 = bandes.iter().sum::<f32>() / NB_BANDES as f32;

        // Détecteur de transitoire basses (attaque rapide, relâchement souple)
        self.basses_lentes += (energie_basses - self.basses_lentes) * 0.09;
        let montee = (energie_basses - self.basses_lentes).max(0.0);
        let transitoire = (energie_basses - self.basses_prec).max(0.0);
        self.basses_prec = energie_basses;
        let impact = (montee * 4.5 + transitoire * 3.8).clamp(0.0, 1.0);
        if impact > self.beat_pulse {
            self.beat_pulse += (impact - self.beat_pulse) * 0.85;
        } else {
            self.beat_pulse *= 0.86;
        }

        // Chromagramme 12 demi-tons (sur FFT décimée ×4 à ~5,86 Hz/bin) + tonalité Krumhansl-Schmuckler + YIN
        let energie_totale = rms_g_lin.max(rms_d_lin);
        let mut chroma_brut = [0.0_f32; 12];
        if energie_totale > 0.008 {
            for i in 0..TAILLE_FFT {
                let idx = (self.pos_chroma + i) % TAILLE_FFT;
                self.tampon_fft_chroma[i] = Complex::new(self.anneau_chroma[idx] * self.fenetre[i], 0.0);
            }
            self.fft.process(&mut self.tampon_fft_chroma);
            extraire_chroma(&self.tampon_fft_chroma[..moitie], fs_f * 0.25, &mut chroma_brut);
            for c in 0..12 {
                let k = if chroma_brut[c] > self.chroma_lisse[c] { 0.42 } else { 0.16 };
                self.chroma_lisse[c] += (chroma_brut[c] - self.chroma_lisse[c]) * k;
                self.chroma_cumule[c] += chroma_brut[c] as f64 * (energie_totale as f64);
            }
            self.poids_tonalite += energie_totale as f64;
            if self.poids_tonalite > 0.18 {
                self.tonalite_courante = estimer_tonalite_krumhansl(&self.chroma_cumule);
            }

            // Remplir les 1024 derniers échantillons mono pour le détecteur YIN
            let n_yin = self.tampon_mono_yin.len();
            let dep_yin = TAILLE_FFT - n_yin;
            for i in 0..n_yin {
                let idx = (self.pos_ecriture + dep_yin + i) % TAILLE_FFT;
                self.tampon_mono_yin[i] = 0.5 * (self.anneau_g[idx] + self.anneau_d[idx]);
            }
            if let Some(note) = detecter_note_yin(&self.tampon_mono_yin, &mut self.tampon_diff_yin, fs_f) {
                self.derniere_note = Some(note);
                self.retenue_note = 18;
            } else if self.retenue_note > 0 {
                self.retenue_note -= 1;
            } else {
                self.derniere_note = None;
            }
        } else {
            for c in 0..12 {
                self.chroma_lisse[c] *= 0.85;
            }
            if self.retenue_note > 0 {
                self.retenue_note -= 1;
            } else {
                self.derniere_note = None;
            }
        }

        self.sequence = self.sequence.wrapping_add(1);
        TrameAnalyse {
            bandes,
            pics: self.pics,
            colonne_spectro,
            oscillo_g,
            oscillo_d,
            rms_g,
            rms_d,
            crete_g: self.crete_g,
            crete_d: self.crete_d,
            db_g,
            db_d,
            clip_g: self.clip_compte_g > 0,
            clip_d: self.clip_compte_d > 0,
            sortie_rms_g: self.sortie_rms_lisse_g,
            sortie_rms_d: self.sortie_rms_lisse_d,
            sortie_crete_g: self.sortie_crete_g,
            sortie_crete_d: self.sortie_crete_d,
            sortie_db_g: self.sortie_db_g,
            sortie_db_d: self.sortie_db_d,
            sortie_clip_g: self.sortie_clip_compte_g > 0,
            sortie_clip_d: self.sortie_clip_compte_d > 0,
            correlation_stereo: self.correlation_lissee,
            largeur_stereo: self.largeur_lissee,
            chroma: self.chroma_lisse,
            note_instantanee: self.derniere_note,
            tonalite_morceau: self.tonalite_courante,
            energie_basses,
            energie_mediums,
            energie_aigus,
            energie_moyenne,
            beat_pulse: self.beat_pulse,
            sequence: self.sequence,
        }
    }

    /// Fait doucement retomber les barres et pics vers zéro en pause.
    pub fn decroitre(&mut self) -> TrameAnalyse {
        for i in 0..NB_BANDES {
            self.bandes_lissees[i] *= 0.84;
            if self.bandes_lissees[i] < 0.002 {
                self.bandes_lissees[i] = 0.0;
            }
            self.vitesses_pics[i] += 0.0018;
            self.pics[i] = (self.pics[i] - self.vitesses_pics[i]).max(self.bandes_lissees[i]);
        }
        self.rms_lisse_g *= 0.84;
        self.rms_lisse_d *= 0.84;
        if self.rms_lisse_g < 0.002 {
            self.rms_lisse_g = 0.0;
        }
        if self.rms_lisse_d < 0.002 {
            self.rms_lisse_d = 0.0;
        }
        self.crete_g = (self.crete_g - 0.018).max(0.0);
        self.crete_d = (self.crete_d - 0.018).max(0.0);
        self.sortie_rms_lisse_g *= 0.84;
        self.sortie_rms_lisse_d *= 0.84;
        if self.sortie_rms_lisse_g < 0.002 {
            self.sortie_rms_lisse_g = 0.0;
        }
        if self.sortie_rms_lisse_d < 0.002 {
            self.sortie_rms_lisse_d = 0.0;
        }
        self.sortie_crete_g = (self.sortie_crete_g - 0.018).max(0.0);
        self.sortie_crete_d = (self.sortie_crete_d - 0.018).max(0.0);
        self.sortie_db_g = -60.0;
        self.sortie_db_d = -60.0;
        self.sortie_clip_compte_g = 0;
        self.sortie_clip_compte_d = 0;
        self.beat_pulse *= 0.80;
        self.sequence = self.sequence.wrapping_add(1);
        let energie_basses: f32 = self.bandes_lissees[..8].iter().sum::<f32>() / 8.0;
        let energie_mediums: f32 = self.bandes_lissees[8..28].iter().sum::<f32>() / 20.0;
        let energie_aigus: f32 =
            self.bandes_lissees[28..].iter().sum::<f32>() / (NB_BANDES - 28) as f32;
        let energie_moyenne: f32 = self.bandes_lissees.iter().sum::<f32>() / NB_BANDES as f32;
        for c in 0..12 {
            self.chroma_lisse[c] *= 0.84;
            if self.chroma_lisse[c] < 0.002 {
                self.chroma_lisse[c] = 0.0;
            }
        }
        TrameAnalyse {
            bandes: self.bandes_lissees,
            pics: self.pics,
            colonne_spectro: [0.0; NB_BINS_SPECTRO],
            oscillo_g: [0.0; NB_POINTS_OSCILLO],
            oscillo_d: [0.0; NB_POINTS_OSCILLO],
            rms_g: self.rms_lisse_g,
            rms_d: self.rms_lisse_d,
            crete_g: self.crete_g,
            crete_d: self.crete_d,
            db_g: -60.0,
            db_d: -60.0,
            clip_g: false,
            clip_d: false,
            sortie_rms_g: self.sortie_rms_lisse_g,
            sortie_rms_d: self.sortie_rms_lisse_d,
            sortie_crete_g: self.sortie_crete_g,
            sortie_crete_d: self.sortie_crete_d,
            sortie_db_g: -60.0,
            sortie_db_d: -60.0,
            sortie_clip_g: false,
            sortie_clip_d: false,
            correlation_stereo: self.correlation_lissee,
            largeur_stereo: self.largeur_lissee * 0.85,
            chroma: self.chroma_lisse,
            note_instantanee: None,
            tonalite_morceau: self.tonalite_courante,
            energie_basses,
            energie_mediums,
            energie_aigus,
            energie_moyenne,
            beat_pulse: self.beat_pulse,
            sequence: self.sequence,
        }
    }
}

impl Default for AnalyseurTempsReel {
    fn default() -> Self {
        Self::nouveau()
    }
}

fn extraire_bandes_log(
    bins: &[Complex<f32>],
    fs: f32,
    f_min: f32,
    f_max: f32,
    echelle: f32,
    sortie: &mut [f32],
) {
    let nb = sortie.len();
    let ratio = (f_max / f_min).ln();
    let max_bin = bins.len().saturating_sub(1);

    for (i, dest) in sortie.iter_mut().enumerate() {
        let t0 = i as f32 / nb as f32;
        let t1 = (i + 1) as f32 / nb as f32;
        let f0 = f_min * (ratio * t0).exp();
        let f1 = f_min * (ratio * t1).exp();
        let b0 = ((f0 * TAILLE_FFT as f32 / fs).floor() as usize).clamp(1, max_bin);
        let b1 = ((f1 * TAILLE_FFT as f32 / fs).ceil() as usize).clamp(b0, max_bin);

        let mut pic = 0.0_f32;
        for bin in &bins[b0..=b1] {
            let m = bin.norm() * echelle;
            if m > pic {
                pic = m;
            }
        }
        // Légère pondération perceptuelle vers les aigus (+3 dB/octave doux)
        let db = lin_vers_db(pic) + t0 * 9.0;
        *dest = normaliser_db(db, -70.0, -3.0);
    }
}

#[inline]
pub fn lin_vers_db(val: f32) -> f32 {
    if val <= 1e-6 {
        -120.0
    } else {
        20.0 * val.log10()
    }
}

#[inline]
fn normaliser_db(db: f32, min_db: f32, max_db: f32) -> f32 {
    ((db - min_db) / (max_db - min_db)).clamp(0.0, 1.0)
}

/// Projette le spectre FFT (55 Hz → 4186 Hz) sur les 12 classes de hauteurs (chromagramme normalisé)
/// en utilisant l'interpolation parabolique des pics spectraux pour rester précis dans les graves/médiums.
fn extraire_chroma(bins: &[Complex<f32>], fs: f32, sortie: &mut [f32; 12]) {
    sortie.fill(0.0);
    let df = fs / TAILLE_FFT as f32;
    let b_min = ((55.0 / df).floor() as usize).max(1);
    let b_max = ((4_186.0 / df).ceil() as usize).min(bins.len().saturating_sub(2));
    if b_min >= b_max {
        return;
    }

    for b in b_min..=b_max {
        let m_cur = bins[b].norm();
        if m_cur < 1e-4 {
            continue;
        }
        let m_prev = bins[b - 1].norm();
        let m_next = bins[b + 1].norm();
        // Pour éviter le décalage d'un demi-ton dans le grave (df ≈ 23 Hz), ne projeter que les pics locaux interpolés
        if m_cur < m_prev || m_cur < m_next {
            continue;
        }
        let denom = m_prev - 2.0 * m_cur + m_next;
        let delta = if denom.abs() > 1e-9 {
            (0.5 * (m_prev - m_next) / denom).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        let freq = (b as f32 + delta) * df;
        if !(55.0..=4_186.0).contains(&freq) {
            continue;
        }
        let midi_f = 69.0 + 12.0 * (freq / 440.0).log2();
        let midi_i = midi_f.round() as i32;
        let ecart = (midi_f - midi_i as f32).abs();
        let poids = (1.0 - ecart * 1.4).max(0.0);
        if poids > 0.0 {
            let classe = midi_i.rem_euclid(12) as usize;
            sortie[classe] += m_cur * m_cur * poids;
        }
    }

    let max_e = sortie.iter().copied().fold(0.0_f32, f32::max);
    if max_e > 1e-8 {
        for v in sortie.iter_mut() {
            *v = (*v / max_e).sqrt().clamp(0.0, 1.0);
        }
    }
}

/// Estime la tonalité majeure ou mineure par corrélation de Pearson sur les profils de Krumhansl-Schmuckler.
fn estimer_tonalite_krumhansl(chroma: &[f64; 12]) -> Option<TonaliteDetectee> {
    const PROFIL_MAJ: [f64; 12] = [
        6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
    ];
    const PROFIL_MIN: [f64; 12] = [
        6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
    ];

    let moy_c = chroma.iter().sum::<f64>() / 12.0;
    let var_c: f64 = chroma.iter().map(|&x| (x - moy_c).powi(2)).sum();
    if var_c < 1e-10 {
        return None;
    }

    let corr = |profil: &[f64; 12], decalage: usize| -> f64 {
        let moy_p = profil.iter().sum::<f64>() / 12.0;
        let mut num = 0.0;
        let mut var_p = 0.0;
        for i in 0..12 {
            let ci = chroma[(i + decalage) % 12] - moy_c;
            let pi = profil[i] - moy_p;
            num += ci * pi;
            var_p += pi * pi;
        }
        let den = (var_c * var_p).sqrt();
        if den > 1e-12 { num / den } else { -1.0 }
    };

    let mut meilleur = (-2.0_f64, 0u8, false);
    let mut second = -2.0_f64;
    for t in 0..12 {
        for (mineure, prof) in [(false, &PROFIL_MAJ), (true, &PROFIL_MIN)] {
            let r = corr(prof, t);
            if r > meilleur.0 {
                second = meilleur.0;
                meilleur = (r, t as u8, mineure);
            } else if r > second {
                second = r;
            }
        }
    }

    if meilleur.0 < 0.15 {
        return None;
    }
    let marge = (meilleur.0 - second).max(0.0);
    let confiance = ((meilleur.0 * 0.72 + marge * 1.1).clamp(0.15, 0.99)) as f32;
    Some(TonaliteDetectee {
        tonique: meilleur.1,
        mineure: meilleur.2,
        confiance,
    })
}

/// Détecte la note fondamentale instantanée via l'algorithme YIN (de Cheveigné & Kawahara)
/// sur une fenêtre mono de 1024 échantillons (~55 Hz → ~1400 Hz).
fn detecter_note_yin(x: &[f32], diff: &mut [f32], fs: f32) -> Option<NoteDetectee> {
    let n = x.len();
    let demi = (n / 2).min(diff.len());
    if demi < 64 {
        return None;
    }
    let tau_min = ((fs / 1_400.0).floor() as usize).clamp(4, demi - 2);
    let tau_max = ((fs / 55.0).ceil() as usize).clamp(tau_min + 2, demi - 1);

    // 1. Fonction de différence cumulée normalisée (CMNDF)
    diff[0] = 1.0;
    let mut somme_cumulee = 0.0_f32;
    for tau in 1..=tau_max {
        let mut d = 0.0_f32;
        for j in 0..demi {
            let delta = x[j] - x[j + tau];
            d += delta * delta;
        }
        somme_cumulee += d;
        diff[tau] = if somme_cumulee > 1e-9 {
            d * tau as f32 / somme_cumulee
        } else {
            1.0
        };
    }

    // 2. Premier minimum local sous le seuil 0,20
    const SEUIL_YIN: f32 = 0.20;
    let mut tau_trouve = None;
    let mut tau = tau_min;
    while tau < tau_max {
        if diff[tau] < SEUIL_YIN {
            while tau + 1 < tau_max && diff[tau + 1] < diff[tau] {
                tau += 1;
            }
            tau_trouve = Some(tau);
            break;
        }
        tau += 1;
    }
    let t = tau_trouve?;
    let val_min = diff[t];

    // 3. Interpolation parabolique autour du minimum
    let tau_exact = if t > tau_min && t + 1 < tau_max {
        let s0 = diff[t - 1];
        let s1 = diff[t];
        let s2 = diff[t + 1];
        let den = 2.0 * (2.0 * s1 - s2 - s0);
        if den.abs() > 1e-6 {
            t as f32 + (s2 - s0) / den
        } else {
            t as f32
        }
    } else {
        t as f32
    };
    if tau_exact <= 1.0 {
        return None;
    }

    let freq_hz = fs / tau_exact;
    if !(50.0..=2_000.0).contains(&freq_hz) {
        return None;
    }

    let midi_f = 69.0 + 12.0 * (freq_hz / 440.0).log2();
    let midi_i = midi_f.round() as i32;
    if !(24..=108).contains(&midi_i) {
        return None;
    }
    let cents = ((midi_f - midi_i as f32) * 100.0).clamp(-50.0, 50.0);
    let classe = midi_i.rem_euclid(12) as u8;
    let octave = (midi_i / 12 - 1) as i8;
    let confiance = (1.0 - val_min / SEUIL_YIN).clamp(0.05, 1.0);

    Some(NoteDetectee {
        midi: midi_i as u8,
        classe,
        octave,
        freq_hz,
        cents,
        confiance,
    })
}

/// Calcule la forme d'onde complète d'un fichier audio en `nb_tranches` colonnes.
pub fn calculer_forme_onde_fichier(chemin: &Path, nb_tranches: usize) -> Result<FormeOndePiste, String> {
    let mut dec = DecodeurAudio::ouvrir(chemin).map_err(|e| e.to_string())?;
    calculer_forme_onde_decodeur(&mut dec, nb_tranches, None)
        .ok_or_else(|| "calcul annulé".into())
}

/// Variante annulable utilisée par le worker de fond lorsque l'utilisateur change vite de piste.
pub(crate) fn calculer_forme_onde_fichier_annulable(
    chemin: &Path,
    nb_tranches: usize,
    gen_courante: &AtomicU64,
    gen_attendue: u64,
) -> Option<FormeOndePiste> {
    if gen_courante.load(Ordering::Relaxed) != gen_attendue {
        return None;
    }
    let mut dec = DecodeurAudio::ouvrir(chemin).ok()?;
    calculer_forme_onde_decodeur(&mut dec, nb_tranches, Some((gen_courante, gen_attendue)))
}

/// Calcule la forme d'onde complète d'un flux audio en mémoire, puis efface le tampon d'octets.
pub fn calculer_forme_onde_octets(
    octets: Vec<u8>,
    indice_ext: &str,
    nb_tranches: usize,
) -> Result<FormeOndePiste, String> {
    let mut dec = DecodeurAudio::ouvrir_octets(octets, indice_ext).map_err(|e| e.to_string())?;
    let forme = calculer_forme_onde_decodeur(&mut dec, nb_tranches, None);
    drop(dec);
    forme.ok_or_else(|| "calcul annulé".into())
}

pub(crate) fn calculer_forme_onde_octets_annulable(
    octets: Vec<u8>,
    indice_ext: &str,
    nb_tranches: usize,
    gen_courante: &AtomicU64,
    gen_attendue: u64,
) -> Option<FormeOndePiste> {
    let mut dec = DecodeurAudio::ouvrir_octets(octets, indice_ext).ok()?;
    let forme = calculer_forme_onde_decodeur(&mut dec, nb_tranches, Some((gen_courante, gen_attendue)));
    drop(dec);
    forme
}

fn calculer_forme_onde_decodeur(
    dec: &mut DecodeurAudio,
    nb_tranches: usize,
    annulation: Option<(&AtomicU64, u64)>,
) -> Option<FormeOndePiste> {
    let nb = nb_tranches.clamp(32, 2048);
    let mut tous_pics = Vec::new();
    let mut tous_rms = Vec::new();
    let mut tampon = Vec::with_capacity(8192);
    let mut paquets = 0usize;

    // Lecture rapide par paquets : chaque paquet est réduit en un point (pic, rms)
    // avant rééchantillonnage vers `nb` tranches.
    while let Ok(Some(n)) = dec.lire_paquet_stereo(&mut tampon) {
        paquets += 1;
        if let Some((atom, attendue)) = annulation {
            if paquets % 32 == 0 && atom.load(Ordering::Relaxed) != attendue {
                tampon.fill(0.0);
                return None;
            }
        }
        if n == 0 {
            continue;
        }
        let mut p = 0.0_f32;
        let mut s = 0.0_f32;
        let mut c = 0usize;
        for paire in tampon[..n].chunks_exact(2) {
            let m = 0.5 * (paire[0] + paire[1]);
            let a = m.abs();
            if a > p {
                p = a;
            }
            s += m * m;
            c += 1;
        }
        tous_pics.push(p);
        tous_rms.push((s / c.max(1) as f32).sqrt());
    }
    tampon.fill(0.0);

    if tous_pics.is_empty() {
        return Some(FormeOndePiste {
            pics: vec![0.0; nb],
            rms: vec![0.0; nb],
            prete: true,
        });
    }

    let mut pics = vec![0.0_f32; nb];
    let mut rms = vec![0.0_f32; nb];
    let total = tous_pics.len();

    for i in 0..nb {
        let a = i * total / nb;
        let b = ((i + 1) * total / nb).max(a + 1).min(total);
        let mut mp = 0.0_f32;
        let mut mr = 0.0_f32;
        for k in a..b {
            mp = mp.max(tous_pics[k]);
            mr += tous_rms[k];
        }
        pics[i] = mp.clamp(0.0, 1.0);
        rms[i] = (mr / (b - a).max(1) as f32).clamp(0.0, 1.0);
    }

    // Normalisation douce si le morceau est calme
    let max_global = pics.iter().copied().fold(0.0_f32, f32::max);
    if max_global > 0.05 && max_global < 0.85 {
        let facteur = 0.92 / max_global;
        for v in &mut pics {
            *v = (*v * facteur).min(1.0);
        }
        for v in &mut rms {
            *v = (*v * facteur).min(1.0);
        }
    }

    Some(FormeOndePiste {
        pics,
        rms,
        prete: true,
    })
}

/// Calcule une enveloppe bornée en `nb_barres` barres (valeurs dans `0.0..=1.0`) pour un aperçu.
/// S'interrompt proprement si le décodage dépasse 1,5 s ou 250 000 paquets.
pub fn enveloppe_fichier(chemin: &Path, nb_barres: usize) -> Option<Vec<f32>> {
    if nb_barres == 0 {
        return None;
    }
    let mut dec = DecodeurAudio::ouvrir(chemin).ok()?;
    calculer_enveloppe_bornee(&mut dec, nb_barres)
}

/// Calcule une enveloppe bornée en `nb_barres` barres (valeurs dans `0.0..=1.0`) depuis la mémoire,
/// puis efface les octets fournis.
pub fn enveloppe_octets(mut octets: Vec<u8>, indice_ext: &str, nb_barres: usize) -> Option<Vec<f32>> {
    if nb_barres == 0 {
        effacer_octets(&mut octets);
        return None;
    }
    let mut dec = DecodeurAudio::ouvrir_octets(octets, indice_ext).ok()?;
    let enveloppe = calculer_enveloppe_bornee(&mut dec, nb_barres);
    drop(dec);
    enveloppe
}

fn calculer_enveloppe_bornee(dec: &mut DecodeurAudio, nb_barres: usize) -> Option<Vec<f32>> {
    const DUREE_MAX: Duration = Duration::from_millis(1_500);
    const PAQUETS_MAX: usize = 250_000;

    if nb_barres == 0 {
        return None;
    }

    let depart = Instant::now();
    let mut tous_pics = Vec::new();
    let mut tampon = Vec::with_capacity(8192);
    let mut paquets = 0usize;

    while paquets < PAQUETS_MAX {
        if paquets & 63 == 0 && depart.elapsed() >= DUREE_MAX {
            break;
        }
        match dec.lire_paquet_stereo(&mut tampon) {
            Ok(Some(0)) => {
                paquets += 1;
            }
            Ok(Some(n)) => {
                let mut pic = 0.0_f32;
                for paire in tampon[..n].chunks_exact(2) {
                    let a = (0.5 * (paire[0] + paire[1])).abs();
                    if a.is_finite() && a > pic {
                        pic = a;
                    }
                }
                tous_pics.push(pic.clamp(0.0, 1.0));
                paquets += 1;
            }
            Ok(None) | Err(_) => break,
        }
    }
    tampon.fill(0.0);

    if tous_pics.is_empty() {
        return None;
    }

    let mut barres = vec![0.0_f32; nb_barres];
    let total = tous_pics.len();
    for (i, barre) in barres.iter_mut().enumerate() {
        let a = i * total / nb_barres;
        let b = ((i + 1) * total / nb_barres).max(a + 1).min(total);
        let mut pic = 0.0_f32;
        for &val in &tous_pics[a..b] {
            if val > pic {
                pic = val;
            }
        }
        *barre = pic.clamp(0.0, 1.0);
    }

    let max_global = barres.iter().copied().fold(0.0_f32, f32::max);
    if max_global > 0.05 && max_global < 0.85 {
        let facteur = 0.92 / max_global;
        for v in &mut barres {
            *v = (*v * facteur).clamp(0.0, 1.0);
        }
    }

    Some(barres)
}

/// Génère une trame de démonstration réaliste et vivante (utile pour les captures hors écran).
pub fn trame_demonstration(t: f32) -> TrameAnalyse {
    let mut bandes = [0.0_f32; NB_BANDES];
    let mut pics = [0.0_f32; NB_BANDES];
    let mut colonne_spectro = [0.0_f32; NB_BINS_SPECTRO];
    let mut oscillo_g = [0.0_f32; NB_POINTS_OSCILLO];
    let mut oscillo_d = [0.0_f32; NB_POINTS_OSCILLO];

    let battement = ((t * 2.15 * PI).sin().max(0.0)).powf(2.2);
    for i in 0..NB_BANDES {
        let x = i as f32 / NB_BANDES as f32;
        let grave = (-((x - 0.10) * 7.5).powi(2)).exp() * (0.55 + 0.42 * battement);
        let medium = (-((x - 0.42) * 5.2).powi(2)).exp() * (0.45 + 0.30 * (t * 3.7 + x * 9.0).sin().abs());
        let aigu = (-((x - 0.76) * 5.8).powi(2)).exp() * (0.28 + 0.25 * (t * 6.3 - x * 14.0).cos().abs());
        let micro = 0.08 * (t * 11.0 + i as f32 * 0.9).sin().abs();
        let v = (grave + medium + aigu + micro).clamp(0.02, 0.98);
        bandes[i] = v;
        pics[i] = (v + 0.07 + 0.04 * (t * 2.0 + i as f32 * 0.3).sin().abs()).min(1.0);
    }
    for i in 0..NB_BINS_SPECTRO {
        let x = i as f32 / NB_BINS_SPECTRO as f32;
        let b = ((x * (NB_BANDES - 1) as f32).round() as usize).min(NB_BANDES - 1);
        let harmonique = 0.14 * (t * 4.2 + x * 24.0).sin().abs();
        colonne_spectro[i] = (bandes[b] * 0.88 + harmonique).clamp(0.0, 1.0);
    }
    for i in 0..NB_POINTS_OSCILLO {
        let p = i as f32 / NB_POINTS_OSCILLO as f32;
        let env = (p * PI).sin().powf(0.4);
        oscillo_g[i] = (0.52 * (p * 4.0 * PI + t * 5.0).sin()
            + 0.24 * (p * 10.0 * PI - t * 8.0).sin()
            + 0.12 * (p * 22.0 * PI + t * 13.0).cos())
            * env;
        oscillo_d[i] = (0.48 * (p * 4.0 * PI + t * 5.0 + 0.35).sin()
            + 0.22 * (p * 12.0 * PI - t * 7.5).cos()
            + 0.14 * (p * 19.0 * PI + t * 11.0).sin())
            * env;
    }

    let energie_basses: f32 = bandes[..8].iter().sum::<f32>() / 8.0;
    let energie_mediums: f32 = bandes[8..28].iter().sum::<f32>() / 20.0;
    let energie_aigus: f32 = bandes[28..].iter().sum::<f32>() / (NB_BANDES - 28) as f32;
    let energie_moyenne: f32 = bandes.iter().sum::<f32>() / NB_BANDES as f32;

    let mut chroma = [0.08_f32; 12];
    // Accord de Ré mineur (Ré=2, Fa=5, La=9) avec mouvement subtil en mode démo
    chroma[2] = (0.86 + 0.12 * battement).min(1.0);
    chroma[5] = (0.64 + 0.14 * (t * 1.9).sin().abs()).min(1.0);
    chroma[9] = (0.78 + 0.14 * (t * 2.3).cos().abs()).min(1.0);
    chroma[0] = 0.34;
    chroma[7] = 0.28;

    TrameAnalyse {
        bandes,
        pics,
        colonne_spectro,
        oscillo_g,
        oscillo_d,
        rms_g: 0.68 + 0.18 * battement,
        rms_d: 0.64 + 0.18 * battement,
        crete_g: 0.84 + 0.10 * battement,
        crete_d: 0.80 + 0.10 * battement,
        db_g: -9.5 + 4.5 * battement,
        db_d: -10.8 + 4.5 * battement,
        clip_g: false,
        clip_d: false,
        sortie_rms_g: 0.68 + 0.18 * battement,
        sortie_rms_d: 0.64 + 0.18 * battement,
        sortie_crete_g: 0.84 + 0.10 * battement,
        sortie_crete_d: 0.80 + 0.10 * battement,
        sortie_db_g: -9.5 + 4.5 * battement,
        sortie_db_d: -10.8 + 4.5 * battement,
        sortie_clip_g: false,
        sortie_clip_d: false,
        correlation_stereo: 0.72 + 0.14 * (t * 1.5).sin(),
        largeur_stereo: 0.38 + 0.10 * (t * 2.1).cos(),
        chroma,
        note_instantanee: Some(NoteDetectee {
            midi: 69,
            classe: 9,
            octave: 4,
            freq_hz: 440.0 + 1.2 * (t * 2.0).sin(),
            cents: 4.5 * (t * 2.0).sin(),
            confiance: 0.92,
        }),
        tonalite_morceau: Some(TonaliteDetectee {
            tonique: 2,
            mineure: true,
            confiance: 0.86,
        }),
        energie_basses,
        energie_mediums,
        energie_aigus,
        energie_moyenne,
        beat_pulse: battement,
        sequence: (t * 60.0) as u64,
    }
}

/// Génère une forme d'onde complète de démonstration (pour les captures hors écran).
pub fn forme_onde_demonstration(nb_tranches: usize) -> FormeOndePiste {
    let mut pics = Vec::with_capacity(nb_tranches);
    let mut rms = Vec::with_capacity(nb_tranches);
    for i in 0..nb_tranches {
        let x = i as f32 / nb_tranches.max(1) as f32;
        let intro = (x / 0.08).min(1.0);
        let fin = ((1.0 - x) / 0.07).min(1.0);
        let section = 0.55 + 0.30 * (x * 5.0 * PI).sin().abs() + 0.15 * (x * 19.0 * PI).cos().abs();
        let detail = 0.72 + 0.28 * ((i as f32 * 1.73).sin() * (i as f32 * 0.41).cos()).abs();
        let p = (intro * fin * section * detail).clamp(0.04, 0.98);
        pics.push(p);
        rms.push((p * 0.62).clamp(0.02, 0.85));
    }
    FormeOndePiste {
        pics,
        rms,
        prete: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_detecte_sinusoide_1khz() {
        let mut analyseur = AnalyseurTempsReel::nouveau();
        let fs = 48_000_u32;
        let mut bloc = vec![0.0_f32; TAILLE_FFT * 2];
        for i in 0..TAILLE_FFT {
            let s = 0.8 * (2.0 * PI * 1_000.0 * i as f32 / fs as f32).sin();
            bloc[i * 2] = s;
            bloc[i * 2 + 1] = s;
        }
        let mut trame = TrameAnalyse::default();
        for _ in 0..5 {
            trame = analyseur.alimenter(&bloc, fs);
        }
        let (idx_max, &val_max) = trame
            .bandes
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        assert!(val_max > 0.45, "pic attendu fort, obtenu {val_max}");
        // 1 kHz entre 24 Hz et 20 kHz : ln(1000/24) / ln(20000/24) ≈ 0.555 -> bande ~35
        assert!(
            (28..=42).contains(&idx_max),
            "indice bande 1 kHz inattendu: {idx_max}"
        );
        assert!(trame.rms_g > 0.5);
    }

    fn generer_wav_sinusoide_440hz() -> Vec<u8> {
        let fs: u32 = 44_100;
        let canaux: u16 = 2;
        let bits: u16 = 16;
        let nb_trames: usize = (fs as usize) / 4; // 0,25 s
        let align_bloc = canaux * (bits / 8);
        let debit_octets = fs * align_bloc as u32;
        let taille_donnees = (nb_trames * align_bloc as usize) as u32;
        let taille_riff = 36 + taille_donnees;

        let mut octets = Vec::with_capacity(44 + taille_donnees as usize);
        octets.extend_from_slice(b"RIFF");
        octets.extend_from_slice(&taille_riff.to_le_bytes());
        octets.extend_from_slice(b"WAVE");
        octets.extend_from_slice(b"fmt ");
        octets.extend_from_slice(&16_u32.to_le_bytes());
        octets.extend_from_slice(&1_u16.to_le_bytes()); // PCM
        octets.extend_from_slice(&canaux.to_le_bytes());
        octets.extend_from_slice(&fs.to_le_bytes());
        octets.extend_from_slice(&debit_octets.to_le_bytes());
        octets.extend_from_slice(&align_bloc.to_le_bytes());
        octets.extend_from_slice(&bits.to_le_bytes());
        octets.extend_from_slice(b"data");
        octets.extend_from_slice(&taille_donnees.to_le_bytes());

        for i in 0..nb_trames {
            let phase = 2.0 * PI * 440.0 * i as f32 / fs as f32;
            let ech = (0.7 * phase.sin() * i16::MAX as f32).round() as i16;
            let le = ech.to_le_bytes();
            octets.extend_from_slice(&le);
            octets.extend_from_slice(&le);
        }
        octets
    }

    #[test]
    fn memoire_decodeur_enveloppe_et_forme_onde() {
        let wav = generer_wav_sinusoide_440hz();
        assert_eq!(wav.len(), 44 + 11_025 * 4);

        // Décodage en mémoire
        let mut dec = DecodeurAudio::ouvrir_octets(wav.clone(), "wav").unwrap();
        let infos = dec.infos();
        assert_eq!(infos.frequence_hz, 44_100);
        assert_eq!(infos.canaux, 2);
        assert_eq!(infos.bits_par_echantillon, Some(16));
        assert!((infos.duree_sec - 0.25).abs() < 0.01);

        let mut tampon = Vec::new();
        let mut total_ech = 0usize;
        let mut pic_max = 0.0_f32;
        while let Ok(Some(n)) = dec.lire_paquet_stereo(&mut tampon) {
            total_ech += n;
            for &v in &tampon[..n] {
                pic_max = pic_max.max(v.abs());
            }
        }
        assert_eq!(total_ech, 11_025 * 2);
        assert!(pic_max > 0.65 && pic_max <= 0.75, "pic inattendu: {pic_max}");

        // Enveloppe bornée
        let env = enveloppe_octets(wav.clone(), "wav", 32).expect("enveloppe attendue");
        assert_eq!(env.len(), 32);
        assert!(env.iter().all(|&v| v.is_finite() && (0.0..=1.0).contains(&v)));
        assert!(env.iter().copied().fold(0.0_f32, f32::max) > 0.6);
        assert!(enveloppe_octets(wav.clone(), "wav", 0).is_none());
        assert!(enveloppe_octets(vec![0, 1, 2, 3], "wav", 16).is_none());

        // Forme d'onde complète en mémoire
        let forme = calculer_forme_onde_octets(wav, "wav", 64).unwrap();
        assert!(forme.prete);
        assert_eq!(forme.pics.len(), 64);
        assert_eq!(forme.rms.len(), 64);
        assert!(forme.pics.iter().all(|&v| (0.0..=1.0).contains(&v)));
        assert!(forme.rms.iter().all(|&v| (0.0..=1.0).contains(&v)));
        assert!(forme.pics.iter().copied().fold(0.0_f32, f32::max) > 0.6);

        // Effacement mémoire explicite
        let mut secret = vec![0xAA_u8; 256];
        effacer_octets(&mut secret);
        assert!(secret.is_empty());
        assert_eq!(secret.capacity(), 0);
    }

    #[test]
    fn analyse_detecte_note_la4_et_tonalite_la_mineur() {
        let mut analyseur = AnalyseurTempsReel::nouveau();
        let fs = 48_000_u32;
        // 1. Note fondamentale La 4 (440 Hz)
        let mut bloc = vec![0.0_f32; TAILLE_FFT * 2];
        for i in 0..TAILLE_FFT {
            let s = 0.75 * (2.0 * PI * 440.0 * i as f32 / fs as f32).sin();
            bloc[i * 2] = s;
            bloc[i * 2 + 1] = s;
        }
        let mut trame = TrameAnalyse::default();
        for _ in 0..4 {
            trame = analyseur.alimenter(&bloc, fs);
        }
        let note = trame.note_instantanee.expect("La 4 doit être détecté");
        assert_eq!(note.classe, 9, "classe attendue 9 (La), obtenue {}", note.classe);
        assert_eq!(note.octave, 4);
        assert!(note.cents.abs() < 8.0, "écart cents trop grand : {}", note.cents);

        // 2. Triade continue de La mineur (La3 220 + Do4 261.63 + Mi4 329.63) -> tonalité La mineur
        analyseur.raz_tonalite();
        for bloc_idx in 0..6 {
            for i in 0..TAILLE_FFT {
                let t = (bloc_idx * TAILLE_FFT + i) as f32 / fs as f32;
                let s = 0.34 * (2.0 * PI * 220.0 * t).sin()
                    + 0.28 * (2.0 * PI * 261.63 * t).sin()
                    + 0.28 * (2.0 * PI * 329.63 * t).sin();
                bloc[i * 2] = s;
                bloc[i * 2 + 1] = s;
            }
            trame = analyseur.alimenter(&bloc, fs);
        }
        let ton = trame.tonalite_morceau.expect("Tonalité attendue");
        assert_eq!(
            ton.tonique, 9,
            "tonique attendue 9 (La), obtenue {} (mineure={}, chroma={:?})",
            ton.tonique, ton.mineure, trame.chroma
        );
        assert!(ton.mineure, "mode mineur attendu");
    }

    #[test]
    fn analyse_preserve_dynamique_musicale() {
        let fs = 48_000_u32;
        let generer = |amp: f32| {
            let mut bloc = vec![0.0_f32; TAILLE_FFT * 2];
            for i in 0..TAILLE_FFT {
                let s = amp * (2.0 * PI * 440.0 * i as f32 / fs as f32).sin();
                bloc[i * 2] = s;
                bloc[i * 2 + 1] = s;
            }
            bloc
        };

        let mut an_doux = AnalyseurTempsReel::nouveau();
        let mut an_fort = AnalyseurTempsReel::nouveau();
        let bloc_doux = generer(0.08);
        let bloc_fort = generer(0.80);
        let mut t_doux = TrameAnalyse::default();
        let mut t_fort = TrameAnalyse::default();
        for _ in 0..10 {
            t_doux = an_doux.alimenter(&bloc_doux, fs);
            t_fort = an_fort.alimenter(&bloc_fort, fs);
        }

        let pic_bande_doux = t_doux.bandes.iter().copied().fold(0.0_f32, f32::max);
        let pic_bande_fort = t_fort.bandes.iter().copied().fold(0.0_f32, f32::max);
        let pic_osc_doux = t_doux.oscillo_g.iter().copied().map(f32::abs).fold(0.0_f32, f32::max);
        let pic_osc_fort = t_fort.oscillo_g.iter().copied().map(f32::abs).fold(0.0_f32, f32::max);

        assert!(
            t_fort.rms_g > t_doux.rms_g + 0.25,
            "dynamique RMS attendue : fort={} vs doux={}",
            t_fort.rms_g,
            t_doux.rms_g
        );
        assert!(
            pic_bande_fort > pic_bande_doux + 0.20,
            "dynamique spectrale attendue : fort={pic_bande_fort} vs doux={pic_bande_doux}"
        );
        assert!(
            pic_osc_fort > pic_osc_doux * 5.0,
            "dynamique oscilloscope attendue : fort={pic_osc_fort} vs doux={pic_osc_doux}"
        );
    }
}
