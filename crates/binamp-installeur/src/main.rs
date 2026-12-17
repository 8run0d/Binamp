//! Programme d'installation autonome Windows pour Binamp (`Binamp-Setup.exe`).

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod install;
#[cfg(windows)]
mod ui;

use install::{
    executer_desinstallation, executer_installation, executer_mise_a_jour,
    executer_nettoyage_admin_cibles, OptionsInstallation,
};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut silencieux = false;
    // Si l'exécutable est lancé directement sous le nom `desinstaller.exe` (sans `--desinstaller`),
    // basculer automatiquement en mode désinstallation au lieu de relancer l'installeur.
    let mut desinstaller = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
        .is_some_and(|nom| nom.contains("desinst") || nom.contains("uninst"));
    let mut mise_a_jour = false;
    let mut nettoyer_admin = false;
    let mut cibles_admin: Vec<PathBuf> = Vec::new();
    let mut rapport_admin: Option<PathBuf> = None;
    let mut test_ui = false;
    let mut opts = OptionsInstallation::default();
    let mut dossier_explicite: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--silencieux" | "/S" => silencieux = true,
            "--desinstaller" | "--uninstall" => desinstaller = true,
            "--maj" | "--update" => mise_a_jour = true,
            "--nettoyer-admin" => nettoyer_admin = true,
            "--cible" => {
                i += 1;
                if let Some(c) = args.get(i) {
                    cibles_admin.push(PathBuf::from(c));
                }
            }
            "--rapport" => {
                i += 1;
                if let Some(r) = args.get(i) {
                    rapport_admin = Some(PathBuf::from(r));
                }
            }
            "--test-ui" => test_ui = true,
            "--sans-bureau" => opts.icone_bureau = false,
            "--sans-menu" => opts.raccourci_menu = false,
            "--sans-assoc" => opts.associer_fichiers = false,
            "--sans-registre" => opts.inscrire_desinstallation = false,
            "--minimal" => opts.appliquer_minimal(),
            "--sans-themes" => opts.installer_themes = false,
            "--sans-decos" => opts.installer_decos = false,
            "--sans-visus" => opts.installer_visus = false,
            "--sans-fx" => opts.installer_fx = false,
            "--reinitialiser-reglages" | "--clean" => opts.reinitialiser_reglages = true,
            "--dossier" => {
                i += 1;
                if let Some(d) = args.get(i) {
                    let p = PathBuf::from(d);
                    opts.dossier = p.clone();
                    dossier_explicite = Some(p);
                }
            }
            _ => {}
        }
        i += 1;
    }

    if nettoyer_admin {
        if let Err(err) = executer_nettoyage_admin_cibles(&cibles_admin, rapport_admin.as_deref()) {
            eprintln!("erreur nettoyage administrateur Binamp : {err}");
            std::process::exit(1);
        }
        return;
    }

    if mise_a_jour {
        if let Err(err) = executer_mise_a_jour(dossier_explicite.as_deref()) {
            eprintln!("erreur mise à jour Binamp : {err}");
            std::process::exit(1);
        }
        return;
    }

    if silencieux {
        let res = if desinstaller {
            executer_desinstallation(dossier_explicite.as_deref(), true, opts.reinitialiser_reglages)
        } else {
            executer_installation(&opts, |_, _| {}).map(|_| ())
        };
        if let Err(err) = res {
            eprintln!("erreur installeur Binamp : {err}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(windows)]
    {
        let code = if test_ui {
            ui::tester_navigation_cachee()
        } else if desinstaller {
            ui::lancer_desinstallation_ui()
        } else {
            ui::lancer_assistant()
        };
        std::process::exit(code);
    }

    #[cfg(not(windows))]
    {
        let _ = test_ui;
        eprintln!("Binamp-Setup est un installeur Windows (utiliser --silencieux pour tester hors Windows).");
        std::process::exit(2);
    }
}
