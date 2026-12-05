//! Sortie audio temps réel pilotée par callback matériel :
//! - Principal : `libpulse.so.0` asynchrone (`pa_threaded_mainloop` + `pa_stream_set_write_callback`
//!   + `pa_stream_begin_write` zéro copie + `PA_STREAM_ADJUST_LATENCY` + compteur d'underflows réel),
//!   servi nativement par `pipewire-pulse` sous Linux / brOS sans dépendance de compilation `-dev`.
//! - Repli : fil cadencé précis sans son pour les essais automatiques, captures hors écran et
//!   systèmes sans serveur audio.

use libloading::Library;
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Générateur temps réel appelé directement par le fil callback du serveur audio.
pub type CallbackAudio = Arc<dyn Fn(&mut [f32]) + Send + Sync>;

/// Interface uniforme vers le flux de sortie temps réel.
pub trait FluxSortie: Send {
    fn vider(&self);
    fn pauser(&self, en_pause: bool);
    fn underflows(&self) -> u64;
    fn nom(&self) -> &'static str;
}

/// Ouvre le meilleur flux temps réel piloté par callback pour la fréquence demandée.
pub fn ouvrir_flux_temps_reel(
    fs: u32,
    nom_app: &str,
    silencieux: bool,
    callback: CallbackAudio,
) -> Box<dyn FluxSortie> {
    if silencieux {
        return Box::new(FluxSilencieux::demarrer(fs, callback));
    }
    #[cfg(target_os = "windows")]
    {
        let _ = nom_app;
        match FluxWinmm::ouvrir(fs, Arc::clone(&callback)) {
            Ok(f) => Box::new(f),
            Err(_) => Box::new(FluxSilencieux::demarrer(fs, callback)),
        }
    }
    #[cfg(not(target_os = "windows"))]
    match FluxPulseAsync::ouvrir(fs, nom_app, Arc::clone(&callback)) {
        Ok(f) => Box::new(f),
        Err(_) => Box::new(FluxSilencieux::demarrer(fs, callback)),
    }
}

#[cfg(target_os = "windows")]
mod winmm {
    use super::{CallbackAudio, FluxSortie};
    use libloading::Library;
    use std::ffi::c_void;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    const WAVE_MAPPER: u32 = u32::MAX;
    const WAVE_FORMAT_PCM: u16 = 1;
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
    const WHDR_DONE: u32 = 0x0000_0001;
    const NB_TAMPONS: usize = 4;
    const FRAMES_PAR_TAMPON: usize = 1024;

    #[repr(C, packed)]
    struct WaveFormatEx {
        format_tag: u16,
        channels: u16,
        samples_per_sec: u32,
        avg_bytes_per_sec: u32,
        block_align: u16,
        bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        lp_data: *mut u8,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut c_void,
        reserved: usize,
    }

    type FnWaveOutOpen = unsafe extern "system" fn(
        *mut *mut c_void,
        u32,
        *const WaveFormatEx,
        usize,
        usize,
        u32,
    ) -> u32;
    type FnWaveOutClose = unsafe extern "system" fn(*mut c_void) -> u32;
    type FnWaveOutReset = unsafe extern "system" fn(*mut c_void) -> u32;
    type FnWaveOutPause = unsafe extern "system" fn(*mut c_void) -> u32;
    type FnWaveOutRestart = unsafe extern "system" fn(*mut c_void) -> u32;
    type FnWaveOutPrepareHeader = unsafe extern "system" fn(*mut c_void, *mut WaveHdr, u32) -> u32;
    type FnWaveOutUnprepareHeader = unsafe extern "system" fn(*mut c_void, *mut WaveHdr, u32) -> u32;
    type FnWaveOutWrite = unsafe extern "system" fn(*mut c_void, *mut WaveHdr, u32) -> u32;
    type FnTimeBeginPeriod = unsafe extern "system" fn(u32) -> u32;
    type FnTimeEndPeriod = unsafe extern "system" fn(u32) -> u32;

    struct FnsWinmm {
        open: FnWaveOutOpen,
        close: FnWaveOutClose,
        reset: FnWaveOutReset,
        pause: FnWaveOutPause,
        restart: FnWaveOutRestart,
        prepare: FnWaveOutPrepareHeader,
        unprepare: FnWaveOutUnprepareHeader,
        write: FnWaveOutWrite,
        time_begin_period: Option<FnTimeBeginPeriod>,
        time_end_period: Option<FnTimeEndPeriod>,
    }

    struct EtatHandle {
        hwo: *mut c_void,
        f: FnsWinmm,
        _lib: Library,
    }

    unsafe impl Send for EtatHandle {}

    /// Flux audio natif Windows via `winmm.dll` (IEEE float 32 bits stéréo, repli PCM 16 bits).
    pub struct FluxWinmm {
        etat: Arc<Mutex<EtatHandle>>,
        arret: Arc<AtomicBool>,
        en_pause: Arc<AtomicBool>,
        underflows: Arc<AtomicU64>,
        fil: Option<JoinHandle<()>>,
    }

    impl FluxWinmm {
        pub fn ouvrir(fs: u32, callback: CallbackAudio) -> Result<Self, String> {
            unsafe {
                let lib = Library::new("winmm.dll")
                    .map_err(|e| format!("winmm.dll introuvable : {e}"))?;
                let f = FnsWinmm {
                    open: *lib.get::<FnWaveOutOpen>(b"waveOutOpen\0").map_err(|e| e.to_string())?,
                    close: *lib.get::<FnWaveOutClose>(b"waveOutClose\0").map_err(|e| e.to_string())?,
                    reset: *lib.get::<FnWaveOutReset>(b"waveOutReset\0").map_err(|e| e.to_string())?,
                    pause: *lib.get::<FnWaveOutPause>(b"waveOutPause\0").map_err(|e| e.to_string())?,
                    restart: *lib.get::<FnWaveOutRestart>(b"waveOutRestart\0").map_err(|e| e.to_string())?,
                    prepare: *lib.get::<FnWaveOutPrepareHeader>(b"waveOutPrepareHeader\0").map_err(|e| e.to_string())?,
                    unprepare: *lib.get::<FnWaveOutUnprepareHeader>(b"waveOutUnprepareHeader\0").map_err(|e| e.to_string())?,
                    write: *lib.get::<FnWaveOutWrite>(b"waveOutWrite\0").map_err(|e| e.to_string())?,
                    time_begin_period: lib.get::<FnTimeBeginPeriod>(b"timeBeginPeriod\0").ok().map(|s| *s),
                    time_end_period: lib.get::<FnTimeEndPeriod>(b"timeEndPeriod\0").ok().map(|s| *s),
                };

                let fs = fs.max(8_000);
                let mut hwo: *mut c_void = ptr::null_mut();
                let mut mode_float = true;

                let fmt_float = WaveFormatEx {
                    format_tag: WAVE_FORMAT_IEEE_FLOAT,
                    channels: 2,
                    samples_per_sec: fs,
                    avg_bytes_per_sec: fs * 8,
                    block_align: 8,
                    bits_per_sample: 32,
                    cb_size: 0,
                };
                if (f.open)(&mut hwo, WAVE_MAPPER, &fmt_float, 0, 0, 0) != 0 {
                    mode_float = false;
                    let fmt_pcm = WaveFormatEx {
                        format_tag: WAVE_FORMAT_PCM,
                        channels: 2,
                        samples_per_sec: fs,
                        avg_bytes_per_sec: fs * 4,
                        block_align: 4,
                        bits_per_sample: 16,
                        cb_size: 0,
                    };
                    if (f.open)(&mut hwo, WAVE_MAPPER, &fmt_pcm, 0, 0, 0) != 0 {
                        return Err("waveOutOpen a échoué".into());
                    }
                }

                let etat = Arc::new(Mutex::new(EtatHandle { hwo, f, _lib: lib }));
                let arret = Arc::new(AtomicBool::new(false));
                let en_pause = Arc::new(AtomicBool::new(false));
                let underflows = Arc::new(AtomicU64::new(0));

                let etat_t = Arc::clone(&etat);
                let arret_t = Arc::clone(&arret);
                let pause_t = Arc::clone(&en_pause);
                let uf_t = Arc::clone(&underflows);

                let fil = thread::Builder::new()
                    .name("binamp-audio-winmm".into())
                    .spawn(move || {
                        let octets_par_tampon = if mode_float {
                            FRAMES_PAR_TAMPON * 2 * 4
                        } else {
                            FRAMES_PAR_TAMPON * 2 * 2
                        };
                        let mut tampons: Vec<Box<[u8]>> = (0..NB_TAMPONS)
                            .map(|_| vec![0u8; octets_par_tampon].into_boxed_slice())
                            .collect();
                        let mut entetes: Vec<Box<WaveHdr>> = tampons
                            .iter_mut()
                            .map(|b| {
                                Box::new(WaveHdr {
                                    lp_data: b.as_mut_ptr(),
                                    dw_buffer_length: octets_par_tampon as u32,
                                    dw_bytes_recorded: 0,
                                    dw_user: 0,
                                    dw_flags: WHDR_DONE,
                                    dw_loops: 0,
                                    lp_next: ptr::null_mut(),
                                    reserved: 0,
                                })
                            })
                            .collect();
                        let mut scratch = vec![0.0_f32; FRAMES_PAR_TAMPON * 2];
                        let taille_hdr = std::mem::size_of::<WaveHdr>() as u32;

                        let mut periode_1ms = false;
                        {
                            let g = etat_t.lock().unwrap();
                            if let Some(tbp) = g.f.time_begin_period {
                                periode_1ms = tbp(1) == 0;
                            }
                            for hdr in &mut entetes {
                                (g.f.prepare)(g.hwo, &mut **hdr, taille_hdr);
                                hdr.dw_flags |= WHDR_DONE;
                            }
                        }

                        let mut amorce = false;
                        while !arret_t.load(Ordering::Relaxed) {
                            if pause_t.load(Ordering::Relaxed) {
                                thread::sleep(Duration::from_millis(8));
                                continue;
                            }
                            let mut pret_count = 0usize;
                            for hdr in &entetes {
                                if (hdr.dw_flags & WHDR_DONE) != 0 {
                                    pret_count += 1;
                                }
                            }
                            if amorce && pret_count == NB_TAMPONS {
                                uf_t.fetch_add(1, Ordering::Relaxed);
                            }
                            if pret_count == 0 {
                                thread::sleep(Duration::from_millis(3));
                                continue;
                            }
                            for i in 0..NB_TAMPONS {
                                if (entetes[i].dw_flags & WHDR_DONE) == 0 {
                                    continue;
                                }
                                callback(&mut scratch);
                                if mode_float {
                                    let dst = &mut tampons[i];
                                    for (k, &s) in scratch.iter().enumerate() {
                                        let b = s.clamp(-1.0, 1.0).to_le_bytes();
                                        dst[k * 4..k * 4 + 4].copy_from_slice(&b);
                                    }
                                } else {
                                    let dst = &mut tampons[i];
                                    for (k, &s) in scratch.iter().enumerate() {
                                        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
                                        let b = v.to_le_bytes();
                                        dst[k * 2..k * 2 + 2].copy_from_slice(&b);
                                    }
                                }
                                entetes[i].dw_flags &= !WHDR_DONE;
                                let g = etat_t.lock().unwrap();
                                (g.f.write)(g.hwo, &mut *entetes[i], taille_hdr);
                                amorce = true;
                            }
                        }

                        let g = etat_t.lock().unwrap();
                        (g.f.reset)(g.hwo);
                        for hdr in &mut entetes {
                            (g.f.unprepare)(g.hwo, &mut **hdr, taille_hdr);
                        }
                        (g.f.close)(g.hwo);
                        if periode_1ms {
                            if let Some(tep) = g.f.time_end_period {
                                tep(1);
                            }
                        }
                    })
                    .map_err(|e| format!("thread audio Windows : {e}"))?;

                Ok(Self {
                    etat,
                    arret,
                    en_pause,
                    underflows,
                    fil: Some(fil),
                })
            }
        }
    }

    impl FluxSortie for FluxWinmm {
        fn vider(&self) {
            if let Ok(g) = self.etat.lock() {
                unsafe {
                    (g.f.reset)(g.hwo);
                }
            }
        }

        fn pauser(&self, en_pause: bool) {
            self.en_pause.store(en_pause, Ordering::Relaxed);
            if let Ok(g) = self.etat.lock() {
                unsafe {
                    if en_pause {
                        (g.f.pause)(g.hwo);
                    } else {
                        (g.f.restart)(g.hwo);
                    }
                }
            }
        }

        fn underflows(&self) -> u64 {
            self.underflows.load(Ordering::Relaxed)
        }

        fn nom(&self) -> &'static str {
            "Windows Audio (WinMM)"
        }
    }

    impl Drop for FluxWinmm {
        fn drop(&mut self) {
            self.arret.store(true, Ordering::Relaxed);
            if let Some(h) = self.fil.take() {
                let _ = h.join();
            }
        }
    }
}

#[cfg(target_os = "windows")]
use winmm::FluxWinmm;

/* ——— Liaison dynamique ABI stable de `libpulse.so.0` ——— */

#[repr(C)]
struct PaSampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}

#[repr(C)]
struct PaBufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

const PA_SAMPLE_FLOAT32LE: c_int = 5;
const PA_CONTEXT_READY: c_int = 4;
const PA_CONTEXT_FAILED: c_int = 5;
const PA_CONTEXT_TERMINATED: c_int = 6;
const PA_STREAM_READY: c_int = 2;
const PA_STREAM_FAILED: c_int = 3;
const PA_STREAM_TERMINATED: c_int = 4;

const PA_STREAM_INTERPOLATE_TIMING: u32 = 0x0002;
const PA_STREAM_AUTO_TIMING_UPDATE: u32 = 0x0008;
const PA_STREAM_ADJUST_LATENCY: u32 = 0x2000;
const PA_SEEK_RELATIVE: c_int = 0;

type FnMainloopNew = unsafe extern "C" fn() -> *mut c_void;
type FnMainloopStart = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnMainloopStop = unsafe extern "C" fn(*mut c_void);
type FnMainloopFree = unsafe extern "C" fn(*mut c_void);
type FnMainloopLock = unsafe extern "C" fn(*mut c_void);
type FnMainloopUnlock = unsafe extern "C" fn(*mut c_void);
type FnMainloopWait = unsafe extern "C" fn(*mut c_void);
type FnMainloopSignal = unsafe extern "C" fn(*mut c_void, c_int);
type FnMainloopGetApi = unsafe extern "C" fn(*mut c_void) -> *mut c_void;

type PaContextNotifyCb = unsafe extern "C" fn(*mut c_void, *mut c_void);
type PaStreamNotifyCb = unsafe extern "C" fn(*mut c_void, *mut c_void);
type PaStreamRequestCb = unsafe extern "C" fn(*mut c_void, usize, *mut c_void);

type FnContextNew = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void;
type FnContextConnect =
    unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *const c_void) -> c_int;
type FnContextDisconnect = unsafe extern "C" fn(*mut c_void);
type FnContextUnref = unsafe extern "C" fn(*mut c_void);
type FnContextGetState = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnContextSetStateCb =
    unsafe extern "C" fn(*mut c_void, Option<PaContextNotifyCb>, *mut c_void);

type FnStreamNew =
    unsafe extern "C" fn(*mut c_void, *const c_char, *const PaSampleSpec, *const c_void) -> *mut c_void;
type FnStreamConnectPlayback = unsafe extern "C" fn(
    *mut c_void,
    *const c_char,
    *const PaBufferAttr,
    u32,
    *const c_void,
    *mut c_void,
) -> c_int;
type FnStreamDisconnect = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnStreamUnref = unsafe extern "C" fn(*mut c_void);
type FnStreamGetState = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnStreamSetStateCb =
    unsafe extern "C" fn(*mut c_void, Option<PaStreamNotifyCb>, *mut c_void);
type FnStreamSetWriteCb =
    unsafe extern "C" fn(*mut c_void, Option<PaStreamRequestCb>, *mut c_void);
type FnStreamSetUnderflowCb =
    unsafe extern "C" fn(*mut c_void, Option<PaStreamNotifyCb>, *mut c_void);
type FnStreamBeginWrite =
    unsafe extern "C" fn(*mut c_void, *mut *mut c_void, *mut usize) -> c_int;
type FnStreamCancelWrite = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnStreamWrite = unsafe extern "C" fn(
    *mut c_void,
    *const c_void,
    usize,
    *const c_void,
    i64,
    c_int,
) -> c_int;
type FnStreamFlush = unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> *mut c_void;
type FnStreamCork =
    unsafe extern "C" fn(*mut c_void, c_int, *const c_void, *mut c_void) -> *mut c_void;
type FnOperationUnref = unsafe extern "C" fn(*mut c_void);

struct FonctionsPulse {
    ml_new: FnMainloopNew,
    ml_start: FnMainloopStart,
    ml_stop: FnMainloopStop,
    ml_free: FnMainloopFree,
    ml_lock: FnMainloopLock,
    ml_unlock: FnMainloopUnlock,
    ml_wait: FnMainloopWait,
    ml_signal: FnMainloopSignal,
    ml_get_api: FnMainloopGetApi,
    ctx_new: FnContextNew,
    ctx_connect: FnContextConnect,
    ctx_disconnect: FnContextDisconnect,
    ctx_unref: FnContextUnref,
    ctx_get_state: FnContextGetState,
    ctx_set_state_cb: FnContextSetStateCb,
    st_new: FnStreamNew,
    st_connect_playback: FnStreamConnectPlayback,
    st_disconnect: FnStreamDisconnect,
    st_unref: FnStreamUnref,
    st_get_state: FnStreamGetState,
    st_set_state_cb: FnStreamSetStateCb,
    st_set_write_cb: FnStreamSetWriteCb,
    st_set_underflow_cb: FnStreamSetUnderflowCb,
    st_begin_write: FnStreamBeginWrite,
    st_cancel_write: FnStreamCancelWrite,
    st_write: FnStreamWrite,
    st_flush: FnStreamFlush,
    st_cork: FnStreamCork,
    op_unref: FnOperationUnref,
}

impl FonctionsPulse {
    unsafe fn charger(lib: &Library) -> Result<Self, String> {
        macro_rules! sym {
            ($name:literal, $ty:ty) => {
                *lib.get::<$ty>($name)
                    .map_err(|e| format!("symbole {} introuvable : {e}", String::from_utf8_lossy($name)))?
            };
        }
        Ok(Self {
            ml_new: sym!(b"pa_threaded_mainloop_new\0", FnMainloopNew),
            ml_start: sym!(b"pa_threaded_mainloop_start\0", FnMainloopStart),
            ml_stop: sym!(b"pa_threaded_mainloop_stop\0", FnMainloopStop),
            ml_free: sym!(b"pa_threaded_mainloop_free\0", FnMainloopFree),
            ml_lock: sym!(b"pa_threaded_mainloop_lock\0", FnMainloopLock),
            ml_unlock: sym!(b"pa_threaded_mainloop_unlock\0", FnMainloopUnlock),
            ml_wait: sym!(b"pa_threaded_mainloop_wait\0", FnMainloopWait),
            ml_signal: sym!(b"pa_threaded_mainloop_signal\0", FnMainloopSignal),
            ml_get_api: sym!(b"pa_threaded_mainloop_get_api\0", FnMainloopGetApi),
            ctx_new: sym!(b"pa_context_new\0", FnContextNew),
            ctx_connect: sym!(b"pa_context_connect\0", FnContextConnect),
            ctx_disconnect: sym!(b"pa_context_disconnect\0", FnContextDisconnect),
            ctx_unref: sym!(b"pa_context_unref\0", FnContextUnref),
            ctx_get_state: sym!(b"pa_context_get_state\0", FnContextGetState),
            ctx_set_state_cb: sym!(b"pa_context_set_state_callback\0", FnContextSetStateCb),
            st_new: sym!(b"pa_stream_new\0", FnStreamNew),
            st_connect_playback: sym!(b"pa_stream_connect_playback\0", FnStreamConnectPlayback),
            st_disconnect: sym!(b"pa_stream_disconnect\0", FnStreamDisconnect),
            st_unref: sym!(b"pa_stream_unref\0", FnStreamUnref),
            st_get_state: sym!(b"pa_stream_get_state\0", FnStreamGetState),
            st_set_state_cb: sym!(b"pa_stream_set_state_callback\0", FnStreamSetStateCb),
            st_set_write_cb: sym!(b"pa_stream_set_write_callback\0", FnStreamSetWriteCb),
            st_set_underflow_cb: sym!(b"pa_stream_set_underflow_callback\0", FnStreamSetUnderflowCb),
            st_begin_write: sym!(b"pa_stream_begin_write\0", FnStreamBeginWrite),
            st_cancel_write: sym!(b"pa_stream_cancel_write\0", FnStreamCancelWrite),
            st_write: sym!(b"pa_stream_write\0", FnStreamWrite),
            st_flush: sym!(b"pa_stream_flush\0", FnStreamFlush),
            st_cork: sym!(b"pa_stream_cork\0", FnStreamCork),
            op_unref: sym!(b"pa_operation_unref\0", FnOperationUnref),
        })
    }
}

/// Données partagées détenues jusqu'après `pa_threaded_mainloop_stop`.
struct EtatCallbackPulse {
    ml: *mut c_void,
    fn_signal: FnMainloopSignal,
    fn_begin_write: FnStreamBeginWrite,
    fn_cancel_write: FnStreamCancelWrite,
    fn_write: FnStreamWrite,
    callback: CallbackAudio,
    underflows: AtomicU64,
}

unsafe extern "C" fn cb_signal_mainloop(_obj: *mut c_void, userdata: *mut c_void) {
    if !userdata.is_null() {
        let etat = &*(userdata as *const EtatCallbackPulse);
        (etat.fn_signal)(etat.ml, 0);
    }
}

unsafe extern "C" fn cb_underflow(_stream: *mut c_void, userdata: *mut c_void) {
    if !userdata.is_null() {
        let etat = &*(userdata as *const EtatCallbackPulse);
        etat.underflows.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe extern "C" fn cb_ecriture(stream: *mut c_void, mut restant: usize, userdata: *mut c_void) {
    if userdata.is_null() || restant < 8 {
        return;
    }
    let etat = &*(userdata as *const EtatCallbackPulse);

    // Remplit exactement la demande PipeWire par tranches zéro-copie alignées sur des trames stéréo (8 octets)
    while restant >= 8 {
        let mut ptr_buf: *mut c_void = ptr::null_mut();
        let mut nbytes: usize = restant & !7;
        if (etat.fn_begin_write)(stream, &mut ptr_buf, &mut nbytes) < 0 || ptr_buf.is_null() {
            break;
        }
        let octets_utiles = nbytes & !7;
        if octets_utiles == 0 {
            let _ = (etat.fn_cancel_write)(stream);
            break;
        }
        let nb_f32 = octets_utiles / std::mem::size_of::<f32>();
        let tranche = std::slice::from_raw_parts_mut(ptr_buf as *mut f32, nb_f32);
        (etat.callback)(tranche);

        let rc = (etat.fn_write)(
            stream,
            ptr_buf as *const c_void,
            octets_utiles,
            ptr::null(),
            0,
            PA_SEEK_RELATIVE,
        );
        if rc < 0 {
            break;
        }
        restant = restant.saturating_sub(octets_utiles);
    }
}

/// Flux audio asynchrone `libpulse.so.0` (routé nativement par PipeWire avec `ADJUST_LATENCY`).
struct FluxPulseAsync {
    _lib: Library,
    f: FonctionsPulse,
    ml: *mut c_void,
    ctx: *mut c_void,
    stream: *mut c_void,
    etat_cb: *mut EtatCallbackPulse,
}

unsafe impl Send for FluxPulseAsync {}

impl FluxPulseAsync {
    fn ouvrir(fs: u32, nom_app: &str, callback: CallbackAudio) -> Result<Self, String> {
        unsafe {
            let lib = Library::new("libpulse.so.0")
                .or_else(|_| Library::new("libpulse.so"))
                .map_err(|e| format!("libpulse.so.0 introuvable : {e}"))?;
            let f = FonctionsPulse::charger(&lib)?;

            let ml = (f.ml_new)();
            if ml.is_null() {
                return Err("échec pa_threaded_mainloop_new".into());
            }

            let api = (f.ml_get_api)(ml);
            let c_app = CString::new(nom_app).unwrap_or_else(|_| CString::new("Binamp").unwrap());
            let ctx = (f.ctx_new)(api, c_app.as_ptr());
            if ctx.is_null() {
                (f.ml_free)(ml);
                return Err("échec pa_context_new".into());
            }

            let etat_cb = Box::into_raw(Box::new(EtatCallbackPulse {
                ml,
                fn_signal: f.ml_signal,
                fn_begin_write: f.st_begin_write,
                fn_cancel_write: f.st_cancel_write,
                fn_write: f.st_write,
                callback,
                underflows: AtomicU64::new(0),
            }));

            (f.ctx_set_state_cb)(ctx, Some(cb_signal_mainloop), etat_cb as *mut c_void);

            if (f.ml_start)(ml) < 0 {
                (f.ctx_unref)(ctx);
                (f.ml_free)(ml);
                drop(Box::from_raw(etat_cb));
                return Err("échec pa_threaded_mainloop_start".into());
            }

            (f.ml_lock)(ml);

            if (f.ctx_connect)(ctx, ptr::null(), 0, ptr::null()) < 0 {
                (f.ctx_set_state_cb)(ctx, None, ptr::null_mut());
                (f.ctx_unref)(ctx);
                (f.ml_unlock)(ml);
                (f.ml_stop)(ml);
                (f.ml_free)(ml);
                drop(Box::from_raw(etat_cb));
                return Err("échec connexion serveur PipeWire / PulseAudio".into());
            }

            // Attente état Ready du contexte
            loop {
                let st = (f.ctx_get_state)(ctx);
                if st == PA_CONTEXT_READY {
                    break;
                }
                if st == PA_CONTEXT_FAILED || st == PA_CONTEXT_TERMINATED {
                    (f.ctx_set_state_cb)(ctx, None, ptr::null_mut());
                    (f.ctx_disconnect)(ctx);
                    (f.ctx_unref)(ctx);
                    (f.ml_unlock)(ml);
                    (f.ml_stop)(ml);
                    (f.ml_free)(ml);
                    drop(Box::from_raw(etat_cb));
                    return Err("contexte audio refusé".into());
                }
                (f.ml_wait)(ml);
            }

            let spec = PaSampleSpec {
                format: PA_SAMPLE_FLOAT32LE,
                rate: fs.max(8_000),
                channels: 2,
            };
            let c_flux = CString::new("Lecture Hi-Fi").unwrap();
            let stream = (f.st_new)(ctx, c_flux.as_ptr(), &spec, ptr::null());
            if stream.is_null() {
                (f.ctx_set_state_cb)(ctx, None, ptr::null_mut());
                (f.ctx_disconnect)(ctx);
                (f.ctx_unref)(ctx);
                (f.ml_unlock)(ml);
                (f.ml_stop)(ml);
                (f.ml_free)(ml);
                drop(Box::from_raw(etat_cb));
                return Err("échec pa_stream_new".into());
            }

            (f.st_set_state_cb)(stream, Some(cb_signal_mainloop), etat_cb as *mut c_void);
            (f.st_set_write_cb)(stream, Some(cb_ecriture), etat_cb as *mut c_void);
            (f.st_set_underflow_cb)(stream, Some(cb_underflow), etat_cb as *mut c_void);

            // Calibrage PipeWire : ~68 ms cible (~3,2 quanta de 1024 à 48 kHz), minreq ~21 ms (1 quantum)
            let trames_cible = ((spec.rate as u64 * 68) / 1000).clamp(2048, 6144) as u32;
            let tlength = trames_cible * 8;
            let minreq = ((spec.rate as u64 * 21) / 1000).clamp(512, 2048) as u32 * 8;
            let prebuf = ((trames_cible * 2) / 3).max(1024) * 8;
            let attr = PaBufferAttr {
                maxlength: tlength * 2,
                tlength,
                prebuf,
                minreq,
                fragsize: u32::MAX,
            };

            let flags = PA_STREAM_ADJUST_LATENCY
                | PA_STREAM_INTERPOLATE_TIMING
                | PA_STREAM_AUTO_TIMING_UPDATE;

            if (f.st_connect_playback)(
                stream,
                ptr::null(),
                &attr,
                flags,
                ptr::null(),
                ptr::null_mut(),
            ) < 0
            {
                (f.st_set_write_cb)(stream, None, ptr::null_mut());
                (f.st_set_underflow_cb)(stream, None, ptr::null_mut());
                (f.st_set_state_cb)(stream, None, ptr::null_mut());
                (f.st_unref)(stream);
                (f.ctx_set_state_cb)(ctx, None, ptr::null_mut());
                (f.ctx_disconnect)(ctx);
                (f.ctx_unref)(ctx);
                (f.ml_unlock)(ml);
                (f.ml_stop)(ml);
                (f.ml_free)(ml);
                drop(Box::from_raw(etat_cb));
                return Err("échec pa_stream_connect_playback".into());
            }

            loop {
                let st = (f.st_get_state)(stream);
                if st == PA_STREAM_READY {
                    break;
                }
                if st == PA_STREAM_FAILED || st == PA_STREAM_TERMINATED {
                    (f.st_set_write_cb)(stream, None, ptr::null_mut());
                    (f.st_set_underflow_cb)(stream, None, ptr::null_mut());
                    (f.st_set_state_cb)(stream, None, ptr::null_mut());
                    let _ = (f.st_disconnect)(stream);
                    (f.st_unref)(stream);
                    (f.ctx_set_state_cb)(ctx, None, ptr::null_mut());
                    (f.ctx_disconnect)(ctx);
                    (f.ctx_unref)(ctx);
                    (f.ml_unlock)(ml);
                    (f.ml_stop)(ml);
                    (f.ml_free)(ml);
                    drop(Box::from_raw(etat_cb));
                    return Err("flux audio refusé par PipeWire".into());
                }
                (f.ml_wait)(ml);
            }

            (f.ml_unlock)(ml);

            Ok(Self {
                _lib: lib,
                f,
                ml,
                ctx,
                stream,
                etat_cb,
            })
        }
    }
}

impl FluxSortie for FluxPulseAsync {
    fn vider(&self) {
        unsafe {
            (self.f.ml_lock)(self.ml);
            let op = (self.f.st_flush)(self.stream, ptr::null(), ptr::null_mut());
            if !op.is_null() {
                (self.f.op_unref)(op);
            }
            (self.f.ml_unlock)(self.ml);
        }
    }

    fn pauser(&self, en_pause: bool) {
        unsafe {
            (self.f.ml_lock)(self.ml);
            let op = (self.f.st_cork)(
                self.stream,
                if en_pause { 1 } else { 0 },
                ptr::null(),
                ptr::null_mut(),
            );
            if !op.is_null() {
                (self.f.op_unref)(op);
            }
            (self.f.ml_unlock)(self.ml);
        }
    }

    fn underflows(&self) -> u64 {
        unsafe { (*self.etat_cb).underflows.load(Ordering::Relaxed) }
    }

    fn nom(&self) -> &'static str {
        "PipeWire RT"
    }
}

impl Drop for FluxPulseAsync {
    fn drop(&mut self) {
        unsafe {
            (self.f.ml_lock)(self.ml);
            (self.f.st_set_write_cb)(self.stream, None, ptr::null_mut());
            (self.f.st_set_underflow_cb)(self.stream, None, ptr::null_mut());
            (self.f.st_set_state_cb)(self.stream, None, ptr::null_mut());
            let _ = (self.f.st_disconnect)(self.stream);
            (self.f.st_unref)(self.stream);
            (self.f.ctx_set_state_cb)(self.ctx, None, ptr::null_mut());
            (self.f.ctx_disconnect)(self.ctx);
            (self.f.ctx_unref)(self.ctx);
            (self.f.ml_unlock)(self.ml);
            (self.f.ml_stop)(self.ml);
            (self.f.ml_free)(self.ml);
            drop(Box::from_raw(self.etat_cb));
        }
    }
}

/// Flux cadencé silencieux pour les tests automatiques, captures hors écran ou postes sans serveur audio.
struct FluxSilencieux {
    arret: Arc<AtomicBool>,
    en_pause: Arc<AtomicBool>,
    fil: Option<JoinHandle<()>>,
}

impl FluxSilencieux {
    fn demarrer(fs: u32, callback: CallbackAudio) -> Self {
        let arret = Arc::new(AtomicBool::new(false));
        let en_pause = Arc::new(AtomicBool::new(false));
        let arret_t = Arc::clone(&arret);
        let pause_t = Arc::clone(&en_pause);
        let fs = fs.max(8_000);

        let fil = thread::Builder::new()
            .name("binamp-audio-sil".into())
            .spawn(move || {
                let mut bloc = vec![0.0_f32; 512 * 2];
                let pas = Duration::from_secs_f64(512.0 / fs as f64);
                let mut echeance = Instant::now();
                while !arret_t.load(Ordering::Relaxed) {
                    if pause_t.load(Ordering::Relaxed) {
                        thread::sleep(Duration::from_millis(12));
                        echeance = Instant::now();
                        continue;
                    }
                    callback(&mut bloc);
                    echeance += pas;
                    let maintenant = Instant::now();
                    if echeance > maintenant {
                        thread::sleep(echeance - maintenant);
                    } else if maintenant.duration_since(echeance) > Duration::from_millis(100) {
                        echeance = maintenant;
                    }
                }
            })
            .ok();

        Self {
            arret,
            en_pause,
            fil,
        }
    }
}

impl FluxSortie for FluxSilencieux {
    fn vider(&self) {}

    fn pauser(&self, en_pause: bool) {
        self.en_pause.store(en_pause, Ordering::Relaxed);
    }

    fn underflows(&self) -> u64 {
        0
    }

    fn nom(&self) -> &'static str {
        "Silencieux (repli)"
    }
}

impl Drop for FluxSilencieux {
    fn drop(&mut self) {
        self.arret.store(true, Ordering::Relaxed);
        if let Some(h) = self.fil.take() {
            let _ = h.join();
        }
    }
}
