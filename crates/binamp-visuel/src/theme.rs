//! Thèmes visuels de Binamp (`Binamp Classique` et `Papier`), budget graphique et rampes du spectrogramme.

use serde::{Deserialize, Serialize};
use toile::Couleur;

/// Famille esthétique du lecteur :
/// - `Classique` (« Binamp Classique ») : minimalisme technique à angles droits, biseaux fins et lueur d'accent.
/// - `Papier` (« Papier ») : papier chaud façon pochette 70s/80s, coins arrondis organiques, encre anthracite/crème et zéro néon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StyleTheme {
    #[default]
    Classique,
    Papier,
}

impl StyleTheme {
    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Classique => "BINAMP CLASSIQUE",
            Self::Papier => "PAPIER",
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Classique => "Binamp Classique",
            Self::Papier => "Papier",
        }
    }

    #[inline]
    pub fn est_papier(self) -> bool {
        self == Self::Papier
    }

    /// Climat naturel proposé à l'activation du thème.
    pub fn mode_defaut(self) -> ModeTheme {
        match self {
            Self::Classique => ModeTheme::Sombre,
            Self::Papier => ModeTheme::Clair,
        }
    }

    /// Palette des 6 couleurs d'accent proposées pour ce thème.
    pub fn accents(self) -> &'static [AccentPreset] {
        match self {
            Self::Classique => ACCENTS_PROPOSES,
            Self::Papier => ACCENTS_PAPIER,
        }
    }

    /// Couleur d'accent par défaut de ce thème.
    pub fn accent_defaut(self) -> AccentPreset {
        match self {
            Self::Classique => ACCENTS_PROPOSES[INDEX_ACCENT_DEFAUT],
            Self::Papier => ACCENTS_PAPIER[0],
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

/// Six couleurs d'accent du thème Papier (palette éditoriale chaude, inspirée des pochettes 70s/80s).
pub const ACCENTS_PAPIER: &[AccentPreset] = &[
    AccentPreset {
        nom: "Vermillon",
        sombre: [238, 82, 37],
        clair: [196, 70, 43],
    },
    AccentPreset {
        nom: "Vert",
        sombre: [156, 222, 61],
        clair: [96, 152, 46],
    },
    AccentPreset {
        nom: "Jaune",
        sombre: [249, 220, 41],
        clair: [188, 146, 12],
    },
    AccentPreset {
        nom: "Orange",
        sombre: [255, 157, 69],
        clair: [212, 104, 18],
    },
    AccentPreset {
        nom: "Bleu Ardoise",
        sombre: [163, 187, 245],
        clair: [69, 87, 124],
    },
    AccentPreset {
        nom: "Rose",
        sombre: [255, 162, 196],
        clair: [182, 86, 122],
    },
];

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
    pub police_sans: String,
    pub police_mono: String,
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

        if style == StyleTheme::Papier {
            // Encre contrastée AA sur toute teinte d'accent (anthracite ou crème Timpanu, jamais noir/blanc cru)
            let texte_sur_accent = if luma_accent > 152.0 {
                Couleur([49, 52, 59, 255])
            } else {
                Couleur([249, 245, 216, 255])
            };
            return match mode {
                ModeTheme::Clair => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Papier chaud crème (palette Jour Timplanning)
                    fond: Couleur([248, 244, 235, 255]),
                    surface: Couleur([242, 236, 221, 255]),
                    surface_haute: Couleur([254, 252, 248, 255]),
                    surface_ecran: Couleur([235, 228, 210, 255]),
                    bord: Couleur([198, 190, 174, 255]),
                    bord_fort: Couleur([132, 128, 120, 255]),
                    texte: Couleur([49, 52, 59, 255]),
                    texte_secondaire: Couleur([92, 95, 102, 255]),
                    texte_discret: Couleur([128, 126, 118, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([254, 252, 248, 255]), accent, 0.16),
                    bouton_fond: Couleur([254, 252, 248, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([220, 213, 198, 255]),
                    ombre_encre: Couleur([49, 52, 59, 44]),
                    rayon_panneau: 10.0,
                    rayon_bouton: 7.0,
                    glow_accent: 0.0,
                    police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                    police_mono: "DejaVu Sans Mono, monospace".into(),
                },
                ModeTheme::Sombre => Self {
                    style,
                    mode,
                    budget,
                    accent_sombre,
                    accent_clair,
                    // Carton anthracite & encre crème (palette Nuit Timplanning)
                    fond: Couleur([46, 49, 56, 255]),
                    surface: Couleur([35, 37, 43, 255]),
                    surface_haute: Couleur([56, 59, 67, 255]),
                    surface_ecran: Couleur([28, 30, 35, 255]),
                    bord: Couleur([74, 77, 86, 255]),
                    bord_fort: Couleur([112, 115, 126, 255]),
                    texte: Couleur([249, 245, 216, 255]),
                    texte_secondaire: Couleur([184, 180, 166, 255]),
                    texte_discret: Couleur([136, 134, 124, 255]),
                    accent,
                    accent_vif,
                    accent_sombre_fond: melanger(Couleur([46, 49, 56, 255]), accent, 0.24),
                    bouton_fond: Couleur([52, 55, 63, 255]),
                    bouton_survol: accent,
                    bouton_texte_survol: texte_sur_accent,
                    grille: Couleur([60, 63, 72, 255]),
                    ombre_encre: Couleur([16, 18, 22, 130]),
                    rayon_panneau: 10.0,
                    rayon_bouton: 7.0,
                    glow_accent: 0.0,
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
                police_sans: "Hanken Grotesk, Noto Sans, sans-serif".into(),
                police_mono: "DejaVu Sans Mono, monospace".into(),
            },
        }
    }

    /// Calcule un rayon de coin proportionné à la boîte : toujours 0 en `Binamp Classique`,
    /// borné à la petite dimension en `Papier` (pour garder des petits coins sur les petites cartes).
    #[inline]
    pub fn rayon_boite(&self, l: f32, h: f32, base: f32) -> f32 {
        if self.style == StyleTheme::Classique || base <= 0.0 {
            return 0.0;
        }
        let min_dim = l.min(h).max(0.0);
        base.min(min_dim * 0.36)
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

    pub fn avec_mode(&self, mode: ModeTheme) -> Self {
        Self::construire_avec_style(
            self.style,
            mode,
            self.budget,
            self.accent_sombre,
            self.accent_clair,
        )
        .avec_glow(self.glow_accent)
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
        self.glow_accent = if self.style == StyleTheme::Papier {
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
    fn theme_papier_jour_et_nuit_sans_lueur_et_arrondi() {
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
        assert!(jour.rayon_panneau > 0.0);
        assert!(jour.rayon_boite(16.0, 16.0, 10.0) <= 6.0);
        assert_eq!(jour.fond, Couleur([248, 244, 235, 255]));
        assert_eq!(jour.texte, Couleur([49, 52, 59, 255]));

        let nuit = jour.avec_mode(ModeTheme::Sombre);
        assert_eq!(nuit.style, StyleTheme::Papier);
        assert_eq!(nuit.glow_accent, 0.0);
        assert_eq!(nuit.fond, Couleur([46, 49, 56, 255]));
        assert_eq!(nuit.texte, Couleur([249, 245, 216, 255]));
    }

    #[test]
    fn theme_classique_angles_droits_et_lueur() {
        let cls = ThemeBinamp::default();
        assert_eq!(cls.style, StyleTheme::Classique);
        assert_eq!(cls.rayon_boite(200.0, 80.0, 10.0), 0.0);
        assert!(cls.glow_accent > 0.0);
    }
}
