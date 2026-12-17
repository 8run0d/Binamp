//! Thèmes visuels de Binamp (`Binamp Classique` et `Papier`), budget graphique et rampes du spectrogramme.

use crate::cassette::StyleCassette;
use crate::paquet::{deballer_paquet, MediasPaquet, RessourcesPaquet};
use serde::{Deserialize, Serialize};
use toile::Couleur;

/// Famille esthétique du lecteur :
/// - `Classique` (« Binamp Classique ») : minimalisme technique à angles droits, biseaux fins et lueur d'accent.
/// - `Papier` (« Papier ») : papier chaud façon pochette 70s/80s, coins arrondis organiques, encre anthracite/crème et zéro néon.
/// - `Hifi` (« Hi-Fi ») : hyper-réalisme matériel en aluminium brossé anodisé, visserie discrète, boutons usinés,
///   lecteur CD vertical métallique, écran tactile Marantz, faders motorisés, knobs rotatifs et téléviseur UHD.
/// - `Kinetik` (« Kinétik ») : collage géométrique inspiré d'Okazz et du cubisme (Picasso), couleurs franches,
///   constellation asymétrique autour d'un œil-Play central, volume vertical sculptural et animations élastiques.
/// - `Nothing` (« Nothing ») : design industriel monochrome OLED + rouge signature Nothing OS en mode portrait,
///   grand disque rouge tournant, typographie matricielle NDot, icônes pixel et curseurs en points LED.
/// - `GoldenHifi` (« Golden Hi-Fi ») : façade or champagne cannelé & brossé (Sombre) et chrome poli aux filets
///   d'or (Clair), grand potentiomètre radial à anneau 24 LED, écran spectral ambre/menthe et faders dorés.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StyleTheme {
    #[default]
    Classique,
    Papier,
    Hifi,
    GoldenHifi,
    Kinetik,
    Nothing,
}

impl StyleTheme {
    pub const TOUS: [Self; 6] = [
        Self::Classique,
        Self::Papier,
        Self::Hifi,
        Self::GoldenHifi,
        Self::Kinetik,
        Self::Nothing,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Classique => "BINAMP CLASSIQUE",
            Self::Papier => "PAPIER",
            Self::Hifi => "HI-FI",
            Self::GoldenHifi => "GOLDEN HI-FI",
            Self::Kinetik => "KINÉTIK",
            Self::Nothing => "NOTHING",
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Classique => "Binamp Classique",
            Self::Papier => "Papier",
            Self::Hifi => "Hi-Fi",
            Self::GoldenHifi => "Golden Hi-Fi",
            Self::Kinetik => "Kinétik",
            Self::Nothing => "Nothing",
        }
    }

    #[inline]
    pub fn est_papier(self) -> bool {
        self == Self::Papier
    }

    #[inline]
    pub fn est_hifi(self) -> bool {
        self == Self::Hifi
    }

    #[inline]
    pub fn est_golden_hifi(self) -> bool {
        self == Self::GoldenHifi
    }

    #[inline]
    pub fn est_kinetik(self) -> bool {
        self == Self::Kinetik
    }

    #[inline]
    pub fn est_nothing(self) -> bool {
        self == Self::Nothing
    }

    /// Indique si ce thème adopte nativement une façade de lecture en orientation portrait.
    #[inline]
    pub fn est_portrait(self) -> bool {
        self == Self::Nothing
    }

    /// Climat naturel proposé à l'activation du thème.
    pub fn mode_defaut(self) -> ModeTheme {
        match self {
            Self::Classique => ModeTheme::Sombre,
            Self::Papier => ModeTheme::Clair,
            Self::Hifi => ModeTheme::Sombre,
            Self::GoldenHifi => ModeTheme::Sombre,
            Self::Kinetik => ModeTheme::Sombre,
            Self::Nothing => ModeTheme::Sombre,
        }
    }

    /// Palette des 6 couleurs d'accent proposées pour ce thème.
    pub fn accents(self) -> &'static [AccentPreset] {
        match self {
            Self::Classique => ACCENTS_PROPOSES,
            Self::Papier => ACCENTS_PAPIER,
            Self::Hifi => ACCENTS_HIFI,
            Self::GoldenHifi => ACCENTS_GOLDEN_HIFI,
            Self::Kinetik => ACCENTS_KINETIK,
            Self::Nothing => ACCENTS_NOTHING,
        }
    }

    /// Couleur d'accent par défaut de ce thème.
    pub fn accent_defaut(self) -> AccentPreset {
        match self {
            Self::Classique => ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT],
            Self::Papier => ACCENTS_PAPIER[0],
            Self::Hifi => ACCENTS_HIFI[0],
            Self::GoldenHifi => ACCENTS_GOLDEN_HIFI[0],
            Self::Kinetik => ACCENTS_KINETIK[0],
            Self::Nothing => ACCENTS_NOTHING[0],
        }
    }
}

/// Trois sous-palettes polychromes du thème **Kinétik**, sélectionnables dans `Paramètres → Apparence`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PaletteKinetik {
    /// Sérigraphie Picasso × Okazz : jaune solaire, corail vermilion, bleu cobalt et vert menthe sur encre / crème.
    #[default]
    PopGalerie,
    /// Pop-anime p5.js : rose électrique, cyan vif, jaune citron et violet sur nuit bleutée / blanc pur.
    NeonShibuya,
    /// Gouache d'atelier cubiste : ocre, terre cuite, outremer et vert sauge sur ardoise / lin.
    CubisteGouache,
}

impl PaletteKinetik {
    pub const TOUTES: [Self; 3] = [Self::PopGalerie, Self::NeonShibuya, Self::CubisteGouache];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::PopGalerie => "POP GALERIE",
            Self::NeonShibuya => "NÉON SHIBUYA",
            Self::CubisteGouache => "CUBISTE GOUACHE",
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::PopGalerie => "Pop Galerie",
            Self::NeonShibuya => "Néon Shibuya",
            Self::CubisteGouache => "Cubiste Gouache",
        }
    }

    /// Quatre couleurs franches `[c1, c2, c3, c4]` adaptées au mode Sombre ou Clair.
    pub fn quatuor(self, mode: ModeTheme) -> [Couleur; 4] {
        match (self, mode) {
            (Self::PopGalerie, ModeTheme::Sombre) => [
                Couleur([255, 212, 42, 255]),
                Couleur([242, 76, 61, 255]),
                Couleur([54, 126, 248, 255]),
                Couleur([46, 204, 148, 255]),
            ],
            (Self::PopGalerie, ModeTheme::Clair) => [
                Couleur([255, 204, 24, 255]),
                Couleur([236, 68, 54, 255]),
                Couleur([34, 98, 228, 255]),
                Couleur([34, 186, 132, 255]),
            ],
            (Self::NeonShibuya, ModeTheme::Sombre) => [
                Couleur([255, 68, 168, 255]),
                Couleur([0, 224, 255, 255]),
                Couleur([255, 234, 48, 255]),
                Couleur([148, 102, 255, 255]),
            ],
            (Self::NeonShibuya, ModeTheme::Clair) => [
                Couleur([242, 48, 148, 255]),
                Couleur([0, 178, 224, 255]),
                Couleur([255, 210, 20, 255]),
                Couleur([118, 72, 240, 255]),
            ],
            (Self::CubisteGouache, ModeTheme::Sombre) => [
                Couleur([232, 168, 56, 255]),
                Couleur([204, 88, 62, 255]),
                Couleur([68, 114, 192, 255]),
                Couleur([108, 164, 124, 255]),
            ],
            (Self::CubisteGouache, ModeTheme::Clair) => [
                Couleur([224, 156, 44, 255]),
                Couleur([198, 78, 54, 255]),
                Couleur([48, 90, 166, 255]),
                Couleur([92, 150, 110, 255]),
            ],
        }
    }
}

/// Trois crans de budget graphique (BVue) : de l'économie maximale au rendu généreux 120 Hz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetGraphique {
    Sobre,
    #[default]
    Equilibre,
    Riche,
}

impl BudgetGraphique {
    pub fn suivant(self) -> Self {
        match self {
            Self::Sobre => Self::Equilibre,
            Self::Equilibre => Self::Riche,
            Self::Riche => Self::Sobre,
        }
    }

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Sobre => "SOBRE",
            Self::Equilibre => "ÉQUILIBRÉ",
            Self::Riche => "RICHE",
        }
    }

    /// Cadence cible du visualiseur (images par seconde).
    pub fn ips_cible(self) -> f32 {
        match self {
            Self::Sobre => 30.0,
            Self::Equilibre => 60.0,
            Self::Riche => 120.0,
        }
    }
}

/// Mode sombre (néon/vif sur charbon) ou clair (profond sur papier technique suisse).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeTheme {
    #[default]
    Sombre,
    Clair,
}

impl ModeTheme {
    pub fn basculer(self) -> Self {
        match self {
            Self::Sombre => Self::Clair,
            Self::Clair => Self::Sombre,
        }
    }

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Sombre => "SOMBRE",
            Self::Clair => "CLAIR",
        }
    }
}

/// Préréglages de couleur d'accent (sans exposer de code hexadécimal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccentPreset {
    pub nom: &'static str,
    pub sombre: [u8; 3],
    pub clair: [u8; 3],
}

pub const ACCENTS_PROPOSES: &[AccentPreset] = &[
    AccentPreset {
        nom: "Jaune Balise",
        sombre: [250, 204, 21],
        clair: [176, 128, 0],
    },
    AccentPreset {
        nom: "Rouge Signal",
        sombre: [255, 34, 34],
        clair: [196, 18, 22],
    },
    AccentPreset {
        nom: "Ambre Radar",
        sombre: [255, 118, 16],
        clair: [198, 76, 0],
    },
    AccentPreset {
        nom: "Vert Phosphore",
        sombre: [40, 232, 112],
        clair: [14, 146, 66],
    },
    AccentPreset {
        nom: "Cyan Télémétrie",
        sombre: [24, 214, 245],
        clair: [0, 128, 158],
    },
    AccentPreset {
        nom: "Blanc Tactique",
        sombre: [240, 242, 245],
        clair: [28, 30, 34],
    },
];

/// Indice de la couleur d'accent par défaut sur une installation vierge (« Jaune Balise »).
pub const INDEX_ACCENT_DEFAUT: usize = 0;

/// Six couleurs d'accent du thème Papier (palette éditoriale chaude Timplanning, jaquettes 70s/80s).
pub const ACCENTS_PAPIER: &[AccentPreset] = &[
    AccentPreset {
        nom: "Vermillon Tampon",
        sombre: [232, 88, 56],
        clair: [188, 56, 36],
    },
    AccentPreset {
        nom: "Encre Plume",
        sombre: [128, 166, 224],
        clair: [42, 74, 122],
    },
    AccentPreset {
        nom: "Vert Sapin",
        sombre: [124, 198, 142],
        clair: [44, 106, 68],
    },
    AccentPreset {
        nom: "Ocre Cahier",
        sombre: [232, 188, 72],
        clair: [176, 124, 22],
    },
    AccentPreset {
        nom: "Carmin Buvard",
        sombre: [226, 126, 152],
        clair: [154, 52, 82],
    },
    AccentPreset {
        nom: "Encre Ardoise",
        sombre: [130, 182, 196],
        clair: [58, 92, 106],
    },
];

/// Six couleurs d'accent audiophiles du thème Hi-Fi (LED ambre, champagne Marantz, bleu VU-mètre…).
pub const ACCENTS_HIFI: &[AccentPreset] = &[
    AccentPreset {
        nom: "Champagne Marantz",
        sombre: [228, 182, 102],
        clair: [168, 114, 34],
    },
    AccentPreset {
        nom: "Ambre Tube",
        sombre: [246, 146, 44],
        clair: [192, 92, 14],
    },
    AccentPreset {
        nom: "Bleu VU-Mètre",
        sombre: [78, 178, 255],
        clair: [28, 108, 188],
    },
    AccentPreset {
        nom: "Vert Studio",
        sombre: [76, 224, 142],
        clair: [26, 138, 76],
    },
    AccentPreset {
        nom: "Rouge Crête",
        sombre: [244, 78, 66],
        clair: [194, 42, 34],
    },
    AccentPreset {
        nom: "Argent Pur",
        sombre: [226, 232, 242],
        clair: [52, 58, 68],
    },
];

/// Six couleurs d'accent audiophiles du thème **Golden Hi-Fi** (or champagne, ambre LED, menthe spectre…).
pub const ACCENTS_GOLDEN_HIFI: &[AccentPreset] = &[
    AccentPreset {
        nom: "Or Champagne",
        sombre: [242, 198, 108],
        clair: [184, 132, 42],
    },
    AccentPreset {
        nom: "Ambre LED",
        sombre: [252, 162, 58],
        clair: [196, 106, 20],
    },
    AccentPreset {
        nom: "Menthe Spectre",
        sombre: [114, 232, 178],
        clair: [28, 146, 104],
    },
    AccentPreset {
        nom: "Corail Crête",
        sombre: [248, 104, 68],
        clair: [196, 60, 34],
    },
    AccentPreset {
        nom: "Chrome Azur",
        sombre: [134, 186, 246],
        clair: [56, 108, 178],
    },
    AccentPreset {
        nom: "Ivoire Chaud",
        sombre: [248, 240, 220],
        clair: [56, 48, 36],
    },
];

/// Six couleurs d'accent franches du thème Kinétik (Okazz × Picasso).
pub const ACCENTS_KINETIK: &[AccentPreset] = &[
    AccentPreset {
        nom: "Jaune Solaire",
        sombre: [255, 212, 42],
        clair: [232, 174, 12],
    },
    AccentPreset {
        nom: "Corail Vermilion",
        sombre: [242, 76, 61],
        clair: [224, 60, 46],
    },
    AccentPreset {
        nom: "Bleu Cobalt",
        sombre: [54, 126, 248],
        clair: [34, 98, 228],
    },
    AccentPreset {
        nom: "Vert Menthe",
        sombre: [46, 204, 148],
        clair: [26, 168, 118],
    },
    AccentPreset {
        nom: "Rose Shibuya",
        sombre: [255, 68, 168],
        clair: [228, 40, 138],
    },
    AccentPreset {
        nom: "Cyan Électrique",
        sombre: [0, 224, 255],
        clair: [0, 164, 212],
    },
];

/// Six couleurs d'accent industrielles du thème Nothing (Rouge Nothing signature en tête).
pub const ACCENTS_NOTHING: &[AccentPreset] = &[
    AccentPreset {
        nom: "Rouge Nothing",
        sombre: [215, 25, 33],
        clair: [215, 25, 33],
    },
    AccentPreset {
        nom: "Orange CMF",
        sombre: [255, 77, 0],
        clair: [224, 62, 0],
    },
    AccentPreset {
        nom: "Blanc Glyph",
        sombre: [242, 244, 248],
        clair: [18, 20, 24],
    },
    AccentPreset {
        nom: "Vert Matrice",
        sombre: [34, 214, 118],
        clair: [16, 148, 76],
    },
    AccentPreset {
        nom: "Cyan Signal",
        sombre: [32, 208, 244],
        clair: [0, 134, 174],
    },
    AccentPreset {
        nom: "Jaune Industriel",
        sombre: [248, 204, 24],
        clair: [184, 136, 0],
    },
];

/// Module de l'interface pouvant recevoir un habillage et une disposition propres dans un thème.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModuleSkin {
    Transport,
    Playlist,
    Egaliseur,
    Compresseur,
    Stereo,
    Tonalite,
    Visualisation,
}

/// Action assignable à un emplacement de bouton dans la disposition déclarative du transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandeTransport {
    Aleatoire,
    Repeter,
    Infos,
    Precedent,
    PlayPause,
    Stop,
    Suivant,
    Ouvrir,
    Muet,
}

/// Architecture de façade du module Transport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispositionTransport {
    #[default]
    Standard,
    MarantzCd70,
    GoldenHifi,
    KinetikPicasso,
    NothingPortrait,
}

/// Configuration déclarative des emplacements de commandes du transport.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DispositionTransportPerso {
    pub mode: DispositionTransport,
    pub commandes_gauche: Vec<CommandeTransport>,
    pub commandes_droite: Vec<CommandeTransport>,
    pub volume_a_gauche: bool,
    pub pan_sous_droite: bool,
    pub ouvrir_a_droite: bool,
    pub ecran_pixel_led: bool,
    pub afficher_deco: bool,
}

impl Default for DispositionTransportPerso {
    fn default() -> Self {
        Self::standard()
    }
}

impl DispositionTransportPerso {
    pub fn standard() -> Self {
        Self {
            mode: DispositionTransport::Standard,
            commandes_gauche: vec![
                CommandeTransport::Precedent,
                CommandeTransport::PlayPause,
                CommandeTransport::Stop,
                CommandeTransport::Suivant,
            ],
            commandes_droite: vec![
                CommandeTransport::Aleatoire,
                CommandeTransport::Repeter,
                CommandeTransport::Infos,
                CommandeTransport::Ouvrir,
            ],
            volume_a_gauche: false,
            pan_sous_droite: false,
            ouvrir_a_droite: false,
            ecran_pixel_led: false,
            afficher_deco: true,
        }
    }

    /// Disposition fidèle à la façade Marantz CD 70 adaptée aux commandes Binamp :
    /// aile gauche guillochée = gros knob Volume ; gauche écran = Aléatoire / Répéter / Infos ;
    /// centre = écran OLED pixel LED ; droite écran = Précédent / Play-Pause / Stop / Suivant + knob Pan ;
    /// aile droite guillochée = gros bouton Ouvrir.
    pub fn marantz_cd70() -> Self {
        Self {
            mode: DispositionTransport::MarantzCd70,
            commandes_gauche: vec![
                CommandeTransport::Aleatoire,
                CommandeTransport::Repeter,
                CommandeTransport::Infos,
            ],
            commandes_droite: vec![
                CommandeTransport::Precedent,
                CommandeTransport::PlayPause,
                CommandeTransport::Stop,
                CommandeTransport::Suivant,
            ],
            volume_a_gauche: true,
            pan_sous_droite: true,
            ouvrir_a_droite: true,
            ecran_pixel_led: true,
            afficher_deco: false,
        }
    }

    /// Disposition Golden Hi-Fi : façade horizontale or champagne cannelé & brossé (Sombre)
    /// ou chrome poli & filets or (Clair), grand potentiomètre radial 24 LED, écran spectre
    /// micro-LED, module noir brossé et pavé de touches dorées biseautées.
    pub fn golden_hifi() -> Self {
        Self {
            mode: DispositionTransport::GoldenHifi,
            commandes_gauche: vec![
                CommandeTransport::Precedent,
                CommandeTransport::PlayPause,
                CommandeTransport::Stop,
                CommandeTransport::Suivant,
                CommandeTransport::Ouvrir,
            ],
            commandes_droite: vec![
                CommandeTransport::Aleatoire,
                CommandeTransport::Repeter,
                CommandeTransport::Infos,
            ],
            volume_a_gauche: true,
            pan_sous_droite: true,
            ouvrir_a_droite: true,
            ecran_pixel_led: true,
            afficher_deco: false,
        }
    }

    /// Disposition éclatée façon Picasso × Okazz : constellation asymétrique autour d'un grand œil-Play central,
    /// collage génératif à gauche et colonne de volume verticale sculpturale en marge droite.
    pub fn kinetik_picasso() -> Self {
        Self {
            mode: DispositionTransport::KinetikPicasso,
            commandes_gauche: vec![
                CommandeTransport::Precedent,
                CommandeTransport::Aleatoire,
                CommandeTransport::Repeter,
            ],
            commandes_droite: vec![
                CommandeTransport::PlayPause,
                CommandeTransport::Suivant,
                CommandeTransport::Stop,
                CommandeTransport::Infos,
                CommandeTransport::Ouvrir,
            ],
            volume_a_gauche: false,
            pan_sous_droite: false,
            ouvrir_a_droite: true,
            ecran_pixel_led: false,
            afficher_deco: true,
        }
    }

    /// Disposition verticale portrait façon Nothing OS : grand lecteur circulaire rouge tournant,
    /// typographie NDot, forme d'onde en matrice de points LED, boutons ronds pixel et sliders en points.
    pub fn nothing_portrait() -> Self {
        Self {
            mode: DispositionTransport::NothingPortrait,
            commandes_gauche: vec![
                CommandeTransport::Precedent,
                CommandeTransport::PlayPause,
                CommandeTransport::Stop,
                CommandeTransport::Suivant,
            ],
            commandes_droite: vec![
                CommandeTransport::Aleatoire,
                CommandeTransport::Repeter,
                CommandeTransport::Infos,
                CommandeTransport::Ouvrir,
            ],
            volume_a_gauche: false,
            pan_sous_droite: false,
            ouvrir_a_droite: true,
            ecran_pixel_led: true,
            afficher_deco: true,
        }
    }
}

/// Habillage du panneau Playlist.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispositionPlaylist {
    #[default]
    Standard,
    MoniteurCrt,
    GoldenHifi,
}

/// Habillage du rack Égaliseur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispositionEq {
    #[default]
    Standard,
    BrikStage,
    GoldenHifi,
}

/// Habillage du rack Compresseur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispositionCompresseur {
    #[default]
    Standard,
    Studio1176,
    GoldenHifi,
}

/// Habillage du rack Imagerie Stéréo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispositionStereo {
    #[default]
    Standard,
    Rack500,
    GoldenHifi,
}

/// Habillage du rack Tonalité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispositionTonalite {
    #[default]
    Standard,
    Rack500,
    GoldenHifi,
}

/// Habillage du cadre de Visualisation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispositionVisu {
    #[default]
    Standard,
    TeleUhd,
    GoldenHifi,
}

/// Déclaration par module des éléments couverts par un thème `.binamptheme`.
/// Tout champ à `None` signifie que le thème ne fournit pas de skin pour ce module :
/// Binamp bascule alors automatiquement sur Binamp Classique pour ce module seul.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModulesTheme {
    pub transport: Option<DispositionTransportPerso>,
    pub playlist: Option<DispositionPlaylist>,
    pub egaliseur: Option<DispositionEq>,
    pub compresseur: Option<DispositionCompresseur>,
    pub stereo: Option<DispositionStereo>,
    pub tonalite: Option<DispositionTonalite>,
    pub visualisation: Option<DispositionVisu>,
}

impl ModulesTheme {
    /// Jeu complet de dispositions correspondant à une famille de thème intégrée.
    pub fn complet_pour_style(style: StyleTheme) -> Self {
        match style {
            StyleTheme::Hifi => Self {
                transport: Some(DispositionTransportPerso::marantz_cd70()),
                playlist: Some(DispositionPlaylist::MoniteurCrt),
                egaliseur: Some(DispositionEq::BrikStage),
                compresseur: Some(DispositionCompresseur::Studio1176),
                stereo: Some(DispositionStereo::Rack500),
                tonalite: Some(DispositionTonalite::Rack500),
                visualisation: Some(DispositionVisu::TeleUhd),
            },
            StyleTheme::GoldenHifi => Self {
                transport: Some(DispositionTransportPerso::golden_hifi()),
                playlist: Some(DispositionPlaylist::GoldenHifi),
                egaliseur: Some(DispositionEq::GoldenHifi),
                compresseur: Some(DispositionCompresseur::GoldenHifi),
                stereo: Some(DispositionStereo::GoldenHifi),
                tonalite: Some(DispositionTonalite::GoldenHifi),
                visualisation: Some(DispositionVisu::GoldenHifi),
            },
            StyleTheme::Kinetik => Self {
                transport: Some(DispositionTransportPerso::kinetik_picasso()),
                playlist: Some(DispositionPlaylist::Standard),
                egaliseur: Some(DispositionEq::Standard),
                compresseur: Some(DispositionCompresseur::Standard),
                stereo: Some(DispositionStereo::Standard),
                tonalite: Some(DispositionTonalite::Standard),
                visualisation: Some(DispositionVisu::Standard),
            },
            StyleTheme::Nothing => Self {
                transport: Some(DispositionTransportPerso::nothing_portrait()),
                playlist: Some(DispositionPlaylist::Standard),
                egaliseur: Some(DispositionEq::Standard),
                compresseur: Some(DispositionCompresseur::Standard),
                stereo: Some(DispositionStereo::Standard),
                tonalite: Some(DispositionTonalite::Standard),
                visualisation: Some(DispositionVisu::Standard),
            },
            StyleTheme::Classique | StyleTheme::Papier => Self {
                transport: Some(DispositionTransportPerso::standard()),
                playlist: Some(DispositionPlaylist::Standard),
                egaliseur: Some(DispositionEq::Standard),
                compresseur: Some(DispositionCompresseur::Standard),
                stereo: Some(DispositionStereo::Standard),
                tonalite: Some(DispositionTonalite::Standard),
                visualisation: Some(DispositionVisu::Standard),
            },
        }
    }

    pub fn couvre(&self, module: ModuleSkin) -> bool {
        match module {
            ModuleSkin::Transport => self.transport.is_some(),
            ModuleSkin::Playlist => self.playlist.is_some(),
            ModuleSkin::Egaliseur => self.egaliseur.is_some(),
            ModuleSkin::Compresseur => self.compresseur.is_some(),
            ModuleSkin::Stereo => self.stereo.is_some(),
            ModuleSkin::Tonalite => self.tonalite.is_some(),
            ModuleSkin::Visualisation => self.visualisation.is_some(),
        }
    }
}

/// Palette complète calculée à partir du style de thème, du mode, de la couleur d'accent et du budget graphique.
#[derive(Clone, Debug)]
pub struct ThemeBinamp {
    pub style: StyleTheme,
    pub mode: ModeTheme,
    pub budget: BudgetGraphique,
    pub accent_sombre: [u8; 3],
    pub accent_clair: [u8; 3],
    pub fond: Couleur,
    pub surface: Couleur,
    pub surface_haute: Couleur,
    pub surface_ecran: Couleur,
    pub bord: Couleur,
    pub bord_fort: Couleur,
    pub texte: Couleur,
    pub texte_secondaire: Couleur,
    pub texte_discret: Couleur,
    pub accent: Couleur,
    pub accent_vif: Couleur,
    pub accent_sombre_fond: Couleur,
    pub bouton_fond: Couleur,
    pub bouton_survol: Couleur,
    pub bouton_texte_survol: Couleur,
    pub grille: Couleur,
    /// Couleur d'ombre portée nette d'imprimerie (utilisée par le thème Papier).
    pub ombre_encre: Couleur,
    /// Rayon nominal des grands panneaux et modales (0 en Classique, arrondi organique en Papier).
    pub rayon_panneau: f32,
    /// Rayon nominal des boutons et cartes (0 en Classique, arrondi proportionnel en Papier).
    pub rayon_bouton: f32,
    /// Intensité globale de l'effet lueur (glow) sur les accents (0.0 = désactivé, 1.0 = fort).
    pub glow_accent: f32,
    /// Modules habillés et dispositions actives (un module à `None` retombe sur Binamp Classique).
    pub modules: ModulesTheme,
    /// Palette extraite de la piste en cours lorsque la décoration `FullTheme` est active.
    pub palette_full_theme: Option<PalettePiste>,
    /// Sous-palette polychrome active lorsque `style == StyleTheme::Kinetik`.
    pub palette_kinetik: PaletteKinetik,
    pub police_sans: String,
    pub police_mono: String,
}

/// Palette chromatique extraite de la jaquette (ou dérivée du titre en repli) pour la décoration `FullTheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PalettePiste {
    /// Teinte ambiante dominante de la jaquette.
    pub dominante: [u8; 3],
    /// Couleur d'accent vive extraite de la jaquette.
    pub accent: [u8; 3],
    /// Teinte secondaire complémentaire ou intermédiaire.
    pub secondaire: [u8; 3],
}

fn rvb_vers_hsl([r, g, b]: [u8; 3]) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d < 1e-5 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min).max(1e-5)
    } else {
        d / (max + min).max(1e-5)
    };
    let mut h = if (max - rf).abs() < 1e-5 {
        (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }
    } else if (max - gf).abs() < 1e-5 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h /= 6.0;
    (h.rem_euclid(1.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn hsl_vers_rvb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let h = h.rem_euclid(1.0);
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    if s < 1e-4 {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return [v, v, v];
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let comp = |mut t: f32| -> u8 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [comp(h + 1.0 / 3.0), comp(h), comp(h - 1.0 / 3.0)]
}

#[inline]
fn canal_lineaire(c: u8) -> f32 {
    let v = c as f32 / 255.0;
    if v <= 0.03928 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Luminance relative WCAG 2.x dans `0.0..=1.0`.
#[inline]
pub fn luminance_relative(c: Couleur) -> f32 {
    0.2126 * canal_lineaire(c.0[0])
        + 0.7152 * canal_lineaire(c.0[1])
        + 0.0722 * canal_lineaire(c.0[2])
}

/// Rapport de contraste WCAG 2.x (`1.0` à `21.0`).
#[inline]
pub fn contraste_wcag(a: Couleur, b: Couleur) -> f32 {
    let la = luminance_relative(a);
    let lb = luminance_relative(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Ajuste la luminosité d'une couleur `(h, s, l)` jusqu'à atteindre un contraste minimal `min_ratio`
/// contre `fond`, en éclaircissant (`vers_clair = true`) ou assombrissant (`vers_clair = false`).
fn ajuster_couleur_contraste(
    h: f32,
    s: f32,
    mut l: f32,
    fond: Couleur,
    min_ratio: f32,
    vers_clair: bool,
) -> Couleur {
    let mut cur_s = s;
    for _ in 0..24 {
        let [r, g, b] = hsl_vers_rvb(h, cur_s, l);
        let c = Couleur([r, g, b, 255]);
        if contraste_wcag(c, fond) >= min_ratio {
            return c;
        }
        if vers_clair {
            l = (l + 0.035).min(0.97);
            if l > 0.85 {
                cur_s *= 0.88;
            }
        } else {
            l = (l - 0.035).max(0.05);
            if l < 0.22 {
                cur_s *= 0.90;
            }
        }
    }
    let [r, g, b] = hsl_vers_rvb(h, cur_s, l);
    Couleur([r, g, b, 255])
}

impl PalettePiste {
    /// Extrait une palette harmonieuse (`dominante`, `accent`, `secondaire`) à partir des 256 échantillons
    /// RGB de la pochette de piste (12 secteurs de teinte pondérés par présence et saturation).
    pub fn depuis_grille_oled(pixels: &[[u8; 3]; 256]) -> Self {
        const SECTEURS: usize = 12;
        let mut poids_dom = [0.0_f32; SECTEURS];
        let mut poids_acc = [0.0_f32; SECTEURS];
        let mut somme_r = [0.0_f32; SECTEURS];
        let mut somme_g = [0.0_f32; SECTEURS];
        let mut somme_b = [0.0_f32; SECTEURS];
        let mut somme_w = [0.0_f32; SECTEURS];

        let mut moy_r = 0.0_f32;
        let mut moy_g = 0.0_f32;
        let mut moy_b = 0.0_f32;

        for &[r, g, b] in pixels {
            moy_r += r as f32;
            moy_g += g as f32;
            moy_b += b as f32;
            let (h, s, l) = rvb_vers_hsl([r, g, b]);
            let sec = ((h * SECTEURS as f32).floor() as usize) % SECTEURS;
            // Éviter le noir pur et le blanc brûlé dans l'estimation de teinte dominante
            let p_luma = 1.0 - (2.0 * l - 1.0).abs().powf(1.8);
            let w_dom = (0.18 + s * 1.45) * (0.25 + 0.75 * p_luma);
            let w_acc = s.powf(1.6) * (0.15 + 0.85 * p_luma);
            poids_dom[sec] += w_dom;
            poids_acc[sec] += w_acc;
            let w_col = w_dom + 0.05;
            somme_r[sec] += r as f32 * w_col;
            somme_g[sec] += g as f32 * w_col;
            somme_b[sec] += b as f32 * w_col;
            somme_w[sec] += w_col;
        }

        let sec_dom = poids_dom
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
            .unwrap_or(0);

        let sec_acc = poids_acc
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
            .unwrap_or(sec_dom);

        // Si le meilleur accent est quasi gris (jaquette monochrome), dériver un accent chaud doux
        let mut sec_sec = (sec_dom + 2) % SECTEURS;
        let mut meilleur_sec = -1.0_f32;
        for s in 0..SECTEURS {
            if s != sec_dom && poids_dom[s] > meilleur_sec {
                meilleur_sec = poids_dom[s];
                sec_sec = s;
            }
        }

        let moyenne_sec = |sec: usize, repli: [u8; 3]| -> [u8; 3] {
            if somme_w[sec] > 0.2 {
                [
                    (somme_r[sec] / somme_w[sec]).round().clamp(0.0, 255.0) as u8,
                    (somme_g[sec] / somme_w[sec]).round().clamp(0.0, 255.0) as u8,
                    (somme_b[sec] / somme_w[sec]).round().clamp(0.0, 255.0) as u8,
                ]
            } else {
                repli
            }
        };

        let repli_moy = [
            (moy_r / 256.0).round().clamp(0.0, 255.0) as u8,
            (moy_g / 256.0).round().clamp(0.0, 255.0) as u8,
            (moy_b / 256.0).round().clamp(0.0, 255.0) as u8,
        ];
        let dominante = moyenne_sec(sec_dom, repli_moy);
        let mut accent = if poids_acc[sec_acc] > 1.2 {
            moyenne_sec(sec_acc, dominante)
        } else {
            let (hd, sd, _) = rvb_vers_hsl(dominante);
            if sd < 0.12 {
                [228, 186, 108]
            } else {
                hsl_vers_rvb((hd + 0.08).rem_euclid(1.0), (sd * 1.35).clamp(0.45, 0.85), 0.62)
            }
        };
        let (ha, sa, la) = rvb_vers_hsl(accent);
        if sa < 0.24 {
            accent = hsl_vers_rvb(ha, 0.42, la.clamp(0.45, 0.70));
        }
        let secondaire = moyenne_sec(sec_sec, dominante);
        Self {
            dominante,
            accent,
            secondaire,
        }
    }

    /// Repli déterministe élégant lorsqu'une piste ne contient pas de pochette embarquée.
    pub fn depuis_cle_texte(cle: &str) -> Self {
        let mut h: u32 = 2166136261;
        for b in cle.bytes() {
            h ^= b as u32;
            h = h.wrapping_mul(16777619);
        }
        let teinte = (h % 360) as f32 / 360.0;
        let dominante = hsl_vers_rvb(teinte, 0.42, 0.34);
        let accent = hsl_vers_rvb((teinte + 0.10).rem_euclid(1.0), 0.78, 0.62);
        let secondaire = hsl_vers_rvb((teinte + 0.88).rem_euclid(1.0), 0.36, 0.44);
        Self {
            dominante,
            accent,
            secondaire,
        }
    }
}

impl Default for ThemeBinamp {
    fn default() -> Self {
        let accent = ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT];
        Self::construire_avec_style(
            StyleTheme::Classique,
            ModeTheme::Sombre,
            BudgetGraphique::Equilibre,
            accent.sombre,
            accent.clair,
        )
    }
}

impl ThemeBinamp {
    pub fn construire(
        mode: ModeTheme,
        budget: BudgetGraphique,
        accent_sombre: [u8; 3],
        accent_clair: [u8; 3],
    ) -> Self {
        Self::construire_avec_style(
            StyleTheme::Classique,
            mode,
            budget,
            accent_sombre,
            accent_clair,
        )
    }

    pub fn construire_avec_style(
        style: StyleTheme,
        mode: ModeTheme,
        budget: BudgetGraphique,
        accent_sombre: [u8; 3],
        accent_clair: [u8; 3],
    ) -> Self {
        let [ar, ag, ab] = match mode {
            ModeTheme::Sombre => accent_sombre,
            ModeTheme::Clair => accent_clair,
        };
        let accent = Couleur([ar, ag, ab, 255]);
        let accent_vif = match mode {
            ModeTheme::Sombre => Couleur([
                ar.saturating_add(28),
                ag.saturating_add(34),
                ab.saturating_add(34),
                255,
            ]),
            ModeTheme::Clair => Couleur([
                ar.saturating_sub(20),
                ag.saturating_sub(10),
                ab.saturating_sub(10),
                255,
            ]),
        };

        let luma_accent = 0.299 * ar as f32 + 0.587 * ag as f32 + 0.114 * ab as f32;

        if style == StyleTheme::Nothing {
            let texte_sur_accent = if luma_accent > 160.0 {
                Couleur([10, 11, 14, 255])
            } else {
                Couleur([255, 255, 255, 255])
            };
            return match mode {
                ModeTheme::Sombre => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Noir OLED pur + boîtier graphite industriel Nothing OS
                    fond: Couleur([8, 9, 11, 255]),
                    surface: Couleur([20, 21, 24, 255]),
                    surface_haute: Couleur([29, 31, 36, 255]),
                    surface_ecran: Couleur([6, 7, 9, 255]),
                    bord: Couleur([46, 49, 56, 255]),
                    bord_fort: Couleur([82, 86, 96, 255]),
                    texte: Couleur([246, 247, 249, 255]),
                    texte_secondaire: Couleur([168, 172, 180, 255]),
                    texte_discret: Couleur([104, 108, 117, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([20, 21, 24, 255]), accent, 0.22),
                    bouton_fond: Couleur([26, 28, 33, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([38, 41, 48, 255]),
                    ombre_encre: Couleur([0, 0, 0, 150]),
                    rayon_panneau: 18.0,
                    rayon_bouton: 12.0,
                    glow_accent: 0.0,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
                ModeTheme::Clair => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Gris mat laboratoire Nothing + blanc pur industriel + contraste encre noir net
                    fond: Couleur([234, 236, 239, 255]),
                    surface: Couleur([247, 248, 250, 255]),
                    surface_haute: Couleur([223, 227, 233, 255]),
                    surface_ecran: Couleur([226, 229, 235, 255]),
                    bord: Couleur([184, 189, 199, 255]),
                    bord_fort: Couleur([20, 21, 24, 255]),
                    texte: Couleur([13, 14, 17, 255]),
                    texte_secondaire: Couleur([72, 76, 84, 255]),
                    texte_discret: Couleur([122, 127, 138, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([247, 248, 250, 255]), accent, 0.16),
                    bouton_fond: Couleur([235, 238, 243, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([198, 202, 210, 255]),
                    ombre_encre: Couleur([13, 14, 17, 48]),
                    rayon_panneau: 18.0,
                    rayon_bouton: 12.0,
                    glow_accent: 0.0,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
            };
        }

        if style == StyleTheme::Kinetik {
            return Self::construire_kinetik(
                PaletteKinetik::PopGalerie,
                mode,
                budget,
                accent_sombre,
                accent_clair,
            );
        }

        if style == StyleTheme::GoldenHifi {
            let texte_sur_accent = if luma_accent > 148.0 {
                Couleur([22, 18, 10, 255])
            } else {
                Couleur([252, 248, 238, 255])
            };
            return match mode {
                ModeTheme::Sombre => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Bleu-nuit studio profond faisant rayonner le châssis or champagne cannelé
                    fond: Couleur([8, 22, 42, 255]),
                    surface: Couleur([17, 25, 38, 255]),
                    surface_haute: Couleur([28, 36, 52, 255]),
                    surface_ecran: Couleur([6, 8, 12, 255]),
                    bord: Couleur([116, 98, 66, 255]),
                    bord_fort: Couleur([214, 186, 128, 255]),
                    texte: Couleur([246, 238, 222, 255]),
                    texte_secondaire: Couleur([186, 174, 150, 255]),
                    texte_discret: Couleur([126, 118, 102, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([24, 30, 42, 255]), accent, 0.24),
                    bouton_fond: Couleur([30, 36, 48, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([44, 52, 68, 255]),
                    ombre_encre: Couleur([2, 6, 14, 175]),
                    rayon_panneau: 6.0,
                    rayon_bouton: 3.5,
                    glow_accent: 0.42,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
                ModeTheme::Clair => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Argent-azur clair aux filets d'or poli (déclinaison Chrome & Or)
                    fond: Couleur([216, 223, 234, 255]),
                    surface: Couleur([232, 237, 245, 255]),
                    surface_haute: Couleur([242, 246, 252, 255]),
                    surface_ecran: Couleur([7, 9, 13, 255]),
                    bord: Couleur([174, 152, 108, 255]),
                    bord_fort: Couleur([154, 122, 62, 255]),
                    texte: Couleur([22, 26, 36, 255]),
                    texte_secondaire: Couleur([64, 72, 88, 255]),
                    texte_discret: Couleur([104, 112, 128, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([232, 237, 245, 255]), accent, 0.18),
                    bouton_fond: Couleur([222, 229, 240, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([192, 200, 214, 255]),
                    ombre_encre: Couleur([14, 18, 28, 52]),
                    rayon_panneau: 6.0,
                    rayon_bouton: 3.5,
                    glow_accent: 0.36,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
            };
        }

        if style == StyleTheme::Hifi {
            let texte_sur_accent = if luma_accent > 152.0 {
                Couleur([14, 16, 20, 255])
            } else {
                Couleur([246, 248, 252, 255])
            };
            return match mode {
                ModeTheme::Sombre => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Fond noir profond de meuble hi-fi faisant ressortir les façades anodisées
                    fond: Couleur([8, 9, 12, 255]),
                    surface: Couleur([22, 25, 31, 255]),
                    surface_haute: Couleur([34, 38, 46, 255]),
                    surface_ecran: Couleur([5, 6, 9, 255]),
                    bord: Couleur([56, 62, 74, 255]),
                    bord_fort: Couleur([92, 100, 116, 255]),
                    texte: Couleur([236, 240, 246, 255]),
                    texte_secondaire: Couleur([166, 173, 186, 255]),
                    texte_discret: Couleur([112, 120, 134, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([26, 30, 38, 255]), accent, 0.24),
                    bouton_fond: Couleur([46, 51, 61, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([48, 53, 64, 255]),
                    ombre_encre: Couleur([0, 0, 0, 155]),
                    rayon_panneau: 4.5,
                    rayon_bouton: 3.0,
                    glow_accent: 0.30,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
                ModeTheme::Clair => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Fond chaud pierre / sable clair mettant en valeur l'aluminium satiné argenté
                    fond: Couleur([223, 215, 200, 255]),
                    surface: Couleur([232, 225, 212, 255]),
                    surface_haute: Couleur([241, 236, 226, 255]),
                    surface_ecran: Couleur([9, 11, 15, 255]),
                    bord: Couleur([178, 169, 154, 255]),
                    bord_fort: Couleur([130, 122, 108, 255]),
                    texte: Couleur([24, 28, 35, 255]),
                    texte_secondaire: Couleur([70, 76, 86, 255]),
                    texte_discret: Couleur([108, 114, 126, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([224, 228, 234, 255]), accent, 0.20),
                    bouton_fond: Couleur([222, 226, 232, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([174, 180, 190, 255]),
                    ombre_encre: Couleur([20, 24, 32, 76]),
                    rayon_panneau: 4.5,
                    rayon_bouton: 3.0,
                    glow_accent: 0.26,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
            };
        }

        if style == StyleTheme::Papier {
            // Encre contrastée AA sur toute teinte d'accent (encre anthracite ou craie crème)
            let texte_sur_accent = if luma_accent > 152.0 {
                Couleur([34, 31, 27, 255])
            } else {
                Couleur([248, 244, 232, 255])
            };
            return match mode {
                ModeTheme::Clair => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Papeterie réaliste Jour : sous-main vergé chaud + feuilles de calepin ivoire coupées net à 90°
                    fond: Couleur([236, 229, 213, 255]),
                    surface: Couleur([247, 243, 233, 255]),
                    surface_haute: Couleur([252, 249, 241, 255]),
                    surface_ecran: Couleur([232, 223, 204, 255]),
                    bord: Couleur([182, 169, 146, 255]),
                    bord_fort: Couleur([92, 84, 72, 255]),
                    texte: Couleur([34, 31, 27, 255]),
                    texte_secondaire: Couleur([86, 79, 70, 255]),
                    texte_discret: Couleur([126, 118, 104, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([247, 243, 233, 255]), accent, 0.16),
                    bouton_fond: Couleur([250, 246, 236, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([208, 198, 178, 255]),
                    ombre_encre: Couleur([34, 29, 22, 54]),
                    rayon_panneau: 0.0,
                    rayon_bouton: 0.0,
                    glow_accent: 0.0,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
                ModeTheme::Sombre => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Papeterie réaliste Nuit : papier noir Canson mat + feuille carbone & craie/graphite clair
                    fond: Couleur([28, 27, 25, 255]),
                    surface: Couleur([38, 36, 33, 255]),
                    surface_haute: Couleur([48, 46, 42, 255]),
                    surface_ecran: Couleur([23, 22, 20, 255]),
                    bord: Couleur([74, 70, 63, 255]),
                    bord_fort: Couleur([138, 131, 118, 255]),
                    texte: Couleur([242, 236, 218, 255]),
                    texte_secondaire: Couleur([182, 175, 160, 255]),
                    texte_discret: Couleur([128, 122, 110, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([38, 36, 33, 255]), accent, 0.22),
                    bouton_fond: Couleur([46, 44, 40, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([56, 53, 48, 255]),
                    ombre_encre: Couleur([8, 7, 6, 152]),
                    rayon_panneau: 0.0,
                    rayon_bouton: 0.0,
                    glow_accent: 0.0,
                    modules: ModulesTheme::complet_pour_style(style),
                    palette_full_theme: None,
                    palette_kinetik: PaletteKinetik::default(),
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
            };
        }

        let texte_sur_accent = if luma_accent > 155.0 {
            Couleur([10, 11, 13, 255])
        } else {
            Couleur([248, 248, 248, 255])
        };

        match mode {
            ModeTheme::Sombre => Self {
                style,
                mode,
                budget,
                accent_sombre,
                accent_clair,
                fond: Couleur([12, 13, 16, 255]),
                surface: Couleur([16, 18, 22, 255]),
                surface_haute: Couleur([21, 24, 29, 255]),
                surface_ecran: Couleur([8, 9, 12, 255]),
                bord: Couleur([34, 38, 46, 255]),
                bord_fort: Couleur([56, 62, 74, 255]),
                texte: Couleur([236, 238, 242, 255]),
                texte_secondaire: Couleur([154, 160, 172, 255]),
                texte_discret: Couleur([96, 102, 114, 255]),
                accent,
                accent_vif,
                accent_sombre_fond: Couleur([
                    (ar as f32 * 0.22) as u8,
                    (ag as f32 * 0.22) as u8,
                    (ab as f32 * 0.22) as u8,
                    255,
                ]),
                bouton_fond: Couleur([22, 25, 30, 255]),
                bouton_survol: accent,
                bouton_texte_survol: texte_sur_accent,
                grille: Couleur([26, 29, 36, 255]),
                ombre_encre: Couleur([0, 0, 0, 110]),
                rayon_panneau: 0.0,
                rayon_bouton: 0.0,
                glow_accent: 0.55,
                modules: ModulesTheme::complet_pour_style(style),
                palette_full_theme: None,
                palette_kinetik: PaletteKinetik::default(),
                police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                police_mono: "DejaVu Sans Mono, monospace".into(),
            },
            ModeTheme::Clair => Self {
                style,
                mode,
                budget,
                accent_sombre,
                accent_clair,
                // Papier pierre/sable mat légèrement teinté : reposant, jamais blanc pur éblouissant
                fond: Couleur([210, 206, 198, 255]),
                surface: Couleur([201, 197, 189, 255]),
                surface_haute: Couleur([191, 187, 178, 255]),
                surface_ecran: Couleur([218, 214, 206, 255]),
                bord: Couleur([164, 160, 152, 255]),
                bord_fort: Couleur([124, 120, 112, 255]),
                texte: Couleur([22, 24, 28, 255]),
                texte_secondaire: Couleur([68, 70, 76, 255]),
                texte_discret: Couleur([108, 110, 116, 255]),
                accent,
                accent_vif,
                accent_sombre_fond: Couleur([
                    ((ar as f32 * 0.16) + 182.0).min(235.0) as u8,
                    ((ag as f32 * 0.16) + 178.0).min(232.0) as u8,
                    ((ab as f32 * 0.16) + 172.0).min(228.0) as u8,
                    255,
                ]),
                bouton_fond: Couleur([193, 189, 180, 255]),
                bouton_survol: accent,
                bouton_texte_survol: texte_sur_accent,
                grille: Couleur([178, 174, 166, 255]),
                ombre_encre: Couleur([22, 24, 28, 60]),
                rayon_panneau: 0.0,
                rayon_bouton: 0.0,
                glow_accent: 0.55,
                modules: ModulesTheme::complet_pour_style(style),
                palette_full_theme: None,
                palette_kinetik: PaletteKinetik::default(),
                police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                police_mono: "DejaVu Sans Mono, monospace".into(),
            },
        }
    }

    /// Calcule un rayon de coin proportionné à la boîte : toujours 0 en `Binamp Classique` ;
    /// en `Hifi`, fins chanfreins CNC précis (3 à 5 px) ;
    /// en `Papier`, boutons/onglets en pilule complète (façon Timplanning) et grands panneaux généreusement arrondis.
    #[inline]
    pub fn rayon_boite(&self, l: f32, h: f32, base: f32) -> f32 {
        if matches!(self.style, StyleTheme::Classique | StyleTheme::Papier) || base <= 0.0 {
            return 0.0;
        }
        let min_dim = l.min(h).max(0.0);
        if self.style == StyleTheme::Hifi {
            return base.min(5.0).min(min_dim * 0.28);
        }
        if min_dim <= 34.0 && base >= 7.0 {
            return min_dim * 0.5;
        }
        base.min(min_dim * 0.44)
    }

    pub fn appliquer_preset(&mut self, idx: usize) {
        let accents = self.style.accents();
        let p = accents[idx % accents.len()];
        *self = Self::construire_avec_style(
            self.style,
            self.mode,
            self.budget,
            p.sombre,
            p.clair,
        )
        .avec_glow(self.glow_accent);
    }

    /// Construit le thème **Kinétik** pour la sous-palette choisie (`PopGalerie`, `NeonShibuya`, `CubisteGouache`).
    pub fn construire_kinetik(
        palette_kinetik: PaletteKinetik,
        mode: ModeTheme,
        budget: BudgetGraphique,
        accent_sombre: [u8; 3],
        accent_clair: [u8; 3],
    ) -> Self {
        let [ar, ag, ab] = match mode {
            ModeTheme::Sombre => accent_sombre,
            ModeTheme::Clair => accent_clair,
        };
        let accent = Couleur([ar, ag, ab, 255]);
        let accent_vif = match mode {
            ModeTheme::Sombre => Couleur([
                ar.saturating_add(24),
                ag.saturating_add(24),
                ab.saturating_add(24),
                255,
            ]),
            ModeTheme::Clair => Couleur([
                ar.saturating_sub(18),
                ag.saturating_sub(18),
                ab.saturating_sub(18),
                255,
            ]),
        };
        let luma_accent = 0.299 * ar as f32 + 0.587 * ag as f32 + 0.114 * ab as f32;
        let texte_sur_accent = if luma_accent > 142.0 {
            Couleur([16, 17, 22, 255])
        } else {
            Couleur([252, 250, 246, 255])
        };

        let (fond, surface, surface_haute, surface_ecran, bord, bord_fort, texte, texte_sec, texte_disc, grille, ombre) =
            match (palette_kinetik, mode) {
                (PaletteKinetik::PopGalerie, ModeTheme::Sombre) => (
                    Couleur([17, 18, 24, 255]),
                    Couleur([26, 28, 38, 255]),
                    Couleur([36, 39, 52, 255]),
                    Couleur([12, 13, 19, 255]),
                    Couleur([78, 82, 98, 255]),
                    Couleur([238, 234, 224, 255]),
                    Couleur([246, 243, 234, 255]),
                    Couleur([186, 184, 178, 255]),
                    Couleur([126, 128, 138, 255]),
                    Couleur([46, 50, 66, 255]),
                    Couleur([4, 5, 10, 225]),
                ),
                (PaletteKinetik::PopGalerie, ModeTheme::Clair) => (
                    Couleur([245, 239, 226, 255]),
                    Couleur([254, 251, 243, 255]),
                    Couleur([236, 229, 214, 255]),
                    Couleur([250, 246, 236, 255]),
                    Couleur([36, 36, 44, 255]),
                    Couleur([18, 18, 24, 255]),
                    Couleur([18, 18, 24, 255]),
                    Couleur([62, 62, 72, 255]),
                    Couleur([104, 102, 110, 255]),
                    Couleur([210, 202, 186, 255]),
                    Couleur([18, 18, 24, 220]),
                ),
                (PaletteKinetik::NeonShibuya, ModeTheme::Sombre) => (
                    Couleur([14, 13, 32, 255]),
                    Couleur([24, 22, 52, 255]),
                    Couleur([36, 33, 72, 255]),
                    Couleur([10, 9, 24, 255]),
                    Couleur([84, 78, 138, 255]),
                    Couleur([244, 244, 255, 255]),
                    Couleur([248, 248, 255, 255]),
                    Couleur([182, 182, 216, 255]),
                    Couleur([122, 122, 162, 255]),
                    Couleur([46, 42, 86, 255]),
                    Couleur([5, 4, 16, 235]),
                ),
                (PaletteKinetik::NeonShibuya, ModeTheme::Clair) => (
                    Couleur([242, 245, 255, 255]),
                    Couleur([255, 255, 255, 255]),
                    Couleur([228, 233, 250, 255]),
                    Couleur([248, 250, 255, 255]),
                    Couleur([34, 28, 72, 255]),
                    Couleur([20, 16, 48, 255]),
                    Couleur([20, 16, 48, 255]),
                    Couleur([64, 58, 102, 255]),
                    Couleur([108, 104, 146, 255]),
                    Couleur([204, 210, 238, 255]),
                    Couleur([20, 16, 48, 220]),
                ),
                (PaletteKinetik::CubisteGouache, ModeTheme::Sombre) => (
                    Couleur([24, 23, 21, 255]),
                    Couleur([36, 34, 31, 255]),
                    Couleur([48, 45, 41, 255]),
                    Couleur([18, 17, 15, 255]),
                    Couleur([92, 86, 78, 255]),
                    Couleur([236, 226, 208, 255]),
                    Couleur([242, 234, 220, 255]),
                    Couleur([184, 174, 158, 255]),
                    Couleur([130, 122, 110, 255]),
                    Couleur([58, 54, 48, 255]),
                    Couleur([8, 7, 6, 230]),
                ),
                (PaletteKinetik::CubisteGouache, ModeTheme::Clair) => (
                    Couleur([238, 230, 214, 255]),
                    Couleur([248, 243, 232, 255]),
                    Couleur([226, 218, 200, 255]),
                    Couleur([244, 238, 226, 255]),
                    Couleur([48, 42, 38, 255]),
                    Couleur([28, 24, 22, 255]),
                    Couleur([28, 24, 22, 255]),
                    Couleur([78, 70, 64, 255]),
                    Couleur([118, 108, 98, 255]),
                    Couleur([202, 192, 174, 255]),
                    Couleur([28, 24, 22, 210]),
                ),
            };

        Self {
            style: StyleTheme::Kinetik,
            mode,
            budget,
            accent_sombre,
            accent_clair,
            fond,
            surface,
            surface_haute,
            surface_ecran,
            bord,
            bord_fort,
            texte,
            texte_secondaire: texte_sec,
            texte_discret: texte_disc,
            accent,
            accent_vif,
            accent_sombre_fond: melanger(surface_haute, accent, 0.28),
            bouton_fond: surface_haute,
            bouton_survol: accent,
            bouton_texte_survol: texte_sur_accent,
            grille,
            ombre_encre: ombre,
            rayon_panneau: 16.0,
            rayon_bouton: 12.0,
            glow_accent: 0.0,
            modules: ModulesTheme::complet_pour_style(StyleTheme::Kinetik),
            palette_full_theme: None,
            palette_kinetik,
            police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
            police_mono: "DejaVu Sans Mono, monospace".into(),
        }
    }

    /// Applique une sous-palette `PaletteKinetik` si ce thème est `StyleTheme::Kinetik`.
    pub fn avec_palette_kinetik(&self, pal: PaletteKinetik) -> Self {
        if self.style != StyleTheme::Kinetik {
            let mut t = self.clone();
            t.palette_kinetik = pal;
            return t;
        }
        let mut t = Self::construire_kinetik(
            pal,
            self.mode,
            self.budget,
            self.accent_sombre,
            self.accent_clair,
        )
        .avec_glow(self.glow_accent);
        t.modules = self.modules.clone();
        if let Some(pft) = self.palette_full_theme {
            t = t.appliquer_full_theme(pft);
        }
        t
    }

    /// Quatre couleurs franches du thème Kinétik (harmonisées avec la jaquette en mode `FullTheme`).
    pub fn couleurs_kinetik(&self) -> [Couleur; 4] {
        if let Some(pal) = self.palette_full_theme {
            let (ha, sa, _) = rvb_vers_hsl(pal.accent);
            let (hs, ss, _) = rvb_vers_hsl(pal.secondaire);
            let (hd, sd, _) = rvb_vers_hsl(pal.dominante);
            let lum = if self.mode == ModeTheme::Clair { 0.48 } else { 0.58 };
            let c1 = {
                let [r, g, b] = hsl_vers_rvb(ha, sa.clamp(0.58, 0.92), lum);
                Couleur([r, g, b, 255])
            };
            let c2 = {
                let [r, g, b] = hsl_vers_rvb((ha + 135.0) % 360.0, ss.clamp(0.55, 0.88), lum);
                Couleur([r, g, b, 255])
            };
            let c3 = {
                let [r, g, b] = hsl_vers_rvb(hs, ss.clamp(0.52, 0.88), lum);
                Couleur([r, g, b, 255])
            };
            let c4 = {
                let [r, g, b] = hsl_vers_rvb((hd + 225.0) % 360.0, sd.clamp(0.48, 0.85), lum);
                Couleur([r, g, b, 255])
            };
            return [c1, c2, c3, c4];
        }
        self.palette_kinetik.quatuor(self.mode)
    }

    pub fn avec_mode(&self, mode: ModeTheme) -> Self {
        let mut t = Self::construire_avec_style(
            self.style,
            mode,
            self.budget,
            self.accent_sombre,
            self.accent_clair,
        )
        .avec_glow(self.glow_accent);
        if self.style == StyleTheme::Kinetik {
            t = t.avec_palette_kinetik(self.palette_kinetik);
        }
        t.modules = self.modules.clone();
        if let Some(pal) = self.palette_full_theme {
            t = t.appliquer_full_theme(pal);
        }
        t
    }

    /// Indique si la décoration `FullTheme` (habillage intégral aux couleurs de la piste) est active.
    #[inline]
    pub fn full_theme_actif(&self) -> bool {
        self.palette_full_theme.is_some()
    }

    /// Teinte à appliquer aux sprites de façade matérielle (Marantz, 1176, BrikStage, Rack 500) :
    /// neutre opaque en mode normal, anodisée aux couleurs de la piste et légèrement ouverte en `FullTheme`.
    #[inline]
    pub fn teinte_sprite_facade(&self) -> Couleur {
        let Some(pal) = self.palette_full_theme else {
            return Couleur([255, 255, 255, 255]);
        };
        let (hd, sd, _) = rvb_vers_hsl(pal.dominante);
        let teinte = if self.mode == ModeTheme::Clair {
            let [r, g, b] = hsl_vers_rvb(hd, (sd * 0.55).clamp(0.14, 0.42), 0.86);
            Couleur([r, g, b, 224])
        } else {
            let [r, g, b] = hsl_vers_rvb(hd, (sd * 0.65).clamp(0.18, 0.52), 0.72);
            Couleur([r, g, b, 218])
        };
        teinte
    }

    /// Teinte à appliquer aux boutons / potentiomètres PBR en `FullTheme` (opaque et assortie).
    #[inline]
    pub fn teinte_sprite_controle(&self) -> Couleur {
        let Some(pal) = self.palette_full_theme else {
            return Couleur([255, 255, 255, 255]);
        };
        let (hd, sd, _) = rvb_vers_hsl(pal.dominante);
        let [r, g, b] = hsl_vers_rvb(
            hd,
            (sd * 0.42).clamp(0.10, 0.34),
            if self.mode == ModeTheme::Clair { 0.92 } else { 0.84 },
        );
        Couleur([r, g, b, 255])
    }

    /// Repeint intégralement la palette du thème aux couleurs de la piste (`FullTheme`) tout en
    /// conservant strictement la famille (`style`), le mode (`Sombre`/`Clair`), la disposition
    /// (`modules`), les rayons/déformations (`rayon_panneau`, `rayon_bouton`), la lueur et les polices.
    /// Les rapports de contraste WCAG sont vérifiés pour chaque texte, bouton et accent.
    pub fn appliquer_full_theme(&self, pal: PalettePiste) -> Self {
        let mut t = self.clone();
        t.palette_full_theme = Some(pal);

        let (h_dom, s_dom, _) = rvb_vers_hsl(pal.dominante);
        let (h_acc, s_acc, _) = rvb_vers_hsl(pal.accent);
        let (h_sec, s_sec, _) = rvb_vers_hsl(pal.secondaire);

        // Construire les deux variantes d'accent (sombre et clair) pour le spectrogramme et les survols
        let s_acc_eff = s_acc.clamp(0.48, 0.90);
        let acc_s_rvb = hsl_vers_rvb(h_acc, s_acc_eff, 0.64);
        let acc_c_rvb = hsl_vers_rvb(h_acc, s_acc_eff.min(0.84), 0.38);

        let est_hifi = t.style == StyleTheme::Hifi;
        let est_papier = t.style == StyleTheme::Papier;

        match t.mode {
            ModeTheme::Sombre => {
                let s_bg = (s_dom * 0.62).clamp(0.14, 0.44);
                let s_surf = (s_dom * 0.56).clamp(0.14, 0.40);
                let s_bord = (s_sec * 0.48).clamp(0.14, 0.36);

                let [fr, fg, fb] = hsl_vers_rvb(h_dom, s_bg, if est_papier { 0.14 } else { 0.08 });
                let [sr, sg, sb] = hsl_vers_rvb(h_dom, s_surf, if est_papier { 0.18 } else { 0.13 });
                let [hr, hg, hb] = hsl_vers_rvb(h_dom, s_surf, if est_papier { 0.23 } else { 0.18 });
                let [er, eg, eb] = hsl_vers_rvb(h_dom, (s_bg * 0.8).clamp(0.10, 0.35), 0.05);
                let [br, bg, bb] = hsl_vers_rvb(h_dom, s_surf, if est_papier { 0.26 } else { 0.21 });
                let [bdr, bdg, bdb] = hsl_vers_rvb(h_sec, s_bord, 0.32);
                let [bfr, bfg, bfb] = hsl_vers_rvb(h_sec, (s_bord * 1.15).min(0.48), 0.48);
                let [gr, gg, gb] = hsl_vers_rvb(h_dom, s_surf * 0.85, 0.24);

                t.fond = Couleur([fr, fg, fb, 255]);
                t.surface = Couleur([sr, sg, sb, 255]);
                t.surface_haute = Couleur([hr, hg, hb, 255]);
                t.surface_ecran = Couleur([er, eg, eb, 255]);
                t.bouton_fond = Couleur([br, bg, bb, 255]);
                t.bord = Couleur([bdr, bdg, bdb, 255]);
                t.bord_fort = Couleur([bfr, bfg, bfb, 255]);
                t.grille = Couleur([gr, gg, gb, 255]);

                // Accent ajusté pour un contraste garanti >= 4.5 sur surface & bouton_fond
                let acc = ajuster_couleur_contraste(h_acc, s_acc_eff, 0.64, t.bouton_fond, 4.5, true);
                t.accent = acc;
                t.accent_sombre = [acc.0[0], acc.0[1], acc.0[2]];
                t.accent_clair = acc_c_rvb;
                t.accent_vif = Couleur([
                    acc.0[0].saturating_add(26),
                    acc.0[1].saturating_add(30),
                    acc.0[2].saturating_add(30),
                    255,
                ]);
                t.accent_sombre_fond = melanger(t.surface_haute, t.accent, 0.28);

                // Textes légèrement teintés vers la jaquette mais à fort contraste WCAG
                t.texte = ajuster_couleur_contraste(h_dom, 0.16, 0.94, t.bouton_fond, 8.5, true);
                t.texte_secondaire =
                    ajuster_couleur_contraste(h_dom, 0.20, 0.77, t.surface, 5.2, true);
                t.texte_discret =
                    ajuster_couleur_contraste(h_dom, 0.18, 0.62, t.surface, 3.6, true);
                t.ombre_encre = Couleur([
                    (fr as f32 * 0.25) as u8,
                    (fg as f32 * 0.25) as u8,
                    (fb as f32 * 0.25) as u8,
                    if est_papier { 145 } else { 130 },
                ]);
            }
            ModeTheme::Clair => {
                let s_bg = (s_dom * 0.36).clamp(0.10, 0.28);
                let s_surf = (s_dom * 0.32).clamp(0.08, 0.25);
                let s_bord = (s_sec * 0.34).clamp(0.10, 0.28);

                let [fr, fg, fb] = hsl_vers_rvb(h_dom, s_bg, if est_papier { 0.92 } else { 0.87 });
                let [sr, sg, sb] = hsl_vers_rvb(h_dom, s_surf, if est_papier { 0.88 } else { 0.83 });
                let [hr, hg, hb] = hsl_vers_rvb(h_dom, s_surf * 0.85, if est_papier { 0.95 } else { 0.91 });
                let [er, eg, eb] = if est_hifi {
                    hsl_vers_rvb(h_dom, (s_dom * 0.45).clamp(0.12, 0.34), 0.06)
                } else {
                    hsl_vers_rvb(h_dom, s_surf, 0.80)
                };
                let [br, bg, bb] = hsl_vers_rvb(h_dom, s_surf * 0.90, if est_papier { 0.94 } else { 0.89 });
                let [bdr, bdg, bdb] = hsl_vers_rvb(h_sec, s_bord, 0.64);
                let [bfr, bfg, bfb] = hsl_vers_rvb(h_sec, (s_bord * 1.15).min(0.42), 0.44);
                let [gr, gg, gb] = hsl_vers_rvb(h_dom, s_surf, 0.74);

                t.fond = Couleur([fr, fg, fb, 255]);
                t.surface = Couleur([sr, sg, sb, 255]);
                t.surface_haute = Couleur([hr, hg, hb, 255]);
                t.surface_ecran = Couleur([er, eg, eb, 255]);
                t.bouton_fond = Couleur([br, bg, bb, 255]);
                t.bord = Couleur([bdr, bdg, bdb, 255]);
                t.bord_fort = Couleur([bfr, bfg, bfb, 255]);
                t.grille = Couleur([gr, gg, gb, 255]);

                let acc = ajuster_couleur_contraste(h_acc, s_acc_eff.min(0.84), 0.38, t.surface, 4.5, false);
                t.accent = acc;
                t.accent_sombre = acc_s_rvb;
                t.accent_clair = [acc.0[0], acc.0[1], acc.0[2]];
                t.accent_vif = Couleur([
                    acc.0[0].saturating_sub(18),
                    acc.0[1].saturating_sub(10),
                    acc.0[2].saturating_sub(10),
                    255,
                ]);
                t.accent_sombre_fond = melanger(t.surface_haute, t.accent, 0.22);

                t.texte = ajuster_couleur_contraste(h_dom, 0.22, 0.13, t.surface, 8.5, false);
                t.texte_secondaire =
                    ajuster_couleur_contraste(h_dom, 0.20, 0.29, t.surface, 5.2, false);
                t.texte_discret =
                    ajuster_couleur_contraste(h_dom, 0.18, 0.41, t.surface, 3.6, false);
                t.ombre_encre = Couleur([
                    (t.texte.0[0] as f32 * 0.85) as u8,
                    (t.texte.0[1] as f32 * 0.85) as u8,
                    (t.texte.0[2] as f32 * 0.85) as u8,
                    if est_papier { 54 } else { 66 },
                ]);
            }
        }

        t.bouton_survol = t.accent;
        let noir_teinte = Couleur([12, 13, 16, 255]);
        let blanc_teinte = Couleur([248, 249, 252, 255]);
        t.bouton_texte_survol = if contraste_wcag(noir_teinte, t.accent)
            >= contraste_wcag(blanc_teinte, t.accent)
        {
            noir_teinte
        } else {
            blanc_teinte
        };

        t
    }

    /// Résout le thème effectif pour un module précis :
    /// si le thème actif est incomplet et ne couvre pas ce module, bascule automatiquement
    /// sur Binamp Classique (même mode clair/sombre et budget) pour garantir un rendu complet.
    pub fn pour_module(&self, module: ModuleSkin) -> Self {
        if self.modules.couvre(module) {
            self.clone()
        } else {
            let def = ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT];
            let base = Self::construire_avec_style(
                StyleTheme::Classique,
                self.mode,
                self.budget,
                def.sombre,
                def.clair,
            );
            if let Some(pal) = self.palette_full_theme {
                base.appliquer_full_theme(pal)
            } else {
                base
            }
        }
    }

    /// Retourne la disposition active du transport (repli Standard si non définie).
    pub fn disposition_transport(&self) -> DispositionTransportPerso {
        self.modules
            .transport
            .clone()
            .unwrap_or_else(DispositionTransportPerso::standard)
    }

    /// Retourne la disposition active de la playlist (repli Standard si non définie).
    pub fn disposition_playlist(&self) -> DispositionPlaylist {
        self.modules.playlist.unwrap_or_default()
    }

    /// Retourne la disposition active de l'égaliseur (repli Standard si non définie).
    pub fn disposition_eq(&self) -> DispositionEq {
        self.modules.egaliseur.unwrap_or_default()
    }

    /// Retourne la disposition active du compresseur (repli Standard si non définie).
    pub fn disposition_compresseur(&self) -> DispositionCompresseur {
        self.modules.compresseur.unwrap_or_default()
    }

    /// Retourne la disposition active de l'imagerie stéréo (repli Standard si non définie).
    pub fn disposition_stereo(&self) -> DispositionStereo {
        self.modules.stereo.unwrap_or_default()
    }

    /// Retourne la disposition active de la tonalité (repli Standard si non définie).
    pub fn disposition_tonalite(&self) -> DispositionTonalite {
        self.modules.tonalite.unwrap_or_default()
    }

    /// Retourne la disposition active de la visualisation (repli Standard si non définie).
    pub fn disposition_visu(&self) -> DispositionVisu {
        self.modules.visualisation.unwrap_or_default()
    }

    pub fn avec_budget(&self, budget: BudgetGraphique) -> Self {
        Self::construire_avec_style(
            self.style,
            self.mode,
            budget,
            self.accent_sombre,
            self.accent_clair,
        )
        .avec_glow(self.glow_accent)
    }

    pub fn avec_glow(mut self, glow: f32) -> Self {
        self.glow_accent = if matches!(self.style, StyleTheme::Papier | StyleTheme::Nothing) {
            0.0
        } else {
            glow.clamp(0.0, 1.0)
        };
        self
    }

    /// Calcule la couleur RGBA d'un niveau de spectrogramme `v` dans `0..=1`,
    /// dérivée de la couleur d'accent (noir profond -> nuance sombre fine -> accent pur -> pic incandescent).
    #[inline]
    pub fn couleur_spectro(&self, v: f32) -> [u8; 4] {
        // Courbe gamma pour garder des silences profonds et des crêtes chirurgicales
        let x = v.clamp(0.0, 1.0).powf(1.45);
        let [ar, ag, ab] = self.accent_sombre;
        let af = [ar as f32, ag as f32, ab as f32];
        if x < 0.08 {
            let t = x / 0.08;
            [
                (8.0 + t * 8.0) as u8,
                (9.0 + t * 8.0) as u8,
                (12.0 + t * 10.0) as u8,
                255,
            ]
        } else if x < 0.52 {
            let t = (x - 0.08) / 0.44;
            let k = t * t * 0.78 + t * 0.22;
            [
                (16.0 + k * af[0] * 0.58) as u8,
                (17.0 + k * af[1] * 0.42) as u8,
                (22.0 + k * af[2] * 0.42) as u8,
                255,
            ]
        } else if x < 0.86 {
            let t = (x - 0.52) / 0.34;
            [
                (af[0] * (0.58 + 0.42 * t)).min(255.0) as u8,
                (af[1] * (0.42 + 0.58 * t) + t * 18.0).min(255.0) as u8,
                (af[2] * (0.42 + 0.58 * t) + t * 10.0).min(255.0) as u8,
                255,
            ]
        } else {
            let t = (x - 0.86) / 0.14;
            [
                (af[0] + (255.0 - af[0]) * t).min(255.0) as u8,
                (af[1] + (248.0 - af[1]) * t).min(255.0) as u8,
                (af[2] + (240.0 - af[2]) * t).min(255.0) as u8,
                255,
            ]
        }
    }
}

/// Extension standard des fichiers de thèmes partageables de Binamp.
pub const EXTENSION_THEME: &str = "binamptheme";

/// Version courante du schéma JSON contenu dans un fichier `.binamptheme`.
pub const VERSION_SCHEMA_THEME: u32 = 2;

/// Palette d'un climat (sombre ou clair) sérialisée dans un fichier `.binamptheme`.
/// Les couleurs s'écrivent `#RRGGBB` ou `#RRGGBBAA` dans le fichier échangeable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteClimatTheme {
    pub fond: String,
    pub surface: String,
    pub surface_haute: String,
    pub surface_ecran: String,
    pub bord: String,
    pub bord_fort: String,
    pub texte: String,
    pub texte_secondaire: String,
    pub texte_discret: String,
    pub bouton_fond: String,
    pub grille: String,
    #[serde(default)]
    pub ombre_encre: Option<String>,
}

/// Couleur d'accent nommée dans un fichier `.binamptheme` (variantes sombre et clair).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccentThemePerso {
    pub nom: String,
    pub sombre: String,
    pub clair: String,
}

impl AccentThemePerso {
    pub fn rvb_sombre(&self) -> [u8; 3] {
        let c = Couleur::hex(&self.sombre).0;
        [c[0], c[1], c[2]]
    }

    pub fn rvb_clair(&self) -> [u8; 3] {
        let c = Couleur::hex(&self.clair).0;
        [c[0], c[1], c[2]]
    }
}

fn version_theme_defaut() -> u32 {
    VERSION_SCHEMA_THEME
}

/// Format de fichier indépendant `.binamptheme` (JSON ouvert) que les utilisateurs
/// peuvent créer, importer, exporter et s'échanger.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FichierTheme {
    #[serde(default = "version_theme_defaut")]
    pub version: u32,
    pub nom: String,
    #[serde(default)]
    pub auteur: String,
    /// Date de création ou révision du thème (format libre, recommandé JJ/MM/AAAA), stockée dans le fichier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    /// Version propre du thème (distincte de `version`, le schéma du format).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version_theme: String,
    /// Licence déclarée localement par l'auteur (ex. MIT, CC BY-SA 4.0).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub licence: String,
    #[serde(default)]
    pub description: String,
    /// Note détaillée de l'auteur (inspirations, conseils d'usage, crédits), 100 % locale au fichier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note_auteur: String,
    /// Étiquettes / mots-clés locaux stockés dans le fichier pour l'affichage en liste.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub etiquettes: Vec<String>,
    #[serde(default)]
    pub style: StyleTheme,
    #[serde(default)]
    pub mode_defaut: ModeTheme,
    #[serde(default)]
    pub rayon_panneau: f32,
    #[serde(default)]
    pub rayon_bouton: f32,
    #[serde(default)]
    pub lueur: f32,
    /// Intensité du grain papier (0.0 à 1.0, utilisé par les thèmes de style Papier).
    #[serde(default)]
    pub grain_papier: Option<f32>,
    /// Finition de la cassette audio (utilisée par les thèmes de style Papier).
    #[serde(default)]
    pub style_cassette: Option<StyleCassette>,
    /// Dispositions par module (v2). Si `None` (anciens fichiers v1), tous les modules héritent
    /// du `style` du thème. Si `Some(m)`, tout module laissé à `None` retombe sur Binamp Classique.
    #[serde(default)]
    pub modules: Option<ModulesTheme>,
    pub sombre: PaletteClimatTheme,
    pub clair: PaletteClimatTheme,
    #[serde(default)]
    pub accents: Vec<AccentThemePerso>,
    /// Médias déclaratifs embarqués dans un paquet ZIP v3 (fond, 9-slice, calques illustrés/animés, sprites).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medias: Option<MediasPaquet>,
}

fn formater_couleur_hex(c: Couleur) -> String {
    let [r, g, b, a] = c.0;
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

fn formater_rvb_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn palette_depuis_theme(t: &ThemeBinamp) -> PaletteClimatTheme {
    PaletteClimatTheme {
        fond: formater_couleur_hex(t.fond),
        surface: formater_couleur_hex(t.surface),
        surface_haute: formater_couleur_hex(t.surface_haute),
        surface_ecran: formater_couleur_hex(t.surface_ecran),
        bord: formater_couleur_hex(t.bord),
        bord_fort: formater_couleur_hex(t.bord_fort),
        texte: formater_couleur_hex(t.texte),
        texte_secondaire: formater_couleur_hex(t.texte_secondaire),
        texte_discret: formater_couleur_hex(t.texte_discret),
        bouton_fond: formater_couleur_hex(t.bouton_fond),
        grille: formater_couleur_hex(t.grille),
        ombre_encre: Some(formater_couleur_hex(t.ombre_encre)),
    }
}

impl FichierTheme {
    /// Construit le `.binamptheme` officiel correspondant à l'un des deux thèmes intégrés.
    pub fn depuis_style(style: StyleTheme) -> Self {
        let def = style.accent_defaut();
        let sombre_t = ThemeBinamp::construire_avec_style(
            style,
            ModeTheme::Sombre,
            BudgetGraphique::Equilibre,
            def.sombre,
            def.clair,
        );
        let clair_t = ThemeBinamp::construire_avec_style(
            style,
            ModeTheme::Clair,
            BudgetGraphique::Equilibre,
            def.sombre,
            def.clair,
        );
        let accents = style
            .accents()
            .iter()
            .map(|p| AccentThemePerso {
                nom: p.nom.to_string(),
                sombre: formater_rvb_hex(p.sombre),
                clair: formater_rvb_hex(p.clair),
            })
            .collect();
        let (description, date, version_theme, licence, note_auteur, etiquettes) = match style {
            StyleTheme::Classique => (
                "Minimalisme technique à angles droits, châssis biseautés et lueur d'accent.",
                "01/12/2026",
                "1.0",
                "Intégré Binamp",
                "Socle de référence de Binamp : lisibilité immédiate, angles vifs, codes monospace et repères lumineux inspirés des instruments de mesure. Tout paquet incomplet retombe proprement sur ce socle.",
                vec!["minimalisme", "sombre", "technique", "disque"],
            ),
            StyleTheme::Papier => (
                "Papeterie réaliste à angles francs : feuilles vergées, réglures de calepin, Post-it photo, grain d'encre/crayon et carte perforée en accordéon.",
                "17/12/2026",
                "2.0",
                "Intégré Binamp",
                "Ambiance de papeterie fine sans aucun bord arrondi : pâte coton et relief vélin/toilé, calepin ligné, encarts sur vrais Post-it photographiques, grain d'encre d'imprimerie et crayon à papier, et carte musicale perforée se dépliant en accordéon Z.",
                vec!["papier", "papeterie", "calepin", "post-it", "carte-perforée"],
            ),
            StyleTheme::Hifi => (
                "Hyper-réalisme matériel en aluminium brossé anodisé, visserie discrète, faders motorisés et écran OLED.",
                "05/12/2026",
                "1.0",
                "Intégré Binamp",
                "Hommage aux chaînes hi-fi et racks studio : façade métallique brossée, afficheur pixel LED, égaliseur graphique motorisé, compresseur type 1176 et tranches série 500.",
                vec!["hi-fi", "studio", "métal", "oled"],
            ),
            StyleTheme::GoldenHifi => (
                "Façade or champagne cannelé et brossé (Sombre) ou chrome poli aux filets d'or (Clair), grand knob 24 LED, spectre chaud et faders dorés.",
                "16/12/2026",
                "1.0",
                "Intégré Binamp",
                "Chaîne hi-fi dorée champagne inspirée de l'esthétique Winamp de luxe : aile gauche cannelée avec grand potentiomètre radial lumineux, écran spectral micro-LED ambre/menthe, module noir brossé, égaliseur à faders 3D dorés et playlist en verre fumé.",
                vec!["golden", "hi-fi", "or", "chrome", "champagne"],
            ),
            StyleTheme::Kinetik => (
                "Collage géométrique animé inspiré d'Okazz et du cubisme : œil-Play central, volume vertical et 3 palettes pop.",
                "07/12/2026",
                "1.0",
                "Intégré Binamp",
                "Thème cinétique et utilitaire à contre-pied du matériel classique : boutons en constellation autour d'un œil-Play réactif, colonne de volume sculpturale en marge, collage génératif animé et trois palettes (Pop Galerie, Néon Shibuya, Cubiste Gouache).",
                vec!["cinétique", "cubiste", "pop", "animé"],
            ),
            StyleTheme::Nothing => (
                "Design industriel Nothing OS en mode portrait : lecteur circulaire rouge tournant, police NDot et matrice de points LED.",
                "10/12/2026",
                "1.0",
                "Intégré Binamp",
                "Inspiré de l'esthétique matérielle et logicielle Nothing OS : châssis vertical portrait, disque rouge signature en rotation avec couronne LED, police matricielle à points ronds, icônes pixel et curseurs segmentés en points.",
                vec!["nothing", "portrait", "pixel", "industriel", "rouge"],
            ),
        };
        Self {
            version: VERSION_SCHEMA_THEME,
            nom: style.nom().to_string(),
            auteur: "Binamp".to_string(),
            date: date.to_string(),
            version_theme: version_theme.to_string(),
            licence: licence.to_string(),
            description: description.to_string(),
            note_auteur: note_auteur.to_string(),
            etiquettes: etiquettes.into_iter().map(String::from).collect(),
            style,
            mode_defaut: style.mode_defaut(),
            rayon_panneau: sombre_t.rayon_panneau,
            rayon_bouton: sombre_t.rayon_bouton,
            lueur: sombre_t.glow_accent,
            grain_papier: (style == StyleTheme::Papier).then_some(0.82),
            style_cassette: (style == StyleTheme::Papier).then_some(StyleCassette::CremeVintage),
            modules: Some(ModulesTheme::complet_pour_style(style)),
            sombre: palette_depuis_theme(&sombre_t),
            clair: palette_depuis_theme(&clair_t),
            accents,
            medias: None,
        }
    }

    pub fn depuis_json(json: &str) -> Result<Self, String> {
        let mut f: Self = serde_json::from_str(json)
            .map_err(|e| format!("Fichier .binamptheme invalide : {e}"))?;
        f.nom = f.nom.trim().to_string();
        if f.nom.is_empty() {
            return Err("Le theme doit definir un nom non vide.".into());
        }
        f.rayon_panneau = f.rayon_panneau.clamp(0.0, 32.0);
        f.rayon_bouton = f.rayon_bouton.clamp(0.0, 24.0);
        f.lueur = f.lueur.clamp(0.0, 1.0);
        if f.accents.is_empty() {
            f.accents = f
                .style
                .accents()
                .iter()
                .map(|p| AccentThemePerso {
                    nom: p.nom.to_string(),
                    sombre: formater_rvb_hex(p.sombre),
                    clair: formater_rvb_hex(p.clair),
                })
                .collect();
        }
        Ok(f)
    }

    pub fn depuis_octets(octets: &[u8]) -> Result<(Self, RessourcesPaquet), String> {
        let (json, res) = deballer_paquet(octets, &["theme.json", "manifest.json"])?;
        let f = Self::depuis_json(&json)?;
        Ok((f, res))
    }

    pub fn vers_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Serialisation .binamptheme impossible : {e}"))
    }

    pub fn accent_defaut_rvb(&self) -> ([u8; 3], [u8; 3]) {
        if let Some(a) = self.accents.first() {
            (a.rvb_sombre(), a.rvb_clair())
        } else {
            let p = self.style.accent_defaut();
            (p.sombre, p.clair)
        }
    }

    /// Instancie un `ThemeBinamp` complet à partir de ce fichier `.binamptheme`.
    pub fn construire_theme(
        &self,
        mode: ModeTheme,
        budget: BudgetGraphique,
        accent_sombre: [u8; 3],
        accent_clair: [u8; 3],
        glow_utilisateur: f32,
    ) -> ThemeBinamp {
        let mut t = ThemeBinamp::construire_avec_style(
            self.style,
            mode,
            budget,
            accent_sombre,
            accent_clair,
        );
        let pal = match mode {
            ModeTheme::Sombre => &self.sombre,
            ModeTheme::Clair => &self.clair,
        };
        t.fond = Couleur::hex(&pal.fond);
        t.surface = Couleur::hex(&pal.surface);
        t.surface_haute = Couleur::hex(&pal.surface_haute);
        t.surface_ecran = Couleur::hex(&pal.surface_ecran);
        t.bord = Couleur::hex(&pal.bord);
        t.bord_fort = Couleur::hex(&pal.bord_fort);
        t.texte = Couleur::hex(&pal.texte);
        t.texte_secondaire = Couleur::hex(&pal.texte_secondaire);
        t.texte_discret = Couleur::hex(&pal.texte_discret);
        t.bouton_fond = Couleur::hex(&pal.bouton_fond);
        t.grille = Couleur::hex(&pal.grille);
        if let Some(ref omb) = pal.ombre_encre {
            t.ombre_encre = Couleur::hex(omb);
        }
        t.accent_sombre_fond = melanger(
            t.surface_haute,
            t.accent,
            if mode == ModeTheme::Clair { 0.16 } else { 0.24 },
        );
        t.rayon_panneau = self.rayon_panneau.clamp(0.0, 32.0);
        t.rayon_bouton = self.rayon_bouton.clamp(0.0, 24.0);
        t.glow_accent = if matches!(self.style, StyleTheme::Papier | StyleTheme::Nothing)
            && self.lueur <= 0.01
        {
            0.0
        } else {
            glow_utilisateur.clamp(0.0, 1.0)
        };
        t.modules = self
            .modules
            .clone()
            .unwrap_or_else(|| ModulesTheme::complet_pour_style(self.style));
        t
    }
}

/// Mélange linéaire entre deux couleurs sRGB.
#[inline]
pub fn melanger(a: Couleur, b: Couleur, t: f32) -> Couleur {
    let t = t.clamp(0.0, 1.0);
    let u = 1.0 - t;
    Couleur([
        (a.0[0] as f32 * u + b.0[0] as f32 * t).round() as u8,
        (a.0[1] as f32 * u + b.0[1] as f32 * t).round() as u8,
        (a.0[2] as f32 * u + b.0[2] as f32 * t).round() as u8,
        (a.0[3] as f32 * u + b.0[3] as f32 * t).round() as u8,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_papier_jour_et_nuit_sans_lueur_et_angles_francs() {
        let p = StyleTheme::Papier.accent_defaut();
        let jour = ThemeBinamp::construire_avec_style(
            StyleTheme::Papier,
            ModeTheme::Clair,
            BudgetGraphique::Equilibre,
            p.sombre,
            p.clair,
        )
        .avec_glow(0.8);
        assert_eq!(jour.style, StyleTheme::Papier);
        assert_eq!(jour.glow_accent, 0.0);
        assert_eq!(jour.rayon_panneau, 0.0);
        assert_eq!(jour.rayon_bouton, 0.0);
        assert_eq!(jour.rayon_boite(16.0, 16.0, 18.0), 0.0);
        assert_eq!(jour.fond, Couleur([236, 229, 213, 255]));
        assert_eq!(jour.texte, Couleur([34, 31, 27, 255]));

        let nuit = jour.avec_mode(ModeTheme::Sombre);
        assert_eq!(nuit.style, StyleTheme::Papier);
        assert_eq!(nuit.glow_accent, 0.0);
        assert_eq!(nuit.rayon_panneau, 0.0);
        assert_eq!(nuit.fond, Couleur([28, 27, 25, 255]));
        assert_eq!(nuit.texte, Couleur([242, 236, 218, 255]));
    }

    #[test]
    fn theme_classique_angles_droits_et_lueur() {
        let cls = ThemeBinamp::default();
        assert_eq!(cls.style, StyleTheme::Classique);
        assert_eq!(cls.rayon_boite(200.0, 80.0, 10.0), 0.0);
        assert!(cls.glow_accent > 0.0);
    }

    #[test]
    fn fichier_binamptheme_aller_retour_json_et_construction() {
        let f = FichierTheme::depuis_style(StyleTheme::Papier);
        let json = f.vers_json().expect("serialisation .binamptheme");
        let relu = FichierTheme::depuis_json(&json).expect("lecture .binamptheme");
        assert_eq!(relu.nom, "Papier");
        assert_eq!(relu.style, StyleTheme::Papier);
        assert_eq!(relu.accents.len(), 6);
        let (a_s, a_c) = relu.accent_defaut_rvb();
        let t = relu.construire_theme(ModeTheme::Clair, BudgetGraphique::Equilibre, a_s, a_c, 0.5);
        assert_eq!(t.fond, Couleur([236, 229, 213, 255]));
        assert_eq!(t.glow_accent, 0.0);
        assert_eq!(t.rayon_panneau, 0.0);
    }

    #[test]
    fn theme_incomplet_repli_vers_binamp_classique_et_compat_v1() {
        // Thème v2 qui ne skinne que le Transport (Marantz) et le Compresseur (1176)
        let json_partiel = r##"{
            "version": 2,
            "nom": "Hybride Studio",
            "style": "Hifi",
            "mode_defaut": "Sombre",
            "rayon_panneau": 4.0,
            "rayon_bouton": 3.0,
            "lueur": 0.25,
            "modules": {
                "transport": {
                    "mode": "MarantzCd70",
                    "commandes_gauche": ["Infos", "Aleatoire", "Repeter"],
                    "commandes_droite": ["Precedent", "PlayPause", "Stop", "Suivant"],
                    "volume_a_gauche": true,
                    "pan_sous_droite": true,
                    "ouvrir_a_droite": true,
                    "ecran_pixel_led": true,
                    "afficher_deco": false
                },
                "compresseur": "Studio1176"
            },
            "sombre": {
                "fond": "#181B21", "surface": "#22262E", "surface_haute": "#2E333D",
                "surface_ecran": "#080A0E", "bord": "#444A56", "bord_fort": "#687080",
                "texte": "#ECF0F6", "texte_secondaire": "#A6ADBA", "texte_discret": "#707886",
                "bouton_fond": "#2E333D", "grille": "#303540"
            },
            "clair": {
                "fond": "#C6CCD4", "surface": "#D4D9E0", "surface_haute": "#E2E6EC",
                "surface_ecran": "#0B0D11", "bord": "#969DA8", "bord_fort": "#6A717E",
                "texte": "#181C23", "texte_secondaire": "#464C56", "texte_discret": "#6C727E",
                "bouton_fond": "#DEE2E8", "grille": "#AEB4BE"
            }
        }"##;
        let f = FichierTheme::depuis_json(json_partiel).expect("lecture v2 partiel");
        let (a_s, a_c) = f.accent_defaut_rvb();
        let t = f.construire_theme(ModeTheme::Sombre, BudgetGraphique::Equilibre, a_s, a_c, 0.3);

        // Les modules définis gardent le style Hifi et l'ordre personnalisé des commandes
        let t_tr = t.pour_module(ModuleSkin::Transport);
        assert_eq!(t_tr.style, StyleTheme::Hifi);
        assert_eq!(
            t_tr.disposition_transport().commandes_gauche,
            vec![
                CommandeTransport::Infos,
                CommandeTransport::Aleatoire,
                CommandeTransport::Repeter
            ]
        );
        assert_eq!(
            t.pour_module(ModuleSkin::Compresseur).disposition_compresseur(),
            DispositionCompresseur::Studio1176
        );

        // Les modules absents basculent automatiquement sur Binamp Classique
        let t_pl = t.pour_module(ModuleSkin::Playlist);
        assert_eq!(t_pl.style, StyleTheme::Classique);
        assert_eq!(t_pl.disposition_playlist(), DispositionPlaylist::Standard);
        assert_eq!(t.pour_module(ModuleSkin::Tonalite).style, StyleTheme::Classique);
        assert_eq!(t.pour_module(ModuleSkin::Egaliseur).style, StyleTheme::Classique);
    }

    #[test]
    fn full_theme_preserve_disposition_et_garantit_contraste_wcag() {
        // Test sur 3 jaquettes très différentes : bleu vif sombre, jaune lumineux, quasi monochrome
        let cas = [
            [[22_u8, 68, 210]; 256],
            [[248_u8, 224, 72]; 256],
            [[34_u8, 35, 36]; 256],
        ];
        for grille in cas {
            let pal = PalettePiste::depuis_grille_oled(&grille);
            for style in StyleTheme::TOUS {
                for mode in [ModeTheme::Sombre, ModeTheme::Clair] {
                    let def = style.accent_defaut();
                    let base = ThemeBinamp::construire_avec_style(
                        style,
                        mode,
                        BudgetGraphique::Equilibre,
                        def.sombre,
                        def.clair,
                    );
                    let ft = base.appliquer_full_theme(pal);
                    assert!(ft.full_theme_actif());
                    // Disposition, arrondis, lueur et style strictement préservés
                    assert_eq!(ft.style, base.style);
                    assert_eq!(ft.mode, base.mode);
                    assert_eq!(ft.rayon_panneau, base.rayon_panneau);
                    assert_eq!(ft.rayon_bouton, base.rayon_bouton);
                    assert_eq!(ft.glow_accent, base.glow_accent);
                    assert_eq!(ft.modules, base.modules);
                    // Contraste WCAG garanti partout
                    assert!(
                        contraste_wcag(ft.texte, ft.surface) >= 7.0,
                        "texte/surface trop faible sur {style:?} {mode:?}"
                    );
                    assert!(
                        contraste_wcag(ft.texte, ft.bouton_fond) >= 6.0,
                        "texte/bouton trop faible sur {style:?} {mode:?}"
                    );
                    assert!(
                        contraste_wcag(ft.accent, ft.surface) >= 4.2,
                        "accent/surface trop faible sur {style:?} {mode:?}"
                    );
                    assert!(
                        contraste_wcag(ft.bouton_texte_survol, ft.accent) >= 4.5,
                        "texte_survol/accent trop faible sur {style:?} {mode:?}"
                    );
                }
            }
        }
    }
}
