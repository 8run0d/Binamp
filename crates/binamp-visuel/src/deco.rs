//! Décorations de platine indépendantes du thème (Disque CD, Cassette audio, Lecteur CD vertical)
//! et format de fichier échangeable `.binampdeco`.

use crate::carte_perforee::StyleCartePerforee;
use crate::cassette::StyleCassette;
use crate::disque::StyleDisque;
use crate::paquet::{deballer_paquet, MediasPaquet, RessourcesPaquet};
use crate::theme::StyleTheme;
use serde::{Deserialize, Serialize};
use toile::Couleur;

/// Extension publique des fichiers de décoration partageables de Binamp.
pub const EXTENSION_DECO: &str = "binampdeco";

/// Version du schéma JSON des fichiers `.binampdeco`.
pub const VERSION_SCHEMA_DECO: u32 = 1;

/// Type de décoration affichée dans le lecteur (platine latérale, écran OLED Hi-Fi ou habillage intégral).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TypeDecoration {
    /// Plateau CD / vinyle circulaire rotatif.
    #[default]
    Disque,
    /// Cassette audio réaliste à deux bobines proportionnelles.
    Cassette,
    /// Lecteur CD vertical métallique minimaliste (sans boutons).
    LecteurVertical,
    /// Carte musicale perforée en accordéon « Z » glissant dans une fente (orgue de Barbarie / papeterie).
    CartePerforee,
    /// Miniature fixe de la pochette intégrée dans le thème (sans rotation).
    ImageFixe,
    /// Habillage complet : jaquette de la piste en fond et palette du thème assortie à la piste.
    FullTheme,
    /// Aucune décoration : le corps (ou l'écran OLED Hi-Fi) comble l'espace libéré.
    Aucune,
}

impl TypeDecoration {
    pub const TOUS: [Self; 7] = [
        Self::Disque,
        Self::Cassette,
        Self::LecteurVertical,
        Self::CartePerforee,
        Self::ImageFixe,
        Self::FullTheme,
        Self::Aucune,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Disque => "DISQUE CD",
            Self::Cassette => "CASSETTE",
            Self::LecteurVertical => "LECTEUR VERTICAL",
            Self::CartePerforee => "CARTE PERFORÉE",
            Self::ImageFixe => "IMAGE FIXE",
            Self::FullTheme => "FULL THÈME",
            Self::Aucune => "AUCUNE",
        }
    }

    pub fn etiquette_courte(self) -> &'static str {
        match self {
            Self::Disque => "DISQUE",
            Self::Cassette => "CASSETTE",
            Self::LecteurVertical => "VERTICAL",
            Self::CartePerforee => "CARTE Z",
            Self::ImageFixe => "IMAGE FIXE",
            Self::FullTheme => "FULL THÈME",
            Self::Aucune => "AUCUNE",
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Disque => "Disque CD",
            Self::Cassette => "Cassette audio",
            Self::LecteurVertical => "Lecteur CD vertical",
            Self::CartePerforee => "Carte perforée (accordéon Z)",
            Self::ImageFixe => "Image fixe",
            Self::FullTheme => "Full Thème (jaquette)",
            Self::Aucune => "Aucune décoration",
        }
    }

    /// Indique si cette décoration occupe un emplacement dédié dans le corps / l'écran OLED.
    #[inline]
    pub fn occupe_emplacement_corps(self) -> bool {
        !matches!(self, Self::Aucune | Self::FullTheme)
    }

    pub fn suivant(self) -> Self {
        let idx = Self::TOUS.iter().position(|&t| t == self).unwrap_or(0);
        Self::TOUS[(idx + 1) % Self::TOUS.len()]
    }

    /// Décoration naturelle associée par défaut à un style de thème.
    pub fn defaut_pour_theme(style: StyleTheme) -> Self {
        match style {
            StyleTheme::Classique => Self::Disque,
            StyleTheme::Papier => Self::CartePerforee,
            StyleTheme::Hifi | StyleTheme::GoldenHifi => Self::ImageFixe,
            StyleTheme::Kinetik => Self::Disque,
            StyleTheme::Nothing => Self::Disque,
        }
    }
}

/// Finition matérielle du lecteur CD vertical métallique.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StyleLecteurVertical {
    /// Aluminium brossé argent satiné CNC.
    #[default]
    AluminiumSatin,
    /// Aluminium anodisé noir titane brossé.
    TitaneNoir,
    /// Aluminium champagne doré façon hi-fi japonaise.
    ChampagneHifi,
}

impl StyleLecteurVertical {
    pub const TOUS: [Self; 3] = [Self::AluminiumSatin, Self::TitaneNoir, Self::ChampagneHifi];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::AluminiumSatin => "ALU SATINÉ",
            Self::TitaneNoir => "TITANE NOIR",
            Self::ChampagneHifi => "CHAMPAGNE",
        }
    }

    pub fn suivant(self) -> Self {
        let idx = Self::TOUS.iter().position(|&s| s == self).unwrap_or(0);
        Self::TOUS[(idx + 1) % Self::TOUS.len()]
    }
}

/// Surcharges chromatiques optionnelles d'un fichier `.binampdeco` (chaînes `#RRGGBB` dans le JSON).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteDecoPerso {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coque: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub biseau: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etiquette: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bande: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moyeu: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub led: Option<String>,
}

impl PaletteDecoPerso {
    pub fn est_vide(&self) -> bool {
        self.coque.is_none()
            && self.biseau.is_none()
            && self.etiquette.is_none()
            && self.bande.is_none()
            && self.moyeu.is_none()
            && self.accent.is_none()
            && self.led.is_none()
    }

    pub fn coque_couleur(&self) -> Option<Couleur> {
        self.coque.as_deref().map(Couleur::hex)
    }
    pub fn biseau_couleur(&self) -> Option<Couleur> {
        self.biseau.as_deref().map(Couleur::hex)
    }
    pub fn etiquette_couleur(&self) -> Option<Couleur> {
        self.etiquette.as_deref().map(Couleur::hex)
    }
    pub fn bande_couleur(&self) -> Option<Couleur> {
        self.bande.as_deref().map(Couleur::hex)
    }
    pub fn moyeu_couleur(&self) -> Option<Couleur> {
        self.moyeu.as_deref().map(Couleur::hex)
    }
    pub fn accent_couleur(&self) -> Option<Couleur> {
        self.accent.as_deref().map(Couleur::hex)
    }
    pub fn led_couleur(&self) -> Option<Couleur> {
        self.led.as_deref().map(Couleur::hex)
    }
}

fn version_schema_deco_defaut() -> u32 {
    VERSION_SCHEMA_DECO
}

/// Fichier de décoration partageable (`.binampdeco`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FichierDeco {
    #[serde(default = "version_schema_deco_defaut")]
    pub version: u32,
    pub nom: String,
    #[serde(default)]
    pub auteur: String,
    #[serde(default)]
    pub description: String,
    pub socle: TypeDecoration,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_disque: Option<StyleDisque>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glow_disque: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_cassette: Option<StyleCassette>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_lecteur: Option<StyleLecteurVertical>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_carte: Option<StyleCartePerforee>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub couleurs: Option<PaletteDecoPerso>,
    /// Médias déclaratifs embarqués dans un paquet ZIP v3 (platine illustrée, sprites animés, fond).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medias: Option<MediasPaquet>,
}

impl FichierDeco {
    /// Construit un fichier `.binampdeco` à partir de l'état courant de la décoration.
    pub fn depuis_etat(
        nom: impl Into<String>,
        socle: TypeDecoration,
        style_disque: StyleDisque,
        glow_disque: bool,
        style_cassette: StyleCassette,
        style_lecteur: StyleLecteurVertical,
        couleurs: Option<PaletteDecoPerso>,
    ) -> Self {
        let description = match socle {
            TypeDecoration::Disque => "Décoration disque CD/vinyle rotatif personnalisée.",
            TypeDecoration::Cassette => "Décoration cassette audio à deux bobines proportionnelles.",
            TypeDecoration::LecteurVertical => {
                "Décoration lecteur CD vertical métallique minimaliste."
            }
            TypeDecoration::CartePerforee => {
                "Carte musicale perforée se dépliant en accordéon Z dans une fente."
            }
            TypeDecoration::ImageFixe => "Miniature fixe de la pochette intégrée au thème.",
            TypeDecoration::FullTheme => {
                "Habillage intégral aux couleurs de la piste avec jaquette en fond."
            }
            TypeDecoration::Aucune => "Sans décoration de platine (corps étendu).",
        };
        Self {
            version: VERSION_SCHEMA_DECO,
            nom: nom.into(),
            auteur: "Binamp".into(),
            description: description.into(),
            socle,
            style_disque: (socle == TypeDecoration::Disque).then_some(style_disque),
            glow_disque: (socle == TypeDecoration::Disque).then_some(glow_disque),
            style_cassette: (socle == TypeDecoration::Cassette).then_some(style_cassette),
            style_lecteur: (socle == TypeDecoration::LecteurVertical).then_some(style_lecteur),
            style_carte: (socle == TypeDecoration::CartePerforee).then_some(StyleCartePerforee::default()),
            couleurs: couleurs.filter(|c| !c.est_vide()),
            medias: None,
        }
    }

    pub fn depuis_json(json: &str) -> Result<Self, String> {
        let mut f: Self = serde_json::from_str(json)
            .map_err(|e| format!("Fichier .{EXTENSION_DECO} invalide : {e}"))?;
        f.nom = f.nom.trim().to_string();
        if f.nom.is_empty() {
            return Err("La décoration doit définir un nom non vide.".into());
        }
        Ok(f)
    }

    pub fn depuis_octets(octets: &[u8]) -> Result<(Self, RessourcesPaquet), String> {
        let (json, res) = deballer_paquet(octets, &["deco.json", "manifest.json"])?;
        let f = Self::depuis_json(&json)?;
        Ok((f, res))
    }

    pub fn vers_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Sérialisation .{EXTENSION_DECO} impossible : {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fichier_binampdeco_aller_retour_json() {
        let pal = PaletteDecoPerso {
            coque: Some("#2A2E36".into()),
            accent: Some("#D4AF37".into()),
            led: Some("#44E5A0".into()),
            ..Default::default()
        };
        let d = FichierDeco::depuis_etat(
            "Studio Or",
            TypeDecoration::Cassette,
            StyleDisque::AlbumAuto,
            true,
            StyleCassette::ChromeStudio,
            StyleLecteurVertical::AluminiumSatin,
            Some(pal),
        );
        let json = d.vers_json().expect("sérialisation .binampdeco");
        let relu = FichierDeco::depuis_json(&json).expect("lecture .binampdeco");
        assert_eq!(relu.nom, "Studio Or");
        assert_eq!(relu.socle, TypeDecoration::Cassette);
        assert_eq!(relu.style_cassette, Some(StyleCassette::ChromeStudio));
        assert_eq!(
            relu.couleurs.as_ref().and_then(|c| c.accent_couleur()),
            Some(Couleur::hex("#D4AF37"))
        );
    }

    #[test]
    fn types_decoration_cyclent_et_mappent_themes() {
        assert_eq!(TypeDecoration::Disque.suivant(), TypeDecoration::Cassette);
        assert_eq!(
            TypeDecoration::Cassette.suivant(),
            TypeDecoration::LecteurVertical
        );
        assert_eq!(
            TypeDecoration::LecteurVertical.suivant(),
            TypeDecoration::CartePerforee
        );
        assert_eq!(
            TypeDecoration::CartePerforee.suivant(),
            TypeDecoration::ImageFixe
        );
        assert_eq!(TypeDecoration::ImageFixe.suivant(), TypeDecoration::FullTheme);
        assert_eq!(TypeDecoration::FullTheme.suivant(), TypeDecoration::Aucune);
        assert_eq!(TypeDecoration::Aucune.suivant(), TypeDecoration::Disque);
        assert!(!TypeDecoration::Aucune.occupe_emplacement_corps());
        assert!(!TypeDecoration::FullTheme.occupe_emplacement_corps());
        assert!(TypeDecoration::ImageFixe.occupe_emplacement_corps());
        assert!(TypeDecoration::CartePerforee.occupe_emplacement_corps());
        assert_eq!(
            TypeDecoration::defaut_pour_theme(StyleTheme::Classique),
            TypeDecoration::Disque
        );
        assert_eq!(
            TypeDecoration::defaut_pour_theme(StyleTheme::Papier),
            TypeDecoration::CartePerforee
        );
        assert_eq!(
            TypeDecoration::defaut_pour_theme(StyleTheme::Hifi),
            TypeDecoration::ImageFixe
        );
    }
}
