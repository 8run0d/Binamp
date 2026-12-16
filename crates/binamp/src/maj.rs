//! Gestion optionnelle et discrète des mises à jour via GitHub Releases (`8run0d/Binamp`).
//!
//! Principes stricts :
//! - Aucune requête réseau au démarrage (vérification différée uniquement si autorisée,
//!   1 fois toutes les 24 heures maximum, sur un fil basse priorité).
//! - Zéro contact réseau si `reseau_autorise == false` (mode hors-ligne total).
//! - Zéro dépendance externe : utilise `curl` du système (Windows 10/11 et Linux) + SHA-256 natif.

use serde::Deserialize;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[allow(dead_code)]
pub const DEPOT_GITHUB: &str = "8run0d/Binamp";
pub const URL_API_DERNIERE_RELEASE: &str =
    "https://api.github.com/repos/8run0d/Binamp/releases/latest";
pub const URL_RELEASES_GITHUB: &str = "https://github.com/8run0d/Binamp/releases";
pub const VERSION_COURANTE: &str = env!("CARGO_PKG_VERSION");

/// Délai minimum après le lancement avant toute vérification automatique (jamais au démarrage).
pub const DELAI_VERIF_DIFFERE_SEC: u64 = 15;
/// Intervalle minimum entre deux vérifications automatiques (24 heures).
pub const INTERVALLE_VERIF_AUTO_SEC: u64 = 24 * 3600;

/// Informations sur une mise à jour disponible sur GitHub Releases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoMiseAJour {
    pub version: String,
    pub url_page: String,
    pub url_installeur_win: Option<String>,
    pub taille_installeur: u64,
    pub url_sha256: Option<String>,
    pub resume: String,
}

/// État courant du vérificateur / téléchargeur de mise à jour (affiché dans Paramètres).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum EtatMiseAJour {
    #[default]
    Inconnu,
    VerificationEnCours,
    AJour,
    Disponible(InfoMiseAJour),
    Telechargement {
        version: String,
        progression: f32,
    },
    RelanceEnCours(String),
    Erreur(String),
}

impl EtatMiseAJour {
    pub fn disponible(&self) -> Option<&InfoMiseAJour> {
        if let Self::Disponible(info) = self {
            Some(info)
        } else {
            None
        }
    }

    pub fn est_occupe(&self) -> bool {
        matches!(
            self,
            Self::VerificationEnCours | Self::Telechargement { .. } | Self::RelanceEnCours(_)
        )
    }
}

/// Horodatage Unix courant en secondes.
pub fn horodatage_unix_sec() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Découpe une version semver (`v0.2.1`, `0.2.1-beta`, etc.) en `(majeure, mineure, correctif, est_preversion)`.
fn parser_semver(brut: &str) -> Option<(u64, u64, u64, bool)> {
    let nettoye = brut.trim().trim_start_matches(['v', 'V']);
    let (coeur, est_pre) = match nettoye.split_once('-') {
        Some((c, _)) => (c, true),
        None => (nettoye, false),
    };
    let coeur = coeur.split('+').next().unwrap_or(coeur);
    let mut parts = coeur.split('.');
    let maj: u64 = parts.next()?.parse().ok()?;
    let min: u64 = parts.next().unwrap_or("0").parse().ok()?;
    let pat: u64 = parts.next().unwrap_or("0").parse().ok()?;
    Some((maj, min, pat, est_pre))
}

/// Retourne vrai si `candidate` est strictement plus récente que `courante`.
pub fn est_plus_recente(candidate: &str, courante: &str) -> bool {
    let (Some((cmaj, cmin, cpat, cpre)), Some((amaj, amin, apat, apre))) =
        (parser_semver(candidate), parser_semver(courante))
    else {
        return false;
    };
    match (cmaj, cmin, cpat).cmp(&(amaj, amin, apat)) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => apre && !cpre,
    }
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

/// Analyse la réponse JSON de l'API GitHub `releases/latest` par rapport à `version_courante`.
pub fn parser_release_github(
    json_str: &str,
    version_courante: &str,
) -> Result<Option<InfoMiseAJour>, String> {
    let rel: GithubRelease =
        serde_json::from_str(json_str).map_err(|e| format!("Réponse GitHub invalide : {e}"))?;
    if rel.draft || rel.prerelease {
        return Ok(None);
    }
    let version = rel.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    if !est_plus_recente(&version, version_courante) {
        return Ok(None);
    }

    let mut url_installeur_win = None;
    let mut taille_installeur = 0;
    let mut url_sha256 = None;

    for a in &rel.assets {
        let nom_min = a.name.to_ascii_lowercase();
        if nom_min == "binamp-setup.exe"
            || (url_installeur_win.is_none()
                && nom_min.ends_with(".exe")
                && nom_min.contains("setup"))
        {
            url_installeur_win = Some(a.browser_download_url.clone());
            taille_installeur = a.size;
        } else if nom_min.contains("sha256") {
            url_sha256 = Some(a.browser_download_url.clone());
        }
    }

    let resume = rel
        .body
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().trim_start_matches(['#', '-', '*', ' ']))
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .chars()
        .take(72)
        .collect();

    let url_page = if rel.html_url.is_empty() {
        URL_RELEASES_GITHUB.to_string()
    } else {
        rel.html_url
    };

    Ok(Some(InfoMiseAJour {
        version,
        url_page,
        url_installeur_win,
        taille_installeur,
        url_sha256,
        resume,
    }))
}

pub(crate) fn commande_curl() -> Command {
    #[cfg(windows)]
    let prog = {
        let sys = Path::new(r"C:\Windows\System32\curl.exe");
        if sys.exists() {
            sys.as_os_str().to_os_string()
        } else {
            std::ffi::OsString::from("curl.exe")
        }
    };
    #[cfg(not(windows))]
    let prog = std::ffi::OsString::from("curl");

    #[allow(unused_mut)]
    let mut cmd = Command::new(prog);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Interroge l'API GitHub Releases pour savoir si une version plus récente est publiée.
pub fn verifier_mise_a_jour_sync() -> Result<Option<InfoMiseAJour>, String> {
    let ua = format!("Binamp/{VERSION_COURANTE}");
    let sortie = commande_curl()
        .args([
            "-sSL",
            "--connect-timeout",
            "8",
            "--max-time",
            "15",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {ua}"),
            "-w",
            "\n%{http_code}",
            URL_API_DERNIERE_RELEASE,
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "curl introuvable pour vérifier les mises à jour".to_string())?;

    if !sortie.status.success() {
        return Err("Connexion à GitHub impossible".into());
    }

    let texte = String::from_utf8_lossy(&sortie.stdout);
    let (corps, code_str) = texte
        .rsplit_once('\n')
        .unwrap_or((texte.as_ref(), "0"));
    let code: u16 = code_str.trim().parse().unwrap_or(0);

    // 404 sur /releases/latest signifie simplement qu'aucune release n'est encore publiée
    if code == 404 {
        return Ok(None);
    }
    if code == 403 || code == 429 {
        return Err("Limite API GitHub atteinte, réessayez plus tard".into());
    }
    if !(200..300).contains(&code) {
        return Err(format!("GitHub a répondu HTTP {code}"));
    }

    parser_release_github(corps, VERSION_COURANTE)
}

/// Télécharge un fichier texte court (ex. `SHA256SUMS.txt`).
fn telecharger_texte_court(url: &str) -> Option<String> {
    let ua = format!("Binamp/{VERSION_COURANTE}");
    let out = commande_curl()
        .args([
            "-fsSL",
            "--connect-timeout",
            "8",
            "--max-time",
            "15",
            "-H",
            &format!("User-Agent: {ua}"),
            url,
        ])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Extrait l'empreinte SHA-256 attendue pour `nom_fichier` dans un fichier `SHA256SUMS.txt`.
pub fn extraire_sha256_attendu(contenu: &str, nom_fichier: &str) -> Option<String> {
    let cible = nom_fichier.to_ascii_lowercase();
    for ligne in contenu.lines() {
        let mut morceaux = ligne.split_whitespace();
        let hash = morceaux.next()?.trim().to_ascii_lowercase();
        let nom = morceaux
            .next()?
            .trim_start_matches('*')
            .to_ascii_lowercase();
        if hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
            && (nom == cible || nom.ends_with(&format!("/{cible}")))
        {
            return Some(hash);
        }
    }
    None
}

/// Télécharge l'installeur Windows de la release, vérifie son SHA-256 si fourni,
/// puis lance `Binamp-Setup.exe --maj --dossier <dossier_courant>`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn telecharger_et_lancer_maj_windows<F>(
    info: &InfoMiseAJour,
    annule: &AtomicBool,
    mut on_progres: F,
) -> Result<(), String>
where
    F: FnMut(f32),
{
    let url = info
        .url_installeur_win
        .as_deref()
        .ok_or_else(|| "Aucun Binamp-Setup.exe dans cette release GitHub".to_string())?;

    let nom_propre: String = info
        .version
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect();
    let dest: PathBuf = std::env::temp_dir().join(format!("Binamp-Setup-{nom_propre}.exe"));
    let _ = fs::remove_file(&dest);

    let ua = format!("Binamp/{VERSION_COURANTE}");
    let mut enfant = commande_curl()
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "300",
            "-H",
            &format!("User-Agent: {ua}"),
            "-o",
        ])
        .arg(&dest)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Impossible de lancer curl pour le téléchargement".to_string())?;

    loop {
        if annule.load(Ordering::Relaxed) {
            let _ = enfant.kill();
            let _ = enfant.wait();
            let _ = fs::remove_file(&dest);
            return Err("Téléchargement annulé".into());
        }
        if info.taille_installeur > 0 {
            if let Ok(meta) = fs::metadata(&dest) {
                let p = (meta.len() as f32 / info.taille_installeur as f32).clamp(0.0, 0.99);
                on_progres(p);
            }
        }
        match enfant.try_wait() {
            Ok(Some(st)) => {
                if !st.success() {
                    let _ = fs::remove_file(&dest);
                    return Err("Échec du téléchargement de la mise à jour".into());
                }
                break;
            }
            Ok(None) => thread::sleep(Duration::from_millis(80)),
            Err(e) => {
                let _ = fs::remove_file(&dest);
                return Err(format!("Erreur de suivi du téléchargement : {e}"));
            }
        }
    }

    on_progres(1.0);

    // Vérification SHA-256 si la release publie un fichier SHA256SUMS.txt
    if let Some(ref url_sha) = info.url_sha256 {
        if let Some(contenu) = telecharger_texte_court(url_sha) {
            if let Some(attendu) = extraire_sha256_attendu(&contenu, "Binamp-Setup.exe") {
                let calcule = sha256_fichier_hex(&dest)?;
                if calcule != attendu {
                    let _ = fs::remove_file(&dest);
                    return Err("Empreinte SHA-256 invalide : mise à jour rejetée".into());
                }
            }
        }
    }

    let dossier_actuel = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from));

    let mut cmd = Command::new(&dest);
    cmd.arg("--maj");
    if let Some(d) = dossier_actuel {
        cmd.arg("--dossier").arg(d);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Impossible de lancer l'installeur téléchargé : {e}"))?;

    Ok(())
}

/// Ouvre l'URL de la release dans le navigateur système.
pub fn ouvrir_url_navigateur(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

/* ——— SHA-256 autonome (FIPS 180-4, zéro dépendance) ——— */

const K_SHA256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    h: [u32; 8],
    tampon: [u8; 64],
    len_tampon: usize,
    total_octets: u64,
}

impl Sha256 {
    fn nouveau() -> Self {
        Self {
            h: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            tampon: [0u8; 64],
            len_tampon: 0,
            total_octets: 0,
        }
    }

    fn compresser(&mut self, bloc: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                bloc[4 * i],
                bloc[4 * i + 1],
                bloc[4 * i + 2],
                bloc[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K_SHA256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, val) in self.h.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(val);
        }
    }

    fn alimenter(&mut self, mut donnees: &[u8]) {
        self.total_octets = self.total_octets.wrapping_add(donnees.len() as u64);
        if self.len_tampon > 0 {
            let prendre = (64 - self.len_tampon).min(donnees.len());
            self.tampon[self.len_tampon..self.len_tampon + prendre]
                .copy_from_slice(&donnees[..prendre]);
            self.len_tampon += prendre;
            donnees = &donnees[prendre..];
            if self.len_tampon == 64 {
                let bloc = self.tampon;
                self.compresser(&bloc);
                self.len_tampon = 0;
            }
        }
        while donnees.len() >= 64 {
            let mut bloc = [0u8; 64];
            bloc.copy_from_slice(&donnees[..64]);
            self.compresser(&bloc);
            donnees = &donnees[64..];
        }
        if !donnees.is_empty() {
            self.tampon[..donnees.len()].copy_from_slice(donnees);
            self.len_tampon = donnees.len();
        }
    }

    fn finaliser_hex(mut self) -> String {
        let bits = self.total_octets.wrapping_mul(8);
        self.tampon[self.len_tampon] = 0x80;
        self.len_tampon += 1;
        if self.len_tampon > 56 {
            for b in &mut self.tampon[self.len_tampon..] {
                *b = 0;
            }
            let bloc = self.tampon;
            self.compresser(&bloc);
            self.len_tampon = 0;
        }
        for b in &mut self.tampon[self.len_tampon..56] {
            *b = 0;
        }
        self.tampon[56..64].copy_from_slice(&bits.to_be_bytes());
        let bloc = self.tampon;
        self.compresser(&bloc);

        let mut out = String::with_capacity(64);
        for mot in self.h {
            use std::fmt::Write;
            let _ = write!(&mut out, "{mot:08x}");
        }
        out
    }
}

pub fn sha256_octets_hex(octets: &[u8]) -> String {
    let mut hasher = Sha256::nouveau();
    hasher.alimenter(octets);
    hasher.finaliser_hex()
}

pub fn sha256_fichier_hex(chemin: &Path) -> Result<String, String> {
    let mut f = File::open(chemin).map_err(|e| format!("Lecture impossible : {e}"))?;
    let mut hasher = Sha256::nouveau();
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("Erreur de lecture SHA-256 : {e}"))?;
        if n == 0 {
            break;
        }
        hasher.alimenter(&buf[..n]);
    }
    Ok(hasher.finaliser_hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparaison_semver_gere_v_et_preversions() {
        assert!(est_plus_recente("v0.2.0", "0.1.0"));
        assert!(est_plus_recente("0.1.1", "0.1.0"));
        assert!(est_plus_recente("1.0.0", "0.9.9"));
        assert!(est_plus_recente("0.2.0", "0.2.0-rc1"));
        assert!(!est_plus_recente("0.1.0", "0.1.0"));
        assert!(!est_plus_recente("0.1.0", "0.2.0"));
        assert!(!est_plus_recente("v0.2.0-beta", "0.2.0"));
    }

    #[test]
    fn parsing_release_github_extrait_setup_et_sha256() {
        let json = r###"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/8run0d/Binamp/releases/tag/v0.2.0",
            "body": "## Nouveautés\n- Panneau FX studio et export audio\n",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "Binamp-Setup.exe", "browser_download_url": "https://example.org/Binamp-Setup.exe", "size": 7400000},
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.org/SHA256SUMS.txt", "size": 120}
            ]
        }"###;
        let info = parser_release_github(json, "0.1.0")
            .unwrap()
            .expect("MAJ attendue");
        assert_eq!(info.version, "0.2.0");
        assert_eq!(
            info.url_installeur_win.as_deref(),
            Some("https://example.org/Binamp-Setup.exe")
        );
        assert_eq!(info.taille_installeur, 7_400_000);
        assert!(info.url_sha256.is_some());
        assert_eq!(parser_release_github(json, "0.2.0").unwrap(), None);
    }

    #[test]
    fn sha256_conforme_vecteur_nist_abc() {
        let mut h = Sha256::nouveau();
        h.alimenter(b"abc");
        assert_eq!(
            h.finaliser_hex(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn extraction_sha256_depuis_sommes() {
        let txt = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  Binamp-Setup.exe\n";
        assert_eq!(
            extraire_sha256_attendu(txt, "Binamp-Setup.exe").as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
    }
}
