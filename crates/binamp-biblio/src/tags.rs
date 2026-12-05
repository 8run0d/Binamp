//! Reconnaissance de média par contenu, scan complet des tags et identifiants (`lofty`),
//! empreinte stable de fichier et édition/écriture des métadonnées.

use lofty::config::WriteOptions;
use lofty::file::{AudioFile, FileType, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey, Tag, TagExt};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Fiche complète des métadonnées et identifiants d'un média audio.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MetadonneesCompletes {
    pub titre: String,
    pub artiste: String,
    pub artiste_album: String,
    pub album: String,
    pub genre: String,
    pub compositeur: String,
    pub commentaire: String,
    pub numero_piste: Option<u32>,
    pub total_pistes: Option<u32>,
    pub numero_disque: Option<u32>,
    pub annee: Option<u32>,
    pub duree_sec: f64,
    pub frequence_hz: Option<u32>,
    pub debit_kbps: Option<u32>,
    pub canaux: Option<u8>,
    pub format_reconnu: String,
    pub isrc: Option<String>,
    pub musicbrainz_piste_id: Option<String>,
    pub musicbrainz_album_id: Option<String>,
    pub a_pochette: bool,
    /// Empreinte FNV-1a 64 bits rapide (taille + premiers 16 Ko) pour reconnaître un fichier.
    pub empreinte_media: String,
}

/// Détecte si un fichier est un média audio reconnu en inspectant son contenu (pas seulement l'extension).
pub fn reconnaitre_media(chemin: &Path) -> Option<String> {
    let sonde = Probe::open(chemin).ok()?.guess_file_type().ok()?;
    let ft = sonde.file_type()?;
    Some(nom_type_fichier(ft).to_string())
}

/// Scanne les métadonnées complètes, propriétés techniques, identifiants et empreinte d'un fichier.
pub fn scanner_metadonnees(chemin: &Path) -> Result<MetadonneesCompletes, String> {
    let sonde = Probe::open(chemin)
        .map_err(|e| format!("ouverture impossible : {e}"))?
        .guess_file_type()
        .map_err(|e| format!("reconnaissance de format : {e}"))?;

    let format_reconnu = sonde
        .file_type()
        .map(nom_type_fichier)
        .unwrap_or("AUDIO")
        .to_string();

    let fichier = sonde
        .read()
        .map_err(|e| format!("lecture des balises : {e}"))?;

    let props = fichier.properties();
    let mut meta = MetadonneesCompletes {
        titre: chemin
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Sans titre")
            .to_string(),
        duree_sec: props.duration().as_secs_f64(),
        frequence_hz: props.sample_rate(),
        debit_kbps: props.audio_bitrate(),
        canaux: props.channels(),
        format_reconnu,
        empreinte_media: calculer_empreinte_rapide(chemin).unwrap_or_default(),
        ..Default::default()
    };

    if let Some(tag) = fichier.primary_tag().or_else(|| fichier.first_tag()) {
        if let Some(v) = tag.title() {
            let s = v.trim();
            if !s.is_empty() {
                meta.titre = s.to_string();
            }
        }
        if let Some(v) = tag.artist() {
            meta.artiste = v.trim().to_string();
        }
        if let Some(v) = tag.album() {
            meta.album = v.trim().to_string();
        }
        if let Some(v) = tag.genre() {
            meta.genre = v.trim().to_string();
        }
        if let Some(v) = tag.comment() {
            meta.commentaire = v.trim().to_string();
        }
        if let Some(v) = tag.get_string(&ItemKey::AlbumArtist) {
            meta.artiste_album = v.trim().to_string();
        }
        if let Some(v) = tag.get_string(&ItemKey::Composer) {
            meta.compositeur = v.trim().to_string();
        }
        if let Some(v) = tag.get_string(&ItemKey::Isrc) {
            meta.isrc = Some(v.trim().to_string());
        }
        if let Some(v) = tag.get_string(&ItemKey::MusicBrainzTrackId) {
            meta.musicbrainz_piste_id = Some(v.trim().to_string());
        }
        if let Some(v) = tag.get_string(&ItemKey::MusicBrainzReleaseId) {
            meta.musicbrainz_album_id = Some(v.trim().to_string());
        }
        meta.numero_piste = tag.track();
        meta.total_pistes = tag.track_total();
        meta.numero_disque = tag.disk();
        meta.annee = tag.year();
        meta.a_pochette = !tag.pictures().is_empty();
    }

    Ok(meta)
}

/// Champs modifiables par l'utilisateur lors de l'édition des tags d'une piste.
#[derive(Clone, Debug, Default)]
pub struct EditionTags {
    pub titre: Option<String>,
    pub artiste: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub compositeur: Option<String>,
    pub annee: Option<u32>,
    pub numero_piste: Option<u32>,
}

/// Écrit les tags modifiés dans le fichier audio (format de balise natif conservé).
pub fn ecrire_tags(chemin: &Path, modif: &EditionTags) -> Result<(), String> {
    let mut fichier = Probe::open(chemin)
        .map_err(|e| format!("ouverture impossible : {e}"))?
        .guess_file_type()
        .map_err(|e| format!("reconnaissance de format : {e}"))?
        .read()
        .map_err(|e| format!("lecture impossible : {e}"))?;

    let tag_type = fichier.primary_tag_type();
    if fichier.primary_tag().is_none() {
        fichier.insert_tag(Tag::new(tag_type));
    }
    let tag = fichier
        .primary_tag_mut()
        .ok_or_else(|| "aucune balise inscriptible".to_string())?;

    if let Some(ref v) = modif.titre {
        tag.set_title(v.clone());
    }
    if let Some(ref v) = modif.artiste {
        tag.set_artist(v.clone());
    }
    if let Some(ref v) = modif.album {
        tag.set_album(v.clone());
    }
    if let Some(ref v) = modif.genre {
        tag.set_genre(v.clone());
    }
    if let Some(ref v) = modif.compositeur {
        tag.insert_text(ItemKey::Composer, v.clone());
    }
    if let Some(a) = modif.annee {
        tag.set_year(a);
    }
    if let Some(n) = modif.numero_piste {
        tag.set_track(n);
    }

    tag.save_to_path(chemin, WriteOptions::default())
        .map_err(|e| format!("écriture des balises : {e}"))
}

/// Extrait les octets de la pochette embarquée (image JPEG/PNG/WebP) si présente.
pub fn extraire_pochette(chemin: &Path) -> Option<Vec<u8>> {
    let fichier = Probe::open(chemin).ok()?.guess_file_type().ok()?.read().ok()?;
    let tag = fichier.primary_tag().or_else(|| fichier.first_tag())?;
    tag.pictures().first().map(|p| p.data().to_vec())
}

fn calculer_empreinte_rapide(chemin: &Path) -> std::io::Result<String> {
    let mut f = File::open(chemin)?;
    let taille = f.metadata()?.len();
    let mut buf = [0u8; 16_384];
    let n = f.read(&mut buf)?;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in &taille.to_le_bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    for &b in &buf[..n] {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    Ok(format!("{hash:016x}"))
}

fn nom_type_fichier(ft: FileType) -> &'static str {
    match ft {
        FileType::Flac => "FLAC",
        FileType::Mpeg => "MP3",
        FileType::Vorbis => "OGG VORBIS",
        FileType::Opus => "OPUS",
        FileType::Wav => "WAV",
        FileType::Mp4 => "M4A / AAC",
        FileType::Aiff => "AIFF",
        FileType::Ape => "APE",
        FileType::WavPack => "WAVPACK",
        FileType::Speex => "SPEEX",
        FileType::Aac => "AAC",
        _ => "AUDIO",
    }
}
