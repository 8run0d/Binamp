//! Chaîne DSP temps réel haute précision (`f64` interne, zéro dénormal, bypass bit-perfect
//! lorsque l'égaliseur est plat et le rack d'effets inactif) : préampli, égaliseur 5 / 10 / 20
//! bandes Biquad, compresseur Vulf / VCME (Opto / FET), spatialisation stéréo Mid/Side,
//! volume/balance lissés sans clic et limiteur doux transparent.

use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_1_SQRT_2, PI};

/// Les cinq fréquences centrales de l'égaliseur en mode 5 bandes (en Hz).
pub const FREQUENCES_EQ_5: [f32; 5] = [60.0, 230.0, 910.0, 3_600.0, 14_000.0];

/// Étiquettes courtes des cinq bandes pour l'affichage.
pub const ETIQUETTES_EQ_5: [&str; 5] = ["60", "230", "910", "3.6k", "14k"];

/// Les dix fréquences centrales de l'égaliseur (en Hz), inspirées de Winamp.
pub const FREQUENCES_EQ: [f32; 10] = [
    60.0, 170.0, 310.0, 600.0, 1_000.0, 3_000.0, 6_000.0, 12_000.0, 14_000.0, 16_000.0,
];

/// Étiquettes courtes des dix bandes pour l'affichage.
pub const ETIQUETTES_EQ: [&str; 10] = [
    "60", "170", "310", "600", "1k", "3k", "6k", "12k", "14k", "16k",
];

/// Les vingt fréquences centrales de l'égaliseur en mode 20 bandes (en Hz).
pub const FREQUENCES_EQ_20: [f32; 20] = [
    31.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0, 355.0, 500.0, 710.0, 1_000.0, 1_400.0, 2_000.0,
    2_800.0, 4_000.0, 5_600.0, 8_000.0, 11_000.0, 14_000.0, 16_000.0,
];

/// Étiquettes courtes des vingt bandes pour l'affichage.
pub const ETIQUETTES_EQ_20: [&str; 20] = [
    "31", "45", "63", "90", "125", "180", "250", "355", "500", "710", "1k", "1.4k", "2k", "2.8k",
    "4k", "5.6k", "8k", "11k", "14k", "16k",
];

/// Nombre de bandes actives de l'égaliseur graphique.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeBandesEq {
    Bandes5,
    #[default]
    Bandes10,
    Bandes20,
}

impl ModeBandesEq {
    pub const TOUS: [ModeBandesEq; 3] = [Self::Bandes5, Self::Bandes10, Self::Bandes20];

    pub fn nb_bandes(self) -> usize {
        match self {
            Self::Bandes5 => 5,
            Self::Bandes10 => 10,
            Self::Bandes20 => 20,
        }
    }

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Bandes5 => "5B",
            Self::Bandes10 => "10B",
            Self::Bandes20 => "20B",
        }
    }

    pub fn frequences(self) -> &'static [f32] {
        match self {
            Self::Bandes5 => &FREQUENCES_EQ_5,
            Self::Bandes10 => &FREQUENCES_EQ,
            Self::Bandes20 => &FREQUENCES_EQ_20,
        }
    }

    pub fn etiquettes(self) -> &'static [&'static str] {
        match self {
            Self::Bandes5 => &ETIQUETTES_EQ_5,
            Self::Bandes10 => &ETIQUETTES_EQ,
            Self::Bandes20 => &ETIQUETTES_EQ_20,
        }
    }
}

fn default_bandes5() -> [f32; 5] {
    [0.0; 5]
}

fn default_bandes20() -> [f32; 20] {
    [0.0; 20]
}

#[inline]
fn borner_fini(x: f32, min: f32, max: f32, repli: f32) -> f32 {
    if x.is_finite() {
        x.clamp(min, max)
    } else {
        repli
    }
}

/// Réglage de l'égaliseur : état actif, préampli, mode 5/10/20 bandes et gains par bande (en dB, de -12 à +12).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReglageEq {
    pub actif: bool,
    pub preampli_db: f32,
    pub bandes_db: [f32; 10],
    #[serde(default)]
    pub mode_bandes: ModeBandesEq,
    #[serde(default = "default_bandes5")]
    pub bandes5_db: [f32; 5],
    #[serde(default = "default_bandes20")]
    pub bandes20_db: [f32; 20],
}

impl Default for ReglageEq {
    fn default() -> Self {
        Self {
            actif: true,
            preampli_db: 0.0,
            bandes_db: [0.0; 10],
            mode_bandes: ModeBandesEq::Bandes10,
            bandes5_db: default_bandes5(),
            bandes20_db: default_bandes20(),
        }
    }
}

impl ReglageEq {
    /// Tranche en lecture des gains du mode actif.
    pub fn gains_actifs(&self) -> &[f32] {
        match self.mode_bandes {
            ModeBandesEq::Bandes5 => &self.bandes5_db,
            ModeBandesEq::Bandes10 => &self.bandes_db,
            ModeBandesEq::Bandes20 => &self.bandes20_db,
        }
    }

    /// Tranche mutable des gains du mode actif.
    pub fn gains_actifs_mut(&mut self) -> &mut [f32] {
        match self.mode_bandes {
            ModeBandesEq::Bandes5 => &mut self.bandes5_db,
            ModeBandesEq::Bandes10 => &mut self.bandes_db,
            ModeBandesEq::Bandes20 => &mut self.bandes20_db,
        }
    }

    /// Change le nombre de bandes en interpolant linéairement en `ln(freq)` les gains courants
    /// vers les fréquences cibles du nouveau mode.
    pub fn changer_mode_bandes(&mut self, nouveau: ModeBandesEq) {
        if self.mode_bandes == nouveau {
            return;
        }
        let src_freqs = self.mode_bandes.frequences();
        let src_len = src_freqs.len();
        let mut src_gains = [0.0_f32; 20];
        src_gains[..src_len].copy_from_slice(self.gains_actifs());

        let dst_freqs = nouveau.frequences();
        let mut dst_gains = [0.0_f32; 20];
        for (idx, &f_cible) in dst_freqs.iter().enumerate() {
            let g = if f_cible <= src_freqs[0] {
                src_gains[0]
            } else if f_cible >= src_freqs[src_len - 1] {
                src_gains[src_len - 1]
            } else {
                let mut val = src_gains[src_len - 1];
                for i in 0..(src_len - 1) {
                    let f0 = src_freqs[i];
                    let f1 = src_freqs[i + 1];
                    if f_cible >= f0 && f_cible <= f1 {
                        let denom = (f1.ln() - f0.ln()).max(1e-6);
                        let t = ((f_cible.ln() - f0.ln()) / denom).clamp(0.0, 1.0);
                        val = src_gains[i] + (src_gains[i + 1] - src_gains[i]) * t;
                        break;
                    }
                }
                val
            };
            let borne = borner_fini(g, -12.0, 12.0, 0.0);
            dst_gains[idx] = if borne.abs() < 1e-4 { 0.0 } else { borne };
        }

        match nouveau {
            ModeBandesEq::Bandes5 => self.bandes5_db.copy_from_slice(&dst_gains[..5]),
            ModeBandesEq::Bandes10 => self.bandes_db.copy_from_slice(&dst_gains[..10]),
            ModeBandesEq::Bandes20 => self.bandes20_db.copy_from_slice(&dst_gains[..20]),
        }
        self.mode_bandes = nouveau;
    }

    /// Remet le préampli et les gains du mode actif à 0 dB.
    pub fn raz_bandes(&mut self) {
        self.preampli_db = 0.0;
        self.gains_actifs_mut().fill(0.0);
    }

    /// Borne les gains entre -12 dB et +12 dB sur tous les modes.
    pub fn borner(&mut self) {
        self.preampli_db = borner_fini(self.preampli_db, -12.0, 12.0, 0.0);
        for g in &mut self.bandes5_db {
            *g = borner_fini(*g, -12.0, 12.0, 0.0);
        }
        for g in &mut self.bandes_db {
            *g = borner_fini(*g, -12.0, 12.0, 0.0);
        }
        for g in &mut self.bandes20_db {
            *g = borner_fini(*g, -12.0, 12.0, 0.0);
        }
    }

    /// Indique si l'égaliseur est entièrement neutre (préampli et bandes actives à 0 dB).
    pub fn est_plat(&self) -> bool {
        self.preampli_db.abs() < 0.01 && self.gains_actifs().iter().all(|g| g.abs() < 0.01)
    }
}

/// Préréglages d'égalisation livrés d'origine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrereglageEq {
    Plat,
    Rock,
    Classique,
    Jazz,
    Electro,
    Voix,
    Basse,
    Casque,
    Club,
    Acoustique,
}

impl PrereglageEq {
    pub const TOUS: [PrereglageEq; 10] = [
        Self::Plat,
        Self::Rock,
        Self::Classique,
        Self::Jazz,
        Self::Electro,
        Self::Voix,
        Self::Basse,
        Self::Casque,
        Self::Club,
        Self::Acoustique,
    ];

    pub fn nom(self) -> &'static str {
        match self {
            Self::Plat => "Plat",
            Self::Rock => "Rock",
            Self::Classique => "Classique",
            Self::Jazz => "Jazz",
            Self::Electro => "Électro",
            Self::Voix => "Voix",
            Self::Basse => "Basse",
            Self::Casque => "Casque",
            Self::Club => "Club",
            Self::Acoustique => "Acoustique",
        }
    }

    pub fn bandes_db(self) -> [f32; 10] {
        match self {
            Self::Plat => [0.0; 10],
            Self::Rock => [4.5, 3.0, -1.5, -3.0, -1.0, 2.0, 4.5, 5.5, 5.5, 5.0],
            Self::Classique => [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.5, -2.5, -2.5, -4.0],
            Self::Jazz => [3.0, 2.0, 1.0, 1.5, -1.5, -1.5, 0.0, 1.5, 2.5, 3.5],
            Self::Electro => [5.0, 4.0, 1.0, -1.0, -2.0, 1.0, 3.0, 4.5, 5.0, 4.5],
            Self::Voix => [-2.5, -1.5, 1.0, 3.5, 4.5, 3.5, 1.5, -0.5, -1.5, -2.0],
            Self::Basse => [6.5, 5.0, 3.5, 1.5, 0.0, -1.0, -1.5, -1.5, -1.0, -1.0],
            Self::Casque => [2.5, 4.5, 2.5, -1.5, -1.0, 1.0, 2.5, 4.5, 6.0, 6.5],
            Self::Club => [0.0, 0.0, 2.0, 3.5, 3.5, 3.5, 2.0, 0.0, 0.0, 0.0],
            Self::Acoustique => [2.5, 2.0, 1.0, 0.5, 1.5, 1.5, 2.0, 2.5, 2.0, 1.0],
        }
    }

    pub fn reglage(self) -> ReglageEq {
        ReglageEq {
            actif: true,
            preampli_db: 0.0,
            bandes_db: self.bandes_db(),
            ..ReglageEq::default()
        }
    }

    /// Construit le préréglage adapté au mode 5, 10 ou 20 bandes.
    pub fn reglage_pour_mode(self, mode: ModeBandesEq) -> ReglageEq {
        let mut reg = self.reglage();
        reg.changer_mode_bandes(mode);
        reg
    }
}

/* ——— Rack d'effets audio temps réel (Imagerie Stéréo unifiée + Compresseur Studio) ——— */

/// Réglage du processeur d'imagerie stéréo unifié (Largeur Mid/Side, Mono Graves et Espace).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReglageSpatial {
    pub actif: bool,
    /// Largeur stéréo Mid/Side : `0.0` = mono, `1.0` = neutre, `2.0` = large (200 %).
    pub largeur: f32,
    /// Fréquence sous laquelle les graves sont recentrés en mono (`0.0` = désactivé, jusqu'à `250.0` Hz).
    pub mono_basses_hz: f32,
    /// Espace & Air unifié (`0.0..=1.0`) : combine plateau Air sur les côtés et décorrélation douce.
    #[serde(alias = "profondeur")]
    pub espace: f32,
}

impl Default for ReglageSpatial {
    fn default() -> Self {
        Self {
            actif: false,
            largeur: 1.35,
            mono_basses_hz: 120.0,
            espace: 0.35,
        }
    }
}

impl ReglageSpatial {
    pub fn borner(&mut self) {
        self.largeur = borner_fini(self.largeur, 0.0, 2.0, 1.35);
        self.mono_basses_hz = borner_fini(self.mono_basses_hz, 0.0, 250.0, 120.0);
        self.espace = borner_fini(self.espace, 0.0, 1.0, 0.35);
    }
}

/// Préréglages du compresseur studio (incluant le caractère Vulf comme preset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresetCompresseur {
    #[default]
    Neutre,
    Vulf,
    Voix,
    Bus,
    Punch,
    Limiteur,
}

impl PresetCompresseur {
    pub const TOUS: [Self; 6] = [
        Self::Neutre,
        Self::Vulf,
        Self::Voix,
        Self::Bus,
        Self::Punch,
        Self::Limiteur,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Neutre => "NEUTRE",
            Self::Vulf => "VULF",
            Self::Voix => "VOIX",
            Self::Bus => "BUS",
            Self::Punch => "PUNCH",
            Self::Limiteur => "LIMITEUR",
        }
    }

    pub fn reglage(self, actif: bool) -> ReglageCompresseur {
        match self {
            Self::Neutre => ReglageCompresseur {
                actif,
                preset: Some(self),
                seuil_db: -18.0,
                ratio: 3.0,
                attaque_ms: 10.0,
                relachement_ms: 120.0,
                knee_db: 6.0,
                gain_db: 0.0,
                mix: 1.0,
                couleur_vulf: 0.0,
            },
            Self::Vulf => ReglageCompresseur {
                actif,
                preset: Some(self),
                seuil_db: -24.0,
                ratio: 6.5,
                attaque_ms: 4.5,
                relachement_ms: 85.0,
                knee_db: 8.0,
                gain_db: 4.5,
                mix: 0.80,
                couleur_vulf: 0.65,
            },
            Self::Voix => ReglageCompresseur {
                actif,
                preset: Some(self),
                seuil_db: -20.0,
                ratio: 3.5,
                attaque_ms: 12.0,
                relachement_ms: 180.0,
                knee_db: 12.0,
                gain_db: 2.5,
                mix: 1.0,
                couleur_vulf: 0.0,
            },
            Self::Bus => ReglageCompresseur {
                actif,
                preset: Some(self),
                seuil_db: -14.0,
                ratio: 2.0,
                attaque_ms: 30.0,
                relachement_ms: 80.0,
                knee_db: 6.0,
                gain_db: 1.5,
                mix: 1.0,
                couleur_vulf: 0.0,
            },
            Self::Punch => ReglageCompresseur {
                actif,
                preset: Some(self),
                seuil_db: -22.0,
                ratio: 6.0,
                attaque_ms: 2.0,
                relachement_ms: 60.0,
                knee_db: 3.0,
                gain_db: 3.5,
                mix: 0.85,
                couleur_vulf: 0.25,
            },
            Self::Limiteur => ReglageCompresseur {
                actif,
                preset: Some(self),
                seuil_db: -6.0,
                ratio: 20.0,
                attaque_ms: 0.5,
                relachement_ms: 50.0,
                knee_db: 0.0,
                gain_db: 3.0,
                mix: 1.0,
                couleur_vulf: 0.0,
            },
        }
    }
}

/// Réglage du compresseur studio classique (commandes type Pro Tools Dyn3 : Seuil, Ratio,
/// Attaque, Relâchement, Knee, Gain, Mix) + presets dont Vulf.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReglageCompresseur {
    pub actif: bool,
    pub preset: Option<PresetCompresseur>,
    /// Seuil de déclenchement en dB (`-48.0..=0.0`).
    pub seuil_db: f32,
    /// Taux de compression (`1.0..=20.0`, `>= 19.5` = limiteur ∞:1).
    pub ratio: f32,
    /// Temps d'attaque en millisecondes (`0.1..=100.0`).
    pub attaque_ms: f32,
    /// Temps de relâchement en millisecondes (`10.0..=1000.0`).
    pub relachement_ms: f32,
    /// Douceur du coude (soft knee) en dB (`0.0..=24.0`).
    pub knee_db: f32,
    /// Gain de compensation (make-up) en dB (`-12.0..=24.0`).
    pub gain_db: f32,
    /// Mélange parallèle dry/wet (`0.0..=1.0`).
    pub mix: f32,
    /// Couleur analogique/Vulf interne (activée par les presets Vulf/Punch, `0.0` en mode transparent).
    pub couleur_vulf: f32,
}

impl Default for ReglageCompresseur {
    fn default() -> Self {
        PresetCompresseur::Neutre.reglage(false)
    }
}

impl ReglageCompresseur {
    pub fn borner(&mut self) {
        self.seuil_db = borner_fini(self.seuil_db, -48.0, 0.0, -18.0);
        self.ratio = borner_fini(self.ratio, 1.0, 20.0, 3.0);
        self.attaque_ms = borner_fini(self.attaque_ms, 0.1, 100.0, 10.0);
        self.relachement_ms = borner_fini(self.relachement_ms, 10.0, 1000.0, 120.0);
        self.knee_db = borner_fini(self.knee_db, 0.0, 24.0, 6.0);
        self.gain_db = borner_fini(self.gain_db, -12.0, 24.0, 0.0);
        self.mix = borner_fini(self.mix, 0.0, 1.0, 1.0);
        self.couleur_vulf = borner_fini(self.couleur_vulf, 0.0, 1.0, 0.0);
    }
}

/// Calcule la courbe de transfert entrée → sortie en dB du compresseur (pour le graphe style Dyn3).
pub fn courbe_compresseur(reg: &ReglageCompresseur, entree_db: f32) -> f32 {
    let seuil = reg.seuil_db as f64;
    let ratio = if reg.ratio >= 19.5 {
        100.0
    } else {
        (reg.ratio as f64).max(1.0)
    };
    let pente = 1.0 - 1.0 / ratio;
    let knee = (reg.knee_db as f64).max(0.0);
    let exces = entree_db as f64 - seuil;
    let gr = if knee < 0.05 {
        if exces <= 0.0 {
            0.0
        } else {
            -pente * exces
        }
    } else if 2.0 * exces <= -knee {
        0.0
    } else if 2.0 * exces.abs() < knee {
        let x = exces + knee * 0.5;
        -pente * (x * x) / (2.0 * knee)
    } else {
        -pente * exces
    };
    (entree_db as f64 + gr + reg.gain_db as f64) as f32
}

/// Regroupement des effets du rack temps réel.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReglageEffets {
    pub spatial: ReglageSpatial,
    pub compresseur: ReglageCompresseur,
}

impl ReglageEffets {
    pub fn borner(&mut self) {
        self.spatial.borner();
        self.compresseur.borner();
    }

    pub fn est_inactif(&self) -> bool {
        !self.spatial.actif && !self.compresseur.actif
    }
}

/* ——— Primitives DSP sans allocation et sans dénormal ——— */

/// Écrase les nombres sous-normaux à 0 pour éviter tout ralentissement FPU pendant les silences.
#[inline]
fn sans_denormal(x: f64) -> f64 {
    if x.abs() < 1e-24 {
        0.0
    } else {
        x
    }
}

/// Interpolation cubique Hermite 4 points en double précision.
#[inline]
fn hermite4_f64(y0: f64, y1: f64, y2: f64, y3: f64, t: f64) -> f64 {
    let c0 = y1;
    let c1 = 0.5 * (y2 - y0);
    let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    ((c3 * t + c2) * t + c1) * t + c0
}

/// Filtre biquad mono direct form II transposé (`f64`).
#[derive(Clone, Debug)]
struct BiquadMono {
    identite: bool,
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Default for BiquadMono {
    fn default() -> Self {
        Self {
            identite: true,
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }
}

impl BiquadMono {
    fn mettre_identite(&mut self) {
        self.identite = true;
        self.b0 = 1.0;
        self.b1 = 0.0;
        self.b2 = 0.0;
        self.a1 = 0.0;
        self.a2 = 0.0;
    }

    fn raz_etat(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    /// Calcule les coefficients d'un filtre passe-haut 2e ordre (Butterworth à `q = 1/sqrt(2)`).
    fn configurer_passe_haut(&mut self, freq: f64, fs: f64, q: f64) {
        if freq <= 1.0 || freq >= fs * 0.45 {
            self.mettre_identite();
            return;
        }
        let w0 = 2.0 * PI * freq / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = (1.0 + cos_w0) * 0.5;
        let b1 = -(1.0 + cos_w0);
        let b2 = (1.0 + cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;

        let inv_a0 = 1.0 / a0;
        self.identite = false;
        self.b0 = b0 * inv_a0;
        self.b1 = b1 * inv_a0;
        self.b2 = b2 * inv_a0;
        self.a1 = a1 * inv_a0;
        self.a2 = a2 * inv_a0;
    }

    /// Calcule les coefficients High Shelf.
    fn configurer_plateau_haut(&mut self, freq: f64, fs: f64, gain_db: f64) {
        if gain_db.abs() < 0.01 || freq >= fs * 0.48 {
            self.mettre_identite();
            return;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / fs;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * 2.0_f64.sqrt();
        let deux_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + deux_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - deux_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + deux_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - deux_sqrt_a_alpha;

        let inv_a0 = 1.0 / a0;
        self.identite = false;
        self.b0 = b0 * inv_a0;
        self.b1 = b1 * inv_a0;
        self.b2 = b2 * inv_a0;
        self.a1 = a1 * inv_a0;
        self.a2 = a2 * inv_a0;
    }

    #[inline]
    fn traiter(&mut self, x: f64) -> f64 {
        if self.identite {
            return x;
        }
        let y = self.b0 * x + self.z1;
        self.z1 = sans_denormal(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = sans_denormal(self.b2 * x - self.a2 * y);
        y
    }
}

/// Filtre biquad direct form II transposé (stéréo, précision double `f64`).
#[derive(Clone, Debug)]
struct BiquadStereo {
    identite: bool,
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1_g: f64,
    z2_g: f64,
    z1_d: f64,
    z2_d: f64,
}

impl Default for BiquadStereo {
    fn default() -> Self {
        Self {
            identite: true,
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1_g: 0.0,
            z2_g: 0.0,
            z1_d: 0.0,
            z2_d: 0.0,
        }
    }
}

impl BiquadStereo {
    fn mettre_identite(&mut self) {
        self.identite = true;
        self.b0 = 1.0;
        self.b1 = 0.0;
        self.b2 = 0.0;
        self.a1 = 0.0;
        self.a2 = 0.0;
    }

    fn raz_etat(&mut self) {
        self.z1_g = 0.0;
        self.z2_g = 0.0;
        self.z1_d = 0.0;
        self.z2_d = 0.0;
    }

    /// Calcule les coefficients Peaking EQ selon les formules Audio EQ Cookbook.
    fn configurer_pic(&mut self, freq: f64, fs: f64, q: f64, gain_db: f64) {
        if gain_db.abs() < 0.01 || freq >= fs * 0.48 {
            self.mettre_identite();
            return;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        let inv_a0 = 1.0 / a0;
        self.identite = false;
        self.b0 = b0 * inv_a0;
        self.b1 = b1 * inv_a0;
        self.b2 = b2 * inv_a0;
        self.a1 = a1 * inv_a0;
        self.a2 = a2 * inv_a0;
    }

    /// Calcule les coefficients Low Shelf.
    fn configurer_plateau_bas(&mut self, freq: f64, fs: f64, gain_db: f64) {
        if gain_db.abs() < 0.01 || freq >= fs * 0.48 {
            self.mettre_identite();
            return;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / fs;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * 2.0_f64.sqrt();
        let deux_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + deux_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - deux_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + deux_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - deux_sqrt_a_alpha;

        let inv_a0 = 1.0 / a0;
        self.identite = false;
        self.b0 = b0 * inv_a0;
        self.b1 = b1 * inv_a0;
        self.b2 = b2 * inv_a0;
        self.a1 = a1 * inv_a0;
        self.a2 = a2 * inv_a0;
    }

    /// Calcule les coefficients High Shelf.
    fn configurer_plateau_haut(&mut self, freq: f64, fs: f64, gain_db: f64) {
        if gain_db.abs() < 0.01 || freq >= fs * 0.48 {
            self.mettre_identite();
            return;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / fs;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * 2.0_f64.sqrt();
        let deux_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + deux_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - deux_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + deux_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - deux_sqrt_a_alpha;

        let inv_a0 = 1.0 / a0;
        self.identite = false;
        self.b0 = b0 * inv_a0;
        self.b1 = b1 * inv_a0;
        self.b2 = b2 * inv_a0;
        self.a1 = a1 * inv_a0;
        self.a2 = a2 * inv_a0;
    }

    #[inline]
    fn traiter(&mut self, g: f64, d: f64) -> (f64, f64) {
        if self.identite {
            return (g, d);
        }
        let yg = self.b0 * g + self.z1_g;
        self.z1_g = sans_denormal(self.b1 * g - self.a1 * yg + self.z2_g);
        self.z2_g = sans_denormal(self.b2 * g - self.a2 * yg);

        let yd = self.b0 * d + self.z1_d;
        self.z1_d = sans_denormal(self.b1 * d - self.a1 * yd + self.z2_d);
        self.z2_d = sans_denormal(self.b2 * d - self.a2 * yd);

        (yg, yd)
    }

    /// Module de la fonction de transfert |H(e^{jω})| à la fréquence donnée.
    fn magnitude(&self, freq: f64, fs: f64) -> f64 {
        if self.identite {
            return 1.0;
        }
        let w = 2.0 * PI * freq / fs;
        let c1 = (-w).cos();
        let s1 = (-w).sin();
        let c2 = (-2.0 * w).cos();
        let s2 = (-2.0 * w).sin();

        let num_re = self.b0 + self.b1 * c1 + self.b2 * c2;
        let num_im = self.b1 * s1 + self.b2 * s2;
        let den_re = 1.0 + self.a1 * c1 + self.a2 * c2;
        let den_im = self.a1 * s1 + self.a2 * s2;

        let num = (num_re * num_re + num_im * num_im).sqrt();
        let den = (den_re * den_re + den_im * den_im).sqrt().max(1e-12);
        num / den
    }
}

/* ——— Processeur d'imagerie stéréo Mid/Side unifié ——— */

struct ProcesseurSpatial {
    fs: f64,
    reglage: ReglageSpatial,
    hp_side: BiquadMono,
    hp_decorr: BiquadMono,
    air_side: BiquadMono,
    largeur_courante: f64,
    espace_courant: f64,
    lissage: f64,
    retard_side: [f64; 128],
    retard_mid: [f64; 128],
    idx_retard: usize,
    delai_side_ech: usize,
    delai_mid_ech: usize,
}

impl ProcesseurSpatial {
    fn nouveau(fs: f64) -> Self {
        let reglage = ReglageSpatial::default();
        let mut s = Self {
            fs,
            largeur_courante: reglage.largeur as f64,
            espace_courant: reglage.espace as f64,
            reglage,
            hp_side: BiquadMono::default(),
            hp_decorr: BiquadMono::default(),
            air_side: BiquadMono::default(),
            lissage: 1.0 - (-1.0 / (0.008 * fs)).exp(),
            retard_side: [0.0; 128],
            retard_mid: [0.0; 128],
            idx_retard: 0,
            delai_side_ech: ((0.00065 * fs).round() as usize).clamp(1, 127),
            delai_mid_ech: ((0.00145 * fs).round() as usize).clamp(1, 127),
        };
        s.recalculer_filtres();
        s
    }

    fn configurer(&mut self, reglage: ReglageSpatial, fs: f64, reinitialiser_etat: bool) {
        let activation = !self.reglage.actif && reglage.actif;
        self.fs = fs;
        self.reglage = reglage;
        if activation && reinitialiser_etat {
            self.raz();
            self.largeur_courante = 1.0;
            self.espace_courant = 0.0;
        }
        self.recalculer_filtres();
    }

    fn changer_frequence(&mut self, fs: f64) {
        self.fs = fs;
        self.raz();
        self.recalculer_filtres();
    }

    fn raz(&mut self) {
        self.hp_side.raz_etat();
        self.hp_decorr.raz_etat();
        self.air_side.raz_etat();
        self.retard_side.fill(0.0);
        self.retard_mid.fill(0.0);
        self.idx_retard = 0;
    }

    fn recalculer_filtres(&mut self) {
        self.lissage = 1.0 - (-1.0 / (0.008 * self.fs)).exp();
        self.delai_side_ech = ((0.00065 * self.fs).round() as usize).clamp(1, 127);
        self.delai_mid_ech = ((0.00145 * self.fs).round() as usize).clamp(1, 127);
        if self.reglage.mono_basses_hz > 20.0 {
            self.hp_side
                .configurer_passe_haut(self.reglage.mono_basses_hz as f64, self.fs, FRAC_1_SQRT_2);
        } else {
            self.hp_side.mettre_identite();
        }
        let fc_decorr = (self.reglage.mono_basses_hz as f64).max(220.0);
        self.hp_decorr
            .configurer_passe_haut(fc_decorr, self.fs, FRAC_1_SQRT_2);
        // L'unique curseur Espace pilote aussi la brillance Air sur les côtés (0 → +4,5 dB à 4,8 kHz)
        let air_db = 4.5 * self.reglage.espace as f64;
        self.air_side.configurer_plateau_haut(4_800.0, self.fs, air_db);
    }

    #[inline]
    fn traiter(&mut self, g: f64, d: f64) -> (f64, f64) {
        self.largeur_courante += (self.reglage.largeur as f64 - self.largeur_courante) * self.lissage;
        self.espace_courant += (self.reglage.espace as f64 - self.espace_courant) * self.lissage;

        let m = 0.5 * (g + d);
        let s_brut = 0.5 * (g - d);

        let s_hp = self.hp_side.traiter(s_brut);
        let s_air = self.air_side.traiter(s_hp);
        let mut s = s_air * self.largeur_courante;

        // Décorrélation douce (renforce la largeur même sur des sources centrées, 100 % mono-compatible)
        let idx_s = self.idx_retard.wrapping_sub(self.delai_side_ech) & 127;
        let idx_m = self.idx_retard.wrapping_sub(self.delai_mid_ech) & 127;
        let s_ret = self.retard_side[idx_s];
        let m_hp = self.hp_decorr.traiter(m);
        let m_ret = self.retard_mid[idx_m];
        self.retard_side[self.idx_retard] = sans_denormal(s_air);
        self.retard_mid[self.idx_retard] = sans_denormal(m_hp);
        self.idx_retard = (self.idx_retard + 1) & 127;

        if self.espace_courant > 0.005 {
            // Micro-ambiances latérales (annulées exactement lors d'une somme mono M = (L+R)/2)
            s += self.espace_courant * (0.28 * s_ret + 0.16 * (m_hp - m_ret) * self.largeur_courante.min(1.4));
        }

        // Compensation douce d'énergie lors d'un élargissement au-delà de 1.0
        let comp = if self.largeur_courante > 1.0 {
            1.0 / (1.0 + 0.16 * (self.largeur_courante - 1.0))
        } else {
            1.0
        };

        ((m + s) * comp, (m - s) * comp)
    }
}

/* ——— Processeur Compresseur Studio classique (type Pro Tools Dyn3 + preset Vulf) ——— */

struct ProcesseurCompresseur {
    fs: f64,
    reglage: ReglageCompresseur,
    sc_hp_g: BiquadMono,
    sc_hp_d: BiquadMono,
    retard_g: Box<[f64; 512]>,
    retard_d: Box<[f64; 512]>,
    idx_retard: usize,
    phase_wow: f64,
    phase_flutter: f64,
    env: f64,
    lp_vulf_g: f64,
    lp_vulf_d: f64,
    seuil_courant: f64,
    ratio_courant: f64,
    knee_courant: f64,
    gain_courant: f64,
    mix_courant: f64,
    couleur_courante: f64,
    lissage: f64,
    coeff_att: f64,
    coeff_rel: f64,
    coeff_gr_rel: f64,
    gr_db_affichage: f64,
}

impl ProcesseurCompresseur {
    fn nouveau(fs: f64) -> Self {
        let reglage = ReglageCompresseur::default();
        let mut s = Self {
            fs,
            seuil_courant: reglage.seuil_db as f64,
            ratio_courant: reglage.ratio as f64,
            knee_courant: reglage.knee_db as f64,
            gain_courant: reglage.gain_db as f64,
            mix_courant: reglage.mix as f64,
            couleur_courante: reglage.couleur_vulf as f64,
            reglage,
            sc_hp_g: BiquadMono::default(),
            sc_hp_d: BiquadMono::default(),
            retard_g: Box::new([0.0; 512]),
            retard_d: Box::new([0.0; 512]),
            idx_retard: 0,
            phase_wow: 0.0,
            phase_flutter: 0.0,
            env: 0.0,
            lp_vulf_g: 0.0,
            lp_vulf_d: 0.0,
            lissage: 0.0,
            coeff_att: 0.0,
            coeff_rel: 0.0,
            coeff_gr_rel: 0.0,
            gr_db_affichage: 0.0,
        };
        s.recalculer_constantes();
        s
    }

    fn configurer(&mut self, reglage: ReglageCompresseur, fs: f64, reinitialiser_etat: bool) {
        let activation = !self.reglage.actif && reglage.actif;
        self.fs = fs;
        self.reglage = reglage;
        if activation && reinitialiser_etat {
            self.raz();
            self.seuil_courant = self.reglage.seuil_db as f64;
            self.ratio_courant = self.reglage.ratio as f64;
            self.knee_courant = self.reglage.knee_db as f64;
            self.gain_courant = self.reglage.gain_db as f64;
            self.mix_courant = self.reglage.mix as f64;
            self.couleur_courante = self.reglage.couleur_vulf as f64;
        } else if !self.reglage.actif {
            self.gr_db_affichage = 0.0;
        }
        self.recalculer_constantes();
    }

    fn changer_frequence(&mut self, fs: f64) {
        self.fs = fs;
        self.raz();
        self.recalculer_constantes();
    }

    fn raz(&mut self) {
        self.sc_hp_g.raz_etat();
        self.sc_hp_d.raz_etat();
        self.retard_g.fill(0.0);
        self.retard_d.fill(0.0);
        self.idx_retard = 0;
        self.phase_wow = 0.0;
        self.phase_flutter = 0.0;
        self.env = 0.0;
        self.lp_vulf_g = 0.0;
        self.lp_vulf_d = 0.0;
        self.gr_db_affichage = 0.0;
    }

    fn recalculer_constantes(&mut self) {
        self.lissage = 1.0 - (-1.0 / (0.008 * self.fs)).exp();
        self.sc_hp_g
            .configurer_passe_haut(85.0, self.fs, FRAC_1_SQRT_2);
        self.sc_hp_d
            .configurer_passe_haut(85.0, self.fs, FRAC_1_SQRT_2);

        let t_att = (self.reglage.attaque_ms as f64 * 0.001).clamp(0.0001, 0.2);
        let t_rel = (self.reglage.relachement_ms as f64 * 0.001).clamp(0.005, 2.0);
        self.coeff_att = 1.0 - (-1.0 / (t_att * self.fs).max(1.0)).exp();
        self.coeff_rel = 1.0 - (-1.0 / (t_rel * self.fs).max(1.0)).exp();
        self.coeff_gr_rel = 1.0 - (-1.0 / (0.110 * self.fs).max(1.0)).exp();
    }

    #[inline]
    fn reduction_gain_db(&self) -> f32 {
        self.gr_db_affichage as f32
    }

    #[inline]
    fn lire_retard_hermite(buf: &[f64; 512], idx_ecrit: usize, delai: f64) -> f64 {
        let d = delai.clamp(1.0, 507.0);
        let d_int = d.floor() as usize;
        let frac = d - d_int as f64;
        let i0 = idx_ecrit.wrapping_sub(d_int.wrapping_sub(1)) & 511;
        let i1 = idx_ecrit.wrapping_sub(d_int) & 511;
        let i2 = idx_ecrit.wrapping_sub(d_int + 1) & 511;
        let i3 = idx_ecrit.wrapping_sub(d_int + 2) & 511;
        hermite4_f64(buf[i0], buf[i1], buf[i2], buf[i3], frac)
    }

    #[inline]
    fn traiter(&mut self, g: f64, d: f64) -> (f64, f64) {
        self.seuil_courant += (self.reglage.seuil_db as f64 - self.seuil_courant) * self.lissage;
        self.ratio_courant += (self.reglage.ratio as f64 - self.ratio_courant) * self.lissage;
        self.knee_courant += (self.reglage.knee_db as f64 - self.knee_courant) * self.lissage;
        self.gain_courant += (self.reglage.gain_db as f64 - self.gain_courant) * self.lissage;
        self.mix_courant += (self.reglage.mix as f64 - self.mix_courant) * self.lissage;
        self.couleur_courante +=
            (self.reglage.couleur_vulf as f64 - self.couleur_courante) * self.lissage;

        // 1. Micro-modulation analogique douce (active uniquement pour le preset Vulf)
        let idx = self.idx_retard;
        self.retard_g[idx] = sans_denormal(g);
        self.retard_d[idx] = sans_denormal(d);
        let wow = (self.couleur_courante - 0.35).max(0.0) * 0.45;
        let (g_in, d_in) = if wow > 0.002 {
            self.phase_wow += 2.0 * PI * 0.55 / self.fs;
            if self.phase_wow >= 2.0 * PI {
                self.phase_wow -= 2.0 * PI;
            }
            self.phase_flutter += 2.0 * PI * 5.2 / self.fs;
            if self.phase_flutter >= 2.0 * PI {
                self.phase_flutter -= 2.0 * PI;
            }
            let lfo = 0.82 * self.phase_wow.sin() + 0.18 * self.phase_flutter.sin();
            let exc = (0.0014 * self.fs * wow).min(180.0);
            let delai = 1.5 + exc * (1.0 + lfo);
            (
                Self::lire_retard_hermite(&self.retard_g, idx, delai),
                Self::lire_retard_hermite(&self.retard_d, idx, delai),
            )
        } else {
            (g, d)
        };
        self.idx_retard = (idx + 1) & 511;

        // 2. Détecteur stéréo lié (hybride crête/RMS + sidechain passe-haut 85 Hz)
        let sc_g = self.sc_hp_g.traiter(g_in);
        let sc_d = self.sc_hp_d.traiter(d_in);
        let pic = sc_g.abs().max(sc_d.abs());
        let rms = (0.5 * (sc_g * sc_g + sc_d * sc_d)).sqrt();
        let niveau = 0.65 * pic + 0.35 * rms;

        let c_env = if niveau > self.env {
            self.coeff_att
        } else {
            self.coeff_rel
        };
        self.env = sans_denormal(self.env + (niveau - self.env) * c_env);

        // 3. Courbe de transfert Pro Tools Dyn3 (Seuil, Ratio, Knee, Gain)
        let ratio = if self.ratio_courant >= 19.5 {
            100.0
        } else {
            self.ratio_courant.max(1.0)
        };
        let pente = 1.0 - 1.0 / ratio;
        let knee = self.knee_courant.max(0.0);
        let niv_db = 20.0 * self.env.max(1e-6).log10();
        let exces = niv_db - self.seuil_courant;

        let gr_db = if pente <= 1e-4 {
            0.0
        } else if knee < 0.05 {
            if exces <= 0.0 {
                0.0
            } else {
                (-pente * exces).clamp(-36.0, 0.0)
            }
        } else if 2.0 * exces <= -knee {
            0.0
        } else if 2.0 * exces.abs() < knee {
            let x = exces + knee * 0.5;
            (-pente * (x * x) / (2.0 * knee)).clamp(-36.0, 0.0)
        } else {
            (-pente * exces).clamp(-36.0, 0.0)
        };

        if gr_db < self.gr_db_affichage {
            self.gr_db_affichage = gr_db;
        } else {
            self.gr_db_affichage =
                sans_denormal(self.gr_db_affichage + (gr_db - self.gr_db_affichage) * self.coeff_gr_rel);
            if self.gr_db_affichage > -1e-3 {
                self.gr_db_affichage = 0.0;
            }
        }

        let gain_lin = 10.0_f64.powf((gr_db + self.gain_courant) / 20.0);
        let mut wg = g_in * gain_lin;
        let mut wd = d_in * gain_lin;

        // 4. Coloration analogique douce si preset Vulf / Punch actif
        let col = self.couleur_courante;
        if col > 0.005 {
            let drive = 1.0 + 2.2 * col;
            let bias = 0.09 * col;
            let offset = bias.tanh();
            let norm = 1.0 / ((drive + bias).tanh() - offset).max(0.25);
            let mel = 0.55 * col;
            let sg = ((wg * drive + bias).tanh() - offset) * norm;
            let sd = ((wd * drive + bias).tanh() - offset) * norm;
            wg = wg * (1.0 - mel) + sg * mel;
            wd = wd * (1.0 - mel) + sd * mel;

            let fc = 20_000.0 * (10_500.0_f64 / 20_000.0).powf(col);
            let alpha_lp = (1.0 - (-2.0 * PI * fc / self.fs).exp()).clamp(0.01, 1.0);
            self.lp_vulf_g = sans_denormal(self.lp_vulf_g + (wg - self.lp_vulf_g) * alpha_lp);
            self.lp_vulf_d = sans_denormal(self.lp_vulf_d + (wd - self.lp_vulf_d) * alpha_lp);
            wg = self.lp_vulf_g;
            wd = self.lp_vulf_d;
        } else {
            self.lp_vulf_g = wg;
            self.lp_vulf_d = wd;
        }

        // 5. Mix parallèle dry/wet lissé
        let mix = self.mix_courant;
        (g * (1.0 - mix) + wg * mix, d * (1.0 - mix) + wd * mix)
    }
}

/* ——— Chaîne DSP complète ——— */

/// Processeur DSP stéréo complet : égaliseur 5/10/20 bandes + compresseur Vulf/VCME +
/// spatialisation stéréo + volume + balance + limiteur doux.
pub struct ChaineDsp {
    fs: f64,
    reglage: ReglageEq,
    eq_neutre: bool,
    filtres: [BiquadStereo; 20],
    nb_filtres_actifs: usize,
    preampli_lin: f64,
    preampli_courant: f64,
    filtres_precedents: [BiquadStereo; 20],
    nb_filtres_precedents: usize,
    preampli_precedent: f64,
    crossfade_eq: f64,
    wet_eq: f64,
    wet_comp: f64,
    wet_spatial: f64,
    effets: ReglageEffets,
    compresseur: ProcesseurCompresseur,
    spatial: ProcesseurSpatial,
    volume_cible: f64,
    volume_courant: f64,
    balance_cible: f64,
    balance_courante: f64,
    muet: bool,
}

impl ChaineDsp {
    pub fn nouvelle(fs: u32) -> Self {
        let fs_f = fs.max(8_000) as f64;
        let mut s = Self {
            fs: fs_f,
            reglage: ReglageEq::default(),
            eq_neutre: true,
            filtres: std::array::from_fn(|_| BiquadStereo::default()),
            nb_filtres_actifs: 10,
            preampli_lin: 1.0,
            preampli_courant: 1.0,
            filtres_precedents: std::array::from_fn(|_| BiquadStereo::default()),
            nb_filtres_precedents: 10,
            preampli_precedent: 1.0,
            crossfade_eq: 1.0,
            wet_eq: 0.0,
            wet_comp: 0.0,
            wet_spatial: 0.0,
            effets: ReglageEffets::default(),
            compresseur: ProcesseurCompresseur::nouveau(fs_f),
            spatial: ProcesseurSpatial::nouveau(fs_f),
            volume_cible: 0.8,
            volume_courant: 0.64,
            balance_cible: 0.0,
            balance_courante: 0.0,
            muet: false,
        };
        s.recalculer_filtres();
        s
    }

    pub fn changer_frequence(&mut self, fs: u32) {
        let n = fs.max(8_000) as f64;
        if (n - self.fs).abs() > 1.0 {
            self.fs = n;
            for f in &mut self.filtres {
                f.raz_etat();
            }
            for f in &mut self.filtres_precedents {
                f.raz_etat();
            }
            self.crossfade_eq = 1.0;
            self.recalculer_filtres();
            self.preampli_courant = self.preampli_lin;
            self.compresseur.changer_frequence(self.fs);
            self.spatial.changer_frequence(self.fs);
        }
    }

    pub fn raz(&mut self) {
        for f in &mut self.filtres {
            f.raz_etat();
        }
        for f in &mut self.filtres_precedents {
            f.raz_etat();
        }
        self.crossfade_eq = 1.0;
        self.preampli_courant = self.preampli_lin;
        self.compresseur.raz();
        self.spatial.raz();
    }

    pub fn appliquer_eq(&mut self, mut eq: ReglageEq) {
        eq.borner();
        let ancien_eq_actif = self.reglage.actif && !self.eq_neutre;
        let mode_change = eq.mode_bandes != self.reglage.mode_bandes;
        let saut_gain = !mode_change
            && ((eq.preampli_db - self.reglage.preampli_db).abs() > 1.5
                || eq
                    .gains_actifs()
                    .iter()
                    .zip(self.reglage.gains_actifs().iter())
                    .any(|(a, b)| (a - b).abs() > 1.5));

        if !ancien_eq_actif && self.wet_eq < 1e-4 {
            self.reglage = eq;
            for f in &mut self.filtres {
                f.raz_etat();
            }
            self.crossfade_eq = 1.0;
            self.recalculer_filtres();
            self.preampli_courant = self.preampli_lin;
            return;
        }

        if mode_change || saut_gain {
            self.filtres_precedents.clone_from(&self.filtres);
            self.nb_filtres_precedents = self.nb_filtres_actifs;
            self.preampli_precedent = self.preampli_courant;
            self.crossfade_eq = 0.0;
        }
        self.reglage = eq;
        if mode_change {
            for f in &mut self.filtres {
                f.raz_etat();
            }
        }
        self.recalculer_filtres();
    }

    pub fn appliquer_effets(&mut self, mut effets: ReglageEffets) {
        effets.borner();
        self.compresseur.configurer(
            effets.compresseur.clone(),
            self.fs,
            self.wet_comp < 1e-4,
        );
        self.spatial
            .configurer(effets.spatial.clone(), self.fs, self.wet_spatial < 1e-4);
        self.effets = effets;
    }

    /// Réduction de gain courante du compresseur en dB (`<= 0.0`, `0.0` lorsque désactivé).
    pub fn reduction_gain_db(&self) -> f32 {
        if self.effets.compresseur.actif {
            self.compresseur.reduction_gain_db()
        } else {
            0.0
        }
    }

    pub fn regler_volume(&mut self, volume: f32) {
        self.volume_cible = volume.clamp(0.0, 1.5) as f64;
    }

    pub fn regler_balance(&mut self, balance: f32) {
        self.balance_cible = balance.clamp(-1.0, 1.0) as f64;
    }

    pub fn regler_muet(&mut self, muet: bool) {
        self.muet = muet;
    }

    fn recalculer_filtres(&mut self) {
        self.eq_neutre = self.reglage.est_plat();
        self.preampli_lin = 10.0_f64.powf(self.reglage.preampli_db as f64 / 20.0);

        let freqs = self.reglage.mode_bandes.frequences();
        let gains = self.reglage.gains_actifs();
        let nb = freqs.len();
        self.nb_filtres_actifs = nb;
        let q_pic = match self.reglage.mode_bandes {
            ModeBandesEq::Bandes5 => 1.0,
            ModeBandesEq::Bandes10 => 1.41,
            ModeBandesEq::Bandes20 => 2.6,
        };

        for i in 0..nb {
            let freq = freqs[i] as f64;
            let gain = gains[i] as f64;
            if i == 0 {
                self.filtres[i].configurer_plateau_bas(freq, self.fs, gain);
            } else if i + 1 == nb {
                self.filtres[i].configurer_plateau_haut(freq, self.fs, gain);
            } else {
                self.filtres[i].configurer_pic(freq, self.fs, q_pic, gain);
            }
        }
        for f in &mut self.filtres[nb..] {
            f.mettre_identite();
            f.raz_etat();
        }
    }

    /// Traite sur place les effets de la chaîne (égaliseur, compresseur, spatialisation) sans
    /// appliquer le volume ni la balance d'écoute. Court-circuité sans modification lorsque
    /// l'égaliseur est désactivé ou plat et que les effets sont inactifs.
    pub fn traiter_fx(&mut self, tampon: &mut [f32]) {
        let eq_actif = self.reglage.actif && !self.eq_neutre;
        let effets_inactifs = self.effets.est_inactif();

        if !eq_actif
            && effets_inactifs
            && self.wet_eq < 1e-4
            && self.wet_comp < 1e-4
            && self.wet_spatial < 1e-4
        {
            self.wet_eq = 0.0;
            self.wet_comp = 0.0;
            self.wet_spatial = 0.0;
            self.crossfade_eq = 1.0;
            self.preampli_courant = self.preampli_lin;
            return;
        }

        let lissage_preampli = 1.0 - (-1.0 / (0.012 * self.fs)).exp();
        let lissage_wet = 1.0 - (-1.0 / (0.018 * self.fs)).exp();
        let pas_crossfade_eq = 1.0 / (0.015 * self.fs);
        let comp_actif = self.effets.compresseur.actif;
        let spatial_actif = self.effets.spatial.actif;
        let cible_wet_eq = if eq_actif { 1.0 } else { 0.0 };
        let cible_wet_comp = if comp_actif { 1.0 } else { 0.0 };
        let cible_wet_spatial = if spatial_actif { 1.0 } else { 0.0 };
        let nb_filtres = self.nb_filtres_actifs;
        let nb_filtres_prec = self.nb_filtres_precedents;

        for paire in tampon.chunks_exact_mut(2) {
            self.wet_eq += (cible_wet_eq - self.wet_eq) * lissage_wet;
            self.wet_comp += (cible_wet_comp - self.wet_comp) * lissage_wet;
            self.wet_spatial += (cible_wet_spatial - self.wet_spatial) * lissage_wet;
            if !eq_actif && self.wet_eq < 1e-4 {
                self.wet_eq = 0.0;
            }
            if !comp_actif && self.wet_comp < 1e-4 {
                self.wet_comp = 0.0;
            }
            if !spatial_actif && self.wet_spatial < 1e-4 {
                self.wet_spatial = 0.0;
            }

            let mut g = paire[0] as f64;
            let mut d = paire[1] as f64;

            // 1. Égaliseur 5 / 10 / 20 bandes (crossfade cosinus 15 ms + rampe wet/dry 18 ms)
            if eq_actif || self.wet_eq > 1e-4 {
                self.preampli_courant +=
                    (self.preampli_lin - self.preampli_courant) * lissage_preampli;
                let g_dry = g;
                let d_dry = d;

                let mut g_nouv = g_dry * self.preampli_courant;
                let mut d_nouv = d_dry * self.preampli_courant;
                for filtre in &mut self.filtres[..nb_filtres] {
                    if !filtre.identite {
                        let (ng, nd) = filtre.traiter(g_nouv, d_nouv);
                        g_nouv = ng;
                        d_nouv = nd;
                    }
                }

                let (g_eq, d_eq) = if self.crossfade_eq < 1.0 {
                    let mut g_anc = g_dry * self.preampli_precedent;
                    let mut d_anc = d_dry * self.preampli_precedent;
                    for filtre in &mut self.filtres_precedents[..nb_filtres_prec] {
                        if !filtre.identite {
                            let (ng, nd) = filtre.traiter(g_anc, d_anc);
                            g_anc = ng;
                            d_anc = nd;
                        }
                    }
                    self.crossfade_eq = (self.crossfade_eq + pas_crossfade_eq).min(1.0);
                    let t = 0.5 - 0.5 * (PI * self.crossfade_eq).cos();
                    (
                        g_anc * (1.0 - t) + g_nouv * t,
                        d_anc * (1.0 - t) + d_nouv * t,
                    )
                } else {
                    (g_nouv, d_nouv)
                };

                let w = self.wet_eq;
                g = g_dry * (1.0 - w) + g_eq * w;
                d = d_dry * (1.0 - w) + d_eq * w;
            }

            // 2. Compresseur Vulf / VCME (rampe wet/dry 18 ms)
            if comp_actif || self.wet_comp > 1e-4 {
                let g_dry = g;
                let d_dry = d;
                let (g_comp, d_comp) = self.compresseur.traiter(g_dry, d_dry);
                let w = self.wet_comp;
                g = g_dry * (1.0 - w) + g_comp * w;
                d = d_dry * (1.0 - w) + d_comp * w;
            }

            // 3. Spatialisation stéréo Mid/Side (rampe wet/dry 18 ms)
            if spatial_actif || self.wet_spatial > 1e-4 {
                let g_dry = g;
                let d_dry = d;
                let (g_sp, d_sp) = self.spatial.traiter(g_dry, d_dry);
                let w = self.wet_spatial;
                g = g_dry * (1.0 - w) + g_sp * w;
                d = d_dry * (1.0 - w) + d_sp * w;
            }

            paire[0] = g as f32;
            paire[1] = d as f32;
        }
    }

    /// Applique sur place l'étage d'écoute utilisateur : volume lissé, muet, balance et limiteur
    /// doux transparent.
    pub fn appliquer_sortie(&mut self, tampon: &mut [f32]) {
        let cible_vol = if self.muet {
            0.0
        } else {
            let v = self.volume_cible;
            if v <= 1.0 {
                v * v
            } else {
                v
            }
        };
        let vol_stabilise = (cible_vol - self.volume_courant).abs() < 1e-6;
        let bal_stabilisee = (self.balance_cible - self.balance_courante).abs() < 1e-6;

        if vol_stabilise && bal_stabilisee {
            self.volume_courant = cible_vol;
            self.balance_courante = self.balance_cible;
            if self.volume_courant == 0.0 {
                tampon.fill(0.0);
                return;
            }
            if (self.volume_courant - 1.0).abs() < 1e-6 && self.balance_courante.abs() < 1e-6 {
                // Passage direct transparent : limiteur doux uniquement au-delà de 0.985
                for s in tampon.iter_mut() {
                    *s = limiteur_doux(*s);
                }
                return;
            }
            let gain_g =
                (self.volume_courant * (1.0 - self.balance_courante.max(0.0)).sqrt()) as f32;
            let gain_d =
                (self.volume_courant * (1.0 + self.balance_courante.min(0.0)).sqrt()) as f32;
            for paire in tampon.chunks_exact_mut(2) {
                paire[0] = limiteur_doux(paire[0] * gain_g);
                paire[1] = limiteur_doux(paire[1] * gain_d);
            }
            return;
        }

        let lissage = 1.0 - (-1.0 / (0.008 * self.fs)).exp();
        for paire in tampon.chunks_exact_mut(2) {
            self.volume_courant += (cible_vol - self.volume_courant) * lissage;
            self.balance_courante += (self.balance_cible - self.balance_courante) * lissage;
            let gain_g = self.volume_courant * (1.0 - self.balance_courante.max(0.0)).sqrt();
            let gain_d = self.volume_courant * (1.0 + self.balance_courante.min(0.0)).sqrt();
            paire[0] = limiteur_doux((paire[0] as f64 * gain_g) as f32);
            paire[1] = limiteur_doux((paire[1] as f64 * gain_d) as f32);
        }
    }

    /// Traite sur place un tampon stéréo entrelacé (`[G0, D0, G1, D1, ...]`).
    /// Court-circuite totalement le DSP lorsque l'égaliseur est désactivé ou plat et que les effets sont inactifs.
    pub fn traiter_stereo(&mut self, tampon: &mut [f32]) {
        self.traiter_fx(tampon);
        self.appliquer_sortie(tampon);
    }
}

/// Calcule la courbe de réponse totale en dB de l'égaliseur sur une liste de fréquences (pour l'UI).
pub fn courbe_reponse_eq(reglage: &ReglageEq, fs: u32, frequences: &[f32]) -> Vec<f32> {
    if !reglage.actif || reglage.est_plat() {
        return vec![0.0; frequences.len()];
    }
    let mut chaine = ChaineDsp::nouvelle(fs);
    chaine.appliquer_eq(reglage.clone());
    let nb = chaine.nb_filtres_actifs;
    frequences
        .iter()
        .map(|&f| {
            let mut mag = chaine.preampli_lin;
            for filtre in &chaine.filtres[..nb] {
                mag *= filtre.magnitude(f as f64, chaine.fs);
            }
            (20.0 * mag.max(1e-6).log10()) as f32
        })
        .collect()
}

#[inline]
fn limiteur_doux(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    if x.abs() <= 0.985 {
        x
    } else {
        let s = x.signum();
        let exces = (x.abs() - 0.985) / 0.015;
        s * (0.985 + 0.015 * exces.tanh())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_plat_est_transparent() {
        let mut dsp = ChaineDsp::nouvelle(48_000);
        dsp.regler_volume(1.0);
        let mut buf = vec![0.25_f32, -0.25, 0.5, -0.5, 0.1, 0.2];
        let mut chauffe = vec![0.0_f32; 16_000];
        dsp.traiter_stereo(&mut chauffe);
        let attendu = buf.clone();
        dsp.traiter_stereo(&mut buf);
        for (a, b) in buf.iter().zip(attendu.iter()) {
            assert_eq!(*a, *b, "bit-perfect attendu à 100 % : {a} vs {b}");
        }
    }

    #[test]
    fn eq_amplifie_la_bande_ciblee() {
        let mut reg = ReglageEq::default();
        reg.bandes_db[4] = 6.0;
        let rep = courbe_reponse_eq(&reg, 48_000, &[100.0, 1_000.0, 10_000.0]);
        assert!(
            rep[1] > 5.0 && rep[1] < 7.0,
            "gain 1 kHz attendu ~6 dB, obtenu {}",
            rep[1]
        );
        assert!(rep[0].abs() < 1.0);
        assert!(rep[2].abs() < 1.0);
    }

    #[test]
    fn eq_change_mode_5_10_20_bandes() {
        let mut reg = ReglageEq::default();
        reg.bandes_db = [-6.0, -4.0, -1.0, 2.0, 6.0, 3.0, 1.0, 3.0, 6.0, 6.0];

        let rep10 = courbe_reponse_eq(&reg, 48_000, &[40.0, 1_000.0, 16_000.0]);
        assert!(rep10[0] < -3.0, "40 Hz en 10B : {}", rep10[0]);
        assert!(rep10[1] > 4.5, "1 kHz en 10B : {}", rep10[1]);
        assert!(rep10[2] > 3.0, "16 kHz en 10B : {}", rep10[2]);

        // Passage 10B -> 20B : 1 kHz (index 10) conserve exactement son gain +6 dB
        reg.changer_mode_bandes(ModeBandesEq::Bandes20);
        assert_eq!(reg.mode_bandes, ModeBandesEq::Bandes20);
        assert_eq!(reg.gains_actifs().len(), 20);
        assert!(
            (reg.bandes20_db[10] - 6.0).abs() < 0.05,
            "gain 1 kHz interpolé attendu 6 dB, obtenu {}",
            reg.bandes20_db[10]
        );
        let rep20 = courbe_reponse_eq(&reg, 48_000, &[40.0, 1_000.0, 16_000.0]);
        assert!(rep20[0] < -3.0, "40 Hz en 20B : {}", rep20[0]);
        assert!(rep20[1] > 4.5, "1 kHz en 20B : {}", rep20[1]);
        assert!(rep20[2] > 3.0, "16 kHz en 20B : {}", rep20[2]);

        // Passage 20B -> 5B : préserve la forme globale (grave creusé, médium/aigu relevés)
        reg.changer_mode_bandes(ModeBandesEq::Bandes5);
        assert_eq!(reg.mode_bandes, ModeBandesEq::Bandes5);
        assert_eq!(reg.gains_actifs().len(), 5);
        let rep5 = courbe_reponse_eq(&reg, 48_000, &[40.0, 910.0, 16_000.0]);
        assert!(rep5[0] < -3.0, "40 Hz en 5B : {}", rep5[0]);
        assert!(rep5[1] > 3.0, "910 Hz en 5B : {}", rep5[1]);
        assert!(rep5[2] > 2.5, "16 kHz en 5B : {}", rep5[2]);

        let rock20 = PrereglageEq::Rock.reglage_pour_mode(ModeBandesEq::Bandes20);
        assert_eq!(rock20.mode_bandes, ModeBandesEq::Bandes20);
        assert!(!rock20.est_plat());

        reg.raz_bandes();
        assert!(reg.est_plat());
    }

    #[test]
    fn spatial_elargit_side_et_centre_basses() {
        let fs = 48_000_u32;
        let mut dsp = ChaineDsp::nouvelle(fs);
        dsp.regler_volume(1.0);
        let mut chauffe = vec![0.0_f32; 16_000];
        dsp.traiter_stereo(&mut chauffe);

        let mut effets = ReglageEffets::default();
        effets.spatial = ReglageSpatial {
            actif: true,
            largeur: 1.75,
            mono_basses_hz: 150.0,
            espace: 0.45,
        };
        dsp.appliquer_effets(effets);

        // 1. Signal 2 kHz avec contenu latéral : la composante Side doit être élargie
        let n_trames = 2_048;
        let mut buf_haut = vec![0.0_f32; n_trames * 2];
        let mut e_side_in = 0.0_f64;
        for i in 0..n_trames {
            let ph = 2.0 * std::f32::consts::PI * 2_000.0 * i as f32 / fs as f32;
            let m = 0.35 * ph.sin();
            let s = 0.15 * ph.cos();
            buf_haut[i * 2] = m + s;
            buf_haut[i * 2 + 1] = m - s;
            if i >= n_trames / 2 {
                e_side_in += (s as f64) * (s as f64);
            }
        }
        dsp.traiter_stereo(&mut buf_haut);

        let mut e_side_out = 0.0_f64;
        for i in (n_trames / 2)..n_trames {
            let g = buf_haut[i * 2];
            let d = buf_haut[i * 2 + 1];
            assert!(g.is_finite() && d.is_finite());
            let s = 0.5 * (g - d) as f64;
            e_side_out += s * s;
        }
        let rms_in = (e_side_in / (n_trames / 2) as f64).sqrt();
        let rms_out = (e_side_out / (n_trames / 2) as f64).sqrt();
        assert!(
            rms_out > rms_in * 1.25,
            "élargissement attendu à 2 kHz : rms_out={rms_out:.4} vs rms_in={rms_in:.4}"
        );

        // 2. Signal grave pur Side à 55 Hz : doit être fortement centré (atténué en Side)
        dsp.raz();
        let n_bas = 4_096;
        let mut buf_bas = vec![0.0_f32; n_bas * 2];
        let mut e_bas_in = 0.0_f64;
        for i in 0..n_bas {
            let ph = 2.0 * std::f32::consts::PI * 55.0 * i as f32 / fs as f32;
            let s = 0.4 * ph.sin();
            buf_bas[i * 2] = s;
            buf_bas[i * 2 + 1] = -s;
            if i >= n_bas / 2 {
                e_bas_in += (s as f64) * (s as f64);
            }
        }
        dsp.traiter_stereo(&mut buf_bas);

        let mut e_bas_out = 0.0_f64;
        for i in (n_bas / 2)..n_bas {
            let g = buf_bas[i * 2];
            let d = buf_bas[i * 2 + 1];
            assert!(g.is_finite() && d.is_finite());
            let s = 0.5 * (g - d) as f64;
            e_bas_out += s * s;
        }
        let rms_bas_in = (e_bas_in / (n_bas / 2) as f64).sqrt();
        let rms_bas_out = (e_bas_out / (n_bas / 2) as f64).sqrt();
        assert!(
            rms_bas_out < rms_bas_in * 0.4,
            "centrage des graves attendu à 55 Hz : rms_out={rms_bas_out:.4} vs rms_in={rms_bas_in:.4}"
        );
    }

    #[test]
    fn compresseur_presets_reduisent_gain_sans_clip_ni_nan() {
        let fs = 48_000_u32;
        for preset in PresetCompresseur::TOUS {
            let mut dsp = ChaineDsp::nouvelle(fs);
            dsp.regler_volume(1.0);
            let mut chauffe = vec![0.0_f32; 16_000];
            dsp.traiter_stereo(&mut chauffe);

            let mut effets = ReglageEffets::default();
            effets.compresseur = preset.reglage(true);
            dsp.appliquer_effets(effets);

            let n_trames = 4_096;
            let mut buf = vec![0.0_f32; n_trames * 2];
            for i in 0..n_trames {
                let ph = 2.0 * std::f32::consts::PI * 440.0 * i as f32 / fs as f32;
                let s = 0.85 * ph.sin();
                buf[i * 2] = s;
                buf[i * 2 + 1] = s;
            }
            dsp.traiter_stereo(&mut buf);

            for &ech in &buf {
                assert!(ech.is_finite(), "échantillon non fini en preset {:?}", preset);
                assert!(
                    ech.abs() <= 1.0,
                    "écrêtage détecté en preset {:?} : {}",
                    preset,
                    ech
                );
            }

            let gr = dsp.reduction_gain_db();
            assert!(
                gr < -0.5 && gr.is_finite(),
                "réduction de gain attendue < -0.5 dB en preset {:?}, obtenu {}",
                preset,
                gr
            );

            dsp.appliquer_effets(ReglageEffets::default());
            assert_eq!(dsp.reduction_gain_db(), 0.0);
        }
    }

    #[test]
    fn limiteur_evite_ecretage() {
        assert!(limiteur_doux(5.0) <= 1.0);
        assert!(limiteur_doux(-5.0) >= -1.0);
        assert!((limiteur_doux(0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn bascule_eq_et_effets_sans_discontinuite() {
        let fs = 48_000_u32;
        let mut dsp = ChaineDsp::nouvelle(fs);
        dsp.regler_volume(1.0);
        let mut chauffe = vec![0.0_f32; 16_000];
        dsp.traiter_stereo(&mut chauffe);

        let bloc_trames = 256_usize;
        let mut idx_trame = 0_u64;
        let mut prec_g: Option<f32> = None;
        let mut prec_d: Option<f32> = None;
        let mut saut_max = 0.0_f32;

        let mut traiter_blocs = |dsp: &mut ChaineDsp, nb_blocs: usize, etape: &str| {
            let mut buf = vec![0.0_f32; bloc_trames * 2];
            for _ in 0..nb_blocs {
                for i in 0..bloc_trames {
                    let ph = 2.0 * std::f64::consts::PI * 440.0 * idx_trame as f64 / fs as f64;
                    let s = (0.5 * ph.sin()) as f32;
                    buf[i * 2] = s;
                    buf[i * 2 + 1] = s;
                    idx_trame += 1;
                }
                dsp.traiter_stereo(&mut buf);
                for paire in buf.chunks_exact(2) {
                    let g = paire[0];
                    let d = paire[1];
                    assert!(
                        g.is_finite() && d.is_finite(),
                        "échantillon non fini à l'étape {etape}"
                    );
                    assert!(
                        g.abs() <= 1.0 && d.abs() <= 1.0,
                        "amplitude > 1.0 à l'étape {etape} : g={g}, d={d}"
                    );
                    if let (Some(pg), Some(pd)) = (prec_g, prec_d) {
                        let dg = (g - pg).abs();
                        let dd = (d - pd).abs();
                        saut_max = saut_max.max(dg).max(dd);
                        assert!(
                            dg < 0.15 && dd < 0.15,
                            "discontinuité détectée à l'étape {etape} : dg={dg:.4}, dd={dd:.4}"
                        );
                    }
                    prec_g = Some(g);
                    prec_d = Some(d);
                }
            }
        };

        // Régime initial neutre
        traiter_blocs(&mut dsp, 4, "neutre");

        // EQ ON (Rock 10B)
        let mut eq = PrereglageEq::Rock.reglage();
        dsp.appliquer_eq(eq.clone());
        traiter_blocs(&mut dsp, 10, "eq_rock_10b");

        // Passage 20B
        eq.changer_mode_bandes(ModeBandesEq::Bandes20);
        dsp.appliquer_eq(eq.clone());
        traiter_blocs(&mut dsp, 10, "eq_20b");

        // Passage 5B
        eq.changer_mode_bandes(ModeBandesEq::Bandes5);
        dsp.appliquer_eq(eq.clone());
        traiter_blocs(&mut dsp, 10, "eq_5b");

        // EQ OFF
        eq.actif = false;
        dsp.appliquer_eq(eq);
        traiter_blocs(&mut dsp, 10, "eq_off");

        // Spatial ON (largeur 1.8, espace 0.5)
        let mut effets = ReglageEffets::default();
        effets.spatial = ReglageSpatial {
            actif: true,
            largeur: 1.8,
            espace: 0.5,
            ..ReglageSpatial::default()
        };
        dsp.appliquer_effets(effets.clone());
        traiter_blocs(&mut dsp, 10, "spatial_on");

        // Spatial OFF
        effets.spatial.actif = false;
        dsp.appliquer_effets(effets.clone());
        traiter_blocs(&mut dsp, 10, "spatial_off");

        // Compresseur preset Vulf ON
        effets.compresseur = PresetCompresseur::Vulf.reglage(true);
        dsp.appliquer_effets(effets.clone());
        traiter_blocs(&mut dsp, 12, "comp_vulf");

        // Passage preset Punch
        effets.compresseur = PresetCompresseur::Punch.reglage(true);
        dsp.appliquer_effets(effets.clone());
        traiter_blocs(&mut dsp, 10, "comp_punch");

        // Passage preset Voix
        effets.compresseur = PresetCompresseur::Voix.reglage(true);
        dsp.appliquer_effets(effets.clone());
        traiter_blocs(&mut dsp, 10, "comp_voix");

        // Compresseur OFF
        effets.compresseur.actif = false;
        dsp.appliquer_effets(effets);
        traiter_blocs(&mut dsp, 12, "comp_off");

        assert!(saut_max < 0.15, "saut max trop élevé : {saut_max:.4}");
    }
}
