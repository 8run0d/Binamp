//! Catalogue en ligne de modules Binamp (Thèmes, Décos, Visus, FX) depuis un dépôt GitHub.
//!
//! Principes :
//! - Strictement à la demande de l'utilisateur (jamais au démarrage, désactivé si `reseau_autorise == false`).
//! - Supporte le dépôt officiel (`8run0d/Binamp`) et tout dépôt GitHub tiers saisi dans Paramètres.
//! - Lit `catalogue.json` en priorité (métadonnées complètes + SHA-256), avec repli automatique
//!   sur l'arbre GitHub (`git/trees?recursive=1`) pour tout dépôt communautaire sans index.
//! - Valide chaque paquet téléchargé (plafond 16 Mo, SHA-256 si fourni, analyse JSON/ZIP v3
//!   sans exécution de code) avant écriture dans le dossier utilisateur.

use crate::maj::{commande_curl, sha256_octets_hex, VERSION_COURANTE};
use crate::reglages::{
    importer_octets_deco, importer_octets_fx, importer_octets_theme, importer_octets_visu,
};
use binamp_visuel::{
    FichierDeco, FichierFx, FichierTheme, FichierVisu, EXTENSION_DECO, EXTENSION_FX,
    EXTENSION_THEME, EXTENSION_VISU,
};
use serde::Deserialize;
use std::path::PathBuf;
use std::process::Stdio;

pub const DEPOT_MODULES_OFFICIEL: &str = "8run0d/Binamp";
/// Plafond de taille d'un paquet téléchargé (aligné sur `docs/packs-v3.md`).
pub const TAILLE_MAX_PAQUET_OCTETS: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CategorieModule {
    Theme,
    Deco,
    Visu,
    Fx,
}

impl CategorieModule {
    pub fn depuis_nom(brut: &str) -> Option<Self> {
        match brut.trim().to_ascii_lowercase().as_str() {
            "theme" | "themes" | "thème" | "thèmes" => Some(Self::Theme),
            "deco" | "decos" | "déco" | "décos" => Some(Self::Deco),
            "visu" | "visus" | "visualisation" | "visualisations" => Some(Self::Visu),
            "fx" | "effet" | "effets" => Some(Self::Fx),
            _ => None,
        }
    }

    pub fn depuis_chemin(chemin: &str) -> Option<Self> {
        let min = chemin.trim().to_ascii_lowercase();
        if min.ends_with(&format!(".{EXTENSION_THEME}")) {
            Some(Self::Theme)
        } else if min.ends_with(&format!(".{EXTENSION_DECO}")) {
            Some(Self::Deco)
        } else if min.ends_with(&format!(".{EXTENSION_VISU}")) {
            Some(Self::Visu)
        } else if min.ends_with(&format!(".{EXTENSION_FX}")) {
            Some(Self::Fx)
        } else {
            None
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Self::Theme => "THÈME",
            Self::Deco => "DÉCO",
            Self::Visu => "VISU",
            Self::Fx => "FX",
        }
    }

    pub fn ordre(self) -> u8 {
        match self {
            Self::Theme => 0,
            Self::Deco => 1,
            Self::Visu => 2,
            Self::Fx => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FiltreCatalogueEnLigne {
    #[default]
    Tous,
    Theme,
    Deco,
    Visu,
    Fx,
}

impl FiltreCatalogueEnLigne {
    pub const TOUS: [Self; 5] = [Self::Tous, Self::Theme, Self::Deco, Self::Visu, Self::Fx];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::Tous => "TOUS",
            Self::Theme => "THÈMES",
            Self::Deco => "DÉCOS",
            Self::Visu => "VISUS",
            Self::Fx => "FX",
        }
    }

    pub fn correspond(self, cat: CategorieModule) -> bool {
        match self {
            Self::Tous => true,
            Self::Theme => cat == CategorieModule::Theme,
            Self::Deco => cat == CategorieModule::Deco,
            Self::Visu => cat == CategorieModule::Visu,
            Self::Fx => cat == CategorieModule::Fx,
        }
    }
}

/// Dépôt GitHub normalisé (`proprietaire/depot` + branche optionnelle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceDepotGithub {
    pub proprietaire: String,
    pub depot: String,
    pub branche: Option<String>,
}

impl SourceDepotGithub {
    pub fn identifiant(&self) -> String {
        format!("{}/{}", self.proprietaire, self.depot)
    }

    pub fn libelle_complet(&self) -> String {
        match &self.branche {
            Some(b) => format!("{}/{}@{b}", self.proprietaire, self.depot),
            None => self.identifiant(),
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn est_officiel(&self) -> bool {
        self.proprietaire.eq_ignore_ascii_case("8run0d")
            && self.depot.eq_ignore_ascii_case("Binamp")
            && self.branche.is_none()
    }

    pub fn url_raw(&self, branche: &str, chemin: &str) -> String {
        let chemin_enc = encoder_chemin_url(chemin);
        let branche_enc = encoder_chemin_url(branche);
        format!(
            "https://raw.githubusercontent.com/{}/{}/{branche_enc}/{chemin_enc}",
            self.proprietaire, self.depot
        )
    }
}

fn segment_github_valide(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s != "."
        && s != ".."
        && !s.contains("..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

fn branche_valide(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with('/')
        && !s.ends_with('/')
        && !s.contains("..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'))
}

fn chemin_depot_valide(chemin: &str) -> bool {
    if chemin.is_empty() || chemin.starts_with('/') || chemin.contains('\\') {
        return false;
    }
    for seg in chemin.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return false;
        }
    }
    true
}

fn encoder_chemin_url(chemin: &str) -> String {
    let mut out = String::with_capacity(chemin.len());
    for seg in chemin.split('/') {
        if !out.is_empty() {
            out.push('/');
        }
        for &b in seg.as_bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(b as char);
            } else {
                use std::fmt::Write;
                let _ = write!(&mut out, "%{b:02X}");
            }
        }
    }
    out
}

/// Normalise une saisie utilisateur (`8run0d/Binamp`, `user/repo@branche`, ou URL `https://github.com/user/repo`).
pub fn normaliser_depot_github(saisie: &str) -> Result<SourceDepotGithub, String> {
    let brut = saisie.trim();
    if brut.is_empty() {
        return Ok(SourceDepotGithub {
            proprietaire: "8run0d".into(),
            depot: "Binamp".into(),
            branche: None,
        });
    }

    let sans_proto = if let Some(r) = brut.strip_prefix("https://") {
        r
    } else if let Some(r) = brut.strip_prefix("http://") {
        r
    } else {
        brut
    };

    let corps = if let Some(r) = sans_proto.strip_prefix("github.com/") {
        r
    } else if let Some(r) = sans_proto.strip_prefix("www.github.com/") {
        r
    } else if sans_proto.contains("://")
        || sans_proto
            .split('/')
            .next()
            .is_some_and(|premier| premier.contains('.') && !brut.starts_with("github.com"))
    {
        return Err("Seuls les dépôts GitHub (utilisateur/depot ou github.com/...) sont pris en charge.".into());
    } else {
        sans_proto
    };

    let corps = corps.trim_matches('/');
    let (principal, branche_arobase) = match corps.split_once('@') {
        Some((p, b)) => (p.trim_matches('/'), Some(b.trim())),
        None => (corps, None),
    };

    let morceaux: Vec<&str> = principal.split('/').filter(|s| !s.is_empty()).collect();
    if morceaux.len() < 2 {
        return Err("Format attendu : utilisateur/depot (ou https://github.com/utilisateur/depot)".into());
    }

    let proprietaire = morceaux[0];
    let depot = morceaux[1].strip_suffix(".git").unwrap_or(morceaux[1]);

    let branche = if let Some(b) = branche_arobase {
        if !branche_valide(b) {
            return Err("Nom de branche GitHub invalide.".into());
        }
        Some(b.to_string())
    } else if morceaux.len() >= 4 && morceaux[2] == "tree" {
        let b = morceaux[3..].join("/");
        if !branche_valide(&b) {
            return Err("Nom de branche GitHub invalide.".into());
        }
        Some(b)
    } else if morceaux.len() > 2 {
        return Err("Format attendu : utilisateur/depot ou utilisateur/depot@branche".into());
    } else {
        None
    };

    if !segment_github_valide(proprietaire) || !segment_github_valide(depot) {
        return Err("Nom d'utilisateur ou de dépôt GitHub invalide.".into());
    }

    Ok(SourceDepotGithub {
        proprietaire: proprietaire.to_string(),
        depot: depot.to_string(),
        branche,
    })
}

/// Descripteur d'un module découvert sur un dépôt GitHub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleEnLigne {
    pub categorie: CategorieModule,
    pub nom: String,
    pub fichier: String,
    pub chemin: String,
    pub auteur: String,
    pub version: String,
    pub description: String,
    pub format_zip: bool,
    pub taille_octets: u64,
    pub sha256: Option<String>,
    pub url_telechargement: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeSourceCatalogue {
    IndexCatalogueJson,
    ScanArbreGithub,
}

impl ModeSourceCatalogue {
    pub fn libelle(self) -> &'static str {
        match self {
            Self::IndexCatalogueJson => "catalogue.json",
            Self::ScanArbreGithub => "scan GitHub",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultatScanCatalogue {
    pub source: SourceDepotGithub,
    pub branche_effective: String,
    pub mode: ModeSourceCatalogue,
    pub modules: Vec<ModuleEnLigne>,
}

/// Résultat d'une installation en un clic depuis le catalogue en ligne.
#[derive(Clone, Debug)]
pub enum ModuleInstalle {
    Theme { chemin: PathBuf, theme: FichierTheme },
    Deco { chemin: PathBuf, deco: FichierDeco },
    Visu { chemin: PathBuf, visu: FichierVisu },
    Fx { chemin: PathBuf, fx: FichierFx },
}

impl ModuleInstalle {
    pub fn nom(&self) -> &str {
        match self {
            Self::Theme { theme, .. } => &theme.nom,
            Self::Deco { deco, .. } => &deco.nom,
            Self::Visu { visu, .. } => &visu.nom,
            Self::Fx { fx, .. } => &fx.nom,
        }
    }

    pub fn categorie(&self) -> CategorieModule {
        match self {
            Self::Theme { .. } => CategorieModule::Theme,
            Self::Deco { .. } => CategorieModule::Deco,
            Self::Visu { .. } => CategorieModule::Visu,
            Self::Fx { .. } => CategorieModule::Fx,
        }
    }
}

/// État courant du catalogue en ligne dans l'UI.
#[derive(Clone, Debug, Default)]
pub enum EtatCatalogueEnLigne {
    #[default]
    Inactif,
    ScanEnCours(String),
    Pret(ResultatScanCatalogue),
    Erreur(String),
}

impl EtatCatalogueEnLigne {
    pub fn resultat(&self) -> Option<&ResultatScanCatalogue> {
        if let Self::Pret(r) = self {
            Some(r)
        } else {
            None
        }
    }

    pub fn est_en_cours(&self) -> bool {
        matches!(self, Self::ScanEnCours(_))
    }
}

#[derive(Deserialize)]
struct CatalogueJsonBrut {
    #[serde(default)]
    branche: Option<String>,
    #[serde(default)]
    modules: Vec<EntreeCatalogueJson>,
}

#[derive(Deserialize)]
struct EntreeCatalogueJson {
    #[serde(default)]
    categorie: String,
    #[serde(default)]
    nom: String,
    #[serde(default)]
    fichier: String,
    chemin: String,
    #[serde(default)]
    auteur: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    taille_octets: u64,
    #[serde(default)]
    sha256: Option<String>,
}

fn nom_lisible_depuis_fichier(fichier: &str) -> String {
    let base = fichier.rsplit('.').skip(1).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(".");
    let base = if base.is_empty() { fichier } else { base.as_str() };
    let mut out = String::new();
    for mot in base.split(['-', '_']).filter(|m| !m.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut chars = mot.chars();
        if let Some(c) = chars.next() {
            for maj in c.to_uppercase() {
                out.push(maj);
            }
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        fichier.to_string()
    } else {
        out
    }
}

/// Analyse le contenu d'un fichier `catalogue.json`.
pub fn parser_catalogue_json(
    json_str: &str,
    source: &SourceDepotGithub,
    branche_repli: &str,
) -> Result<ResultatScanCatalogue, String> {
    let brut: CatalogueJsonBrut =
        serde_json::from_str(json_str).map_err(|e| format!("catalogue.json invalide : {e}"))?;
    let branche_eff = source
        .branche
        .clone()
        .or_else(|| brut.branche.filter(|b| branche_valide(b)))
        .unwrap_or_else(|| branche_repli.to_string());

    let mut modules = Vec::new();
    for e in brut.modules {
        let chemin = e.chemin.trim();
        if !chemin_depot_valide(chemin) {
            continue;
        }
        let Some(cat) = CategorieModule::depuis_nom(&e.categorie)
            .or_else(|| CategorieModule::depuis_chemin(chemin))
        else {
            continue;
        };
        let fichier = if e.fichier.trim().is_empty() {
            chemin.rsplit('/').next().unwrap_or(chemin).to_string()
        } else {
            e.fichier.trim().to_string()
        };
        let nom = if e.nom.trim().is_empty() {
            nom_lisible_depuis_fichier(&fichier)
        } else {
            e.nom.trim().to_string()
        };
        let auteur = if e.auteur.trim().is_empty() {
            source.proprietaire.clone()
        } else {
            e.auteur.trim().to_string()
        };
        let sha256 = e.sha256.and_then(|s| {
            let h = s.trim().to_ascii_lowercase();
            (h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())).then_some(h)
        });
        let format_zip = e.format.eq_ignore_ascii_case("zip");
        let url_telechargement = source.url_raw(&branche_eff, chemin);

        modules.push(ModuleEnLigne {
            categorie: cat,
            nom,
            fichier,
            chemin: chemin.to_string(),
            auteur,
            version: if e.version.trim().is_empty() {
                "1.0".into()
            } else {
                e.version.trim().to_string()
            },
            description: e.description.trim().to_string(),
            format_zip,
            taille_octets: e.taille_octets,
            sha256,
            url_telechargement,
        });
    }

    modules.sort_by(|a, b| {
        a.categorie
            .ordre()
            .cmp(&b.categorie.ordre())
            .then_with(|| a.nom.to_lowercase().cmp(&b.nom.to_lowercase()))
    });

    Ok(ResultatScanCatalogue {
        source: source.clone(),
        branche_effective: branche_eff,
        mode: ModeSourceCatalogue::IndexCatalogueJson,
        modules,
    })
}

#[derive(Deserialize)]
struct ArbreGithubBrut {
    #[serde(default)]
    tree: Vec<EntreeArbreGithub>,
}

#[derive(Deserialize)]
struct EntreeArbreGithub {
    path: String,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    size: u64,
}

/// Analyse la réponse de `api.github.com/repos/<owner>/<repo>/git/trees/<branche>?recursive=1`.
pub fn parser_arbre_github(
    json_str: &str,
    source: &SourceDepotGithub,
    branche: &str,
) -> Result<ResultatScanCatalogue, String> {
    let brut: ArbreGithubBrut =
        serde_json::from_str(json_str).map_err(|e| format!("Réponse arbre GitHub invalide : {e}"))?;
    let mut modules = Vec::new();
    for item in brut.tree {
        if item.kind != "blob" || !chemin_depot_valide(&item.path) {
            continue;
        }
        let Some(cat) = CategorieModule::depuis_chemin(&item.path) else {
            continue;
        };
        let fichier = item.path.rsplit('/').next().unwrap_or(&item.path).to_string();
        let nom = nom_lisible_depuis_fichier(&fichier);
        let url_telechargement = source.url_raw(branche, &item.path);
        modules.push(ModuleEnLigne {
            categorie: cat,
            nom,
            fichier,
            chemin: item.path,
            auteur: source.proprietaire.clone(),
            version: "1.0".into(),
            description: format!("Module détecté sur {}", source.identifiant()),
            format_zip: false,
            taille_octets: item.size,
            sha256: None,
            url_telechargement,
        });
    }

    modules.sort_by(|a, b| {
        a.categorie
            .ordre()
            .cmp(&b.categorie.ordre())
            .then_with(|| a.nom.to_lowercase().cmp(&b.nom.to_lowercase()))
    });

    Ok(ResultatScanCatalogue {
        source: source.clone(),
        branche_effective: branche.to_string(),
        mode: ModeSourceCatalogue::ScanArbreGithub,
        modules,
    })
}

fn requete_http_texte(url: &str, accepter_github_api: bool) -> Result<(u16, String), String> {
    let ua = format!("Binamp/{VERSION_COURANTE}");
    let mut cmd = commande_curl();
    cmd.args([
        "-sSL",
        "--connect-timeout",
        "8",
        "--max-time",
        "18",
        "-H",
        &format!("User-Agent: {ua}"),
    ]);
    if accepter_github_api {
        cmd.args(["-H", "Accept: application/vnd.github+json"]);
    }
    let sortie = cmd
        .args(["-w", "\n%{http_code}", url])
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "curl introuvable pour interroger GitHub.".to_string())?;

    if !sortie.status.success() {
        return Err("Connexion à GitHub impossible.".into());
    }
    let texte = String::from_utf8_lossy(&sortie.stdout);
    let (corps, code_str) = texte
        .rsplit_once('\n')
        .unwrap_or((texte.as_ref(), "0"));
    let code: u16 = code_str.trim().parse().unwrap_or(0);
    Ok((code, corps.to_string()))
}

/// Scanne un dépôt GitHub (`catalogue.json` d'abord, puis repli sur l'arbre GitHub).
pub fn scanner_depot_github_sync(
    source: &SourceDepotGithub,
) -> Result<ResultatScanCatalogue, String> {
    let branches_a_tester: Vec<String> = match &source.branche {
        Some(b) => vec![b.clone()],
        None => vec!["main".into(), "master".into()],
    };

    // 1. Essai prioritaire : catalogue.json via raw.githubusercontent.com (pas de quota API)
    for branche in &branches_a_tester {
        let url_index = source.url_raw(branche, "catalogue.json");
        let (code, corps) = requete_http_texte(&url_index, false)?;
        if (200..300).contains(&code) {
            return parser_catalogue_json(&corps, source, branche);
        }
        if code != 404 {
            return Err(format!("GitHub a répondu HTTP {code} pour catalogue.json"));
        }
    }

    // 2. Repli automatique : scan récursif de l'arbre GitHub pour les dépôts sans catalogue.json
    let mut dernier_code = 404;
    for branche in &branches_a_tester {
        let url_arbre = format!(
            "https://api.github.com/repos/{}/{}/git/trees/{}?recursive=1",
            source.proprietaire,
            source.depot,
            encoder_chemin_url(branche)
        );
        let (code, corps) = requete_http_texte(&url_arbre, true)?;
        dernier_code = code;
        if (200..300).contains(&code) {
            return parser_arbre_github(&corps, source, branche);
        }
        if code == 403 || code == 429 {
            return Err("Limite API GitHub atteinte : ajoutez un catalogue.json ou réessayez plus tard.".into());
        }
    }

    if dernier_code == 404 {
        Err(format!(
            "Dépôt ou branche introuvable sur GitHub : {}",
            source.libelle_complet()
        ))
    } else {
        Err(format!("GitHub a répondu HTTP {dernier_code}"))
    }
}

/// Télécharge, vérifie (taille, SHA-256 si fourni, format JSON/ZIP v3) et installe un module.
pub fn installer_module_en_ligne_sync(module: &ModuleEnLigne) -> Result<ModuleInstalle, String> {
    if !module
        .url_telechargement
        .starts_with("https://raw.githubusercontent.com/")
    {
        return Err("URL de téléchargement refusée (domaine GitHub brut requis).".into());
    }
    if module.taille_octets as usize > TAILLE_MAX_PAQUET_OCTETS {
        return Err("Paquet trop volumineux (limite : 16 Mo).".into());
    }

    let ua = format!("Binamp/{VERSION_COURANTE}");
    let max_taille = TAILLE_MAX_PAQUET_OCTETS.to_string();
    let sortie = commande_curl()
        .args([
            "-fsSL",
            "--connect-timeout",
            "8",
            "--max-time",
            "45",
            "--max-filesize",
            &max_taille,
            "-H",
            &format!("User-Agent: {ua}"),
            &module.url_telechargement,
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "curl introuvable pour télécharger le module.".to_string())?;

    if !sortie.status.success() {
        return Err(format!("Téléchargement échoué pour « {} ».", module.nom));
    }

    let octets = sortie.stdout;
    if octets.is_empty() {
        return Err(format!("Fichier vide reçu pour « {} ».", module.nom));
    }
    if octets.len() > TAILLE_MAX_PAQUET_OCTETS {
        return Err("Paquet trop volumineux (limite : 16 Mo).".into());
    }

    if let Some(ref attendu) = module.sha256 {
        let reel = sha256_octets_hex(&octets);
        if reel != *attendu {
            return Err(format!(
                "Empreinte SHA-256 invalide pour « {} » : installation annulée.",
                module.nom
            ));
        }
    }

    match module.categorie {
        CategorieModule::Theme => {
            let (chemin, theme) = importer_octets_theme(&octets)?;
            Ok(ModuleInstalle::Theme { chemin, theme })
        }
        CategorieModule::Deco => {
            let (chemin, deco) = importer_octets_deco(&octets)?;
            Ok(ModuleInstalle::Deco { chemin, deco })
        }
        CategorieModule::Visu => {
            let (chemin, visu) = importer_octets_visu(&octets)?;
            Ok(ModuleInstalle::Visu { chemin, visu })
        }
        CategorieModule::Fx => {
            let (chemin, fx) = importer_octets_fx(&octets)?;
            Ok(ModuleInstalle::Fx { chemin, fx })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalisation_depot_github_formats_courants_et_rejets() {
        let def = normaliser_depot_github("").unwrap();
        assert_eq!(def.identifiant(), "8run0d/Binamp");
        assert!(def.est_officiel());

        let simple = normaliser_depot_github("alice/binamp-packs").unwrap();
        assert_eq!(simple.identifiant(), "alice/binamp-packs");
        assert_eq!(simple.branche, None);
        assert!(!simple.est_officiel());

        let branche = normaliser_depot_github("alice/binamp-packs@dev").unwrap();
        assert_eq!(branche.identifiant(), "alice/binamp-packs");
        assert_eq!(branche.branche.as_deref(), Some("dev"));

        let url = normaliser_depot_github("https://github.com/alice/binamp-packs.git").unwrap();
        assert_eq!(url.identifiant(), "alice/binamp-packs");
        assert_eq!(url.branche, None);

        let url_tree =
            normaliser_depot_github("https://github.com/alice/binamp-packs/tree/v2/packs").unwrap();
        assert_eq!(url_tree.identifiant(), "alice/binamp-packs");
        assert_eq!(url_tree.branche.as_deref(), Some("v2/packs"));

        assert!(normaliser_depot_github("https://example.org/alice/repo").is_err());
        assert!(normaliser_depot_github("alice/../secret").is_err());
        assert!(normaliser_depot_github("un_seul_segment").is_err());
    }

    #[test]
    fn parsing_catalogue_json_valide_et_filtre_chemins_dangereux() {
        let src = normaliser_depot_github("8run0d/Binamp").unwrap();
        let json = r#"{
            "version": 1,
            "depot": "8run0d/Binamp",
            "branche": "main",
            "modules": [
                {
                    "categorie": "theme",
                    "nom": "Studio Nuit",
                    "fichier": "studio-nuit.binamptheme",
                    "chemin": "themes/studio-nuit.binamptheme",
                    "auteur": "Alice",
                    "version": "1.2",
                    "description": "Palette sombre chaleureuse.",
                    "format": "zip",
                    "taille_octets": 42000,
                    "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
                },
                {
                    "categorie": "fx",
                    "nom": "Évasion",
                    "chemin": "../etc/passwd"
                }
            ]
        }"#;
        let res = parser_catalogue_json(json, &src, "main").unwrap();
        assert_eq!(res.mode, ModeSourceCatalogue::IndexCatalogueJson);
        assert_eq!(res.modules.len(), 1);
        let m = &res.modules[0];
        assert_eq!(m.categorie, CategorieModule::Theme);
        assert_eq!(m.nom, "Studio Nuit");
        assert_eq!(m.auteur, "Alice");
        assert!(m.format_zip);
        assert_eq!(
            m.url_telechargement,
            "https://raw.githubusercontent.com/8run0d/Binamp/main/themes/studio-nuit.binamptheme"
        );
    }

    #[test]
    fn parsing_arbre_github_detecte_les_quatre_familles_de_packs() {
        let src = normaliser_depot_github("bob/mes-packs").unwrap();
        let json = r#"{
            "tree": [
                {"path": "README.md", "type": "blob", "size": 500},
                {"path": "themes/retro-amber.binamptheme", "type": "blob", "size": 2400},
                {"path": "decos/bande-or.binampdeco", "type": "blob", "size": 800},
                {"path": "visus/spectre-bleu.binampvisu", "type": "blob", "size": 900},
                {"path": "fx/master-doux.binampfx", "type": "blob", "size": 1100},
                {"path": "themes", "type": "tree", "size": 0}
            ]
        }"#;
        let res = parser_arbre_github(json, &src, "main").unwrap();
        assert_eq!(res.mode, ModeSourceCatalogue::ScanArbreGithub);
        assert_eq!(res.modules.len(), 4);
        assert_eq!(res.modules[0].categorie, CategorieModule::Theme);
        assert_eq!(res.modules[0].nom, "Retro Amber");
        assert_eq!(res.modules[1].categorie, CategorieModule::Deco);
        assert_eq!(res.modules[2].categorie, CategorieModule::Visu);
        assert_eq!(res.modules[3].categorie, CategorieModule::Fx);
    }
}
