//! Embarque l'icône Windows (`.ico`) dans la ressource Win32 de l'exécutable.

use std::path::{Path, PathBuf};
use std::process::Command;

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
    let mut versions: Vec<PathBuf> = std::fs::read_dir(kits)
        .ok()?
        .flatten()
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    versions.sort();
    versions.pop()
}

fn main() {
    let ico = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../outils/binamp.ico");
    println!("cargo:rerun-if-changed={}", ico.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !ico.is_file() {
        return;
    }
    let Some(rc_exe) = trouver_rc() else { return };
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let ico_out = out.join("app.ico");
    let rc_file = out.join("app.rc");
    let res_file = out.join("app.res");
    if std::fs::copy(&ico, &ico_out).is_err() {
        return;
    }
    if std::fs::write(&rc_file, "1 ICON \"app.ico\"\n").is_err() {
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
