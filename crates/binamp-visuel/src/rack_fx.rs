//! Panneau FX studio modulaire :
//! - Vide par défaut à l'ouverture avec un gros bouton `+` pour ajouter des racks.
//! - Quatre appareils physiques 19" reconnaissables (oreilles de rack, vis de fixation,
//!   façades anodisées distinctes) :
//!   1. **Égaliseur** : console graphique 5 / 10 / 20 bandes (noir mat)
//!   2. **Compresseur** : dynamique classique style Pro Tools Dyn3 + presets dont Vulf (acier bleuté)
//!   3. **Imagerie Stéréo** : largeur Mid/Side, Mono Graves, Espace & Goniomètre (titane/bronze)
//!   4. **Tonalité** : note fondamentale instantanée (YIN) + tonalité globale & chromagramme (ébène OLED)

use crate::dessin::{
    bouton_texte, cadre, cadre_theme, ligne, lueur_rect, rect, rect_theme, texte, texte_centre,
    Zone,
};
use crate::effets::{
    clic_rack_effets, peindre_corps_compresseur, peindre_corps_spatial, CurseurEffetActif,
    GeometrieEffets,
};
use crate::eq::{
    clic_egaliseur, peindre_egaliseur_interne, ActionEq, CurseurEqActif, GeometrieEq,
};
use crate::hifi_pbr::JeuSpritesHifi;
use crate::kinetik::{couleur_volet_kinetik, encre_contour_kinetik};
use crate::metal::{peindre_corps_bouton_hifi, peindre_vis_hifi};
use crate::papier::{peindre_postit_photo, JeuTexturesPapier};
use crate::theme::{ModeTheme, ModuleSkin, StyleTheme, ThemeBinamp};
use crate::tonalite::{peindre_corps_tonalite, GeometrieTonalite};
use binamp_audio::{ReglageEffets, ReglageEq, TrameAnalyse};
use serde::{Deserialize, Serialize};
use toile::{Couleur, Disque, Image, Melange, Toile};

/// Identifiant stable d'un rack du panneau FX.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RackFxId {
    Egaliseur,
    Compresseur,
    Spatial,
    Tonalite,
}

impl RackFxId {
    pub const TOUS: [Self; 4] = [
        Self::Egaliseur,
        Self::Compresseur,
        Self::Spatial,
        Self::Tonalite,
    ];

    pub fn etiquette_courte(self) -> &'static str {
        match self {
            Self::Egaliseur => "EQ",
            Self::Compresseur => "COMPRESSEUR",
            Self::Spatial => "STÉRÉO",
            Self::Tonalite => "TONALITÉ",
        }
    }

    pub fn nom_complet(self) -> &'static str {
        match self {
            Self::Egaliseur => "ÉGALISEUR",
            Self::Compresseur => "COMPRESSEUR",
            Self::Spatial => "IMAGERIE STÉRÉO",
            Self::Tonalite => "TONALITÉ",
        }
    }

    pub fn description_courte(self) -> &'static str {
        match self {
            Self::Egaliseur => "Console graphique 5 / 10 / 20 bandes",
            Self::Compresseur => "Dynamique studio Pro Tools · preset Vulf",
            Self::Spatial => "Largeur, Mono Graves & Goniomètre",
            Self::Tonalite => "Note fondamentale & tonalité du morceau",
        }
    }

    pub fn titre_rack(self, nb_bandes_eq: usize) -> String {
        match self {
            Self::Egaliseur => format!("ÉGALISEUR {nb_bandes_eq}B"),
            Self::Compresseur => "COMPRESSEUR".to_string(),
            Self::Spatial => "IMAGERIE STÉRÉO".to_string(),
            Self::Tonalite => "TONALITÉ".to_string(),
        }
    }

    pub fn est_traitement_audio(self) -> bool {
        !matches!(self, Self::Tonalite)
    }

    #[inline]
    fn indice(self) -> usize {
        match self {
            Self::Egaliseur => 0,
            Self::Compresseur => 1,
            Self::Spatial => 2,
            Self::Tonalite => 3,
        }
    }
}

/// Mode d'affichage d'un rack dans le panneau FX.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AffichageRackFx {
    Visible,
    Masque,
    Detache,
}

/// État persistant de visibilité et de zoom des racks du panneau FX.
/// Par défaut, tous les racks sont masqués afin que le panneau s'ouvre vide avec un gros bouton `+`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EtatRacksFx {
    pub egaliseur: AffichageRackFx,
    pub compresseur: AffichageRackFx,
    pub spatial: AffichageRackFx,
    pub tonalite: AffichageRackFx,
    pub zoom: Option<RackFxId>,
}

impl Default for EtatRacksFx {
    fn default() -> Self {
        Self {
            egaliseur: AffichageRackFx::Masque,
            compresseur: AffichageRackFx::Masque,
            spatial: AffichageRackFx::Masque,
            tonalite: AffichageRackFx::Masque,
            zoom: None,
        }
    }
}

impl EtatRacksFx {
    pub fn affichage(&self, id: RackFxId) -> AffichageRackFx {
        match id {
            RackFxId::Egaliseur => self.egaliseur,
            RackFxId::Compresseur => self.compresseur,
            RackFxId::Spatial => self.spatial,
            RackFxId::Tonalite => self.tonalite,
        }
    }

    pub fn definir_affichage(&mut self, id: RackFxId, a: AffichageRackFx) {
        match id {
            RackFxId::Egaliseur => self.egaliseur = a,
            RackFxId::Compresseur => self.compresseur = a,
            RackFxId::Spatial => self.spatial = a,
            RackFxId::Tonalite => self.tonalite = a,
        }
        if a != AffichageRackFx::Visible && self.zoom == Some(id) {
            self.zoom = None;
        }
    }

    pub fn basculer_visible(&mut self, id: RackFxId) {
        if let Some(z) = self.zoom {
            if z != id {
                self.zoom = None;
                self.definir_affichage(id, AffichageRackFx::Visible);
                return;
            }
        }
        match self.affichage(id) {
            AffichageRackFx::Visible => self.definir_affichage(id, AffichageRackFx::Masque),
            AffichageRackFx::Masque | AffichageRackFx::Detache => {
                self.definir_affichage(id, AffichageRackFx::Visible);
            }
        }
    }

    pub fn basculer_zoom(&mut self, id: RackFxId) {
        if self.zoom == Some(id) {
            self.zoom = None;
        } else {
            self.definir_affichage(id, AffichageRackFx::Visible);
            self.zoom = Some(id);
        }
    }

    pub fn visibles_dans_panneau(&self) -> Vec<RackFxId> {
        RackFxId::TOUS
            .into_iter()
            .filter(|&id| self.affichage(id) == AffichageRackFx::Visible)
            .collect()
    }
}

/// Zones interactives de l'en-tête d'un rack.
#[derive(Clone, Copy, Debug, Default)]
pub struct GeometrieEnteteRack {
    pub on_off: Zone,
    pub zoom: Zone,
    pub separer: Zone,
    pub masquer: Zone,
}

/// Géométrie complète calculée lors de la peinture du panneau FX.
#[derive(Clone, Debug)]
pub struct GeometriePanneauFx {
    pub bouton_ajouter: Zone,
    pub bouton_fermer_selecteur: Zone,
    pub cartes_ajout: [(Zone, RackFxId); 4],
    pub puces: [(Zone, RackFxId); 4],
    pub bouton_dezoom: Zone,
    pub entetes: [(RackFxId, GeometrieEnteteRack); 4],
    pub eq: GeometrieEq,
    pub effets: GeometrieEffets,
    pub tonalite: GeometrieTonalite,
}

impl Default for GeometriePanneauFx {
    fn default() -> Self {
        Self {
            bouton_ajouter: Zone::default(),
            bouton_fermer_selecteur: Zone::default(),
            cartes_ajout: [
                (Zone::default(), RackFxId::Egaliseur),
                (Zone::default(), RackFxId::Compresseur),
                (Zone::default(), RackFxId::Spatial),
                (Zone::default(), RackFxId::Tonalite),
            ],
            puces: [
                (Zone::default(), RackFxId::Egaliseur),
                (Zone::default(), RackFxId::Compresseur),
                (Zone::default(), RackFxId::Spatial),
                (Zone::default(), RackFxId::Tonalite),
            ],
            bouton_dezoom: Zone::default(),
            entetes: [
                (RackFxId::Egaliseur, GeometrieEnteteRack::default()),
                (RackFxId::Compresseur, GeometrieEnteteRack::default()),
                (RackFxId::Spatial, GeometrieEnteteRack::default()),
                (RackFxId::Tonalite, GeometrieEnteteRack::default()),
            ],
            eq: GeometrieEq::default(),
            effets: GeometrieEffets::default(),
            tonalite: GeometrieTonalite::default(),
        }
    }
}

/// Géométrie calculée lors de la peinture d'un rack FX isolé dans sa fenêtre fille.
#[derive(Clone, Debug, Default)]
pub struct GeometrieRackSeul {
    pub entete: GeometrieEnteteRack,
    pub eq: GeometrieEq,
    pub effets: GeometrieEffets,
    pub tonalite: GeometrieTonalite,
}

/// Résultat d'un clic dans le panneau FX ou dans un rack détaché.
#[derive(Clone, Debug)]
pub enum ActionPanneauFx {
    Aucune,
    OuvrirSelecteur,
    FermerSelecteur,
    AjouterRack(RackFxId),
    BasculerPuce(RackFxId),
    BasculerAudio(RackFxId),
    Zoomer(RackFxId),
    Dezoomer,
    Separer(RackFxId),
    Masquer(RackFxId),
    RazTonalite,
    Eq(ActionEq, Option<CurseurEqActif>),
    Effets(ReglageEffets, Option<CurseurEffetActif>),
}

#[inline]
fn audio_actif(id: RackFxId, eq: &ReglageEq, effets: &ReglageEffets) -> bool {
    match id {
        RackFxId::Egaliseur => eq.actif,
        RackFxId::Compresseur => effets.compresseur.actif,
        RackFxId::Spatial => effets.spatial.actif,
        RackFxId::Tonalite => true,
    }
}

/// Palette matérielle propre à chaque appareil physique de studio (façade anodisée, bordure,
/// bande de sérigraphie et accent de machine).
struct PaletteRackStudio {
    facade: Couleur,
    oreille: Couleur,
    bord: Couleur,
    accent: Couleur,
    entete: Couleur,
}

fn palette_rack(id: RackFxId, theme: &ThemeBinamp) -> PaletteRackStudio {
    let clair = theme.mode == ModeTheme::Clair;
    if theme.style == StyleTheme::GoldenHifi {
        return match id {
            RackFxId::Egaliseur => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([222, 230, 242, 255]),
                        oreille: Couleur([204, 214, 230, 255]),
                        bord: Couleur([174, 142, 76, 255]),
                        accent: theme.accent,
                        entete: Couleur([212, 222, 238, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([15, 24, 38, 255]),
                        oreille: Couleur([10, 17, 29, 255]),
                        bord: Couleur([166, 136, 78, 255]),
                        accent: theme.accent,
                        entete: Couleur([20, 31, 49, 255]),
                    }
                }
            }
            RackFxId::Compresseur => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([220, 228, 240, 255]),
                        oreille: Couleur([202, 212, 228, 255]),
                        bord: Couleur([176, 140, 68, 255]),
                        accent: Couleur([192, 118, 24, 255]),
                        entete: Couleur([210, 220, 236, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([16, 25, 40, 255]),
                        oreille: Couleur([11, 18, 30, 255]),
                        bord: Couleur([178, 144, 78, 255]),
                        accent: Couleur([252, 178, 68, 255]),
                        entete: Couleur([22, 33, 52, 255]),
                    }
                }
            }
            RackFxId::Spatial => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([224, 231, 242, 255]),
                        oreille: Couleur([206, 215, 230, 255]),
                        bord: Couleur([168, 140, 82, 255]),
                        accent: Couleur([34, 148, 108, 255]),
                        entete: Couleur([214, 223, 238, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([15, 24, 39, 255]),
                        oreille: Couleur([10, 17, 28, 255]),
                        bord: Couleur([164, 138, 84, 255]),
                        accent: Couleur([114, 234, 178, 255]),
                        entete: Couleur([21, 32, 50, 255]),
                    }
                }
            }
            RackFxId::Tonalite => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([221, 229, 241, 255]),
                        oreille: Couleur([203, 213, 229, 255]),
                        bord: Couleur([172, 140, 74, 255]),
                        accent: Couleur([184, 132, 42, 255]),
                        entete: Couleur([211, 221, 237, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([14, 23, 37, 255]),
                        oreille: Couleur([9, 16, 27, 255]),
                        bord: Couleur([172, 142, 82, 255]),
                        accent: Couleur([248, 212, 118, 255]),
                        entete: Couleur([20, 30, 48, 255]),
                    }
                }
            }
        };
    }
    if theme.style == StyleTheme::Hifi {
        return match id {
            RackFxId::Egaliseur => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([210, 215, 223, 255]),
                        oreille: Couleur([188, 194, 204, 255]),
                        bord: Couleur([128, 136, 148, 255]),
                        accent: theme.accent,
                        entete: Couleur([222, 226, 233, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([34, 38, 46, 255]),
                        oreille: Couleur([26, 29, 36, 255]),
                        bord: Couleur([74, 82, 96, 255]),
                        accent: theme.accent,
                        entete: Couleur([44, 49, 59, 255]),
                    }
                }
            }
            RackFxId::Compresseur => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([202, 209, 219, 255]),
                        oreille: Couleur([180, 188, 200, 255]),
                        bord: Couleur([116, 126, 144, 255]),
                        accent: theme.accent,
                        entete: Couleur([214, 220, 230, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([32, 38, 48, 255]),
                        oreille: Couleur([24, 28, 36, 255]),
                        bord: Couleur([76, 86, 104, 255]),
                        accent: theme.accent,
                        entete: Couleur([42, 49, 62, 255]),
                    }
                }
            }
            RackFxId::Spatial => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([214, 212, 205, 255]),
                        oreille: Couleur([192, 190, 182, 255]),
                        bord: Couleur([136, 132, 122, 255]),
                        accent: theme.accent,
                        entete: Couleur([224, 222, 215, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([40, 39, 38, 255]),
                        oreille: Couleur([30, 29, 28, 255]),
                        bord: Couleur([86, 84, 80, 255]),
                        accent: theme.accent,
                        entete: Couleur([50, 49, 48, 255]),
                    }
                }
            }
            RackFxId::Tonalite => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([204, 210, 218, 255]),
                        oreille: Couleur([182, 188, 198, 255]),
                        bord: Couleur([120, 128, 140, 255]),
                        accent: theme.accent,
                        entete: Couleur([216, 221, 228, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([30, 34, 42, 255]),
                        oreille: Couleur([22, 25, 32, 255]),
                        bord: Couleur([72, 80, 96, 255]),
                        accent: theme.accent,
                        entete: Couleur([40, 45, 55, 255]),
                    }
                }
            }
        };
    }
    if theme.style == StyleTheme::Papier {
        return match id {
            RackFxId::Egaliseur => {
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([252, 249, 242, 255]),
                        oreille: Couleur([238, 231, 214, 255]),
                        bord: Couleur([192, 184, 168, 255]),
                        accent: theme.accent,
                        entete: Couleur([244, 238, 224, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([40, 43, 50, 255]),
                        oreille: Couleur([30, 32, 38, 255]),
                        bord: Couleur([76, 80, 90, 255]),
                        accent: theme.accent,
                        entete: Couleur([48, 51, 59, 255]),
                    }
                }
            }
            RackFxId::Compresseur => {
                // Papier bleu-ardoise doux (palette Timpanu)
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([236, 240, 246, 255]),
                        oreille: Couleur([218, 225, 236, 255]),
                        bord: Couleur([142, 158, 184, 255]),
                        accent: Couleur([69, 87, 124, 255]),
                        entete: Couleur([226, 232, 242, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([36, 42, 54, 255]),
                        oreille: Couleur([26, 31, 42, 255]),
                        bord: Couleur([78, 92, 118, 255]),
                        accent: Couleur([163, 187, 245, 255]),
                        entete: Couleur([44, 52, 66, 255]),
                    }
                }
            }
            RackFxId::Spatial => {
                // Papier ocre / ambre chaud
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([250, 242, 228, 255]),
                        oreille: Couleur([236, 224, 204, 255]),
                        bord: Couleur([194, 166, 132, 255]),
                        accent: Couleur([212, 104, 18, 255]),
                        entete: Couleur([244, 232, 214, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([48, 42, 36, 255]),
                        oreille: Couleur([36, 31, 26, 255]),
                        bord: Couleur([98, 84, 68, 255]),
                        accent: Couleur([255, 157, 69, 255]),
                        entete: Couleur([58, 50, 42, 255]),
                    }
                }
            }
            RackFxId::Tonalite => {
                // Papier sauge / vert prairie
                if clair {
                    PaletteRackStudio {
                        facade: Couleur([238, 245, 232, 255]),
                        oreille: Couleur([222, 233, 214, 255]),
                        bord: Couleur([148, 174, 134, 255]),
                        accent: Couleur([96, 152, 46, 255]),
                        entete: Couleur([228, 238, 220, 255]),
                    }
                } else {
                    PaletteRackStudio {
                        facade: Couleur([34, 44, 38, 255]),
                        oreille: Couleur([24, 32, 28, 255]),
                        bord: Couleur([74, 96, 78, 255]),
                        accent: Couleur([156, 222, 61, 255]),
                        entete: Couleur([42, 54, 46, 255]),
                    }
                }
            }
        };
    }
    match id {
        RackFxId::Egaliseur => {
            // Console graphique noire mate / papier technique sobre
            if clair {
                PaletteRackStudio {
                    facade: Couleur([224, 221, 214, 255]),
                    oreille: Couleur([198, 195, 188, 255]),
                    bord: Couleur([154, 150, 142, 255]),
                    accent: theme.accent,
                    entete: Couleur([210, 207, 200, 255]),
                }
            } else {
                PaletteRackStudio {
                    facade: Couleur([16, 18, 22, 255]),
                    oreille: Couleur([10, 11, 14, 255]),
                    bord: Couleur([46, 50, 58, 255]),
                    accent: theme.accent,
                    entete: Couleur([22, 25, 31, 255]),
                }
            }
        }
        RackFxId::Compresseur => {
            // Châssis studio acier brossé bleu-ardoise (style Pro Tools Dyn3 / SSL)
            if clair {
                PaletteRackStudio {
                    facade: Couleur([204, 214, 226, 255]),
                    oreille: Couleur([174, 186, 202, 255]),
                    bord: Couleur([116, 134, 158, 255]),
                    accent: Couleur([42, 108, 178, 255]),
                    entete: Couleur([186, 198, 214, 255]),
                }
            } else {
                PaletteRackStudio {
                    facade: Couleur([18, 24, 34, 255]),
                    oreille: Couleur([11, 16, 24, 255]),
                    bord: Couleur([52, 68, 92, 255]),
                    accent: Couleur([92, 176, 255, 255]),
                    entete: Couleur([24, 33, 47, 255]),
                }
            }
        }
        RackFxId::Spatial => {
            // Châssis mastering titane / bronze chaud (style SPL / Brainworx)
            if clair {
                PaletteRackStudio {
                    facade: Couleur([224, 216, 204, 255]),
                    oreille: Couleur([198, 188, 174, 255]),
                    bord: Couleur([154, 136, 112, 255]),
                    accent: Couleur([178, 108, 24, 255]),
                    entete: Couleur([212, 202, 188, 255]),
                }
            } else {
                PaletteRackStudio {
                    facade: Couleur([24, 21, 18, 255]),
                    oreille: Couleur([15, 13, 11, 255]),
                    bord: Couleur([72, 60, 46, 255]),
                    accent: Couleur([242, 166, 62, 255]),
                    entete: Couleur([33, 28, 23, 255]),
                }
            }
        }
        RackFxId::Tonalite => {
            // Accordeur rack noir ébène + émeraude OLED (style Peterson / Pitchblack Pro)
            if clair {
                PaletteRackStudio {
                    facade: Couleur([206, 218, 214, 255]),
                    oreille: Couleur([178, 194, 188, 255]),
                    bord: Couleur([116, 144, 136, 255]),
                    accent: Couleur([22, 152, 102, 255]),
                    entete: Couleur([190, 206, 200, 255]),
                }
            } else {
                PaletteRackStudio {
                    facade: Couleur([11, 16, 17, 255]),
                    oreille: Couleur([7, 10, 11, 255]),
                    bord: Couleur([38, 56, 54, 255]),
                    accent: Couleur([46, 224, 146, 255]),
                    entete: Couleur([16, 24, 25, 255]),
                }
            }
        }
    }
}

/// Peint le panneau FX : vide avec un gros bouton `+` par défaut, sélecteur de racks au clic sur `+`,
/// ou mise en page adaptative des 1 à 4 racks studio chargés.
#[allow(clippy::too_many_arguments)]
pub fn peindre_panneau_fx(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    etat_racks: &EtatRacksFx,
    selecteur_ouvert: bool,
    eq: &ReglageEq,
    nom_preset_eq: &str,
    presets_eq_ouvert: bool,
    trame: Option<&TrameAnalyse>,
    effets: &ReglageEffets,
    reduction_gain_db: f32,
    survol: Option<[f32; 2]>,
    densite: f32,
    sprites_hifi: Option<&JeuSpritesHifi>,
    textures_papier: Option<JeuTexturesPapier>,
) -> GeometriePanneauFx {
    let mut geo = GeometriePanneauFx::default();
    if z.l < 120.0 || z.h < 56.0 {
        return geo;
    }

    let visibles = etat_racks.visibles_dans_panneau();
    let zoom_actif = etat_racks
        .zoom
        .filter(|&id| etat_racks.affichage(id) == AffichageRackFx::Visible);

    // 1. Sélecteur de rack FX ouvert (4 cartes matérielles)
    if selecteur_ouvert {
        peindre_selecteur_racks(toile, img, rep, theme, z, etat_racks, survol, densite, &mut geo);
        return geo;
    }

    // 2. Panneau FX vide : gros bouton `+` centré (sur vrai Post-it photo en thème Papier)
    if visibles.is_empty() {
        peindre_panneau_vide_plus(
            toile,
            img,
            rep,
            theme,
            z,
            survol,
            densite,
            textures_papier,
            &mut geo,
        );
        return geo;
    }

    // 3. Bandeau supérieur compact des racks actifs + bouton `[ + AJOUTER ]`
    const H_BANDEAU: f32 = 26.0;
    let z_bandeau = Zone::new(z.x, z.y, z.l, H_BANDEAU);
    peindre_bandeau_actifs(
        toile,
        img,
        rep,
        theme,
        z_bandeau,
        etat_racks,
        zoom_actif,
        eq,
        effets,
        survol,
        densite,
        &mut geo,
    );
    ligne(
        img,
        rep,
        z.x,
        z_bandeau.bas(),
        z.droite(),
        z_bandeau.bas(),
        theme.bord,
        1.0,
    );

    // 4. Corps des racks chargés
    let corps_brut = Zone::new(
        z.x,
        z_bandeau.bas() + 1.0,
        z.l,
        (z.h - H_BANDEAU - 1.0).max(0.0),
    );
    let corps = corps_brut.retrait(6.0);
    if corps.l < 80.0 || corps.h < 40.0 {
        return geo;
    }

    let mut peindre_un = |id: RackFxId, zr: Zone, est_zoome: bool, g: &mut GeometriePanneauFx| {
        let g_ent = peindre_rack_complet(
            toile,
            img,
            rep,
            theme,
            zr,
            id,
            est_zoome,
            false,
            eq,
            nom_preset_eq,
            presets_eq_ouvert,
            trame,
            effets,
            reduction_gain_db,
            survol,
            densite,
            &mut g.eq,
            &mut g.effets,
            &mut g.tonalite,
            sprites_hifi,
        );
        g.entetes[id.indice()] = (id, g_ent);
    };

    if let Some(id_zoom) = zoom_actif {
        peindre_un(id_zoom, corps, true, &mut geo);
        return geo;
    }

    let gap = 6.0;
    let ratio = corps.l / corps.h.max(1.0);
    match visibles.as_slice() {
        &[a] => {
            peindre_un(a, corps, false, &mut geo);
        }
        &[a, b] => {
            let cote_a_cote = (ratio >= 1.45 && corps.l >= 480.0) || corps.h < 250.0;
            if cote_a_cote {
                let ratio_a = if a == RackFxId::Egaliseur {
                    0.54
                } else if b == RackFxId::Egaliseur {
                    0.46
                } else {
                    0.50
                };
                let w_a = ((corps.l - gap) * ratio_a).round();
                let w_b = (corps.l - gap - w_a).max(0.0);
                peindre_un(a, Zone::new(corps.x, corps.y, w_a, corps.h), false, &mut geo);
                peindre_un(b, Zone::new(corps.x + w_a + gap, corps.y, w_b, corps.h), false, &mut geo);
            } else {
                let h_a = ((corps.h - gap) * 0.50).round();
                let h_b = (corps.h - gap - h_a).max(0.0);
                peindre_un(a, Zone::new(corps.x, corps.y, corps.l, h_a), false, &mut geo);
                peindre_un(b, Zone::new(corps.x, corps.y + h_a + gap, corps.l, h_b), false, &mut geo);
            }
        }
        &[a, b, c] => {
            if corps.l >= 860.0 && (ratio >= 2.6 || corps.h < 270.0) {
                // Bandeau large : 3 colonnes côte à côte
                let wc = ((corps.l - 2.0 * gap) / 3.0).floor();
                let w_der = (corps.l - 2.0 * gap - 2.0 * wc).max(0.0);
                peindre_un(a, Zone::new(corps.x, corps.y, wc, corps.h), false, &mut geo);
                peindre_un(b, Zone::new(corps.x + wc + gap, corps.y, wc, corps.h), false, &mut geo);
                peindre_un(c, Zone::new(corps.x + 2.0 * (wc + gap), corps.y, w_der, corps.h), false, &mut geo);
            } else if corps.l < 520.0 && corps.h >= 360.0 {
                // Colonne portrait étroite : 1 colonne × 3 lignes
                let hc = ((corps.h - 2.0 * gap) / 3.0).floor();
                let h_der = (corps.h - 2.0 * gap - 2.0 * hc).max(0.0);
                peindre_un(a, Zone::new(corps.x, corps.y, corps.l, hc), false, &mut geo);
                peindre_un(b, Zone::new(corps.x, corps.y + hc + gap, corps.l, hc), false, &mut geo);
                peindre_un(c, Zone::new(corps.x, corps.y + 2.0 * (hc + gap), corps.l, h_der), false, &mut geo);
            } else if ratio >= 1.9 && corps.l >= 720.0 && corps.h >= 280.0 {
                // Format panoramique : 1 grand rack à gauche + 2 empilés à droite
                let w_g = ((corps.l - gap) * 0.52).round();
                let w_d = (corps.l - gap - w_g).max(0.0);
                let h_h = ((corps.h - gap) * 0.50).round();
                let h_b = (corps.h - gap - h_h).max(0.0);
                peindre_un(a, Zone::new(corps.x, corps.y, w_g, corps.h), false, &mut geo);
                peindre_un(b, Zone::new(corps.x + w_g + gap, corps.y, w_d, h_h), false, &mut geo);
                peindre_un(c, Zone::new(corps.x + w_g + gap, corps.y + h_h + gap, w_d, h_b), false, &mut geo);
            } else {
                let h_haut = ((corps.h - gap) * 0.50).round();
                let h_bas = (corps.h - gap - h_haut).max(0.0);
                let w_g = ((corps.l - gap) * 0.50).round();
                let w_d = (corps.l - gap - w_g).max(0.0);
                let y_bas = corps.y + h_haut + gap;
                peindre_un(a, Zone::new(corps.x, corps.y, corps.l, h_haut), false, &mut geo);
                peindre_un(b, Zone::new(corps.x, y_bas, w_g, h_bas), false, &mut geo);
                peindre_un(c, Zone::new(corps.x + w_g + gap, y_bas, w_d, h_bas), false, &mut geo);
            }
        }
        &[a, b, c, d] => {
            if corps.l >= 1100.0 && (ratio >= 3.2 || corps.h < 260.0) {
                // Bandeau ultra-large : 4 colonnes en ligne
                let wc = ((corps.l - 3.0 * gap) / 4.0).floor();
                let w_der = (corps.l - 3.0 * gap - 3.0 * wc).max(0.0);
                peindre_un(a, Zone::new(corps.x, corps.y, wc, corps.h), false, &mut geo);
                peindre_un(b, Zone::new(corps.x + wc + gap, corps.y, wc, corps.h), false, &mut geo);
                peindre_un(c, Zone::new(corps.x + 2.0 * (wc + gap), corps.y, wc, corps.h), false, &mut geo);
                peindre_un(d, Zone::new(corps.x + 3.0 * (wc + gap), corps.y, w_der, corps.h), false, &mut geo);
            } else if corps.l < 540.0 && corps.h >= 460.0 {
                // Colonne portrait étroite : 1 colonne × 4 lignes
                let hc = ((corps.h - 3.0 * gap) / 4.0).floor();
                let h_der = (corps.h - 3.0 * gap - 3.0 * hc).max(0.0);
                peindre_un(a, Zone::new(corps.x, corps.y, corps.l, hc), false, &mut geo);
                peindre_un(b, Zone::new(corps.x, corps.y + hc + gap, corps.l, hc), false, &mut geo);
                peindre_un(c, Zone::new(corps.x, corps.y + 2.0 * (hc + gap), corps.l, hc), false, &mut geo);
                peindre_un(d, Zone::new(corps.x, corps.y + 3.0 * (hc + gap), corps.l, h_der), false, &mut geo);
            } else {
                let h_h = ((corps.h - gap) * 0.50).round();
                let h_b = (corps.h - gap - h_h).max(0.0);
                let w_g = ((corps.l - gap) * 0.50).round();
                let w_d = (corps.l - gap - w_g).max(0.0);
                let y_b = corps.y + h_h + gap;
                peindre_un(a, Zone::new(corps.x, corps.y, w_g, h_h), false, &mut geo);
                peindre_un(b, Zone::new(corps.x + w_g + gap, corps.y, w_d, h_h), false, &mut geo);
                peindre_un(c, Zone::new(corps.x, y_b, w_g, h_b), false, &mut geo);
                peindre_un(d, Zone::new(corps.x + w_g + gap, y_b, w_d, h_b), false, &mut geo);
            }
        }
        _ => {}
    }

    geo
}

/// État vide du panneau FX : un gros bouton `+` net centré pour ajouter son premier rack studio.
#[allow(clippy::too_many_arguments)]
fn peindre_panneau_vide_plus(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    survol: Option<[f32; 2]>,
    densite: f32,
    textures_papier: Option<JeuTexturesPapier>,
    geo: &mut GeometriePanneauFx,
) {
    let (bw, bh) = if theme.style == StyleTheme::Papier && textures_papier.is_some() {
        let h_p = (z.h - 24.0).clamp(88.0, 132.0);
        let w_p = (h_p * 1.18).min(z.l - 36.0).max(132.0);
        (w_p, h_p)
    } else {
        (
            (z.l - 28.0).clamp(150.0, 270.0),
            (z.h - 24.0).clamp(58.0, 108.0),
        )
    };
    let zb = Zone::new(z.x + (z.l - bw) * 0.5, z.y + (z.h - bh) * 0.5, bw, bh);
    geo.bouton_ajouter = zb;

    let surv = survol.is_some_and(|[px, py]| zb.contient(px, py));
    let est_postit = theme.style == StyleTheme::Papier && textures_papier.is_some();
    let encre = if let (true, Some(jeu_p)) = (theme.style == StyleTheme::Papier, textures_papier) {
        // Véritable Post-it photographique réaliste (jaune canari en Jour, kraft naturel en Nuit)
        peindre_postit_photo(img, rep, zb, jeu_p, theme.mode == ModeTheme::Sombre, 1.0);
        if surv {
            cadre(img, rep, zb, Couleur::TRANSPARENT, Couleur([178, 44, 26, 170]), 1.1);
            Couleur([164, 38, 22, 255])
        } else {
            Couleur([38, 33, 26, 255])
        }
    } else if theme.style == StyleTheme::Hifi {
        peindre_corps_bouton_hifi(img, rep, theme, zb, false, surv, false);
        if surv { theme.accent } else { theme.texte }
    } else if theme.style == StyleTheme::GoldenHifi {
        let clair = theme.mode == ModeTheme::Clair;
        let fond = if surv {
            theme.bouton_survol
        } else if clair {
            Couleur([224, 232, 244, 255])
        } else {
            Couleur([20, 30, 48, 255])
        };
        let bord = if surv { theme.bord_fort } else { theme.bord };
        if surv {
            lueur_rect(img, rep, theme, zb, theme.accent, 0.85);
        }
        cadre_theme(img, rep, theme, zb, fond, bord, if surv { 1.6 } else { 1.2 }, 6.0);
        if surv { theme.bouton_texte_survol } else { theme.texte }
    } else {
        let fond = if surv {
            theme.bouton_survol
        } else {
            theme.surface_ecran
        };
        let bord = if surv { theme.accent_vif } else { theme.bord_fort };
        let encre = if surv {
            theme.bouton_texte_survol
        } else {
            theme.texte
        };

        if surv {
            lueur_rect(img, rep, theme, zb, theme.accent, 0.85);
        }
        cadre_theme(img, rep, theme, zb, fond, bord, if surv { 1.5 } else { 1.1 }, 10.0);
        encre
    };

    // Gros symbole `+` vectoriel centré au-dessus de l'étiquette
    let cx = zb.x + zb.l * 0.5;
    let cy = zb.y + zb.h * 0.40;
    let demi = (bh * 0.16).clamp(10.0, 16.0);
    let c_plus = if est_postit {
        if surv {
            Couleur([164, 38, 22, 255])
        } else {
            Couleur([178, 44, 26, 255])
        }
    } else if surv {
        encre
    } else {
        theme.accent
    };
    ligne(img, rep, cx - demi, cy, cx + demi, cy, c_plus, if est_postit { 2.4 } else { 3.0 });
    ligne(img, rep, cx, cy - demi, cx, cy + demi, c_plus, if est_postit { 2.4 } else { 3.0 });

    let (lbl_vide, fam_vide) = if theme.style == StyleTheme::Papier {
        ("Ajouter un rack FX", theme.police_mono.as_str())
    } else {
        ("[ AJOUTER UN RACK FX ]", theme.police_mono.as_str())
    };
    texte_centre(
        toile,
        img,
        rep,
        lbl_vide,
        fam_vide,
        if theme.style == StyleTheme::Papier { 10.5 } else { 9.5 },
        700.0,
        Zone::new(zb.x + 8.0, zb.y + zb.h * 0.65, zb.l - 16.0, 18.0),
        encre,
        densite,
    );
}

/// Grille de sélection des 4 appareils studio à ajouter dans le panneau FX.
#[allow(clippy::too_many_arguments)]
fn peindre_selecteur_racks(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    etat_racks: &EtatRacksFx,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometriePanneauFx,
) {
    let ri = z.retrait(8.0);
    if ri.l < 110.0 || ri.h < 60.0 {
        return;
    }

    // En-tête du sélecteur + bouton FERMER
    let h_ent = 22.0;
    texte(
        toile,
        img,
        rep,
        "[ + CHOISIR UN RACK STUDIO ]",
        &theme.police_mono,
        9.0,
        700.0,
        ri.x,
        ri.y + 5.0,
        theme.accent,
        densite,
    );
    let w_fermer = 66.0;
    geo.bouton_fermer_selecteur = Zone::new(ri.droite() - w_fermer, ri.y, w_fermer, h_ent);
    let s_f = survol.is_some_and(|[px, py]| geo.bouton_fermer_selecteur.contient(px, py));
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_fermer_selecteur,
        "FERMER",
        false,
        s_f,
        true,
        8.5,
        densite,
    );

    let y_grille = ri.y + h_ent + 6.0;
    let h_grille = (ri.bas() - y_grille).max(40.0);
    let gap = 6.0;

    // Adaptatif : 4 colonnes si bandeau large, 1 colonne si portrait étroit, sinon grille 2×2
    let en_ligne = ri.l >= 560.0 && h_grille < 130.0;
    let en_colonne = ri.l < 360.0 && h_grille >= 180.0;
    for (i, id) in RackFxId::TOUS.into_iter().enumerate() {
        let zc = if en_ligne {
            let wc = ((ri.l - 3.0 * gap) / 4.0).floor();
            Zone::new(ri.x + i as f32 * (wc + gap), y_grille, wc, h_grille)
        } else if en_colonne {
            let hc = ((h_grille - 3.0 * gap) / 4.0).floor();
            Zone::new(ri.x, y_grille + i as f32 * (hc + gap), ri.l, hc)
        } else {
            let col = i % 2;
            let row = i / 2;
            let wc = ((ri.l - gap) * 0.5).floor();
            let hc = ((h_grille - gap) * 0.5).floor();
            Zone::new(
                ri.x + col as f32 * (wc + gap),
                y_grille + row as f32 * (hc + gap),
                wc,
                hc,
            )
        };
        geo.cartes_ajout[i] = (zc, id);

        let pal = palette_rack(id, theme);
        let deja = etat_racks.affichage(id) != AffichageRackFx::Masque;
        let surv = survol.is_some_and(|[px, py]| zc.contient(px, py));
        let bord = if surv {
            pal.accent
        } else if deja {
            theme.bord_fort
        } else {
            pal.bord
        };

        if surv {
            lueur_rect(img, rep, theme, zc, pal.accent, 0.7);
        }
        cadre_theme(img, rep, theme, zc, pal.facade, bord, if surv { 1.5 } else { 1.1 }, 8.0);
        // Bande latérale couleur de la machine physique
        let dy_b = if theme.style == StyleTheme::Papier { 6.0 } else { 1.0 };
        rect_theme(
            img,
            rep,
            theme,
            Zone::new(zc.x + 2.0, zc.y + dy_b, 4.0, (zc.h - 2.0 * dy_b).max(0.0)),
            pal.accent,
            2.0,
        );

        let tx = zc.x + 12.0;
        let ty = zc.y + (zc.h * 0.24).max(6.0);
        texte(
            toile,
            img,
            rep,
            id.nom_complet(),
            &theme.police_mono,
            9.5,
            700.0,
            tx,
            ty,
            theme.texte,
            densite,
        );
        if zc.h >= 42.0 {
            texte(
                toile,
                img,
                rep,
                id.description_courte(),
                &theme.police_sans,
                8.5,
                500.0,
                tx,
                ty + 15.0,
                theme.texte_secondaire,
                densite,
            );
        }
        if deja && zc.l >= 140.0 {
            let z_tag = Zone::new(zc.droite() - 48.0, zc.y + 6.0, 42.0, 15.0);
            cadre(img, rep, z_tag, pal.entete, pal.accent, 1.0);
            texte_centre(
                toile,
                img,
                rep,
                "AJOUTÉ",
                &theme.police_mono,
                7.0,
                700.0,
                z_tag,
                pal.accent,
                densite,
            );
        }
    }
}

/// Bandeau supérieur compact quand au moins un rack est chargé : puces des racks présents + `[ + AJOUTER ]`.
#[allow(clippy::too_many_arguments)]
fn peindre_bandeau_actifs(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    etat_racks: &EtatRacksFx,
    zoom_actif: Option<RackFxId>,
    eq: &ReglageEq,
    effets: &ReglageEffets,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometriePanneauFx,
) {
    rect(img, rep, z, theme.surface);
    let mut limite_droite = z.droite() - 6.0;

    // Bouton `[ « TOUS ]` si un rack est zoomé
    if zoom_actif.is_some() && z.l >= 220.0 {
        let w_dezoom = 62.0;
        let zb = Zone::new(limite_droite - w_dezoom, z.y + 3.0, w_dezoom, 20.0);
        geo.bouton_dezoom = zb;
        let surv = survol.is_some_and(|[px, py]| zb.contient(px, py));
        bouton_texte(toile, img, rep, theme, zb, "« TOUS", false, surv, true, 8.5, densite);
        limite_droite = zb.x - 6.0;
    }

    // Bouton `[ + AJOUTER ]` s'il reste des racks disponibles à ajouter
    let a_ajouts = RackFxId::TOUS
        .iter()
        .any(|&id| etat_racks.affichage(id) == AffichageRackFx::Masque);
    if a_ajouts && limite_droite - (z.x + 8.0) >= 92.0 {
        let w_add = 78.0;
        let za = Zone::new(limite_droite - w_add, z.y + 3.0, w_add, 20.0);
        geo.bouton_ajouter = za;
        let surv = survol.is_some_and(|[px, py]| za.contient(px, py));
        bouton_texte(toile, img, rep, theme, za, "+ AJOUTER", false, surv, true, 8.5, densite);
        limite_droite = za.x - 6.0;
    }

    // Puces uniquement pour les racks déjà ajoutés (visibles ou détachés)
    let mut cx = z.x + 8.0;
    for id in RackFxId::TOUS {
        let aff = etat_racks.affichage(id);
        if aff == AffichageRackFx::Masque {
            continue;
        }
        let pal = palette_rack(id, theme);
        let lib = id.etiquette_courte();
        let w_txt = lib.chars().count() as f32 * 5.8;
        let w = (18.0 + w_txt + 6.0).ceil();
        if cx + 28.0 > limite_droite {
            break;
        }
        let zp = Zone::new(cx, z.y + 3.0, w.min(limite_droite - cx), 20.0);
        geo.puces[id.indice()] = (zp, id);

        let surv = survol.is_some_and(|[px, py]| zp.contient(px, py));
        let en_vue = aff == AffichageRackFx::Visible && (zoom_actif.is_none() || zoom_actif == Some(id));
        let est_on = audio_actif(id, eq, effets);

        let (fond, bord, encre) = if surv {
            (theme.bouton_survol, pal.accent, theme.bouton_texte_survol)
        } else if en_vue {
            (pal.entete, pal.bord, theme.texte)
        } else if theme.style == StyleTheme::GoldenHifi {
            if theme.mode == ModeTheme::Clair {
                (Couleur([216, 224, 238, 255]), theme.bord, theme.texte_secondaire)
            } else {
                (Couleur([14, 21, 34, 255]), theme.bord, theme.texte_secondaire)
            }
        } else {
            (theme.surface_ecran, theme.bord, theme.texte_secondaire)
        };
        cadre_theme(img, rep, theme, zp, fond, bord, 1.0, theme.rayon_bouton);
        if en_vue && !surv && theme.style != StyleTheme::Papier {
            rect(img, rep, Zone::new(zp.x + 1.0, zp.bas() - 2.0, (zp.l - 2.0).max(0.0), 2.0), pal.accent);
        }

        let led = Zone::new(zp.x + 6.0, zp.y + (zp.h - 5.0) * 0.5, 5.0, 5.0);
        let c_led_p = if est_on {
            if surv { theme.bouton_texte_survol } else { pal.accent }
        } else {
            theme.texte_discret.alpha(0.55)
        };
        if theme.style == StyleTheme::Papier {
            img.disque(Disque::plein(led.centre(), 2.8, c_led_p, rep), Melange::Normal);
        } else {
            rect(img, rep, led, c_led_p);
        }
        texte(
            toile,
            img,
            rep,
            lib,
            &theme.police_mono,
            8.8,
            if en_vue { 700.0 } else { 500.0 },
            led.droite() + 5.0,
            zp.y + (zp.h - 11.0) * 0.5,
            encre,
            densite,
        );
        cx = zp.droite() + 4.0;
    }
}

/// Peint un seul rack FX occupant 100 % de sa fenêtre fille.
#[allow(clippy::too_many_arguments)]
pub fn peindre_rack_fx_seul(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    id: RackFxId,
    eq: &ReglageEq,
    nom_preset_eq: &str,
    presets_eq_ouvert: bool,
    trame: Option<&TrameAnalyse>,
    effets: &ReglageEffets,
    reduction_gain_db: f32,
    survol: Option<[f32; 2]>,
    densite: f32,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometrieRackSeul {
    let mut geo = GeometrieRackSeul::default();
    let inner = z.retrait(6.0);
    if inner.l < 80.0 || inner.h < 48.0 {
        return geo;
    }
    geo.entete = peindre_rack_complet(
        toile,
        img,
        rep,
        theme,
        inner,
        id,
        false,
        true,
        eq,
        nom_preset_eq,
        presets_eq_ouvert,
        trame,
        effets,
        reduction_gain_db,
        survol,
        densite,
        &mut geo.eq,
        &mut geo.effets,
        &mut geo.tonalite,
        sprites_hifi,
    );
    geo
}

/// Petite vis de fixation de rack 19" (Allen fraisée en Hi-Fi, tête fendue en Classique).
fn peindre_vis_rack(img: &mut Image, rep: u32, cx: f32, cy: f32, clair: bool) {
    peindre_vis_hifi(
        img,
        rep,
        cx,
        cy,
        2.7,
        if clair { ModeTheme::Clair } else { ModeTheme::Sombre },
    );
}

/// Peint un rack 19" studio complet : oreilles métalliques + vis aux 4 coins, façade anodisée
/// propre à l'appareil, en-tête sérigraphié et corps interne.
#[allow(clippy::too_many_arguments)]
fn peindre_rack_complet(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    id: RackFxId,
    est_zoome: bool,
    est_fenetre_seule: bool,
    eq: &ReglageEq,
    nom_preset_eq: &str,
    presets_eq_ouvert: bool,
    trame: Option<&TrameAnalyse>,
    effets: &ReglageEffets,
    reduction_gain_db: f32,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo_eq: &mut GeometrieEq,
    geo_effets: &mut GeometrieEffets,
    geo_tonalite: &mut GeometrieTonalite,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometrieEnteteRack {
    let mut g_ent = GeometrieEnteteRack::default();
    // Repli automatique sur Binamp Classique pour tout module non habillé dans un thème incomplet
    let module_skin = match id {
        RackFxId::Egaliseur => ModuleSkin::Egaliseur,
        RackFxId::Compresseur => ModuleSkin::Compresseur,
        RackFxId::Spatial => ModuleSkin::Stereo,
        RackFxId::Tonalite => ModuleSkin::Tonalite,
    };
    let theme_eff = theme.pour_module(module_skin);
    let theme = &theme_eff;
    let pal = palette_rack(id, theme);
    let clair = theme.mode == ModeTheme::Clair;
    let actif = audio_actif(id, eq, effets);

    // Châssis 19" complet (arrondi sobre en thème Papier)
    cadre_theme(img, rep, theme, z, pal.facade, pal.bord, 1.1, 8.0);

    // Oreilles de fixation 19" (uniquement en Classique : Papier est arrondi et Hi-Fi possède ses propres façades PBR)
    let w_oreille = if z.l >= 240.0 && theme.style == StyleTheme::Classique {
        11.0
    } else {
        0.0
    };
    if w_oreille > 0.0 {
        let z_og = Zone::new(z.x + 1.0, z.y + 1.0, w_oreille, (z.h - 2.0).max(0.0));
        let z_od = Zone::new(z.droite() - w_oreille - 1.0, z.y + 1.0, w_oreille, (z.h - 2.0).max(0.0));
        rect(img, rep, z_og, pal.oreille);
        rect(img, rep, z_od, pal.oreille);
        ligne(img, rep, z_og.droite(), z_og.y, z_og.droite(), z_og.bas(), pal.bord, 1.0);
        ligne(img, rep, z_od.x, z_od.y, z_od.x, z_od.bas(), pal.bord, 1.0);
        let y_haut = z.y + 9.0;
        let y_bas = (z.bas() - 9.0).max(y_haut + 12.0);
        peindre_vis_rack(img, rep, z_og.x + w_oreille * 0.5, y_haut, clair);
        peindre_vis_rack(img, rep, z_og.x + w_oreille * 0.5, y_bas, clair);
        peindre_vis_rack(img, rep, z_od.x + w_oreille * 0.5, y_haut, clair);
        peindre_vis_rack(img, rep, z_od.x + w_oreille * 0.5, y_bas, clair);
    }

    let z_facade = Zone::new(
        z.x + w_oreille + 1.0,
        z.y + 1.0,
        (z.l - 2.0 * w_oreille - 2.0).max(0.0),
        (z.h - 2.0).max(0.0),
    );
    if z_facade.l < 60.0 || z_facade.h < 40.0 {
        return g_ent;
    }

    // Filet supérieur lumineux propre à la machine quand active
    if actif && theme.style != StyleTheme::Papier {
        let filet = Zone::new(z_facade.x, z_facade.y, z_facade.l, 2.0);
        lueur_rect(img, rep, theme, filet, pal.accent, 0.55);
        rect(img, rep, filet, pal.accent);
    }

    // En-tête sérigraphié du rack
    let h_ent = 22.0;
    let z_ent = Zone::new(z_facade.x, z_facade.y + 2.0, z_facade.l, h_ent);
    let kinetik_band = (theme.style == StyleTheme::Kinetik).then(|| {
        let idx = match id {
            RackFxId::Egaliseur => 0,
            RackFxId::Compresseur => 1,
            RackFxId::Spatial => 3,
            RackFxId::Tonalite => 2,
        };
        couleur_volet_kinetik(theme, idx)
    });
    if let Some(c_band) = kinetik_band {
        // Conduit coloré sans conteneur plein + bille terminale
        let y_sep = z_ent.bas() - 1.0;
        let c_encre = encre_contour_kinetik(theme);
        ligne(img, rep, z_ent.x + 6.0, y_sep, z_ent.droite() - 6.0, y_sep, c_encre.alpha(0.20), 1.2);
        let l_seg = (z_ent.l * 0.42).clamp(40.0, 150.0);
        let c_eff = if actif { c_band } else { theme.texte_discret };
        ligne(img, rep, z_ent.x + 6.0, y_sep, z_ent.x + 6.0 + l_seg, y_sep, c_eff, 2.5);
        img.disque(Disque::plein([z_ent.x + 6.0 + l_seg, y_sep], 2.8, c_encre, rep), Melange::Normal);
        img.disque(Disque::plein([z_ent.x + 6.0 + l_seg, y_sep], 1.8, c_eff, rep), Melange::Normal);
    } else if theme.style == StyleTheme::Papier {
        ligne(
            img,
            rep,
            z_ent.x + 8.0,
            z_ent.bas(),
            z_ent.droite() - 8.0,
            z_ent.bas(),
            pal.bord,
            1.0,
        );
    } else if theme.style == StyleTheme::GoldenHifi {
        rect(img, rep, z_ent, pal.entete);
        ligne(
            img,
            rep,
            z_ent.x + 4.0,
            z_ent.bas() - 1.0,
            z_ent.droite() - 4.0,
            z_ent.bas() - 1.0,
            pal.bord,
            1.0,
        );
        ligne(
            img,
            rep,
            z_ent.x + 4.0,
            z_ent.bas(),
            z_ent.droite() - 4.0,
            z_ent.bas(),
            if clair {
                Couleur([255, 250, 232, 160])
            } else {
                Couleur([6, 10, 18, 225])
            },
            0.85,
        );
    } else {
        rect(img, rep, z_ent, pal.entete);
        ligne(img, rep, z_ent.x, z_ent.bas(), z_ent.droite(), z_ent.bas(), pal.bord, 1.0);
    }

    // LED d'alimentation de l'appareil
    let led = Zone::new(z_ent.x + 8.0, z_ent.y + (h_ent - 6.0) * 0.5, 6.0, 6.0);
    if theme.style == StyleTheme::Papier {
        let c_led = if actif { pal.accent } else { theme.texte_discret.alpha(0.45) };
        img.disque(Disque::plein(led.centre(), 3.4, c_led, rep), Melange::Normal);
    } else if theme.style == StyleTheme::GoldenHifi {
        let c_led = if actif { pal.accent } else { theme.texte_discret.alpha(0.45) };
        if actif {
            img.disque(
                Disque::plein(led.centre(), 5.0, pal.accent.alpha(0.32), rep),
                Melange::Normal,
            );
        }
        img.disque(
            Disque::plein(led.centre(), 2.6, c_led, rep)
                .lisere(Couleur([42, 30, 12, 180]), 0.55, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    } else if actif {
        lueur_rect(img, rep, theme, led, pal.accent, 0.85);
        rect(img, rep, led, pal.accent);
    } else {
        rect(img, rep, led, theme.texte_discret.alpha(0.55));
    }

    // Boutons à droite : ON/OFF (si traitement audio), Zoom, Détacher, Retirer
    let mut rx = z_ent.droite() - 5.0;
    if !est_fenetre_seule {
        let w_ico = 18.0;
        let y_b = z_ent.y + 2.0;
        let h_b = 18.0;

        rx -= w_ico;
        g_ent.masquer = Zone::new(rx, y_b, w_ico, h_b);
        let s_m = survol.is_some_and(|[px, py]| g_ent.masquer.contient(px, py));
        bouton_texte(toile, img, rep, theme, g_ent.masquer, "×", false, s_m, true, 10.0, densite);
        rx -= 3.0;

        rx -= w_ico;
        g_ent.separer = Zone::new(rx, y_b, w_ico, h_b);
        let s_s = survol.is_some_and(|[px, py]| g_ent.separer.contient(px, py));
        bouton_texte(toile, img, rep, theme, g_ent.separer, "↗", false, s_s, true, 9.5, densite);
        rx -= 3.0;

        rx -= w_ico;
        g_ent.zoom = Zone::new(rx, y_b, w_ico, h_b);
        let s_z = survol.is_some_and(|[px, py]| g_ent.zoom.contient(px, py));
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            g_ent.zoom,
            if est_zoome { "«" } else { "□" },
            est_zoome,
            s_z,
            true,
            9.5,
            densite,
        );
        rx -= 5.0;
    }

    if id.est_traitement_audio() {
        let w_on = 34.0;
        rx -= w_on;
        g_ent.on_off = Zone::new(rx, z_ent.y + 2.0, w_on, 18.0);
        let s_on = survol.is_some_and(|[px, py]| g_ent.on_off.contient(px, py));
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            g_ent.on_off,
            if actif { "ON" } else { "OFF" },
            actif,
            s_on,
            true,
            8.5,
            densite,
        );
        rx -= 6.0;
    }

    // Titre de la machine sérigraphié (sans crochets en thème Papier, Kinétik et Golden Hi-Fi)
    let nom_rack = id.titre_rack(eq.mode_bandes.nb_bandes());
    let (titre, fam_t, taille_t) = if matches!(
        theme.style,
        StyleTheme::Papier | StyleTheme::Kinetik | StyleTheme::GoldenHifi
    ) {
        (nom_rack, theme.police_mono.as_str(), 9.2)
    } else {
        (format!("[ {nom_rack} ]"), theme.police_mono.as_str(), 9.0)
    };
    let c_titre_rack = if let Some(c_band) = kinetik_band {
        if actif {
            if theme.mode == ModeTheme::Clair {
                crate::theme::melanger(c_band, Couleur([20, 20, 26, 255]), 0.36)
            } else {
                c_band
            }
        } else {
            theme.texte_secondaire
        }
    } else if actif {
        theme.texte
    } else {
        theme.texte_secondaire
    };
    let x_titre = led.droite() + 7.0;
    if rx > x_titre + 32.0 {
        texte(
            toile,
            img,
            rep,
            &titre,
            fam_t,
            taille_t,
            800.0,
            x_titre,
            z_ent.y + (h_ent - 11.5) * 0.5,
            c_titre_rack,
            densite,
        );
    }

    // Corps interne du rack
    let serre_pbr = matches!(theme.style, StyleTheme::Hifi | StyleTheme::GoldenHifi);
    let marge_corps = if serre_pbr { 2.0 } else { 6.0 };
    let z_corps = Zone::new(
        z_facade.x + marge_corps,
        z_ent.bas() + if serre_pbr { 2.0 } else { 5.0 },
        (z_facade.l - 2.0 * marge_corps).max(0.0),
        (z_facade.bas() - z_ent.bas() - if serre_pbr { 4.0 } else { 10.0 }).max(0.0),
    );
    match id {
        RackFxId::Egaliseur => {
            *geo_eq = peindre_egaliseur_interne(
                toile,
                img,
                rep,
                theme,
                z_corps,
                eq,
                nom_preset_eq,
                presets_eq_ouvert,
                trame,
                survol,
                densite,
                false,
                sprites_hifi,
            );
        }
        RackFxId::Compresseur => {
            peindre_corps_compresseur(
                toile,
                img,
                rep,
                theme,
                z_corps,
                effets,
                reduction_gain_db,
                survol,
                densite,
                geo_effets,
                sprites_hifi,
            );
        }
        RackFxId::Spatial => {
            peindre_corps_spatial(
                toile,
                img,
                rep,
                theme,
                z_corps,
                effets,
                trame,
                survol,
                densite,
                geo_effets,
                sprites_hifi,
            );
        }
        RackFxId::Tonalite => {
            *geo_tonalite = peindre_corps_tonalite(
                toile,
                img,
                rep,
                theme,
                z_corps,
                trame,
                survol,
                densite,
                sprites_hifi,
            );
        }
    }

    g_ent
}

/* ——— Routage des clics dans le panneau FX ——— */

/// Interprète un clic gauche dans le panneau FX.
pub fn clic_panneau_fx(
    geo: &GeometriePanneauFx,
    eq: &ReglageEq,
    effets: &ReglageEffets,
    x: f32,
    y: f32,
) -> ActionPanneauFx {
    if geo.bouton_fermer_selecteur.l > 0.0 && geo.bouton_fermer_selecteur.contient(x, y) {
        return ActionPanneauFx::FermerSelecteur;
    }
    for &(zc, id) in &geo.cartes_ajout {
        if zc.l > 0.0 && zc.contient(x, y) {
            return ActionPanneauFx::AjouterRack(id);
        }
    }
    if geo.bouton_ajouter.l > 0.0 && geo.bouton_ajouter.contient(x, y) {
        return ActionPanneauFx::OuvrirSelecteur;
    }
    if geo.bouton_dezoom.l > 0.0 && geo.bouton_dezoom.contient(x, y) {
        return ActionPanneauFx::Dezoomer;
    }
    for &(zp, id) in &geo.puces {
        if zp.l > 0.0 && zp.contient(x, y) {
            return ActionPanneauFx::BasculerPuce(id);
        }
    }
    for &(id, ent) in &geo.entetes {
        if ent.on_off.l > 0.0 && ent.on_off.contient(x, y) {
            return ActionPanneauFx::BasculerAudio(id);
        }
        if ent.zoom.l > 0.0 && ent.zoom.contient(x, y) {
            return ActionPanneauFx::Zoomer(id);
        }
        if ent.separer.l > 0.0 && ent.separer.contient(x, y) {
            return ActionPanneauFx::Separer(id);
        }
        if ent.masquer.l > 0.0 && ent.masquer.contient(x, y) {
            return ActionPanneauFx::Masquer(id);
        }
    }
    if geo.tonalite.bouton_raz.l > 0.0 && geo.tonalite.bouton_raz.contient(x, y) {
        return ActionPanneauFx::RazTonalite;
    }
    let (act_eq, cur_eq) = clic_egaliseur(&geo.eq, eq, x, y);
    if !matches!(act_eq, ActionEq::Aucune) || cur_eq.is_some() {
        return ActionPanneauFx::Eq(act_eq, cur_eq);
    }
    if let Some((reg, cur)) = clic_rack_effets(&geo.effets, effets, x, y) {
        return ActionPanneauFx::Effets(reg, cur);
    }
    ActionPanneauFx::Aucune
}

/// Clic droit sur une puce du bandeau : bascule directement le bypass audio ON/OFF.
pub fn clic_droit_panneau_fx(geo: &GeometriePanneauFx, x: f32, y: f32) -> Option<RackFxId> {
    for &(zp, id) in &geo.puces {
        if zp.l > 0.0 && zp.contient(x, y) && id.est_traitement_audio() {
            return Some(id);
        }
    }
    None
}

/// Interprète un clic gauche dans un rack FX détaché en fenêtre fille.
pub fn clic_rack_fx_seul(
    geo: &GeometrieRackSeul,
    id: RackFxId,
    eq: &ReglageEq,
    effets: &ReglageEffets,
    x: f32,
    y: f32,
) -> ActionPanneauFx {
    if geo.entete.on_off.l > 0.0 && geo.entete.on_off.contient(x, y) {
        return ActionPanneauFx::BasculerAudio(id);
    }
    if geo.tonalite.bouton_raz.l > 0.0 && geo.tonalite.bouton_raz.contient(x, y) {
        return ActionPanneauFx::RazTonalite;
    }
    let (act_eq, cur_eq) = clic_egaliseur(&geo.eq, eq, x, y);
    if !matches!(act_eq, ActionEq::Aucune) || cur_eq.is_some() {
        return ActionPanneauFx::Eq(act_eq, cur_eq);
    }
    if let Some((reg, cur)) = clic_rack_effets(&geo.effets, effets, x, y) {
        return ActionPanneauFx::Effets(reg, cur);
    }
    ActionPanneauFx::Aucune
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etat_par_defaut_est_vide() {
        let e = EtatRacksFx::default();
        assert!(e.visibles_dans_panneau().is_empty());
        assert_eq!(e.zoom, None);
    }

    #[test]
    fn bascules_visibilite_et_zoom_restent_coherentes() {
        let mut e = EtatRacksFx::default();
        e.definir_affichage(RackFxId::Egaliseur, AffichageRackFx::Visible);
        e.definir_affichage(RackFxId::Compresseur, AffichageRackFx::Visible);
        e.definir_affichage(RackFxId::Tonalite, AffichageRackFx::Visible);
        assert_eq!(
            e.visibles_dans_panneau(),
            vec![RackFxId::Egaliseur, RackFxId::Compresseur, RackFxId::Tonalite]
        );
        e.basculer_zoom(RackFxId::Compresseur);
        assert_eq!(e.zoom, Some(RackFxId::Compresseur));
        e.definir_affichage(RackFxId::Compresseur, AffichageRackFx::Masque);
        assert_eq!(e.zoom, None);
    }
}
