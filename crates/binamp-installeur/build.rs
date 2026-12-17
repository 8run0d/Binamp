//! Prépare le payload compressé de `binamp.exe` (si `BINAMP_PAYLOAD_EXE` est fourni)
//! et embarque l'icône Windows + le manifeste Common-Controls v6 / PerMonitorV2.

use cibles::windows::{integrer_ressources_windows, OptionsRessourcesWindows};
use cibles::{CibleOs, IdentiteApplication};
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn preparer_payload(out: &Path) {
    println!("cargo:rerun-if-env-changed=BINAMP_PAYLOAD_EXE");
    let dest = out.join("binamp.exe.zlib");
    if let Ok(src_str) = std::env::var("BINAMP_PAYLOAD_EXE") {
        let src = PathBuf::from(&src_str);
        println!("cargo:rerun-if-changed={}", src.display());
        if src.is_file() {
            let mut lecteur = File::open(&src).expect("ouverture BINAMP_PAYLOAD_EXE");
            let fichier_out = File::create(&dest).expect("création binamp.exe.zlib");
            let mut enc = ZlibEncoder::new(fichier_out, Compression::best());
            io::copy(&mut lecteur, &mut enc).expect("compression payload");
            enc.finish().expect("finalisation payload");
            return;
        }
    }
    // Payload vide si non fourni (permet `cargo check` hors empaquetage)
    let mut f = File::create(&dest).expect("création payload vide");
    let _ = f.write_all(&[]);
}

/// Empaquette tous les fichiers d'extension `ext` d'un dossier dans un blob zlib embarqué :
/// `[u32 nb][u32 len_nom][nom UTF-8][u32 len_octets][octets]...`.
fn preparer_pack(racine_depot: &Path, dossier: &str, ext: &str, out: &Path, nom_blob: &str) -> (usize, u64) {
    let dir = racine_depot.join(dossier);
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut fichiers: Vec<(String, Vec<u8>)> = Vec::new();
    if let Ok(entrees) = fs::read_dir(&dir) {
        let mut chemins: Vec<PathBuf> = entrees.flatten().map(|e| e.path()).collect();
        chemins.sort();
        for p in chemins {
            if !p.is_file() {
                continue;
            }
            if !p
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case(ext))
            {
                continue;
            }
            println!("cargo:rerun-if-changed={}", p.display());
            if let (Some(nom), Ok(data)) = (p.file_name().and_then(|n| n.to_str()), fs::read(&p)) {
                fichiers.push((nom.to_string(), data));
            }
        }
    }

    let mut brut = Vec::new();
    let nb = fichiers.len();
    let mut total_octets: u64 = 0;
    brut.extend_from_slice(&(nb as u32).to_le_bytes());
    for (nom, data) in &fichiers {
        let nb_nom = nom.as_bytes();
        brut.extend_from_slice(&(nb_nom.len() as u32).to_le_bytes());
        brut.extend_from_slice(nb_nom);
        brut.extend_from_slice(&(data.len() as u32).to_le_bytes());
        brut.extend_from_slice(data);
        total_octets += data.len() as u64;
    }

    let dest = out.join(nom_blob);
    let fichier_out = File::create(&dest).expect("création blob pack");
    let mut enc = ZlibEncoder::new(fichier_out, Compression::best());
    enc.write_all(&brut).expect("compression blob pack");
    enc.finish().expect("finalisation blob pack");
    (nb, total_octets)
}

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    preparer_payload(&out);

    let racine_depot = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (nb_th, o_th) = preparer_pack(&racine_depot, "themes", "binamptheme", &out, "pack_themes.bin.zlib");
    let (nb_dc, o_dc) = preparer_pack(&racine_depot, "decos", "binampdeco", &out, "pack_decos.bin.zlib");
    let (nb_vi, o_vi) = preparer_pack(&racine_depot, "visus", "binampvisu", &out, "pack_visus.bin.zlib");
    let (nb_fx, o_fx) = preparer_pack(&racine_depot, "fx", "binampfx", &out, "pack_fx.bin.zlib");
    let meta = format!(
        "#[allow(dead_code)]\npub const NB_PACK_THEMES: usize = {nb_th};\n\
         #[allow(dead_code)]\npub const OCTETS_PACK_THEMES: u64 = {o_th};\n\
         #[allow(dead_code)]\npub const NB_PACK_DECOS: usize = {nb_dc};\n\
         #[allow(dead_code)]\npub const OCTETS_PACK_DECOS: u64 = {o_dc};\n\
         #[allow(dead_code)]\npub const NB_PACK_VISUS: usize = {nb_vi};\n\
         #[allow(dead_code)]\npub const OCTETS_PACK_VISUS: u64 = {o_vi};\n\
         #[allow(dead_code)]\npub const NB_PACK_FX: usize = {nb_fx};\n\
         #[allow(dead_code)]\npub const OCTETS_PACK_FX: u64 = {o_fx};\n"
    );
    fs::write(out.join("packs_meta.rs"), meta).expect("écriture packs_meta.rs");

    let ico = racine_depot.join("outils/binamp.ico");
    let identite = IdentiteApplication {
        identifiant: "net.brunod.binamp.setup",
        nom_technique: "binamp",
        nom_affiche: "Binamp",
        nom_binaire: "Binamp-Setup",
        editeur: "Binamp",
        description: "Programme d'installation de Binamp",
        version: env!("CARGO_PKG_VERSION"),
        licence: "0BSD",
        droits_auteur: "0BSD — Binamp",
        categories_freedesktop: "AudioVideo;Audio;Player;",
        types_mime: &[],
        cibles: &[CibleOs::Windows],
    };
    let _ = integrer_ressources_windows(
        &identite,
        &OptionsRessourcesWindows {
            icone_ico: Some(&ico),
            nom_assemblage: Some("net.brunod.binamp.setup"),
            nom_fichier_original: Some("Binamp-Setup.exe"),
        },
    );
}
