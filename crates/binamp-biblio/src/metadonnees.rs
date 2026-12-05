//! Extraction de métadonnées audio via `lofty` et reconnaissance des formats pris en charge.

use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::Accessor;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Extensions audio reconnues par Binamp.
pub const EXTENSIONS_AUDIO: &[&str] = &[
    "flac", "mp3", "ogg", "oga", "opus", "wav", "m4a", "aac", "alac", "aif", "aiff", "wma", "mka",
];

/// Conteneurs vidéo dont Binamp lit la piste audio.
pub const EXTENSIONS_VIDEO: &[&str] = &[
    "mp4", "m4v", "mkv", "webm", "mov", "avi", "ogv", "wmv", "flv", "mpg", "mpeg", "ts", "m2ts",
    "mts", "vob", "3gp", "asf", "mxf",
];

/// Extensions de playlists reconnues.
pub const EXTENSIONS_PLAYLIST: &[&str] = &["playlist", "m3u", "m3u8", "pls"];

pub fn est_fichier_audio(chemin: &Path) -> bool {
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| EXTENSIONS_AUDIO.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn est_fichier_video(chemin: &Path) -> bool {
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| EXTENSIONS_VIDEO.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Vrai si le chemin est un fichier audio ou vidéo pris en charge par Binamp.
pub fn est_fichier_media(chemin: &Path) -> bool {
    est_fichier_audio(chemin) || est_fichier_video(chemin)
}

pub fn est_fichier_playlist(chemin: &Path) -> bool {
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| EXTENSIONS_PLAYLIST.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Fiche d'une piste dans une playlist.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piste {
    pub chemin: PathBuf,
    pub titre: String,
    pub artiste: String,
    pub album: String,
    pub duree_sec: f64,
    pub numero: Option<u32>,
    pub annee: Option<u32>,
    pub format: String,
}

impl Piste {
    /// Construit une fiche à partir du chemin en lisant les balises si disponibles.
    pub fn depuis_chemin(chemin: &Path) -> Self {
        let nom_fichier = chemin
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Piste sans nom")
            .to_string();
        let format = chemin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_uppercase())
            .unwrap_or_else(|| "AUDIO".into());

        let mut piste = Self {
            chemin: chemin.to_path_buf(),
            titre: nom_fichier,
            artiste: String::new(),
            album: String::new(),
            duree_sec: 0.0,
            numero: None,
            annee: None,
            format,
        };

        if let Ok(sonde) = Probe::open(chemin) {
            if let Ok(fichier) = sonde.read() {
                piste.duree_sec = fichier.properties().duration().as_secs_f64();
                if let Some(tag) = fichier.primary_tag().or_else(|| fichier.first_tag()) {
                    if let Some(t) = tag.title() {
                        let s = t.trim();
                        if !s.is_empty() {
                            piste.titre = s.to_string();
                        }
                    }
                    if let Some(a) = tag.artist() {
                        piste.artiste = a.trim().to_string();
                    }
                    if let Some(al) = tag.album() {
                        piste.album = al.trim().to_string();
                    }
                    piste.numero = tag.track();
                    piste.annee = tag.year();
                }
            }
        }

        piste
    }

    /// Libellé principal : « Artiste — Titre » si l'artiste est connu, sinon le titre.
    pub fn libelle(&self) -> String {
        if self.artiste.is_empty() {
            self.titre.clone()
        } else {
            format!("{} — {}", self.artiste, self.titre)
        }
    }
}

/// Formate une durée en `MM:SS` (ou `H:MM:SS` au-delà d'une heure).
pub fn formater_duree(secondes: f64) -> String {
    let total = secondes.max(0.0).floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}
