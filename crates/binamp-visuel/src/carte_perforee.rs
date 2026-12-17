//! Décoration musicale « Carte perforée en accordéon Z » :
//! - vue de face d'un carton perforé d'orgue de Barbarie / boîte à musique qui se déplie
//!   en accordéon « Z » avant de glisser dans une fente suggérée en sortie de cadre ;
//! - angles droits nets sur le papier et les perforations (carton massicoté) ;
//! - cinématique 3D continue en Z : pile empilée en bas, deux volets en dépliage actif
//!   au centre (perspective trapézoïdale, alternance pli montagne / pli vallée, ombrage
//!   directionnel), puis bande à plat en haut avec perforations biseautées, trous
//!   d'entraînement latéraux, lignes de guidage et numéros de mesure ;
//! - trois finitions matérielles (`CartonIvoire`, `KraftAtelier`, `PapierNoirOr`),
//!   adaptation Clair / Sombre et surcharges optionnelles `.binampdeco`.

use crate::deco::PaletteDecoPerso;
use crate::dessin::{ligne, rect, Zone};
use crate::theme::{melanger, ModeTheme, ThemeBinamp};
use serde::{Deserialize, Serialize};
use toile::{Couleur, Image};

/// Nombre de volets sur un cycle complet de partition (pair pour préserver l'alternance montagne/vallée).
const PERIODE_VOLETS: i32 = 64;
/// Facteur de conversion entre `etat.phase` et l'avancement en nombre de volets.
const FACTEUR_PHASE_VOLETS: f32 = 0.24;
/// Largeur (en volets) de la zone de dépliage actif en accordéon Z.
const LARGEUR_ZONE_Z: f32 = 2.0;
/// Rapport entre la hauteur verticale de la zone Z et la longueur dépliée `L` d'un volet.
const RATIO_HAUTEUR_Z_SUR_VOLET: f32 = 1.15;
/// Nombre de pistes de notes sur la largeur utile du carton.
const NB_PISTES_NOTES: usize = 12;
/// Nombre de pas rythmiques par volet.
const PAS_PAR_VOLET: usize = 8;
/// Nombre de tranches de carton empilées visibles dans la pile inférieure.
const NB_TRANCHES_PILE: usize = 5;
/// Amplitude relative de la perspective trapézoïdale aux sommets des plis montagne/vallée.
const FORCE_PERSPECTIVE_Z: f32 = 0.085;

/// Finition matérielle de la carte perforée en accordéon Z.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StyleCartePerforee {
    /// Carton manille / ivoire chaud d'orgue de Barbarie, filet sépia/vermillon, trous profonds chauds.
    #[default]
    CartonIvoire,
    /// Carton kraft brun clair fibreux, encre anthracite, trous sombres.
    KraftAtelier,
    /// Papier noir mat de papeterie de nuit, repères crème / or champagne, trous bordés clair.
    PapierNoirOr,
}

impl StyleCartePerforee {
    pub const TOUS: [Self; 3] = [
        Self::CartonIvoire,
        Self::KraftAtelier,
        Self::PapierNoirOr,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::CartonIvoire => "CARTON IVOIRE",
            Self::KraftAtelier => "KRAFT ATELIER",
            Self::PapierNoirOr => "NOIR & OR",
        }
    }

    pub fn suivant(self) -> Self {
        let idx = Self::TOUS.iter().position(|&s| s == self).unwrap_or(0);
        Self::TOUS[(idx + 1) % Self::TOUS.len()]
    }
}

/// Géométrie calculée de la carte perforée (cadre global et fente de sortie en haut).
#[derive(Clone, Copy, Debug, Default)]
pub struct GeometrieCartePerforee {
    pub cadre: Zone,
    pub fente: Zone,
}

/// État instantané alimentant le rendu et la réactivité audio de la carte perforée.
#[derive(Clone, Copy, Debug)]
pub struct EtatCartePerforee<'a> {
    pub phase: f32,
    pub progression: f32,
    pub en_lecture: bool,
    pub energie: f32,
    pub bandes: &'a [f32],
    pub titre: &'a str,
    pub format_audio: &'a str,
}

impl Default for EtatCartePerforee<'static> {
    fn default() -> Self {
        Self {
            phase: 0.0,
            progression: 0.0,
            en_lecture: false,
            energie: 0.0,
            bandes: &[],
            titre: "",
            format_audio: "",
        }
    }
}

/// Palette complète calculée pour un style de carton, un climat et une surcharge `.binampdeco`.
struct PaletteCarte {
    papier: Couleur,
    papier_lumiere: Couleur,
    papier_ombre: Couleur,
    bord_papier: Couleur,
    tranche_carton: Couleur,
    pli_montagne: Couleur,
    pli_vallee: Couleur,
    rainage_plat: Couleur,
    encre_portee: Couleur,
    encre_marge: Couleur,
    encre_accent: Couleur,
    trou_fond: Couleur,
    trou_biseau_haut: Couleur,
    trou_biseau_bas: Couleur,
    fente_fond: Couleur,
    fente_levre: Couleur,
    fibre_clair: Couleur,
    fibre_sombre: Couleur,
    ombre_portee: Couleur,
}

fn palette_carte(
    style: StyleCartePerforee,
    theme: &ThemeBinamp,
    perso: Option<&PaletteDecoPerso>,
) -> PaletteCarte {
    let clair = theme.mode == ModeTheme::Clair;
    let mut pal = match style {
        StyleCartePerforee::CartonIvoire => {
            let papier = if clair {
                Couleur([242, 232, 206, 255])
            } else {
                Couleur([224, 212, 184, 255])
            };
            PaletteCarte {
                papier,
                papier_lumiere: melanger(papier, Couleur([255, 252, 242, 255]), 0.42),
                papier_ombre: melanger(papier, Couleur([116, 94, 68, 255]), 0.50),
                bord_papier: if clair {
                    Couleur([154, 134, 102, 255])
                } else {
                    Couleur([124, 108, 82, 255])
                },
                tranche_carton: Couleur([192, 174, 138, 255]),
                pli_montagne: Couleur([255, 250, 236, 235]),
                pli_vallee: Couleur([96, 76, 52, 225]),
                rainage_plat: Couleur([162, 142, 110, 110]),
                encre_portee: Couleur([148, 126, 96, 110]),
                encre_marge: Couleur([158, 72, 48, 195]),
                encre_accent: Couleur([188, 66, 40, 255]),
                trou_fond: if clair {
                    Couleur([38, 30, 24, 255])
                } else {
                    Couleur([18, 15, 13, 255])
                },
                trou_biseau_haut: Couleur([146, 124, 92, 220]),
                trou_biseau_bas: Couleur([255, 248, 230, 145]),
                fente_fond: if clair {
                    Couleur([28, 23, 20, 245])
                } else {
                    Couleur([8, 7, 7, 250])
                },
                fente_levre: if clair {
                    Couleur([255, 252, 245, 210])
                } else {
                    Couleur([178, 168, 152, 135])
                },
                fibre_clair: Couleur([255, 250, 238, 28]),
                fibre_sombre: Couleur([132, 108, 76, 22]),
                ombre_portee: Couleur([26, 20, 14, if clair { 46 } else { 112 }]),
            }
        }
        StyleCartePerforee::KraftAtelier => {
            let papier = if clair {
                Couleur([206, 175, 134, 255])
            } else {
                Couleur([186, 156, 116, 255])
            };
            PaletteCarte {
                papier,
                papier_lumiere: melanger(papier, Couleur([242, 222, 192, 255]), 0.36),
                papier_ombre: melanger(papier, Couleur([84, 60, 36, 255]), 0.54),
                bord_papier: Couleur([112, 86, 56, 255]),
                tranche_carton: Couleur([152, 120, 82, 255]),
                pli_montagne: Couleur([242, 224, 196, 215]),
                pli_vallee: Couleur([72, 52, 32, 235]),
                rainage_plat: Couleur([118, 92, 62, 125]),
                encre_portee: Couleur([64, 54, 44, 105]),
                encre_marge: Couleur([52, 46, 40, 205]),
                encre_accent: Couleur([184, 78, 34, 255]),
                trou_fond: if clair {
                    Couleur([32, 25, 20, 255])
                } else {
                    Couleur([16, 13, 10, 255])
                },
                trou_biseau_haut: Couleur([118, 90, 58, 225]),
                trou_biseau_bas: Couleur([236, 214, 182, 135]),
                fente_fond: if clair {
                    Couleur([24, 20, 17, 245])
                } else {
                    Couleur([8, 7, 6, 250])
                },
                fente_levre: if clair {
                    Couleur([246, 236, 220, 190])
                } else {
                    Couleur([164, 146, 124, 130])
                },
                fibre_clair: Couleur([244, 224, 194, 34]),
                fibre_sombre: Couleur([86, 62, 38, 32]),
                ombre_portee: Couleur([22, 16, 10, if clair { 50 } else { 118 }]),
            }
        }
        StyleCartePerforee::PapierNoirOr => {
            let papier = if clair {
                Couleur([38, 38, 43, 255])
            } else {
                Couleur([30, 31, 36, 255])
            };
            PaletteCarte {
                papier,
                papier_lumiere: Couleur([64, 64, 72, 255]),
                papier_ombre: Couleur([12, 12, 15, 255]),
                bord_papier: Couleur([166, 142, 94, 225]),
                tranche_carton: Couleur([74, 68, 56, 255]),
                pli_montagne: Couleur([226, 198, 136, 195]),
                pli_vallee: Couleur([6, 6, 8, 245]),
                rainage_plat: Couleur([186, 160, 106, 95]),
                encre_portee: Couleur([212, 184, 124, 92]),
                encre_marge: Couleur([226, 196, 132, 205]),
                encre_accent: Couleur([244, 212, 138, 255]),
                trou_fond: Couleur([7, 7, 9, 255]),
                trou_biseau_haut: Couleur([214, 186, 126, 150]),
                trou_biseau_bas: Couleur([96, 88, 72, 145]),
                fente_fond: Couleur([4, 4, 6, 255]),
                fente_levre: Couleur([228, 200, 138, 175]),
                fibre_clair: Couleur([224, 198, 140, 16]),
                fibre_sombre: Couleur([0, 0, 0, 36]),
                ombre_portee: Couleur([0, 0, 0, if clair { 64 } else { 138 }]),
            }
        }
    };

    if let Some(p) = perso {
        if let Some(c) = p.coque_couleur() {
            pal.papier = c;
            pal.papier_lumiere = melanger(c, Couleur([255, 255, 255, 255]), 0.34);
            pal.papier_ombre = melanger(c, Couleur([0, 0, 0, 255]), 0.48);
            pal.tranche_carton = melanger(c, Couleur([0, 0, 0, 255]), 0.22);
            pal.bord_papier = melanger(c, Couleur([0, 0, 0, 255]), 0.38);
        }
        if let Some(b) = p.biseau_couleur() {
            pal.pli_montagne = b;
            pal.fente_levre = b;
        }
        if let Some(e) = p.etiquette_couleur() {
            pal.encre_marge = e;
            pal.encre_portee = e.alpha(0.55);
        }
        if let Some(bd) = p.bande_couleur() {
            pal.trou_fond = bd;
            pal.fente_fond = bd;
        }
        if let Some(a) = p.accent_couleur().or_else(|| p.led_couleur()) {
            pal.encre_accent = a;
        }
    }
    pal
}

/// Paramètres cinématiques de la carte perforée pour une géométrie donnée.
#[derive(Clone, Copy, Debug)]
struct ModeleAccordeon {
    cx: f32,
    demi_largeur: f32,
    y_fente: f32,
    y_depliage: f32,
    y_pile: f32,
    y_bas_pile: f32,
    hauteur_volet: f32,
    hauteur_z: f32,
    epaisseur_pli: f32,
    amplitude_z: f32,
    m0: f32,
    m1: f32,
}

/// Position projetée d'une charnière `k` de l'accordéon.
#[derive(Clone, Copy, Debug)]
struct CharniereProjetee {
    /// Distance en volets par rapport à la ligne de mise à plat (`<= 0` à plat, `0..2` en Z, `>= 2` en pile).
    dist_volets: f32,
    y: f32,
    z: f32,
    echelle: f32,
    x_gauche: f32,
    x_droite: f32,
    est_montagne: bool,
}

/// Volet projeté entre la charnière `k` (haut) et la charnière `k + 1` (bas).
#[derive(Clone, Copy, Debug)]
struct VoletProjete {
    indice: i32,
    haut: CharniereProjetee,
    bas: CharniereProjetee,
    /// Composante frontale de normale (`1.0` à plat de face, proche de `0` dans la pile).
    normale_z: f32,
    /// Éclairage directionnel normalisé dans `[-1.0, 1.0]` (`0.0` = lumière nominale à plat).
    eclairage: f32,
    est_plat: bool,
    est_en_pile: bool,
}

impl ModeleAccordeon {
    fn construire(cadre: Zone, nb_tranches: usize) -> Self {
        let m_haut = (cadre.h * 0.048).clamp(4.5, 8.0);
        let m_bas = (cadre.h * 0.045).clamp(4.0, 7.0);
        let y_fente = (cadre.y + m_haut).floor();
        let y_bas_pile = (cadre.bas() - m_bas).floor();
        let h_utile = (y_bas_pile - y_fente).max(20.0);

        let nb_t = nb_tranches.max(2) as f32;
        let h_pile = (h_utile * 0.16).clamp(nb_t * 1.8, nb_t * 4.4);
        let epaisseur_pli = (h_pile / nb_t).max(1.6);
        let y_pile = y_bas_pile - h_pile;

        let h_bande = (y_pile - y_fente).max(12.0);
        let hauteur_z = (h_bande * 0.44).max(8.0);
        let y_depliage = y_pile - hauteur_z;
        let hauteur_volet = (hauteur_z / RATIO_HAUTEUR_Z_SUR_VOLET).max(6.0);

        // Condition de concavité de la dérivée Hermite (`m0 + m1 <= 2.0`) : monotonie garantie
        let m0 = (LARGEUR_ZONE_Z * hauteur_volet / hauteur_z).clamp(1.2, 1.85);
        let m1_brut = LARGEUR_ZONE_Z * epaisseur_pli / hauteur_z;
        let m1 = m1_brut.clamp(0.03, (1.96 - m0).max(0.04));

        // Largeur à plat laissant la marge nécessaire à l'élargissement perspectif des plis montagne
        let demi_largeur = (cadre.l * 0.5 / (1.0 + FORCE_PERSPECTIVE_Z + 0.06)).max(10.0);
        let amplitude_z = hauteur_volet * 0.48;

        Self {
            cx: cadre.x + cadre.l * 0.5,
            demi_largeur,
            y_fente,
            y_depliage,
            y_pile,
            y_bas_pile,
            hauteur_volet,
            hauteur_z,
            epaisseur_pli,
            amplitude_z,
            m0,
            m1,
        }
    }

    /// Évalue la position 3D et projetée de la charnière `k` pour l'avancement continu `u` (en volets).
    fn evaluer_charniere(&self, k: i32, u: f32) -> CharniereProjetee {
        let d = k as f32 - u;
        let est_montagne = k.rem_euclid(2) == 0;
        let signe = if est_montagne { 1.0_f32 } else { -1.0_f32 };

        let (y, z) = if d <= 0.0 {
            // Zone supérieure à plat : montée linéaire à vitesse constante dans le plan z = 0
            (self.y_depliage + d * self.hauteur_volet, 0.0)
        } else if d >= LARGEUR_ZONE_Z {
            // Pile inférieure en accordéon : feuillets empilés avec alternance avant/arrière
            let y_p = self.y_pile + (d - LARGEUR_ZONE_Z) * self.epaisseur_pli;
            (y_p, signe * self.amplitude_z)
        } else {
            // Zone centrale de dépliage actif en Z : courbe Hermite C1 monotone + smoothstep en Z
            let t = d / LARGEUR_ZONE_Z;
            let t2 = t * t;
            let t3 = t2 * t;
            let h01 = 3.0 * t2 - 2.0 * t3;
            let h10 = t3 - 2.0 * t2 + t;
            let h11 = t3 - t2;
            let g = h01 + self.m0 * h10 + self.m1 * h11;
            let y_z = self.y_depliage + self.hauteur_z * g;
            let s = t2 * (3.0 - 2.0 * t);
            (y_z, signe * self.amplitude_z * s)
        };

        let ratio_z = if self.amplitude_z > 1e-4 {
            z / self.amplitude_z
        } else {
            0.0
        };
        let echelle = 1.0 / (1.0 - ratio_z * FORCE_PERSPECTIVE_Z);
        let demi = self.demi_largeur * echelle;

        CharniereProjetee {
            dist_volets: d,
            y,
            z,
            echelle,
            x_gauche: self.cx - demi,
            x_droite: self.cx + demi,
            est_montagne,
        }
    }

    /// Construit la géométrie et l'éclairage directionnel du volet compris entre `k` et `k + 1`.
    fn evaluer_volet(&self, k: i32, u: f32) -> VoletProjete {
        let haut = self.evaluer_charniere(k, u);
        let bas = self.evaluer_charniere(k + 1, u);
        let dy = (bas.y - haut.y).max(0.01);
        let dz = bas.z - haut.z;
        let norme = (dy * dy + dz * dz).sqrt().max(1e-4);
        // Normale sortante vers l'observateur : (-dz, dy) normalisée dans le plan (y, z)
        let normale_y = -dz / norme;
        let normale_z = dy / norme;

        // Lumière directionnelle venant de face-haut : éclaire les faces vallée→montagne,
        // ombre nettement les faces montagne→vallée qui s'enfoncent dans le pli Z
        const LUM_Y: f32 = -0.60;
        const LUM_Z: f32 = 0.80;
        let dot_l = (normale_y * LUM_Y + normale_z * LUM_Z).clamp(0.0, 1.0);
        // Référence nominale à plat : normale = (0, 1) → dot_plat = LUM_Z
        let eclairage = if dot_l >= LUM_Z {
            ((dot_l - LUM_Z) / (1.0 - LUM_Z)).clamp(0.0, 1.0)
        } else {
            -((LUM_Z - dot_l) / LUM_Z).clamp(0.0, 1.0)
        };

        let est_plat = haut.dist_volets <= 0.0 && bas.dist_volets <= 0.0;
        let est_en_pile = haut.dist_volets >= LARGEUR_ZONE_Z;

        VoletProjete {
            indice: k,
            haut,
            bas,
            normale_z,
            eclairage,
            est_plat,
            est_en_pile,
        }
    }
}

/// Convertit `etat.phase` en avancement continu cyclique dans `[0, PERIODE_VOLETS)`.
#[inline]
fn avancement_volets(phase: f32) -> f32 {
    if !phase.is_finite() {
        return 0.0;
    }
    (phase * FACTEUR_PHASE_VOLETS).rem_euclid(PERIODE_VOLETS as f32)
}

/// Empreinte déterministe d'une piste à partir de son titre et format audio.
fn graine_piste(titre: &str, format_audio: &str) -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    for b in titre.bytes().chain(std::iter::once(b'|')).chain(format_audio.bytes()) {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    if h == 0 {
        0x5A3C_9E11
    } else {
        h
    }
}

/// Mélange pseudo-aléatoire rapide pour la génération musicale déterministe.
#[inline]
fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

/// Perforation musicale sur un volet (piste `0..12`, position verticale locale `v0..v1`).
#[derive(Clone, Copy, Debug)]
struct NotePerforee {
    piste: usize,
    v0: f32,
    v1: f32,
}

/// Génère une partition cohérente pour le volet `k` (basses tenues, accords médians, mélodie aiguë).
fn notes_du_volet(graine: u32, k: i32, out: &mut Vec<NotePerforee>) {
    out.clear();
    let k_cyc = k.rem_euclid(PERIODE_VOLETS) as u32;
    let pas_v = 1.0 / PAS_PAR_VOLET as f32;
    let mut occupe = [[false; PAS_PAR_VOLET]; NB_PISTES_NOTES];

    for rang in 0..PAS_PAR_VOLET {
        let base_h = hash_u32(graine ^ (k_cyc.wrapping_mul(37)) ^ ((rang as u32).wrapping_mul(1013)));
        // 1. Basse structurante sur les temps pairs (pistes 0..3), souvent tenue sur 2 pas
        if rang % 2 == 0 && (base_h & 0x3) != 0 {
            let p_basse = ((base_h >> 2) % 4) as usize;
            let duree = if rang + 1 < PAS_PAR_VOLET && ((base_h >> 5) & 1) == 1 {
                2
            } else {
                1
            };
            if !occupe[p_basse][rang] {
                for r in rang..(rang + duree).min(PAS_PAR_VOLET) {
                    occupe[p_basse][r] = true;
                }
                out.push(NotePerforee {
                    piste: p_basse,
                    v0: rang as f32 * pas_v + 0.018,
                    v1: (rang + duree) as f32 * pas_v - 0.018,
                });
            }
        }

        // 2. Voix d'harmonie / arpège dans le médium (pistes 3..8)
        let h_med = hash_u32(base_h ^ 0x9E37_79B9);
        if (h_med % 10) < 6 {
            let p_med = 3 + ((h_med >> 4) % 5) as usize;
            let duree = if rang + 2 <= PAS_PAR_VOLET && (h_med & 0x7) == 0 {
                2
            } else {
                1
            };
            if !occupe[p_med][rang] {
                for r in rang..(rang + duree).min(PAS_PAR_VOLET) {
                    occupe[p_med][r] = true;
                }
                out.push(NotePerforee {
                    piste: p_med,
                    v0: rang as f32 * pas_v + 0.020,
                    v1: (rang + duree) as f32 * pas_v - 0.020,
                });
            }
        }

        // 3. Mélodie dans les aigus (pistes 7..12), rythme plus délié
        let h_aigu = hash_u32(base_h ^ 0xC2B2_AE35);
        if (h_aigu % 10) < 5 {
            let p_aigu = 7 + ((h_aigu >> 3) % 5) as usize;
            let duree = if rang + 1 < PAS_PAR_VOLET && (h_aigu & 0x3) == 0 {
                2
            } else {
                1
            };
            if !occupe[p_aigu][rang] {
                for r in rang..(rang + duree).min(PAS_PAR_VOLET) {
                    occupe[p_aigu][r] = true;
                }
                out.push(NotePerforee {
                    piste: p_aigu,
                    v0: rang as f32 * pas_v + 0.022,
                    v1: (rang + duree) as f32 * pas_v - 0.022,
                });
            }
        }
    }
}

/// Échantillonne le spectre audio pour la piste `piste` (`0..NB_PISTES_NOTES`).
#[inline]
fn amplitude_piste(bandes: &[f32], energie: f32, piste: usize) -> f32 {
    if bandes.is_empty() {
        return energie.clamp(0.0, 1.0);
    }
    let idx = (piste * bandes.len()) / NB_PISTES_NOTES;
    let v = bandes.get(idx).copied().unwrap_or(0.0);
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Point en coordonnées écran sur un volet trapézoïdal (`u` horizontal `0..1`, `v` vertical `0..1`).
#[inline]
fn point_sur_volet(volet: &VoletProjete, u: f32, v: f32) -> [f32; 3] {
    let xl = volet.haut.x_gauche + (volet.bas.x_gauche - volet.haut.x_gauche) * v;
    let xr = volet.haut.x_droite + (volet.bas.x_droite - volet.haut.x_droite) * v;
    let x = xl + (xr - xl) * u;
    let y = volet.haut.y + (volet.bas.y - volet.haut.y) * v;
    [x, y, 0.0]
}

/// Trace un rectangle local `(u0..u1, v0..v1)` sur le volet (rectangle net à plat, trapèze en Z).
#[allow(clippy::too_many_arguments)]
fn peindre_quad_volet(
    img: &mut Image,
    rep: u32,
    volet: &VoletProjete,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
    couleur: Couleur,
) {
    if couleur.0[3] == 0 || u1 <= u0 || v1 <= v0 {
        return;
    }
    if volet.est_plat {
        let l_tot = volet.haut.x_droite - volet.haut.x_gauche;
        let h_tot = volet.bas.y - volet.haut.y;
        rect(
            img,
            rep,
            Zone::new(
                volet.haut.x_gauche + l_tot * u0,
                volet.haut.y + h_tot * v0,
                (l_tot * (u1 - u0)).max(0.5),
                (h_tot * (v1 - v0)).max(0.5),
            ),
            couleur,
        );
    } else {
        let p0 = point_sur_volet(volet, u0, v0);
        let p1 = point_sur_volet(volet, u1, v0);
        let p2 = point_sur_volet(volet, u1, v1);
        let p3 = point_sur_volet(volet, u0, v1);
        img.polygone(rep, &[p0, p1, p2, p3], couleur);
    }
}

/// Trace un segment local sur le volet.
#[allow(clippy::too_many_arguments)]
fn peindre_ligne_volet(
    img: &mut Image,
    rep: u32,
    volet: &VoletProjete,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
    couleur: Couleur,
    epaisseur: f32,
) {
    if couleur.0[3] == 0 {
        return;
    }
    let a = point_sur_volet(volet, u0, v0);
    let b = point_sur_volet(volet, u1, v1);
    ligne(img, rep, a[0], a[1], b[0], b[1], couleur, epaisseur);
}

/// Calcule la couleur de surface d'un volet selon son orientation 3D face à la lumière.
#[inline]
fn couleur_face_volet(pal: &PaletteCarte, eclairage: f32) -> Couleur {
    if eclairage >= 0.0 {
        melanger(pal.papier, pal.papier_lumiere, eclairage.clamp(0.0, 1.0))
    } else {
        melanger(pal.papier, pal.papier_ombre, (-eclairage).clamp(0.0, 1.0))
    }
}

/// Peint un trou massicoté (sans arrondi) avec fin biseau d'épaisseur de carton en haut/gauche.
#[allow(clippy::too_many_arguments)]
fn peindre_perforation(
    img: &mut Image,
    rep: u32,
    volet: &VoletProjete,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
    pal: &PaletteCarte,
    actif: f32,
    detaille: bool,
) {
    let fond = if actif > 0.04 {
        melanger(pal.trou_fond, pal.encre_accent, (actif * 0.42).clamp(0.0, 0.45))
    } else {
        pal.trou_fond
    };
    peindre_quad_volet(img, rep, volet, u0, v0, u1, v1, fond);

    if !detaille {
        return;
    }
    let du = (u1 - u0) * 0.22;
    let dv = (v1 - v0) * 0.16;
    // Biseau d'épaisseur du carton découpé (haut et gauche)
    let c_biseau_haut = if actif > 0.04 {
        melanger(pal.trou_biseau_haut, pal.encre_accent, (actif * 0.55).clamp(0.0, 0.65))
    } else {
        pal.trou_biseau_haut
    };
    peindre_quad_volet(img, rep, volet, u0, v0, u1, (v0 + dv).min(v1), c_biseau_haut);
    peindre_quad_volet(img, rep, volet, u0, v0, (u0 + du).min(u1), v1, c_biseau_haut.alpha(0.70));

    // Fin reflet de coupe sur le bord inférieur du trou
    peindre_ligne_volet(
        img,
        rep,
        volet,
        u0,
        v1,
        u1,
        v1,
        if actif > 0.04 {
            pal.encre_accent.alpha(0.85)
        } else {
            pal.trou_biseau_bas
        },
        0.75,
    );
}

/// Peint un micro-chiffre vectoriel net (grille 3×5) pour la numérotation des mesures sur la marge.
fn peindre_chiffre_vectoriel(
    img: &mut Image,
    rep: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    chiffre: u8,
    couleur: Couleur,
    ep: f32,
) {
    let xm = x + w;
    let ym = y + h * 0.5;
    let yb = y + h;
    // Segments 7-barres sobres : haut, haut-g, haut-d, milieu, bas-g, bas-d, bas
    let masque: u8 = match chiffre % 10 {
        0 => 0b1110111,
        1 => 0b0010010,
        2 => 0b1011101,
        3 => 0b1011011,
        4 => 0b0111010,
        5 => 0b1101011,
        6 => 0b1101111,
        7 => 0b1010010,
        8 => 0b1111111,
        _ => 0b1111011,
    };
    if (masque & 0b1000000) != 0 {
        ligne(img, rep, x, y, xm, y, couleur, ep);
    }
    if (masque & 0b0100000) != 0 {
        ligne(img, rep, x, y, x, ym, couleur, ep);
    }
    if (masque & 0b0010000) != 0 {
        ligne(img, rep, xm, y, xm, ym, couleur, ep);
    }
    if (masque & 0b0001000) != 0 {
        ligne(img, rep, x, ym, xm, ym, couleur, ep);
    }
    if (masque & 0b0000100) != 0 {
        ligne(img, rep, x, ym, x, yb, couleur, ep);
    }
    if (masque & 0b0000010) != 0 {
        ligne(img, rep, xm, ym, xm, yb, couleur, ep);
    }
    if (masque & 0b0000001) != 0 {
        ligne(img, rep, x, yb, xm, yb, couleur, ep);
    }
}

/// Peint un numéro de mesure à deux chiffres (`01`..`64`) imprimé discrètement dans la marge.
fn peindre_numero_mesure(
    img: &mut Image,
    rep: u32,
    x: f32,
    y: f32,
    numero: u32,
    couleur: Couleur,
) {
    let n = numero % 100;
    let d1 = (n / 10) as u8;
    let d0 = (n % 10) as u8;
    let w = 2.6;
    let h = 4.6;
    peindre_chiffre_vectoriel(img, rep, x, y, w, h, d1, couleur, 0.72);
    peindre_chiffre_vectoriel(img, rep, x + w + 1.4, y, w, h, d0, couleur, 0.72);
}

/// Peint un volet complet (face, fibres, lignes de portée, trous d'entraînement, perforations, numéro).
#[allow(clippy::too_many_arguments)]
fn peindre_volet_complet(
    img: &mut Image,
    rep: u32,
    modele: &ModeleAccordeon,
    volet: &VoletProjete,
    pal: &PaletteCarte,
    etat: &EtatCartePerforee<'_>,
    graine: u32,
    notes: &mut Vec<NotePerforee>,
    miniature: bool,
) {
    let h_proj = volet.bas.y - volet.haut.y;
    if h_proj < 0.6 {
        return;
    }

    // 1. Surface du volet teintée selon son inclinaison 3D dans l'accordéon Z
    let c_face = couleur_face_volet(pal, volet.eclairage);
    peindre_quad_volet(img, rep, volet, 0.0, 0.0, 1.0, 1.0, c_face);

    // Léger dégradé interne de pliure sur les volets inclinés (renforce le volume du Z)
    if !volet.est_plat && !volet.est_en_pile && h_proj >= 5.0 {
        if volet.haut.est_montagne {
            // Volet montagne (haut) → vallée (bas) : ombre plus dense au creux du bas
            peindre_quad_volet(
                img,
                rep,
                volet,
                0.0,
                0.62,
                1.0,
                1.0,
                pal.pli_vallee.alpha(0.24),
            );
        } else {
            // Volet vallée (haut) → montagne (bas) : léger creux ombré en haut, clair en bas
            peindre_quad_volet(
                img,
                rep,
                volet,
                0.0,
                0.0,
                1.0,
                0.32,
                pal.pli_vallee.alpha(0.20),
            );
        }
    }

    // 2. Micro-fibres papier très discrètes (en grande taille sur les volets suffisamment hauts)
    if !miniature && !volet.est_en_pile && h_proj >= 16.0 {
        let nb_fibres = ((h_proj / 7.0).floor() as usize).clamp(2, 7);
        for i in 0..nb_fibres {
            let v = (i as f32 + 0.5) / nb_fibres as f32;
            let c_fib = if (i + volet.indice.rem_euclid(2) as usize) % 2 == 0 {
                pal.fibre_clair
            } else {
                pal.fibre_sombre
            };
            peindre_ligne_volet(img, rep, volet, 0.015, v, 0.985, v, c_fib, 0.6);
        }
    }

    // Si le volet est dans la pile (vu presque par la tranche), inutile de détailler les trous
    if volet.est_en_pile || h_proj < 4.5 {
        // Tranche frontale sur la pile en accordéon
        let c_tranche = if volet.haut.est_montagne {
            melanger(pal.tranche_carton, pal.papier_lumiere, 0.25)
        } else {
            melanger(pal.tranche_carton, pal.papier_ombre, 0.35)
        };
        peindre_quad_volet(img, rep, volet, 0.0, 0.0, 1.0, 1.0, c_tranche);
        // Bords latéraux nets de la pile
        peindre_ligne_volet(img, rep, volet, 0.0, 0.0, 0.0, 1.0, pal.bord_papier, 0.9);
        peindre_ligne_volet(img, rep, volet, 1.0, 0.0, 1.0, 1.0, pal.bord_papier, 0.9);
        return;
    }

    // Atténuation de l'encre sur les volets fortement inclinés
    let op_encre = (0.45 + 0.55 * volet.normale_z).clamp(0.40, 1.0);
    let u_marge_g = 0.115_f32;
    let u_marge_d = 0.885_f32;

    // 3. Filets de marge verticaux et fines lignes de portée musicale
    let c_marge = pal.encre_marge.alpha(op_encre);
    peindre_ligne_volet(img, rep, volet, u_marge_g, 0.0, u_marge_g, 1.0, c_marge, 0.75);
    peindre_ligne_volet(img, rep, volet, u_marge_d, 0.0, u_marge_d, 1.0, c_marge, 0.75);

    let u_zone_g = 0.135_f32;
    let u_zone_d = 0.865_f32;
    let u_zone_l = u_zone_d - u_zone_g;
    let c_portee = pal.encre_portee.alpha(op_encre);
    let pas_lignes = if miniature { 3 } else { 2 };
    for p in (pas_lignes..NB_PISTES_NOTES).step_by(pas_lignes) {
        let u = u_zone_g + u_zone_l * (p as f32 / NB_PISTES_NOTES as f32);
        peindre_ligne_volet(img, rep, volet, u, 0.0, u, 1.0, c_portee, 0.55);
    }

    // Ligne horizontale de demi-mesure très discrète
    if !miniature && h_proj >= 22.0 {
        peindre_ligne_volet(
            img,
            rep,
            volet,
            u_marge_g,
            0.5,
            u_marge_d,
            0.5,
            pal.encre_portee.alpha(op_encre * 0.65),
            0.5,
        );
    }

    // 4. Trous d'entraînement latéraux (marges gauche et droite)
    let nb_trous_ent = if miniature { 3 } else { 5 };
    let detaille = !miniature && h_proj >= 14.0 && modele.demi_largeur >= 38.0;
    for i in 0..nb_trous_ent {
        let vc = (i as f32 + 0.5) / nb_trous_ent as f32;
        let dv = if miniature { 0.055 } else { 0.042 };
        let v0 = (vc - dv).max(0.02);
        let v1 = (vc + dv).min(0.98);
        // Marge gauche
        peindre_perforation(img, rep, volet, 0.036, v0, 0.080, v1, pal, 0.0, detaille);
        // Marge droite
        peindre_perforation(img, rep, volet, 0.920, v0, 0.964, v1, pal, 0.0, detaille);
    }

    // 5. Perforations musicales déterministes + réaction subtile sur la ligne de lecture
    notes_du_volet(graine, volet.indice, notes);
    let y_lecture = modele.y_fente + (modele.hauteur_volet * 0.16).clamp(5.0, 12.0);
    let demi_bande_lecture = (modele.hauteur_volet * 0.22).clamp(6.0, 15.0);
    let pas_piste = u_zone_l / NB_PISTES_NOTES as f32;
    let marge_trou = pas_piste * 0.17;

    for note in notes.iter() {
        let u0 = u_zone_g + note.piste as f32 * pas_piste + marge_trou;
        let u1 = u_zone_g + (note.piste + 1) as f32 * pas_piste - marge_trou;

        // Proximité du trou par rapport à la ligne de lecture sous la fente
        let y_haut_note = volet.haut.y + h_proj * note.v0;
        let y_bas_note = volet.haut.y + h_proj * note.v1;
        let y_mid_note = (y_haut_note + y_bas_note) * 0.5;
        let dist_lect = (y_mid_note - y_lecture).abs();
        let prox = (1.0 - dist_lect / demi_bande_lecture).clamp(0.0, 1.0);

        let actif = if etat.en_lecture && volet.est_plat && prox > 0.01 {
            let amp = amplitude_piste(etat.bandes, etat.energie, note.piste);
            prox * (0.35 + 0.65 * amp.max(etat.energie * 0.5))
        } else {
            0.0
        };

        peindre_perforation(
            img,
            rep,
            volet,
            u0,
            note.v0,
            u1,
            note.v1,
            pal,
            actif,
            detaille,
        );
    }

    // 6. Micro-numéro de mesure imprimé sur la marge gauche des volets à plat
    if !miniature && volet.est_plat && h_proj >= 28.0 && modele.demi_largeur >= 44.0 {
        let num = (volet.indice.rem_euclid(PERIODE_VOLETS) + 1) as u32;
        let x_num = volet.haut.x_gauche + (volet.haut.x_droite - volet.haut.x_gauche) * 0.138;
        let y_num = volet.haut.y + 4.5;
        peindre_numero_mesure(img, rep, x_num, y_num, num, pal.encre_marge.alpha(0.75));
    }

    // 7. Arêtes latérales nettes du carton massicoté (0 arrondi)
    peindre_ligne_volet(img, rep, volet, 0.0, 0.0, 0.0, 1.0, pal.bord_papier, 0.95);
    peindre_ligne_volet(img, rep, volet, 1.0, 0.0, 1.0, 1.0, pal.bord_papier, 0.95);
}

/// Peint l'arête de pli charnière entre deux volets consécutifs (crête claire, sillon sombre ou rainage).
fn peindre_pli_charniere(
    img: &mut Image,
    rep: u32,
    ch: &CharniereProjetee,
    pal: &PaletteCarte,
) {
    if ch.dist_volets <= 0.0 {
        // Volet déjà déplié à plat : fine marque de rainage papier
        ligne(
            img,
            rep,
            ch.x_gauche + 1.0,
            ch.y,
            ch.x_droite - 1.0,
            ch.y,
            pal.rainage_plat,
            0.75,
        );
        return;
    }

    let force = (ch.dist_volets / LARGEUR_ZONE_Z).clamp(0.15, 1.0);
    let ep_persp = ch.echelle.clamp(0.90, 1.12);
    if ch.est_montagne {
        // Pli montagne : crête lumineuse qui accroche la lumière + fin filet d'ombre juste dessous
        ligne(
            img,
            rep,
            ch.x_gauche,
            ch.y - 0.4,
            ch.x_droite,
            ch.y - 0.4,
            pal.pli_montagne.alpha(0.55 + 0.45 * force),
            1.15 * ep_persp,
        );
        ligne(
            img,
            rep,
            ch.x_gauche,
            ch.y + 0.7,
            ch.x_droite,
            ch.y + 0.7,
            pal.pli_vallee.alpha(0.32 * force),
            0.85 * ep_persp,
        );
    } else {
        // Pli vallée : sillon sombre net dans le creux de l'accordéon
        ligne(
            img,
            rep,
            ch.x_gauche,
            ch.y,
            ch.x_droite,
            ch.y,
            pal.pli_vallee.alpha(0.65 + 0.35 * force),
            1.30 * ep_persp,
        );
    }
}

/// Peint la pile inférieure et l'ombre portée posant la carte dans l'espace.
fn peindre_ombres_fond(
    img: &mut Image,
    rep: u32,
    modele: &ModeleAccordeon,
    pal: &PaletteCarte,
) {
    let l_base = modele.demi_largeur * 2.0;
    let x_base = modele.cx - modele.demi_largeur;

    // Ombre discrète derrière la partie plate montante
    rect(
        img,
        rep,
        Zone::new(
            x_base + 2.5,
            modele.y_fente + 2.0,
            l_base,
            (modele.y_depliage - modele.y_fente).max(0.0),
        ),
        pal.ombre_portee.alpha(0.45),
    );

    // Double ombre portée franche sous la pile en accordéon (angles droits)
    let l_pile = l_base * (1.0 + FORCE_PERSPECTIVE_Z);
    let x_pile = modele.cx - l_pile * 0.5;
    let h_pile = (modele.y_bas_pile - modele.y_pile).max(3.0);
    rect(
        img,
        rep,
        Zone::new(x_pile + 2.5, modele.y_pile + 2.5, l_pile, h_pile + 1.0),
        pal.ombre_portee.alpha(0.60),
    );
    rect(
        img,
        rep,
        Zone::new(x_pile + 1.2, modele.y_pile + 1.3, l_pile, h_pile + 0.5),
        pal.ombre_portee.alpha(0.85),
    );
}

/// Peint le dégradé d'ombre portée tombant depuis la fente sur le haut de la carte (dans le clip).
fn peindre_ombre_sous_fente(
    img: &mut Image,
    rep: u32,
    modele: &ModeleAccordeon,
    pal: &PaletteCarte,
) {
    let x = modele.cx - modele.demi_largeur;
    let l = modele.demi_largeur * 2.0;
    let h_tot = (modele.hauteur_volet * 0.24).clamp(6.0, 14.0);
    let couches: [(f32, f32); 5] = [
        (0.14, 0.58),
        (0.28, 0.36),
        (0.48, 0.20),
        (0.72, 0.10),
        (1.00, 0.04),
    ];
    let mut y_prev = modele.y_fente;
    for (part, alpha) in couches {
        let y_next = modele.y_fente + h_tot * part;
        rect(
            img,
            rep,
            Zone::new(x, y_prev, l, (y_next - y_prev).max(0.5)),
            pal.fente_fond.alpha(alpha),
        );
        y_prev = y_next;
    }
}

/// Peint la fente suggérée comme une sortie de cadre tout en haut, plus les micro-repères de lecture.
#[allow(clippy::too_many_arguments)]
fn peindre_fente_sortie(
    img: &mut Image,
    rep: u32,
    modele: &ModeleAccordeon,
    fente: Zone,
    pal: &PaletteCarte,
    etat: &EtatCartePerforee<'_>,
    miniature: bool,
) {
    // Fin biseau / lèvre de papier juste au-dessus de la fente (sortie de cadre sobre)
    ligne(
        img,
        rep,
        fente.x,
        fente.y,
        fente.droite(),
        fente.y,
        pal.fente_levre,
        1.0,
    );
    // Fine fente sombre nette (0 arrondi) dans laquelle la carte disparaît
    let h_rainure = (fente.h * 0.48).clamp(1.6, 2.8);
    rect(
        img,
        rep,
        Zone::new(fente.x, modele.y_fente - h_rainure, fente.l, h_rainure),
        pal.fente_fond,
    );

    // Petits repères d'encoche aux extrémités de la fente (guide-papier)
    let c_encoche = pal.encre_marge.alpha(0.75);
    ligne(
        img,
        rep,
        fente.x,
        fente.y - 1.0,
        fente.x,
        modele.y_fente + 2.5,
        c_encoche,
        1.0,
    );
    ligne(
        img,
        rep,
        fente.droite(),
        fente.y - 1.0,
        fente.droite(),
        modele.y_fente + 2.5,
        c_encoche,
        1.0,
    );

    // Repères discrets de la ligne de lecture sur les deux flancs + micro-peigne réactif audio
    if !miniature {
        let y_lect = modele.y_fente + (modele.hauteur_volet * 0.16).clamp(5.0, 12.0);
        let x_g = modele.cx - modele.demi_largeur;
        let x_d = modele.cx + modele.demi_largeur;
        let pulse = if etat.en_lecture {
            (0.45 + 0.55 * etat.energie.clamp(0.0, 1.0)).clamp(0.45, 1.0)
        } else {
            0.35
        };
        let c_rep = pal.encre_accent.alpha(pulse);
        ligne(img, rep, x_g - 4.5, y_lect, x_g - 1.0, y_lect, c_rep, 1.25);
        ligne(img, rep, x_d + 1.0, y_lect, x_d + 4.5, y_lect, c_rep, 1.25);

        // Micro-peigne de 12 repères le long de la lèvre supérieure réagissant au spectre audio
        if etat.en_lecture && modele.demi_largeur >= 36.0 {
            let l_carte = modele.demi_largeur * 2.0;
            let x_zone_g = x_g + l_carte * 0.135;
            let l_zone = l_carte * (0.865 - 0.135);
            let pas = l_zone / NB_PISTES_NOTES as f32;
            for p in 0..NB_PISTES_NOTES {
                let amp = amplitude_piste(etat.bandes, etat.energie, p);
                if amp > 0.12 {
                    let px = x_zone_g + (p as f32 + 0.5) * pas;
                    let w_touche = (pas * 0.52).clamp(1.2, 3.6);
                    rect(
                        img,
                        rep,
                        Zone::new(
                            px - w_touche * 0.5,
                            modele.y_fente - h_rainure - 0.6,
                            w_touche,
                            1.3,
                        ),
                        pal.encre_accent.alpha((amp * 0.90).clamp(0.18, 0.92)),
                    );
                }
            }
        }
    }
}

/// Cœur commun de dessin entre la vue principale et la miniature du catalogue.
#[allow(clippy::too_many_arguments)]
fn peindre_interne(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    etat: &EtatCartePerforee<'_>,
    style: StyleCartePerforee,
    theme: &ThemeBinamp,
    perso: Option<&PaletteDecoPerso>,
    densite: f32,
    miniature: bool,
) -> GeometrieCartePerforee {
    let mut geo = GeometrieCartePerforee::default();
    let seuil = if miniature { 24.0 } else { 36.0 };
    if zone.l < seuil || zone.h < seuil {
        return geo;
    }

    // Cadre centré à proportion verticale/équilibrée adaptée à un carton d'orgue vu de face
    let ratio_max = if miniature { 0.98 } else { 0.88 };
    let cw = zone.l.min(zone.h * ratio_max).floor();
    let ch = zone.h.floor();
    let cadre = Zone::new(
        (zone.x + (zone.l - cw) * 0.5).floor(),
        zone.y.floor(),
        cw,
        ch,
    );
    geo.cadre = cadre;

    let nb_tranches = if miniature { 3 } else { NB_TRANCHES_PILE };
    let modele = ModeleAccordeon::construire(cadre, nb_tranches);

    let debord_fente = (cadre.l * 0.08).clamp(3.0, 9.0);
    let l_fente = (modele.demi_largeur * 2.0 + debord_fente * 2.0).min(cadre.l);
    let h_fente = if miniature { 3.5 } else { 5.0 };
    let fente = Zone::new(
        modele.cx - l_fente * 0.5,
        (modele.y_fente - h_fente * 0.72).max(cadre.y),
        l_fente,
        h_fente,
    );
    geo.fente = fente;

    let pal = palette_carte(style, theme, perso);
    let u = avancement_volets(etat.phase);
    let graine = graine_piste(etat.titre, etat.format_audio);

    // 1. Ombres portées posant la pile et la bande dans le cadre
    peindre_ombres_fond(img, rep, &modele, &pal);

    // 2. Découpe stricte au bord inférieur de la fente et au bas de la pile
    let dens = densite.max(0.5);
    let clip_h = (modele.y_bas_pile - modele.y_fente).max(1.0);
    img.decouper(Some([
        zone.x * dens,
        modele.y_fente * dens,
        zone.l * dens,
        clip_h * dens,
    ]));

    // Plage d'indices de volets couvrant du haut de la fente jusqu'au bas de la pile
    let volets_au_dessus = ((modele.y_depliage - modele.y_fente) / modele.hauteur_volet).ceil() as i32 + 2;
    let volets_en_dessous = LARGEUR_ZONE_Z.ceil() as i32 + nb_tranches as i32 + 2;
    let k_ref = u.floor() as i32;
    let k_min = k_ref - volets_au_dessus;
    let k_max = k_ref + volets_en_dessous;

    // 3. Peinture des volets du bas (pile) vers le haut (fente)
    let mut notes = Vec::with_capacity(24);
    let mut charnieres_visibles = Vec::with_capacity((k_max - k_min + 2).max(0) as usize);
    for k in (k_min..=k_max).rev() {
        let volet = modele.evaluer_volet(k, u);
        if volet.bas.y < modele.y_fente - 2.0 || volet.haut.y > modele.y_bas_pile + 2.0 {
            continue;
        }
        peindre_volet_complet(
            img,
            rep,
            &modele,
            &volet,
            &pal,
            etat,
            graine,
            &mut notes,
            miniature,
        );
        charnieres_visibles.push(volet.haut);
    }

    // 4. Arêtes de pli charnière (montagne lumineux / vallée sombre / rainage plat) par-dessus les jonctions
    for ch in &charnieres_visibles {
        if ch.y >= modele.y_fente && ch.y <= modele.y_bas_pile {
            peindre_pli_charniere(img, rep, ch, &pal);
        }
    }

    // 5. Base nette de la pile en bas de la découpe
    let l_pile = modele.demi_largeur * 2.0 * (1.0 + FORCE_PERSPECTIVE_Z * 0.6);
    ligne(
        img,
        rep,
        modele.cx - l_pile * 0.5,
        modele.y_bas_pile - 0.6,
        modele.cx + l_pile * 0.5,
        modele.y_bas_pile - 0.6,
        pal.bord_papier,
        1.1,
    );

    // 6. Ombre portée dégradée de la fente sur le haut de la carte qui glisse dedans
    peindre_ombre_sous_fente(img, rep, &modele, &pal);

    // Fin de la découpe stricte
    img.decouper(None);

    // 7. Fente suggérée en sortie de cadre tout en haut + repères de lecture
    peindre_fente_sortie(img, rep, &modele, fente, &pal, etat, miniature);

    geo
}

/// Peint la décoration musicale « Carte perforée en accordéon Z » vue de face dans `zone`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_carte_perforee(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    etat: &EtatCartePerforee<'_>,
    style: StyleCartePerforee,
    theme: &ThemeBinamp,
    perso: Option<&PaletteDecoPerso>,
    densite: f32,
) -> GeometrieCartePerforee {
    peindre_interne(img, rep, zone, etat, style, theme, perso, densite, false)
}

/// Peint une version compacte et photogénique de la carte perforée pour le catalogue des décorations.
pub fn peindre_miniature_carte_perforee(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    style: StyleCartePerforee,
    theme: &ThemeBinamp,
    densite: f32,
) {
    const BANDES_DEMO: [f32; 8] = [0.62, 0.45, 0.78, 0.52, 0.85, 0.40, 0.68, 0.35];
    let etat_demo = EtatCartePerforee {
        // Phase choisie pour présenter un Z équilibré (un volet éclairé + un volet ombré)
        phase: 2.35 / FACTEUR_PHASE_VOLETS,
        progression: 0.38,
        en_lecture: true,
        energie: 0.58,
        bandes: &BANDES_DEMO,
        titre: "Orgue de Barbarie",
        format_audio: "FLAC",
    };
    let _ = peindre_interne(img, rep, zone, &etat_demo, style, theme, None, densite, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{BudgetGraphique, StyleTheme};

    #[test]
    fn styles_carte_perforee_cyclent_et_serialisent() {
        assert_eq!(StyleCartePerforee::default(), StyleCartePerforee::CartonIvoire);
        assert_eq!(StyleCartePerforee::TOUS.len(), 3);
        assert_eq!(
            StyleCartePerforee::CartonIvoire.suivant(),
            StyleCartePerforee::KraftAtelier
        );
        assert_eq!(
            StyleCartePerforee::KraftAtelier.suivant(),
            StyleCartePerforee::PapierNoirOr
        );
        assert_eq!(
            StyleCartePerforee::PapierNoirOr.suivant(),
            StyleCartePerforee::CartonIvoire
        );

        let etiquettes: Vec<&str> = StyleCartePerforee::TOUS
            .iter()
            .map(|s| s.etiquette())
            .collect();
        for e in &etiquettes {
            assert!(!e.is_empty());
        }
        assert_ne!(etiquettes[0], etiquettes[1]);
        assert_ne!(etiquettes[1], etiquettes[2]);
        assert_ne!(etiquettes[0], etiquettes[2]);

        for s in StyleCartePerforee::TOUS {
            let json = serde_json::to_string(&s).expect("sérialisation style carte perforée");
            let relu: StyleCartePerforee =
                serde_json::from_str(&json).expect("désérialisation style carte perforée");
            assert_eq!(relu, s);
        }
    }

    #[test]
    fn depliage_accordeon_z_continu_et_monotone() {
        let cadre = Zone::new(10.0, 10.0, 160.0, 220.0);
        let modele = ModeleAccordeon::construire(cadre, NB_TRANCHES_PILE);

        // Balayage fin sur 4 volets entiers (traversant 0, 1, 2, 3 et 4)
        let pas = 0.02_f32;
        let nb_etapes = (4.0 / pas) as usize;
        let mut precedentes: Option<Vec<(f32, f32, f32)>> = None;

        for etape in 0..=nb_etapes {
            let u = etape as f32 * pas;
            let mut courantes = Vec::new();
            let mut y_prev = f32::NEG_INFINITY;

            for k in -2..=10 {
                let ch = modele.evaluer_charniere(k, u);
                // Stricte monotonie verticale : aucune charnière ne passe au-dessus de la précédente
                assert!(
                    ch.y > y_prev,
                    "inversion verticale détectée à u={u}, k={k} ({} <= {y_prev})",
                    ch.y
                );
                y_prev = ch.y;

                // Mise à plat exacte au-dessus de la zone Z
                if ch.dist_volets <= 0.0 {
                    assert!(ch.z.abs() < 1e-5, "z non nul à plat : {}", ch.z);
                    assert!((ch.echelle - 1.0).abs() < 1e-5);
                }

                // Alternance stricte montagne / vallée dès qu'on entre dans le Z ou la pile
                if ch.dist_volets > 0.05 {
                    if k.rem_euclid(2) == 0 {
                        assert!(ch.z > 0.0 && ch.echelle > 1.0);
                    } else {
                        assert!(ch.z < 0.0 && ch.echelle < 1.0);
                    }
                }

                courantes.push((ch.y, ch.z, ch.echelle));
            }

            // Continuité sans saut d'un pas d'animation au suivant
            if let Some(prev) = &precedentes {
                let saut_y_max = modele.hauteur_volet * pas * 1.35;
                let saut_z_max = modele.amplitude_z * (pas / LARGEUR_ZONE_Z) * 2.0;
                for (i, ((y0, z0, e0), (y1, z1, e1))) in
                    prev.iter().zip(courantes.iter()).enumerate()
                {
                    assert!(
                        (y1 - y0).abs() <= saut_y_max,
                        "discontinuité Y à u={u}, idx={i} : dy={}",
                        (y1 - y0).abs()
                    );
                    assert!(
                        (z1 - z0).abs() <= saut_z_max,
                        "discontinuité Z à u={u}, idx={i} : dz={}",
                        (z1 - z0).abs()
                    );
                    assert!(
                        (e1 - e0).abs() < 0.03,
                        "discontinuité perspective à u={u}, idx={i}"
                    );
                }
            }
            precedentes = Some(courantes);
        }

        // Vérifie la continuité cyclique de l'avancement de phase (période paire)
        let u_avant = avancement_volets((PERIODE_VOLETS as f32 - 0.001) / FACTEUR_PHASE_VOLETS);
        let u_apres = avancement_volets((PERIODE_VOLETS as f32 + 0.001) / FACTEUR_PHASE_VOLETS);
        assert!(u_avant > (PERIODE_VOLETS as f32) - 0.01);
        assert!(u_apres < 0.01);
    }

    #[test]
    fn peindre_carte_perforee_geometrie_et_miniature_coherentes() {
        let zone = Zone::new(24.0, 16.0, 180.0, 210.0);
        let bandes = [0.2, 0.5, 0.85, 0.4, 0.7, 0.3, 0.9, 0.6];
        let perso = PaletteDecoPerso {
            coque: Some("#E8DCC0".into()),
            accent: Some("#C4462B".into()),
            ..Default::default()
        };

        for mode in [ModeTheme::Sombre, ModeTheme::Clair] {
            let theme = ThemeBinamp::construire_avec_style(
                StyleTheme::Papier,
                mode,
                BudgetGraphique::Equilibre,
                [238, 82, 37],
                [196, 70, 43],
            );
            for style in StyleCartePerforee::TOUS {
                let mut img = Image::new();
                let etat = EtatCartePerforee {
                    phase: 5.2,
                    progression: 0.42,
                    en_lecture: true,
                    energie: 0.65,
                    bandes: &bandes,
                    titre: "Valse mécanique",
                    format_audio: "FLAC",
                };
                let geo = peindre_carte_perforee(
                    &mut img,
                    0,
                    zone,
                    &etat,
                    style,
                    &theme,
                    Some(&perso),
                    2.0,
                );
                assert!(geo.cadre.l > 60.0 && geo.cadre.h > 60.0);
                assert!(geo.cadre.x >= zone.x && geo.cadre.droite() <= zone.droite() + 0.5);
                assert!(geo.cadre.y >= zone.y && geo.cadre.bas() <= zone.bas() + 0.5);
                assert!(geo.fente.l > 40.0 && geo.fente.h > 1.0);
                assert!(geo.fente.y >= geo.cadre.y && geo.fente.y < geo.cadre.y + 24.0);

                // Miniature compacte sur petite zone
                let mut img_min = Image::new();
                peindre_miniature_carte_perforee(
                    &mut img_min,
                    0,
                    Zone::new(0.0, 0.0, 84.0, 68.0),
                    style,
                    &theme,
                    1.0,
                );
            }
        }

        // Zone trop petite : retour neutre sans panique
        let mut img_petit = Image::new();
        let theme_def = ThemeBinamp::default();
        let geo_petit = peindre_carte_perforee(
            &mut img_petit,
            0,
            Zone::new(0.0, 0.0, 12.0, 12.0),
            &EtatCartePerforee::default(),
            StyleCartePerforee::CartonIvoire,
            &theme_def,
            None,
            1.0,
        );
        assert_eq!(geo_petit.cadre, Zone::default());
        assert_eq!(geo_petit.fente, Zone::default());
    }
}
