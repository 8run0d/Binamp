//! Décodeur multi-formats sur Symphonia (FLAC, MP3, OGG/Vorbis, WAV, AAC/M4A, ALAC, AIFF).

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{compiler_fence, AtomicU8, Ordering};
use symphonia::core::audio::{AudioBufferRef, SampleBuffer};
use symphonia::core::codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErreurDecodeur {
    #[error("impossible d'ouvrir le fichier : {0}")]
    Ouverture(String),
    #[error("format audio non reconnu : {0}")]
    Format(String),
    #[error("aucune piste audio trouvée")]
    AucunePiste,
    #[error("décodeur indisponible : {0}")]
    Codec(String),
    #[error("erreur de décodage : {0}")]
    Decodage(String),
}

/// Stratégie de sélection du moteur de décodage audio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreferenceDecodeur {
    /// Symphonia intégré pour l'audio pur, Media Foundation (Windows) / FFmpeg en repli et vidéo.
    #[default]
    Automatique,
    /// Décodeur intégré Symphonia seul (FLAC, MP3, WAV, OGG/Vorbis, AAC/M4A, ALAC, AIFF).
    SymphoniaSeul,
    /// Privilégie FFmpeg (si détecté) pour tous les conteneurs (Opus, AC-3, DTS, WMA, MKV, WebM…).
    FfmpegPrioritaire,
}

impl PreferenceDecodeur {
    pub const TOUS: [Self; 3] = [Self::Automatique, Self::SymphoniaSeul, Self::FfmpegPrioritaire];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Automatique => "AUTO",
            Self::SymphoniaSeul => "SYMPHONIA",
            Self::FfmpegPrioritaire => "FFMPEG",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Automatique => "Symphonia natif + repli système/FFmpeg",
            Self::SymphoniaSeul => "100 % intégré Rust (aucun outil externe)",
            Self::FfmpegPrioritaire => "FFmpeg prioritaire (Opus, AC-3, DTS, MKV…)",
        }
    }
}

/// Préférences globales de décodage audio (synchronisées avec les réglages Système).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigCodecs {
    pub preference: PreferenceDecodeur,
    pub autoriser_video: bool,
    pub gapless: bool,
}

impl Default for ConfigCodecs {
    fn default() -> Self {
        Self {
            preference: PreferenceDecodeur::Automatique,
            autoriser_video: true,
            gapless: true,
        }
    }
}

// Encodage compact sur 1 octet : bits 0..1 = preference, bit 2 = autoriser_video, bit 3 = gapless.
static CONFIG_CODECS_BITS: AtomicU8 = AtomicU8::new(0b1100);

pub fn appliquer_config_codecs(cfg: ConfigCodecs) {
    let pref = match cfg.preference {
        PreferenceDecodeur::Automatique => 0u8,
        PreferenceDecodeur::SymphoniaSeul => 1u8,
        PreferenceDecodeur::FfmpegPrioritaire => 2u8,
    };
    let bits = pref | ((cfg.autoriser_video as u8) << 2) | ((cfg.gapless as u8) << 3);
    CONFIG_CODECS_BITS.store(bits, Ordering::Relaxed);
}

pub fn config_codecs_courante() -> ConfigCodecs {
    let bits = CONFIG_CODECS_BITS.load(Ordering::Relaxed);
    let preference = match bits & 0b11 {
        1 => PreferenceDecodeur::SymphoniaSeul,
        2 => PreferenceDecodeur::FfmpegPrioritaire,
        _ => PreferenceDecodeur::Automatique,
    };
    ConfigCodecs {
        preference,
        autoriser_video: (bits & 0b0100) != 0,
        gapless: (bits & 0b1000) != 0,
    }
}

/// Informations techniques d'un flux audio ouvert.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InfosFlux {
    pub codec: String,
    pub frequence_hz: u32,
    pub canaux: u16,
    pub bits_par_echantillon: Option<u32>,
    pub debit_kbps: Option<u32>,
    pub duree_sec: f64,
}

/// Écrase les octets d'un tampon par des zéros puis libère sa mémoire.
pub fn effacer_octets(buf: &mut Vec<u8>) {
    for octet in buf.iter_mut() {
        unsafe {
            std::ptr::write_volatile(octet, 0);
        }
    }
    for libre in buf.spare_capacity_mut() {
        unsafe {
            std::ptr::write_volatile(libre.as_mut_ptr(), 0);
        }
    }
    compiler_fence(Ordering::SeqCst);
    buf.clear();
    buf.shrink_to_fit();
}

/// Source audio en mémoire effacée automatiquement à sa libération.
struct SourceMemoire {
    curseur: Cursor<Vec<u8>>,
}

impl SourceMemoire {
    fn nouvelle(octets: Vec<u8>) -> Self {
        Self {
            curseur: Cursor::new(octets),
        }
    }
}

impl Read for SourceMemoire {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.curseur.read(buf)
    }
}

impl Seek for SourceMemoire {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.curseur.seek(pos)
    }
}

impl MediaSource for SourceMemoire {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.curseur.get_ref().len() as u64)
    }
}

impl Drop for SourceMemoire {
    fn drop(&mut self) {
        effacer_octets(self.curseur.get_mut());
    }
}

/// Cherche un outil `ffmpeg` ou `ffprobe` à côté de l'exécutable, dans `PATH` et aux emplacements Windows courants.
pub fn trouver_outil_video(nom: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    let bin = format!("{nom}.exe");
    #[cfg(not(windows))]
    let bin = nom.to_string();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let cand = dir.join(&bin);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let cand = dir.join(&bin);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let winget = PathBuf::from(&local).join("Microsoft").join("WinGet").join("Links").join(&bin);
            if winget.is_file() {
                return Some(winget);
            }
        }
        for d in [r"C:\ffmpeg\bin", r"C:\Program Files\ffmpeg\bin", r"C:\ProgramData\chocolatey\bin"] {
            let cand = Path::new(d).join(&bin);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

pub fn trouver_ffmpeg() -> Option<PathBuf> {
    trouver_outil_video("ffmpeg")
}

pub fn trouver_ffprobe() -> Option<PathBuf> {
    trouver_outil_video("ffprobe")
}

/// Décodeur audio de repli via `ffmpeg` (lit la piste son de tous les conteneurs : MP4, MKV, AVI, WebM, MOV, WMV, TS…).
struct FfmpegAudio {
    ffmpeg: PathBuf,
    chemin: PathBuf,
    frequence_hz: u32,
    enfant: Option<Child>,
    stdout: Option<ChildStdout>,
    tampon_octets: Vec<u8>,
    reliquat: [u8; 8],
    nb_reliquat: usize,
    premier_bloc: Option<Vec<f32>>,
}

impl FfmpegAudio {
    fn ouvrir(chemin: &Path) -> Result<(Self, InfosFlux), ErreurDecodeur> {
        Self::ouvrir_a(chemin, 48_000, 0.0)
    }

    fn ouvrir_a(
        chemin: &Path,
        frequence_hz: u32,
        depart_sec: f64,
    ) -> Result<(Self, InfosFlux), ErreurDecodeur> {
        let ffmpeg = trouver_ffmpeg()
            .ok_or_else(|| ErreurDecodeur::Codec("ffmpeg introuvable pour ce conteneur".into()))?;
        let fs = frequence_hz.clamp(8_000, 192_000);
        let duree_sec = sonder_duree_ffprobe(chemin)
            .or_else(|| sonder_duree_ffmpeg(&ffmpeg, chemin))
            .unwrap_or(0.0);
        let ext = chemin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_uppercase())
            .unwrap_or_else(|| "AUDIO".into());
        let mut s = Self {
            ffmpeg,
            chemin: chemin.to_path_buf(),
            frequence_hz: fs,
            enfant: None,
            stdout: None,
            tampon_octets: vec![0u8; 4096 * 2 * 4],
            reliquat: [0u8; 8],
            nb_reliquat: 0,
            premier_bloc: None,
        };
        s.aller_a(depart_sec)?;
        // Vérifier que le conteneur possède réellement une piste audio décodable
        if s.premier_bloc.as_ref().is_none_or(|b| b.is_empty()) {
            s.arreter();
            return Err(ErreurDecodeur::AucunePiste);
        }
        let infos = InfosFlux {
            codec: format!("{ext} · FFMPEG"),
            frequence_hz: fs,
            canaux: 2,
            bits_par_echantillon: Some(32),
            debit_kbps: None,
            duree_sec,
        };
        Ok((s, infos))
    }

    fn frequence_hz(&self) -> u32 {
        self.frequence_hz
    }

    fn arreter(&mut self) {
        self.stdout = None;
        self.premier_bloc = None;
        self.nb_reliquat = 0;
        if let Some(mut c) = self.enfant.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn lancer_a(&mut self, secondes: f64, seek_apres_entree: bool) -> Result<(), ErreurDecodeur> {
        self.arreter();
        let mut cmd = Command::new(&self.ffmpeg);
        cmd.args(["-nostdin", "-hide_banner", "-loglevel", "error"]);
        let a_seek = secondes > 0.05;
        if a_seek && !seek_apres_entree {
            cmd.args(["-ss", &format!("{secondes:.3}")]);
        }
        cmd.arg("-i").arg(&self.chemin);
        if a_seek && seek_apres_entree {
            cmd.args(["-ss", &format!("{secondes:.3}")]);
        }
        let fs_str = self.frequence_hz.to_string();
        cmd.args([
            "-map",
            "0:a:0",
            "-vn",
            "-sn",
            "-dn",
            "-f",
            "f32le",
            "-ac",
            "2",
            "-ar",
            &fs_str,
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| ErreurDecodeur::Ouverture(format!("ffmpeg audio : {e}")))?;
        let out = child
            .stdout
            .take()
            .ok_or_else(|| ErreurDecodeur::Ouverture("stdout ffmpeg indisponible".into()))?;
        self.enfant = Some(child);
        self.stdout = Some(out);
        Ok(())
    }

    /// Positionne `ffmpeg` à `secondes` et amorce immédiatement le premier bloc audio.
    /// Si le seek rapide avant `-i` échoue ou renvoie un flux vide (MP4 fragmenté Twitter/X,
    /// edit-list ou timestamps décalés), bascule automatiquement sur le seek exact après `-i`.
    fn aller_a(&mut self, secondes: f64) -> Result<(), ErreurDecodeur> {
        let cible = secondes.max(0.0);
        self.lancer_a(cible, false)?;
        let mut amorce = Vec::new();
        if let Ok(Some(_)) = self.lire_paquet(&mut amorce) {
            if !amorce.is_empty() {
                self.premier_bloc = Some(amorce);
                return Ok(());
            }
        }
        if cible > 0.05 {
            // Repli exact : décodage depuis l'entrée puis coupe à la position voulue
            self.lancer_a(cible, true)?;
            amorce.clear();
            if let Ok(Some(_)) = self.lire_paquet(&mut amorce) {
                if !amorce.is_empty() {
                    self.premier_bloc = Some(amorce);
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    fn lire_paquet(&mut self, sortie: &mut Vec<f32>) -> Result<Option<usize>, ErreurDecodeur> {
        sortie.clear();
        if let Some(amorce) = self.premier_bloc.take() {
            *sortie = amorce;
            return Ok(Some(sortie.len()));
        }
        let Some(ref mut out) = self.stdout else {
            return Ok(None);
        };
        lire_bloc_f32le_aligne(
            out,
            &mut self.tampon_octets,
            &mut self.reliquat,
            &mut self.nb_reliquat,
            sortie,
        )
    }
}

/// Lit depuis un flux d'octets un bloc de trames stéréo `f32le` (8 octets par trame)
/// en conservant le reliquat `total % 8` entre deux appels pour ne jamais désaligner le flux.
fn lire_bloc_f32le_aligne(
    lecteur: &mut impl Read,
    tampon: &mut [u8],
    reliquat: &mut [u8; 8],
    nb_reliquat: &mut usize,
    sortie: &mut Vec<f32>,
) -> Result<Option<usize>, ErreurDecodeur> {
    let mut total = *nb_reliquat;
    if total > 0 {
        tampon[..total].copy_from_slice(&reliquat[..total]);
        *nb_reliquat = 0;
    }

    while total < 8 {
        match lecteur.read(&mut tampon[total..]) {
            Ok(0) => {
                if total < 8 {
                    return Ok(None);
                }
                break;
            }
            Ok(n) => {
                total += n;
                if total >= 4096 {
                    break;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(ErreurDecodeur::Decodage(e.to_string())),
        }
    }

    let utile = total - (total % 8);
    let reste = total - utile;
    if reste > 0 {
        reliquat[..reste].copy_from_slice(&tampon[utile..total]);
        *nb_reliquat = reste;
    }
    if utile == 0 {
        return Ok(None);
    }

    sortie.reserve(utile / 4);
    for chunk in tampon[..utile].chunks_exact(4) {
        sortie.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Ok(Some(sortie.len()))
}

impl Drop for FfmpegAudio {
    fn drop(&mut self) {
        self.arreter();
    }
}

fn sonder_duree_ffprobe(chemin: &Path) -> Option<f64> {
    let ffprobe = trouver_ffprobe()?;
    let mut cmd = Command::new(ffprobe);
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
    ])
    .arg(chemin)
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout);
    s.trim().parse::<f64>().ok().filter(|d| d.is_finite() && *d > 0.0)
}

/// Repli léger si `ffprobe` est absent : extrait `Duration: HH:MM:SS.xx` depuis `ffmpeg -i`.
fn sonder_duree_ffmpeg(ffmpeg: &Path, chemin: &Path) -> Option<f64> {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-nostdin", "-hide_banner", "-i"])
        .arg(chemin)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    let idx = stderr.find("Duration:")?;
    let suite = stderr[idx + 9..].trim_start();
    let brut = suite.split(',').next()?.trim();
    let mut parts = brut.split(':');
    let h: f64 = parts.next()?.parse().ok()?;
    let m: f64 = parts.next()?.parse().ok()?;
    let s: f64 = parts.next()?.parse().ok()?;
    let total = h * 3600.0 + m * 60.0 + s;
    (total.is_finite() && total > 0.0).then_some(total)
}

/// Vrai si l'extension correspond à un conteneur vidéo (dont Binamp lit la piste audio).
pub fn est_conteneur_video(chemin: &Path) -> bool {
    const EXTS: &[&str] = &[
        "mp4", "m4v", "mkv", "webm", "mov", "avi", "ogv", "wmv", "flv", "mpg", "mpeg", "ts",
        "m2ts", "mts", "vob", "3gp", "asf", "mxf",
    ];
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
}

enum BackendDecodeur {
    Symphonia {
        format: Box<dyn FormatReader>,
        decodeur: Box<dyn Decoder>,
        id_piste: u32,
        base_temps: Option<symphonia::core::units::TimeBase>,
        tampon_brut: Option<SampleBuffer<f32>>,
    },
    #[cfg(windows)]
    MediaFoundation(crate::decodeur_mf::MfAudio),
    Ffmpeg(FfmpegAudio),
}

pub struct DecodeurAudio {
    backend: BackendDecodeur,
    infos: InfosFlux,
    position_sec: f64,
    chemin: Option<PathBuf>,
    amorce_symphonia: Option<Vec<f32>>,
}

/// Source fichier tamponnée (64 Kio) pour éviter les micro-blocages d'I/O disque.
struct SourceFichier {
    lecteur: BufReader<File>,
    taille: u64,
}

impl Read for SourceFichier {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.lecteur.read(buf)
    }
}

impl Seek for SourceFichier {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.lecteur.seek(pos)
    }
}

impl MediaSource for SourceFichier {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.taille)
    }
}

impl DecodeurAudio {
    pub fn ouvrir(chemin: &Path) -> Result<Self, ErreurDecodeur> {
        let cfg = config_codecs_courante();
        let est_video = est_conteneur_video(chemin);

        if est_video && !cfg.autoriser_video {
            return Err(ErreurDecodeur::Format(
                "lecture des pistes audio vidéo désactivée dans Paramètres › Système › Codecs"
                    .into(),
            ));
        }

        // Mode FFmpeg prioritaire : ouvre directement via ffmpeg si l'exécutable est présent
        if cfg.preference == PreferenceDecodeur::FfmpegPrioritaire && trouver_ffmpeg().is_some() {
            match FfmpegAudio::ouvrir(chemin) {
                Ok((ff, infos)) => {
                    return Ok(Self {
                        backend: BackendDecodeur::Ffmpeg(ff),
                        infos,
                        position_sec: 0.0,
                        chemin: Some(chemin.to_path_buf()),
                        amorce_symphonia: None,
                    });
                }
                Err(ErreurDecodeur::AucunePiste) => return Err(ErreurDecodeur::AucunePiste),
                Err(_) => {}
            }
        }

        // Pour les conteneurs vidéo (MP4 Twitter/X, MOV, MKV, WebM, M4V…), privilégier les décodeurs
        // vidéo natifs (Media Foundation sous Windows, ffmpeg ailleurs) dont le seek sur pistes
        // entrelacées / MP4 fragmentés / edit-lists est nettement plus fiable que Symphonia.
        if est_video && cfg.preference != PreferenceDecodeur::SymphoniaSeul {
            #[cfg(windows)]
            match crate::decodeur_mf::MfAudio::ouvrir(chemin) {
                Ok((mf, infos)) => {
                    return Ok(Self {
                        backend: BackendDecodeur::MediaFoundation(mf),
                        infos,
                        position_sec: 0.0,
                        chemin: Some(chemin.to_path_buf()),
                        amorce_symphonia: None,
                    });
                }
                Err(ErreurDecodeur::AucunePiste) => return Err(ErreurDecodeur::AucunePiste),
                Err(_) => {}
            }
            if trouver_ffmpeg().is_some() {
                match FfmpegAudio::ouvrir(chemin) {
                    Ok((ff, infos)) => {
                        return Ok(Self {
                            backend: BackendDecodeur::Ffmpeg(ff),
                            infos,
                            position_sec: 0.0,
                            chemin: Some(chemin.to_path_buf()),
                            amorce_symphonia: None,
                        });
                    }
                    Err(ErreurDecodeur::AucunePiste) => return Err(ErreurDecodeur::AucunePiste),
                    Err(_) => {}
                }
            }
        }

        let fichier = File::open(chemin).map_err(|e| ErreurDecodeur::Ouverture(e.to_string()))?;
        let taille_octets = fichier.metadata().map(|m| m.len()).unwrap_or(0);
        let source = SourceFichier {
            lecteur: BufReader::with_capacity(64 * 1024, fichier),
            taille: taille_octets,
        };
        let mss = MediaSourceStream::new(Box::new(source), Default::default());

        let ext = chemin.extension().and_then(|e| e.to_str());
        let mut indice = Hint::new();
        if let Some(ext) = ext {
            indice.with_extension(ext);
        }

        match Self::ouvrir_depuis_flux(mss, &indice, taille_octets, ext) {
            Ok(mut dec) => {
                dec.chemin = Some(chemin.to_path_buf());
                Ok(dec)
            }
            Err(err_symphonia) => {
                if cfg.preference == PreferenceDecodeur::SymphoniaSeul {
                    return Err(err_symphonia);
                }
                // Sous Windows : repli natif Media Foundation (zéro dépendance externe) avant ffmpeg
                #[cfg(windows)]
                let err_mf: Option<ErreurDecodeur> = match crate::decodeur_mf::MfAudio::ouvrir(chemin) {
                    Ok((mf, infos)) => {
                        return Ok(Self {
                            backend: BackendDecodeur::MediaFoundation(mf),
                            infos,
                            position_sec: 0.0,
                            chemin: Some(chemin.to_path_buf()),
                            amorce_symphonia: None,
                        });
                    }
                    Err(e) => Some(e),
                };
                // Repli automatique vers ffmpeg pour les conteneurs/codecs audio non gérés nativement (MKV, AVI, WebM, MOV, WMV, AC-3, DTS, Opus…)
                match FfmpegAudio::ouvrir(chemin) {
                    Ok((ff, infos)) => Ok(Self {
                        backend: BackendDecodeur::Ffmpeg(ff),
                        infos,
                        position_sec: 0.0,
                        chemin: Some(chemin.to_path_buf()),
                        amorce_symphonia: None,
                    }),
                    Err(ErreurDecodeur::AucunePiste) => Err(ErreurDecodeur::AucunePiste),
                    Err(err_ff) => {
                        #[cfg(windows)]
                        if let Some(e_mf) = err_mf {
                            if matches!(e_mf, ErreurDecodeur::AucunePiste) {
                                return Err(ErreurDecodeur::AucunePiste);
                            }
                            if est_video {
                                return Err(ErreurDecodeur::Codec(
                                    "codec audio non pris en charge par Windows (installez ffmpeg pour AC-3, DTS ou Opus)"
                                        .into(),
                                ));
                            }
                            return Err(e_mf);
                        }
                        if est_video && trouver_ffmpeg().is_none() {
                            return Err(err_ff);
                        }
                        Err(err_symphonia)
                    }
                }
            }
        }
    }

    /// Ouvre un flux audio entièrement en mémoire à partir de ses octets bruts.
    /// Les octets détenus par le décodeur sont effacés à sa libération.
    pub fn ouvrir_octets(octets: Vec<u8>, indice_ext: &str) -> Result<Self, ErreurDecodeur> {
        let taille_octets = octets.len() as u64;
        let source = SourceMemoire::nouvelle(octets);
        let mss = MediaSourceStream::new(Box::new(source), Default::default());

        let ext_propre = indice_ext.trim().trim_start_matches('.');
        let ext = (!ext_propre.is_empty()).then_some(ext_propre);
        let mut indice = Hint::new();
        if let Some(ext) = ext {
            indice.with_extension(ext);
        }

        Self::ouvrir_depuis_flux(mss, &indice, taille_octets, ext)
    }

    fn ouvrir_depuis_flux(
        mss: MediaSourceStream,
        indice: &Hint,
        taille_octets: u64,
        ext: Option<&str>,
    ) -> Result<Self, ErreurDecodeur> {
        let cfg = config_codecs_courante();
        let sonde = symphonia::default::get_probe()
            .format(
                indice,
                mss,
                &FormatOptions {
                    enable_gapless: cfg.gapless,
                    ..Default::default()
                },
                &MetadataOptions::default(),
            )
            .map_err(|e| ErreurDecodeur::Format(e.to_string()))?;

        let format = sonde.format;
        let codecs = symphonia::default::get_codecs();
        // Préférer la piste par défaut si elle est décodable, sinon la première piste audio décodable
        let mut candidates = Vec::new();
        if let Some(def) = format.default_track() {
            if def.codec_params.codec != CODEC_TYPE_NULL {
                candidates.push(def.id);
            }
        }
        for t in format.tracks() {
            if t.codec_params.codec != CODEC_TYPE_NULL && !candidates.contains(&t.id) {
                candidates.push(t.id);
            }
        }
        if candidates.is_empty() {
            return Err(ErreurDecodeur::AucunePiste);
        }

        let mut selection = None;
        let mut derniere_err = None;
        for id_cand in candidates {
            if let Some(piste) = format.tracks().iter().find(|t| t.id == id_cand) {
                match codecs.make(&piste.codec_params, &DecoderOptions::default()) {
                    Ok(dec) => {
                        selection = Some((piste, dec));
                        break;
                    }
                    Err(e) => derniere_err = Some(e),
                }
            }
        }
        let (piste, decodeur) = match selection {
            Some(v) => v,
            None => {
                return Err(ErreurDecodeur::Codec(
                    derniere_err
                        .map(|e| e.to_string())
                        .unwrap_or_else(|| "aucun décodeur audio compatible".into()),
                ));
            }
        };

        let id_piste = piste.id;
        let params = &piste.codec_params;
        let fs = params.sample_rate.unwrap_or(44_100);
        let canaux = params.channels.map(|c| c.count() as u16).unwrap_or(2);
        let bits = params.bits_per_sample;
        let base_temps = params.time_base;

        let duree_sec = match (params.n_frames, params.sample_rate) {
            (Some(frames), Some(rate)) if rate > 0 => frames as f64 / rate as f64,
            _ => 0.0,
        };

        let debit_kbps = if duree_sec > 0.5 && taille_octets > 0 {
            Some(((taille_octets as f64 * 8.0 / duree_sec) / 1000.0).round() as u32)
        } else {
            None
        };

        let codec = nom_codec(ext, params.codec);

        Ok(Self {
            backend: BackendDecodeur::Symphonia {
                format,
                decodeur,
                id_piste,
                base_temps,
                tampon_brut: None,
            },
            infos: InfosFlux {
                codec,
                frequence_hz: fs,
                canaux,
                bits_par_echantillon: bits,
                debit_kbps,
                duree_sec,
            },
            position_sec: 0.0,
            chemin: None,
            amorce_symphonia: None,
        })
    }

    pub fn infos(&self) -> &InfosFlux {
        &self.infos
    }

    pub fn position_sec(&self) -> f64 {
        self.position_sec
    }

    /// Déplace la tête de lecture à la position demandée (en secondes).
    pub fn aller_a(&mut self, secondes: f64) -> Result<f64, ErreurDecodeur> {
        self.amorce_symphonia = None;
        let cible = if self.infos.duree_sec > 0.25 {
            secondes.clamp(0.0, (self.infos.duree_sec - 0.15).max(0.0))
        } else {
            secondes.max(0.0)
        };
        let mut echec_symphonia: Option<ErreurDecodeur> = None;
        match &mut self.backend {
            #[cfg(windows)]
            BackendDecodeur::MediaFoundation(mf) => {
                mf.aller_a(cible)?;
                self.position_sec = cible;
                return Ok(cible);
            }
            BackendDecodeur::Ffmpeg(ff) => {
                ff.aller_a(cible)?;
                self.position_sec = cible;
                return Ok(cible);
            }
            BackendDecodeur::Symphonia {
                format,
                decodeur,
                id_piste,
                base_temps,
                ..
            } => {
                let sec = cible.trunc() as u64;
                let frac = cible - sec as f64;
                let res = format
                    .seek(
                        SeekMode::Accurate,
                        SeekTo::Time {
                            time: Time::new(sec, frac),
                            track_id: Some(*id_piste),
                        },
                    )
                    .or_else(|_| {
                        format.seek(
                            SeekMode::Coarse,
                            SeekTo::Time {
                                time: Time::new(sec, frac),
                                track_id: Some(*id_piste),
                            },
                        )
                    });
                match res {
                    Ok(ts) => {
                        decodeur.reset();
                        if let Some(tb) = *base_temps {
                            let t = tb.calc_time(ts.actual_ts);
                            let pos = t.seconds as f64 + t.frac;
                            self.position_sec = if pos.is_finite() && pos >= 0.0 {
                                pos
                            } else {
                                cible
                            };
                        } else {
                            self.position_sec = cible;
                        }
                    }
                    Err(e) => {
                        echec_symphonia = Some(ErreurDecodeur::Decodage(e.to_string()));
                    }
                }
            }
        }

        // Vérifier que Symphonia produit bien un paquet valide après le seek (certains MP4/fMP4
        // retournent Ok sur seek puis échouent ou renvoient EOF immédiatement au paquet suivant).
        if echec_symphonia.is_none() {
            let mut amorce = Vec::new();
            match self.lire_paquet_stereo(&mut amorce) {
                Ok(Some(n)) if n > 0 => {
                    self.amorce_symphonia = Some(amorce);
                    return Ok(self.position_sec);
                }
                Ok(_) if self.infos.duree_sec > 0.5 && cible < self.infos.duree_sec - 0.5 => {
                    echec_symphonia = Some(ErreurDecodeur::Decodage(
                        "fin de flux prématurée après seek Symphonia".into(),
                    ));
                }
                Ok(_) => return Ok(self.position_sec),
                Err(e) => echec_symphonia = Some(e),
            }
        }

        // Repli transparent vers ffmpeg à la même fréquence d'échantillonnage (zéro coupure du flux audio)
        if let Some(ref chemin) = self.chemin {
            let fs = self.infos.frequence_hz.max(8_000);
            if let Ok((ff, _)) = FfmpegAudio::ouvrir_a(chemin, fs, cible) {
                self.backend = BackendDecodeur::Ffmpeg(ff);
                self.position_sec = cible;
                return Ok(cible);
            }
        }

        Err(echec_symphonia.unwrap_or_else(|| ErreurDecodeur::Decodage("échec du repositionnement".into())))
    }

    /// Lit le prochain paquet et écrit les échantillons stéréo entrelacés dans `sortie`.
    /// Retourne `Ok(None)` à la fin de la piste.
    pub fn lire_paquet_stereo(&mut self, sortie: &mut Vec<f32>) -> Result<Option<usize>, ErreurDecodeur> {
        sortie.clear();
        if let Some(amorce) = self.amorce_symphonia.take() {
            *sortie = amorce;
            return Ok(Some(sortie.len()));
        }
        match &mut self.backend {
            #[cfg(windows)]
            BackendDecodeur::MediaFoundation(mf) => {
                let res = mf.lire_paquet(sortie)?;
                match res {
                    Some((n, Some(pts))) => {
                        self.position_sec = pts;
                        Ok(Some(n))
                    }
                    Some((n, None)) => {
                        self.position_sec += (n / 2) as f64 / mf.frequence_hz().max(1) as f64;
                        Ok(Some(n))
                    }
                    None => Ok(None),
                }
            }
            BackendDecodeur::Ffmpeg(ff) => {
                let res = ff.lire_paquet(sortie)?;
                if let Some(n) = res {
                    self.position_sec += (n / 2) as f64 / ff.frequence_hz().max(1) as f64;
                }
                Ok(res)
            }
            BackendDecodeur::Symphonia {
                format,
                decodeur,
                id_piste,
                base_temps,
                tampon_brut,
            } => loop {
                let paquet = match format.next_packet() {
                    Ok(p) => p,
                    Err(SymphoniaError::IoError(ref e))
                        if e.kind() == std::io::ErrorKind::UnexpectedEof =>
                    {
                        return Ok(None);
                    }
                    Err(SymphoniaError::ResetRequired) => {
                        decodeur.reset();
                        continue;
                    }
                    Err(e) => return Err(ErreurDecodeur::Decodage(e.to_string())),
                };

                if paquet.track_id() != *id_piste {
                    continue;
                }

                if let Some(tb) = *base_temps {
                    let t = tb.calc_time(paquet.ts());
                    self.position_sec = t.seconds as f64 + t.frac;
                }

                match decodeur.decode(&paquet) {
                    Ok(decoded) => {
                        let n = convertir_en_stereo(decoded, tampon_brut, sortie);
                        if base_temps.is_none() && self.infos.frequence_hz > 0 {
                            self.position_sec += (n / 2) as f64 / self.infos.frequence_hz as f64;
                        }
                        return Ok(Some(n));
                    }
                    Err(SymphoniaError::DecodeError(_)) => {
                        // Paquet corrompu isolé : on passe au suivant sans casser la lecture
                        continue;
                    }
                    Err(SymphoniaError::IoError(ref e))
                        if e.kind() == std::io::ErrorKind::UnexpectedEof =>
                    {
                        return Ok(None);
                    }
                    Err(e) => return Err(ErreurDecodeur::Decodage(e.to_string())),
                }
            },
        }
    }
}

fn convertir_en_stereo(
    decoded: AudioBufferRef<'_>,
    cache: &mut Option<SampleBuffer<f32>>,
    sortie: &mut Vec<f32>,
) -> usize {
    let spec = *decoded.spec();
    let canaux = spec.channels.count().max(1);
    let capacite = decoded.capacity() as u64;

    let doit_recreer = match cache {
        Some(buf) => buf.capacity() < decoded.frames() * canaux,
        None => true,
    };
    if doit_recreer {
        *cache = Some(SampleBuffer::<f32>::new(capacite, spec));
    }

    let buf = cache.as_mut().unwrap();
    buf.copy_interleaved_ref(decoded);
    let echantillons = buf.samples();

    sortie.clear();
    match canaux {
        1 => {
            sortie.reserve(echantillons.len() * 2);
            for &s in echantillons {
                sortie.push(s);
                sortie.push(s);
            }
        }
        2 => {
            sortie.extend_from_slice(echantillons);
        }
        n => {
            let trames = echantillons.len() / n;
            sortie.reserve(trames * 2);
            for trame in echantillons.chunks_exact(n) {
                let (g, d) = downmixer_trame_vers_stereo(trame);
                sortie.push(g);
                sortie.push(d);
            }
        }
    }
    sortie.len()
}

/// Réduction stéréo ITU-R BS.775 d'une trame multicanal (3.0, 4.0, 5.1, 7.1) avec normalisation douce
/// pour conserver intactes les voix (canal central) et les ambiances (surrounds) sans écrêtage brutal.
#[inline]
pub(crate) fn downmixer_trame_vers_stereo(trame: &[f32]) -> (f32, f32) {
    const INV_SQRT2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let (g, d, norm) = match trame.len() {
        0 => (0.0, 0.0, 1.0),
        1 => (trame[0], trame[0], 1.0),
        2 => (trame[0], trame[1], 1.0),
        3 => {
            // 3.0 : FL, FR, FC
            let c = trame[2] * INV_SQRT2;
            (trame[0] + c, trame[1] + c, 1.0 / (1.0 + INV_SQRT2))
        }
        4 => {
            // 4.0 : FL, FR, BL, BR
            (
                trame[0] + trame[2] * INV_SQRT2,
                trame[1] + trame[3] * INV_SQRT2,
                1.0 / (1.0 + INV_SQRT2),
            )
        }
        5 => {
            // 5.0 : FL, FR, FC, BL, BR
            let c = trame[2] * INV_SQRT2;
            (
                trame[0] + c + trame[3] * INV_SQRT2,
                trame[1] + c + trame[4] * INV_SQRT2,
                1.0 / (1.0 + 2.0 * INV_SQRT2),
            )
        }
        6 => {
            // 5.1 : FL, FR, FC, LFE, BL/SL, BR/SR
            let c = trame[2] * INV_SQRT2;
            (
                trame[0] + c + trame[4] * INV_SQRT2,
                trame[1] + c + trame[5] * INV_SQRT2,
                1.0 / (1.0 + 2.0 * INV_SQRT2),
            )
        }
        _ => {
            // 7.1+ : FL, FR, FC, LFE, BL, BR, SL, SR
            let c = trame[2] * INV_SQRT2;
            (
                trame[0] + c + (trame[4] + trame[6]) * 0.5,
                trame[1] + c + (trame[5] + trame[7]) * 0.5,
                1.0 / (2.0 + INV_SQRT2),
            )
        }
    };
    ((g * norm).clamp(-1.0, 1.0), (d * norm).clamp(-1.0, 1.0))
}

fn nom_codec(ext: Option<&str>, codec: symphonia::core::codecs::CodecType) -> String {
    use symphonia::core::codecs::*;
    match codec {
        CODEC_TYPE_FLAC => "FLAC".into(),
        CODEC_TYPE_MP3 => "MP3".into(),
        CODEC_TYPE_VORBIS => "OGG VORBIS".into(),
        CODEC_TYPE_AAC => "AAC".into(),
        CODEC_TYPE_ALAC => "ALAC".into(),
        CODEC_TYPE_OPUS => "OPUS".into(),
        CODEC_TYPE_PCM_S16LE | CODEC_TYPE_PCM_S16BE => "PCM 16".into(),
        CODEC_TYPE_PCM_S24LE | CODEC_TYPE_PCM_S24BE => "PCM 24".into(),
        CODEC_TYPE_PCM_S32LE | CODEC_TYPE_PCM_S32BE => "PCM 32".into(),
        CODEC_TYPE_PCM_F32LE | CODEC_TYPE_PCM_F32BE => "PCM F32".into(),
        _ => ext
            .filter(|e| !e.is_empty())
            .map(|e| e.to_ascii_uppercase())
            .unwrap_or_else(|| "AUDIO".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lecteur simulant un tube OS qui découpe les lectures en morceaux irréguliers (non multiples de 8).
    struct LecteurFragment {
        donnees: Vec<u8>,
        pos: usize,
        tailles: &'static [usize],
        idx_taille: usize,
    }

    impl Read for LecteurFragment {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.donnees.len() {
                return Ok(0);
            }
            let pas = self.tailles[self.idx_taille % self.tailles.len()];
            self.idx_taille += 1;
            let n = pas.min(buf.len()).min(self.donnees.len() - self.pos);
            buf[..n].copy_from_slice(&self.donnees[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    #[test]
    fn lecture_f32le_conserve_reliquat_non_aligne() {
        let attendu: Vec<f32> = (0..64).map(|i| (i as f32 - 32.0) * 0.025).collect();
        let mut octets = Vec::with_capacity(attendu.len() * 4);
        for &v in &attendu {
            octets.extend_from_slice(&v.to_le_bytes());
        }
        let mut lecteur = LecteurFragment {
            donnees: octets,
            pos: 0,
            tailles: &[3, 5, 11, 1, 7, 13, 19],
            idx_taille: 0,
        };
        let mut tampon = vec![0u8; 64];
        let mut reliquat = [0u8; 8];
        let mut nb_reliquat = 0usize;
        let mut recu = Vec::new();
        let mut bloc = Vec::new();
        while let Some(_) =
            lire_bloc_f32le_aligne(&mut lecteur, &mut tampon, &mut reliquat, &mut nb_reliquat, &mut bloc)
                .unwrap()
        {
            recu.extend_from_slice(&bloc);
            bloc.clear();
        }
        assert_eq!(recu, attendu);
    }

    #[test]
    fn downmix_5_1_conserve_le_canal_central() {
        // FL=0, FR=0, FC=1.0 (voix), LFE=0, BL=0, BR=0
        let (g, d) = downmixer_trame_vers_stereo(&[0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
        assert!(g > 0.25 && d > 0.25);
        assert!((g - d).abs() < 1e-6);
    }

    #[test]
    fn piste_audio_video_et_video_muette_via_ffmpeg() {
        let Some(ffmpeg) = trouver_ffmpeg() else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("binamp-test-audio-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);

        // 1. MKV avec piste vidéo + piste audio 5.1 AC-3 (non décodée par Symphonia → repli ffmpeg)
        let mkv = dir.join("clip_51.mkv");
        let st1 = Command::new(&ffmpeg)
            .args([
                "-y", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "color=c=black:s=64x64:d=1:r=10",
                "-f", "lavfi", "-i", "sine=frequency=440:duration=1",
                "-c:v", "mpeg4", "-c:a", "ac3", "-ac", "6",
            ])
            .arg(&mkv)
            .status();
        if st1.is_ok_and(|s| s.success()) {
            let mut dec = DecodeurAudio::ouvrir(&mkv)
                .expect("La piste audio AC-3 5.1 d'un MKV doit s'ouvrir via ffmpeg");
            assert_eq!(dec.infos().frequence_hz, 48_000);
            let mut buf = Vec::new();
            let mut total = 0usize;
            while let Some(n) = dec.lire_paquet_stereo(&mut buf).expect("Décodage MKV AC-3") {
                total += n;
            }
            assert!(total > 40_000, "Nombre d'échantillons insuffisant : {total}");
        }

        // 2. MP4 muet (aucune piste audio) → doit retourner AucunePiste
        let muet = dir.join("muet.mp4");
        let st2 = Command::new(&ffmpeg)
            .args([
                "-y", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "color=c=black:s=64x64:d=1:r=10",
                "-an", "-c:v", "mpeg4",
            ])
            .arg(&muet)
            .status();
        if st2.is_ok_and(|s| s.success()) {
            let res = DecodeurAudio::ouvrir(&muet);
            assert!(
                matches!(res, Err(ErreurDecodeur::AucunePiste)),
                "Une vidéo sans piste audio doit renvoyer AucunePiste"
            );
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn seek_video_mp4_standard_et_fragmente_twitter() {
        let Some(ffmpeg) = trouver_ffmpeg() else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("binamp-test-seek-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);

        let mp4_std = dir.join("clip_std.mp4");
        let mp4_frag = dir.join("clip_twitter_frag.mp4");

        let st_std = Command::new(&ffmpeg)
            .args([
                "-y", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "color=c=black:s=128x128:d=6:r=24",
                "-f", "lavfi", "-i", "sine=frequency=440:duration=6",
                "-c:v", "mpeg4", "-c:a", "aac", "-b:a", "128k",
                "-movflags", "+faststart",
            ])
            .arg(&mp4_std)
            .status();

        let st_frag = Command::new(&ffmpeg)
            .args([
                "-y", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "color=c=black:s=128x128:d=6:r=24",
                "-f", "lavfi", "-i", "sine=frequency=523.25:duration=6",
                "-c:v", "mpeg4", "-c:a", "aac", "-b:a", "128k",
                "-movflags", "+frag_keyframe+empty_moov+default_base_moof",
            ])
            .arg(&mp4_frag)
            .status();

        for (label, chemin, ok) in [
            ("MP4 standard", &mp4_std, st_std.is_ok_and(|s| s.success())),
            ("MP4 fragmenté", &mp4_frag, st_frag.is_ok_and(|s| s.success())),
        ] {
            if !ok {
                continue;
            }
            let mut dec = DecodeurAudio::ouvrir(chemin)
                .unwrap_or_else(|e| panic!("Ouverture {label} échouée : {e}"));
            assert!(
                dec.infos().duree_sec > 4.5,
                "Durée {label} invalide : {}",
                dec.infos().duree_sec
            );

            let mut buf = Vec::new();
            for cible in [2.5, 4.8, 0.6, 5.95, 1.2, 0.0] {
                let pos = dec
                    .aller_a(cible)
                    .unwrap_or_else(|e| panic!("Seek {label} à {cible}s échoué : {e}"));
                assert!(pos >= 0.0 && pos <= dec.infos().duree_sec + 0.1);
                let mut echantillons = 0usize;
                for _ in 0..4 {
                    match dec
                        .lire_paquet_stereo(&mut buf)
                        .unwrap_or_else(|e| panic!("Lecture après seek {label} à {cible}s : {e}"))
                    {
                        Some(n) => echantillons += n,
                        None => break,
                    }
                }
                assert!(
                    echantillons > 2000,
                    "{label} à {cible}s : flux audio trop court après seek ({echantillons} éch.)"
                );
            }
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_codecs_aller_retour_atomique() {
        let initial = config_codecs_courante();
        let essai = ConfigCodecs {
            preference: PreferenceDecodeur::SymphoniaSeul,
            autoriser_video: false,
            gapless: false,
        };
        appliquer_config_codecs(essai);
        assert_eq!(config_codecs_courante(), essai);
        appliquer_config_codecs(initial);
        assert_eq!(config_codecs_courante(), initial);
    }
}
