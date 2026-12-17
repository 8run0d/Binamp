//! Embarque les ressources Windows conformes via `cibles` (BVue) :
//! - icône `.ico` ;
//! - manifeste `asInvoker`, compatibilité Windows 10/11 et `PerMonitorV2` ;
//! - métadonnées PE `VS_VERSION_INFO` complètes.

use cibles::windows::{integrer_ressources_windows, OptionsRessourcesWindows};
use cibles::{CibleOs, IdentiteApplication};
use std::path::PathBuf;

fn main() {
    let ico = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../outils/binamp.ico");
    let identite = IdentiteApplication {
        identifiant: "net.brunod.binamp",
        nom_technique: "binamp",
        nom_affiche: "Binamp",
        nom_binaire: "binamp",
        editeur: "Binamp",
        description: "Binamp — lecteur audio desktop natif",
        version: env!("CARGO_PKG_VERSION"),
        licence: "0BSD",
        droits_auteur: "0BSD — Binamp",
        categories_freedesktop: "AudioVideo;Audio;Player;",
        types_mime: &[
            "audio/flac",
            "audio/mpeg",
            "audio/ogg",
            "audio/opus",
            "audio/wav",
            "audio/mp4",
        ],
        cibles: &[
            CibleOs::Nix,
            CibleOs::Debian,
            CibleOs::Fedora,
            CibleOs::Windows,
            CibleOs::Apple,
        ],
    };

    let _ = integrer_ressources_windows(
        &identite,
        &OptionsRessourcesWindows {
            icone_ico: Some(&ico),
            nom_assemblage: Some("net.brunod.binamp"),
            nom_fichier_original: Some("binamp.exe"),
        },
    );
}
