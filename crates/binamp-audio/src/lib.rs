//! `binamp-audio` — cœur audio sans interface utilisateur de la brique audio.
//!
//! Décode les formats locaux courants (Symphonia), traite le signal (préampli, égaliseur
//! 5 / 10 / 20 bandes, compresseur Vulf / VCME, spatialisation stéréo, volume, balance, limiteur
//! doux), envoie le flux vers PipeWire/PulseAudio et publie une analyse temps réel (FFT 64 bandes,
//! pics tombants, spectrogramme 128 bins, oscilloscope, vumètres) ainsi que la forme d'onde
//! complète du morceau.

pub mod analyse;
pub mod decodeur;
#[cfg(windows)]
mod decodeur_mf;
pub mod dsp;
pub mod export;
pub mod moteur;
pub mod sortie;

pub use analyse::{
    calculer_forme_onde_fichier, calculer_forme_onde_octets, enveloppe_fichier, enveloppe_octets,
    forme_onde_demonstration, trame_demonstration, FormeOndePiste, NoteDetectee, TonaliteDetectee,
    TrameAnalyse, NB_BANDES, NB_BINS_SPECTRO, NB_POINTS_OSCILLO, NOTES_FR, NOTES_INTL,
};
pub use decodeur::{
    appliquer_config_codecs, config_codecs_courante, effacer_octets, est_conteneur_video,
    trouver_ffmpeg, trouver_ffprobe, ConfigCodecs, DecodeurAudio, ErreurDecodeur, InfosFlux,
    PreferenceDecodeur,
};
pub use dsp::{
    courbe_compresseur, courbe_reponse_eq, ModeBandesEq, PrereglageEq, PresetCompresseur,
    ReglageCompresseur, ReglageEffets, ReglageEq, ReglageSpatial, ETIQUETTES_EQ, ETIQUETTES_EQ_20,
    ETIQUETTES_EQ_5, FREQUENCES_EQ, FREQUENCES_EQ_20, FREQUENCES_EQ_5,
};
pub use export::{
    exporter_piste, exporter_piste_detaille, nom_fichier_export, AvancementExport, EtapeExport,
    FormatExportAudio, OptionsExport,
};
pub use moteur::{EtatLecture, InstantaneMoteur, MoteurAudio};
