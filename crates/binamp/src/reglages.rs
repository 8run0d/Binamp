//! Persistance des réglages de Binamp (`~/.config/binamp/reglages.json`) avec écriture
//! asynchrone différée hors thread UI pour éviter toute micro-latence lors des interactions.

use crate::assignations::TableAssignations;
use binamp_audio::{ConfigCodecs, ReglageEffets, ReglageEq};
use binamp_visuel::{
    deballer_paquet, est_archive_zip, BudgetGraphique, ConfigShowcase, CouleursVisuPerso,
    EtatRacksFx, FichierDeco, FichierFx, FichierTheme, FichierVisu, ModeFormeOnde, ModeTheme,
    ModeVisualiseur, PaletteDecoPerso, PaletteKinetik, PaletteVisu, RackFxId, RessourcesPaquet,
    StyleCartePerforee, StyleCassette, StyleDisque, StyleLecteurVertical, StyleTheme, ThemeBinamp,
    TypeDecoration,
    ACCENTS_PROPOSES, EXTENSION_DECO, EXTENSION_FX, EXTENSION_THEME, EXTENSION_VISU,
    INDEX_ACCENT_DEFAUT,
};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
            Self::Parametres => [580.0, 560.0],
            Self::RackEq => [660.0, 310.0],
            Self::RackSpatial => [480.0, 230.0],
            Self::RackComp => [580.0, 260.0],
            Self::RackTonalite => [500.0, 220.0],
        }
    }
}

fn etat_masque() -> EtatPanneau {
    EtatPanneau::Masque
}

/// Les trois panneaux de contenu ancrables, réordonnables et détachables dans la fenêtre principale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PanneauContenu {
    Visu,
    Fx,
    Playlist,
}

impl PanneauContenu {
    pub const TOUS: [Self; 3] = [Self::Visu, Self::Fx, Self::Playlist];

    pub fn vers_id(self) -> PanneauId {
        match self {
            Self::Visu => PanneauId::Visu,
            Self::Fx => PanneauId::Fx,
            Self::Playlist => PanneauId::Playlist,
        }
    }

    pub fn depuis_id(id: PanneauId) -> Option<Self> {
        match id {
            PanneauId::Visu => Some(Self::Visu),
            PanneauId::Fx => Some(Self::Fx),
            PanneauId::Playlist => Some(Self::Playlist),
            _ => None,
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Visu => "Visualisation",
            Self::Fx => "Rack FX",
            Self::Playlist => "Playlist",
        }
    }
}

/// Zone d'ancrage d'un panneau dans la fenêtre principale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneAncrage {
    /// Empilé sous les contrôles de lecture (colonne principale).
    Principal,
    /// Empilé dans la colonne latérale de droite (en mode paysage large).
    Droite,
}

fn ordre_principal_defaut() -> Vec<PanneauContenu> {
    vec![PanneauContenu::Visu, PanneauContenu::Fx]
}

fn ordre_droite_defaut() -> Vec<PanneauContenu> {
    vec![PanneauContenu::Playlist]
}

fn ratio_colonnes_defaut() -> f32 {
    0.63
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DispositionPanneaux {
    #[serde(default = "etat_masque")]
    pub visu: EtatPanneau,
    #[serde(default = "etat_masque")]
    pub fx: EtatPanneau,
    #[serde(default = "etat_masque")]
    pub playlist: EtatPanneau,
    #[serde(default = "etat_masque")]
    pub parametres: EtatPanneau,
    /// Ordre des panneaux placés dans la colonne principale (sous les contrôles).
    #[serde(default = "ordre_principal_defaut")]
    pub ordre_principal: Vec<PanneauContenu>,
    /// Ordre des panneaux placés dans la colonne de droite (paysage).
    #[serde(default = "ordre_droite_defaut")]
    pub ordre_droite: Vec<PanneauContenu>,
    /// Part de largeur allouée à la colonne principale lorsque les deux colonnes sont affichées.
    #[serde(default = "ratio_colonnes_defaut")]
    pub ratio_colonnes: f32,
}

impl Default for DispositionPanneaux {
    fn default() -> Self {
        Self {
            visu: EtatPanneau::Masque,
            fx: EtatPanneau::Masque,
            playlist: EtatPanneau::Masque,
            parametres: EtatPanneau::Masque,
            ordre_principal: ordre_principal_defaut(),
            ordre_droite: ordre_droite_defaut(),
            ratio_colonnes: ratio_colonnes_defaut(),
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
            EtatPanneau::Masque => {
                if id == PanneauId::Parametres {
                    EtatPanneau::Detache
                } else {
                    EtatPanneau::Ancre
                }
            }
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

    /// Garantit que chaque panneau de contenu apparaît exactement une fois entre les deux colonnes.
    pub fn normaliser(&mut self) {
        let mut vus = Vec::with_capacity(3);
        self.ordre_principal.retain(|&p| {
            if vus.contains(&p) {
                false
            } else {
                vus.push(p);
                true
            }
        });
        self.ordre_droite.retain(|&p| {
            if vus.contains(&p) {
                false
            } else {
                vus.push(p);
                true
            }
        });
        for p in PanneauContenu::TOUS {
            if !vus.contains(&p) {
                if p == PanneauContenu::Playlist {
                    self.ordre_droite.push(p);
                } else {
                    self.ordre_principal.push(p);
                }
            }
        }
        self.ratio_colonnes = self.ratio_colonnes.clamp(0.38, 0.78);
    }

    /// Retourne `(principal_ancres, droite_ancres)` dans l'ordre exact défini par l'utilisateur.
    pub fn ancres_par_zone(&self) -> (Vec<PanneauContenu>, Vec<PanneauContenu>) {
        let mut p_gauche = Vec::with_capacity(3);
        let mut p_droite = Vec::with_capacity(3);
        let mut vus = Vec::with_capacity(3);
        for &p in &self.ordre_principal {
            if !vus.contains(&p) {
                vus.push(p);
                if self.etat(p.vers_id()) == EtatPanneau::Ancre {
                    p_gauche.push(p);
                }
            }
        }
        for &p in &self.ordre_droite {
            if !vus.contains(&p) {
                vus.push(p);
                if self.etat(p.vers_id()) == EtatPanneau::Ancre {
                    p_droite.push(p);
                }
            }
        }
        // Sécurité si un panneau n'était dans aucune liste
        for p in PanneauContenu::TOUS {
            if !vus.contains(&p) && self.etat(p.vers_id()) == EtatPanneau::Ancre {
                if p == PanneauContenu::Playlist {
                    p_droite.push(p);
                } else {
                    p_gauche.push(p);
                }
            }
        }
        (p_gauche, p_droite)
    }

    /// Retourne la zone d'ancrage actuelle d'un panneau de contenu.
    pub fn zone_de(&self, p: PanneauContenu) -> ZoneAncrage {
        if self.ordre_droite.contains(&p) {
            ZoneAncrage::Droite
        } else {
            ZoneAncrage::Principal
        }
    }

    /// Ancre `p` dans la zone `zone` à l'indice `index` (en le retirant de son ancien emplacement).
    pub fn placer_panneau(&mut self, p: PanneauContenu, zone: ZoneAncrage, index: usize) {
        self.normaliser();
        self.ordre_principal.retain(|&x| x != p);
        self.ordre_droite.retain(|&x| x != p);
        let liste = match zone {
            ZoneAncrage::Principal => &mut self.ordre_principal,
            ZoneAncrage::Droite => &mut self.ordre_droite,
        };
        let idx = index.min(liste.len());
        liste.insert(idx, p);
        self.definir(p.vers_id(), EtatPanneau::Ancre);
    }

    /// Insère `p` juste au-dessus ou juste en dessous d'un panneau `cible` (dans la même colonne que `cible`).
    pub fn placer_relatif(&mut self, p: PanneauContenu, cible: PanneauContenu, au_dessus: bool) {
        if p == cible {
            self.definir(p.vers_id(), EtatPanneau::Ancre);
            return;
        }
        self.normaliser();
        let zone = self.zone_de(cible);
        self.ordre_principal.retain(|&x| x != p);
        self.ordre_droite.retain(|&x| x != p);
        let liste = match zone {
            ZoneAncrage::Principal => &mut self.ordre_principal,
            ZoneAncrage::Droite => &mut self.ordre_droite,
        };
        let pos = liste.iter().position(|&x| x == cible).unwrap_or(liste.len());
        let idx = if au_dessus { pos } else { (pos + 1).min(liste.len()) };
        liste.insert(idx, p);
        self.definir(p.vers_id(), EtatPanneau::Ancre);
    }

    /// Monte ou descend `p` d'un cran dans sa pile actuelle (ou dans la pile globale unifiée en portrait).
    pub fn deplacer_vertical(&mut self, p: PanneauContenu, monter: bool, colonne_unique: bool) {
        self.normaliser();
        if colonne_unique {
            // Unifie dans l'ordre visuel actuel (principal puis droite) et réordonne dans `ordre_principal`
            let mut tous = self.ordre_principal.clone();
            tous.extend(self.ordre_droite.iter().copied());
            if let Some(pos) = tous.iter().position(|&x| x == p) {
                let cible = if monter {
                    pos.saturating_sub(1)
                } else {
                    (pos + 1).min(tous.len().saturating_sub(1))
                };
                tous.swap(pos, cible);
                self.ordre_principal = tous;
                self.ordre_droite.clear();
            }
            return;
        }
        let liste = if self.ordre_droite.contains(&p) {
            &mut self.ordre_droite
        } else {
            &mut self.ordre_principal
        };
        if let Some(pos) = liste.iter().position(|&x| x == p) {
            let cible = if monter {
                pos.saturating_sub(1)
            } else {
                (pos + 1).min(liste.len().saturating_sub(1))
            };
            liste.swap(pos, cible);
        }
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

fn grain_papier_defaut() -> f32 {
    0.82
}

/// Préférences visuelles mémorisées indépendamment pour chaque thème (`Binamp Classique`,
/// `Papier`, ou chaque fichier `.binamptheme` utilisateur).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreferencesTheme {
    pub mode: ModeTheme,
    pub accent_sombre: [u8; 3],
    pub accent_clair: [u8; 3],
    #[serde(default)]
    pub teinte_libre: Option<f32>,
    #[serde(default = "glow_defaut")]
    pub glow_accent: f32,
    #[serde(default)]
    pub style_disque: StyleDisque,
    #[serde(default = "vrai_defaut")]
    pub glow_disque: bool,
    #[serde(default = "grain_papier_defaut")]
    pub grain_papier: f32,
    #[serde(default)]
    pub style_cassette: StyleCassette,
    #[serde(default)]
    pub decoration: Option<TypeDecoration>,
    #[serde(default)]
    pub style_lecteur_vertical: StyleLecteurVertical,
    #[serde(default)]
    pub style_carte: StyleCartePerforee,
    #[serde(default)]
    pub deco_perso: Option<FichierDeco>,
    #[serde(default)]
    pub palette_kinetik: PaletteKinetik,
}

impl PreferencesTheme {
    pub fn pour_style(style: StyleTheme) -> Self {
        let def = style.accent_defaut();
        Self {
            mode: style.mode_defaut(),
            accent_sombre: def.sombre,
            accent_clair: def.clair,
            teinte_libre: None,
            glow_accent: match style {
                StyleTheme::Papier | StyleTheme::Kinetik | StyleTheme::Nothing => 0.0,
                StyleTheme::Hifi => 0.30,
                StyleTheme::GoldenHifi => 0.42,
                StyleTheme::Classique => glow_defaut(),
            },
            style_disque: StyleDisque::AlbumAuto,
            glow_disque: true,
            grain_papier: grain_papier_defaut(),
            style_cassette: StyleCassette::CremeVintage,
            decoration: None,
            style_lecteur_vertical: if style == StyleTheme::GoldenHifi {
                StyleLecteurVertical::ChampagneHifi
            } else if style == StyleTheme::Hifi {
                StyleLecteurVertical::AluminiumSatin
            } else {
                StyleLecteurVertical::default()
            },
            style_carte: StyleCartePerforee::default(),
            deco_perso: None,
            palette_kinetik: PaletteKinetik::default(),
        }
    }

    pub fn pour_fichier(fichier: &FichierTheme) -> Self {
        let (a_s, a_c) = fichier.accent_defaut_rvb();
        Self {
            mode: fichier.mode_defaut,
            accent_sombre: a_s,
            accent_clair: a_c,
            teinte_libre: None,
            glow_accent: fichier.lueur,
            style_disque: StyleDisque::AlbumAuto,
            glow_disque: true,
            grain_papier: fichier.grain_papier.unwrap_or_else(grain_papier_defaut),
            style_cassette: fichier.style_cassette.unwrap_or(StyleCassette::CremeVintage),
            decoration: None,
            style_lecteur_vertical: StyleLecteurVertical::AluminiumSatin,
            style_carte: StyleCartePerforee::default(),
            deco_perso: None,
            palette_kinetik: PaletteKinetik::default(),
        }
    }
}

/// Déclencheur individuel pouvant révéler les décorations de fenêtre masquées.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeclencheurDeco {
    #[default]
    Alt,
    AltGr,
    SurvolHaut,
}

impl DeclencheurDeco {
    pub const TOUS: [Self; 3] = [Self::Alt, Self::AltGr, Self::SurvolHaut];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Alt => "ALT",
            Self::AltGr => "ALTGR",
            Self::SurvolHaut => "SURVOL HAUT",
        }
    }
}

/// Comportement des décorations de fenêtre (fenêtre principale et sous-fenêtres détachées).
/// Par défaut les décorations sont toujours affichées ; si l'utilisateur choisit de les masquer,
/// au moins un déclencheur (Alt, AltGr et/ou survol du bord supérieur) reste obligatoirement actif.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReglagesDecorations {
    pub masquer_par_defaut: bool,
    pub reveil_alt: bool,
    pub reveil_altgr: bool,
    pub reveil_survol_haut: bool,
}

impl Default for ReglagesDecorations {
    fn default() -> Self {
        Self {
            masquer_par_defaut: false,
            reveil_alt: true,
            reveil_altgr: true,
            reveil_survol_haut: true,
        }
    }
}

impl ReglagesDecorations {
    pub fn est_actif(&self, d: DeclencheurDeco) -> bool {
        match d {
            DeclencheurDeco::Alt => self.reveil_alt,
            DeclencheurDeco::AltGr => self.reveil_altgr,
            DeclencheurDeco::SurvolHaut => self.reveil_survol_haut,
        }
    }

    pub fn nb_declencheurs_actifs(&self) -> usize {
        usize::from(self.reveil_alt)
            + usize::from(self.reveil_altgr)
            + usize::from(self.reveil_survol_haut)
    }

    /// Garantit qu'au moins un déclencheur est actif dès que le masquage est activé.
    pub fn garantir_declencheur(&mut self) {
        if self.masquer_par_defaut && self.nb_declencheurs_actifs() == 0 {
            self.reveil_alt = true;
            self.reveil_survol_haut = true;
        }
    }

    /// Active ou désactive un déclencheur. Retourne `false` si le désactiver laisserait
    /// les décorations masquées sans aucun moyen de les faire apparaître.
    pub fn basculer_declencheur(&mut self, d: DeclencheurDeco) -> bool {
        let deja = self.est_actif(d);
        if deja && self.masquer_par_defaut && self.nb_declencheurs_actifs() <= 1 {
            return false;
        }
        match d {
            DeclencheurDeco::Alt => self.reveil_alt = !deja,
            DeclencheurDeco::AltGr => self.reveil_altgr = !deja,
            DeclencheurDeco::SurvolHaut => self.reveil_survol_haut = !deja,
        }
        true
    }

    /// Résumé concis pour le pied de page lorsque les décorations sont masquées.
    pub fn resume_pied(&self) -> String {
        let mut parts = Vec::with_capacity(3);
        if self.reveil_alt {
            parts.push("ALT");
        }
        if self.reveil_altgr {
            parts.push("ALTGR");
        }
        if self.reveil_survol_haut {
            parts.push("SURVOL HAUT");
        }
        if parts.is_empty() {
            "ALT".to_string()
        } else {
            parts.join(" / ")
        }
    }
}

/// Emplacement et dimensions mémorisés d'une fenêtre détachée (coordonnées logiques relatives
/// à la fenêtre mère ; systématiquement validés contre les écrans connectés avant ouverture).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeometrieFilleMemorisee {
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
    pub largeur: f32,
    pub hauteur: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReglagesBinamp {
    #[serde(default)]
    pub style_theme: StyleTheme,
    /// Thème personnalisé chargé depuis un fichier `.binamptheme` (si `None`, utilise le thème intégré).
    #[serde(default)]
    pub theme_perso: Option<FichierTheme>,
    /// Chemin source du paquet `.binamptheme` actif (permet de recharger ses médias ZIP v3).
    #[serde(default)]
    pub theme_perso_chemin: Option<PathBuf>,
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
    /// Visualisation personnalisée chargée depuis un fichier `.binampvisu` (si `None`, utilise la palette intégrée).
    #[serde(default)]
    pub visu_perso: Option<FichierVisu>,
    /// Chemin source du paquet `.binampvisu` actif (permet de recharger ses médias ZIP v3).
    #[serde(default)]
    pub visu_perso_chemin: Option<PathBuf>,
    #[serde(default)]
    pub showcase: ConfigShowcase,
    /// Décoration de platine active (`None` = décoration naturelle du thème actif).
    #[serde(default)]
    pub decoration: Option<TypeDecoration>,
    /// Décoration personnalisée chargée depuis un fichier `.binampdeco`.
    #[serde(default)]
    pub deco_perso: Option<FichierDeco>,
    /// Chemin source du paquet `.binampdeco` actif (permet de recharger ses médias ZIP v3).
    #[serde(default)]
    pub deco_perso_chemin: Option<PathBuf>,
    /// Pack FX personnalisé chargé depuis un fichier `.binampfx`.
    #[serde(default)]
    pub fx_perso: Option<FichierFx>,
    /// Chemin source du paquet `.binampfx` actif (permet de recharger ses médias ZIP v3).
    #[serde(default)]
    pub fx_perso_chemin: Option<PathBuf>,
    #[serde(default)]
    pub style_disque: StyleDisque,
    #[serde(default = "vrai_defaut")]
    pub glow_disque: bool,
    /// Intensité du grain et des fibres de la texture papier (0.0..=1.0, propre au thème Papier).
    #[serde(default = "grain_papier_defaut")]
    pub grain_papier: f32,
    /// Finition matérielle de la cassette audio.
    #[serde(default)]
    pub style_cassette: StyleCassette,
    /// Finition matérielle du lecteur CD vertical métallique.
    #[serde(default)]
    pub style_lecteur_vertical: StyleLecteurVertical,
    /// Finition matérielle de la carte musicale perforée en accordéon Z.
    #[serde(default)]
    pub style_carte: StyleCartePerforee,
    /// Sous-palette polychrome du thème Kinétik (`PopGalerie`, `NeonShibuya`, `CubisteGouache`).
    #[serde(default)]
    pub palette_kinetik: PaletteKinetik,
    /// Réglages d'apparence conservés séparément pour chaque thème.
    #[serde(default)]
    pub prefs_par_theme: HashMap<String, PreferencesTheme>,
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
    /// Comportement des décorations de fenêtre (affichées par défaut ; masquage optionnel avec déclencheurs).
    #[serde(default)]
    pub decorations: ReglagesDecorations,
    /// Fenêtres détachées explicitement épinglées au premier plan par l'utilisateur (aucune par défaut).
    #[serde(default)]
    pub fenetres_epinglees: Vec<PanneauId>,
    /// Préférences de codecs et moteurs de décodage (Système › Codecs).
    #[serde(default)]
    pub codecs: ConfigCodecs,
    /// Emplacements et tailles mémorisés de chaque fenêtre détachée (clé = `id_fille`).
    #[serde(default)]
    pub geometrie_filles: HashMap<String, GeometrieFilleMemorisee>,
    /// Dernier dossier utilisé pour ouvrir ou importer un fichier / dossier.
    #[serde(default)]
    pub dernier_dossier_ouvert: Option<PathBuf>,
    /// Dépôt GitHub scanné pour le catalogue en ligne de modules (défaut : `8run0d/Binamp`).
    #[serde(default = "depot_modules_defaut")]
    pub depot_modules_github: String,
}

fn depot_modules_defaut() -> String {
    crate::catalogue_en_ligne::DEPOT_MODULES_OFFICIEL.to_string()
}

impl Default for ReglagesBinamp {
    fn default() -> Self {
        Self {
            style_theme: StyleTheme::Classique,
            theme_perso: None,
            theme_perso_chemin: None,
            mode_theme: ModeTheme::Sombre,
            budget: BudgetGraphique::Equilibre,
            accent_sombre: ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT].sombre,
            accent_clair: ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT].clair,
            teinte_libre: None,
            glow_accent: glow_defaut(),
            mode_visu: ModeVisualiseur::Constellation,
            palette_visu: PaletteVisu::Accent,
            visu_perso: None,
            visu_perso_chemin: None,
            showcase: ConfigShowcase::default(),
            decoration: None,
            deco_perso: None,
            deco_perso_chemin: None,
            fx_perso: None,
            fx_perso_chemin: None,
            style_disque: StyleDisque::AlbumAuto,
            glow_disque: true,
            grain_papier: grain_papier_defaut(),
            style_cassette: StyleCassette::CremeVintage,
            style_lecteur_vertical: StyleLecteurVertical::AluminiumSatin,
            style_carte: StyleCartePerforee::default(),
            palette_kinetik: PaletteKinetik::default(),
            prefs_par_theme: HashMap::new(),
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
            decorations: ReglagesDecorations::default(),
            fenetres_epinglees: Vec::new(),
            codecs: ConfigCodecs::default(),
            geometrie_filles: HashMap::new(),
            dernier_dossier_ouvert: None,
            depot_modules_github: depot_modules_defaut(),
        }
    }
}

impl ReglagesBinamp {
    /// Largeur logique par défaut en mode 1 colonne (corps seul ou pile verticale).
    pub const LARGEUR_1COL_DEFAUT: f32 = 860.0;
    /// Largeur logique par défaut en mode 2 colonnes (panneaux sous le corps + colonne droite).
    pub const LARGEUR_2COL_DEFAUT: f32 = 1320.0;

    /// Calcule la taille logique idéale `(largeur, hauteur)` de la fenêtre principale
    /// en fonction des vues actuellement ancrées, du thème actif, du mode léger et des modales
    /// internes ouvertes — sans jamais laisser de zone vide sous le corps.
    pub fn taille_fenetre_ideale(
        &self,
        largeur_1col: f32,
        largeur_2col: f32,
        modale_parametres: bool,
        modale_tags: bool,
    ) -> [f32; 2] {
        if self.mode_leger {
            return [760.0, 66.0];
        }

        let marge = 12.0_f32;
        let h_pied = 22.0_f32;
        let h_barre = if self.decorations.masquer_par_defaut {
            0.0
        } else {
            34.0
        };
        let h_transport = if self.style_theme == StyleTheme::Kinetik {
            218.0_f32
        } else {
            186.0_f32
        };
        let h_corps_seul = h_barre + marge + h_transport + marge + h_pied;

        let (p_gauche, p_droite) = self.panneaux.ancres_par_zone();
        let nb_racks = if self.racks_fx.zoom.is_some() {
            1
        } else {
            self.racks_fx.visibles_dans_panneau().len()
        };
        let hauteur_panneau = |pc: PanneauContenu| -> f32 {
            match pc {
                PanneauContenu::Visu => 260.0,
                PanneauContenu::Fx => match nb_racks {
                    0 => 176.0,
                    1 => 236.0,
                    2 => 360.0,
                    _ => 440.0,
                },
                PanneauContenu::Playlist => 310.0,
            }
        };

        // Mode portrait dédié (ex. thème Nothing OS) :
        // - corps seul : gabarit téléphone / baladeur portrait compact (410 × 650) sans zone vide ;
        // - avec vues ancrées : corps portrait en colonne gauche fixe + vues empilées à droite.
        if self.style_theme.est_portrait() {
            let h_portrait = h_barre + marge + 570.0 + marge + h_pied;
            let (mut w, mut h) = if p_gauche.is_empty() && p_droite.is_empty() {
                (410.0_f32, h_portrait)
            } else {
                let mut pile = p_gauche;
                pile.extend(p_droite);
                let h_pile: f32 = pile.iter().copied().map(hauteur_panneau).sum::<f32>()
                    + marge * pile.len().saturating_sub(1) as f32;
                let h_tot = (h_barre + marge + h_pile + marge + h_pied)
                    .max(h_portrait)
                    .clamp(h_portrait, 780.0);
                let w_tot = if pile.len() >= 2 { 920.0 } else { 880.0 };
                (w_tot, h_tot)
            };
            if modale_parametres {
                w = w.max(660.0);
                h = h.max(620.0);
            }
            if modale_tags {
                w = w.max(600.0);
                h = h.max(520.0);
            }
            return [w.round(), h.round()];
        }

        let (mut w, mut h) = if p_gauche.is_empty() && p_droite.is_empty() {
            // Corps seul : aucune zone vide sous le bloc de transport
            (largeur_1col.clamp(680.0, 1280.0), h_corps_seul)
        } else if !p_gauche.is_empty() && !p_droite.is_empty() {
            // Deux colonnes (paysage)
            let w2 = largeur_2col.clamp(1080.0, 1600.0);
            let h_bas_g: f32 = p_gauche.iter().copied().map(hauteur_panneau).sum::<f32>()
                + marge * p_gauche.len().saturating_sub(1) as f32;
            let h_col_g = h_corps_seul + marge + 2.0 + h_bas_g;
            let h_bas_d: f32 = p_droite.iter().copied().map(hauteur_panneau).sum::<f32>()
                + marge * p_droite.len().saturating_sub(1) as f32;
            let h_col_d = (h_barre + marge + h_bas_d + marge + h_pied).max(540.0);
            (w2, h_col_g.max(h_col_d).clamp(h_corps_seul, 860.0))
        } else {
            // Une seule colonne (tous les panneaux actifs empilés sous le corps)
            let mut pile = p_gauche;
            pile.extend(p_droite);
            let w1 = largeur_1col.clamp(720.0, 1280.0);
            let h_bas: f32 = pile.iter().copied().map(hauteur_panneau).sum::<f32>()
                + marge * pile.len().saturating_sub(1) as f32;
            (w1, (h_corps_seul + marge + 2.0 + h_bas).clamp(h_corps_seul, 840.0))
        };

        if modale_parametres {
            w = w.max(600.0);
            h = h.max(600.0);
        }
        if modale_tags {
            w = w.max(600.0);
            h = h.max(520.0);
        }
        [w.round(), h.round()]
    }

    /// Mémorise le dernier dossier utilisé depuis un chemin de fichier ou de dossier.
    /// Retourne `true` si la valeur a changé.
    pub fn memoriser_dossier_depuis(&mut self, chemin: &Path) -> bool {
        let dossier = if chemin.is_dir() {
            Some(chemin.to_path_buf())
        } else {
            chemin
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(PathBuf::from)
        };
        let Some(d) = dossier else {
            return false;
        };
        if self.dernier_dossier_ouvert.as_deref() == Some(d.as_path()) {
            return false;
        }
        self.dernier_dossier_ouvert = Some(d);
        true
    }

    /// Retourne le dernier dossier mémorisé s'il existe encore (ou son parent existant le plus proche).
    pub fn dernier_dossier_existant(&self) -> Option<PathBuf> {
        let mut cur = self.dernier_dossier_ouvert.as_deref();
        while let Some(p) = cur {
            if p.is_dir() {
                return Some(p.to_path_buf());
            }
            cur = p.parent();
        }
        None
    }

    pub fn est_fenetre_epinglee(&self, id: PanneauId) -> bool {
        self.fenetres_epinglees.contains(&id)
    }

    /// Mémorise la position d'une fenêtre détachée (en px logiques relatifs à la fenêtre mère).
    /// Retourne `true` si la position a évolué d'au moins 1 px.
    pub fn memoriser_position_fille(
        &mut self,
        id: &str,
        x: f32,
        y: f32,
        taille_defaut: [f32; 2],
    ) -> bool {
        if !x.is_finite() || !y.is_finite() || x.abs() > 16_000.0 || y.abs() > 16_000.0 {
            return false;
        }
        let entree = self
            .geometrie_filles
            .entry(id.to_string())
            .or_insert(GeometrieFilleMemorisee {
                x: None,
                y: None,
                largeur: taille_defaut[0],
                hauteur: taille_defaut[1],
            });
        let change = entree.x.is_none_or(|ox| (ox - x).abs() >= 1.0)
            || entree.y.is_none_or(|oy| (oy - y).abs() >= 1.0);
        if change {
            entree.x = Some(x.round());
            entree.y = Some(y.round());
        }
        change
    }

    /// Mémorise la taille d'une fenêtre détachée (bornée à des dimensions raisonnables).
    pub fn memoriser_taille_fille(&mut self, id: &str, largeur: f32, hauteur: f32) -> bool {
        if !largeur.is_finite() || !hauteur.is_finite() || largeur < 180.0 || hauteur < 120.0 {
            return false;
        }
        let l = largeur.clamp(220.0, 3840.0).round();
        let h = hauteur.clamp(140.0, 2160.0).round();
        let entree = self
            .geometrie_filles
            .entry(id.to_string())
            .or_insert(GeometrieFilleMemorisee {
                x: None,
                y: None,
                largeur: l,
                hauteur: h,
            });
        let change = (entree.largeur - l).abs() >= 1.0 || (entree.hauteur - h).abs() >= 1.0;
        if change {
            entree.largeur = l;
            entree.hauteur = h;
        }
        change
    }

    pub fn position_fille_memorisee(&self, id: &str) -> Option<[f32; 2]> {
        let g = self.geometrie_filles.get(id)?;
        let (x, y) = (g.x?, g.y?);
        if x.is_finite() && y.is_finite() && x.abs() <= 16_000.0 && y.abs() <= 16_000.0 {
            Some([x, y])
        } else {
            None
        }
    }

    pub fn taille_fille_memorisee(&self, id: &str, defaut: [f32; 2]) -> [f32; 2] {
        match self.geometrie_filles.get(id) {
            Some(g) if g.largeur.is_finite() && g.hauteur.is_finite() => [
                g.largeur.clamp(220.0, 3840.0),
                g.hauteur.clamp(140.0, 2160.0),
            ],
            _ => defaut,
        }
    }

    pub fn basculer_epingle_fenetre(&mut self, id: PanneauId) -> bool {
        if let Some(pos) = self.fenetres_epinglees.iter().position(|&p| p == id) {
            self.fenetres_epinglees.remove(pos);
            false
        } else {
            self.fenetres_epinglees.push(id);
            true
        }
    }
    pub fn theme(&self) -> ThemeBinamp {
        if let Some(ref perso) = self.theme_perso {
            return perso
                .construire_theme(
                    self.mode_theme,
                    self.budget,
                    self.accent_sombre,
                    self.accent_clair,
                    self.glow_accent,
                )
                .avec_palette_kinetik(self.palette_kinetik);
        }
        ThemeBinamp::construire_avec_style(
            self.style_theme,
            self.mode_theme,
            self.budget,
            self.accent_sombre,
            self.accent_clair,
        )
        .avec_palette_kinetik(self.palette_kinetik)
        .avec_glow(self.glow_accent)
    }

    /// Clef stable identifiant le thème actif pour la table `prefs_par_theme`.
    pub fn clef_theme_courant(&self) -> String {
        if let Some(ref perso) = self.theme_perso {
            format!("perso:{}", perso.nom)
        } else {
            match self.style_theme {
                StyleTheme::Classique => "classique".into(),
                StyleTheme::Papier => "papier".into(),
                StyleTheme::Hifi => "hifi".into(),
                StyleTheme::GoldenHifi => "golden-hifi".into(),
                StyleTheme::Kinetik => "kinetik".into(),
                StyleTheme::Nothing => "nothing".into(),
            }
        }
    }

    /// Décoration effectivement affichée (choix explicite, `.binampdeco` actif, ou défaut du thème).
    pub fn decoration_effective(&self) -> TypeDecoration {
        if let Some(ref dp) = self.deco_perso {
            return dp.socle;
        }
        self.decoration
            .unwrap_or_else(|| TypeDecoration::defaut_pour_theme(self.style_theme))
    }

    pub fn palette_deco_active(&self) -> Option<&PaletteDecoPerso> {
        self.deco_perso.as_ref().and_then(|d| d.couleurs.as_ref())
    }

    pub fn couleurs_visu_actives(&self) -> Option<&CouleursVisuPerso> {
        self.visu_perso
            .as_ref()
            .and_then(|v| v.couleurs_perso.as_ref())
    }

    /// Choisit explicitement une décoration de base (Disque, Cassette ou Lecteur vertical),
    /// indépendamment du thème actif.
    pub fn choisir_decoration(&mut self, deco: TypeDecoration) {
        self.deco_perso = None;
        self.decoration = Some(deco);
        self.memoriser_prefs_theme_courant();
    }

    /// Applique une décoration chargée depuis un fichier `.binampdeco`.
    pub fn appliquer_fichier_deco(&mut self, deco: FichierDeco) {
        self.decoration = Some(deco.socle);
        if let Some(sd) = deco.style_disque {
            self.style_disque = sd;
        }
        if let Some(g) = deco.glow_disque {
            self.glow_disque = g;
        }
        if let Some(sc) = deco.style_cassette {
            self.style_cassette = sc;
        }
        if let Some(sl) = deco.style_lecteur {
            self.style_lecteur_vertical = sl;
        }
        if let Some(scp) = deco.style_carte {
            self.style_carte = scp;
        }
        self.deco_perso = Some(deco);
        self.memoriser_prefs_theme_courant();
    }

    /// Applique une décoration avec son chemin source (conserve l'accès aux médias ZIP v3).
    pub fn appliquer_fichier_deco_depuis(&mut self, chemin: Option<PathBuf>, deco: FichierDeco) {
        self.deco_perso_chemin = chemin;
        self.appliquer_fichier_deco(deco);
    }

    /// Construit le `.binampdeco` représentatif de la décoration actuelle (prêt à exporter/partager).
    pub fn fichier_deco_courant(&self) -> FichierDeco {
        if let Some(ref d) = self.deco_perso {
            return d.clone();
        }
        let socle = self.decoration_effective();
        FichierDeco::depuis_etat(
            socle.nom(),
            socle,
            self.style_disque,
            self.glow_disque,
            self.style_cassette,
            self.style_lecteur_vertical,
            None,
        )
    }

    /// Applique une visualisation chargée depuis un fichier `.binampvisu`.
    pub fn appliquer_fichier_visu(&mut self, visu: FichierVisu) {
        self.mode_visu = visu.moteur;
        self.palette_visu = visu.palette;
        if let Some(hud) = visu.afficher_hud {
            self.showcase.afficher_hud = hud;
        }
        self.visu_perso = Some(visu);
    }

    /// Applique une visualisation avec son chemin source (conserve l'accès aux médias ZIP v3).
    pub fn appliquer_fichier_visu_depuis(&mut self, chemin: Option<PathBuf>, visu: FichierVisu) {
        self.visu_perso_chemin = chemin;
        self.appliquer_fichier_visu(visu);
    }

    /// Applique un pack FX (`.binampfx`) : préréglages DSP éventuels + habillage médias v3.
    pub fn appliquer_fichier_fx_depuis(&mut self, chemin: Option<PathBuf>, fx: FichierFx) {
        if let Some(ref eq) = fx.eq {
            self.eq = eq.clone();
            self.nom_preset_eq = Some(fx.nom.clone());
        }
        if let Some(ref eff) = fx.effets {
            self.effets = eff.clone();
        }
        self.fx_perso_chemin = chemin;
        self.fx_perso = Some(fx);
    }

    /// Construit le `.binampvisu` représentatif de la visualisation actuelle (prêt à exporter/partager).
    pub fn fichier_visu_courant(&self) -> FichierVisu {
        let theme = self.theme();
        let nom = self
            .visu_perso
            .as_ref()
            .map(|v| v.nom.clone())
            .unwrap_or_else(|| {
                format!(
                    "{} · {}",
                    self.mode_visu.etiquette(),
                    self.palette_visu.etiquette()
                )
            });
        FichierVisu::depuis_etat(
            nom,
            self.mode_visu,
            self.palette_visu,
            &theme,
            self.couleurs_visu_actives(),
            self.showcase.afficher_hud,
        )
    }

    /// Sauvegarde les réglages d'apparence actuels dans la fiche propre au thème actif.
    pub fn memoriser_prefs_theme_courant(&mut self) {
        let clef = self.clef_theme_courant();
        let prefs = PreferencesTheme {
            mode: self.mode_theme,
            accent_sombre: self.accent_sombre,
            accent_clair: self.accent_clair,
            teinte_libre: self.teinte_libre,
            glow_accent: self.glow_accent,
            style_disque: self.style_disque,
            glow_disque: self.glow_disque,
            grain_papier: self.grain_papier,
            style_cassette: self.style_cassette,
            decoration: self.decoration,
            style_lecteur_vertical: self.style_lecteur_vertical,
            style_carte: self.style_carte,
            deco_perso: self.deco_perso.clone(),
            palette_kinetik: self.palette_kinetik,
        };
        self.prefs_par_theme.insert(clef, prefs);
    }

    fn charger_prefs_theme(&mut self, clef: &str, defaut: PreferencesTheme) {
        let p = self.prefs_par_theme.get(clef).cloned().unwrap_or(defaut);
        self.mode_theme = p.mode;
        self.accent_sombre = p.accent_sombre;
        self.accent_clair = p.accent_clair;
        self.teinte_libre = p.teinte_libre;
        self.glow_accent = p.glow_accent;
        self.style_disque = p.style_disque;
        self.glow_disque = p.glow_disque;
        self.grain_papier = p.grain_papier.clamp(0.0, 1.0);
        self.style_cassette = p.style_cassette;
        self.decoration = p.decoration;
        self.style_lecteur_vertical = p.style_lecteur_vertical;
        self.style_carte = p.style_carte;
        self.deco_perso = p.deco_perso;
        self.palette_kinetik = p.palette_kinetik;
    }

    /// Change de famille de thème intégré (`Binamp Classique` ↔ `Papier`) tout en préservant
    /// indépendamment les réglages d'apparence de chaque thème.
    pub fn appliquer_style_theme(&mut self, style: StyleTheme) {
        if self.theme_perso.is_none() && self.style_theme == style {
            return;
        }
        self.memoriser_prefs_theme_courant();
        self.theme_perso = None;
        self.theme_perso_chemin = None;
        self.style_theme = style;
        let clef = self.clef_theme_courant();
        self.charger_prefs_theme(&clef, PreferencesTheme::pour_style(style));
    }

    /// Applique un thème chargé depuis un fichier `.binamptheme` en préservant les réglages propres
    /// à l'ancien thème et en restaurant ceux de ce fichier s'il a déjà été personnalisé.
    pub fn appliquer_fichier_theme(&mut self, fichier: FichierTheme) {
        self.memoriser_prefs_theme_courant();
        let defaut = PreferencesTheme::pour_fichier(&fichier);
        self.style_theme = fichier.style;
        self.theme_perso = Some(fichier);
        let clef = self.clef_theme_courant();
        self.charger_prefs_theme(&clef, defaut);
    }

    /// Applique un thème avec son chemin source (conserve l'accès aux médias ZIP v3).
    pub fn appliquer_fichier_theme_depuis(&mut self, chemin: Option<PathBuf>, fichier: FichierTheme) {
        self.theme_perso_chemin = chemin;
        self.appliquer_fichier_theme(fichier);
    }

    /// Construit le `.binamptheme` représentatif du thème actuel (prêt à exporter/partager).
    pub fn fichier_theme_courant(&self) -> FichierTheme {
        let mut f = self
            .theme_perso
            .clone()
            .unwrap_or_else(|| FichierTheme::depuis_style(self.style_theme));
        f.mode_defaut = self.mode_theme;
        f.lueur = self.glow_accent;
        if self.style_theme == StyleTheme::Papier {
            f.grain_papier = Some(self.grain_papier);
            f.style_cassette = Some(self.style_cassette);
        }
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
        self.memoriser_prefs_theme_courant();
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

/// Retourne les dossiers où chercher les packs d'une catégorie (`themes`, `decos`, `visus`, `fx`),
/// par ordre de priorité décroissante :
/// 1. dossier personnel de l'utilisateur (`~/.config/binamp/<cat>` ou `%APPDATA%\binamp\<cat>`),
/// 2. dossier des packs installés à côté du binaire (`<exe>/packs/<cat>`),
/// 3. dossier du dépôt en mode développement (si le binaire tourne depuis `target/`).
pub fn dossiers_packs_categorie(sous_dossier: &str) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(cfg) = dirs::config_dir() {
        dirs.push(cfg.join("binamp").join(sous_dossier));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let inst = parent.join("packs").join(sous_dossier);
            if inst.is_dir() && !dirs.contains(&inst) {
                dirs.push(inst);
            }
            // En développement (`target/debug` ou `target/release`), remonter jusqu'à la racine du dépôt
            if let Some(racine) = parent.parent().and_then(Path::parent) {
                let dev = racine.join(sous_dossier);
                if dev.is_dir() && !dirs.contains(&dev) {
                    dirs.push(dev);
                }
            }
        }
    }
    dirs
}

/// Charge les ressources binaires embarquées (images, polices) d'un paquet ZIP v3 sur disque.
pub fn charger_ressources_paquet(chemin: &Path, noms_manifeste: &[&str]) -> RessourcesPaquet {
    let Ok(octets) = fs::read(chemin) else {
        return RessourcesPaquet::vide();
    };
    if !est_archive_zip(&octets) {
        return RessourcesPaquet::vide();
    }
    deballer_paquet(&octets, noms_manifeste)
        .map(|(_, res)| res)
        .unwrap_or_default()
}

fn slug_nom_pack(nom: &str, defaut: &str, ext: &str) -> String {
    let slug: String = nom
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
    if slug.is_empty() {
        format!("{defaut}.{ext}")
    } else {
        format!("{slug}.{ext}")
    }
}

/// Dossier des thèmes utilisateur échangeables (`~/.config/binamp/themes/`).
pub fn dossier_themes() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("binamp").join("themes"))
}

/// Origine d'un thème dans le catalogue unifié de Binamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceTheme {
    Integre(StyleTheme),
    PackInstalle,
    Utilisateur,
}

/// Entrée unique du catalogue des thèmes (intégrés, packs installés et imports utilisateur, sans doublon).
#[derive(Clone, Debug)]
pub struct EntreeThemeInstalle {
    pub source: SourceTheme,
    pub format_zip: bool,
    pub chemin: Option<PathBuf>,
    pub fichier: FichierTheme,
}

impl EntreeThemeInstalle {
    /// Indique si cette entrée correspond au thème actuellement actif dans `reglages`.
    pub fn est_actif(&self, reglages: &ReglagesBinamp) -> bool {
        match self.source {
            SourceTheme::Integre(st) => {
                reglages.theme_perso.is_none() && reglages.style_theme == st
            }
            SourceTheme::PackInstalle | SourceTheme::Utilisateur => reglages
                .theme_perso
                .as_ref()
                .is_some_and(|p| p.nom.eq_ignore_ascii_case(&self.fichier.nom)),
        }
    }

    pub fn badge(&self) -> &'static str {
        match (self.source, self.format_zip) {
            (SourceTheme::Integre(_), _) => "INTÉGRÉ",
            (SourceTheme::PackInstalle, true) => "PACK · ZIP v3",
            (SourceTheme::PackInstalle, false) => "PACK",
            (SourceTheme::Utilisateur, true) => "IMPORTÉ · ZIP v3",
            (SourceTheme::Utilisateur, false) => "IMPORTÉ",
        }
    }

    pub fn peut_retirer(&self) -> bool {
        self.source == SourceTheme::Utilisateur && self.chemin.is_some()
    }
}

/// Retourne le catalogue unifié de tous les thèmes disponibles (intégrés + packs installés +
/// thèmes importés par l'utilisateur), triés proprement et garantis sans doublon.
pub fn lister_catalogue_themes() -> Vec<EntreeThemeInstalle> {
    let mut par_nom: Vec<(String, EntreeThemeInstalle)> = Vec::new();
    let dir_utilisateur = dossier_themes();

    // 1. Les 3 thèmes intégrés en tête dans leur ordre naturel
    for st in StyleTheme::TOUS {
        let f = FichierTheme::depuis_style(st);
        let clef = f.nom.to_lowercase();
        par_nom.push((
            clef,
            EntreeThemeInstalle {
                source: SourceTheme::Integre(st),
                format_zip: false,
                chemin: None,
                fichier: f,
            },
        ));
    }

    // 2. Scanner les dossiers (utilisateur d'abord, puis packs installés / dépôt dev)
    let mut extras_utilisateur = Vec::new();
    let mut extras_packs = Vec::new();
    let mut vus_extras = std::collections::HashSet::new();

    for dir in dossiers_packs_categorie("themes") {
        let est_user = dir_utilisateur.as_ref().is_some_and(|u| u == &dir);
        let Ok(entrees) = fs::read_dir(&dir) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            if !p
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_THEME))
            {
                continue;
            }
            let Ok(octets) = fs::read(&p) else {
                continue;
            };
            let format_zip = est_archive_zip(&octets);
            let Ok((f, _)) = FichierTheme::depuis_octets(&octets) else {
                continue;
            };
            let clef = f.nom.to_lowercase();

            // Si un thème correspond déjà à un socle intégré : ne jamais dupliquer !
            if let Some((_, existant)) = par_nom.iter_mut().find(|(k, _)| k == &clef) {
                if est_user && existant.source != SourceTheme::Utilisateur {
                    // Une surcharge explicite dans le dossier utilisateur remplace l'entrée intégrée
                    *existant = EntreeThemeInstalle {
                        source: SourceTheme::Utilisateur,
                        format_zip,
                        chemin: Some(p),
                        fichier: f,
                    };
                }
                continue;
            }

            if !vus_extras.insert(clef) {
                continue;
            }
            let entree = EntreeThemeInstalle {
                source: if est_user {
                    SourceTheme::Utilisateur
                } else {
                    SourceTheme::PackInstalle
                },
                format_zip,
                chemin: Some(p),
                fichier: f,
            };
            if est_user {
                extras_utilisateur.push(entree);
            } else {
                extras_packs.push(entree);
            }
        }
    }

    extras_packs.sort_by(|a, b| a.fichier.nom.to_lowercase().cmp(&b.fichier.nom.to_lowercase()));
    extras_utilisateur
        .sort_by(|a, b| a.fichier.nom.to_lowercase().cmp(&b.fichier.nom.to_lowercase()));

    let mut out: Vec<EntreeThemeInstalle> = par_nom.into_iter().map(|(_, e)| e).collect();
    out.extend(extras_packs);
    out.extend(extras_utilisateur);
    out
}

/// Retire un thème importé par l'utilisateur (strictement borné au dossier `dossier_themes()`).
pub fn retirer_theme_utilisateur(chemin: &Path) -> Result<(), String> {
    let dir = dossier_themes().ok_or_else(|| "Dossier thèmes utilisateur introuvable.".to_string())?;
    let canon_dir = fs::canonicalize(&dir).unwrap_or(dir);
    let canon_cible = fs::canonicalize(chemin)
        .map_err(|e| format!("Fichier thème introuvable : {e}"))?;
    if !canon_cible.starts_with(&canon_dir) {
        return Err("Seuls les thèmes importés par l'utilisateur peuvent être retirés.".into());
    }
    fs::remove_file(&canon_cible).map_err(|e| format!("Suppression impossible : {e}"))
}

/// Liste tous les fichiers `.binamptheme` valides (JSON v1/v2 ou paquet ZIP v3) dans le dossier
/// utilisateur et dans les packs installés.
#[allow(dead_code)]
pub fn lister_themes_utilisateur() -> Vec<(PathBuf, FichierTheme)> {
    let mut out: Vec<(PathBuf, FichierTheme)> = Vec::new();
    let mut vus = std::collections::HashSet::new();
    for dir in dossiers_packs_categorie("themes") {
        let Ok(entrees) = fs::read_dir(dir) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            if p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_THEME))
            {
                if let Ok(octets) = fs::read(&p) {
                    if let Ok((f, _)) = FichierTheme::depuis_octets(&octets) {
                        let clef = f.nom.to_lowercase();
                        if vus.insert(clef) {
                            out.push((p, f));
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.1.nom.to_lowercase().cmp(&b.1.nom.to_lowercase()));
    out
}

/// Valide et installe un paquet `.binamptheme` (JSON ou ZIP v3) depuis ses octets dans le dossier thèmes utilisateur.
pub fn importer_octets_theme(octets: &[u8]) -> Result<(PathBuf, FichierTheme), String> {
    let (theme, _) = FichierTheme::depuis_octets(octets)?;
    let dir = dossier_themes().ok_or_else(|| "Dossier de configuration introuvable.".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Création dossier thèmes impossible : {e}"))?;
    let dest = dir.join(slug_nom_pack(&theme.nom, "theme", EXTENSION_THEME));
    if est_archive_zip(octets) {
        fs::write(&dest, octets).map_err(|e| format!("Écriture paquet thème impossible : {e}"))?;
    } else {
        let json = theme.vers_json()?;
        fs::write(&dest, json).map_err(|e| format!("Écriture thème impossible : {e}"))?;
    }
    Ok((dest, theme))
}

/// Importe et valide un fichier `.binamptheme` (JSON ou paquet ZIP v3), le copie dans le dossier thèmes utilisateur.
pub fn importer_fichier_theme(source: &Path) -> Result<(PathBuf, FichierTheme), String> {
    let octets = fs::read(source)
        .map_err(|e| format!("Lecture impossible de {} : {e}", source.display()))?;
    importer_octets_theme(&octets)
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

/// Dossier des décorations utilisateur échangeables (`~/.config/binamp/decos/`).
pub fn dossier_decos() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("binamp").join("decos"))
}

/// Origine d'une décoration listée dans le catalogue unifié.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceDeco {
    Integre(TypeDecoration),
    PackInstalle,
    Utilisateur,
}

/// Entrée normalisée du catalogue des décorations (intégrées + packs installés + importées).
#[derive(Clone, Debug)]
pub struct EntreeDecoInstalle {
    pub source: SourceDeco,
    pub format_zip: bool,
    pub chemin: Option<PathBuf>,
    pub fichier: FichierDeco,
}

impl EntreeDecoInstalle {
    pub fn est_actif(&self, r: &ReglagesBinamp) -> bool {
        match self.source {
            SourceDeco::Integre(td) => {
                r.deco_perso.is_none() && r.decoration_effective() == td
            }
            SourceDeco::PackInstalle | SourceDeco::Utilisateur => r
                .deco_perso
                .as_ref()
                .is_some_and(|dp| dp.nom.eq_ignore_ascii_case(&self.fichier.nom)),
        }
    }

    pub fn badge(&self) -> &'static str {
        match (self.source, self.format_zip) {
            (SourceDeco::Integre(_), _) => "INTÉGRÉE",
            (SourceDeco::PackInstalle, true) => "PACK · ZIP v3",
            (SourceDeco::PackInstalle, false) => "PACK",
            (SourceDeco::Utilisateur, true) => "IMPORTÉE · ZIP v3",
            (SourceDeco::Utilisateur, false) => "IMPORTÉE",
        }
    }

    pub fn peut_retirer(&self) -> bool {
        self.source == SourceDeco::Utilisateur && self.chemin.is_some()
    }
}

/// Retourne le catalogue unifié de toutes les décorations disponibles (les 6 décorations intégrées
/// + les packs `.binampdeco` installés + les décorations importées par l'utilisateur), sans doublon.
pub fn lister_catalogue_decos() -> Vec<EntreeDecoInstalle> {
    let mut out: Vec<EntreeDecoInstalle> = Vec::new();
    let mut vus = std::collections::HashSet::new();
    let dir_utilisateur = dossier_decos();

    // 1. Les 6 décorations intégrées en tête dans leur ordre naturel
    for td in TypeDecoration::TOUS {
        let f = FichierDeco::depuis_etat(
            td.nom(),
            td,
            StyleDisque::AlbumAuto,
            true,
            StyleCassette::CremeVintage,
            StyleLecteurVertical::AluminiumSatin,
            None,
        );
        vus.insert(f.nom.to_lowercase());
        out.push(EntreeDecoInstalle {
            source: SourceDeco::Integre(td),
            format_zip: false,
            chemin: None,
            fichier: f,
        });
    }

    // 2. Packs installés et fichiers importés par l'utilisateur
    let mut extras_packs = Vec::new();
    let mut extras_user = Vec::new();
    for dir in dossiers_packs_categorie("decos") {
        let est_user = dir_utilisateur.as_ref().is_some_and(|u| u == &dir);
        let Ok(entrees) = fs::read_dir(&dir) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            if !p
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_DECO))
            {
                continue;
            }
            let Ok(octets) = fs::read(&p) else {
                continue;
            };
            let format_zip = est_archive_zip(&octets);
            let Ok((f, _)) = FichierDeco::depuis_octets(&octets) else {
                continue;
            };
            let clef = f.nom.to_lowercase();
            if !vus.insert(clef) {
                continue;
            }
            let entree = EntreeDecoInstalle {
                source: if est_user {
                    SourceDeco::Utilisateur
                } else {
                    SourceDeco::PackInstalle
                },
                format_zip,
                chemin: Some(p),
                fichier: f,
            };
            if est_user {
                extras_user.push(entree);
            } else {
                extras_packs.push(entree);
            }
        }
    }

    extras_packs.sort_by(|a, b| a.fichier.nom.to_lowercase().cmp(&b.fichier.nom.to_lowercase()));
    extras_user.sort_by(|a, b| a.fichier.nom.to_lowercase().cmp(&b.fichier.nom.to_lowercase()));
    out.extend(extras_packs);
    out.extend(extras_user);
    out
}

/// Retire une décoration importée par l'utilisateur (strictement bornée au dossier `dossier_decos()`).
pub fn retirer_deco_utilisateur(chemin: &Path) -> Result<(), String> {
    let dir = dossier_decos().ok_or_else(|| "Dossier décorations utilisateur introuvable.".to_string())?;
    let canon_dir = fs::canonicalize(&dir).unwrap_or(dir);
    let canon_cible = fs::canonicalize(chemin)
        .map_err(|e| format!("Fichier décoration introuvable : {e}"))?;
    if !canon_cible.starts_with(&canon_dir) {
        return Err("Seules les décorations importées par l'utilisateur peuvent être retirées.".into());
    }
    fs::remove_file(&canon_cible).map_err(|e| format!("Suppression impossible : {e}"))
}

/// Liste tous les fichiers `.binampdeco` valides (JSON ou paquet ZIP v3) dans le dossier utilisateur et les packs installés.
pub fn lister_decos_utilisateur() -> Vec<(PathBuf, FichierDeco)> {
    let mut out: Vec<(PathBuf, FichierDeco)> = Vec::new();
    let mut vus = std::collections::HashSet::new();
    for dir in dossiers_packs_categorie("decos") {
        let Ok(entrees) = fs::read_dir(dir) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            if p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_DECO))
            {
                if let Ok(octets) = fs::read(&p) {
                    if let Ok((f, _)) = FichierDeco::depuis_octets(&octets) {
                        let clef = f.nom.to_lowercase();
                        if vus.insert(clef) {
                            out.push((p, f));
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.1.nom.to_lowercase().cmp(&b.1.nom.to_lowercase()));
    out
}

/// Valide et installe un paquet `.binampdeco` (JSON ou ZIP v3) depuis ses octets dans le dossier utilisateur.
pub fn importer_octets_deco(octets: &[u8]) -> Result<(PathBuf, FichierDeco), String> {
    let (deco, _) = FichierDeco::depuis_octets(octets)?;
    let dir = dossier_decos().ok_or_else(|| "Dossier de configuration introuvable.".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Création dossier décos impossible : {e}"))?;
    let dest = dir.join(slug_nom_pack(&deco.nom, "deco", EXTENSION_DECO));
    if est_archive_zip(octets) {
        fs::write(&dest, octets)
            .map_err(|e| format!("Écriture paquet décoration impossible : {e}"))?;
    } else {
        let json = deco.vers_json()?;
        fs::write(&dest, json).map_err(|e| format!("Écriture décoration impossible : {e}"))?;
    }
    Ok((dest, deco))
}

/// Importe et valide un fichier `.binampdeco` (JSON ou paquet ZIP v3), le copie dans le dossier utilisateur.
pub fn importer_fichier_deco(source: &Path) -> Result<(PathBuf, FichierDeco), String> {
    let octets = fs::read(source)
        .map_err(|e| format!("Lecture impossible de {} : {e}", source.display()))?;
    importer_octets_deco(&octets)
}

/// Exporte une décoration au format `.binampdeco` vers le chemin choisi.
pub fn exporter_fichier_deco(deco: &FichierDeco, dest: &Path) -> Result<PathBuf, String> {
    let mut cible = dest.to_path_buf();
    if !cible
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_DECO))
    {
        cible.set_extension(EXTENSION_DECO);
    }
    if let Some(parent) = cible.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json = deco.vers_json()?;
    fs::write(&cible, json).map_err(|e| format!("Export .{EXTENSION_DECO} impossible : {e}"))?;
    Ok(cible)
}

/// Dossier des visualisations utilisateur échangeables (`~/.config/binamp/visus/`).
pub fn dossier_visus() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("binamp").join("visus"))
}

/// Liste tous les fichiers `.binampvisu` valides (JSON ou paquet ZIP v3) dans le dossier utilisateur et les packs installés.
pub fn lister_visus_utilisateur() -> Vec<(PathBuf, FichierVisu)> {
    let mut out: Vec<(PathBuf, FichierVisu)> = Vec::new();
    let mut vus = std::collections::HashSet::new();
    for dir in dossiers_packs_categorie("visus") {
        let Ok(entrees) = fs::read_dir(dir) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            if p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_VISU))
            {
                if let Ok(octets) = fs::read(&p) {
                    if let Ok((f, _)) = FichierVisu::depuis_octets(&octets) {
                        let clef = f.nom.to_lowercase();
                        if vus.insert(clef) {
                            out.push((p, f));
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.1.nom.to_lowercase().cmp(&b.1.nom.to_lowercase()));
    out
}

/// Valide et installe un paquet `.binampvisu` (JSON ou ZIP v3) depuis ses octets dans le dossier utilisateur.
pub fn importer_octets_visu(octets: &[u8]) -> Result<(PathBuf, FichierVisu), String> {
    let (visu, _) = FichierVisu::depuis_octets(octets)?;
    let dir = dossier_visus().ok_or_else(|| "Dossier de configuration introuvable.".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Création dossier visus impossible : {e}"))?;
    let dest = dir.join(slug_nom_pack(&visu.nom, "visu", EXTENSION_VISU));
    if est_archive_zip(octets) {
        fs::write(&dest, octets)
            .map_err(|e| format!("Écriture paquet visualisation impossible : {e}"))?;
    } else {
        let json = visu.vers_json()?;
        fs::write(&dest, json).map_err(|e| format!("Écriture visualisation impossible : {e}"))?;
    }
    Ok((dest, visu))
}

/// Importe et valide un fichier `.binampvisu` (JSON ou paquet ZIP v3), le copie dans le dossier utilisateur.
pub fn importer_fichier_visu(source: &Path) -> Result<(PathBuf, FichierVisu), String> {
    let octets = fs::read(source)
        .map_err(|e| format!("Lecture impossible de {} : {e}", source.display()))?;
    importer_octets_visu(&octets)
}

/// Exporte une visualisation au format `.binampvisu` vers le chemin choisi.
pub fn exporter_fichier_visu(visu: &FichierVisu, dest: &Path) -> Result<PathBuf, String> {
    let mut cible = dest.to_path_buf();
    if !cible
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_VISU))
    {
        cible.set_extension(EXTENSION_VISU);
    }
    if let Some(parent) = cible.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json = visu.vers_json()?;
    fs::write(&cible, json).map_err(|e| format!("Export .{EXTENSION_VISU} impossible : {e}"))?;
    Ok(cible)
}

/// Dossier des packs FX utilisateur échangeables (`~/.config/binamp/fx/`).
pub fn dossier_fx() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("binamp").join("fx"))
}

/// Liste tous les fichiers `.binampfx` valides (JSON ou paquet ZIP v3) dans le dossier utilisateur et les packs installés.
#[allow(dead_code)]
pub fn lister_fx_utilisateur() -> Vec<(PathBuf, FichierFx)> {
    let mut out: Vec<(PathBuf, FichierFx)> = Vec::new();
    let mut vus = std::collections::HashSet::new();
    for dir in dossiers_packs_categorie("fx") {
        let Ok(entrees) = fs::read_dir(dir) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            if p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION_FX))
            {
                if let Ok(octets) = fs::read(&p) {
                    if let Ok((f, _)) = FichierFx::depuis_octets(&octets) {
                        let clef = f.nom.to_lowercase();
                        if vus.insert(clef) {
                            out.push((p, f));
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.1.nom.to_lowercase().cmp(&b.1.nom.to_lowercase()));
    out
}

/// Valide et installe un paquet `.binampfx` (JSON ou ZIP v3) depuis ses octets dans le dossier utilisateur.
pub fn importer_octets_fx(octets: &[u8]) -> Result<(PathBuf, FichierFx), String> {
    let (fx, _) = FichierFx::depuis_octets(octets)?;
    let dir = dossier_fx().ok_or_else(|| "Dossier de configuration introuvable.".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Création dossier FX impossible : {e}"))?;
    let dest = dir.join(slug_nom_pack(&fx.nom, "fx", EXTENSION_FX));
    if est_archive_zip(octets) {
        fs::write(&dest, octets).map_err(|e| format!("Écriture paquet FX impossible : {e}"))?;
    } else {
        let json = fx.vers_json()?;
        fs::write(&dest, json).map_err(|e| format!("Écriture pack FX impossible : {e}"))?;
    }
    Ok((dest, fx))
}

/// Importe et valide un fichier `.binampfx` (JSON ou paquet ZIP v3), le copie dans le dossier utilisateur.
pub fn importer_fichier_fx(source: &Path) -> Result<(PathBuf, FichierFx), String> {
    let octets = fs::read(source)
        .map_err(|e| format!("Lecture impossible de {} : {e}", source.display()))?;
    importer_octets_fx(&octets)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disposition_panneaux_reordonne_et_place_proprement() {
        // Par défaut à la première ouverture : uniquement le corps (tous les panneaux masqués)
        let mut d = DispositionPanneaux::default();
        assert_eq!(d.ancres_par_zone(), (vec![], vec![]));

        // Une fois les trois panneaux ancrés, ils reprennent leur emplacement naturel
        d.visu = EtatPanneau::Ancre;
        d.fx = EtatPanneau::Ancre;
        d.playlist = EtatPanneau::Ancre;
        assert_eq!(
            d.ancres_par_zone(),
            (
                vec![PanneauContenu::Visu, PanneauContenu::Fx],
                vec![PanneauContenu::Playlist]
            )
        );

        // Placer Playlist au-dessus de Visu dans la colonne principale
        d.placer_relatif(PanneauContenu::Playlist, PanneauContenu::Visu, true);
        assert_eq!(
            d.ancres_par_zone(),
            (
                vec![PanneauContenu::Playlist, PanneauContenu::Visu, PanneauContenu::Fx],
                vec![]
            )
        );

        // Placer FX dans la colonne de droite
        d.placer_panneau(PanneauContenu::Fx, ZoneAncrage::Droite, 0);
        assert_eq!(
            d.ancres_par_zone(),
            (
                vec![PanneauContenu::Playlist, PanneauContenu::Visu],
                vec![PanneauContenu::Fx]
            )
        );

        // Descendre Playlist d'un cran
        d.deplacer_vertical(PanneauContenu::Playlist, false, false);
        assert_eq!(
            d.ancres_par_zone(),
            (
                vec![PanneauContenu::Visu, PanneauContenu::Playlist],
                vec![PanneauContenu::Fx]
            )
        );
    }

    #[test]
    fn taille_fenetre_ideale_sadapte_aux_vues_sans_zone_vide() {
        let mut r = ReglagesBinamp::default();
        // 1. Première ouverture : corps seul compact (zéro zone vide sous le corps)
        let [w0, h0] = r.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            false,
            false,
        );
        assert_eq!([w0, h0], [860.0, 266.0]);

        // 2. Ajout de la Playlist seule : hauteur agrandie en 1 colonne
        r.panneaux.playlist = EtatPanneau::Ancre;
        let [w1, h1] = r.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            false,
            false,
        );
        assert_eq!(w1, 860.0);
        assert!(h1 > h0 + 250.0, "hauteur avec playlist attendue > {}, obtenu {h1}", h0 + 250.0);

        // 3. Ajout de Visu (colonne principale) + Playlist (colonne droite) : passe en 2 colonnes
        r.panneaux.visu = EtatPanneau::Ancre;
        let [w2, h2] = r.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            false,
            false,
        );
        assert_eq!(w2, 1320.0);
        assert!(h2 >= 540.0);

        // 4. Retrait de toutes les vues : retour exact au corps seul sans zone vide
        r.panneaux.visu = EtatPanneau::Masque;
        r.panneaux.playlist = EtatPanneau::Detache;
        let [w3, h3] = r.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            false,
            false,
        );
        assert_eq!([w3, h3], [860.0, 266.0]);

        // 5. Ouverture de Paramètres en mode corps seul : agrandit temporairement la fenêtre
        let [_, hp] = r.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            true,
            false,
        );
        assert!(hp >= 600.0);
    }

    #[test]
    fn catalogue_decos_inclut_les_six_integrees_sans_doublon() {
        let cat = lister_catalogue_decos();
        assert!(cat.len() >= TypeDecoration::TOUS.len());
        let mut noms = std::collections::HashSet::new();
        for e in &cat {
            assert!(noms.insert(e.fichier.nom.to_lowercase()));
        }
    }

    #[test]
    fn reglages_apparence_sont_propres_a_chaque_theme() {
        let mut r = ReglagesBinamp::default();
        // Personnaliser Binamp Classique
        r.mode_theme = ModeTheme::Sombre;
        r.glow_accent = 0.85;
        r.style_disque = StyleDisque::VinyleNoir;
        r.accent_sombre = [24, 214, 245];
        r.memoriser_prefs_theme_courant();

        // Basculer en Papier et personnaliser indépendamment
        r.appliquer_style_theme(StyleTheme::Papier);
        assert_eq!(r.mode_theme, ModeTheme::Clair);
        r.grain_papier = 0.95;
        r.style_cassette = StyleCassette::FumeeTransparente;
        r.mode_theme = ModeTheme::Sombre;
        r.memoriser_prefs_theme_courant();

        // Retour en Binamp Classique → tout est restauré à l'identique
        r.appliquer_style_theme(StyleTheme::Classique);
        assert_eq!(r.glow_accent, 0.85);
        assert_eq!(r.style_disque, StyleDisque::VinyleNoir);
        assert_eq!(r.accent_sombre, [24, 214, 245]);

        // Retour en Papier → grain, cassette et mode Nuit sont restaurés
        r.appliquer_style_theme(StyleTheme::Papier);
        assert_eq!(r.mode_theme, ModeTheme::Sombre);
        assert_eq!(r.grain_papier, 0.95);
        assert_eq!(r.style_cassette, StyleCassette::FumeeTransparente);
    }

    #[test]
    fn catalogue_themes_est_sans_doublon() {
        let cat = lister_catalogue_themes();
        assert!(cat.len() >= 3, "au moins les 3 socles intégrés");
        let mut noms = std::collections::HashSet::new();
        for e in &cat {
            let clef = e.fichier.nom.to_lowercase();
            assert!(
                noms.insert(clef.clone()),
                "doublon détecté dans le catalogue des thèmes : {clef}"
            );
        }
        assert!(noms.contains("binamp classique"));
        assert!(noms.contains("papier"));
        assert!(noms.contains("hi-fi"));
        assert!(noms.contains("kinétik"));
    }

    #[test]
    fn memoire_geometrie_filles_persiste_et_filtre_aberrations() {
        let mut r = ReglagesBinamp::default();
        assert_eq!(r.position_fille_memorisee("fx"), None);
        assert_eq!(r.taille_fille_memorisee("fx", [560.0, 420.0]), [560.0, 420.0]);

        assert!(r.memoriser_position_fille("fx", 1420.4, 80.2, [560.0, 420.0]));
        assert_eq!(r.position_fille_memorisee("fx"), Some([1420.0, 80.0]));
        assert!(!r.memoriser_position_fille("fx", 1420.2, 80.1, [560.0, 420.0]));

        assert!(r.memoriser_taille_fille("fx", 720.0, 500.0));
        assert_eq!(r.taille_fille_memorisee("fx", [560.0, 420.0]), [720.0, 500.0]);

        // Valeurs aberrantes rejetées
        assert!(!r.memoriser_position_fille("fx", f32::NAN, 10.0, [560.0, 420.0]));
        assert!(!r.memoriser_position_fille("fx", 99_999.0, 10.0, [560.0, 420.0]));
        assert_eq!(r.position_fille_memorisee("fx"), Some([1420.0, 80.0]));
    }

    #[test]
    fn memoire_dernier_dossier_ouvert_fichier_dossier_et_repli() {
        let mut r = ReglagesBinamp::default();
        assert_eq!(r.dernier_dossier_existant(), None);

        let racine = std::env::temp_dir();
        let fichier_fictif = racine.join("binamp_test_piste_inexistante.flac");
        assert!(r.memoriser_dossier_depuis(&fichier_fictif));
        assert_eq!(r.dernier_dossier_ouvert.as_deref(), Some(racine.as_path()));
        assert_eq!(r.dernier_dossier_existant().as_deref(), Some(racine.as_path()));
        // Même emplacement : pas de sauvegarde redondante
        assert!(!r.memoriser_dossier_depuis(&racine));

        // Sous-dossier supprimé → remonte vers le parent existant le plus proche
        let sous_disparu = racine.join("binamp_dossier_qui_nexiste_pas_987654");
        r.dernier_dossier_ouvert = Some(sous_disparu);
        assert_eq!(r.dernier_dossier_existant().as_deref(), Some(racine.as_path()));

        // Persistance JSON (roundtrip)
        r.dernier_dossier_ouvert = Some(racine.clone());
        let json = serde_json::to_string(&r).unwrap();
        let relu: ReglagesBinamp = serde_json::from_str(&json).unwrap();
        assert_eq!(relu.dernier_dossier_ouvert, Some(racine));
    }
}
