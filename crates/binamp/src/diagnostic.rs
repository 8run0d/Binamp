//! Journal de démarrage et rapport de crash lisible pour l'utilisateur final.
//!
//! Écrit chaque jalon du démarrage dans le dossier de configuration (`binamp.log`) avec flush
//! immédiat, et dépose automatiquement `binamp-rapport-erreur.txt` sur le Bureau (+ boîte de
//! dialogue native sous Windows) en cas d'erreur de lancement, de panic, ou d'arrêt brutal
//! détecté au lancement précédent.

use std::backtrace::Backtrace;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static ETAT_DIAG: OnceLock<Mutex<EtatDiagnostic>> = OnceLock::new();

struct EtatDiagnostic {
    version: String,
    fichier_journal: Option<PathBuf>,
    lignes: Vec<String>,
    rapport_deja_affiche: bool,
}

fn horodatage_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Emplacement du journal courant :
/// - Windows : `%LOCALAPPDATA%\binamp\journaux\binamp.log` (séparation stricte données locales / roaming) ;
/// - Linux : `$XDG_STATE_HOME/binamp/journaux/binamp.log` (défaut `~/.local/state/binamp/journaux/binamp.log`).
pub fn chemin_journal_courant() -> Option<PathBuf> {
    if let Some(dossiers) = cibles::DossiersApplication::courant("binamp", "net.brunod.binamp") {
        return Some(dossiers.journaux.join("binamp.log"));
    }
    let base = dirs::data_local_dir().or_else(dirs::config_dir)?;
    Some(base.join("binamp").join("journaux").join("binamp.log"))
}

/// Emplacement du rapport d'erreur facile à récupérer pour l'utilisateur (sur le Bureau).
pub fn chemin_rapport_bureau() -> Option<PathBuf> {
    if let Some(bureau) = dirs::desktop_dir() {
        if bureau.is_dir() {
            return Some(bureau.join("binamp-rapport-erreur.txt"));
        }
    }
    #[cfg(windows)]
    {
        if let Some(od) = std::env::var_os("OneDrive") {
            let base = PathBuf::from(od);
            for nom in ["Desktop", "Bureau"] {
                let cand = base.join(nom);
                if cand.is_dir() {
                    return Some(cand.join("binamp-rapport-erreur.txt"));
                }
            }
        }
    }
    dirs::home_dir().map(|h| h.join("binamp-rapport-erreur.txt"))
}

fn ecrire_ligne_fichier(chemin: &Path, ligne: &str) {
    if let Some(parent) = chemin.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(chemin) {
        let _ = writeln!(f, "{ligne}");
        let _ = f.flush();
    }
}

/// Détecte si le journal du lancement précédent a été interrompu brutalement avant d'être prêt
/// (par exemple crash natif d'un pilote GPU ou arrêt forcé par un antivirus).
pub fn journal_precedent_interrompu(contenu: &str) -> bool {
    let a_demarre = contenu.contains("[ETAPE] Demarrage");
    let a_fini = contenu.contains("[ETAPE] Binamp pret")
        || contenu.contains("[ETAPE] Arret normal")
        || contenu.contains("[ERREUR]")
        || contenu.contains("[PANIC]");
    a_demarre && !a_fini
}

/// Initialise le journal de session et le hook de panic global (ne fait rien en mode capture/tests).
pub fn installer(version: &str) {
    let chemin_log = chemin_journal_courant();

    // Si le lancement précédent s'est arrêté brutalement avant d'être prêt, copier sa trace sur le Bureau
    if let Some(ref p) = chemin_log {
        if let Ok(ancien) = fs::read_to_string(p) {
            if journal_precedent_interrompu(&ancien) {
                if let Some(bureau) = chemin_rapport_bureau() {
                    let msg = format!(
                        "=== Binamp : le lancement precedent s'est ferme brutalement ===\r\n\
                         (Cause probable : pilote graphique, antivirus ou interruption systeme)\r\n\r\n\
                         {ancien}\r\n"
                    );
                    let _ = fs::write(&bureau, msg);
                }
            }
        }
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(p, "");
    }

    let entete = vec![
        format!("=== Journal Binamp ({version}) ==="),
        format!(
            "OS : {} / {} | horodatage_unix : {}",
            std::env::consts::OS,
            std::env::consts::ARCH,
            horodatage_s()
        ),
        format!(
            "Executable : {}",
            std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "inconnu".into())
        ),
        format!(
            "Variables GPU : WGPU_BACKEND={:?} BVUE_ADAPTATEUR={:?} BVUE_LOGICIEL={:?}",
            std::env::var("WGPU_BACKEND").ok(),
            std::env::var("BVUE_ADAPTATEUR").ok(),
            std::env::var("BVUE_LOGICIEL").ok()
        ),
    ];

    if let Some(ref p) = chemin_log {
        for l in &entete {
            ecrire_ligne_fichier(p, l);
        }
    }

    let _ = ETAT_DIAG.set(Mutex::new(EtatDiagnostic {
        version: version.to_string(),
        fichier_journal: chemin_log,
        lignes: entete,
        rapport_deja_affiche: false,
    }));

    noter_etape("Demarrage");

    let ancien_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let emplacement = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "inconnu".into());
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic sans message texte".into()
        };
        let bt = Backtrace::force_capture();
        let resume = format!("Arrêt inattendu (panic) à {emplacement} : {payload}");
        let detail = format!("[PANIC] {emplacement} : {payload}\n\nPile d'appel :\n{bt}");
        signaler_echec(&resume, &detail);
        ancien_hook(info);
    }));
}

/// Enregistre une étape franchie dans le journal (flush immédiat sur disque).
pub fn noter_etape(etape: &str) {
    let ligne = format!("[ETAPE] {etape}");
    if let Some(cell) = ETAT_DIAG.get() {
        if let Ok(mut st) = cell.lock() {
            if let Some(ref p) = st.fichier_journal {
                ecrire_ligne_fichier(p, &ligne);
            }
            st.lignes.push(ligne);
        }
    }
}

/// Enregistre le relevé GPU fourni par BVue une fois la toile ouverte.
pub fn noter_releve_gpu() {
    let releve = hote::gpu::releve();
    let erreurs = hote::gpu::erreurs();
    if let Some(cell) = ETAT_DIAG.get() {
        if let Ok(mut st) = cell.lock() {
            for r in releve {
                let l = format!("[GPU] {r}");
                if let Some(ref p) = st.fichier_journal {
                    ecrire_ligne_fichier(p, &l);
                }
                st.lignes.push(l);
            }
            for e in erreurs {
                let l = format!("[GPU-ERR] {e}");
                if let Some(ref p) = st.fichier_journal {
                    ecrire_ligne_fichier(p, &l);
                }
                st.lignes.push(l);
            }
        }
    }
}

/// Écrit le rapport complet sur le Bureau (+ dans le dossier de config) et affiche une boîte
/// de dialogue native sous Windows pour que l'utilisateur sache immédiatement quoi envoyer.
pub fn signaler_echec(resume: &str, detail_complet: &str) {
    let mut contenu = String::new();
    let mut deja_affiche = false;
    let mut chemin_config: Option<PathBuf> = None;

    if let Some(cell) = ETAT_DIAG.get() {
        if let Ok(mut st) = cell.lock() {
            deja_affiche = st.rapport_deja_affiche;
            st.rapport_deja_affiche = true;
            let l_err = format!("[ERREUR] {resume}");
            if let Some(ref p) = st.fichier_journal {
                ecrire_ligne_fichier(p, &l_err);
                ecrire_ligne_fichier(p, detail_complet);
                chemin_config = Some(p.clone());
            }
            st.lignes.push(l_err);
            for l in &st.lignes {
                contenu.push_str(l);
                contenu.push_str("\r\n");
            }
            contenu.push_str("\r\n--- Diagnostic GPU BVue ---\r\n");
            for r in hote::gpu::releve() {
                contenu.push_str(&r);
                contenu.push_str("\r\n");
            }
            for e in hote::gpu::erreurs() {
                contenu.push_str("ERR: ");
                contenu.push_str(&e);
                contenu.push_str("\r\n");
            }
            contenu.push_str("\r\n--- Détail de l'erreur ---\r\n");
            contenu.push_str(&detail_complet.replace('\n', "\r\n"));
            contenu.push_str("\r\n");
            let _ = &st.version;
        }
    } else {
        contenu = format!("Erreur Binamp : {resume}\r\n\r\n{detail_complet}\r\n");
    }

    let mut chemin_bureau_ecrit: Option<PathBuf> = None;
    if let Some(bureau) = chemin_rapport_bureau() {
        if fs::write(&bureau, &contenu).is_ok() {
            chemin_bureau_ecrit = Some(bureau);
        }
    }
    if let Some(cfg) = chemin_config.as_ref().and_then(|p| p.parent()) {
        let _ = fs::write(cfg.join("binamp-rapport-erreur.txt"), &contenu);
    }

    if !deja_affiche {
        let lieu = chemin_bureau_ecrit
            .or(chemin_config)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "binamp-rapport-erreur.txt".into());
        afficher_boite_erreur_windows(resume, &lieu);
    }
}

#[cfg(windows)]
fn afficher_boite_erreur_windows(resume: &str, chemin_rapport: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut core::ffi::c_void,
            texte: *const u16,
            titre: *const u16,
            flags: u32,
        ) -> i32;
    }

    const MB_OK_ICONERROR: u32 = 0x0000_0010;
    let texte = format!(
        "Binamp n'a pas pu démarrer :\n\n{resume}\n\n\
         Un rapport de diagnostic a été enregistré ici :\n{chemin_rapport}\n\n\
         Vous pouvez envoyer ce fichier tel quel pour corriger le problème."
    );
    let titre = "Binamp — Erreur au démarrage";
    let texte_w: Vec<u16> = OsStr::new(&texte).encode_wide().chain(Some(0)).collect();
    let titre_w: Vec<u16> = OsStr::new(titre).encode_wide().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(null_mut(), texte_w.as_ptr(), titre_w.as_ptr(), MB_OK_ICONERROR);
    }
}

#[cfg(not(windows))]
fn afficher_boite_erreur_windows(resume: &str, chemin_rapport: &str) {
    eprintln!("Erreur Binamp : {resume}\nRapport enregistré : {chemin_rapport}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_journal_interrompu_distingue_crash_brutal_et_session_saine() {
        assert!(journal_precedent_interrompu(
            "=== Journal Binamp ===\n[ETAPE] Demarrage\n[ETAPE] Ouverture fenetre\n"
        ));
        assert!(!journal_precedent_interrompu(
            "=== Journal Binamp ===\n[ETAPE] Demarrage\n[ETAPE] Binamp pret\n"
        ));
        assert!(!journal_precedent_interrompu(
            "=== Journal Binamp ===\n[ETAPE] Demarrage\n[ERREUR] GPU absent\n"
        ));
        assert!(!journal_precedent_interrompu(""));
    }
}
