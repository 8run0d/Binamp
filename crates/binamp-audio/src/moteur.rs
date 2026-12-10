//! Moteur audio temps réel haute fidélité de Binamp (`MoteurAudio`).
//!
//! Architecture découplée en quatre fils pour garantir zéro glitch, latence minimale et
//! sobriété CPU :
//! 1. **Fil Décodeur (`binamp-decode`)** : seul responsable des I/O disque, de Symphonia et des
//!    seeks ; maintient ~3 secondes d'avance décodées dans un anneau circulaire fixe (zéro `drain`,
//!    zéro réallocation) et dort sur `Condvar` dès que l'avance est pleine.
//! 2. **Callback Audio Temps Réel (`libpulse.so.0` / PipeWire RT)** : zéro I/O, zéro allocation,
//!    zéro FFT, zéro verrou bloquant. Lecture bit-perfect sur l'échantillon entier en vitesse 1×,
//!    interpolation cubique Hermite 4 points lors de la manipulation du disque, enveloppes
//!    anti-clic pures (8 ms) sans déformation de hauteur sur lecture/pause/stop/seek, DSP `f64`
//!    court-circuité si l'égaliseur est plat.
//! 3. **Fil Analyse (`binamp-analyse`)** : consomme un anneau SPSC dédié à 60 Hz max, calcule la
//!    FFT 2048, les 64 bandes, le spectrogramme, l'oscilloscope et `beat_pulse`, puis dort en pause.
//! 4. **Worker Forme d'onde (`binamp-onde`)** : fil unique persistant qui annule immédiatement tout
//!    calcul obsolète lors d'un changement rapide de piste.

use crate::analyse::{
    calculer_forme_onde_fichier_annulable, calculer_forme_onde_octets_annulable,
    AnalyseurTempsReel, FormeOndePiste, MesureSortie, TrameAnalyse,
};
use crate::decodeur::{effacer_octets, est_conteneur_video, DecodeurAudio, InfosFlux};
use crate::dsp::{ChaineDsp, ReglageEffets, ReglageEq};
use crate::sortie::{ouvrir_flux_temps_reel, FluxSortie};
use std::cell::UnsafeCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{compiler_fence, AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// État haut niveau de la lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EtatLecture {
    Arrete,
    EnLecture,
    EnPause,
}

/// Instantané de l'état courant du moteur (lu par l'interface).
#[derive(Clone, Debug)]
pub struct InstantaneMoteur {
    pub etat: EtatLecture,
    pub piste: Option<PathBuf>,
    pub infos: InfosFlux,
    pub position_sec: f64,
    pub vitesse_effective: f32,
    /// Vitesse de lecture réglée par l'utilisateur (`0.25..=2.0`, défaut `1.0`).
    pub vitesse_lecture: f32,
    pub volume: f32,
    pub balance: f32,
    pub muet: bool,
    pub eq: ReglageEq,
    pub effets: ReglageEffets,
    /// Réduction de gain courante du compresseur en dB (`<= 0.0`).
    pub reduction_gain_db: f32,
    pub backend: String,
    pub erreur: Option<String>,
    /// Compteur incrémenté chaque fois qu'une piste arrive naturellement à sa fin.
    pub pistes_terminees: u64,
    /// Nombre d'underflows signalés par le serveur audio (objectif : 0).
    pub underflows: u64,
    /// Pire durée de callback temps réel observée, en microsecondes.
    pub callback_max_us: u64,
}

impl Default for InstantaneMoteur {
    fn default() -> Self {
        Self {
            etat: EtatLecture::Arrete,
            piste: None,
            infos: InfosFlux::default(),
            position_sec: 0.0,
            vitesse_effective: 0.0,
            vitesse_lecture: 1.0,
            volume: 0.8,
            balance: 0.0,
            muet: false,
            eq: ReglageEq::default(),
            effets: ReglageEffets::default(),
            reduction_gain_db: 0.0,
            backend: String::new(),
            erreur: None,
            pistes_terminees: 0,
            underflows: 0,
            callback_max_us: 0,
        }
    }
}

/* ——— Anneau circulaire PCM fixe (SPSC : Décodeur → Callback RT) ——— */

/// Capacité fixe puissance de 2 : 524 288 trames stéréo (~10,9 s à 48 kHz = 4 Mio fixes).
const CAP_TRAMES_PCM: usize = 1 << 19;
const MASQUE_PCM: usize = CAP_TRAMES_PCM - 1;

struct AnneauPcm {
    donnees: Box<[UnsafeCell<f32>]>,
    /// Première trame absolue encore valide dans l'anneau.
    debut_trame: AtomicU64,
    /// Première trame absolue pas encore écrite (les trames valides sont `[debut_trame..ecrit_trame)`).
    ecrit_trame: AtomicU64,
    /// Dernière position entière de lecture publiée par le callback RT.
    tete_lue: AtomicU64,
    /// Vrai lorsque le décodeur a atteint la fin de la piste.
    fin_fichier: AtomicBool,
    /// Protocole de bascule sans verrou bloquant côté RT : le décodeur lève `en_bascule`,
    /// attend que `rt_actif` passe à `false`, réinitialise l'anneau puis relâche `en_bascule`.
    en_bascule: AtomicBool,
    rt_actif: AtomicBool,
}

unsafe impl Sync for AnneauPcm {}
unsafe impl Send for AnneauPcm {}

impl AnneauPcm {
    fn nouveau() -> Self {
        // `vec![0.0; N]` utilise des pages zéro paresseuses de l'OS (calloc) sans toucher 4 Mo au démarrage ;
        // `UnsafeCell<f32>` est `#[repr(transparent)]`, sa représentation mémoire est identique à `f32`.
        let brut: Box<[f32]> = vec![0.0_f32; CAP_TRAMES_PCM * 2].into_boxed_slice();
        let donnees: Box<[UnsafeCell<f32>]> = unsafe {
            Box::from_raw(Box::into_raw(brut) as *mut [UnsafeCell<f32>])
        };
        Self {
            donnees,
            debut_trame: AtomicU64::new(0),
            ecrit_trame: AtomicU64::new(0),
            tete_lue: AtomicU64::new(0),
            fin_fichier: AtomicBool::new(false),
            en_bascule: AtomicBool::new(false),
            rt_actif: AtomicBool::new(false),
        }
    }

    /// Commence une section exclusive côté Décodeur (changement de piste, seek, effacement).
    fn debut_bascule(&self) {
        self.en_bascule.store(true, Ordering::SeqCst);
        while self.rt_actif.load(Ordering::Acquire) {
            std::hint::spin_loop();
        }
    }

    fn fin_bascule(&self) {
        self.en_bascule.store(false, Ordering::Release);
    }

    /// À appeler uniquement pendant une bascule (`debut_bascule` actif).
    fn raz_a(&self, trame_depart: u64) {
        self.debut_trame.store(trame_depart, Ordering::Relaxed);
        self.ecrit_trame.store(trame_depart, Ordering::Relaxed);
        self.tete_lue.store(trame_depart, Ordering::Relaxed);
        self.fin_fichier.store(false, Ordering::Release);
    }

    /// Écrase les échantillons en mémoire (à appeler uniquement pendant une bascule).
    fn effacer(&self) {
        for cell in self.donnees.iter() {
            unsafe {
                std::ptr::write_volatile(cell.get(), 0.0);
            }
        }
        compiler_fence(Ordering::SeqCst);
        self.raz_a(0);
    }

    /// Ajoute un bloc stéréo décodé côté producteur (Décodeur).
    /// Retourne le nombre de trames effectivement écrites (0 si l'anneau ne peut pas avancer
    /// sans empiéter sur la fenêtre d'historique proche de la tête de lecture).
    fn pousser_stereo(&self, stereo: &[f32], marge_historique_trames: u64) -> usize {
        let trames = stereo.len() / 2;
        if trames == 0 {
            return 0;
        }
        let mut debut = self.debut_trame.load(Ordering::Relaxed);
        let ecrit = self.ecrit_trame.load(Ordering::Relaxed);
        let tete = self.tete_lue.load(Ordering::Acquire);

        let besoin = ecrit.saturating_add(trames as u64);
        let max_autorise = debut.saturating_add(CAP_TRAMES_PCM as u64 - 64);

        if besoin > max_autorise {
            let nouveau_debut_voulu = besoin.saturating_sub(CAP_TRAMES_PCM as u64 - 64);
            let limite_tete = tete.saturating_sub(marge_historique_trames);
            if nouveau_debut_voulu > limite_tete {
                // La tête n'a pas encore assez avancé : on laisse le décodeur dormir.
                return 0;
            }
            debut = nouveau_debut_voulu;
            self.debut_trame.store(debut, Ordering::Release);
        }

        for i in 0..trames {
            let slot = ((ecrit as usize + i) & MASQUE_PCM) * 2;
            unsafe {
                *self.donnees[slot].get() = stereo[i * 2];
                *self.donnees[slot + 1].get() = stereo[i * 2 + 1];
            }
        }
        self.ecrit_trame
            .store(ecrit.saturating_add(trames as u64), Ordering::Release);
        trames
    }

    /// Lecture bit-perfect d'une trame entière exacte (côté consommateur RT).
    #[inline]
    fn lire_entier(&self, idx: u64) -> (f32, f32) {
        let slot = (idx as usize & MASQUE_PCM) * 2;
        unsafe { (*self.donnees[slot].get(), *self.donnees[slot + 1].get()) }
    }

    /// Interpolation cubique Catmull-Rom / Hermite à 4 points pour le varispeed / disque.
    #[inline]
    fn lire_hermite(&self, pos_abs: f64, debut: u64, ecrit: u64) -> (f32, f32) {
        if ecrit <= debut + 1 {
            return (0.0, 0.0);
        }
        let min_f = debut as f64;
        let max_f = (ecrit - 1) as f64;
        let p = pos_abs.clamp(min_f, max_f);
        let i1 = p.floor() as u64;
        let t = (p - i1 as f64) as f32;

        let i0 = i1.saturating_sub(1).max(debut);
        let i2 = (i1 + 1).min(ecrit - 1);
        let i3 = (i1 + 2).min(ecrit - 1);

        let (g0, d0) = self.lire_entier(i0);
        let (g1, d1) = self.lire_entier(i1);
        let (g2, d2) = self.lire_entier(i2);
        let (g3, d3) = self.lire_entier(i3);

        (
            hermite4(g0, g1, g2, g3, t),
            hermite4(d0, d1, d2, d3, t),
        )
    }
}

#[inline]
fn hermite4(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let c0 = y1;
    let c1 = 0.5 * (y2 - y0);
    let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    ((c3 * t + c2) * t + c1) * t + c0
}

/* ——— Anneau SPSC léger vers le fil Analyse (zéro contention côté RT) ——— */

const CAP_ANALYSE_ECHANTILLONS: usize = 1 << 14; // 16 384 f32 = 8 192 trames stéréo (~170 ms)
const MASQUE_ANALYSE: usize = CAP_ANALYSE_ECHANTILLONS - 1;

struct AnneauAnalyse {
    donnees: Box<[UnsafeCell<f32>]>,
    ecriture: AtomicUsize,
    lecture: AtomicUsize,
}

unsafe impl Sync for AnneauAnalyse {}
unsafe impl Send for AnneauAnalyse {}

impl AnneauAnalyse {
    fn nouveau() -> Self {
        let mut v = Vec::with_capacity(CAP_ANALYSE_ECHANTILLONS);
        for _ in 0..CAP_ANALYSE_ECHANTILLONS {
            v.push(UnsafeCell::new(0.0_f32));
        }
        Self {
            donnees: v.into_boxed_slice(),
            ecriture: AtomicUsize::new(0),
            lecture: AtomicUsize::new(0),
        }
    }

    fn pousser_non_bloquant(&self, stereo: &[f32]) {
        let w = self.ecriture.load(Ordering::Relaxed);
        let r = self.lecture.load(Ordering::Acquire);
        let libre = CAP_ANALYSE_ECHANTILLONS.saturating_sub(w.wrapping_sub(r));
        let n = stereo.len().min(libre & !1);
        for i in 0..n {
            let slot = (w.wrapping_add(i)) & MASQUE_ANALYSE;
            unsafe {
                *self.donnees[slot].get() = stereo[i];
            }
        }
        self.ecriture.store(w.wrapping_add(n), Ordering::Release);
    }

    fn lire_tout(&self, dest: &mut Vec<f32>) -> usize {
        dest.clear();
        let w = self.ecriture.load(Ordering::Acquire);
        let r = self.lecture.load(Ordering::Relaxed);
        let dispo = w.wrapping_sub(r) & !1;
        if dispo == 0 {
            return 0;
        }
        let n = dispo.min(CAP_ANALYSE_ECHANTILLONS);
        dest.reserve(n);
        for i in 0..n {
            let slot = (r.wrapping_add(i)) & MASQUE_ANALYSE;
            unsafe {
                dest.push(*self.donnees[slot].get());
            }
        }
        self.lecture.store(r.wrapping_add(n), Ordering::Release);
        n
    }

    fn vider(&self) {
        let w = self.ecriture.load(Ordering::Acquire);
        self.lecture.store(w, Ordering::Release);
    }
}

/* ——— Anneau SPSC des niveaux de sortie post-volume (pour le vumètre de saturation) ——— */

const CAP_MESURES_SORTIE: usize = 64;
const MASQUE_MESURES_SORTIE: usize = CAP_MESURES_SORTIE - 1;

struct AnneauMesureSortie {
    donnees: Box<[UnsafeCell<MesureSortie>]>,
    ecriture: AtomicUsize,
    lecture: AtomicUsize,
}

unsafe impl Sync for AnneauMesureSortie {}
unsafe impl Send for AnneauMesureSortie {}

impl AnneauMesureSortie {
    fn nouveau() -> Self {
        let mut v = Vec::with_capacity(CAP_MESURES_SORTIE);
        for _ in 0..CAP_MESURES_SORTIE {
            v.push(UnsafeCell::new(MesureSortie::default()));
        }
        Self {
            donnees: v.into_boxed_slice(),
            ecriture: AtomicUsize::new(0),
            lecture: AtomicUsize::new(0),
        }
    }

    fn pousser_bloc_stereo(&self, stereo: &[f32]) {
        let w = self.ecriture.load(Ordering::Relaxed);
        let r = self.lecture.load(Ordering::Acquire);
        if w.wrapping_sub(r) >= CAP_MESURES_SORTIE {
            return;
        }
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
        if trames == 0 {
            return;
        }
        let slot = w & MASQUE_MESURES_SORTIE;
        unsafe {
            *self.donnees[slot].get() = MesureSortie {
                somme_g,
                somme_d,
                max_g,
                max_d,
                trames,
            };
        }
        self.ecriture.store(w.wrapping_add(1), Ordering::Release);
    }

    fn lire_et_agreger(&self) -> Option<MesureSortie> {
        let w = self.ecriture.load(Ordering::Acquire);
        let r = self.lecture.load(Ordering::Relaxed);
        let dispo = w.wrapping_sub(r).min(CAP_MESURES_SORTIE);
        if dispo == 0 {
            return None;
        }
        let mut total = MesureSortie::default();
        for i in 0..dispo {
            let slot = (r.wrapping_add(i)) & MASQUE_MESURES_SORTIE;
            let m = unsafe { *self.donnees[slot].get() };
            total.somme_g += m.somme_g;
            total.somme_d += m.somme_d;
            total.max_g = total.max_g.max(m.max_g);
            total.max_d = total.max_d.max(m.max_d);
            total.trames = total.trames.saturating_add(m.trames);
        }
        self.lecture.store(r.wrapping_add(dispo), Ordering::Release);
        if total.trames > 0 {
            Some(total)
        } else {
            None
        }
    }

    fn vider(&self) {
        let w = self.ecriture.load(Ordering::Acquire);
        self.lecture.store(w, Ordering::Release);
    }
}

/* ——— Commandes séparées : Temps réel (O(1)) vs Décodeur (I/O) ——— */

enum CommandeRt {
    DemarrerPiste { fs: u32, trame_depart: u64, lire: bool },
    SauterA { trame_depart: u64 },
    Lire,
    Pause,
    Stop,
    StopEtEffacer,
    Volume(f32),
    Balance(f32),
    Muet(bool),
    Eq(ReglageEq),
    Effets(ReglageEffets),
    VitesseLecture(f32),
    VitesseManuelle(Option<f32>),
}

enum CommandeDecode {
    Charger {
        chemin: PathBuf,
        lire: bool,
    },
    ChargerOctets {
        nom: String,
        octets: Vec<u8>,
        indice_ext: String,
        lire: bool,
    },
    LireSiFerme,
    AllerA(f64),
    ReculerVers(f64),
    StopRaz,
    StopEtEffacer,
    Quitter,
}

enum TacheOnde {
    Fichier {
        chemin: PathBuf,
        generation: u64,
    },
    Octets {
        octets: Vec<u8>,
        indice_ext: String,
        generation: u64,
    },
    Quitter,
}

/* ——— État interne du Callback Temps Réel (zéro allocation, zéro I/O) ——— */

struct MoteurRt {
    rx_rt: Receiver<CommandeRt>,
    tx_decode: Sender<CommandeDecode>,
    reveil_decode: Arc<(Mutex<bool>, Condvar)>,
    decode_endormi: Arc<AtomicBool>,
    anneau: Arc<AnneauPcm>,
    anneau_analyse: Arc<AnneauAnalyse>,
    anneau_sortie: Arc<AnneauMesureSortie>,
    reveil_analyse: Arc<(Mutex<bool>, Condvar)>,
    analyse_active: Arc<AtomicBool>,
    analyse_endormie: Arc<AtomicBool>,
    etat_partage: Arc<Mutex<InstantaneMoteur>>,
    reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>,

    // Atomiques lock-free lus par l'UI sans jamais verrouiller le fil audio
    position_sec_bits: Arc<AtomicU64>,
    vitesse_bits: Arc<AtomicU32>,
    reduction_gain_db_bits: Arc<AtomicU32>,
    fs_atomique: Arc<AtomicU32>,
    en_lecture_atomique: Arc<AtomicBool>,
    callback_max_us: Arc<AtomicU64>,
    xruns_internes: Arc<AtomicU64>,

    fs: u32,
    dsp: ChaineDsp,
    etat_local: EtatLecture,
    tete_trame: f64,
    vitesse_lecture: f32,
    vitesse_manuelle: Option<f32>,
    vitesse_courante: f32,
    enveloppe: f32,
    en_fondu_sortie: Option<EtatLecture>,
    recul_demande_trame: u64,
}

impl MoteurRt {
    fn notifier_decode(&self) {
        if self.decode_endormi.load(Ordering::Acquire) {
            if let Ok(mut reveille) = self.reveil_decode.0.try_lock() {
                *reveille = true;
                self.reveil_decode.1.notify_one();
            }
        }
    }

    fn notifier_analyse(&self) {
        if self.analyse_endormie.load(Ordering::Acquire) {
            if let Ok(mut reveille) = self.reveil_analyse.0.try_lock() {
                *reveille = true;
                self.reveil_analyse.1.notify_one();
            }
        }
    }

    fn notifier_ui(&self) {
        if let Some(ref r) = self.reveil_ui {
            r();
        }
    }

    /// Exécuté dans le callback matériel PipeWire (ou repli cadencé).
    /// Doit rester ultra-rapide (< 200 µs), sans allocation, sans I/O et sans blocage.
    fn generer_bloc(&mut self, sortie: &mut [f32]) {
        let debut_cb = Instant::now();

        // 1. Drainer TOUTES les commandes temps réel en attente (jamais de `continue` affamant l'audio)
        while let Ok(cmd) = self.rx_rt.try_recv() {
            match cmd {
                CommandeRt::DemarrerPiste {
                    fs,
                    trame_depart,
                    lire,
                } => {
                    self.fs = fs.max(8_000);
                    self.fs_atomique.store(self.fs, Ordering::Relaxed);
                    self.dsp.changer_frequence(self.fs);
                    self.dsp.raz();
                    self.tete_trame = trame_depart as f64;
                    self.vitesse_manuelle = None;
                    self.en_fondu_sortie = None;
                    self.enveloppe = 0.0; // Micro-fondu d'amplitude 8 ms, vitesse fixe 1.0 (zéro pitch warp)
                    self.recul_demande_trame = u64::MAX;
                    if lire {
                        self.etat_local = EtatLecture::EnLecture;
                        self.vitesse_courante = self.vitesse_lecture;
                    } else {
                        self.etat_local = EtatLecture::EnPause;
                        self.vitesse_courante = 0.0;
                    }
                    self.en_lecture_atomique
                        .store(self.etat_local == EtatLecture::EnLecture, Ordering::Release);
                    self.position_sec_bits.store(
                        (self.tete_trame / self.fs as f64).to_bits(),
                        Ordering::Relaxed,
                    );
                    self.vitesse_bits
                        .store(self.vitesse_courante.to_bits(), Ordering::Relaxed);
                }
                CommandeRt::SauterA { trame_depart } => {
                    self.dsp.raz();
                    self.tete_trame = trame_depart as f64;
                    self.enveloppe = 0.0; // Micro-fondu anti-clic à l'atterrissage
                    self.recul_demande_trame = u64::MAX;
                    self.position_sec_bits.store(
                        (self.tete_trame / self.fs.max(8_000) as f64).to_bits(),
                        Ordering::Relaxed,
                    );
                }
                CommandeRt::Lire => {
                    self.en_fondu_sortie = None;
                    self.etat_local = EtatLecture::EnLecture;
                    if self.vitesse_manuelle.is_none() {
                        self.vitesse_courante = self.vitesse_lecture;
                    }
                    self.en_lecture_atomique.store(true, Ordering::Release);
                    if let Ok(mut e) = self.etat_partage.try_lock() {
                        e.etat = EtatLecture::EnLecture;
                    }
                    if self.analyse_active.load(Ordering::Relaxed) {
                        self.notifier_analyse();
                    }
                    self.notifier_ui();
                }
                CommandeRt::Pause => {
                    if self.etat_local == EtatLecture::EnLecture {
                        // Fondu d'amplitude pur (8 ms) sans tordre la hauteur du son
                        self.en_fondu_sortie = Some(EtatLecture::EnPause);
                    }
                }
                CommandeRt::Stop => {
                    if self.etat_local == EtatLecture::EnLecture {
                        self.en_fondu_sortie = Some(EtatLecture::Arrete);
                    } else {
                        self.etat_local = EtatLecture::Arrete;
                        self.vitesse_courante = 0.0;
                        self.enveloppe = 0.0;
                        self.tete_trame = 0.0;
                        self.en_lecture_atomique.store(false, Ordering::Release);
                        self.position_sec_bits.store(0.0_f64.to_bits(), Ordering::Relaxed);
                        self.vitesse_bits.store(0.0_f32.to_bits(), Ordering::Relaxed);
                        self.reduction_gain_db_bits
                            .store(0.0_f32.to_bits(), Ordering::Relaxed);
                        let _ = self.tx_decode.send(CommandeDecode::StopRaz);
                        self.notifier_decode();
                        if let Ok(mut e) = self.etat_partage.try_lock() {
                            e.etat = EtatLecture::Arrete;
                            e.position_sec = 0.0;
                            e.vitesse_effective = 0.0;
                        }
                        self.notifier_ui();
                    }
                }
                CommandeRt::StopEtEffacer => {
                    self.etat_local = EtatLecture::Arrete;
                    self.vitesse_manuelle = None;
                    self.vitesse_courante = 0.0;
                    self.enveloppe = 0.0;
                    self.en_fondu_sortie = None;
                    self.tete_trame = 0.0;
                    self.dsp.raz();
                    self.en_lecture_atomique.store(false, Ordering::Release);
                    self.position_sec_bits.store(0.0_f64.to_bits(), Ordering::Relaxed);
                    self.vitesse_bits.store(0.0_f32.to_bits(), Ordering::Relaxed);
                    self.reduction_gain_db_bits
                        .store(0.0_f32.to_bits(), Ordering::Relaxed);
                }
                CommandeRt::Volume(v) => {
                    let v = v.clamp(0.0, 1.5);
                    self.dsp.regler_volume(v);
                    if let Ok(mut e) = self.etat_partage.try_lock() {
                        e.volume = v;
                    }
                }
                CommandeRt::Balance(b) => {
                    let b = b.clamp(-1.0, 1.0);
                    self.dsp.regler_balance(b);
                    if let Ok(mut e) = self.etat_partage.try_lock() {
                        e.balance = b;
                    }
                }
                CommandeRt::Muet(m) => {
                    self.dsp.regler_muet(m);
                    if let Ok(mut e) = self.etat_partage.try_lock() {
                        e.muet = m;
                    }
                }
                CommandeRt::Eq(mut eq) => {
                    eq.borner();
                    self.dsp.appliquer_eq(eq.clone());
                    if let Ok(mut e) = self.etat_partage.try_lock() {
                        e.eq = eq;
                    }
                }
                CommandeRt::Effets(mut effets) => {
                    effets.borner();
                    self.dsp.appliquer_effets(effets.clone());
                    if !effets.compresseur.actif {
                        self.reduction_gain_db_bits
                            .store(0.0_f32.to_bits(), Ordering::Relaxed);
                    }
                    if let Ok(mut e) = self.etat_partage.try_lock() {
                        e.effets = effets;
                    }
                }
                CommandeRt::VitesseLecture(v) => {
                    let v = v.clamp(0.25, 2.0);
                    self.vitesse_lecture = v;
                    if let Ok(mut e) = self.etat_partage.try_lock() {
                        e.vitesse_lecture = v;
                    }
                }
                CommandeRt::VitesseManuelle(v) => {
                    self.vitesse_manuelle = v.map(|x| x.clamp(-4.0, 4.0));
                }
            }
        }

        let actif = self.etat_local == EtatLecture::EnLecture
            || self.en_fondu_sortie.is_some()
            || self.vitesse_manuelle.is_some();

        if !actif {
            sortie.fill(0.0);
            self.reduction_gain_db_bits
                .store(0.0_f32.to_bits(), Ordering::Relaxed);
            self.enregistrer_duree_cb(debut_cb);
            return;
        }

        // 2. Protocole non-bloquant : si le décodeur effectue une bascule (20 µs), on rend du silence doux
        self.anneau.rt_actif.store(true, Ordering::SeqCst);
        if self.anneau.en_bascule.load(Ordering::Acquire) {
            self.anneau.rt_actif.store(false, Ordering::Release);
            sortie.fill(0.0);
            self.enveloppe = 0.0;
            self.enregistrer_duree_cb(debut_cb);
            return;
        }

        let debut = self.anneau.debut_trame.load(Ordering::Acquire);
        let ecrit = self.anneau.ecrit_trame.load(Ordering::Acquire);
        let fin_fichier = self.anneau.fin_fichier.load(Ordering::Acquire);
        let nb_trames_bloc = sortie.len() / 2;

        // 3. Synthèse audio (bit-perfect en 1×, Hermite 4 points en varispeed/disque)
        let fs_f = self.fs.max(8_000) as f32;
        // Enveloppe anti-clic 8 ms (toujours douce, aucune coupe nette)
        let pas_env = 1.0 / (0.008 * fs_f);
        let alpha_vitesse = 1.0 - (-1.0 / (0.018 * fs_f)).exp();

        let en_lecture_nominale = self.vitesse_manuelle.is_none()
            && self.en_fondu_sortie.is_none()
            && self.etat_local == EtatLecture::EnLecture
            && (self.vitesse_lecture - 1.0).abs() < 1e-4
            && (self.vitesse_courante - 1.0).abs() < 1e-4;

        let mut fin_de_piste = false;

        if en_lecture_nominale {
            // Aligner proprement sur l'échantillon entier exact → 100 % BIT-PERFECT
            self.vitesse_courante = 1.0;
            let mut idx = self.tete_trame.round().max(debut as f64) as u64;

            for trame_i in 0..nb_trames_bloc {
                if idx < ecrit {
                    let (g, d) = self.anneau.lire_entier(idx);
                    if self.enveloppe < 1.0 {
                        self.enveloppe = (self.enveloppe + pas_env).min(1.0);
                        sortie[trame_i * 2] = g * self.enveloppe;
                        sortie[trame_i * 2 + 1] = d * self.enveloppe;
                    } else {
                        sortie[trame_i * 2] = g;
                        sortie[trame_i * 2 + 1] = d;
                    }
                    idx += 1;
                } else if fin_fichier {
                    sortie[trame_i * 2] = 0.0;
                    sortie[trame_i * 2 + 1] = 0.0;
                    fin_de_piste = true;
                } else {
                    // Cas rare d'attente disque : atténuation douce plutôt qu'un clic sec
                    self.xruns_internes.fetch_add(1, Ordering::Relaxed);
                    self.enveloppe = (self.enveloppe - pas_env * 2.0).max(0.0);
                    sortie[trame_i * 2] = 0.0;
                    sortie[trame_i * 2 + 1] = 0.0;
                }
            }
            self.tete_trame = idx as f64;
        } else {
            // Mode fondu de sortie (Pause/Stop à vitesse 1.0 fixe) ou manipulation du disque (varispeed Hermite)
            let vitesse_cible = if self.en_fondu_sortie.is_some() {
                // Pause / Stop : garde la vitesse nominale 1.0 et baisse uniquement l'amplitude !
                if self.vitesse_courante.abs() > 0.1 {
                    self.vitesse_courante
                } else {
                    1.0
                }
            } else if let Some(vm) = self.vitesse_manuelle {
                vm
            } else {
                self.vitesse_lecture
            };

            for trame_i in 0..nb_trames_bloc {
                if self.en_fondu_sortie.is_none() {
                    self.vitesse_courante += (vitesse_cible - self.vitesse_courante) * alpha_vitesse;
                    if (self.vitesse_courante - vitesse_cible).abs() < 0.0005 {
                        self.vitesse_courante = vitesse_cible;
                    }
                }

                let cible_env = if self.en_fondu_sortie.is_some() {
                    0.0
                } else if self.vitesse_manuelle.is_some() {
                    let va = self.vitesse_courante.abs();
                    if va < 0.03 {
                        0.0
                    } else if va < 0.20 {
                        let t = (va - 0.03) / 0.17;
                        t * t * (3.0 - 2.0 * t)
                    } else {
                        1.0
                    }
                } else {
                    1.0
                };

                if cible_env > self.enveloppe {
                    self.enveloppe = (self.enveloppe + pas_env).min(cible_env);
                } else {
                    self.enveloppe = (self.enveloppe - pas_env).max(cible_env);
                }

                if ecrit > debut + 1 {
                    let (g, d) = self.anneau.lire_hermite(self.tete_trame, debut, ecrit);
                    sortie[trame_i * 2] = g * self.enveloppe;
                    sortie[trame_i * 2 + 1] = d * self.enveloppe;
                } else {
                    sortie[trame_i * 2] = 0.0;
                    sortie[trame_i * 2 + 1] = 0.0;
                }

                self.tete_trame += self.vitesse_courante as f64;
                if self.tete_trame < 0.0 {
                    self.tete_trame = 0.0;
                }
                if fin_fichier
                    && self.tete_trame >= ecrit.saturating_sub(1) as f64
                    && self.vitesse_manuelle.is_none()
                    && self.en_fondu_sortie.is_none()
                {
                    for rest in (trame_i + 1)..nb_trames_bloc {
                        sortie[rest * 2] = 0.0;
                        sortie[rest * 2 + 1] = 0.0;
                    }
                    fin_de_piste = true;
                    break;
                }
            }
        }

        let tete_u64 = self.tete_trame.max(0.0) as u64;
        self.anneau.tete_lue.store(tete_u64, Ordering::Release);
        self.anneau.rt_actif.store(false, Ordering::Release);

        // 4. Réveiller le fil Décodeur si l'avance passe sous 2,0 secondes (ou si recul près du début)
        let avance = ecrit.saturating_sub(tete_u64);
        if !fin_fichier && avance < (self.fs as u64 * 2) {
            self.notifier_decode();
        }
        if self.vitesse_courante < -0.02
            && debut > 0
            && tete_u64 < debut.saturating_add(self.fs as u64 / 4)
            && self.recul_demande_trame != debut
        {
            self.recul_demande_trame = debut;
            let cible_sec = (self.tete_trame / self.fs as f64 - 4.0).max(0.0);
            let _ = self.tx_decode.send(CommandeDecode::ReculerVers(cible_sec));
            self.notifier_decode();
        }

        // 5. Chaîne FX haute précision (EQ, compresseur, spatialisation), pré-volume
        self.dsp.traiter_fx(sortie);
        self.reduction_gain_db_bits
            .store(self.dsp.reduction_gain_db().to_bits(), Ordering::Relaxed);

        // 6. Alimenter l'anneau SPSC du fil Analyse en pré-volume (indépendant du volume d'écoute)
        let analyse_active = self.analyse_active.load(Ordering::Relaxed);
        if analyse_active {
            self.anneau_analyse.pousser_non_bloquant(sortie);
        }

        // 7. Appliquer le réglage d'écoute utilisateur (volume, balance, muet) et le limiteur doux
        self.dsp.appliquer_sortie(sortie);

        // 8. Mesurer les niveaux réels post-volume pour le vumètre de saturation de sortie
        if analyse_active {
            self.anneau_sortie.pousser_bloc_stereo(sortie);
            self.notifier_analyse();
        }

        // 7. Publier position et vitesse en atomiques lock-free (jamais de Mutex ici !)
        let pos_sec = (self.tete_trame / self.fs.max(8_000) as f64).max(0.0);
        self.position_sec_bits
            .store(pos_sec.to_bits(), Ordering::Relaxed);
        self.vitesse_bits
            .store(self.vitesse_courante.to_bits(), Ordering::Relaxed);

        // 8. Finaliser un fondu de sortie Pause / Stop
        if let Some(cible_etat) = self.en_fondu_sortie {
            if self.enveloppe <= 0.002 {
                self.en_fondu_sortie = None;
                self.etat_local = cible_etat;
                self.vitesse_courante = 0.0;
                self.enveloppe = 0.0;
                self.en_lecture_atomique.store(false, Ordering::Release);
                self.vitesse_bits.store(0.0_f32.to_bits(), Ordering::Relaxed);
                self.reduction_gain_db_bits
                    .store(0.0_f32.to_bits(), Ordering::Relaxed);
                if cible_etat == EtatLecture::Arrete {
                    self.tete_trame = 0.0;
                    self.position_sec_bits.store(0.0_f64.to_bits(), Ordering::Relaxed);
                    let _ = self.tx_decode.send(CommandeDecode::StopRaz);
                    self.notifier_decode();
                }
                if let Ok(mut e) = self.etat_partage.try_lock() {
                    e.etat = cible_etat;
                    if cible_etat == EtatLecture::Arrete {
                        e.position_sec = 0.0;
                    }
                    e.vitesse_effective = 0.0;
                }
                self.notifier_ui();
            }
        }

        if fin_de_piste {
            self.etat_local = EtatLecture::Arrete;
            self.vitesse_courante = 0.0;
            self.enveloppe = 0.0;
            self.en_lecture_atomique.store(false, Ordering::Release);
            self.vitesse_bits.store(0.0_f32.to_bits(), Ordering::Relaxed);
            self.reduction_gain_db_bits
                .store(0.0_f32.to_bits(), Ordering::Relaxed);
            if let Ok(mut e) = self.etat_partage.try_lock() {
                e.etat = EtatLecture::Arrete;
                e.vitesse_effective = 0.0;
                e.pistes_terminees = e.pistes_terminees.wrapping_add(1);
            }
            self.notifier_ui();
        }

        self.enregistrer_duree_cb(debut_cb);
    }

    #[inline]
    fn enregistrer_duree_cb(&self, debut: Instant) {
        let us = debut.elapsed().as_micros() as u64;
        self.callback_max_us.fetch_max(us, Ordering::Relaxed);
    }
}

/* ——— Contrôleur public `MoteurAudio` ——— */

/// Contrôleur du moteur audio, sûr entre fils.
pub struct MoteurAudio {
    tx_rt: Sender<CommandeRt>,
    tx_decode: Sender<CommandeDecode>,
    tx_onde: Sender<TacheOnde>,
    reveil_decode: Arc<(Mutex<bool>, Condvar)>,
    reveil_analyse: Arc<(Mutex<bool>, Condvar)>,
    analyse_active: Arc<AtomicBool>,
    analyse_endormie: Arc<AtomicBool>,
    etat: Arc<Mutex<InstantaneMoteur>>,
    analyse: Arc<Mutex<TrameAnalyse>>,
    forme_onde: Arc<Mutex<FormeOndePiste>>,
    generation_onde: Arc<AtomicU64>,
    version_onde_prete: Arc<AtomicU64>,
    generation_tonalite: Arc<AtomicU64>,
    silencieux: Arc<AtomicBool>,
    position_sec_bits: Arc<AtomicU64>,
    vitesse_bits: Arc<AtomicU32>,
    reduction_gain_db_bits: Arc<AtomicU32>,
    en_lecture_atomique: Arc<AtomicBool>,
    callback_max_us: Arc<AtomicU64>,
    underflows_flux: Arc<AtomicU64>,
    xruns_internes: Arc<AtomicU64>,
}

impl MoteurAudio {
    pub fn demarrer(
        silencieux: bool,
        reveil: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Self {
        let (tx_rt, rx_rt) = mpsc::channel();
        let (tx_decode, rx_decode) = mpsc::channel();
        let (tx_onde, rx_onde) = mpsc::channel();

        let reveil_decode = Arc::new((Mutex::new(false), Condvar::new()));
        let reveil_analyse = Arc::new((Mutex::new(false), Condvar::new()));
        let analyse_active = Arc::new(AtomicBool::new(true));
        let analyse_endormie = Arc::new(AtomicBool::new(false));
        let decode_endormi = Arc::new(AtomicBool::new(false));
        let etat = Arc::new(Mutex::new(InstantaneMoteur::default()));
        let analyse = Arc::new(Mutex::new(TrameAnalyse::default()));
        let forme_onde = Arc::new(Mutex::new(FormeOndePiste::default()));
        let generation_onde = Arc::new(AtomicU64::new(0));
        let version_onde_prete = Arc::new(AtomicU64::new(0));
        let generation_tonalite = Arc::new(AtomicU64::new(0));
        let flag_silencieux = Arc::new(AtomicBool::new(silencieux));

        let anneau = Arc::new(AnneauPcm::nouveau());
        let anneau_analyse = Arc::new(AnneauAnalyse::nouveau());
        let anneau_sortie = Arc::new(AnneauMesureSortie::nouveau());
        let position_sec_bits = Arc::new(AtomicU64::new(0.0_f64.to_bits()));
        let vitesse_bits = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let reduction_gain_db_bits = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let fs_atomique = Arc::new(AtomicU32::new(48_000));
        let en_lecture_atomique = Arc::new(AtomicBool::new(false));
        let callback_max_us = Arc::new(AtomicU64::new(0));
        let underflows_flux = Arc::new(AtomicU64::new(0));
        let xruns_internes = Arc::new(AtomicU64::new(0));
        let arret_global = Arc::new(AtomicBool::new(false));

        let moteur_rt = Arc::new(Mutex::new(MoteurRt {
            rx_rt,
            tx_decode: tx_decode.clone(),
            reveil_decode: Arc::clone(&reveil_decode),
            decode_endormi: Arc::clone(&decode_endormi),
            anneau: Arc::clone(&anneau),
            anneau_analyse: Arc::clone(&anneau_analyse),
            anneau_sortie: Arc::clone(&anneau_sortie),
            reveil_analyse: Arc::clone(&reveil_analyse),
            analyse_active: Arc::clone(&analyse_active),
            analyse_endormie: Arc::clone(&analyse_endormie),
            etat_partage: Arc::clone(&etat),
            reveil_ui: reveil.clone(),
            position_sec_bits: Arc::clone(&position_sec_bits),
            vitesse_bits: Arc::clone(&vitesse_bits),
            reduction_gain_db_bits: Arc::clone(&reduction_gain_db_bits),
            fs_atomique: Arc::clone(&fs_atomique),
            en_lecture_atomique: Arc::clone(&en_lecture_atomique),
            callback_max_us: Arc::clone(&callback_max_us),
            xruns_internes: Arc::clone(&xruns_internes),
            fs: 48_000,
            dsp: ChaineDsp::nouvelle(48_000),
            etat_local: EtatLecture::Arrete,
            tete_trame: 0.0,
            vitesse_lecture: 1.0,
            vitesse_manuelle: None,
            vitesse_courante: 0.0,
            enveloppe: 0.0,
            en_fondu_sortie: None,
            recul_demande_trame: u64::MAX,
        }));

        // Fil 1 : Décodeur & gestionnaire de flux sortie
        {
            let tx_rt_d = tx_rt.clone();
            let anneau_d = Arc::clone(&anneau);
            let anneau_an_d = Arc::clone(&anneau_analyse);
            let anneau_so_d = Arc::clone(&anneau_sortie);
            let rev_dec = Arc::clone(&reveil_decode);
            let etat_d = Arc::clone(&etat);
            let sil_d = Arc::clone(&flag_silencieux);
            let rt_d = Arc::clone(&moteur_rt);
            let rev_ui_d = reveil.clone();
            let uf_d = Arc::clone(&underflows_flux);
            let arret_d = Arc::clone(&arret_global);
            let rev_an_d = Arc::clone(&reveil_analyse);
            let dec_end_d = Arc::clone(&decode_endormi);

            let _ = thread::Builder::new()
                .name("binamp-decode".into())
                .spawn(move || {
                    boucle_decodeur(
                        rx_decode,
                        tx_rt_d,
                        rev_dec,
                        dec_end_d,
                        anneau_d,
                        anneau_an_d,
                        anneau_so_d,
                        etat_d,
                        sil_d,
                        rt_d,
                        rev_ui_d,
                        uf_d,
                        arret_d,
                        rev_an_d,
                    );
                });
        }

        // Fil 3 : Analyse spectrale 60 Hz max (totalement isolé du callback RT)
        {
            let anneau_an = Arc::clone(&anneau_analyse);
            let anneau_so = Arc::clone(&anneau_sortie);
            let rev_an = Arc::clone(&reveil_analyse);
            let analyse_p = Arc::clone(&analyse);
            let fs_an = Arc::clone(&fs_atomique);
            let lect_an = Arc::clone(&en_lecture_atomique);
            let arret_an = Arc::clone(&arret_global);
            let active_an = Arc::clone(&analyse_active);
            let endormie_an = Arc::clone(&analyse_endormie);
            let gen_ton_an = Arc::clone(&generation_tonalite);

            let _ = thread::Builder::new()
                .name("binamp-analyse".into())
                .spawn(move || {
                    boucle_analyse(
                        anneau_an,
                        anneau_so,
                        rev_an,
                        analyse_p,
                        fs_an,
                        lect_an,
                        arret_an,
                        active_an,
                        endormie_an,
                        gen_ton_an,
                    );
                });
        }

        // Fil 4 : Worker unique Forme d'onde (zéro tempête de threads au zapping)
        {
            let fo_w = Arc::clone(&forme_onde);
            let gen_w = Arc::clone(&generation_onde);
            let ver_w = Arc::clone(&version_onde_prete);
            let rev_ui_w = reveil;

            let _ = thread::Builder::new()
                .name("binamp-onde".into())
                .spawn(move || {
                    boucle_worker_onde(rx_onde, fo_w, gen_w, ver_w, rev_ui_w);
                });
        }

        Self {
            tx_rt,
            tx_decode,
            tx_onde,
            reveil_decode,
            reveil_analyse,
            analyse_active,
            analyse_endormie,
            etat,
            analyse,
            forme_onde,
            generation_onde,
            version_onde_prete,
            generation_tonalite,
            silencieux: flag_silencieux,
            position_sec_bits,
            vitesse_bits,
            reduction_gain_db_bits,
            en_lecture_atomique,
            callback_max_us,
            underflows_flux,
            xruns_internes,
        }
    }

    fn signaler_decode(&self) {
        if let Ok(mut f) = self.reveil_decode.0.lock() {
            *f = true;
            self.reveil_decode.1.notify_one();
        }
    }

    fn signaler_analyse(&self) {
        if let Ok(mut f) = self.reveil_analyse.0.lock() {
            *f = true;
            self.reveil_analyse.1.notify_one();
        }
    }

    pub fn charger(&self, chemin: &Path, lire: bool) {
        let chemin_buf = chemin.to_path_buf();
        let _ = self.tx_decode.send(CommandeDecode::Charger {
            chemin: chemin_buf.clone(),
            lire,
        });
        self.signaler_decode();

        let gen = self.generation_onde.fetch_add(1, Ordering::SeqCst) + 1;
        self.generation_tonalite.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut fo) = self.forme_onde.lock() {
            *fo = FormeOndePiste::default();
        }
        self.version_onde_prete.store(0, Ordering::Release);
        // Éviter un second démultiplexage intégral sur un gros fichier vidéo (> 100 Mio)
        let ignorer_onde = est_conteneur_video(&chemin_buf)
            && std::fs::metadata(&chemin_buf)
                .map(|m| m.len() > 100 * 1024 * 1024)
                .unwrap_or(false);
        if !ignorer_onde {
            let _ = self.tx_onde.send(TacheOnde::Fichier {
                chemin: chemin_buf,
                generation: gen,
            });
        }
    }

    /// Charge une piste audio entièrement en mémoire (aucune écriture sur disque).
    /// Calcule la forme d'onde en tâche de fond sur une copie effacée dès la fin du calcul.
    pub fn charger_octets(&self, nom: String, octets: Vec<u8>, indice_ext: &str, lire: bool) {
        let mut copie_onde = octets.clone();
        let ext_onde = indice_ext.to_string();

        if let Err(mpsc::SendError(CommandeDecode::ChargerOctets { mut octets, .. })) =
            self.tx_decode.send(CommandeDecode::ChargerOctets {
                nom,
                octets,
                indice_ext: indice_ext.to_string(),
                lire,
            })
        {
            effacer_octets(&mut octets);
            effacer_octets(&mut copie_onde);
            return;
        }
        self.signaler_decode();

        let gen = self.generation_onde.fetch_add(1, Ordering::SeqCst) + 1;
        self.generation_tonalite.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut fo) = self.forme_onde.lock() {
            *fo = FormeOndePiste::default();
        }
        self.version_onde_prete.store(0, Ordering::Release);
        if let Err(mpsc::SendError(TacheOnde::Octets { mut octets, .. })) =
            self.tx_onde.send(TacheOnde::Octets {
                octets: copie_onde,
                indice_ext: ext_onde,
                generation: gen,
            })
        {
            effacer_octets(&mut octets);
        }
    }

    pub fn lire(&self) {
        let _ = self.tx_decode.send(CommandeDecode::LireSiFerme);
        self.signaler_decode();
        let _ = self.tx_rt.send(CommandeRt::Lire);
        self.signaler_analyse();
    }

    pub fn pause(&self) {
        let _ = self.tx_rt.send(CommandeRt::Pause);
    }

    pub fn basculer_lecture(&self) {
        if self.en_lecture_atomique.load(Ordering::Acquire) {
            self.pause();
        } else {
            self.lire();
        }
    }

    pub fn stop(&self) {
        let _ = self.tx_rt.send(CommandeRt::Stop);
    }

    /// Stoppe immédiatement la lecture, libère le décodeur, efface les tampons en mémoire
    /// et remet la forme d'onde à vide.
    pub fn stop_et_effacer(&self) {
        self.generation_onde.fetch_add(1, Ordering::SeqCst);
        self.version_onde_prete.store(0, Ordering::Release);
        if let Ok(mut fo) = self.forme_onde.lock() {
            *fo = FormeOndePiste::default();
        }
        let _ = self.tx_rt.send(CommandeRt::StopEtEffacer);
        let _ = self.tx_decode.send(CommandeDecode::StopEtEffacer);
        self.signaler_decode();
    }

    pub fn aller_a(&self, secondes: f64) {
        let _ = self.tx_decode.send(CommandeDecode::AllerA(secondes));
        self.signaler_decode();
    }

    pub fn regler_volume(&self, volume: f32) {
        let v = volume.clamp(0.0, 1.5);
        // Mettre à jour l'instantané immédiatement pour que les contrôles réagissent même à l'arrêt.
        if let Ok(mut e) = self.etat.lock() {
            e.volume = v;
        }
        let _ = self.tx_rt.send(CommandeRt::Volume(v));
    }

    pub fn regler_balance(&self, balance: f32) {
        let b = balance.clamp(-1.0, 1.0);
        if let Ok(mut e) = self.etat.lock() {
            e.balance = b;
        }
        let _ = self.tx_rt.send(CommandeRt::Balance(b));
    }

    pub fn regler_muet(&self, muet: bool) {
        if let Ok(mut e) = self.etat.lock() {
            e.muet = muet;
        }
        let _ = self.tx_rt.send(CommandeRt::Muet(muet));
    }

    pub fn regler_eq(&self, eq: ReglageEq) {
        let _ = self.tx_rt.send(CommandeRt::Eq(eq));
    }

    pub fn regler_effets(&self, effets: ReglageEffets) {
        let _ = self.tx_rt.send(CommandeRt::Effets(effets));
    }

    /// Règle la vitesse de lecture (`0.25..=2.0`, `1.0` = lecture bit-perfect nominale).
    pub fn regler_vitesse_lecture(&self, vitesse: f32) {
        let v = vitesse.clamp(0.25, 2.0);
        if let Ok(mut e) = self.etat.lock() {
            e.vitesse_lecture = v;
        }
        let _ = self.tx_rt.send(CommandeRt::VitesseLecture(v));
    }

    /// Pilote temporairement la vitesse et le sens de lecture depuis le disque interactif.
    /// `None` relâche le plateau et revient doucement à la vitesse de lecture réglée.
    pub fn regler_vitesse_manuelle(&self, vitesse: Option<f32>) {
        let _ = self.tx_rt.send(CommandeRt::VitesseManuelle(vitesse));
    }

    /// Position courante en secondes (lecture atomique lock-free).
    pub fn position_sec(&self) -> f64 {
        f64::from_bits(self.position_sec_bits.load(Ordering::Relaxed))
    }

    /// Vitesse effective courante (lecture atomique lock-free).
    pub fn vitesse_effective(&self) -> f32 {
        f32::from_bits(self.vitesse_bits.load(Ordering::Relaxed))
    }

    /// Réduction de gain courante du compresseur en dB (lecture atomique lock-free, `<= 0.0`).
    pub fn reduction_gain_db(&self) -> f32 {
        f32::from_bits(self.reduction_gain_db_bits.load(Ordering::Relaxed))
    }

    /// Nombre total d'underflows (PipeWire + anneau interne).
    pub fn underflows(&self) -> u64 {
        self.underflows_flux.load(Ordering::Relaxed)
            + self.xruns_internes.load(Ordering::Relaxed)
    }

    /// Pire durée observée du callback temps réel, en microsecondes.
    pub fn callback_max_us(&self) -> u64 {
        self.callback_max_us.load(Ordering::Relaxed)
    }

    /// Version de la forme d'onde prête (permet à l'UI d'éviter tout clone redondant).
    pub fn version_forme_onde(&self) -> u64 {
        self.version_onde_prete.load(Ordering::Acquire)
    }

    pub fn etat(&self) -> InstantaneMoteur {
        let mut e = self.etat.lock().map(|e| e.clone()).unwrap_or_default();
        e.position_sec = self.position_sec();
        e.vitesse_effective = self.vitesse_effective();
        e.reduction_gain_db = self.reduction_gain_db();
        e.underflows = self.underflows();
        e.callback_max_us = self.callback_max_us();
        e
    }

    pub fn analyse(&self) -> TrameAnalyse {
        self.analyse.lock().map(|a| a.clone()).unwrap_or_default()
    }

    pub fn forme_onde(&self) -> FormeOndePiste {
        self.forme_onde.lock().map(|f| f.clone()).unwrap_or_default()
    }

    /// Réinitialise l'accumulateur de tonalité du morceau (ex. bouton RAZ du rack Tonalité).
    pub fn raz_tonalite(&self) {
        self.generation_tonalite.fetch_add(1, Ordering::SeqCst);
    }

    /// Active ou met en sommeil profond le fil d'analyse spectrale (0 % CPU FFT quand masqué).
    pub fn definir_analyse_active(&self, active: bool) {
        self.analyse_active.store(active, Ordering::SeqCst);
        if active && self.analyse_endormie.load(Ordering::Acquire) {
            self.signaler_analyse();
        }
    }

    /// Indique si le moteur est en lecture (lecture atomique lock-free).
    pub fn est_en_lecture(&self) -> bool {
        self.en_lecture_atomique.load(Ordering::Acquire)
    }

    pub fn est_silencieux(&self) -> bool {
        self.silencieux.load(Ordering::Relaxed)
    }
}

impl Drop for MoteurAudio {
    fn drop(&mut self) {
        let _ = self.tx_onde.send(TacheOnde::Quitter);
        let _ = self.tx_decode.send(CommandeDecode::Quitter);
        self.signaler_decode();
        self.signaler_analyse();
    }
}

/* ——— Fil 1 : Décodeur & alimentation d'avance de l'anneau PCM ——— */

#[allow(clippy::too_many_arguments)]
fn boucle_decodeur(
    rx: Receiver<CommandeDecode>,
    tx_rt: Sender<CommandeRt>,
    reveil: Arc<(Mutex<bool>, Condvar)>,
    decode_endormi: Arc<AtomicBool>,
    anneau: Arc<AnneauPcm>,
    anneau_analyse: Arc<AnneauAnalyse>,
    anneau_sortie: Arc<AnneauMesureSortie>,
    etat_partage: Arc<Mutex<InstantaneMoteur>>,
    silencieux: Arc<AtomicBool>,
    moteur_rt: Arc<Mutex<MoteurRt>>,
    reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>,
    underflows_flux: Arc<AtomicU64>,
    arret_global: Arc<AtomicBool>,
    reveil_analyse: Arc<(Mutex<bool>, Condvar)>,
) {
    let mut decodeur: Option<DecodeurAudio> = None;
    let mut flux: Option<Box<dyn FluxSortie>> = None;
    let mut fs_courante: u32 = 48_000;
    let mut chemin_courant: Option<PathBuf> = None;
    let mut paquet_stereo: Vec<f32> = Vec::with_capacity(8192);
    let mut reste_paquet: Vec<f32> = Vec::new();
    let mut offset_reste: usize = 0;

    let notifier_ui = || {
        if let Some(ref r) = reveil_ui {
            r();
        }
    };

    let assurer_flux = |fs: u32,
                        flux_opt: &mut Option<Box<dyn FluxSortie>>,
                        fs_cur: &mut u32| {
        if *fs_cur == fs && flux_opt.is_some() {
            return;
        }
        // Fermer proprement l'ancien flux avant d'en ouvrir un neuf à la nouvelle fréquence
        drop(flux_opt.take());
        let rt_cb = Arc::clone(&moteur_rt);
        let callback = Arc::new(move |buf: &mut [f32]| {
            if let Ok(mut rt) = rt_cb.try_lock() {
                rt.generer_bloc(buf);
            } else {
                buf.fill(0.0);
            }
        });
        let nouveau = ouvrir_flux_temps_reel(
            fs,
            "Binamp",
            silencieux.load(Ordering::Relaxed),
            callback,
        );
        *fs_cur = fs;
        if let Ok(mut e) = etat_partage.lock() {
            e.backend = nouveau.nom().into();
        }
        *flux_opt = Some(nouveau);
    };

    // Pré-décode jusqu'à `trames_cible` dans l'anneau (appelé pendant une bascule avant reprise RT)
    let pre_remplir = |dec: &mut DecodeurAudio,
                       anneau: &AnneauPcm,
                       paquet: &mut Vec<f32>,
                       trames_cible: u64| {
        let mut ajoutees = 0u64;
        while ajoutees < trames_cible {
            match dec.lire_paquet_stereo(paquet) {
                Ok(Some(0)) => continue,
                Ok(Some(_)) => {
                    let n = anneau.pousser_stereo(paquet, 0) as u64;
                    ajoutees += n;
                    if n == 0 {
                        break;
                    }
                }
                Ok(None) => {
                    anneau.fin_fichier.store(true, Ordering::Release);
                    break;
                }
                Err(_) => {
                    anneau.fin_fichier.store(true, Ordering::Release);
                    break;
                }
            }
        }
    };

    loop {
        if let Some(ref f) = flux {
            underflows_flux.store(f.underflows(), Ordering::Relaxed);
        }

        // Traiter toutes les commandes en attente (en fusionnant les AllerA / ReculerVers consécutifs
        // lors d'un glisser rapide sur la barre de transport pour éviter une tempête de seeks).
        let mut quitter = false;
        let mut file_cmds: Vec<CommandeDecode> = Vec::new();
        while let Ok(cmd) = rx.try_recv() {
            match (&cmd, file_cmds.last_mut()) {
                (CommandeDecode::AllerA(s), Some(CommandeDecode::AllerA(prev))) => {
                    *prev = *s;
                }
                (CommandeDecode::ReculerVers(s), Some(CommandeDecode::ReculerVers(prev))) => {
                    *prev = *s;
                }
                _ => file_cmds.push(cmd),
            }
        }
        for cmd in file_cmds {
            match cmd {
                CommandeDecode::Quitter => {
                    quitter = true;
                    break;
                }
                CommandeDecode::Charger { chemin, lire } => {
                    if let Some(ref f) = flux {
                        f.vider();
                    }
                    anneau.debut_bascule();
                    drop(decodeur.take());
                    chemin_courant = None;
                    reste_paquet.clear();
                    offset_reste = 0;
                    anneau.effacer();
                    anneau_analyse.vider();
                    anneau_sortie.vider();

                    match DecodeurAudio::ouvrir(&chemin) {
                        Ok(mut dec) => {
                            let infos = dec.infos().clone();
                            let fs = infos.frequence_hz.max(8_000);
                            anneau.raz_a(0);
                            // Pré-remplir 0,5 s AVANT de relâcher le callback RT → zéro underrun au démarrage
                            pre_remplir(&mut dec, &anneau, &mut paquet_stereo, fs as u64 / 2);
                            decodeur = Some(dec);
                            chemin_courant = Some(chemin.clone());
                            assurer_flux(fs, &mut flux, &mut fs_courante);
                            let _ = tx_rt.send(CommandeRt::DemarrerPiste {
                                fs,
                                trame_depart: 0,
                                lire,
                            });
                            if let Ok(mut e) = etat_partage.lock() {
                                e.etat = if lire {
                                    EtatLecture::EnLecture
                                } else {
                                    EtatLecture::EnPause
                                };
                                e.piste = Some(chemin);
                                e.infos = infos;
                                e.position_sec = 0.0;
                                e.vitesse_effective = if lire { 1.0 } else { 0.0 };
                                e.erreur = None;
                            }
                            anneau.fin_bascule();
                            notifier_ui();
                        }
                        Err(err) => {
                            anneau.fin_bascule();
                            if let Ok(mut e) = etat_partage.lock() {
                                e.etat = EtatLecture::Arrete;
                                e.erreur = Some(err.to_string());
                            }
                            notifier_ui();
                        }
                    }
                }
                CommandeDecode::ChargerOctets {
                    nom,
                    octets,
                    indice_ext,
                    lire,
                } => {
                    if let Some(ref f) = flux {
                        f.vider();
                    }
                    anneau.debut_bascule();
                    drop(decodeur.take());
                    chemin_courant = None;
                    reste_paquet.clear();
                    offset_reste = 0;
                    anneau.effacer();
                    anneau_analyse.vider();
                    anneau_sortie.vider();

                    match DecodeurAudio::ouvrir_octets(octets, &indice_ext) {
                        Ok(mut dec) => {
                            let infos = dec.infos().clone();
                            let fs = infos.frequence_hz.max(8_000);
                            anneau.raz_a(0);
                            pre_remplir(&mut dec, &anneau, &mut paquet_stereo, fs as u64 / 2);
                            decodeur = Some(dec);
                            assurer_flux(fs, &mut flux, &mut fs_courante);
                            let _ = tx_rt.send(CommandeRt::DemarrerPiste {
                                fs,
                                trame_depart: 0,
                                lire,
                            });
                            let piste = if nom.is_empty() {
                                None
                            } else {
                                Some(PathBuf::from(nom))
                            };
                            if let Ok(mut e) = etat_partage.lock() {
                                e.etat = if lire {
                                    EtatLecture::EnLecture
                                } else {
                                    EtatLecture::EnPause
                                };
                                e.piste = piste;
                                e.infos = infos;
                                e.position_sec = 0.0;
                                e.vitesse_effective = if lire { 1.0 } else { 0.0 };
                                e.erreur = None;
                            }
                            anneau.fin_bascule();
                            notifier_ui();
                        }
                        Err(err) => {
                            anneau.fin_bascule();
                            if let Ok(mut e) = etat_partage.lock() {
                                e.etat = EtatLecture::Arrete;
                                e.piste = None;
                                e.infos = InfosFlux::default();
                                e.position_sec = 0.0;
                                e.vitesse_effective = 0.0;
                                e.erreur = Some(err.to_string());
                            }
                            notifier_ui();
                        }
                    }
                }
                CommandeDecode::LireSiFerme => {
                    let termine = anneau.fin_fichier.load(Ordering::Acquire)
                        && anneau.tete_lue.load(Ordering::Acquire)
                            >= anneau.ecrit_trame.load(Ordering::Acquire);
                    if let Some(ref mut dec) = decodeur {
                        if termine {
                            if let Some(ref f) = flux {
                                f.vider();
                            }
                            anneau.debut_bascule();
                            reste_paquet.clear();
                            offset_reste = 0;
                            let _ = dec.aller_a(0.0);
                            anneau.raz_a(0);
                            pre_remplir(dec, &anneau, &mut paquet_stereo, fs_courante as u64 / 2);
                            let _ = tx_rt.send(CommandeRt::SauterA { trame_depart: 0 });
                            if let Ok(mut e) = etat_partage.lock() {
                                e.position_sec = 0.0;
                            }
                            anneau.fin_bascule();
                        }
                    } else if let Some(ref p) = chemin_courant {
                        anneau.debut_bascule();
                        if let Ok(mut dec) = DecodeurAudio::ouvrir(p) {
                            let fs = dec.infos().frequence_hz.max(8_000);
                            anneau.raz_a(0);
                            pre_remplir(&mut dec, &anneau, &mut paquet_stereo, fs as u64 / 2);
                            decodeur = Some(dec);
                            assurer_flux(fs, &mut flux, &mut fs_courante);
                            let _ = tx_rt.send(CommandeRt::SauterA { trame_depart: 0 });
                        }
                        anneau.fin_bascule();
                    }
                }
                CommandeDecode::AllerA(sec) => {
                    let resultat_seek = if let Some(ref mut dec) = decodeur {
                        match dec.aller_a(sec) {
                            Ok(pos) => Some(pos),
                            Err(_) => {
                                // Repli : réouvrir proprement le fichier à la position demandée
                                if let Some(ref p) = chemin_courant {
                                    if let Ok(mut neuf) = DecodeurAudio::ouvrir(p) {
                                        if let Ok(pos) = neuf.aller_a(sec) {
                                            let fs = neuf.infos().frequence_hz.max(8_000);
                                            *dec = neuf;
                                            assurer_flux(fs, &mut flux, &mut fs_courante);
                                            Some(pos)
                                        } else {
                                            None
                                        }
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            }
                        }
                    } else if let Some(ref p) = chemin_courant {
                        if let Ok(mut neuf) = DecodeurAudio::ouvrir(p) {
                            if let Ok(pos) = neuf.aller_a(sec) {
                                let fs = neuf.infos().frequence_hz.max(8_000);
                                decodeur = Some(neuf);
                                assurer_flux(fs, &mut flux, &mut fs_courante);
                                Some(pos)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    if let (Some(pos), Some(ref mut dec)) = (resultat_seek, decodeur.as_mut()) {
                        anneau.debut_bascule();
                        reste_paquet.clear();
                        offset_reste = 0;
                        let trame = (pos * fs_courante as f64).round().max(0.0) as u64;
                        anneau.raz_a(trame);
                        pre_remplir(dec, &anneau, &mut paquet_stereo, fs_courante as u64 / 2);
                        if let Some(ref f) = flux {
                            f.vider();
                        }
                        let _ = tx_rt.send(CommandeRt::SauterA {
                            trame_depart: trame,
                        });
                        if let Ok(mut e) = etat_partage.lock() {
                            e.position_sec = pos;
                            e.erreur = None;
                        }
                        anneau.fin_bascule();
                        notifier_ui();
                    }
                }
                CommandeDecode::ReculerVers(cible_sec) => {
                    if let Some(ref mut dec) = decodeur {
                        let ancienne_tete = anneau.tete_lue.load(Ordering::Acquire);
                        anneau.debut_bascule();
                        reste_paquet.clear();
                        offset_reste = 0;
                        if let Ok(pos) = dec.aller_a(cible_sec) {
                            let trame_dep = (pos * fs_courante as f64).round().max(0.0) as u64;
                            anneau.raz_a(trame_dep);
                            let besoin = ancienne_tete
                                .saturating_sub(trame_dep)
                                .saturating_add(fs_courante as u64 / 2);
                            pre_remplir(dec, &anneau, &mut paquet_stereo, besoin);
                            anneau.tete_lue.store(
                                ancienne_tete.clamp(
                                    trame_dep,
                                    anneau.ecrit_trame.load(Ordering::Relaxed),
                                ),
                                Ordering::Release,
                            );
                        }
                        anneau.fin_bascule();
                    }
                }
                CommandeDecode::StopRaz => {
                    if let Some(ref f) = flux {
                        f.vider();
                    }
                    anneau.debut_bascule();
                    reste_paquet.clear();
                    offset_reste = 0;
                    if let Some(ref mut dec) = decodeur {
                        let _ = dec.aller_a(0.0);
                        anneau.raz_a(0);
                        pre_remplir(dec, &anneau, &mut paquet_stereo, fs_courante as u64 / 2);
                    }
                    anneau.fin_bascule();
                }
                CommandeDecode::StopEtEffacer => {
                    if let Some(ref f) = flux {
                        f.vider();
                    }
                    anneau.debut_bascule();
                    decodeur = None;
                    chemin_courant = None;
                    reste_paquet.clear();
                    offset_reste = 0;
                    paquet_stereo.fill(0.0);
                    anneau.effacer();
                    anneau_analyse.vider();
                    anneau_sortie.vider();
                    anneau.fin_bascule();
                    if let Ok(mut e) = etat_partage.lock() {
                        e.etat = EtatLecture::Arrete;
                        e.piste = None;
                        e.infos = InfosFlux::default();
                        e.position_sec = 0.0;
                        e.vitesse_effective = 0.0;
                        e.erreur = None;
                    }
                    notifier_ui();
                }
            }
        }
        if quitter {
            break;
        }

        // Maintenir ~3 secondes d'avance décodées devant la tête de lecture
        let avance_cible = (fs_courante as u64) * 3;
        let marge_historique = (fs_courante as u64) * 4;
        let mut a_travaille = false;

        if let Some(ref mut dec) = decodeur {
            while !anneau.fin_fichier.load(Ordering::Relaxed) {
                let tete = anneau.tete_lue.load(Ordering::Acquire);
                let ecrit = anneau.ecrit_trame.load(Ordering::Relaxed);
                if ecrit.saturating_sub(tete) >= avance_cible {
                    break;
                }

                // Écouler d'abord un éventuel reliquat du paquet précédent
                if offset_reste < reste_paquet.len() {
                    let ecr = anneau.pousser_stereo(&reste_paquet[offset_reste..], marge_historique);
                    if ecr == 0 {
                        break;
                    }
                    offset_reste += ecr * 2;
                    if offset_reste >= reste_paquet.len() {
                        reste_paquet.clear();
                        offset_reste = 0;
                    }
                    a_travaille = true;
                    continue;
                }

                match dec.lire_paquet_stereo(&mut paquet_stereo) {
                    Ok(Some(0)) => continue,
                    Ok(Some(_)) => {
                        let ecr = anneau.pousser_stereo(&paquet_stereo, marge_historique);
                        if ecr * 2 < paquet_stereo.len() {
                            reste_paquet.clear();
                            reste_paquet.extend_from_slice(&paquet_stereo[ecr * 2..]);
                            offset_reste = 0;
                            break;
                        }
                        a_travaille = true;
                    }
                    Ok(None) => {
                        anneau.fin_fichier.store(true, Ordering::Release);
                        break;
                    }
                    Err(err) => {
                        if let Ok(mut e) = etat_partage.lock() {
                            e.erreur = Some(err.to_string());
                        }
                        anneau.fin_fichier.store(true, Ordering::Release);
                        notifier_ui();
                        break;
                    }
                }
            }
        }

        if !a_travaille {
            // Dormir proprement sur Condvar (0 % CPU tant qu'aucune avance ou commande n'est requise)
            if let Ok(mut guard) = reveil.0.lock() {
                decode_endormi.store(true, Ordering::SeqCst);
                if !*guard {
                    let (g, _) = reveil
                        .1
                        .wait_timeout(guard, Duration::from_millis(60))
                        .unwrap_or_else(|e| e.into_inner());
                    guard = g;
                }
                decode_endormi.store(false, Ordering::Release);
                *guard = false;
            }
        }
    }

    // Arrêt propre : couper le flux temps réel avant d'effacer les tampons
    arret_global.store(true, Ordering::SeqCst);
    if let Ok(mut f) = reveil_analyse.0.lock() {
        *f = true;
        reveil_analyse.1.notify_one();
    }
    drop(flux);
    drop(decodeur);
    anneau.effacer();
    paquet_stereo.fill(0.0);
    reste_paquet.fill(0.0);
    while let Ok(cmd) = rx.try_recv() {
        if let CommandeDecode::ChargerOctets { mut octets, .. } = cmd {
            effacer_octets(&mut octets);
        }
    }
}

/* ——— Fil 3 : Analyseur spectral 60 Hz max, isolé du chemin temps réel ——— */

#[allow(clippy::too_many_arguments)]
fn boucle_analyse(
    anneau_analyse: Arc<AnneauAnalyse>,
    anneau_sortie: Arc<AnneauMesureSortie>,
    reveil: Arc<(Mutex<bool>, Condvar)>,
    analyse_partagee: Arc<Mutex<TrameAnalyse>>,
    fs_atomique: Arc<AtomicU32>,
    en_lecture: Arc<AtomicBool>,
    arret_global: Arc<AtomicBool>,
    analyse_active: Arc<AtomicBool>,
    analyse_endormie: Arc<AtomicBool>,
    generation_tonalite: Arc<AtomicU64>,
) {
    let mut analyseur = AnalyseurTempsReel::nouveau();
    let mut tampon = Vec::with_capacity(4096);
    let mut repos_consecutifs = 0u32;
    let mut gen_ton_vue = generation_tonalite.load(Ordering::Acquire);

    while !arret_global.load(Ordering::Relaxed) {
        let gen_now = generation_tonalite.load(Ordering::Acquire);
        if gen_now != gen_ton_vue {
            gen_ton_vue = gen_now;
            analyseur.raz_tonalite();
            if let Ok(mut a) = analyse_partagee.lock() {
                a.tonalite_morceau = None;
                a.note_instantanee = None;
            }
        }
        if !analyse_active.load(Ordering::Acquire) {
            anneau_analyse.vider();
            anneau_sortie.vider();
            if let Ok(mut guard) = reveil.0.lock() {
                analyse_endormie.store(true, Ordering::SeqCst);
                if !*guard
                    && !arret_global.load(Ordering::Relaxed)
                    && !analyse_active.load(Ordering::Acquire)
                {
                    let (g, _) = reveil
                        .1
                        .wait_timeout(guard, Duration::from_millis(250))
                        .unwrap_or_else(|e| e.into_inner());
                    guard = g;
                }
                analyse_endormie.store(false, Ordering::Release);
                *guard = false;
            }
            continue;
        }

        let n = anneau_analyse.lire_tout(&mut tampon);
        if n >= 2 {
            repos_consecutifs = 0;
            let fs = fs_atomique.load(Ordering::Relaxed).max(8_000);
            let mesure_sortie = anneau_sortie.lire_et_agreger();
            let trame = analyseur.alimenter_avec_sortie(&tampon[..n], fs, mesure_sortie);
            if let Ok(mut a) = analyse_partagee.lock() {
                *a = trame;
            }
            thread::sleep(Duration::from_millis(16));
        } else if !en_lecture.load(Ordering::Acquire) {
            if repos_consecutifs < 45 {
                repos_consecutifs += 1;
                let trame = analyseur.decroitre();
                if let Ok(mut a) = analyse_partagee.lock() {
                    *a = trame;
                }
                thread::sleep(Duration::from_millis(24));
            } else {
                // Veille profonde : 0 % CPU en pause prolongée
                if let Ok(mut guard) = reveil.0.lock() {
                    analyse_endormie.store(true, Ordering::SeqCst);
                    if !*guard && !arret_global.load(Ordering::Relaxed) {
                        let (g, _) = reveil
                            .1
                            .wait_timeout(guard, Duration::from_millis(250))
                            .unwrap_or_else(|e| e.into_inner());
                        guard = g;
                    }
                    analyse_endormie.store(false, Ordering::Release);
                    *guard = false;
                }
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }
}

/* ——— Fil 4 : Worker unique de calcul de forme d'onde (annulable) ——— */

fn boucle_worker_onde(
    rx: Receiver<TacheOnde>,
    forme_onde: Arc<Mutex<FormeOndePiste>>,
    generation_onde: Arc<AtomicU64>,
    version_onde_prete: Arc<AtomicU64>,
    reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>,
) {
    while let Ok(tache) = rx.recv() {
        // Sauter toute tâche déjà dépassée par un clic plus récent
        let mut courante = tache;
        while let Ok(suivante) = rx.try_recv() {
            if let TacheOnde::Octets { mut octets, .. } = courante {
                effacer_octets(&mut octets);
            }
            courante = suivante;
        }

        match courante {
            TacheOnde::Quitter => break,
            TacheOnde::Fichier { chemin, generation } => {
                if let Some(calculee) =
                    calculer_forme_onde_fichier_annulable(&chemin, 384, &generation_onde, generation)
                {
                    if generation_onde.load(Ordering::SeqCst) == generation {
                        if let Ok(mut fo) = forme_onde.lock() {
                            *fo = calculee;
                        }
                        version_onde_prete.store(generation, Ordering::Release);
                        if let Some(ref r) = reveil_ui {
                            r();
                        }
                    }
                }
            }
            TacheOnde::Octets {
                octets,
                indice_ext,
                generation,
            } => {
                if let Some(calculee) = calculer_forme_onde_octets_annulable(
                    octets,
                    &indice_ext,
                    384,
                    &generation_onde,
                    generation,
                ) {
                    if generation_onde.load(Ordering::SeqCst) == generation {
                        if let Ok(mut fo) = forme_onde.lock() {
                            *fo = calculee;
                        }
                        version_onde_prete.store(generation, Ordering::Release);
                        if let Some(ref r) = reveil_ui {
                            r();
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn wav_sinus_memoire(fs: u32, duree_sec: f32, freq: f32) -> Vec<u8> {
        let nb_trames = (fs as f32 * duree_sec) as usize;
        let taille_donnees = (nb_trames * 4) as u32;
        let mut octets = Vec::with_capacity(44 + taille_donnees as usize);
        octets.extend_from_slice(b"RIFF");
        octets.extend_from_slice(&(36 + taille_donnees).to_le_bytes());
        octets.extend_from_slice(b"WAVE");
        octets.extend_from_slice(b"fmt ");
        octets.extend_from_slice(&16_u32.to_le_bytes());
        octets.extend_from_slice(&1_u16.to_le_bytes());
        octets.extend_from_slice(&2_u16.to_le_bytes());
        octets.extend_from_slice(&fs.to_le_bytes());
        octets.extend_from_slice(&(fs * 4).to_le_bytes());
        octets.extend_from_slice(&4_u16.to_le_bytes());
        octets.extend_from_slice(&16_u16.to_le_bytes());
        octets.extend_from_slice(b"data");
        octets.extend_from_slice(&taille_donnees.to_le_bytes());
        for i in 0..nb_trames {
            let ech = (0.6 * (2.0 * PI * freq * i as f32 / fs as f32).sin() * i16::MAX as f32)
                .round() as i16;
            let le = ech.to_le_bytes();
            octets.extend_from_slice(&le);
            octets.extend_from_slice(&le);
        }
        octets
    }

    #[test]
    fn moteur_charge_octets_et_efface() {
        let moteur = MoteurAudio::demarrer(true, None);
        moteur.charger_octets(
            "coffre.wav".into(),
            wav_sinus_memoire(44_100, 0.25, 440.0),
            "wav",
            false,
        );

        let depart = Instant::now();
        while depart.elapsed() < Duration::from_secs(2) {
            let etat = moteur.etat();
            let onde = moteur.forme_onde();
            if etat.piste.as_deref() == Some(Path::new("coffre.wav")) && onde.prete {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }

        let etat = moteur.etat();
        assert_eq!(etat.etat, EtatLecture::EnPause);
        assert_eq!(etat.piste.as_deref(), Some(Path::new("coffre.wav")));
        assert_eq!(etat.infos.frequence_hz, 44_100);
        assert!(etat.erreur.is_none());
        assert!(moteur.forme_onde().prete);

        moteur.stop_et_effacer();
        assert!(!moteur.forme_onde().prete);
        assert!(moteur.forme_onde().pics.is_empty());

        let depart = Instant::now();
        while depart.elapsed() < Duration::from_secs(2) {
            let etat = moteur.etat();
            if etat.piste.is_none() && etat.etat == EtatLecture::Arrete {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let etat = moteur.etat();
        assert_eq!(etat.etat, EtatLecture::Arrete);
        assert!(etat.piste.is_none());
    }

    #[test]
    fn stress_audio_zero_underrun_et_callback_rapide() {
        let moteur = MoteurAudio::demarrer(true, None);
        moteur.charger_octets(
            "stress.wav".into(),
            wav_sinus_memoire(48_000, 2.0, 440.0),
            "wav",
            true,
        );

        // Bombardement de 200 commandes temps réel pendant la lecture (volume, balance, EQ)
        for i in 0..200 {
            moteur.regler_volume(0.5 + 0.4 * ((i as f32 * 0.1).sin().abs()));
            moteur.regler_balance(((i as f32 * 0.05).cos()) * 0.5);
            if i % 10 == 0 {
                let mut eq = ReglageEq::default();
                eq.bandes_db[i % 10] = ((i % 7) as f32 - 3.0) * 1.5;
                moteur.regler_eq(eq);
            }
            thread::sleep(Duration::from_millis(2));
        }

        let etat = moteur.etat();
        assert!(etat.position_sec > 0.25, "la lecture doit avoir avancé ({} s)", etat.position_sec);
        assert_eq!(etat.underflows, 0, "zéro underrun toléré sous charge");
        assert!(
            etat.callback_max_us < 5_000,
            "callback RT trop lent : {} µs",
            etat.callback_max_us
        );
    }

    #[test]
    fn anneau_pcm_bit_perfect_et_hermite_continu() {
        let anneau = AnneauPcm::nouveau();
        let fs = 48_000.0_f32;
        let mut source = Vec::with_capacity(4096 * 2);
        for i in 0..4096 {
            let s = (2.0 * PI * 1_000.0 * i as f32 / fs).sin() * 0.7;
            source.push(s);
            source.push(-s);
        }
        assert_eq!(anneau.pousser_stereo(&source, 0), 4096);

        // Vérification bit-perfect exact en lecture entière
        for i in 0..4096 {
            let (g, d) = anneau.lire_entier(i as u64);
            assert_eq!(g, source[i * 2]);
            assert_eq!(d, source[i * 2 + 1]);
        }

        // Vérification continuité Hermite 4 points sur fractionnaire
        let (g_mid, _) = anneau.lire_hermite(100.5, 0, 4096);
        let attendu = (2.0 * PI * 1_000.0 * 100.5 / fs).sin() * 0.7;
        assert!((g_mid - attendu).abs() < 1e-3, "Hermite précis : {g_mid} vs {attendu}");
    }

    #[test]
    fn pipewire_reel_zero_underflow_muet() {
        // Test non destructif (volume 0.0 + muet = silence total) sur le vrai serveur PipeWire local
        let moteur = MoteurAudio::demarrer(false, None);
        moteur.regler_muet(true);
        moteur.regler_volume(0.0);
        moteur.charger_octets(
            "pipewire-check.wav".into(),
            wav_sinus_memoire(48_000, 3.0, 440.0),
            "wav",
            true,
        );

        for i in 0..150 {
            if i % 15 == 0 {
                let mut eq = ReglageEq::default();
                eq.bandes_db[i % 10] = 3.0;
                moteur.regler_eq(eq);
            }
            thread::sleep(Duration::from_millis(12));
        }

        let etat = moteur.etat();
        eprintln!(
            "MESURE PIPEWIRE REEL : backend={} | pos={:.3}s | underflows={} | callback_max={}us",
            etat.backend, etat.position_sec, etat.underflows, etat.callback_max_us
        );
        assert!(etat.position_sec > 1.0, "lecture réelle bloquée : {} s", etat.position_sec);
        assert_eq!(etat.underflows, 0, "underflows détectés sur PipeWire !");
        assert!(
            etat.callback_max_us < 5_000,
            "callback RT trop long : {} us",
            etat.callback_max_us
        );
    }

    #[test]
    fn analyse_independante_du_volume_et_sortie_liee_au_volume() {
        let moteur = MoteurAudio::demarrer(true, None);
        moteur.regler_volume(1.0);
        // Sinus 440 Hz d'amplitude 0,75 pendant 4 secondes
        let fs = 48_000_u32;
        let nb_trames = (fs as usize) * 4;
        let taille_donnees = (nb_trames * 4) as u32;
        let mut octets = Vec::with_capacity(44 + taille_donnees as usize);
        octets.extend_from_slice(b"RIFF");
        octets.extend_from_slice(&(36 + taille_donnees).to_le_bytes());
        octets.extend_from_slice(b"WAVE");
        octets.extend_from_slice(b"fmt ");
        octets.extend_from_slice(&16_u32.to_le_bytes());
        octets.extend_from_slice(&1_u16.to_le_bytes());
        octets.extend_from_slice(&2_u16.to_le_bytes());
        octets.extend_from_slice(&fs.to_le_bytes());
        octets.extend_from_slice(&(fs * 4).to_le_bytes());
        octets.extend_from_slice(&4_u16.to_le_bytes());
        octets.extend_from_slice(&16_u16.to_le_bytes());
        octets.extend_from_slice(b"data");
        octets.extend_from_slice(&taille_donnees.to_le_bytes());
        for i in 0..nb_trames {
            let ech = (0.75 * (2.0 * PI * 440.0 * i as f32 / fs as f32).sin() * i16::MAX as f32)
                .round() as i16;
            let le = ech.to_le_bytes();
            octets.extend_from_slice(&le);
            octets.extend_from_slice(&le);
        }
        moteur.charger_octets("volume-indep.wav".into(), octets, "wav", true);

        let attendre_trames = |min_seq_delta: u64| -> TrameAnalyse {
            let depart_seq = moteur.analyse().sequence;
            let t0 = Instant::now();
            while t0.elapsed() < Duration::from_secs(2) {
                let tr = moteur.analyse();
                if tr.sequence >= depart_seq + min_seq_delta {
                    return tr;
                }
                thread::sleep(Duration::from_millis(12));
            }
            moteur.analyse()
        };

        // 1. Volume 100 %
        let tr100 = attendre_trames(15);
        let pic_bande_100 = tr100.bandes.iter().copied().fold(0.0_f32, f32::max);
        let pic_osc_100 = tr100.oscillo_g.iter().copied().map(f32::abs).fold(0.0_f32, f32::max);
        assert!(tr100.rms_g > 0.75, "rms pré-volume 100% attendu haut : {}", tr100.rms_g);
        assert!(tr100.sortie_rms_g > 0.75, "sortie rms 100% attendu haut : {}", tr100.sortie_rms_g);
        assert!(!tr100.sortie_clip_g, "pas de saturation à 100% sur 0,75");

        // 2. Volume 20 % : les visualisations restent identiques, le vumètre de sortie chute nettement
        moteur.regler_volume(0.2);
        let tr20 = attendre_trames(18);
        let pic_bande_20 = tr20.bandes.iter().copied().fold(0.0_f32, f32::max);
        let pic_osc_20 = tr20.oscillo_g.iter().copied().map(f32::abs).fold(0.0_f32, f32::max);
        assert!(
            (tr20.rms_g - tr100.rms_g).abs() < 0.05,
            "rms pré-volume doit rester indépendant du volume : 20%={} vs 100%={}",
            tr20.rms_g,
            tr100.rms_g
        );
        assert!(
            (pic_bande_20 - pic_bande_100).abs() < 0.05,
            "spectre doit rester indépendant du volume : 20%={pic_bande_20} vs 100%={pic_bande_100}"
        );
        assert!(
            (pic_osc_20 - pic_osc_100).abs() < 0.08,
            "oscilloscope doit rester indépendant du volume : 20%={pic_osc_20} vs 100%={pic_osc_100}"
        );
        assert!(
            tr20.sortie_rms_g < tr100.sortie_rms_g - 0.30,
            "vumètre de sortie doit refléter le volume 20% : 20%={} vs 100%={}",
            tr20.sortie_rms_g,
            tr100.sortie_rms_g
        );

        // 3. Muet : les visualisations restent actives, le vumètre de sortie retombe vers 0
        moteur.regler_muet(true);
        let tr_muet = attendre_trames(22);
        assert!(
            tr_muet.rms_g > 0.75,
            "visualisations actives même en muet : {}",
            tr_muet.rms_g
        );
        assert!(
            tr_muet.sortie_rms_g < 0.15,
            "vumètre de sortie doit retomber en muet : {}",
            tr_muet.sortie_rms_g
        );

        // 4. Volume 150 % : le vumètre de sortie signale la saturation, l'analyse pré-volume ne sature pas
        moteur.regler_muet(false);
        moteur.regler_volume(1.5);
        let tr150 = attendre_trames(15);
        assert!(
            tr150.sortie_clip_g && tr150.sortie_clip_d,
            "saturation sortie attendue à 150% sur signal 0,75"
        );
        assert!(
            !tr150.clip_g && !tr150.clip_d,
            "analyse pré-volume ne doit pas saturer sur boost de volume utilisateur"
        );
    }
}
