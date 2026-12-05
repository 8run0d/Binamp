//! Décodeur audio natif Windows via Media Foundation (`IMFSourceReader`).
//! Permet de lire le son des fichiers vidéo (MP4, M4V, MOV, WMV, AVI, MKV...)
//! directement sous Windows sans aucune dépendance externe (`ffmpeg` non requis).

#![cfg(windows)]

use crate::decodeur::{downmixer_trame_vers_stereo, ErreurDecodeur, InfosFlux};
use std::mem::ManuallyDrop;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use windows::core::{GUID, PCWSTR};
use windows::Win32::Media::MediaFoundation::{
    IMFSourceReader, MFAudioFormat_Float, MFCreateMediaType, MFCreateSourceReaderFromURL,
    MFMediaType_Audio, MFShutdown, MFStartup, MFSTARTUP_NOSOCKET, MF_MT_AUDIO_NUM_CHANNELS,
    MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MF_PD_DURATION,
    MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READER_ALL_STREAMS,
    MF_SOURCE_READER_FIRST_AUDIO_STREAM, MF_SOURCE_READER_MEDIASOURCE, MF_VERSION,
};
use windows::Win32::System::Com::StructuredStorage::{
    PropVariantClear, PropVariantToUInt64, PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0,
    PROPVARIANT_0_0_0,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::Variant::VT_I8;

const FLUX_TOUS: u32 = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
const FLUX_AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
const FLUX_SOURCE: u32 = MF_SOURCE_READER_MEDIASOURCE.0 as u32;

pub struct MfAudio {
    chemin: PathBuf,
    lecteur: IMFSourceReader,
    canaux: u16,
    frequence_hz: u32,
}

// `IMFSourceReader` est initialisé en MTA (`COINIT_MULTITHREADED`) et détenu exclusivement par un seul fil.
unsafe impl Send for MfAudio {}

impl MfAudio {
    pub fn ouvrir(chemin: &Path) -> Result<(Self, InfosFlux), ErreurDecodeur> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET)
                .map_err(|e| ErreurDecodeur::Ouverture(format!("MFStartup : {e}")))?;

            let mut wide: Vec<u16> = chemin.as_os_str().encode_wide().collect();
            wide.push(0);

            let lecteur = match MFCreateSourceReaderFromURL(PCWSTR(wide.as_ptr()), None) {
                Ok(r) => r,
                Err(e) => {
                    let _ = MFShutdown();
                    return Err(ErreurDecodeur::Ouverture(format!("Media Foundation : {e}")));
                }
            };

            let config = (|| -> Result<(u32, u16, f64), ErreurDecodeur> {
                lecteur
                    .SetStreamSelection(FLUX_TOUS, false)
                    .map_err(|e| ErreurDecodeur::Codec(format!("SetStreamSelection(all) : {e}")))?;
                if lecteur.SetStreamSelection(FLUX_AUDIO, true).is_err() {
                    return Err(ErreurDecodeur::AucunePiste);
                }

                let type_sortie = MFCreateMediaType()
                    .map_err(|e| ErreurDecodeur::Codec(format!("MFCreateMediaType : {e}")))?;
                type_sortie
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                    .map_err(|e| ErreurDecodeur::Codec(format!("MF_MT_MAJOR_TYPE : {e}")))?;
                type_sortie
                    .SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)
                    .map_err(|e| ErreurDecodeur::Codec(format!("MF_MT_SUBTYPE : {e}")))?;
                lecteur
                    .SetCurrentMediaType(FLUX_AUDIO, None, &type_sortie)
                    .map_err(|e| ErreurDecodeur::Codec(format!("SetCurrentMediaType audio : {e}")))?;

                let type_reel = lecteur
                    .GetCurrentMediaType(FLUX_AUDIO)
                    .map_err(|e| ErreurDecodeur::Codec(format!("GetCurrentMediaType audio : {e}")))?;
                let fs = type_reel
                    .GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)
                    .unwrap_or(48_000)
                    .max(8_000);
                let canaux = type_reel
                    .GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)
                    .unwrap_or(2)
                    .clamp(1, 8) as u16;

                let duree_sec = lecteur
                    .GetPresentationAttribute(FLUX_SOURCE, &MF_PD_DURATION)
                    .ok()
                    .map(|mut pv| {
                        let v = PropVariantToUInt64(&pv).unwrap_or(0);
                        let _ = PropVariantClear(&mut pv);
                        v as f64 / 10_000_000.0
                    })
                    .unwrap_or(0.0);

                Ok((fs, canaux, duree_sec))
            })();

            let (frequence_hz, canaux, duree_sec) = match config {
                Ok(v) => v,
                Err(err) => {
                    drop(lecteur);
                    let _ = MFShutdown();
                    return Err(err);
                }
            };

            let ext = chemin
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_uppercase())
                .unwrap_or_else(|| "MÉDIA".into());

            let infos = InfosFlux {
                codec: format!("{ext} · WINDOWS"),
                frequence_hz,
                canaux,
                bits_par_echantillon: Some(32),
                debit_kbps: None,
                duree_sec,
            };

            Ok((
                Self {
                    chemin: chemin.to_path_buf(),
                    lecteur,
                    canaux,
                    frequence_hz,
                },
                infos,
            ))
        }
    }

    pub fn frequence_hz(&self) -> u32 {
        self.frequence_hz
    }

    pub fn aller_a(&mut self, secondes: f64) -> Result<(), ErreurDecodeur> {
        let tenter = |lecteur: &IMFSourceReader, sec: f64| -> Result<(), ErreurDecodeur> {
            unsafe {
                // Purger l'état interne du décodeur audio avant repositionnement (essentiel après EOF ou sur MP4 fragmenté)
                let _ = lecteur.Flush(FLUX_AUDIO);
                let hns = (sec.max(0.0) * 10_000_000.0) as i64;
                let pv = PROPVARIANT {
                    Anonymous: PROPVARIANT_0 {
                        Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
                            vt: VT_I8,
                            wReserved1: 0,
                            wReserved2: 0,
                            wReserved3: 0,
                            Anonymous: PROPVARIANT_0_0_0 { hVal: hns },
                        }),
                    },
                };
                let guid_nul = GUID::zeroed();
                lecteur
                    .SetCurrentPosition(&guid_nul, &pv)
                    .map_err(|e| ErreurDecodeur::Decodage(format!("Seek MF audio : {e}")))
            }
        };

        if tenter(&self.lecteur, secondes).is_ok() {
            return Ok(());
        }

        // Repli : réouvrir le lecteur Media Foundation si le reader courant s'est bloqué sur un fragment ou un EOF
        let (nouveau, _) = Self::ouvrir(&self.chemin)?;
        *self = nouveau;
        tenter(&self.lecteur, secondes)
    }

    pub fn lire_paquet(&mut self, sortie: &mut Vec<f32>) -> Result<Option<(usize, Option<f64>)>, ErreurDecodeur> {
        unsafe {
            loop {
                let mut flags = 0u32;
                let mut ts = 0i64;
                let mut sample = None;
                self.lecteur
                    .ReadSample(
                        FLUX_AUDIO,
                        0,
                        None,
                        Some(&mut flags),
                        Some(&mut ts),
                        Some(&mut sample),
                    )
                    .map_err(|e| ErreurDecodeur::Decodage(format!("ReadSample MF audio : {e}")))?;

                if (flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 as u32)) != 0 {
                    return Ok(None);
                }
                let Some(s) = sample else {
                    continue;
                };

                let buf = s
                    .ConvertToContiguousBuffer()
                    .map_err(|e| ErreurDecodeur::Decodage(format!("Buffer MF audio : {e}")))?;
                let mut ptr: *mut u8 = std::ptr::null_mut();
                let mut len = 0u32;
                buf.Lock(&mut ptr, None, Some(&mut len))
                    .map_err(|e| ErreurDecodeur::Decodage(format!("Lock MF audio : {e}")))?;

                let octets = std::slice::from_raw_parts(ptr, len as usize);
                let nb_floats = octets.len() / 4;
                let canaux = (self.canaux as usize).max(1);
                let nb_trames = nb_floats / canaux;
                sortie.reserve(nb_trames * 2);

                if canaux == 2 {
                    for chunk in octets.chunks_exact(4) {
                        sortie.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
                    }
                } else if canaux == 1 {
                    for chunk in octets.chunks_exact(4) {
                        let v = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                        sortie.push(v);
                        sortie.push(v);
                    }
                } else {
                    let mut trame = [0.0_f32; 8];
                    let n_c = canaux.min(8);
                    for t in 0..nb_trames {
                        let base = t * canaux * 4;
                        for c in 0..n_c {
                            let off = base + c * 4;
                            trame[c] = f32::from_le_bytes([
                                octets[off],
                                octets[off + 1],
                                octets[off + 2],
                                octets[off + 3],
                            ]);
                        }
                        let (g, d) = downmixer_trame_vers_stereo(&trame[..n_c]);
                        sortie.push(g);
                        sortie.push(d);
                    }
                }

                let _ = buf.Unlock();
                if !sortie.is_empty() {
                    let pts = (ts >= 0).then(|| ts as f64 / 10_000_000.0);
                    return Ok(Some((sortie.len(), pts)));
                }
            }
        }
    }
}

impl Drop for MfAudio {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mf_audio_decode_si_fourni() {
        let Ok(chemin) = std::env::var("BINAMP_TEST_VIDEO") else {
            return;
        };
        let (mut mf, infos) = MfAudio::ouvrir(Path::new(&chemin))
            .expect("Media Foundation doit décoder la piste audio");
        assert!(infos.frequence_hz >= 8_000);
        let mut buf = Vec::new();
        let res = mf.lire_paquet(&mut buf).expect("Lecture paquet audio MF");
        assert!(res.is_some());
        assert!(!buf.is_empty());
    }
}
