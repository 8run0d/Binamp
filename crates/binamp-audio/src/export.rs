//! Export et conversion audio (piste unique ou playlist complète), incluant l'extraction
//! de la piste son des fichiers vidéo et l'application optionnelle de la chaîne DSP (Rack FX).
//!
//! - `WAV 16 bits` et `WAV 24 bits` : encodage natif pur Rust (aucune dépendance externe).
//! - `FLAC`, `MP3`, `OGG`, `OPUS`, `M4A` : encodage en flux continu via `ffmpeg` (`pipe:0`).

use crate::decodeur::{trouver_ffmpeg, DecodeurAudio};
use crate::dsp::{ChaineDsp, ReglageEffets, ReglageEq};
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

/// Format de sortie pris en charge par « Enregistrer sous… » et « Exporter la playlist ».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FormatExportAudio {
    #[default]
    Flac,
    Wav16,
    Wav24,
    Mp3,
    Ogg,
    Opus,
    M4a,
}

impl FormatExportAudio {
    pub const TOUS: [Self; 7] = [
        Self::Flac,
        Self::Wav16,
        Self::Wav24,
        Self::Mp3,
        Self::Ogg,
        Self::Opus,
        Self::M4a,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Flac => "FLAC",
            Self::Wav16 => "WAV 16b",
            Self::Wav24 => "WAV 24b",
            Self::Mp3 => "MP3 320k",
            Self::Ogg => "OGG",
            Self::Opus => "OPUS",
            Self::M4a => "M4A",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Flac => "Sans perte compressé (ffmpeg)",
            Self::Wav16 => "PCM 16 bits natif (sans dépendance)",
            Self::Wav24 => "PCM 24 bits studio natif (sans dépendance)",
            Self::Mp3 => "MP3 320 kbps stéréo (ffmpeg)",
            Self::Ogg => "OGG Vorbis qualité 7 (ffmpeg)",
            Self::Opus => "OPUS 192 kbps transparent (ffmpeg)",
            Self::M4a => "AAC 256 kbps dans conteneur M4A (ffmpeg)",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Flac => "flac",
            Self::Wav16 | Self::Wav24 => "wav",
            Self::Mp3 => "mp3",
            Self::Ogg => "ogg",
            Self::Opus => "opus",
            Self::M4a => "m4a",
        }
    }

    pub fn requiert_ffmpeg(self) -> bool {
        !matches!(self, Self::Wav16 | Self::Wav24)
    }

    pub fn disponible(self) -> bool {
        !self.requiert_ffmpeg() || trouver_ffmpeg().is_some()
    }
}

/// Options de conversion pour un export audio.
#[derive(Clone, Debug, Default)]
pub struct OptionsExport {
    pub format: FormatExportAudio,
    pub appliquer_fx: bool,
    pub eq: ReglageEq,
    pub effets: ReglageEffets,
}

/// Nettoie un titre de piste pour former un nom de fichier sûr sous Linux et Windows.
pub fn nom_fichier_export(index: Option<usize>, base: &str, format: FormatExportAudio) -> String {
    let propre: String = base
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => ' ',
            _ => c,
        })
        .collect();
    let racine = if propre.trim().is_empty() {
        "piste".to_string()
    } else {
        propre.trim().to_string()
    };
    let ext = format.extension();
    match index {
        Some(i) => format!("{:02} - {racine}.{ext}", i + 1),
        None => format!("{racine}.{ext}"),
    }
}

/// Exporte ou convertit une piste audio (ou la piste son d'un fichier vidéo) vers `destination`.
/// Appelle `sur_progres(0.0..=1.0)` au fil du traitement et s'interrompt dès que `annule` vaut `true`.
pub fn exporter_piste(
    source: &Path,
    destination: &Path,
    opts: &OptionsExport,
    annule: &AtomicBool,
    mut sur_progres: impl FnMut(f32),
) -> Result<(), String> {
    if annule.load(Ordering::Relaxed) {
        return Err("Export annulé".into());
    }
    let mut dec = DecodeurAudio::ouvrir(source)
        .map_err(|e| format!("Impossible d'ouvrir {} : {e}", source.display()))?;
    let infos = dec.infos().clone();
    let fs = infos.frequence_hz.max(8_000);
    let trames_estimees = if infos.duree_sec > 0.1 {
        (infos.duree_sec * fs as f64) as u64
    } else {
        0
    };

    let mut dsp = if opts.appliquer_fx {
        let mut d = ChaineDsp::nouvelle(fs);
        d.regler_volume(1.0);
        d.regler_balance(0.0);
        d.regler_muet(false);
        d.appliquer_eq(opts.eq.clone());
        d.appliquer_effets(opts.effets.clone());
        // Pré-stabiliser les rampes wet/dry sur du silence pour que l'export démarre au niveau nominal
        let mut amorce = vec![0.0_f32; (fs as usize / 10).max(512) * 2];
        d.traiter_stereo(&mut amorce);
        Some(d)
    } else {
        None
    };

    if let Some(parent) = destination.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }

    match opts.format {
        FormatExportAudio::Wav16 => exporter_wav(
            &mut dec,
            dsp.as_mut(),
            destination,
            fs,
            16,
            trames_estimees,
            annule,
            &mut sur_progres,
        ),
        FormatExportAudio::Wav24 => exporter_wav(
            &mut dec,
            dsp.as_mut(),
            destination,
            fs,
            24,
            trames_estimees,
            annule,
            &mut sur_progres,
        ),
        format => exporter_via_ffmpeg(
            &mut dec,
            dsp.as_mut(),
            destination,
            fs,
            format,
            trames_estimees,
            annule,
            &mut sur_progres,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn exporter_wav(
    dec: &mut DecodeurAudio,
    mut dsp: Option<&mut ChaineDsp>,
    destination: &Path,
    fs: u32,
    bits: u16,
    trames_estimees: u64,
    annule: &AtomicBool,
    sur_progres: &mut impl FnMut(f32),
) -> Result<(), String> {
    let fichier = File::create(destination)
        .map_err(|e| format!("Création de {} impossible : {e}", destination.display()))?;
    let mut w = BufWriter::with_capacity(128 * 1024, fichier);

    // En-tête RIFF WAVE provisoire (44 octets), mis à jour en fin d'écriture
    ecrire_entete_wav(&mut w, fs, bits, 0).map_err(|e| format!("Écriture en-tête WAV : {e}"))?;

    let mut paquet = Vec::with_capacity(8192);
    let mut octets_donnees: u64 = 0;
    let mut trames_lues: u64 = 0;
    let mut dernier_pct = -1i32;

    while let Some(n) = dec
        .lire_paquet_stereo(&mut paquet)
        .map_err(|e| format!("Erreur de décodage : {e}"))?
    {
        if annule.load(Ordering::Relaxed) {
            drop(w);
            let _ = std::fs::remove_file(destination);
            return Err("Export annulé".into());
        }
        if n == 0 {
            continue;
        }
        let tranche = &mut paquet[..n];
        if let Some(ref mut d) = dsp {
            d.traiter_stereo(tranche);
        }

        if bits == 16 {
            for &s in tranche.iter() {
                let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
                w.write_all(&v.to_le_bytes())
                    .map_err(|e| format!("Écriture WAV : {e}"))?;
            }
            octets_donnees += (n * 2) as u64;
        } else {
            for &s in tranche.iter() {
                let v = (s.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32;
                let le = v.to_le_bytes();
                w.write_all(&le[..3])
                    .map_err(|e| format!("Écriture WAV : {e}"))?;
            }
            octets_donnees += (n * 3) as u64;
        }

        trames_lues += (n / 2) as u64;
        if trames_estimees > 0 {
            let p = (trames_lues as f32 / trames_estimees as f32).clamp(0.0, 0.99);
            let pct = (p * 100.0) as i32;
            if pct != dernier_pct {
                dernier_pct = pct;
                sur_progres(p);
            }
        }
    }

    w.flush().map_err(|e| format!("Flush WAV : {e}"))?;
    let mut f = w.into_inner().map_err(|e| format!("Fermeture WAV : {e}"))?;
    f.seek(SeekFrom::Start(0))
        .map_err(|e| format!("Seek WAV : {e}"))?;
    let taille_u32 = octets_donnees.min(u32::MAX as u64 - 36) as u32;
    ecrire_entete_wav(&mut f, fs, bits, taille_u32)
        .map_err(|e| format!("Mise à jour en-tête WAV : {e}"))?;
    sur_progres(1.0);
    Ok(())
}

fn ecrire_entete_wav(w: &mut impl Write, fs: u32, bits: u16, taille_donnees: u32) -> std::io::Result<()> {
    let canaux: u16 = 2;
    let align_bloc = canaux * (bits / 8);
    let debit = fs * align_bloc as u32;
    let taille_riff = 36u32.saturating_add(taille_donnees);
    w.write_all(b"RIFF")?;
    w.write_all(&taille_riff.to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16_u32.to_le_bytes())?;
    w.write_all(&1_u16.to_le_bytes())?; // PCM linéaire
    w.write_all(&canaux.to_le_bytes())?;
    w.write_all(&fs.to_le_bytes())?;
    w.write_all(&debit.to_le_bytes())?;
    w.write_all(&align_bloc.to_le_bytes())?;
    w.write_all(&bits.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&taille_donnees.to_le_bytes())?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn exporter_via_ffmpeg(
    dec: &mut DecodeurAudio,
    mut dsp: Option<&mut ChaineDsp>,
    destination: &Path,
    fs: u32,
    format: FormatExportAudio,
    trames_estimees: u64,
    annule: &AtomicBool,
    sur_progres: &mut impl FnMut(f32),
) -> Result<(), String> {
    let ffmpeg = trouver_ffmpeg().ok_or_else(|| {
        format!(
            "ffmpeg est requis pour exporter en {} (utilisez WAV 16/24 bits sans dépendance, ou installez ffmpeg)",
            format.etiquette()
        )
    })?;

    let mut cmd = Command::new(ffmpeg);
    cmd.args([
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "f32le",
        "-ar",
        &fs.to_string(),
        "-ac",
        "2",
        "-i",
        "pipe:0",
    ]);

    match format {
        FormatExportAudio::Flac => {
            cmd.args(["-c:a", "flac", "-compression_level", "5"]);
        }
        FormatExportAudio::Mp3 => {
            cmd.args(["-c:a", "libmp3lame", "-b:a", "320k"]);
        }
        FormatExportAudio::Ogg => {
            cmd.args(["-c:a", "libvorbis", "-q:a", "7"]);
        }
        FormatExportAudio::Opus => {
            cmd.args(["-c:a", "libopus", "-b:a", "192k"]);
        }
        FormatExportAudio::M4a => {
            cmd.args(["-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart"]);
        }
        FormatExportAudio::Wav16 | FormatExportAudio::Wav24 => {}
    }

    cmd.arg(destination)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }

    let mut enfant = cmd
        .spawn()
        .map_err(|e| format!("Lancement ffmpeg impossible : {e}"))?;
    let mut stdin = enfant
        .stdin
        .take()
        .ok_or_else(|| "Entrée ffmpeg indisponible".to_string())?;

    let mut paquet = Vec::with_capacity(8192);
    let mut octets = Vec::with_capacity(8192 * 4);
    let mut trames_lues: u64 = 0;
    let mut dernier_pct = -1i32;

    while let Some(n) = dec
        .lire_paquet_stereo(&mut paquet)
        .map_err(|e| format!("Erreur de décodage : {e}"))?
    {
        if annule.load(Ordering::Relaxed) {
            drop(stdin);
            let _ = enfant.kill();
            let _ = enfant.wait();
            let _ = std::fs::remove_file(destination);
            return Err("Export annulé".into());
        }
        if n == 0 {
            continue;
        }
        let tranche = &mut paquet[..n];
        if let Some(ref mut d) = dsp {
            d.traiter_stereo(tranche);
        }
        octets.clear();
        octets.reserve(n * 4);
        for &s in tranche.iter() {
            octets.extend_from_slice(&s.clamp(-1.0, 1.0).to_le_bytes());
        }
        if let Err(e) = stdin.write_all(&octets) {
            drop(stdin);
            let _ = enfant.kill();
            let _ = enfant.wait();
            return Err(format!("Écriture vers ffmpeg interrompue : {e}"));
        }
        trames_lues += (n / 2) as u64;
        if trames_estimees > 0 {
            let p = (trames_lues as f32 / trames_estimees as f32).clamp(0.0, 0.99);
            let pct = (p * 100.0) as i32;
            if pct != dernier_pct {
                dernier_pct = pct;
                sur_progres(p);
            }
        }
    }

    drop(stdin);
    let sortie = enfant
        .wait_with_output()
        .map_err(|e| format!("Attente ffmpeg : {e}"))?;
    if !sortie.status.success() {
        let msg = String::from_utf8_lossy(&sortie.stderr).trim().to_string();
        return Err(if msg.is_empty() {
            format!("ffmpeg a échoué (code {:?})", sortie.status.code())
        } else {
            format!("ffmpeg : {msg}")
        });
    }
    sur_progres(1.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nom_fichier_export_nettoie_caracteres_interdits() {
        assert_eq!(
            nom_fichier_export(Some(0), "Artiste / Titre: Live?", FormatExportAudio::Flac),
            "01 - Artiste _ Titre_ Live_.flac"
        );
        assert_eq!(
            nom_fichier_export(None, "Concert 2026", FormatExportAudio::Wav24),
            "Concert 2026.wav"
        );
    }

    #[test]
    fn export_wav_natif_et_conversion_video_vers_flac() {
        let dir = std::env::temp_dir().join(format!("binamp-export-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);

        // Générer un WAV source 48 kHz 0,25 s
        let src = dir.join("source.wav");
        {
            let mut f = File::create(&src).unwrap();
            let n_trames = 12_000usize;
            ecrire_entete_wav(&mut f, 48_000, 16, (n_trames * 4) as u32).unwrap();
            for i in 0..n_trames {
                let s = (0.5 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 48_000.0).sin()
                    * 32767.0) as i16;
                f.write_all(&s.to_le_bytes()).unwrap();
                f.write_all(&s.to_le_bytes()).unwrap();
            }
        }

        // 1. Export WAV 24 bits natif
        let dst_wav = dir.join("sortie_24.wav");
        let annule = AtomicBool::new(false);
        let opts = OptionsExport {
            format: FormatExportAudio::Wav24,
            appliquer_fx: false,
            ..OptionsExport::default()
        };
        let mut dernier = 0.0_f32;
        exporter_piste(&src, &dst_wav, &opts, &annule, |p| dernier = p)
            .expect("Export WAV 24 bits doit réussir");
        assert!((dernier - 1.0).abs() < 1e-4);
        let dec = DecodeurAudio::ouvrir(&dst_wav).expect("WAV 24 bits relu par DecodeurAudio");
        assert_eq!(dec.infos().frequence_hz, 48_000);
        assert_eq!(dec.infos().bits_par_echantillon, Some(24));

        // 2. Si ffmpeg est disponible : export FLAC
        if trouver_ffmpeg().is_some() {
            let dst_flac = dir.join("sortie.flac");
            let opts_f = OptionsExport {
                format: FormatExportAudio::Flac,
                appliquer_fx: false,
                ..OptionsExport::default()
            };
            exporter_piste(&src, &dst_flac, &opts_f, &annule, |_| {})
                .expect("Export FLAC via ffmpeg doit réussir");
            let dec_f = DecodeurAudio::ouvrir(&dst_flac).expect("FLAC relu par DecodeurAudio");
            assert_eq!(dec_f.infos().codec, "FLAC");
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}
