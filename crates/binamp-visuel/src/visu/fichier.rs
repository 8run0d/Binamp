//! Format de fichier de visualisation partageable (`.binampvisu`) :
//! permet d'enregistrer, charger et échanger une configuration complète de visualisation
//! (moteur graphique, palette ou couleurs personnalisées, affichage HUD).

use crate::paquet::{deballer_paquet, MediasPaquet, RessourcesPaquet};
use crate::theme::ThemeBinamp;
use crate::visu::palette::{CouleursVisu, PaletteVisu};
use crate::visu::ModeVisualiseur;
use serde::{Deserialize, Serialize};
use toile::Couleur;

/// Extension publique des fichiers de visualisation partageables de Binamp.
pub const EXTENSION_VISU: &str = "binampvisu";

/// Version du schéma JSON des fichiers `.binampvisu`.
pub const VERSION_SCHEMA_VISU: u32 = 1;

/// Surcharges chromatiques optionnelles d'un fichier `.binampvisu`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CouleursVisuPerso {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fond: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primaire: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondaire: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tertiaire: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grille: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crete: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_clair: Option<bool>,
}

impl CouleursVisuPerso {
    pub fn est_vide(&self) -> bool {
        self.fond.is_none()
            && self.primaire.is_none()
            && self.secondaire.is_none()
            && self.tertiaire.is_none()
            && self.grille.is_none()
            && self.crete.is_none()
            && self.mode_clair.is_none()
    }

    /// Applique ces surcharges sur un jeu `CouleursVisu` de base.
    pub fn appliquer(&self, base: &CouleursVisu) -> CouleursVisu {
        let mut c = *base;
        if let Some(ref h) = self.fond {
            c.fond = Couleur::hex(h);
        }
        if let Some(ref h) = self.primaire {
            c.primaire = Couleur::hex(h);
        }
        if let Some(ref h) = self.secondaire {
            c.secondaire = Couleur::hex(h);
        }
        if let Some(ref h) = self.grille {
            c.grille = Couleur::hex(h);
        }
        if let Some(ref h) = self.crete {
            c.crete = Couleur::hex(h);
        }
        if let Some(cl) = self.mode_clair {
            c.clair = cl;
        }
        c
    }
}

fn hex_c(c: Couleur) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0[0], c.0[1], c.0[2])
}

fn version_schema_visu_defaut() -> u32 {
    VERSION_SCHEMA_VISU
}

/// Fichier de visualisation partageable (`.binampvisu`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FichierVisu {
    #[serde(default = "version_schema_visu_defaut")]
    pub version: u32,
    pub nom: String,
    #[serde(default)]
    pub auteur: String,
    #[serde(default)]
    pub description: String,
    pub moteur: ModeVisualiseur,
    #[serde(default)]
    pub palette: PaletteVisu,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub couleurs_perso: Option<CouleursVisuPerso>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub afficher_hud: Option<bool>,
    /// Médias déclaratifs embarqués dans un paquet ZIP v3 (fond, calques animés/réactifs au son).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medias: Option<MediasPaquet>,
}

impl FichierVisu {
    /// Construit un fichier `.binampvisu` à partir de la visualisation active et du thème courant.
    pub fn depuis_etat(
        nom: impl Into<String>,
        moteur: ModeVisualiseur,
        palette: PaletteVisu,
        theme: &ThemeBinamp,
        couleurs_existantes: Option<&CouleursVisuPerso>,
        afficher_hud: bool,
    ) -> Self {
        let base = palette.couleurs(theme);
        let c = match couleurs_existantes {
            Some(cp) => cp.appliquer(&base),
            None => base,
        };
        let couleurs_perso = Some(CouleursVisuPerso {
            fond: Some(hex_c(c.fond)),
            primaire: Some(hex_c(c.primaire)),
            secondaire: Some(hex_c(c.secondaire)),
            tertiaire: None,
            grille: Some(hex_c(c.grille)),
            crete: Some(hex_c(c.crete)),
            mode_clair: Some(c.clair),
        });
        Self {
            version: VERSION_SCHEMA_VISU,
            nom: nom.into(),
            auteur: "Binamp".into(),
            description: format!("Préréglage {} ({})", moteur.etiquette(), palette.etiquette()),
            moteur,
            palette,
            couleurs_perso,
            afficher_hud: Some(afficher_hud),
            medias: None,
        }
    }

    pub fn depuis_json(json: &str) -> Result<Self, String> {
        let mut f: Self = serde_json::from_str(json)
            .map_err(|e| format!("Fichier .{EXTENSION_VISU} invalide : {e}"))?;
        f.nom = f.nom.trim().to_string();
        if f.nom.is_empty() {
            return Err("La visualisation doit définir un nom non vide.".into());
        }
        Ok(f)
    }

    pub fn depuis_octets(octets: &[u8]) -> Result<(Self, RessourcesPaquet), String> {
        let (json, res) = deballer_paquet(octets, &["visu.json", "manifest.json"])?;
        let f = Self::depuis_json(&json)?;
        Ok((f, res))
    }

    pub fn vers_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Sérialisation .{EXTENSION_VISU} impossible : {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fichier_binampvisu_aller_retour_json_et_application() {
        let theme = ThemeBinamp::default();
        let fv = FichierVisu::depuis_etat(
            "Grille Néon",
            ModeVisualiseur::GrillePerspective,
            PaletteVisu::Accent,
            &theme,
            None,
            true,
        );
        let json = fv.vers_json().expect("sérialisation .binampvisu");
        let relu = FichierVisu::depuis_json(&json).expect("lecture .binampvisu");
        assert_eq!(relu.nom, "Grille Néon");
        assert_eq!(relu.moteur, ModeVisualiseur::GrillePerspective);
        assert_eq!(relu.afficher_hud, Some(true));
        let base = PaletteVisu::NoirEtBlanc.couleurs(&theme);
        let applique = relu
            .couleurs_perso
            .as_ref()
            .expect("couleurs présentes")
            .appliquer(&base);
        assert_eq!(applique.primaire, PaletteVisu::Accent.couleurs(&theme).primaire);
    }
}
