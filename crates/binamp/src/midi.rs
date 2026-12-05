//! Entrée MIDI native légère et autonome (zéro dépendance système requise à la compilation) :
//! - Linux : périphériques RawMIDI noyau (`/dev/snd/midiC*D*`) + découverte à chaud.
//! - Windows : WinMM natif (`winmm.dll` : `midiInGetNumDevs`, `midiInOpen`, `midiInStart`).
//!
//! Permet d'assigner des pads/touches MIDI à n'importe quelle action de Binamp, et des
//! potards/faders MIDI (Control Change / Pitch Bend) au volume, pan, vitesse et racks FX.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// Événement MIDI reçu d'un contrôleur physique ou virtuel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvenementMidi {
    NoteOn { canal: u8, note: u8, velocite: u8 },
    ControlChange { canal: u8, cc: u8, valeur: u8 },
    PitchBend { canal: u8, valeur: i16 },
}

impl EvenementMidi {
    pub fn description_courte(self) -> String {
        match self {
            Self::NoteOn { canal, note, velocite } => {
                format!("Note {} (ch {}, vel {})", nom_note_midi(note), canal + 1, velocite)
            }
            Self::ControlChange { canal, cc, valeur } => {
                format!("CC {} (ch {}) = {}", cc, canal + 1, valeur)
            }
            Self::PitchBend { canal, valeur } => {
                format!("PitchBend (ch {}) = {}", canal + 1, valeur)
            }
        }
    }
}

/// Nom musical lisible d'une note MIDI 0..=127 (ex. 60 → `Do3`).
pub fn nom_note_midi(note: u8) -> String {
    const NOMS: [&str; 12] = [
        "Do", "Do#", "Ré", "Mib", "Mi", "Fa", "Fa#", "Sol", "Lab", "La", "Sib", "Si",
    ];
    let oct = (note as i32 / 12) - 1;
    format!("{}{}", NOMS[(note % 12) as usize], oct)
}

/// Parseur incrémental d'un flux d'octets MIDI brut (gère running status et messages temps réel).
#[derive(Default)]
pub struct ParseurMidiBrut {
    statut: u8,
    donnees: [u8; 2],
    attendu: usize,
    recu: usize,
    en_sysex: bool,
}

impl ParseurMidiBrut {
    pub fn pousser_octets(&mut self, octets: &[u8], out: &mut Vec<EvenementMidi>) {
        for &b in octets {
            if b >= 0xF8 {
                // Message temps réel 1 octet (Clock, Start, Stop…) : ne casse pas le running status
                continue;
            }
            if b == 0xF0 {
                self.en_sysex = true;
                self.statut = 0;
                self.recu = 0;
                continue;
            }
            if b == 0xF7 {
                self.en_sysex = false;
                continue;
            }
            if self.en_sysex {
                continue;
            }
            if b & 0x80 != 0 {
                self.statut = b;
                self.recu = 0;
                self.attendu = match b & 0xF0 {
                    0x80 | 0x90 | 0xA0 | 0xB0 | 0xE0 => 2,
                    0xC0 | 0xD0 => 1,
                    _ => match b {
                        0xF1 | 0xF3 => 1,
                        0xF2 => 2,
                        _ => 0,
                    },
                };
                continue;
            }
            if self.attendu == 0 || self.statut == 0 {
                continue;
            }
            self.donnees[self.recu] = b;
            self.recu += 1;
            if self.recu >= self.attendu {
                self.recu = 0;
                if let Some(ev) = decoder_message_court(self.statut, self.donnees[0], self.donnees[1]) {
                    out.push(ev);
                }
            }
        }
    }
}

/// Décode un message MIDI court 3 octets `(statut, d1, d2)`.
pub fn decoder_message_court(statut: u8, d1: u8, d2: u8) -> Option<EvenementMidi> {
    let type_msg = statut & 0xF0;
    let canal = statut & 0x0F;
    match type_msg {
        0x90 if d2 > 0 => Some(EvenementMidi::NoteOn {
            canal,
            note: d1 & 0x7F,
            velocite: d2 & 0x7F,
        }),
        0xB0 => Some(EvenementMidi::ControlChange {
            canal,
            cc: d1 & 0x7F,
            valeur: d2 & 0x7F,
        }),
        0xE0 => {
            let lsb = (d1 & 0x7F) as i16;
            let msb = (d2 & 0x7F) as i16;
            let brut = ((msb << 7) | lsb) - 8192;
            Some(EvenementMidi::PitchBend {
                canal,
                valeur: brut,
            })
        }
        _ => None,
    }
}

/// État observable par l'interface graphique (ports connectés + dernier événement reçu).
#[derive(Clone, Debug, Default)]
pub struct EtatMidi {
    pub ports_connectes: Vec<String>,
    pub dernier_message: Option<String>,
}

/// Service d'écoute MIDI en arrière-plan (détection automatique à chaud, zéro blocage UI).
pub struct ServiceMidi {
    rx: Receiver<EvenementMidi>,
    etat: Arc<Mutex<EtatMidi>>,
    arret: Arc<AtomicBool>,
    rescan: Arc<AtomicBool>,
    fil: Option<JoinHandle<()>>,
}

impl ServiceMidi {
    pub fn demarrer(actif: bool, reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        let (tx, rx) = mpsc::channel();
        let etat = Arc::new(Mutex::new(EtatMidi::default()));
        let arret = Arc::new(AtomicBool::new(false));
        let rescan = Arc::new(AtomicBool::new(false));

        if !actif {
            return Self {
                rx,
                etat,
                arret,
                rescan,
                fil: None,
            };
        }

        let etat_f = Arc::clone(&etat);
        let arret_f = Arc::clone(&arret);
        let rescan_f = Arc::clone(&rescan);
        let fil = thread::Builder::new()
            .name("binamp-midi".into())
            .spawn(move || {
                boucle_midi(tx, etat_f, arret_f, rescan_f, reveil_ui);
            })
            .ok();

        Self {
            rx,
            etat,
            arret,
            rescan,
            fil,
        }
    }

    pub fn drainer(&self, out: &mut Vec<EvenementMidi>) {
        while let Ok(ev) = self.rx.try_recv() {
            if let Ok(mut e) = self.etat.lock() {
                e.dernier_message = Some(ev.description_courte());
            }
            out.push(ev);
        }
    }

    pub fn etat(&self) -> EtatMidi {
        self.etat.lock().map(|e| e.clone()).unwrap_or_default()
    }

    pub fn demander_rescan(&self) {
        self.rescan.store(true, Ordering::SeqCst);
    }
}

impl Drop for ServiceMidi {
    fn drop(&mut self) {
        self.arret.store(true, Ordering::SeqCst);
        if let Some(h) = self.fil.take() {
            let _ = h.join();
        }
    }
}

/* ——— Backend Linux : /dev/snd/midiC*D* (RawMIDI noyau, 0 lib externe) ——— */

#[cfg(target_os = "linux")]
fn boucle_midi(
    tx: Sender<EvenementMidi>,
    etat: Arc<Mutex<EtatMidi>>,
    arret: Arc<AtomicBool>,
    rescan: Arc<AtomicBool>,
    reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>,
) {
    use std::collections::HashMap;
    use std::fs::{self, File, OpenOptions};
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    struct PortRaw {
        nom: String,
        fichier: File,
        parseur: ParseurMidiBrut,
    }

    fn nom_carte_linux(nom_dev: &str) -> String {
        // Ex. "midiC2D0" → lit /sys/class/sound/card2/id
        if let Some(reste) = nom_dev.strip_prefix("midiC") {
            let num: String = reste.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !num.is_empty() {
                let p = format!("/sys/class/sound/card{num}/id");
                if let Ok(id) = fs::read_to_string(p) {
                    let id = id.trim();
                    if !id.is_empty() {
                        return format!("{id} ({nom_dev})");
                    }
                }
            }
        }
        nom_dev.to_string()
    }

    fn scanner_ports(ports: &mut HashMap<PathBuf, PortRaw>) {
        let Ok(entrees) = fs::read_dir("/dev/snd") else {
            ports.clear();
            return;
        };
        let mut presents = Vec::new();
        for entree in entrees.flatten() {
            let nom = entree.file_name().to_string_lossy().into_owned();
            if !nom.starts_with("midiC") {
                continue;
            }
            let chemin = entree.path();
            presents.push(chemin.clone());
            if ports.contains_key(&chemin) {
                continue;
            }
            // O_NONBLOCK = 0x800 sur Linux x86_64/aarch64
            const O_NONBLOCK: i32 = 0o4000;
            if let Ok(fichier) = OpenOptions::new()
                .read(true)
                .custom_flags(O_NONBLOCK)
                .open(&chemin)
            {
                ports.insert(
                    chemin,
                    PortRaw {
                        nom: nom_carte_linux(&nom),
                        fichier,
                        parseur: ParseurMidiBrut::default(),
                    },
                );
            }
        }
        ports.retain(|k, _| presents.contains(k));
    }

    let mut ports: HashMap<PathBuf, PortRaw> = HashMap::new();
    let mut dernier_scan = Instant::now() - Duration::from_secs(10);
    let mut buf = [0u8; 256];
    let mut evs = Vec::with_capacity(32);

    while !arret.load(Ordering::Relaxed) {
        if rescan.swap(false, Ordering::SeqCst) || dernier_scan.elapsed() >= Duration::from_secs(2) {
            scanner_ports(&mut ports);
            dernier_scan = Instant::now();
            if let Ok(mut e) = etat.lock() {
                let mut noms: Vec<String> = ports.values().map(|p| p.nom.clone()).collect();
                noms.sort();
                e.ports_connectes = noms;
            }
        }

        let mut a_lu = false;
        let mut a_retirer = Vec::new();
        for (chemin, port) in ports.iter_mut() {
            loop {
                match port.fichier.read(&mut buf) {
                    Ok(0) => {
                        a_retirer.push(chemin.clone());
                        break;
                    }
                    Ok(n) => {
                        a_lu = true;
                        evs.clear();
                        port.parseur.pousser_octets(&buf[..n], &mut evs);
                        for ev in evs.drain(..) {
                            let _ = tx.send(ev);
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => {
                        a_retirer.push(chemin.clone());
                        break;
                    }
                }
            }
        }
        if !a_retirer.is_empty() {
            for c in a_retirer {
                ports.remove(&c);
            }
            if let Ok(mut e) = etat.lock() {
                let mut noms: Vec<String> = ports.values().map(|p| p.nom.clone()).collect();
                noms.sort();
                e.ports_connectes = noms;
            }
        }
        if a_lu {
            if let Some(ref r) = reveil_ui {
                r();
            }
        }
        let pause = if ports.is_empty() {
            Duration::from_millis(250)
        } else {
            Duration::from_millis(6)
        };
        thread::sleep(pause);
    }
}

/* ——— Backend Windows : WinMM natif (winmm.dll, 0 dépendance externe) ——— */

#[cfg(target_os = "windows")]
fn boucle_midi(
    tx: Sender<EvenementMidi>,
    etat: Arc<Mutex<EtatMidi>>,
    arret: Arc<AtomicBool>,
    rescan: Arc<AtomicBool>,
    reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>,
) {
    use std::ffi::c_void;
    use std::time::{Duration, Instant};

    const CALLBACK_FUNCTION: u32 = 0x0003_0000;
    const MIM_DATA: u32 = 0x3C3;

    #[repr(C)]
    struct MidiInCapsW {
        w_mid: u16,
        w_pid: u16,
        v_driver_version: u32,
        sz_pname: [u16; 32],
        dw_support: u32,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn midiInGetNumDevs() -> u32;
        fn midiInGetDevCapsW(u_device_id: usize, lp_caps: *mut MidiInCapsW, cb_caps: u32) -> u32;
        fn midiInOpen(
            lph_midi_in: *mut *mut c_void,
            u_device_id: u32,
            dw_callback: usize,
            dw_instance: usize,
            dw_flags: u32,
        ) -> u32;
        fn midiInStart(h_midi_in: *mut c_void) -> u32;
        fn midiInStop(h_midi_in: *mut c_void) -> u32;
        fn midiInClose(h_midi_in: *mut c_void) -> u32;
    }

    struct ContexteCb {
        tx: Sender<EvenementMidi>,
        reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>,
    }

    extern "system" fn cb_midi_win(
        _h_midi_in: *mut c_void,
        w_msg: u32,
        dw_instance: usize,
        dw_param1: usize,
        _dw_param2: usize,
    ) {
        if w_msg != MIM_DATA || dw_instance == 0 {
            return;
        }
        let ctx = unsafe { &*(dw_instance as *const ContexteCb) };
        let statut = (dw_param1 & 0xFF) as u8;
        let d1 = ((dw_param1 >> 8) & 0xFF) as u8;
        let d2 = ((dw_param1 >> 16) & 0xFF) as u8;
        if let Some(ev) = decoder_message_court(statut, d1, d2) {
            let _ = ctx.tx.send(ev);
            if let Some(ref r) = ctx.reveil_ui {
                r();
            }
        }
    }

    let ctx = Box::new(ContexteCb { tx, reveil_ui });
    let ctx_ptr = (&*ctx as *const ContexteCb) as usize;
    let mut handles: Vec<*mut c_void> = Vec::new();
    let mut dernier_nb = u32::MAX;
    let mut dernier_scan = Instant::now() - Duration::from_secs(10);

    let fermer_tous = |handles: &mut Vec<*mut c_void>| {
        for h in handles.drain(..) {
            unsafe {
                let _ = midiInStop(h);
                let _ = midiInClose(h);
            }
        }
    };

    while !arret.load(Ordering::Relaxed) {
        let forcer = rescan.swap(false, Ordering::SeqCst);
        if forcer || dernier_scan.elapsed() >= Duration::from_secs(3) {
            dernier_scan = Instant::now();
            let nb = unsafe { midiInGetNumDevs() };
            if forcer || nb != dernier_nb {
                dernier_nb = nb;
                fermer_tous(&mut handles);
                let mut noms = Vec::new();
                for id in 0..nb {
                    let mut caps = MidiInCapsW {
                        w_mid: 0,
                        w_pid: 0,
                        v_driver_version: 0,
                        sz_pname: [0; 32],
                        dw_support: 0,
                    };
                    let mut nom = format!("MIDI #{id}");
                    if unsafe {
                        midiInGetDevCapsW(
                            id as usize,
                            &mut caps,
                            std::mem::size_of::<MidiInCapsW>() as u32,
                        )
                    } == 0
                    {
                        let len = caps.sz_pname.iter().position(|&c| c == 0).unwrap_or(32);
                        let s = String::from_utf16_lossy(&caps.sz_pname[..len]).trim().to_string();
                        if !s.is_empty() {
                            nom = s;
                        }
                    }
                    let mut h: *mut c_void = std::ptr::null_mut();
                    let rc = unsafe {
                        midiInOpen(
                            &mut h,
                            id,
                            cb_midi_win as *const () as usize,
                            ctx_ptr,
                            CALLBACK_FUNCTION,
                        )
                    };
                    if rc == 0 && !h.is_null() {
                        unsafe {
                            let _ = midiInStart(h);
                        }
                        handles.push(h);
                        noms.push(nom);
                    }
                }
                if let Ok(mut e) = etat.lock() {
                    e.ports_connectes = noms;
                }
            }
        }
        thread::sleep(Duration::from_millis(120));
    }

    fermer_tous(&mut handles);
    drop(ctx);
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn boucle_midi(
    _tx: Sender<EvenementMidi>,
    _etat: Arc<Mutex<EtatMidi>>,
    _arret: Arc<AtomicBool>,
    _rescan: Arc<AtomicBool>,
    _reveil_ui: Option<Arc<dyn Fn() + Send + Sync>>,
) {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parseur_midi_decode_note_cc_pitchbend_et_running_status() {
        let mut p = ParseurMidiBrut::default();
        let mut out = Vec::new();
        // NoteOn ch 0 Do3 vel 100, running status Mi3 vel 80, NoteOn vel 0 (ignoré = NoteOff),
        // Clock 0xF8 au milieu, CC 7 ch 1 = 96, PitchBend ch 0 centre
        let flux = [
            0x90, 60, 100, // NoteOn
            64, 80, // running status NoteOn
            60, 0, // NoteOff implicite
            0xB1, 0xF8, 7, 96, // CC 7 ch 1 avec clock temps réel au milieu
            0xE0, 0x00, 0x40, // PitchBend centré (0)
        ];
        p.pousser_octets(&flux, &mut out);
        assert_eq!(out.len(), 4);
        assert_eq!(
            out[0],
            EvenementMidi::NoteOn {
                canal: 0,
                note: 60,
                velocite: 100
            }
        );
        assert_eq!(
            out[1],
            EvenementMidi::NoteOn {
                canal: 0,
                note: 64,
                velocite: 80
            }
        );
        assert_eq!(
            out[2],
            EvenementMidi::ControlChange {
                canal: 1,
                cc: 7,
                valeur: 96
            }
        );
        assert_eq!(out[3], EvenementMidi::PitchBend { canal: 0, valeur: 0 });
    }
}
