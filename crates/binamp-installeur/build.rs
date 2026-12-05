//! Prépare le payload compressé de `binamp.exe` (si `BINAMP_PAYLOAD_EXE` est fourni)
//! et embarque l'icône Windows + le manifeste Common-Controls v6 / PerMonitorV2.

use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const MANIFESTE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="0.1.0.0" processorArchitecture="*" name="bdp.Binamp.Setup" type="win32"/>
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

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    preparer_payload(&out);

    let ico = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../outils/binamp.ico");
    println!("cargo:rerun-if-changed={}", ico.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let Some(rc_exe) = trouver_rc() else { return };

    let mut rc_contenu = String::new();
    let manifest_out = out.join("app.manifest");
    if fs::write(&manifest_out, MANIFESTE).is_ok() {
        rc_contenu.push_str("1 24 \"app.manifest\"\n");
    }
    if ico.is_file() {
        let ico_out = out.join("app.ico");
        if fs::copy(&ico, &ico_out).is_ok() {
            rc_contenu.push_str("1 ICON \"app.ico\"\n");
        }
    }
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
