//! Prépare le payload compressé de `binamp.exe` (si `BINAMP_PAYLOAD_EXE` est fourni)
//! et embarque l'icône Windows + le manifeste Common-Controls v6 / PerMonitorV2.

use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const MANIFESTE_GABARIT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="__VER4__" processorArchitecture="*" name="bdp.Binamp.Setup" type="win32"/>
  <description>Programme d'installation de Binamp</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
                        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;

fn trouver_rc() -> Option<PathBuf> {
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let p = dir.join("rc.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = fs::read_dir(kits)
        .ok()?
        .flatten()
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    versions.sort();
    versions.pop()
}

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
    println!("cargo:rerun-if-changed={}", ico.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let Some(rc_exe) = trouver_rc() else { return };

    let pkg_ver = env!("CARGO_PKG_VERSION");
    let parts: Vec<u16> = pkg_ver
        .split('.')
        .map(|p| p.split('-').next().unwrap_or("0").parse::<u16>().unwrap_or(0))
        .collect();
    let v0 = parts.first().copied().unwrap_or(0);
    let v1 = parts.get(1).copied().unwrap_or(0);
    let v2 = parts.get(2).copied().unwrap_or(0);
    let ver4 = format!("{v0}.{v1}.{v2}.0");
    let manifeste = MANIFESTE_GABARIT.replace("__VER4__", &ver4);

    let mut rc_contenu = String::new();
    let manifest_out = out.join("app.manifest");
    if fs::write(&manifest_out, manifeste).is_ok() {
        rc_contenu.push_str("1 24 \"app.manifest\"\n");
    }
    if ico.is_file() {
        let ico_out = out.join("app.ico");
        if fs::copy(&ico, &ico_out).is_ok() {
            rc_contenu.push_str("1 ICON \"app.ico\"\n");
        }
    }
    rc_contenu.push_str(&format!(
        "1 VERSIONINFO\n\
         FILEVERSION {v0},{v1},{v2},0\n\
         PRODUCTVERSION {v0},{v1},{v2},0\n\
         FILEOS 0x40004L\n\
         FILETYPE 0x1L\n\
         BEGIN\n\
           BLOCK \"StringFileInfo\"\n\
           BEGIN\n\
             BLOCK \"040C04B0\"\n\
             BEGIN\n\
               VALUE \"CompanyName\", \"Binamp\"\n\
               VALUE \"FileDescription\", \"Programme d'installation de Binamp\"\n\
               VALUE \"FileVersion\", \"{ver4}\"\n\
               VALUE \"InternalName\", \"Binamp-Setup\"\n\
               VALUE \"LegalCopyright\", \"0BSD\"\n\
               VALUE \"OriginalFilename\", \"Binamp-Setup.exe\"\n\
               VALUE \"ProductName\", \"Binamp\"\n\
               VALUE \"ProductVersion\", \"{pkg_ver}\"\n\
             END\n\
           END\n\
           BLOCK \"VarFileInfo\"\n\
           BEGIN\n\
             VALUE \"Translation\", 0x040C, 1200\n\
           END\n\
         END\n"
    ));
    if rc_contenu.is_empty() {
        return;
    }
    let rc_file = out.join("setup.rc");
    let res_file = out.join("setup.res");
    if fs::write(&rc_file, &rc_contenu).is_err() {
        return;
    }
    let ok = Command::new(rc_exe)
        .current_dir(&out)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(&rc_file)
        .status()
        .is_ok_and(|s| s.success());
    if ok && res_file.is_file() {
        println!("cargo:rustc-link-arg-bins={}", res_file.display());
    }
}
