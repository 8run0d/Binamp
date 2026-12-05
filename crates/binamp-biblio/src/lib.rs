//! `binamp-biblio` — playlists, file d'attente, métadonnées, tags, reconnaissance de médias et persistance.

pub mod metadonnees;
pub mod playlist;
pub mod pochettes;
pub mod tags;

pub use metadonnees::{
    est_fichier_audio, est_fichier_media, est_fichier_playlist, est_fichier_video, formater_duree,
    Piste, EXTENSIONS_AUDIO, EXTENSIONS_PLAYLIST, EXTENSIONS_VIDEO,
};
pub use playlist::{
    chemin_playlist_defaut, EntreeFichierPlaylist, FichierPlaylist, ModeRepetition, Playlist,
    FORMAT_FICHIER_PLAYLIST, VERSION_FICHIER_PLAYLIST,
};
pub use pochettes::*;
pub use tags::{
    ecrire_tags, extraire_pochette, reconnaitre_media, scanner_metadonnees, EditionTags,
    MetadonneesCompletes,
};
