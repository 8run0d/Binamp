//! Thème minimalisme militaire paramétrable, budget graphique et rampes thermiques du spectrogramme.

use serde::{Deserialize, Serialize};
use toile::Couleur;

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

/// Palette complète calculée à partir du mode, de la couleur d'accent et du budget graphique.
#[derive(Clone, Debug)]
pub struct ThemeBinamp {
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
    /// Intensité globale de l'effet lueur (glow) sur les accents (0.0 = désactivé, 1.0 = fort).
    pub glow_accent: f32,
    pub police_sans: String,
    pub police_mono: String,
}

impl Default for ThemeBinamp {
    fn default() -> Self {
        let accent = ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT];
        Self::construire(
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
        let texte_sur_accent = if luma_accent > 155.0 {
            Couleur([10, 11, 13, 255])
        } else {
            Couleur([248, 248, 248, 255])
        };

        match mode {
            ModeTheme::Sombre => Self {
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
                glow_accent: 0.55,
                police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                police_mono: "DejaVu Sans Mono, monospace".into(),
            },
            ModeTheme::Clair => Self {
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
                glow_accent: 0.55,
                police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                police_mono: "DejaVu Sans Mono, monospace".into(),
            },
        }
    }

    pub fn appliquer_preset(&mut self, idx: usize) {
        let p = ACCENTS_PROPOSES[idx % ACCENTS_PROPOSES.len()];
        *self = Self::construire(self.mode, self.budget, p.sombre, p.clair);
    }

    pub fn avec_mode(&self, mode: ModeTheme) -> Self {
        Self::construire(mode, self.budget, self.accent_sombre, self.accent_clair)
    }

    pub fn avec_budget(&self, budget: BudgetGraphique) -> Self {
        Self::construire(self.mode, budget, self.accent_sombre, self.accent_clair)
            .avec_glow(self.glow_accent)
    }

    pub fn avec_glow(mut self, glow: f32) -> Self {
        self.glow_accent = glow.clamp(0.0, 1.0);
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
