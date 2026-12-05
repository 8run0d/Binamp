//! Palettes chromatiques dédiées aux visualisations audio :
//! Accent, Monochrome, Noir & Blanc, Duo, Gradient et Halo réaliste.

use crate::theme::{melanger, ModeTheme, StyleTheme, ThemeBinamp};
use serde::{Deserialize, Serialize};
use toile::{Couleur, Melange};

/// Six palettes sélectionnables directement dans le panneau Visualisation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaletteVisu {
    /// Couleur d'accent du thème + crêtes lumineuses.
    #[default]
    Accent,
    /// Monochrome argent / graphite haute précision.
    Monochrome,
    /// Noir et blanc pur à contraste maximal.
    NoirEtBlanc,
    /// Couleur d'accent + seconde couleur froide complémentaire.
    Duo,
    /// Gradient spectral maîtrisé (profond → accent → ambre/or → blanc).
    Gradient,
    /// Halos optiques réalistes (tungstène chaud, cyan optique, prisme doux).
    HaloRealiste,
}

impl PaletteVisu {
    pub const TOUTES: [PaletteVisu; 6] = [
        Self::Accent,
        Self::Monochrome,
        Self::NoirEtBlanc,
        Self::Duo,
        Self::Gradient,
        Self::HaloRealiste,
    ];

    pub fn suivante(self) -> Self {
        match self {
            Self::Accent => Self::Monochrome,
            Self::Monochrome => Self::NoirEtBlanc,
            Self::NoirEtBlanc => Self::Duo,
            Self::Duo => Self::Gradient,
            Self::Gradient => Self::HaloRealiste,
            Self::HaloRealiste => Self::Accent,
        }
    }

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Accent => "ACCENT",
            Self::Monochrome => "MONO",
            Self::NoirEtBlanc => "N&B",
            Self::Duo => "DUO",
            Self::Gradient => "GRADIENT",
            Self::HaloRealiste => "HALO",
        }
    }

    /// Résout les couleurs concrètes pour une visualisation donnée.
    pub fn couleurs(self, theme: &ThemeBinamp) -> CouleursVisu {
        if theme.mode == ModeTheme::Clair {
            let [ar, ag, ab] = theme.accent_clair;
            let accent = theme.accent;
            // Complémentaire froide foncée lisible sur papier teinté (luminance basse)
            let comp = {
                let r = ((255u8.saturating_sub(ar)) as f32 * 0.22 + 14.0).clamp(16.0, 68.0) as u8;
                let g = ((255u8.saturating_sub(ag / 2)) as f32 * 0.34 + 20.0).clamp(48.0, 102.0) as u8;
                let b = ((255u8.saturating_sub(ab / 2)) as f32 * 0.48 + 32.0).clamp(92.0, 148.0) as u8;
                Couleur([r, g, b, 240])
            };
            let fond_papier = if theme.style == StyleTheme::Papier {
                theme.surface_ecran
            } else {
                Couleur([216, 212, 204, 255])
            };
            let grille_papier = if theme.style == StyleTheme::Papier {
                theme.grille
            } else {
                Couleur([182, 178, 170, 255])
            };

            return match self {
                Self::Accent => CouleursVisu {
                    fond: fond_papier,
                    grille: grille_papier,
                    primaire: accent,
                    secondaire: Couleur([44, 48, 56, 235]),
                    crete: Couleur([14, 16, 20, 255]),
                    halo_a: accent.alpha(0.22),
                    halo_b: Couleur([48, 52, 62, 54]),
                    palette: self,
                    clair: true,
                },
                Self::Monochrome => CouleursVisu {
                    fond: fond_papier,
                    grille: grille_papier,
                    primaire: Couleur([24, 26, 32, 248]),
                    secondaire: Couleur([96, 100, 108, 220]),
                    crete: Couleur([8, 10, 14, 255]),
                    halo_a: Couleur([34, 38, 46, 56]),
                    halo_b: Couleur([90, 96, 108, 38]),
                    palette: self,
                    clair: true,
                },
                Self::NoirEtBlanc => CouleursVisu {
                    fond: Couleur([222, 219, 213, 255]),
                    grille: grille_papier,
                    primaire: Couleur([10, 10, 12, 255]),
                    secondaire: Couleur([86, 86, 90, 235]),
                    crete: Couleur([0, 0, 0, 255]),
                    halo_a: Couleur([16, 16, 20, 48]),
                    halo_b: Couleur([72, 72, 76, 34]),
                    palette: self,
                    clair: true,
                },
                Self::Duo => CouleursVisu {
                    fond: fond_papier,
                    grille: grille_papier,
                    primaire: accent,
                    secondaire: comp,
                    crete: Couleur([14, 16, 22, 255]),
                    halo_a: accent.alpha(0.22),
                    halo_b: comp.alpha(0.20),
                    palette: self,
                    clair: true,
                },
                Self::Gradient => CouleursVisu {
                    fond: fond_papier,
                    grille: grille_papier,
                    primaire: accent,
                    secondaire: Couleur([168, 88, 16, 240]),
                    crete: Couleur([18, 14, 24, 255]),
                    halo_a: accent.alpha(0.22),
                    halo_b: Couleur([168, 88, 16, 48]),
                    palette: self,
                    clair: true,
                },
                Self::HaloRealiste => CouleursVisu {
                    fond: fond_papier,
                    grille: grille_papier,
                    primaire: Couleur([154, 74, 24, 245]),
                    secondaire: Couleur([28, 92, 152, 230]),
                    crete: Couleur([20, 18, 16, 255]),
                    halo_a: Couleur([178, 92, 34, 58]),
                    halo_b: Couleur([38, 104, 168, 48]),
                    palette: self,
                    clair: true,
                },
            };
        }

        let [ar, ag, ab] = theme.accent_sombre;
        let accent = Couleur([ar, ag, ab, 255]);
        // Couleur complémentaire froide calculée par rotation simple
        let comp = Couleur([
            (255u8.saturating_sub(ar)).max(40),
            ((ag as u16 + 170).min(235)) as u8,
            (255u8.saturating_sub(ab / 2)).max(185),
            255,
        ]);

        let fond_sombre = if theme.style == StyleTheme::Papier {
            theme.surface_ecran
        } else {
            Couleur([4, 4, 6, 255])
        };
        let grille_sombre = if theme.style == StyleTheme::Papier {
            theme.grille
        } else {
            Couleur([24, 26, 32, 255])
        };

        match self {
            Self::Accent => CouleursVisu {
                fond: fond_sombre,
                grille: grille_sombre,
                primaire: accent,
                secondaire: if theme.style == StyleTheme::Papier {
                    theme.texte
                } else {
                    Couleur([214, 218, 226, 230])
                },
                crete: if theme.style == StyleTheme::Papier {
                    Couleur([249, 245, 216, 255])
                } else {
                    Couleur([255, 255, 255, 255])
                },
                halo_a: accent.alpha(0.24),
                halo_b: Couleur([242, 245, 252, 46]),
                palette: self,
                clair: false,
            },
            Self::Monochrome => CouleursVisu {
                fond: Couleur([4, 4, 5, 255]),
                grille: Couleur([24, 25, 28, 255]),
                primaire: Couleur([232, 235, 240, 248]),
                secondaire: Couleur([128, 132, 140, 215]),
                crete: Couleur([255, 255, 255, 255]),
                halo_a: Couleur([235, 240, 248, 44]),
                halo_b: Couleur([165, 172, 184, 30]),
                palette: self,
                clair: false,
            },
            Self::NoirEtBlanc => CouleursVisu {
                fond: Couleur([0, 0, 0, 255]),
                grille: Couleur([22, 22, 22, 255]),
                primaire: Couleur([255, 255, 255, 255]),
                secondaire: Couleur([156, 156, 156, 230]),
                crete: Couleur([255, 255, 255, 255]),
                halo_a: Couleur([255, 255, 255, 36]),
                halo_b: Couleur([205, 205, 205, 24]),
                palette: self,
                clair: false,
            },
            Self::Duo => CouleursVisu {
                fond: Couleur([4, 5, 8, 255]),
                grille: Couleur([24, 28, 38, 255]),
                primaire: accent,
                secondaire: comp,
                crete: Couleur([252, 254, 255, 255]),
                halo_a: accent.alpha(0.24),
                halo_b: comp.alpha(0.20),
                palette: self,
                clair: false,
            },
            Self::Gradient => CouleursVisu {
                fond: Couleur([4, 4, 7, 255]),
                grille: Couleur([24, 26, 36, 255]),
                primaire: accent,
                secondaire: Couleur([255, 174, 62, 240]),
                crete: Couleur([255, 252, 240, 255]),
                halo_a: Couleur([255, 102, 48, 52]),
                halo_b: Couleur([255, 208, 108, 42]),
                palette: self,
                clair: false,
            },
            Self::HaloRealiste => CouleursVisu {
                fond: Couleur([3, 4, 6, 255]),
                grille: Couleur([20, 24, 32, 255]),
                primaire: Couleur([255, 214, 168, 245]),
                secondaire: Couleur([146, 204, 255, 225]),
                crete: Couleur([255, 252, 246, 255]),
                halo_a: Couleur([255, 164, 96, 58]),
                halo_b: Couleur([108, 182, 255, 48]),
                palette: self,
                clair: false,
            },
        }
    }
}

/// Jeu de couleurs prêt à l'emploi pour chaque moteur de visualisation.
#[derive(Clone, Copy, Debug)]
pub struct CouleursVisu {
    pub fond: Couleur,
    pub grille: Couleur,
    pub primaire: Couleur,
    pub secondaire: Couleur,
    pub crete: Couleur,
    pub halo_a: Couleur,
    pub halo_b: Couleur,
    pub palette: PaletteVisu,
    pub clair: bool,
}

impl CouleursVisu {
    /// Mode de mélange optique adapté au fond : additif sur noir, normal sur papier clair.
    #[inline]
    pub fn melange(&self) -> Melange {
        if self.clair {
            Melange::Normal
        } else {
            Melange::Ajouter
        }
    }

    /// Échantillonne une rampe continue `t` dans `0..=1` (pour spectrogrammes, intensités, fréquences).
    #[inline]
    pub fn rampe(&self, t: f32) -> Couleur {
        let x = t.clamp(0.0, 1.0);
        if self.clair {
            let sec = self.secondaire.alpha(1.0);
            let pri = self.primaire.alpha(1.0);
            let crete = self.crete.alpha(1.0);
            return match self.palette {
                PaletteVisu::NoirEtBlanc => melanger(self.fond, crete, x.powf(1.15)),
                PaletteVisu::Monochrome => {
                    if x < 0.55 {
                        melanger(self.fond, sec, (x / 0.55).powf(1.15))
                    } else if x < 0.88 {
                        melanger(sec, pri, (x - 0.55) / 0.33)
                    } else {
                        melanger(pri, crete, (x - 0.88) / 0.12)
                    }
                }
                PaletteVisu::Duo => {
                    let doux = melanger(self.fond, sec, 0.28);
                    if x < 0.10 {
                        melanger(self.fond, doux, x / 0.10)
                    } else if x < 0.55 {
                        melanger(doux, sec, (x - 0.10) / 0.45)
                    } else if x < 0.86 {
                        melanger(sec, pri, (x - 0.55) / 0.31)
                    } else {
                        melanger(pri, crete, (x - 0.86) / 0.14)
                    }
                }
                PaletteVisu::Gradient => {
                    let doux = melanger(self.fond, sec, 0.32);
                    if x < 0.12 {
                        melanger(self.fond, doux, x / 0.12)
                    } else if x < 0.48 {
                        melanger(doux, sec, (x - 0.12) / 0.36)
                    } else if x < 0.84 {
                        melanger(sec, pri, (x - 0.48) / 0.36)
                    } else {
                        melanger(pri, crete, (x - 0.84) / 0.16)
                    }
                }
                PaletteVisu::HaloRealiste => {
                    let brume = melanger(self.fond, sec, 0.30);
                    if x < 0.12 {
                        melanger(self.fond, brume, x / 0.12)
                    } else if x < 0.48 {
                        melanger(brume, sec, (x - 0.12) / 0.36)
                    } else if x < 0.82 {
                        melanger(sec, pri, (x - 0.48) / 0.34)
                    } else {
                        melanger(pri, crete, (x - 0.82) / 0.18)
                    }
                }
                PaletteVisu::Accent => {
                    let doux = melanger(self.fond, sec, 0.25);
                    if x < 0.10 {
                        melanger(self.fond, doux, x / 0.10)
                    } else if x < 0.48 {
                        melanger(doux, sec, (x - 0.10) / 0.38)
                    } else if x < 0.82 {
                        melanger(sec, pri, (x - 0.48) / 0.34)
                    } else {
                        melanger(pri, crete, (x - 0.82) / 0.18)
                    }
                }
            };
        }
        match self.palette {
            PaletteVisu::NoirEtBlanc => {
                let g = (x.powf(1.15) * 255.0).round() as u8;
                Couleur([g, g, g, 255])
            }
            PaletteVisu::Monochrome => {
                let g = (10.0 + x.powf(1.25) * 238.0).round() as u8;
                Couleur([g, g, g.saturating_add(4), 255])
            }
            PaletteVisu::Duo => {
                if x < 0.10 {
                    melanger(self.fond, self.secondaire.alpha(1.0), x * 2.5)
                } else if x < 0.55 {
                    melanger(
                        melanger(self.fond, self.secondaire, 0.35),
                        self.secondaire,
                        (x - 0.10) / 0.45,
                    )
                } else if x < 0.88 {
                    melanger(self.secondaire, self.primaire, (x - 0.55) / 0.33)
                } else {
                    melanger(self.primaire, self.crete, (x - 0.88) / 0.12)
                }
            }
            PaletteVisu::Gradient => {
                let profond = Couleur([24, 14, 42, 255]);
                let ambre = Couleur([255, 168, 42, 255]);
                if x < 0.12 {
                    melanger(self.fond, profond, x / 0.12)
                } else if x < 0.48 {
                    melanger(profond, self.primaire, (x - 0.12) / 0.36)
                } else if x < 0.84 {
                    melanger(self.primaire, ambre, (x - 0.48) / 0.36)
                } else {
                    melanger(ambre, self.crete, (x - 0.84) / 0.16)
                }
            }
            PaletteVisu::HaloRealiste => {
                let nuit_optique = Couleur([14, 24, 44, 255]);
                let bleu_optique = Couleur([64, 148, 224, 255]);
                let tungstene = Couleur([255, 142, 58, 255]);
                if x < 0.12 {
                    melanger(self.fond, nuit_optique, x / 0.12)
                } else if x < 0.45 {
                    melanger(nuit_optique, bleu_optique, (x - 0.12) / 0.33)
                } else if x < 0.82 {
                    melanger(bleu_optique, tungstene, (x - 0.45) / 0.37)
                } else {
                    melanger(tungstene, self.crete, (x - 0.82) / 0.18)
                }
            }
            PaletteVisu::Accent => {
                let sombre = melanger(self.fond, self.primaire, 0.28);
                if x < 0.10 {
                    melanger(self.fond, sombre, x / 0.10)
                } else if x < 0.78 {
                    melanger(sombre, self.primaire, (x - 0.10) / 0.68)
                } else {
                    melanger(self.primaire, self.crete, (x - 0.78) / 0.22)
                }
            }
        }
    }
}
