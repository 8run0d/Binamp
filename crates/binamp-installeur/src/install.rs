//! Logique d'installation et de désinstallation de Binamp sous Windows (niveau utilisateur `HKCU`,
//! sans élévation administrateur obligatoire).

use flate2::read::ZlibDecoder;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

/// Binaire `binamp.exe` compressé en zlib lors du build (`BINAMP_PAYLOAD_EXE`).
pub const PAYLOAD_ZLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/binamp.exe.zlib"));

/// Icône `.ico` de Binamp embarquée.
pub const ICONE_ICO: &[u8] = include_bytes!("../../../outils/binamp.ico");

/// Extensions audio prises en charge par l'association optionnelle (lecteur par défaut).
#[cfg_attr(not(windows), allow(dead_code))]
pub const EXTENSIONS_AUDIO: &[&str] = &[
    ".flac", ".mp3", ".wav", ".ogg", ".opus", ".m4a", ".aac", ".aiff", ".aif", ".wma", ".mka",
];

/// Conteneurs vidéo dont la piste audio peut être ajoutée à la playlist par clic droit
/// (jamais associés au double-clic par défaut pour ne pas remplacer le lecteur vidéo).
#[cfg_attr(not(windows), allow(dead_code))]
pub const EXTENSIONS_VIDEO_AUDIO: &[&str] = &[
    ".mp4", ".m4v", ".mkv", ".webm", ".mov", ".avi", ".wmv", ".ts", ".m2ts", ".mts",
];

#[cfg_attr(not(windows), allow(dead_code))]
pub const EXTENSION_PLAYLIST: &str = ".playlist";

#[derive(Clone, Debug)]
pub struct OptionsInstallation {
    pub dossier: PathBuf,
    pub associer_fichiers: bool,
    pub icone_bureau: bool,
    pub raccourci_menu: bool,
    pub inscrire_desinstallation: bool,
}

impl Default for OptionsInstallation {
    fn default() -> Self {
        Self {
            dossier: dossier_installation_defaut(),
            associer_fichiers: true,
            icone_bureau: true,
            raccourci_menu: true,
            inscrire_desinstallation: true,
        }
    }
}

/// Emplacement par défaut : `%LOCALAPPDATA%\Programs\Binamp` (installation utilisateur sans UAC).
pub fn dossier_installation_defaut() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        return PathBuf::from(local).join("Programs").join("Binamp");
    }
    if let Some(home) = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .filter(|v| !v.is_empty())
    {
        return PathBuf::from(home).join("Binamp");
    }
    PathBuf::from("Binamp")
}

/// Décompresse le payload zlib dans `destination` (en vérifiant qu'il n'est pas vide).
pub fn extraire_binamp(destination: &Path) -> Result<u64, String> {
    if PAYLOAD_ZLIB.is_empty() {
        return Err(
            "Cet exécutable a été compilé sans binaire Binamp embarqué (BINAMP_PAYLOAD_EXE absent)."
                .into(),
        );
    }
    let mut decodeur = ZlibDecoder::new(PAYLOAD_ZLIB);
    let mut sortie =
        File::create(destination).map_err(|e| format!("Création de {} impossible : {e}", destination.display()))?;
    io::copy(&mut decodeur, &mut sortie)
        .map_err(|e| format!("Extraction de {} impossible : {e}", destination.display()))
}

/// Exécute l'installation complète avec compte rendu d'avancement `(pourcent 0..=100, libellé)`.
pub fn executer_installation<F>(opts: &OptionsInstallation, mut progres: F) -> Result<PathBuf, String>
where
    F: FnMut(u32, &str),
{
    progres(5, "Préparation du dossier d'installation…");
    fs::create_dir_all(&opts.dossier)
        .map_err(|e| format!("Impossible de créer {} : {e}", opts.dossier.display()))?;

    let chemin_exe = opts.dossier.join("binamp.exe");
    let chemin_ico = opts.dossier.join("binamp.ico");
    let chemin_desinst = opts.dossier.join("desinstaller.exe");

    progres(20, "Extraction de Binamp…");
    let octets = extraire_binamp(&chemin_exe)?;

    progres(55, "Installation de l'icône et du désinstalleur…");
    fs::write(&chemin_ico, ICONE_ICO)
        .map_err(|e| format!("Écriture de {} impossible : {e}", chemin_ico.display()))?;

    if let Ok(courant) = std::env::current_exe() {
        // Ne pas tenter de s'écraser soi-même si lancé depuis le dossier cible
        if courant != chemin_desinst {
            let _ = fs::copy(&courant, &chemin_desinst);
        }
    }

    #[cfg(windows)]
    {
        progres(70, "Création des raccourcis…");
        windows_impl::creer_raccourcis(opts, &chemin_exe, &chemin_ico, &chemin_desinst)?;

        if opts.associer_fichiers {
            progres(85, "Association des fichiers audio…");
            windows_impl::enregistrer_associations(&chemin_exe, &chemin_ico)?;
        }

        if opts.inscrire_desinstallation || opts.associer_fichiers {
            progres(89, "Ajout au menu contextuel Windows…");
            windows_impl::enregistrer_menu_contextuel(&chemin_exe, &chemin_ico);
        }

        if opts.inscrire_desinstallation {
            progres(93, "Inscription dans les applications Windows…");
            let taille_ko = (octets / 1024).max(1) as u32;
            windows_impl::enregistrer_desinstallation(
                &opts.dossier,
                &chemin_ico,
                &chemin_desinst,
                taille_ko,
            )?;
        }

        windows_impl::notifier_explorateur();
    }

    #[cfg(not(windows))]
    {
        let _ = octets;
    }

    progres(100, "Installation terminée.");
    Ok(chemin_exe)
}

/// Met à jour sur place une installation existante : attend la fermeture de l'ancien `binamp.exe`
/// (jusqu'à 6 s), remplace le binaire et le désinstalleur, puis met à jour le registre.
pub fn executer_mise_a_jour(dossier_explicite: Option<&Path>) -> Result<PathBuf, String> {
    let dossier = match dossier_explicite {
        Some(p) => p.to_path_buf(),
        None => {
            #[cfg(windows)]
            {
                windows_impl::lire_dossier_installe().unwrap_or_else(dossier_installation_defaut)
            }
            #[cfg(not(windows))]
            {
                dossier_installation_defaut()
            }
        }
    };
    fs::create_dir_all(&dossier)
        .map_err(|e| format!("Impossible de créer {} : {e}", dossier.display()))?;

    let chemin_exe = dossier.join("binamp.exe");
    let chemin_ico = dossier.join("binamp.ico");
    let chemin_desinst = dossier.join("desinstaller.exe");

    let mut dernier_err = String::new();
    let mut octets = 0_u64;
    for _ in 0..40 {
        match extraire_binamp(&chemin_exe) {
            Ok(n) => {
                octets = n;
                dernier_err.clear();
                break;
            }
            Err(e) => {
                dernier_err = e;
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
        }
    }
    if !dernier_err.is_empty() {
        return Err(dernier_err);
    }

    let _ = fs::write(&chemin_ico, ICONE_ICO);
    if let Ok(courant) = std::env::current_exe() {
        if courant != chemin_desinst {
            let _ = fs::copy(&courant, &chemin_desinst);
        }
    }

    #[cfg(windows)]
    {
        let taille_ko = (octets / 1024).max(1) as u32;
        let _ = windows_impl::enregistrer_desinstallation(
            &dossier,
            &chemin_ico,
            &chemin_desinst,
            taille_ko,
        );
        windows_impl::lancer_binamp(&chemin_exe);
    }
    #[cfg(not(windows))]
    {
        let _ = octets;
    }

    Ok(chemin_exe)
}

/// Désinstalle Binamp : retire les raccourcis, les clés `HKCU` et les fichiers installés.
pub fn executer_desinstallation(dossier_explicite: Option<&Path>, silencieux: bool) -> Result<(), String> {
    let dossier = match dossier_explicite {
        Some(p) => p.to_path_buf(),
        None => {
            #[cfg(windows)]
            {
                windows_impl::lire_dossier_installe()
                    .or_else(|| std::env::current_exe().ok()?.parent().map(Path::to_path_buf))
                    .unwrap_or_else(dossier_installation_defaut)
            }
            #[cfg(not(windows))]
            {
                dossier_installation_defaut()
            }
        }
    };

    #[cfg(windows)]
    {
        windows_impl::supprimer_raccourcis();
        windows_impl::supprimer_associations();
        windows_impl::supprimer_desinstallation();
        windows_impl::notifier_explorateur();
    }

    let _ = fs::remove_file(dossier.join("binamp.exe"));
    let _ = fs::remove_file(dossier.join("binamp.ico"));

    #[cfg(windows)]
    {
        let _ = silencieux;
        windows_impl::planifier_nettoyage_dossier(&dossier);
    }
    #[cfg(not(windows))]
    {
        let _ = silencieux;
        let _ = fs::remove_dir_all(&dossier);
    }
    Ok(())
}

#[cfg(windows)]
pub mod windows_impl {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW,
        RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_WRITE, REG_DWORD,
        REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
    };
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub fn vers_utf16(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn ecrire_reg_sz(sous_cle: &str, nom: Option<&str>, valeur: &str) -> Result<(), String> {
        let mut hkey: HKEY = std::ptr::null_mut();
        let cle_w = vers_utf16(sous_cle);
        let rc = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                cle_w.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut hkey,
                std::ptr::null_mut(),
            )
        };
        if rc != ERROR_SUCCESS {
            return Err(format!("Registre ({sous_cle}) : erreur {rc}"));
        }
        let nom_w = nom.map(vers_utf16);
        let val_w = vers_utf16(valeur);
        let rc_set = unsafe {
            RegSetValueExW(
                hkey,
                nom_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
                0,
                REG_SZ,
                val_w.as_ptr() as *const u8,
                (val_w.len() * 2) as u32,
            )
        };
        unsafe {
            RegCloseKey(hkey);
        }
        if rc_set != ERROR_SUCCESS {
            return Err(format!("Registre écriture ({sous_cle}) : erreur {rc_set}"));
        }
        Ok(())
    }

    fn ecrire_reg_dword(sous_cle: &str, nom: &str, valeur: u32) -> Result<(), String> {
        let mut hkey: HKEY = std::ptr::null_mut();
        let cle_w = vers_utf16(sous_cle);
        let rc = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                cle_w.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut hkey,
                std::ptr::null_mut(),
            )
        };
        if rc != ERROR_SUCCESS {
            return Err(format!("Registre ({sous_cle}) : erreur {rc}"));
        }
        let nom_w = vers_utf16(nom);
        let octets = valeur.to_le_bytes();
        let rc_set = unsafe {
            RegSetValueExW(
                hkey,
                nom_w.as_ptr(),
                0,
                REG_DWORD,
                octets.as_ptr(),
                octets.len() as u32,
            )
        };
        unsafe {
            RegCloseKey(hkey);
        }
        if rc_set != ERROR_SUCCESS {
            return Err(format!("Registre DWORD ({sous_cle}) : erreur {rc_set}"));
        }
        Ok(())
    }

    fn supprimer_cle(sous_cle: &str) {
        let cle_w = vers_utf16(sous_cle);
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, cle_w.as_ptr());
        }
    }

    fn supprimer_valeur(sous_cle: &str, nom: &str) {
        let mut hkey: HKEY = std::ptr::null_mut();
        let cle_w = vers_utf16(sous_cle);
        let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, cle_w.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) };
        if rc == ERROR_SUCCESS {
            let nom_w = vers_utf16(nom);
            unsafe {
                let _ = RegDeleteValueW(hkey, nom_w.as_ptr());
                RegCloseKey(hkey);
            }
        }
    }

    pub fn lire_dossier_installe() -> Option<PathBuf> {
        let cle_w = vers_utf16(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Binamp");
        let nom_w = vers_utf16("InstallLocation");
        let mut taille: u32 = 0;
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                cle_w.as_ptr(),
                nom_w.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut taille,
            )
        };
        if rc != ERROR_SUCCESS || taille < 2 {
            return None;
        }
        let mut buf = vec![0u16; (taille as usize + 1) / 2];
        let rc2 = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                cle_w.as_ptr(),
                nom_w.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut core::ffi::c_void,
                &mut taille,
            )
        };
        if rc2 != ERROR_SUCCESS {
            return None;
        }
        let fin = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..fin]);
        if s.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }

    fn esc_ps(s: &str) -> String {
        s.replace('\'', "''")
    }

    fn enc_utf16_base64(script: &str) -> String {
        let octets: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::with_capacity((octets.len() + 2) / 3 * 4);
        let mut i = 0;
        while i < octets.len() {
            let b0 = octets[i];
            let b1 = if i + 1 < octets.len() { octets[i + 1] } else { 0 };
            let b2 = if i + 2 < octets.len() { octets[i + 2] } else { 0 };
            out.push(TABLE[(b0 >> 2) as usize] as char);
            out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
            out.push(if i + 1 < octets.len() {
                TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char
            } else {
                '='
            });
            out.push(if i + 2 < octets.len() {
                TABLE[(b2 & 0x3f) as usize] as char
            } else {
                '='
            });
            i += 3;
        }
        out
    }

    fn dossier_bureau() -> Option<PathBuf> {
        let user = std::env::var_os("USERPROFILE")?;
        let d = PathBuf::from(user).join("Desktop");
        if d.is_dir() {
            return Some(d);
        }
        // OneDrive redirige parfois Desktop
        if let Some(od) = std::env::var_os("OneDrive") {
            let base = PathBuf::from(od);
            let d2 = base.join("Desktop");
            if d2.is_dir() {
                return Some(d2);
            }
            let d3 = base.join("Bureau");
            if d3.is_dir() {
                return Some(d3);
            }
        }
        Some(d)
    }

    fn dossier_menu_demarrer() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(
            PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Binamp"),
        )
    }

    pub fn creer_raccourcis(
        opts: &OptionsInstallation,
        exe: &Path,
        ico: &Path,
        desinst: &Path,
    ) -> Result<(), String> {
        let mut lignes = vec!["$ws = New-Object -ComObject WScript.Shell".to_string()];
        let exe_s = esc_ps(&exe.to_string_lossy());
        let ico_s = esc_ps(&ico.to_string_lossy());
        let dir_s = esc_ps(&opts.dossier.to_string_lossy());
        let desinst_s = esc_ps(&desinst.to_string_lossy());

        if opts.icone_bureau {
            if let Some(bureau) = dossier_bureau() {
                let lnk = esc_ps(&bureau.join("Binamp.lnk").to_string_lossy());
                lignes.push(format!(
                    "$s = $ws.CreateShortcut('{lnk}'); \
                     $s.TargetPath = '{exe_s}'; \
                     $s.WorkingDirectory = '{dir_s}'; \
                     $s.IconLocation = '{ico_s},0'; \
                     $s.Description = 'Binamp — lecteur audio natif'; \
                     $s.Save()"
                ));
            }
        }

        if opts.raccourci_menu {
            if let Some(menu) = dossier_menu_demarrer() {
                let _ = fs::create_dir_all(&menu);
                let lnk = esc_ps(&menu.join("Binamp.lnk").to_string_lossy());
                lignes.push(format!(
                    "$s = $ws.CreateShortcut('{lnk}'); \
                     $s.TargetPath = '{exe_s}'; \
                     $s.WorkingDirectory = '{dir_s}'; \
                     $s.IconLocation = '{ico_s},0'; \
                     $s.Description = 'Binamp — lecteur audio natif'; \
                     $s.Save()"
                ));
                if desinst.is_file() {
                    let lnk_u = esc_ps(&menu.join("Désinstaller Binamp.lnk").to_string_lossy());
                    lignes.push(format!(
                        "$s = $ws.CreateShortcut('{lnk_u}'); \
                         $s.TargetPath = '{desinst_s}'; \
                         $s.Arguments = '--desinstaller'; \
                         $s.WorkingDirectory = '{dir_s}'; \
                         $s.IconLocation = '{ico_s},0'; \
                         $s.Description = 'Désinstaller Binamp'; \
                         $s.Save()"
                    ));
                }
            }
        }

        if lignes.len() <= 1 {
            return Ok(());
        }

        let enc = enc_utf16_base64(&lignes.join("; "));
        let st = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &enc])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("Création des raccourcis impossible : {e}"))?;
        if !st.success() {
            return Err("La création des raccourcis Windows a échoué.".into());
        }
        Ok(())
    }

    pub fn supprimer_raccourcis() {
        if let Some(bureau) = dossier_bureau() {
            let _ = fs::remove_file(bureau.join("Binamp.lnk"));
        }
        if let Some(menu) = dossier_menu_demarrer() {
            let _ = fs::remove_dir_all(&menu);
        }
    }

    pub fn enregistrer_associations(exe: &Path, ico: &Path) -> Result<(), String> {
        let exe_s = exe.to_string_lossy();
        let ico_s = ico.to_string_lossy();
        let cmd_ouvrir = format!("\"{exe_s}\" \"%1\"");
        let cmd_ajouter = format!("\"{exe_s}\" --ajouter \"%1\"");
        let cmd_icone = format!("\"{ico_s}\",0");

        // ProgID audio
        ecrire_reg_sz(r"Software\Classes\Binamp.Audio", None, "Fichier audio (Binamp)")?;
        ecrire_reg_sz(r"Software\Classes\Binamp.Audio\DefaultIcon", None, &cmd_icone)?;
        ecrire_reg_sz(r"Software\Classes\Binamp.Audio\shell", None, "open")?;
        ecrire_reg_sz(r"Software\Classes\Binamp.Audio\shell\open", None, "Lire avec Binamp")?;
        ecrire_reg_sz(
            r"Software\Classes\Binamp.Audio\shell\open\command",
            None,
            &cmd_ouvrir,
        )?;
        ecrire_reg_sz(
            r"Software\Classes\Binamp.Audio\shell\BinampAjouter",
            None,
            "Ajouter à la playlist Binamp",
        )?;
        ecrire_reg_sz(
            r"Software\Classes\Binamp.Audio\shell\BinampAjouter",
            Some("Icon"),
            &ico_s,
        )?;
        ecrire_reg_sz(
            r"Software\Classes\Binamp.Audio\shell\BinampAjouter\command",
            None,
            &cmd_ajouter,
        )?;

        // ProgID playlist
        ecrire_reg_sz(r"Software\Classes\Binamp.Playlist", None, "Playlist Binamp")?;
        ecrire_reg_sz(r"Software\Classes\Binamp.Playlist\DefaultIcon", None, &cmd_icone)?;
        ecrire_reg_sz(
            r"Software\Classes\Binamp.Playlist\shell\open\command",
            None,
            &cmd_ouvrir,
        )?;

        // Applications enregistrées (pour Paramètres -> Applications par défaut)
        ecrire_reg_sz(r"Software\Binamp\Capabilities", Some("ApplicationName"), "Binamp")?;
        ecrire_reg_sz(
            r"Software\Binamp\Capabilities",
            Some("ApplicationDescription"),
            "Lecteur audio natif léger",
        )?;
        ecrire_reg_sz(
            r"Software\RegisteredApplications",
            Some("Binamp"),
            r"Software\Binamp\Capabilities",
        )?;

        // App Paths pour lancer `binamp` depuis Exécuter / Explorateur
        ecrire_reg_sz(
            r"Software\Microsoft\Windows\CurrentVersion\App Paths\binamp.exe",
            None,
            &exe_s,
        )?;

        for ext in EXTENSIONS_AUDIO {
            let cle_ext = format!(r"Software\Classes\{ext}");
            let cle_owp = format!(r"Software\Classes\{ext}\OpenWithProgids");
            let _ = ecrire_reg_sz(&cle_ext, None, "Binamp.Audio");
            let _ = ecrire_reg_sz(&cle_owp, Some("Binamp.Audio"), "");
            let _ = ecrire_reg_sz(
                r"Software\Binamp\Capabilities\FileAssociations",
                Some(ext),
                "Binamp.Audio",
            );
        }

        let cle_pl = format!(r"Software\Classes\{EXTENSION_PLAYLIST}");
        let cle_pl_owp = format!(r"Software\Classes\{EXTENSION_PLAYLIST}\OpenWithProgids");
        let _ = ecrire_reg_sz(&cle_pl, None, "Binamp.Playlist");
        let _ = ecrire_reg_sz(&cle_pl_owp, Some("Binamp.Playlist"), "");
        let _ = ecrire_reg_sz(
            r"Software\Binamp\Capabilities\FileAssociations",
            Some(EXTENSION_PLAYLIST),
            "Binamp.Playlist",
        );

        Ok(())
    }

    /// Ajoute l'entrée clic droit « Ajouter à la playlist Binamp » dans l'Explorateur Windows
    /// pour les fichiers audio, les conteneurs vidéo (piste son) et les dossiers (sans modifier le lecteur par défaut).
    pub fn enregistrer_menu_contextuel(exe: &Path, ico: &Path) {
        let exe_s = exe.to_string_lossy();
        let ico_s = ico.to_string_lossy();
        let cmd_ajouter = format!("\"{exe_s}\" --ajouter \"%1\"");

        for ext in EXTENSIONS_AUDIO.iter().chain(EXTENSIONS_VIDEO_AUDIO.iter()) {
            let cle_ctx = format!(r"Software\Classes\SystemFileAssociations\{ext}\shell\BinampAjouter");
            let _ = ecrire_reg_sz(&cle_ctx, None, "Ajouter à la playlist Binamp");
            let _ = ecrire_reg_sz(&cle_ctx, Some("Icon"), &ico_s);
            let _ = ecrire_reg_sz(&format!(r"{cle_ctx}\command"), None, &cmd_ajouter);
        }

        let cle_dir = r"Software\Classes\Directory\shell\BinampAjouter";
        let _ = ecrire_reg_sz(cle_dir, None, "Ajouter à la playlist Binamp");
        let _ = ecrire_reg_sz(cle_dir, Some("Icon"), &ico_s);
        let _ = ecrire_reg_sz(&format!(r"{cle_dir}\command"), None, &cmd_ajouter);
    }

    pub fn supprimer_associations() {
        supprimer_cle(r"Software\Classes\Binamp.Audio");
        supprimer_cle(r"Software\Classes\Binamp.Playlist");
        supprimer_cle(r"Software\Binamp");
        supprimer_cle(r"Software\Microsoft\Windows\CurrentVersion\App Paths\binamp.exe");
        supprimer_valeur(r"Software\RegisteredApplications", "Binamp");
        for ext in EXTENSIONS_AUDIO.iter().chain(EXTENSIONS_VIDEO_AUDIO.iter()) {
            supprimer_valeur(&format!(r"Software\Classes\{ext}\OpenWithProgids"), "Binamp.Audio");
            supprimer_cle(&format!(
                r"Software\Classes\SystemFileAssociations\{ext}\shell\BinampAjouter"
            ));
        }
        supprimer_cle(r"Software\Classes\Directory\shell\BinampAjouter");
        supprimer_valeur(
            &format!(r"Software\Classes\{EXTENSION_PLAYLIST}\OpenWithProgids"),
            "Binamp.Playlist",
        );
    }

    pub fn enregistrer_desinstallation(
        dossier: &Path,
        ico: &Path,
        desinst: &Path,
        taille_ko: u32,
    ) -> Result<(), String> {
        let cle = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Binamp";
        ecrire_reg_sz(cle, Some("DisplayName"), "Binamp")?;
        ecrire_reg_sz(cle, Some("DisplayVersion"), env!("CARGO_PKG_VERSION"))?;
        ecrire_reg_sz(cle, Some("Publisher"), "Bruno Del Piero (bdp)")?;
        ecrire_reg_sz(cle, Some("DisplayIcon"), &ico.to_string_lossy())?;
        ecrire_reg_sz(cle, Some("InstallLocation"), &dossier.to_string_lossy())?;
        ecrire_reg_sz(
            cle,
            Some("UninstallString"),
            &format!("\"{}\" --desinstaller", desinst.to_string_lossy()),
        )?;
        ecrire_reg_sz(
            cle,
            Some("QuietUninstallString"),
            &format!("\"{}\" --desinstaller --silencieux", desinst.to_string_lossy()),
        )?;
        ecrire_reg_dword(cle, "EstimatedSize", taille_ko)?;
        ecrire_reg_dword(cle, "NoModify", 1)?;
        ecrire_reg_dword(cle, "NoRepair", 1)?;
        Ok(())
    }

    pub fn supprimer_desinstallation() {
        supprimer_cle(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Binamp");
    }

    pub fn notifier_explorateur() {
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
    }

    pub fn planifier_nettoyage_dossier(dossier: &Path) {
        let desinst = dossier.join("desinstaller.exe");
        let cmd = format!(
            "ping 127.0.0.1 -n 2 > nul & del /F /Q \"{}\" > nul 2>&1 & rmdir \"{}\" > nul 2>&1",
            desinst.display(),
            dossier.display()
        );
        let _ = Command::new("cmd.exe")
            .args(["/C", &cmd])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    pub fn lancer_binamp(exe: &Path) {
        let _ = Command::new(exe)
            .current_dir(exe.parent().unwrap_or_else(|| Path::new(".")))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}
