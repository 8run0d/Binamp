//! Format de fichier partageable pour les racks FX (`.binampfx`).
//!
//! Un `.binampfx` peut être :
//! - un fichier JSON léger (préréglage DSP complet d'égaliseur et/ou effets + couleur d'accent) ;
//! - un paquet ZIP v3 contenant `fx.json` + `images/` (façade 9-slice, knobs filmstrip, faders,
//!   VU-mètre, calques illustrés ou animés réactifs au son).

use crate::paquet::{deballer_paquet, MediasPaquet, RessourcesPaquet};
use crate::rack_fx::RackFxId;
use binamp_audio::{ReglageEq, ReglageEffets};
use serde::{Deserialize, Serialize};

/// Extension officielle des packs FX partageables.
pub const EXTENSION_FX: &str = "binampfx";

/// Version courante du schéma `.binampfx`.
pub const VERSION_SCHEMA_FX: u32 = 1;

/// Cible d'un pack FX : l'ensemble du rack ou un appareil précis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CiblePackFx {
    #[default]
    Tous,
    Egaliseur,
    Compresseur,
    Spatial,
    Tonalite,
}

impl CiblePackFx {
    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Tous => "RACK COMPLET",
            Self::Egaliseur => "ÉGALISEUR",
            Self::Compresseur => "COMPRESSEUR",
            Self::Spatial => "IMAGERIE STÉRÉO",
            Self::Tonalite => "TONALITÉ",
        }
    }

    pub fn vers_rack(self) -> Option<RackFxId> {
        match self {
            Self::Tous => None,
            Self::Egaliseur => Some(RackFxId::Egaliseur),
            Self::Compresseur => Some(RackFxId::Compresseur),
            Self::Spatial => Some(RackFxId::Spatial),
            Self::Tonalite => Some(RackFxId::Tonalite),
        }
    }
}

fn version_schema_fx_defaut() -> u32 {
    VERSION_SCHEMA_FX
}

/// Manifeste d'un pack FX partageable (`.binampfx`, JSON pur ou dans un ZIP v3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FichierFx {
    #[serde(default = "version_schema_fx_defaut")]
    pub version: u32,
    pub nom: String,
    #[serde(default)]
    pub auteur: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub cible: CiblePackFx,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq: Option<ReglageEq>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effets: Option<ReglageEffets>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medias: Option<MediasPaquet>,
}

impl FichierFx {
    pub fn depuis_json(json: &str) -> Result<Self, String> {
        let mut f: Self = serde_json::from_str(json)
            .map_err(|e| format!("Fichier .{EXTENSION_FX} invalide : {e}"))?;
        f.nom = f.nom.trim().to_string();
        if f.nom.is_empty() {
            return Err("Le pack FX doit définir un nom non vide.".into());
        }
        Ok(f)
    }

    pub fn depuis_octets(octets: &[u8]) -> Result<(Self, RessourcesPaquet), String> {
        let (json, res) = deballer_paquet(octets, &["fx.json", "manifest.json"])?;
        let f = Self::depuis_json(&json)?;
        Ok((f, res))
    }

    pub fn vers_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Sérialisation .{EXTENSION_FX} impossible : {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paquet::{ecrire_zip, FondImage, ModeAjustementImage};

    #[test]
    fn fichier_binampfx_aller_retour_json_et_zip() {
        let mut eq = ReglageEq::default();
        eq.actif = true;
        eq.bandes_db[0] = 3.5;
        let fx = FichierFx {
            version: VERSION_SCHEMA_FX,
            nom: "Studio Chaud".into(),
            auteur: "Binamp".into(),
            description: "Chaîne douce de mastering.".into(),
            cible: CiblePackFx::Tous,
            eq: Some(eq),
            effets: Some(ReglageEffets::default()),
            medias: Some(MediasPaquet {
                fond: Some(FondImage {
                    chemin: "images/rack.png".into(),
                    mode: ModeAjustementImage::Couvrir,
                    opacite: 0.85,
                    teinte: None,
                }),
                ..Default::default()
            }),
        };
        let json = fx.vers_json().expect("sérialisation .binampfx");
        let zip = ecrire_zip(&[("fx.json", json.as_bytes()), ("images/rack.png", b"PNG")])
            .expect("écriture ZIP");
        let (relu, res) = FichierFx::depuis_octets(&zip).expect("lecture paquet .binampfx");
        assert_eq!(relu.nom, "Studio Chaud");
        assert_eq!(res.obtenir("images/rack.png"), Some(b"PNG".as_slice()));
    }
}
