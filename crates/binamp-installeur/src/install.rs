//! Logique d'installation et de désinstallation de Binamp sous Windows (niveau utilisateur `HKCU`,
//! sans élévation administrateur obligatoire).

use flate2::read::ZlibDecoder;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Binaire `binamp.exe` compressé en zlib lors du build (`BINAMP_PAYLOAD_EXE`).
pub const PAYLOAD_ZLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/binamp.exe.zlib"));

/// Blobs compressés des 4 catégories de packs officiels embarqués hors-ligne.
pub const PACK_THEMES_ZLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pack_themes.bin.zlib"));
pub const PACK_DECOS_ZLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pack_decos.bin.zlib"));
pub const PACK_VISUS_ZLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pack_visus.bin.zlib"));
pub const PACK_FX_ZLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pack_fx.bin.zlib"));

include!(concat!(env!("OUT_DIR"), "/packs_meta.rs"));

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
    /// Catégories de packs officiels à extraire dans `<dossier>/packs/` (toutes cochées par défaut).
    pub installer_themes: bool,
    pub installer_decos: bool,
    pub installer_visus: bool,
    pub installer_fx: bool,
    /// Supprime les anciens réglages utilisateur (`%APPDATA%\binamp`) avant d'installer (décoché par défaut).
    pub reinitialiser_reglages: bool,
}

impl Default for OptionsInstallation {
    fn default() -> Self {
        Self {
            dossier: dossier_installation_defaut(),
            associer_fichiers: true,
            icone_bureau: true,
            raccourci_menu: true,
            inscrire_desinstallation: true,
            installer_themes: true,
            installer_decos: true,
            installer_visus: true,
            installer_fx: true,
            reinitialiser_reglages: false,
        }
    }
}

impl OptionsInstallation {
    /// Désactive l'ensemble des packs additionnels (installation minimale : lecteur seul).
    pub fn appliquer_minimal(&mut self) {
        self.installer_themes = false;
        self.installer_decos = false;
        self.installer_visus = false;
        self.installer_fx = false;
    }

    #[cfg_attr(not(any(windows, test)), allow(dead_code))]
    pub fn est_minimal(&self) -> bool {
        !self.installer_themes
            && !self.installer_decos
            && !self.installer_visus
            && !self.installer_fx
    }
}

/// Normalise un dossier saisi ou lu depuis le registre (retire guillemets, caractères de contrôle
/// et séparateurs finaux redondants qui peuvent déclencher `ERROR_BAD_PATHNAME` sous Windows).
pub fn normaliser_dossier_cible(dossier: &Path) -> PathBuf {
    let brut = dossier.to_string_lossy();
    let propre: String = brut
        .trim()
        .trim_matches('"')
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let propre = propre.trim();
    // Conserver une éventuelle racine `C:\`, sinon retirer les séparateurs finaux parasites
    let sans_fin = if propre.len() > 3 {
        propre.trim_end_matches(['\\', '/'])
    } else {
        propre
    };
    if sans_fin.is_empty() {
        dossier_installation_defaut()
    } else {
        PathBuf::from(sans_fin)
    }
}

/// Crée un dossier de manière sûre sous Windows : retire un éventuel fichier bloquant au même nom,
/// crée niveau par niveau et réessaie brièvement en cas d'erreur transitoire d'un scan antivirus
/// (`os error 5`, `32`, `161`, `183`).
fn creer_dossier_sur(dossier: &Path) -> Result<(), String> {
    if dossier.is_dir() {
        return Ok(());
    }
    if dossier.exists() && !dossier.is_dir() {
        autoriser_ecriture(dossier);
        let _ = fs::remove_file(dossier);
    }

    // Construire progressivement les ancêtres manquants
    let mut a_creer = Vec::new();
    let mut cur = dossier;
    while !cur.as_os_str().is_empty() && !cur.is_dir() {
        a_creer.push(cur.to_path_buf());
        match cur.parent() {
            Some(p) if p != cur => cur = p,
            _ => break,
        }
    }
    a_creer.reverse();

    for niveau in &a_creer {
        if niveau.is_dir() {
            continue;
        }
        if niveau.exists() && !niveau.is_dir() {
            autoriser_ecriture(niveau);
            let _ = fs::remove_file(niveau);
        }
        let mut dernier_err: Option<io::Error> = None;
        for _ in 0..8 {
            if niveau.is_dir() {
                dernier_err = None;
                break;
            }
            match fs::create_dir(niveau) {
                Ok(()) => {
                    dernier_err = None;
                    break;
                }
                Err(e) if niveau.is_dir() => {
                    let _ = e;
                    dernier_err = None;
                    break;
                }
                Err(e) => {
                    dernier_err = Some(e);
                    std::thread::sleep(std::time::Duration::from_millis(160));
                }
            }
        }
        if let Some(e) = dernier_err {
            let code = e.raw_os_error().unwrap_or(0);
            let aide = if matches!(code, 5 | 32 | 161) {
                "\n\nCause fréquente : votre antivirus ou Sécurité Windows bloque l'écriture de \
                 l'installeur dans ce dossier. Essayez d'autoriser Binamp-Setup.exe dans votre \
                 antivirus, choisissez un autre dossier (ex. C:\\Binamp), ou utilisez l'archive \
                 portable Binamp-windows-x86_64-portable.zip (sans installation)."
            } else {
                ""
            };
            return Err(format!(
                "Création de {} impossible : {e}{aide}",
                niveau.display()
            ));
        }
    }
    Ok(())
}

/// Écrit un fichier de manière tolérante aux verrous transitoires d'un scan antivirus.
fn ecrire_fichier_tolerant(cible: &Path, donnees: &[u8]) -> Result<(), String> {
    let mut dernier_err = String::new();
    for _ in 0..6 {
        if cible.exists() {
            autoriser_ecriture(cible);
        }
        match fs::write(cible, donnees) {
            Ok(()) => return Ok(()),
            Err(e) => {
                dernier_err = format!("Écriture de {} impossible : {e}", cible.display());
                std::thread::sleep(std::time::Duration::from_millis(140));
            }
        }
    }
    Err(dernier_err)
}

/// Décompresse un blob pack zlib et écrit les fichiers dans `dossier_dest` sans supprimer/recréer
/// brutalement le dossier parent (évite les blocages NTFS `DELETE_PENDING` et antivirus).
pub fn extraire_pack_categorie(blob_zlib: &[u8], dossier_dest: &Path) -> Result<(usize, u64), String> {
    if blob_zlib.is_empty() {
        return Ok((0, 0));
    }
    let mut dec = ZlibDecoder::new(blob_zlib);
    let mut brut = Vec::new();
    dec.read_to_end(&mut brut)
        .map_err(|e| format!("Décompression du pack impossible : {e}"))?;
    if brut.len() < 4 {
        return Ok((0, 0));
    }
    let nb = u32::from_le_bytes([brut[0], brut[1], brut[2], brut[3]]) as usize;
    if nb == 0 {
        return Ok((0, 0));
    }
    creer_dossier_sur(dossier_dest)?;
    let mut cur = 4usize;
    let mut ecrits = 0usize;
    let mut total_octets = 0u64;
    let mut noms_attendus: Vec<String> = Vec::with_capacity(nb);
    for _ in 0..nb {
        if cur + 4 > brut.len() {
            return Err("Archive de pack tronquée (longueur nom).".into());
        }
        let len_nom =
            u32::from_le_bytes([brut[cur], brut[cur + 1], brut[cur + 2], brut[cur + 3]]) as usize;
        cur += 4;
        if cur + len_nom + 4 > brut.len() {
            return Err("Archive de pack tronquée (nom).".into());
        }
        let nom = std::str::from_utf8(&brut[cur..cur + len_nom])
            .map_err(|_| "Nom de fichier non UTF-8 dans le pack.")?;
        cur += len_nom;
        let len_data =
            u32::from_le_bytes([brut[cur], brut[cur + 1], brut[cur + 2], brut[cur + 3]]) as usize;
        cur += 4;
        if cur + len_data > brut.len() {
            return Err(format!("Données tronquées pour {nom}."));
        }
        if nom.contains('/') || nom.contains('\\') || nom.contains("..") || nom.is_empty() {
            return Err(format!("Nom de fichier interdit dans le pack : {nom}"));
        }
        let cible = dossier_dest.join(nom);
        ecrire_fichier_tolerant(&cible, &brut[cur..cur + len_data])?;
        noms_attendus.push(nom.to_ascii_lowercase());
        cur += len_data;
        ecrits += 1;
        total_octets += len_data as u64;
    }

    // Ménage incrémental : retirer uniquement les anciens fichiers obsolètes de cette catégorie
    if let Ok(entrees) = fs::read_dir(dossier_dest) {
        for e in entrees.flatten() {
            let p = e.path();
            if p.is_file() {
                let nom_min = e.file_name().to_string_lossy().to_ascii_lowercase();
                if !noms_attendus.iter().any(|n| n == &nom_min) {
                    autoriser_ecriture(&p);
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }

    Ok((ecrits, total_octets))
}

/// Retire les attributs lecture seule / caché / système sur un fichier ou un dossier
/// via l'API Win32 native (`SetFileAttributesW`) sous Windows, sans aucun outil externe.
fn autoriser_ecriture(chemin: &Path) {
    #[cfg(windows)]
    {
        windows_impl::lever_attributs_natifs(chemin);
    }
    if let Ok(meta) = fs::metadata(chemin) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(chemin, perms);
        }
    }
}

/// Supprime récursivement autant d'éléments que possible dans `dir` en levant `readonly`
/// et en tolérant qu'un dossier parent soit temporairement verrouillé (ex. Explorateur ouvert
/// ou indexation / MAJ Windows en cours).
fn supprimer_contenu_tolerant(dir: &Path) {
    autoriser_ecriture(dir);
    let Ok(entrees) = fs::read_dir(dir) else {
        return;
    };
    for e in entrees.flatten() {
        let p = e.path();
        autoriser_ecriture(&p);
        if p.is_dir() {
            supprimer_contenu_tolerant(&p);
            let _ = fs::remove_dir(&p);
        } else if fs::remove_file(&p).is_err() {
            // Repli sous Windows : renommer un fichier de config verrouillé pour repartir vierge
            if let Some(nom) = p.file_name().and_then(|n| n.to_str()) {
                if matches!(nom, "reglages.json" | "playlist.playlist") {
                    let backup = dir.join(format!("{nom}.old"));
                    let _ = fs::remove_file(&backup);
                    let _ = fs::rename(&p, &backup);
                }
            }
        }
    }
    let _ = fs::remove_dir(dir);
}

/// Supprime `dir` avec retries courts, levée d'attribut `readonly` et repli fichier par fichier.
fn supprimer_dossier_tolerant(dir: &Path) {
    if !dir.exists() {
        return;
    }
    for _ in 0..5 {
        supprimer_contenu_tolerant(dir);
        if !dir.exists() {
            return;
        }
        if fs::remove_dir_all(dir).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(180));
    }
}

/// Extrait les catégories de packs cochées dans `<dossier>/packs/{themes,decos,visus,fx}/`
/// et retire proprement les catégories décochées sans jamais détruire puis recréer `packs/`
/// dans la même milliseconde (évite les blocages NTFS `DELETE_PENDING` et antivirus).
pub fn installer_packs_selectionnes(opts: &OptionsInstallation) -> Result<(usize, u64), String> {
    let racine_packs = opts.dossier.join("packs");
    let aucun_pack = !opts.installer_themes
        && !opts.installer_decos
        && !opts.installer_visus
        && !opts.installer_fx;
    if aucun_pack {
        if racine_packs.exists() {
            supprimer_dossier_tolerant(&racine_packs);
        }
        return Ok((0, 0));
    }

    creer_dossier_sur(&racine_packs)?;
    let mut nb_total = 0usize;
    let mut octets_total = 0u64;
    let categories: [(bool, &[u8], &str); 4] = [
        (opts.installer_themes, PACK_THEMES_ZLIB, "themes"),
        (opts.installer_decos, PACK_DECOS_ZLIB, "decos"),
        (opts.installer_visus, PACK_VISUS_ZLIB, "visus"),
        (opts.installer_fx, PACK_FX_ZLIB, "fx"),
    ];
    for (actif, blob, sous) in categories {
        let cible = racine_packs.join(sous);
        if actif {
            let (n, o) = extraire_pack_categorie(blob, &cible)?;
            nb_total += n;
            octets_total += o;
        } else if cible.exists() {
            supprimer_dossier_tolerant(&cible);
        }
    }
    Ok((nb_total, octets_total))
}

/// Dossier des réglages utilisateur Binamp (`%APPDATA%\binamp` sous Windows, `~/.config/binamp` sous Linux).
pub fn dossier_reglages_utilisateur() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(|p| PathBuf::from(p).join("binamp"))
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(xdg).join("binamp"));
        }
        std::env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(|h| PathBuf::from(h).join(".config").join("binamp"))
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Debug)]
pub struct ResultatInstallation {
    pub exe: PathBuf,
    pub avertissements: Vec<String>,
}

/// Résultat d'une demande d'élévation UAC pour le nettoyage administrateur.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErreurElevation {
    /// L'utilisateur a cliqué « Non » dans la boîte de dialogue UAC Windows.
    Annule,
    /// Échec technique ou fichier encore verrouillé même avec les droits administrateur.
    Echec(String),
}

/// Vérifie qu'un chemin est sûr avant de le confier au nettoyeur élevé `--nettoyer-admin` :
/// chemin absolu (ou >= 3 composants), sans `..`, ciblant exclusivement un dossier Binamp
/// (ou son sous-dossier `packs`).
pub fn chemin_autorise_nettoyage_admin(chemin: &Path) -> bool {
    if chemin.components().count() < 3 {
        return false;
    }
    for c in chemin.components() {
        if matches!(c, std::path::Component::ParentDir) {
            return false;
        }
    }
    let Some(nom) = chemin.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let nom_min = nom.to_ascii_lowercase();
    if nom_min == "binamp" || nom_min.starts_with("binamp-") || nom_min.starts_with("binamp_") {
        return true;
    }
    if nom_min == "packs" {
        if let Some(parent_nom) = chemin
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
        {
            let p_min = parent_nom.to_ascii_lowercase();
            return p_min == "binamp"
                || p_min.starts_with("binamp-")
                || p_min.starts_with("binamp_");
        }
    }
    false
}

/// Met en forme une liste d'arguments pour `ShellExecuteExW` (guillemets Windows sûrs).
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub fn formater_args_windows(args: &[String]) -> String {
    let mut parties = Vec::with_capacity(args.len());
    for arg in args {
        let propre = arg.trim_end_matches(['\\', '/']);
        let cible = if propre.is_empty() { arg.as_str() } else { propre };
        if cible.is_empty()
            || cible.contains(' ')
            || cible.contains('\t')
            || cible.contains('"')
        {
            let mut s = String::with_capacity(cible.len() + 2);
            s.push('"');
            let mut nb_bs = 0usize;
            for ch in cible.chars() {
                if ch == '\\' {
                    nb_bs += 1;
                } else if ch == '"' {
                    for _ in 0..(nb_bs * 2 + 1) {
                        s.push('\\');
                    }
                    s.push('"');
                    nb_bs = 0;
                } else {
                    for _ in 0..nb_bs {
                        s.push('\\');
                    }
                    nb_bs = 0;
                    s.push(ch);
                }
            }
            for _ in 0..(nb_bs * 2) {
                s.push('\\');
            }
            s.push('"');
            parties.push(s);
        } else {
            parties.push(cible.to_string());
        }
    }
    parties.join(" ")
}

/// Exécute le nettoyage élevé (appelé par le sous-processus `Binamp-Setup.exe --nettoyer-admin`).
/// Utilise exclusivement des API fichiers natives (zéro `taskkill`, `takeown`, `icacls` ou `cmd.exe`).
pub fn executer_nettoyage_admin_cibles(
    cibles: &[PathBuf],
    rapport: Option<&Path>,
) -> Result<(), String> {
    let mut erreurs: Vec<String> = Vec::new();
    for cible in cibles {
        if !chemin_autorise_nettoyage_admin(cible) {
            erreurs.push(format!(
                "Chemin refusé par sécurité pour le nettoyage administrateur : {}",
                cible.display()
            ));
            continue;
        }
        if !cible.exists() {
            continue;
        }
        supprimer_dossier_tolerant(cible);
        if cible.exists() {
            // Vérifie s'il reste réellement un fichier dedans
            let encore_plein = fs::read_dir(cible)
                .map(|mut it| it.next().is_some())
                .unwrap_or(true);
            if encore_plein {
                erreurs.push(format!(
                    "Impossible de supprimer complètement {} même avec les droits administrateur \
                     (vérifiez qu'aucun fichier n'est ouvert ni bloqué par un antivirus).",
                    cible.display()
                ));
            }
        }
    }

    if erreurs.is_empty() {
        Ok(())
    } else {
        let msg = erreurs.join("\n");
        if let Some(r) = rapport {
            let _ = fs::write(r, msg.as_bytes());
        }
        Err(msg)
    }
}

/// Indique si des réglages utilisateur Binamp existent déjà sur ce poste
/// (vrai aussi si le dossier existe mais que ses permissions empêchent la lecture sans élévation).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn reglages_utilisateur_existent() -> bool {
    let Some(dir) = dossier_reglages_utilisateur() else {
        return false;
    };
    if !dir.exists() {
        return false;
    }
    match fs::read_dir(&dir) {
        Ok(mut it) => it.next().is_some(),
        // Accès refusé sur le dossier existant -> il y a bien d'anciens réglages protégés à nettoyer
        Err(_) => true,
    }
}

/// Supprime proprement les réglages utilisateur existants (`%APPDATA%\binamp`),
/// en levant les attributs lecture seule et sans faire échouer l'installation si seul
/// le dossier parent vide reste temporairement verrouillé par Windows / l'Explorateur.
pub fn nettoyer_reglages_utilisateur() -> Result<(), String> {
    let Some(dir) = dossier_reglages_utilisateur() else {
        return Ok(());
    };
    if !dir.is_dir() {
        return Ok(());
    }
    supprimer_dossier_tolerant(&dir);
    // Ne bloquer que si `reglages.json` est toujours en place et impossible à écarter
    if dir.join("reglages.json").is_file() {
        return Err(format!(
            "Impossible de réinitialiser {} : un programme verrouille reglages.json. \
             Fermez Binamp (ou redémarrez Windows) puis réessayez.",
            dir.display()
        ));
    }
    Ok(())
}

/// Nettoie les résidus temporaires d'une ancienne installation dans `dossier`.
fn nettoyer_residus_installation(dossier: &Path) {
    let Ok(entrees) = fs::read_dir(dossier) else {
        return;
    };
    for e in entrees.flatten() {
        let p = e.path();
        let Some(nom) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let min = nom.to_ascii_lowercase();
        if min.ends_with(".old")
            || min.contains(".old.")
            || min.ends_with(".nouveau")
            || min.ends_with(".tmp")
        {
            let _ = fs::remove_file(&p);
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

/// Vérifie que le dossier cible peut être créé et écrit (message clair si droits insuffisants).
fn verifier_dossier_inscriptible(dossier: &Path) -> Result<(), String> {
    fs::create_dir_all(dossier).map_err(|e| {
        format!(
            "Impossible de créer le dossier {} ({e}).\n\
             Choisissez un dossier accessible sans droits administrateur (par exemple {}).",
            dossier.display(),
            dossier_installation_defaut().display()
        )
    })?;
    let sonde = dossier.join(".binamp-test-ecriture.tmp");
    fs::write(&sonde, b"ok").map_err(|e| {
        format!(
            "Accès en écriture refusé dans {} ({e}).\n\
             Choisissez un autre dossier (par exemple {}).",
            dossier.display(),
            dossier_installation_defaut().display()
        )
    })?;
    let _ = fs::remove_file(&sonde);
    Ok(())
}

/// Décompresse le payload zlib dans `destination` de manière atomique et tolérante à une
/// réinstallation pendant que `binamp.exe` tourne (renommage `.old` autorisé sous Windows).
pub fn extraire_binamp(destination: &Path) -> Result<u64, String> {
    if PAYLOAD_ZLIB.is_empty() {
        return Err(
            "Cet exécutable a été compilé sans binaire Binamp embarqué (BINAMP_PAYLOAD_EXE absent)."
                .into(),
        );
    }
    let parent = destination.parent().unwrap_or_else(|| Path::new("."));
    let tmp = parent.join("binamp.exe.nouveau");
    let ancien = parent.join("binamp.exe.old");
    let _ = fs::remove_file(&ancien);

    let octets = {
        let mut decodeur = ZlibDecoder::new(PAYLOAD_ZLIB);
        let mut sortie = File::create(&tmp)
            .map_err(|e| format!("Création de {} impossible : {e}", tmp.display()))?;
        io::copy(&mut decodeur, &mut sortie)
            .map_err(|e| format!("Extraction de {} impossible : {e}", tmp.display()))?
    };

    // Remplacement tolérant : si `binamp.exe` est verrouillé (instance ouverte ou scan transitoire),
    // on le renomme en `.old` (autorisé sous Windows même en cours d'exécution) puis on pose le nouveau.
    let mut dernier_err = String::new();
    for essai in 0..10 {
        if destination.exists() {
            if fs::remove_file(destination).is_err() {
                let _ = fs::remove_file(&ancien);
                let backup = if ancien.exists() {
                    parent.join(format!("binamp.exe.old.{essai}"))
                } else {
                    ancien.clone()
                };
                if let Err(e) = fs::rename(destination, &backup) {
                    dernier_err = format!(
                        "Impossible de remplacer {} ({e}). Fermez Binamp s'il est ouvert puis réessayez.",
                        destination.display()
                    );
                    std::thread::sleep(std::time::Duration::from_millis(150));
                    continue;
                }
            }
        }
        match fs::rename(&tmp, destination) {
            Ok(()) => {
                let _ = fs::remove_file(&ancien);
                return Ok(octets);
            }
            Err(e) => {
                dernier_err = format!(
                    "Impossible d'installer {} ({e}). Fermez Binamp s'il est ouvert puis réessayez.",
                    destination.display()
                );
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
        }
    }
    let _ = fs::remove_file(&tmp);
    Err(dernier_err)
}

/// Exécute l'installation complète avec compte rendu d'avancement `(pourcent 0..=100, libellé)`.
pub fn executer_installation<F>(
    opts: &OptionsInstallation,
    mut progres: F,
) -> Result<ResultatInstallation, String>
where
    F: FnMut(u32, &str),
{
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut avertissements: Vec<String> = Vec::new();
    let dossier = normaliser_dossier_cible(&opts.dossier);
    let mut opts_norm = opts.clone();
    opts_norm.dossier = dossier.clone();

    progres(5, "Préparation du dossier d'installation…");
    verifier_dossier_inscriptible(&dossier)?;
    nettoyer_residus_installation(&dossier);

    if opts_norm.reinitialiser_reglages {
        progres(12, "Nettoyage des anciens réglages utilisateur…");
        nettoyer_reglages_utilisateur()?;
    }

    let chemin_exe = dossier.join("binamp.exe");
    let chemin_ico = dossier.join("binamp.ico");
    let chemin_desinst = dossier.join("desinstaller.exe");

    progres(20, "Extraction de Binamp…");
    let octets = extraire_binamp(&chemin_exe)?;

    progres(50, "Installation des packs sélectionnés…");
    let (_, octets_packs) = installer_packs_selectionnes(&opts_norm)?;
    let octets = octets.saturating_add(octets_packs);

    progres(68, "Installation de l'icône et du désinstalleur…");
    ecrire_fichier_tolerant(&chemin_ico, ICONE_ICO)?;

    if let Ok(courant) = std::env::current_exe() {
        // Ne pas tenter de s'écraser soi-même si lancé depuis le dossier cible
        if !courant.eq_ignore_ascii_case_path(&chemin_desinst) {
            let tmp_desinst = dossier.join("desinstaller.exe.nouveau");
            if fs::copy(&courant, &tmp_desinst).is_ok() {
                let _ = fs::remove_file(&chemin_desinst);
                if fs::rename(&tmp_desinst, &chemin_desinst).is_err() {
                    let _ = fs::remove_file(&tmp_desinst);
                }
            }
        }
    }

    #[cfg(windows)]
    {
        progres(76, "Nettoyage et création des raccourcis…");
        windows_impl::supprimer_raccourcis();
        let av_racc = windows_impl::creer_raccourcis(&opts_norm, &chemin_exe, &chemin_ico, &chemin_desinst)?;
        avertissements.extend(av_racc);

        if opts_norm.associer_fichiers {
            progres(85, "Association des fichiers audio…");
            windows_impl::enregistrer_associations(&chemin_exe, &chemin_ico)?;
        }

        if opts_norm.inscrire_desinstallation || opts_norm.associer_fichiers {
            progres(89, "Ajout au menu contextuel Windows…");
            windows_impl::enregistrer_menu_contextuel(&chemin_exe, &chemin_ico);
        }

        if opts_norm.inscrire_desinstallation {
            progres(93, "Inscription dans les applications Windows…");
            let taille_ko = (octets / 1024).max(1) as u32;
            windows_impl::enregistrer_desinstallation(
                &dossier,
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
    Ok(ResultatInstallation {
        exe: chemin_exe,
        avertissements,
    })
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
        if !courant.eq_ignore_ascii_case_path(&chemin_desinst) {
            let tmp_desinst = dossier.join("desinstaller.exe.nouveau");
            if fs::copy(&courant, &tmp_desinst).is_ok() {
                let _ = fs::remove_file(&chemin_desinst);
                if fs::rename(&tmp_desinst, &chemin_desinst).is_err() {
                    let _ = fs::remove_file(&tmp_desinst);
                }
            }
        }
    }

    // Mettre à jour les catégories de packs déjà installées (sans en imposer aux installations minimales)
    let racine_packs = dossier.join("packs");
    let mut octets_packs = 0_u64;
    for (blob, sous) in [
        (PACK_THEMES_ZLIB, "themes"),
        (PACK_DECOS_ZLIB, "decos"),
        (PACK_VISUS_ZLIB, "visus"),
        (PACK_FX_ZLIB, "fx"),
    ] {
        let cible = racine_packs.join(sous);
        if cible.is_dir() {
            if let Ok((_, o)) = extraire_pack_categorie(blob, &cible) {
                octets_packs = octets_packs.saturating_add(o);
            }
        }
    }
    let octets = octets.saturating_add(octets_packs);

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

/// Désinstalle Binamp au propre : retire les raccourcis, les clés `HKCU`, tous les fichiers
/// installés, le dossier d'installation et (si demandé) les réglages utilisateur (`%APPDATA%\binamp`).
pub fn executer_desinstallation(
    dossier_explicite: Option<&Path>,
    silencieux: bool,
    supprimer_reglages: bool,
) -> Result<(), String> {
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
    let _ = fs::remove_dir_all(dossier.join("packs"));
    nettoyer_residus_installation(&dossier);

    if supprimer_reglages {
        let _ = nettoyer_reglages_utilisateur();
    }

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

trait PathEqInsensible {
    fn eq_ignore_ascii_case_path(&self, autre: &Path) -> bool;
}

impl PathEqInsensible for Path {
    fn eq_ignore_ascii_case_path(&self, autre: &Path) -> bool {
        self.to_string_lossy()
            .eq_ignore_ascii_case(&autre.to_string_lossy())
    }
}

#[cfg(windows)]
pub mod windows_impl {
    use super::*;
    use std::ffi::{c_void, OsStr, OsString};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::process::{Command, Stdio};
    use std::ptr::{null, null_mut};
    use windows_sys::core::{GUID, HRESULT, PCWSTR, PWSTR};
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_CANCELLED, ERROR_SUCCESS, HANDLE, HWND,
    };
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, SetFileAttributesW, FILE_ATTRIBUTE_NORMAL, MOVEFILE_DELAY_UNTIL_REBOOT,
    };
    use windows_sys::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW,
        RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_WRITE, REG_DWORD,
        REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, WaitForSingleObject, INFINITE,
    };
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Programs, SHChangeNotify, SHGetKnownFolderPath,
        ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
        SHELLEXECUTEINFOW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    const CLSID_SHELL_LINK: GUID = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);
    const IID_ISHELL_LINK_W: GUID = GUID::from_u128(0x000214f9_0000_0000_c000_000000000046);
    const IID_IPERSIST_FILE: GUID = GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);

    #[repr(C)]
    struct IShellLinkWVtbl {
        query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        _get_path: *const c_void,
        _get_id_list: *const c_void,
        _set_id_list: *const c_void,
        _get_description: *const c_void,
        set_description: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
        _get_working_directory: *const c_void,
        set_working_directory: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
        _get_arguments: *const c_void,
        set_arguments: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
        _get_hotkey: *const c_void,
        _set_hotkey: *const c_void,
        _get_show_cmd: *const c_void,
        _set_show_cmd: *const c_void,
        _get_icon_location: *const c_void,
        set_icon_location: unsafe extern "system" fn(*mut c_void, PCWSTR, i32) -> HRESULT,
        _set_relative_path: *const c_void,
        _resolve: *const c_void,
        set_path: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
    }

    #[repr(C)]
    struct IPersistFileVtbl {
        query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        _get_class_id: *const c_void,
        _is_dirty: *const c_void,
        _load: *const c_void,
        save: unsafe extern "system" fn(*mut c_void, PCWSTR, i32) -> HRESULT,
    }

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

    fn dossier_connu(rfid: &GUID) -> Option<PathBuf> {
        let mut p_wstr: PWSTR = null_mut();
        let hr = unsafe { SHGetKnownFolderPath(rfid, 0, null_mut(), &mut p_wstr) };
        if hr < 0 || p_wstr.is_null() {
            return None;
        }
        let mut len = 0usize;
        unsafe {
            while *p_wstr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(p_wstr, len);
            let os = OsString::from_wide(slice);
            CoTaskMemFree(p_wstr as *const c_void);
            let p = PathBuf::from(os);
            if p.as_os_str().is_empty() {
                None
            } else {
                Some(p)
            }
        }
    }

    fn dossier_bureau() -> Option<PathBuf> {
        if let Some(p) = dossier_connu(&FOLDERID_Desktop) {
            return Some(p);
        }
        let user = std::env::var_os("USERPROFILE")?;
        let d = PathBuf::from(user).join("Desktop");
        if d.is_dir() {
            return Some(d);
        }
        if let Some(od) = std::env::var_os("OneDrive") {
            let base = PathBuf::from(od);
            for nom in ["Desktop", "Bureau"] {
                let cand = base.join(nom);
                if cand.is_dir() {
                    return Some(cand);
                }
            }
        }
        Some(d)
    }

    fn dossier_menu_demarrer() -> Option<PathBuf> {
        if let Some(progs) = dossier_connu(&FOLDERID_Programs) {
            return Some(progs.join("Binamp"));
        }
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

    /// Crée un raccourci `.lnk` directement via l'API COM Windows (`IShellLinkW` + `IPersistFile`),
    /// sans lancer `powershell.exe` ni aucun script externe.
    fn creer_raccourci_com(
        chemin_lnk: &Path,
        cible: &Path,
        arguments: Option<&str>,
        dossier_travail: &Path,
        icone: &Path,
        description: &str,
    ) -> Result<(), String> {
        unsafe {
            let mut p_link: *mut c_void = null_mut();
            let hr = CoCreateInstance(
                &CLSID_SHELL_LINK,
                null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ISHELL_LINK_W,
                &mut p_link,
            );
            if hr < 0 || p_link.is_null() {
                return Err(format!("CoCreateInstance(IShellLinkW) échoué (0x{:08X})", hr as u32));
            }
            let vtbl = &*(*(p_link as *const *const IShellLinkWVtbl));

            let cible_w = vers_utf16(&cible.to_string_lossy());
            let dir_w = vers_utf16(&dossier_travail.to_string_lossy());
            let ico_w = vers_utf16(&icone.to_string_lossy());
            let desc_w = vers_utf16(description);
            let lnk_w = vers_utf16(&chemin_lnk.to_string_lossy());

            let mut res: Result<(), String> = Ok(());
            if (vtbl.set_path)(p_link, cible_w.as_ptr()) < 0 {
                res = Err("IShellLinkW::SetPath a échoué.".into());
            }
            if res.is_ok() {
                let _ = (vtbl.set_working_directory)(p_link, dir_w.as_ptr());
                let _ = (vtbl.set_icon_location)(p_link, ico_w.as_ptr(), 0);
                let _ = (vtbl.set_description)(p_link, desc_w.as_ptr());
                if let Some(args) = arguments {
                    let args_w = vers_utf16(args);
                    let _ = (vtbl.set_arguments)(p_link, args_w.as_ptr());
                }

                let mut p_pf: *mut c_void = null_mut();
                let hr_qi = (vtbl.query_interface)(p_link, &IID_IPERSIST_FILE, &mut p_pf);
                if hr_qi < 0 || p_pf.is_null() {
                    res = Err(format!("QueryInterface(IPersistFile) échoué (0x{:08X})", hr_qi as u32));
                } else {
                    let pf_vtbl = &*(*(p_pf as *const *const IPersistFileVtbl));
                    let hr_save = (pf_vtbl.save)(p_pf, lnk_w.as_ptr(), 1);
                    (pf_vtbl.release)(p_pf);
                    if hr_save < 0 {
                        res = Err(format!(
                            "Enregistrement du raccourci {} impossible (0x{:08X})",
                            chemin_lnk.display(),
                            hr_save as u32
                        ));
                    }
                }
            }

            (vtbl.release)(p_link);
            res
        }
    }

    pub fn creer_raccourcis(
        opts: &OptionsInstallation,
        exe: &Path,
        ico: &Path,
        desinst: &Path,
    ) -> Result<Vec<String>, String> {
        let mut avertissements = Vec::new();
        if !opts.icone_bureau && !opts.raccourci_menu {
            return Ok(avertissements);
        }
        let hr_com = unsafe { CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) };
        let doit_uninit = hr_com >= 0;

        let mut erreur_menu: Option<String> = None;

        if opts.icone_bureau {
            if let Some(bureau) = dossier_bureau() {
                let _ = fs::create_dir_all(&bureau);
                if let Err(e) = creer_raccourci_com(
                    &bureau.join("Binamp.lnk"),
                    exe,
                    None,
                    &opts.dossier,
                    ico,
                    "Binamp — lecteur audio natif",
                ) {
                    // Ne pas bloquer l'installation si Windows Defender (Accès contrôlé aux dossiers)
                    // protège le Bureau contre l'écriture par un exécutable non signé.
                    avertissements.push(format!(
                        "L'icône sur le Bureau n'a pas pu être créée ({e}). \
                         Si « Accès contrôlé aux dossiers » est activé dans Sécurité Windows, \
                         c'est normal : Binamp reste accessible depuis le menu Démarrer."
                    ));
                }
            }
        }

        if opts.raccourci_menu {
            if let Some(menu) = dossier_menu_demarrer() {
                let _ = fs::create_dir_all(&menu);
                if let Err(e) = creer_raccourci_com(
                    &menu.join("Binamp.lnk"),
                    exe,
                    None,
                    &opts.dossier,
                    ico,
                    "Binamp — lecteur audio natif",
                ) {
                    erreur_menu = Some(e);
                }
                if desinst.is_file() {
                    let _ = creer_raccourci_com(
                        &menu.join("Désinstaller Binamp.lnk"),
                        desinst,
                        Some("--desinstaller"),
                        &opts.dossier,
                        ico,
                        "Désinstaller Binamp",
                    );
                }
            }
        }

        if doit_uninit {
            unsafe {
                CoUninitialize();
            }
        }

        if let Some(err) = erreur_menu {
            avertissements.push(format!(
                "Le raccourci du menu Démarrer n'a pas pu être créé ({err})."
            ));
        }
        Ok(avertissements)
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

    /// Retire les attributs lecture seule / caché / système par l'API Win32 native.
    pub fn lever_attributs_natifs(chemin: &Path) {
        let w = vers_utf16(&chemin.to_string_lossy());
        unsafe {
            let _ = SetFileAttributesW(w.as_ptr(), FILE_ATTRIBUTE_NORMAL);
        }
    }

    pub fn planifier_nettoyage_dossier(dossier: &Path) {
        // Sécurité : ne jamais nettoyer une racine disque ou un dossier utilisateur entier
        if !chemin_autorise_nettoyage_admin(dossier) {
            return;
        }
        // 1. Tentative immédiate (réussit si lancé hors du dossier installé)
        let _ = fs::remove_dir_all(dossier);
        if !dossier.exists() {
            return;
        }
        // 2. Si `desinstaller.exe` est en cours d'exécution depuis ce dossier, planifier sa
        //    suppression et celle du dossier au redémarrage via l'API Win32 officielle (zéro cmd.exe).
        let desinst = dossier.join("desinstaller.exe");
        if desinst.exists() {
            let desinst_w = vers_utf16(&desinst.to_string_lossy());
            unsafe {
                let _ = MoveFileExW(desinst_w.as_ptr(), null(), MOVEFILE_DELAY_UNTIL_REBOOT);
            }
        }
        let dir_w = vers_utf16(&dossier.to_string_lossy());
        unsafe {
            let _ = MoveFileExW(dir_w.as_ptr(), null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
    }

    pub fn lancer_binamp(exe: &Path) {
        let _ = Command::new(exe)
            .current_dir(exe.parent().unwrap_or_else(|| Path::new(".")))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }

    /// Indique si le processus courant tourne déjà avec un jeton administrateur élevé.
    pub fn est_processus_eleve() -> bool {
        unsafe {
            let mut token: HANDLE = null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut taille: u32 = 0;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                (&mut elev as *mut TOKEN_ELEVATION).cast(),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut taille,
            );
            CloseHandle(token);
            ok != 0 && elev.TokenIsElevated != 0
        }
    }

    /// Demande l'élévation UAC (`runas`) pour exécuter `--nettoyer-admin` sur les dossiers cibles,
    /// tout en laissant l'assistant principal tourner sous le compte utilisateur normal.
    pub fn lancer_nettoyage_admin_uac(
        parent: HWND,
        cibles: &[PathBuf],
    ) -> Result<(), ErreurElevation> {
        let cibles_valides: Vec<PathBuf> = cibles
            .iter()
            .filter(|p| p.exists() && chemin_autorise_nettoyage_admin(p))
            .cloned()
            .collect();
        if cibles_valides.is_empty() {
            return Ok(());
        }

        if est_processus_eleve() {
            return executer_nettoyage_admin_cibles(&cibles_valides, None)
                .map_err(ErreurElevation::Echec);
        }

        let exe = std::env::current_exe().map_err(|e| {
            ErreurElevation::Echec(format!("Impossible de retrouver l'exécutable courant : {e}"))
        })?;
        let rapport = std::env::temp_dir()
            .join(format!("binamp-nettoyage-admin-{}.txt", std::process::id()));
        let _ = fs::remove_file(&rapport);

        let mut args = vec![
            "--nettoyer-admin".to_string(),
            "--rapport".to_string(),
            rapport.to_string_lossy().into_owned(),
        ];
        for cible in &cibles_valides {
            args.push("--cible".to_string());
            args.push(cible.to_string_lossy().into_owned());
        }
        let params_s = formater_args_windows(&args);

        let verbe_w = vers_utf16("runas");
        let exe_w = vers_utf16(&exe.to_string_lossy());
        let params_w = vers_utf16(&params_s);

        let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        sei.fMask = SEE_MASK_NOCLOSEPROCESS;
        sei.hwnd = parent;
        sei.lpVerb = verbe_w.as_ptr();
        sei.lpFile = exe_w.as_ptr();
        sei.lpParameters = params_w.as_ptr();
        sei.nShow = SW_HIDE;

        let ok = unsafe { ShellExecuteExW(&mut sei) };
        if ok == 0 {
            let err_code = unsafe { GetLastError() };
            let _ = fs::remove_file(&rapport);
            if err_code == ERROR_CANCELLED {
                return Err(ErreurElevation::Annule);
            }
            return Err(ErreurElevation::Echec(format!(
                "Impossible de lancer le nettoyage administrateur (code Windows {err_code})."
            )));
        }

        let mut exit_code: u32 = 1;
        if !sei.hProcess.is_null() {
            unsafe {
                WaitForSingleObject(sei.hProcess, INFINITE);
                let _ = GetExitCodeProcess(sei.hProcess, &mut exit_code);
                CloseHandle(sei.hProcess);
            }
        }

        let detail = fs::read_to_string(&rapport).unwrap_or_default();
        let _ = fs::remove_file(&rapport);

        if exit_code == 0 {
            Ok(())
        } else if !detail.trim().is_empty() {
            Err(ErreurElevation::Echec(detail.trim().to_string()))
        } else {
            Err(ErreurElevation::Echec(format!(
                "Le nettoyage administrateur s'est terminé avec le code {exit_code}."
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_defaut_cochent_tous_les_packs_et_minimal_decoche_tout() {
        let mut opts = OptionsInstallation::default();
        assert!(opts.installer_themes);
        assert!(opts.installer_decos);
        assert!(opts.installer_visus);
        assert!(opts.installer_fx);
        assert!(!opts.est_minimal());

        opts.appliquer_minimal();
        assert!(opts.est_minimal());
    }

    #[test]
    fn extraction_packs_selective_et_minimale() {
        assert!(NB_PACK_THEMES >= 3, "les thèmes officiels doivent être embarqués");
        assert!(NB_PACK_DECOS >= 1, "les décorations officielles doivent être embarquées");
        assert!(NB_PACK_VISUS >= 1, "les visualisations officielles doivent être embarquées");
        assert!(NB_PACK_FX >= 1, "les packs FX officiels doivent être embarqués");

        let base = std::env::temp_dir().join(format!("binamp-inst-packs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        // 1. Extraction sélective : Thèmes + FX seulement
        let d_sel = base.join("selectif");
        let mut opts = OptionsInstallation {
            dossier: d_sel.clone(),
            installer_themes: true,
            installer_decos: false,
            installer_visus: false,
            installer_fx: true,
            ..Default::default()
        };
        let (n, octets) = installer_packs_selectionnes(&opts).expect("extraction sélective");
        assert_eq!(n, NB_PACK_THEMES + NB_PACK_FX);
        assert!(octets > 0);
        assert!(d_sel.join("packs/themes/atelier-mascotte.binamptheme").is_file());
        assert!(d_sel.join("packs/fx/studio-master.binampfx").is_file());
        assert!(!d_sel.join("packs/decos").exists());
        assert!(!d_sel.join("packs/visus").exists());

        // 2. Réinstallation sur le même dossier en mode minimal : doit nettoyer l'ancien `packs/`
        opts.appliquer_minimal();
        let (n_re, o_re) = installer_packs_selectionnes(&opts).expect("ménage réinstallation minimale");
        assert_eq!((n_re, o_re), (0, 0));
        assert!(!d_sel.join("packs").exists());

        // 3. Installation minimale sur dossier vierge : aucun pack extrait
        let d_min = base.join("minimal");
        opts.dossier = d_min.clone();
        opts.appliquer_minimal();
        let (n_min, o_min) = installer_packs_selectionnes(&opts).expect("extraction minimale");
        assert_eq!((n_min, o_min), (0, 0));
        assert!(!d_min.join("packs").exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn suppression_dossier_tolerant_leve_lecture_seule() {
        let base = std::env::temp_dir().join(format!("binamp-inst-ro-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let sous = base.join("themes");
        fs::create_dir_all(&sous).unwrap();
        let fic_cfg = base.join("reglages.json");
        let fic_ro = sous.join("theme.binamptheme");
        fs::write(&fic_cfg, b"{}").unwrap();
        fs::write(&fic_ro, b"{}").unwrap();
        let mut p = fs::metadata(&fic_ro).unwrap().permissions();
        p.set_readonly(true);
        fs::set_permissions(&fic_ro, p).unwrap();

        supprimer_dossier_tolerant(&base);
        assert!(!fic_cfg.exists());
        assert!(!fic_ro.exists());
        assert!(!base.exists());
    }

    #[test]
    fn garde_fou_nettoyage_admin_accepte_uniquement_dossiers_binamp() {
        assert!(chemin_autorise_nettoyage_admin(Path::new(
            "/home/user/.config/binamp"
        )));
        assert!(chemin_autorise_nettoyage_admin(Path::new(
            "/home/user/Programs/Binamp/packs"
        )));
        assert!(!chemin_autorise_nettoyage_admin(Path::new("/")));
        assert!(!chemin_autorise_nettoyage_admin(Path::new("/home/user")));
        assert!(!chemin_autorise_nettoyage_admin(Path::new(
            "/home/user/.config"
        )));
        assert!(!chemin_autorise_nettoyage_admin(Path::new(
            "/home/user/Binamp/../autres"
        )));
    }

    #[test]
    fn formatage_arguments_windows_preserve_espaces_et_antislashs() {
        let args = vec![
            "--nettoyer-admin".to_string(),
            "--cible".to_string(),
            r"C:\Users\Jean Dupont\AppData\Roaming\binamp\".to_string(),
        ];
        assert_eq!(
            formater_args_windows(&args),
            r#"--nettoyer-admin --cible "C:\Users\Jean Dupont\AppData\Roaming\binamp""#
        );
    }

    #[test]
    fn nettoyage_admin_cibles_supprime_uniquement_dossiers_autorises() {
        let base = std::env::temp_dir().join(format!("binamp-admin-clean-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("reglages.json"), b"{}").unwrap();

        executer_nettoyage_admin_cibles(std::slice::from_ref(&base), None)
            .expect("nettoyage dossier binamp");
        assert!(!base.exists());

        let interdit = PathBuf::from("/tmp/autre-dossier-systeme");
        assert!(executer_nettoyage_admin_cibles(&[interdit], None).is_err());
        let piege = PathBuf::from("/tmp/dossier-non-binamp");
        assert!(executer_nettoyage_admin_cibles(&[piege], None).is_err());
    }

    #[test]
    fn normalisation_dossier_retire_guillemets_et_controle() {
        let brut = Path::new("  \"C:\\Users\\Pabulu Idane\\AppData\\Local\\Programs\\Binamp\\\r\n\"  ");
        assert_eq!(
            normaliser_dossier_cible(brut),
            PathBuf::from(r"C:\Users\Pabulu Idane\AppData\Local\Programs\Binamp")
        );
    }

    #[test]
    fn reinstallation_packs_nettoie_obsoletes_et_remplace_fichier_bloquant() {
        let base = std::env::temp_dir().join(format!("binamp-packs-incr-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        // Cas piège : un fichier nommé `packs` au lieu d'un dossier
        fs::write(base.join("packs"), b"corrompu").unwrap();

        let opts = OptionsInstallation {
            dossier: base.clone(),
            installer_themes: true,
            installer_decos: false,
            installer_visus: false,
            installer_fx: false,
            ..Default::default()
        };
        let (n, _) = installer_packs_selectionnes(&opts).expect("remplacement fichier packs");
        assert_eq!(n, NB_PACK_THEMES);

        // Ajouter un fichier obsolète dans packs/themes : la réinstallation doit le retirer
        let obsolete = base.join("packs/themes/ancien-obsolete.binamptheme");
        fs::write(&obsolete, b"{}").unwrap();
        let (n2, _) = installer_packs_selectionnes(&opts).expect("ménage incrémental");
        assert_eq!(n2, NB_PACK_THEMES);
        assert!(!obsolete.exists());
        assert!(base.join("packs/themes/golden-hifi.binamptheme").is_file());

        let _ = fs::remove_dir_all(&base);
    }
}
