//! Persistance des réglages de Binamp (`~/.config/binamp/reglages.json`) avec écriture
//! asynchrone différée hors thread UI pour éviter toute micro-latence lors des interactions.

use crate::assignations::TableAssignations;
use binamp_audio::{ReglageEffets, ReglageEq};
use binamp_visuel::{
    BudgetGraphique, ConfigShowcase, EtatRacksFx, FichierTheme, ModeFormeOnde, ModeTheme,
    ModeVisualiseur, PaletteVisu, RackFxId, StyleDisque, StyleTheme, ThemeBinamp, ACCENTS_PROPOSES,
    EXTENSION_THEME, INDEX_ACCENT_DEFAUT,
};
use serde::{Deserialize, Deserializer, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Préréglage d'égaliseur sauvegardé par l'utilisateur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PresetEqPerso {
    pub nom: String,
    pub reglage: ReglageEq,
}

/// État d'affichage d'un panneau modulaire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EtatPanneau {
    Ancre,
    Detache,
    Masque,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PanneauId {
    Visu,
    Fx,
    Playlist,
    Parametres,
    /// Racks FX individuels séparés en fenêtres filles indépendantes.
    RackEq,
    RackSpatial,
    RackComp,
    RackTonalite,
}

impl PanneauId {
    pub fn depuis_rack(rack: RackFxId) -> Self {
        match rack {
            RackFxId::Egaliseur => Self::RackEq,
            RackFxId::Spatial => Self::RackSpatial,
            RackFxId::Compresseur => Self::RackComp,
            RackFxId::Tonalite => Self::RackTonalite,
        }
    }

    pub fn vers_rack(self) -> Option<RackFxId> {
        match self {
            Self::RackEq => Some(RackFxId::Egaliseur),
            Self::RackSpatial => Some(RackFxId::Spatial),
            Self::RackComp => Some(RackFxId::Compresseur),
            Self::RackTonalite => Some(RackFxId::Tonalite),
            _ => None,
        }
    }

    pub fn id_fille(self) -> &'static str {
        match self {
            Self::Visu => "binamp-visu",
            Self::Fx => "binamp-fx",
            Self::Playlist => "binamp-playlist",
            Self::Parametres => "binamp-params",
            Self::RackEq => "binamp-rack-eq",
            Self::RackSpatial => "binamp-rack-spatial",
            Self::RackComp => "binamp-rack-comp",
            Self::RackTonalite => "binamp-rack-tonalite",
        }
    }

    pub fn depuis_id_fille(id: &str) -> Option<Self> {
        match id {
            "binamp-visu" => Some(Self::Visu),
            "binamp-fx" | "binamp-effets" => Some(Self::Fx),
            "binamp-playlist" => Some(Self::Playlist),
            "binamp-params" => Some(Self::Parametres),
            "binamp-rack-eq" | "binamp-eq" => Some(Self::RackEq),
            "binamp-rack-spatial" => Some(Self::RackSpatial),
            "binamp-rack-comp" => Some(Self::RackComp),
            "binamp-rack-tonalite" => Some(Self::RackTonalite),
            _ => None,
        }
    }

    pub fn titre_fenetre(self) -> &'static str {
        match self {
            Self::Visu => "Binamp — Visualisation",
            Self::Fx => "Binamp — Rack FX",
            Self::Playlist => "Binamp — Playlist",
            Self::Parametres => "Binamp — Paramètres",
            Self::RackEq => "Binamp — Égaliseur",
            Self::RackSpatial => "Binamp — Imagerie Stéréo",
            Self::RackComp => "Binamp — Compresseur",
            Self::RackTonalite => "Binamp — Tonalité",
        }
    }

    pub fn taille_defaut(self) -> [f32; 2] {
        match self {
            Self::Visu => [680.0, 320.0],
            Self::Fx => [720.0, 380.0],
            Self::Playlist => [520.0, 480.0],
            Self::Parametres => [540.0, 472.0],
            Self::RackEq => [660.0, 310.0],
            Self::RackSpatial => [480.0, 230.0],
            Self::RackComp => [580.0, 260.0],
            Self::RackTonalite => [500.0, 220.0],
        }
    }
}

fn etat_ancre() -> EtatPanneau {
    EtatPanneau::Ancre
}

fn etat_masque() -> EtatPanneau {
    EtatPanneau::Masque
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DispositionPanneaux {
    #[serde(default = "etat_ancre")]
    pub visu: EtatPanneau,
    #[serde(default = "etat_ancre")]
    pub fx: EtatPanneau,
    #[serde(default = "etat_ancre")]
    pub playlist: EtatPanneau,
    #[serde(default = "etat_masque")]
    pub parametres: EtatPanneau,
}

impl Default for DispositionPanneaux {
    fn default() -> Self {
        Self {
            visu: EtatPanneau::Ancre,
            fx: EtatPanneau::Ancre,
            playlist: EtatPanneau::Ancre,
            parametres: EtatPanneau::Masque,
        }
    }
}

impl DispositionPanneaux {
    pub fn etat(&self, id: PanneauId) -> EtatPanneau {
        match id {
            PanneauId::Visu => self.visu,
            PanneauId::Fx => self.fx,
            PanneauId::Playlist => self.playlist,
            PanneauId::Parametres => self.parametres,
            PanneauId::RackEq
            | PanneauId::RackSpatial
            | PanneauId::RackComp
            | PanneauId::RackTonalite => EtatPanneau::Masque,
        }
    }

    pub fn definir(&mut self, id: PanneauId, etat: EtatPanneau) {
        match id {
            PanneauId::Visu => self.visu = etat,
            PanneauId::Fx => self.fx = etat,
            PanneauId::Playlist => self.playlist = etat,
            PanneauId::Parametres => self.parametres = etat,
            PanneauId::RackEq
            | PanneauId::RackSpatial
            | PanneauId::RackComp
            | PanneauId::RackTonalite => {}
        }
    }

    pub fn basculer_visibilite(&mut self, id: PanneauId) {
        let cur = self.etat(id);
        let next = match cur {
            EtatPanneau::Masque => EtatPanneau::Ancre,
            EtatPanneau::Ancre | EtatPanneau::Detache => EtatPanneau::Masque,
        };
        self.definir(id, next);
    }

    pub fn basculer_detachement(&mut self, id: PanneauId) {
        let cur = self.etat(id);
        let next = match cur {
            EtatPanneau::Detache => EtatPanneau::Ancre,
            EtatPanneau::Ancre | EtatPanneau::Masque => EtatPanneau::Detache,
        };
        self.definir(id, next);
    }
}

fn deserialiser_mode_visu<'de, D>(deserializer: D) -> Result<ModeVisualiseur, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value::<ModeVisualiseur>(val).unwrap_or_default())
}

fn vrai_defaut() -> bool {
    true
}

fn glow_defaut() -> f32 {
    0.55
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReglagesBinamp {
    #[serde(default)]
    pub style_theme: StyleTheme,
    /// Thème personnalisé chargé depuis un fichier `.binamptheme` (si `None`, utilise le thème intégré).
    #[serde(default)]
    pub theme_perso: Option<FichierTheme>,
    pub mode_theme: ModeTheme,
    pub budget: BudgetGraphique,
    pub accent_sombre: [u8; 3],
    pub accent_clair: [u8; 3],
    pub teinte_libre: Option<f32>,
    #[serde(default = "glow_defaut")]
    pub glow_accent: f32,
    #[serde(default, deserialize_with = "deserialiser_mode_visu")]
    pub mode_visu: ModeVisualiseur,
    #[serde(default)]
    pub palette_visu: PaletteVisu,
    #[serde(default)]
    pub showcase: ConfigShowcase,
    #[serde(default)]
    pub style_disque: StyleDisque,
    #[serde(default = "vrai_defaut")]
    pub glow_disque: bool,
    #[serde(default)]
    pub mode_forme_onde: ModeFormeOnde,
    #[serde(default)]
    pub minutage_restant: bool,
    #[serde(default)]
    pub minutage_millisecondes: bool,
    #[serde(default)]
    pub presets_eq: Vec<PresetEqPerso>,
    #[serde(default)]
    pub nom_preset_eq: Option<String>,
    pub mode_leger: bool,
    pub volume: f32,
    pub balance: f32,
    pub eq: ReglageEq,
    #[serde(default)]
    pub effets: ReglageEffets,
    #[serde(default)]
    pub racks_fx: EtatRacksFx,
    #[serde(default)]
    pub panneaux: DispositionPanneaux,
    #[serde(default)]
    pub conserver_playlist: bool,
    #[serde(default = "vrai_defaut")]
    pub reseau_autorise: bool,
    #[serde(default = "vrai_defaut")]
    pub maj_auto: bool,
    #[serde(default)]
    pub ignorer_toutes_maj: bool,
    #[serde(default)]
    pub derniere_verif_maj_sec: u64,
    #[serde(default)]
    pub assignations: TableAssignations,
}

impl Default for ReglagesBinamp {
    fn default() -> Self {
        Self {
            style_theme: StyleTheme::Classique,
            theme_perso: None,
            mode_theme: ModeTheme::Sombre,
            budget: BudgetGraphique::Equilibre,
            accent_sombre: ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT].sombre,
            accent_clair: ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT].clair,
            teinte_libre: None,
            glow_accent: glow_defaut(),
            mode_visu: ModeVisualiseur::Constellation,
            palette_visu: PaletteVisu::Accent,
            showcase: ConfigShowcase::default(),
            style_disque: StyleDisque::AlbumAuto,
            glow_disque: true,
            mode_forme_onde: ModeFormeOnde::PisteComplete,
            minutage_restant: false,
            minutage_millisecondes: false,
            presets_eq: Vec::new(),
            nom_preset_eq: Some("Plat".into()),
            mode_leger: false,
            volume: 0.8,
            balance: 0.0,
            eq: ReglageEq::default(),
            effets: ReglageEffets::default(),
            racks_fx: EtatRacksFx::default(),
            panneaux: DispositionPanneaux::default(),
            conserver_playlist: false,
            reseau_autorise: true,
            maj_auto: true,
            ignorer_toutes_maj: false,
            derniere_verif_maj_sec: 0,
            assignations: TableAssignations::default(),
        }
    }
}

impl ReglagesBinamp {
    pub fn theme(&self) -> ThemeBinamp {
        if let Some(ref perso) = self.theme_perso {
            return perso.construire_theme(
                self.mode_theme,
                self.budget,
                self.accent_sombre,
                self.accent_clair,
                self.glow_accent,
            );
        }
        ThemeBinamp::construire_avec_style(
            self.style_theme,
            self.mode_theme,
            self.budget,
            self.accent_sombre,
            self.accent_clair,
        )
        .avec_glow(self.glow_accent)
    }

    /// Change de famille de thème intégré (`Binamp Classique` ↔ `Papier`) en adoptant son climat
    /// naturel et son accent signature si aucune teinte libre personnalisée n'était choisie.
    pub fn appliquer_style_theme(&mut self, style: StyleTheme) {
        if self.theme_perso.is_none() && self.style_theme == style {
            return;
        }
        self.theme_perso = None;
        self.style_theme = style;
        self.mode_theme = style.mode_defaut();
        if self.teinte_libre.is_none() {
            let def = style.accent_defaut();
            self.accent_sombre = def.sombre;
            self.accent_clair = def.clair;
        }
    }

    /// Applique un thème chargé depuis un fichier `.binamptheme`.
    pub fn appliquer_fichier_theme(&mut self, fichier: FichierTheme) {
        self.style_theme = fichier.style;
        self.mode_theme = fichier.mode_defaut;
        self.teinte_libre = None;
        let (a_s, a_c) = fichier.accent_defaut_rvb();
        self.accent_sombre = a_s;
        self.accent_clair = a_c;
        self.glow_accent = fichier.lueur;
        self.theme_perso = Some(fichier);
    }

    /// Construit le `.binamptheme` représentatif du thème actuel (prêt à exporter/partager).
    pub fn fichier_theme_courant(&self) -> FichierTheme {
        let mut f = self
            .theme_perso
            .clone()
            .unwrap_or_else(|| FichierTheme::depuis_style(self.style_theme));
        f.mode_defaut = self.mode_theme;
        f.lueur = self.glow_accent;
        // Met la couleur d'accent courante en première position pour que l'import retrouve le rendu exact
        let hex_s = format!(
            "#{:02X}{:02X}{:02X}",
            self.accent_sombre[0], self.accent_sombre[1], self.accent_sombre[2]
        );
        let hex_c = format!(
            "#{:02X}{:02X}{:02X}",
            self.accent_clair[0], self.accent_clair[1], self.accent_clair[2]
        );
        if let Some(pos) = f
            .accents
            .iter()
            .position(|a| a.sombre.eq_ignore_ascii_case(&hex_s))
        {
            if pos > 0 {
                let a = f.accents.remove(pos);
                f.accents.insert(0, a);
            }
        } else {
            f.accents.insert(
                0,
                binamp_visuel::AccentThemePerso {
                    nom: "Accent".into(),
                    sombre: hex_s,
                    clair: hex_c,
                },
            );
            if f.accents.len() > 6 {
                f.accents.truncate(6);
            }
        }
        f
    }

    /// Palette d'accents (sombre, clair) pour les pastilles du menu Paramètres.
    pub fn accents_actifs(&self) -> Vec<(String, [u8; 3], [u8; 3])> {
        if let Some(ref perso) = self.theme_perso {
            perso
                .accents
                .iter()
                .take(6)
                .map(|a| (a.nom.clone(), a.rvb_sombre(), a.rvb_clair()))
                .collect()
        } else {
            self.style_theme
                .accents()
                .iter()
                .map(|p| (p.nom.to_string(), p.sombre, p.clair))
                .collect()
        }
    }

    pub fn appliquer_teinte_libre(&mut self, teinte_deg: f32) {
        let h = teinte_deg.rem_euclid(360.0);
        self.teinte_libre = Some(h);
        self.accent_sombre = tsl_vers_rvb(h, 0.94, 0.56);
        self.accent_clair = tsl_vers_rvb(h, 0.88, 0.40);
    }

    pub fn charger() -> Self {
        let Some(p) = chemin_reglages() else {
            return Self::default();
        };
        fs::read_to_string(p)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn sauvegarder(&self) {
        let Some(p) = chemin_reglages() else {
            return;
        };
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(p, json);
        }
    }

    /// Met à jour l'icône système de Binamp (`hicolor` SVG + PNG RGBA 32 à 512 sur fond transparent)
    /// pour qu'elle reflète la couleur d'accent choisie par l'utilisateur, puis notifie le bureau (Linux).
    #[cfg(not(target_os = "linux"))]
    pub fn synchroniser_icone_bureau(&self) {}

    /// Met à jour l'icône système de Binamp (`hicolor` SVG + PNG RGBA 32 à 512 sur fond transparent)
    /// pour qu'elle reflète la couleur d'accent choisie par l'utilisateur, puis notifie le bureau.
    #[cfg(target_os = "linux")]
    pub fn synchroniser_icone_bureau(&self) {
        let Some(data_dir) = dirs::data_dir() else {
            return;
        };
        let hicolor = data_dir.join("icons/hicolor");
        let icone_dir = hicolor.join("scalable/apps");
        if fs::create_dir_all(&icone_dir).is_err() {
            return;
        }
        let [r, g, b] = match self.mode_theme {
            ModeTheme::Sombre => self.accent_sombre,
            ModeTheme::Clair => self.accent_clair,
        };
        let hex = format!("#{r:02X}{g:02X}{b:02X}");
        let svg = include_str!("../../../outils/binamp.svg")
            .replace("#FACC15", &hex)
            .replace("#FF2222", &hex);
        let svg_dest = icone_dir.join("binamp.svg");
        // Éviter de relancer 6× ImageMagick + kbuildsycoca6 au démarrage si l'icône est déjà à jour.
        if fs::read_to_string(&svg_dest).ok().as_deref() == Some(svg.as_str()) {
            return;
        }
        let svg_tmp = icone_dir.join("binamp.svg.nouveau");
        if fs::write(&svg_tmp, svg).is_ok() {
            let _ = fs::rename(&svg_tmp, &svg_dest);
        }

        let lancer = |prog: &str, args: &[&str]| {
            let _ = Command::new(prog)
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        };

        let svg_s = svg_dest.to_string_lossy().into_owned();
        for taille in [32u32, 48, 64, 128, 256, 512] {
            let dir = hicolor.join(format!("{taille}x{taille}/apps"));
            if fs::create_dir_all(&dir).is_ok() {
                let dest = dir.join("binamp.png");
                let tmp = dir.join("binamp.png.nouveau.png");
                let sortie = format!("PNG32:{}", tmp.to_string_lossy());
                let dim = format!("{taille}x{taille}");
                let ok = Command::new("magick")
                    .args(["-background", "none", &svg_s, "-resize", &dim, &sortie])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success());
                if ok {
                    let _ = fs::rename(&tmp, &dest);
                }
            }
        }

        let hicolor_s = hicolor.to_string_lossy().into_owned();
        lancer("gtk-update-icon-cache", &["-f", "-t", &hicolor_s]);
        let desktop = data_dir.join("applications/binamp.desktop");
        if desktop.is_file() {
            let desktop_s = desktop.to_string_lossy().into_owned();
            lancer("touch", &[&desktop_s]);
        }
        lancer("kbuildsycoca6", &["--noincremental"]);
        lancer(
            "dbus-send",
            &[
                "--session",
                "--type=signal",
                "/KIconLoader",
                "org.kde.KIconLoader.iconChanged",
                "int32:0",
            ],
        );
    }
}

enum MsgSauvegarde {
    Ecrire {
        reglages: Box<ReglagesBinamp>,
        icone: bool,
    },
    Quitter,
}

/// Fil dédié aux écritures disque de `reglages.json` et de l'icône SVG, avec regroupement
/// (debounce 350 ms) pour garantir zéro blocage I/O dans le thread d'interface.
pub struct SauvegardeDifferee {
    tx: Option<Sender<MsgSauvegarde>>,
    fil: Option<JoinHandle<()>>,
}

impl SauvegardeDifferee {
    pub fn demarrer(actif: bool) -> Self {
        if !actif {
            return Self {
                tx: None,
                fil: None,
            };
        }
        let (tx, rx) = mpsc::channel::<MsgSauvegarde>();
        let fil = thread::Builder::new()
            .name("binamp-config-io".into())
            .spawn(move || {
                const DELAI: Duration = Duration::from_millis(350);
                let mut en_attente: Option<Box<ReglagesBinamp>> = None;
                let mut maj_icone = false;
                let mut echeance: Option<Instant> = None;

                loop {
                    let msg = if let Some(lim) = echeance {
                        let reste = lim.saturating_duration_since(Instant::now());
                        match rx.recv_timeout(reste) {
                            Ok(m) => Some(m),
                            Err(RecvTimeoutError::Timeout) => {
                                if let Some(reg) = en_attente.take() {
                                    reg.sauvegarder();
                                    if maj_icone {
                                        reg.synchroniser_icone_bureau();
                                        maj_icone = false;
                                    }
                                }
                                echeance = None;
                                continue;
                            }
                            Err(RecvTimeoutError::Disconnected) => None,
                        }
                    } else {
                        rx.recv().ok()
                    };

                    match msg {
                        Some(MsgSauvegarde::Ecrire { reglages, icone }) => {
                            en_attente = Some(reglages);
                            maj_icone |= icone;
                            echeance = Some(Instant::now() + DELAI);
                        }
                        Some(MsgSauvegarde::Quitter) | None => {
                            if let Some(reg) = en_attente.take() {
                                reg.sauvegarder();
                                if maj_icone {
                                    reg.synchroniser_icone_bureau();
                                }
                            }
                            break;
                        }
                    }
                }
            })
            .ok();
        Self {
            tx: Some(tx),
            fil,
        }
    }

    /// Programme une sauvegarde différée des réglages (non bloquante).
    pub fn planifier(&self, reglages: &ReglagesBinamp, avec_icone: bool) {
        if let Some(ref tx) = self.tx {
            let _ = tx.send(MsgSauvegarde::Ecrire {
                reglages: Box::new(reglages.clone()),
                icone: avec_icone,
            });
        }
    }
}

impl Drop for SauvegardeDifferee {
    fn drop(&mut self) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(MsgSauvegarde::Quitter);
        }
        if let Some(h) = self.fil.take() {
            let _ = h.join();
        }
    }
}

pub fn chemin_reglages() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("binamp").join("reglages.json"))
}

/// Dossier des thèmes utilisateur échangeables (`~/.config/binamp/themes/`).
pub fn dossier_themes() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("binamp").join("themes"))
}

/// Liste tous les fichiers `.binamptheme` valides trouvés dans le dossier thèmes utilisateur.
pub fn lister_themes_utilisateur() -> Vec<(PathBuf, FichierTheme)> {
    let Some(dir) = dossier_themes() else {
        return Vec::new();
    };
    let Ok(entrees) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entrees.flatten() {
        let p = e.path();
        if p.extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_THEME))
        {
            if let Ok(txt) = fs::read_to_string(&p) {
                if let Ok(f) = FichierTheme::depuis_json(&txt) {
                    out.push((p, f));
                }
            }
        }
    }
    out.sort_by(|a, b| a.1.nom.to_lowercase().cmp(&b.1.nom.to_lowercase()));
    out
}

/// Importe et valide un fichier `.binamptheme`, le copie dans le dossier thèmes utilisateur.
pub fn importer_fichier_theme(source: &Path) -> Result<(PathBuf, FichierTheme), String> {
    let txt = fs::read_to_string(source)
        .map_err(|e| format!("Lecture impossible de {} : {e}", source.display()))?;
    let theme = FichierTheme::depuis_json(&txt)?;
    let dir = dossier_themes().ok_or_else(|| "Dossier de configuration introuvable.".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Création dossier thèmes impossible : {e}"))?;
    let slug: String = theme
        .nom
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-');
    let nom_fich = if slug.is_empty() {
        format!("theme.{EXTENSION_THEME}")
    } else {
        format!("{slug}.{EXTENSION_THEME}")
    };
    let dest = dir.join(nom_fich);
    let json = theme.vers_json()?;
    fs::write(&dest, json).map_err(|e| format!("Écriture thème impossible : {e}"))?;
    Ok((dest, theme))
}

/// Exporte un thème au format `.binamptheme` vers le chemin choisi.
pub fn exporter_fichier_theme(theme: &FichierTheme, dest: &Path) -> Result<PathBuf, String> {
    let mut cible = dest.to_path_buf();
    if !cible
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_THEME))
    {
        cible.set_extension(EXTENSION_THEME);
    }
    if let Some(parent) = cible.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json = theme.vers_json()?;
    fs::write(&cible, json).map_err(|e| format!("Export .binamptheme impossible : {e}"))?;
    Ok(cible)
}

/// Convertit une teinte TSL (H en degrés, S et L en 0..1) vers RVB 8 bits.
pub fn tsl_vers_rvb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}
