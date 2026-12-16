//! Module de visualisations audio de Binamp (`binamp-visuel`).
//!
//! Reprend le fonctionnement d'Eiko Sound Visualizer (ESV) :
//! - dix moteurs visuels à lumière optique classés par catégories ;
//! - mode **Showcase** par défaut (rotation automatique en fondu doux sur les favoris),
//!   mode **Aléatoire** (toute la bibliothèque) et mode **Fixe** ;
//! - six palettes chromatiques (`PaletteVisu`), HUD discret optionnel et plein écran.

pub mod constellation;
pub mod cosmos;
pub mod decibel;
pub mod fft;
pub mod fichier;
pub mod flux;
pub mod grille3d;
pub mod jauges;
pub mod oscillo;
pub mod palette;
pub mod polygones;
pub mod pulsar;
pub mod relief;
pub mod sinusoides;
pub mod sismographe;
pub mod spectro;

pub use fichier::{CouleursVisuPerso, FichierVisu, EXTENSION_VISU, VERSION_SCHEMA_VISU};
pub(crate) use jauges::courbe_dynamique_onde;
pub use jauges::{
    peindre_barre_navigation, peindre_forme_onde_piste, peindre_mini_spectre, peindre_vumetres,
    peindre_vumetres_verticaux, ModeFormeOnde,
};
pub use palette::{CouleursVisu, PaletteVisu};
pub use spectro::SpectrogrammeGpu;

use crate::dessin::{cadre, cadre_arrondi, rect_arrondi, texte, texte_droite, Zone};
use crate::hifi_pbr::JeuSpritesHifi;
use crate::metal::{
    finaliser_cadre_tele_uhd, finaliser_cadre_visu_golden_hifi, preparer_cadre_tele_uhd,
    preparer_cadre_visu_golden_hifi,
};
use crate::theme::{DispositionVisu, ModeTheme, ModuleSkin, StyleTheme, ThemeBinamp};
use binamp_audio::TrameAnalyse;
use serde::{Deserialize, Serialize};
use toile::{Cadre, Couleur, Image, Toile};

/// Catégorie thématique pour la liste scrollable du menu contextuel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CategorieVisu {
    CosmosParticules,
    Geometrie3d,
    MesureSpectre,
}

impl CategorieVisu {
    pub const TOUTES: [CategorieVisu; 3] = [
        Self::CosmosParticules,
        Self::Geometrie3d,
        Self::MesureSpectre,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::CosmosParticules => "COSMOS & PARTICULES",
            Self::Geometrie3d => "GÉOMÉTRIE & 3D",
            Self::MesureSpectre => "MESURE & SPECTRE",
        }
    }
}

/// Les treize visualisations audio disponibles dans le module Visualisation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModeVisualiseur {
    /// Spirale émettrice et fils ultra-fins en incandescence additive.
    #[default]
    Constellation,
    /// Orbite Pulsar : fond respirant, bokehs optiques, réseau sur impacts et spectre double passe.
    OrbitePulsar,
    /// Cosmos Bulle : champ d'étoiles 3D radial, double anneau et double onde circulaire.
    CosmosBulle,
    /// Flux vectoriel fluide de particules à traînées courbes.
    Flux,
    /// Double grille filaire perspective ciel/sol déformée par la FFT.
    GrillePerspective,
    /// Polygones concentriques à rémanence et atténuation radiale inverse.
    Polygones,
    /// Faisceau de sinusoïdes optiques et nœuds reliés.
    Sinusoides,
    /// Sismographe multi-strates en parallaxe avec micro-blocs de transitoires.
    Sismographe,
    /// Nappe topographique de mémoire spectrale avec occlusion en perspective.
    Relief,
    /// Profil Décibel 2D défilant centré (rideau strié, micro-blocs lumineux, cibles glissantes).
    Decibel,
    /// Spectrogramme temps-fréquence défilant sur GPU.
    Spectrogramme,
    /// Analyseur de spectre FFT 64 bandes logarithmiques avec pics tombants.
    SpectreFft,
    /// Oscilloscope stéréo double passe + figure de phase Lissajous.
    Oscilloscope,
}

impl ModeVisualiseur {
    pub const TOUS: [ModeVisualiseur; 13] = [
        Self::Constellation,
        Self::OrbitePulsar,
        Self::CosmosBulle,
        Self::Flux,
        Self::GrillePerspective,
        Self::Polygones,
        Self::Sinusoides,
        Self::Sismographe,
        Self::Relief,
        Self::Decibel,
        Self::Spectrogramme,
        Self::SpectreFft,
        Self::Oscilloscope,
    ];

    /// Sélection par défaut du mode Showcase (favoris historiques d'ESV + Décibel et Flux).
    pub const FAVORIS_DEFAUT: [ModeVisualiseur; 7] = [
        Self::Decibel,
        Self::Constellation,
        Self::OrbitePulsar,
        Self::CosmosBulle,
        Self::Flux,
        Self::GrillePerspective,
        Self::Polygones,
    ];

    pub fn categorie(self) -> CategorieVisu {
        match self {
            Self::Constellation | Self::OrbitePulsar | Self::CosmosBulle | Self::Flux => {
                CategorieVisu::CosmosParticules
            }
            Self::GrillePerspective
            | Self::Polygones
            | Self::Sinusoides
            | Self::Sismographe
            | Self::Relief => CategorieVisu::Geometrie3d,
            Self::Decibel
            | Self::Spectrogramme
            | Self::SpectreFft
            | Self::Oscilloscope => CategorieVisu::MesureSpectre,
        }
    }

    pub fn index(self) -> usize {
        Self::TOUS.iter().position(|&m| m == self).unwrap_or(0)
    }

    pub fn suivant(self) -> Self {
        let i = (self.index() + 1) % Self::TOUS.len();
        Self::TOUS[i]
    }

    pub fn precedent(self) -> Self {
        let n = Self::TOUS.len();
        let i = (self.index() + n - 1) % n;
        Self::TOUS[i]
    }

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Constellation => "CONSTELLATION",
            Self::OrbitePulsar => "ORBITE PULSAR",
            Self::CosmosBulle => "COSMOS BULLE",
            Self::Flux => "FLUX PARTICULES",
            Self::GrillePerspective => "GRILLE 3D",
            Self::Polygones => "POLYGONES",
            Self::Sinusoides => "SINUSOÏDES",
            Self::Sismographe => "SISMOGRAPHE",
            Self::Relief => "RELIEF",
            Self::Decibel => "DÉCIBEL 2D",
            Self::Spectrogramme => "SPECTROGRAMME",
            Self::SpectreFft => "FFT 64",
            Self::Oscilloscope => "OSCILLO",
        }
    }

    pub fn depuis_cli(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "constellation" | "const" => Some(Self::Constellation),
            "pulsar" | "orbite" => Some(Self::OrbitePulsar),
            "cosmos" | "bulle" => Some(Self::CosmosBulle),
            "flux" | "champ" => Some(Self::Flux),
            "grille" | "grille3d" => Some(Self::GrillePerspective),
            "polygones" | "polyg" => Some(Self::Polygones),
            "sinusoides" | "sinu" | "eiko" => Some(Self::Sinusoides),
            "sismographe" | "sismo" => Some(Self::Sismographe),
            "relief" | "nappe" => Some(Self::Relief),
            "decibel" | "db" => Some(Self::Decibel),
            "spectro" | "spectrogramme" => Some(Self::Spectrogramme),
            "fft" | "spectre" => Some(Self::SpectreFft),
            "oscillo" | "oscilloscope" | "osc" => Some(Self::Oscilloscope),
            _ => None,
        }
    }
}

/// Mode de rotation des visualisations (modèle ESV).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeRotationVisu {
    /// Rotation automatique en fondu sur les visualisations favorites.
    #[default]
    Showcase,
    /// Rotation automatique aléatoire sur toute la bibliothèque.
    Aleatoire,
    /// Une seule visualisation fixe sans rotation automatique.
    Fixe,
}

impl ModeRotationVisu {
    pub const TOUS: [ModeRotationVisu; 3] = [Self::Showcase, Self::Aleatoire, Self::Fixe];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Showcase => "SHOWCASE",
            Self::Aleatoire => "ALÉATOIRE",
            Self::Fixe => "FIXE",
        }
    }
}

/// Réglages persistants du moteur de visualisations (Showcase, favoris, durée, HUD).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConfigShowcase {
    #[serde(default)]
    pub mode_rotation: ModeRotationVisu,
    #[serde(default = "duree_defaut")]
    pub duree_sec: f32,
    #[serde(default = "vrai_defaut")]
    pub shuffle: bool,
    #[serde(default = "favoris_defaut")]
    pub favoris: Vec<ModeVisualiseur>,
    #[serde(default = "vrai_defaut")]
    pub afficher_hud: bool,
}

fn duree_defaut() -> f32 {
    15.0
}

fn vrai_defaut() -> bool {
    true
}

fn favoris_defaut() -> Vec<ModeVisualiseur> {
    ModeVisualiseur::FAVORIS_DEFAUT.to_vec()
}

impl Default for ConfigShowcase {
    fn default() -> Self {
        Self {
            mode_rotation: ModeRotationVisu::Showcase,
            duree_sec: 15.0,
            shuffle: true,
            favoris: favoris_defaut(),
            afficher_hud: true,
        }
    }
}

impl ConfigShowcase {
    pub fn est_favori(&self, mode: ModeVisualiseur) -> bool {
        self.favoris.contains(&mode)
    }

    /// Ajoute ou retire un favori du Showcase (conserve toujours au moins un favori).
    pub fn basculer_favori(&mut self, mode: ModeVisualiseur) -> bool {
        if let Some(pos) = self.favoris.iter().position(|&m| m == mode) {
            if self.favoris.len() > 1 {
                self.favoris.remove(pos);
                return false;
            }
            return true;
        }
        self.favoris.push(mode);
        true
    }
}

struct TransitionFondu {
    vers: ModeVisualiseur,
    progression: f32,
    basculee: bool,
}

const DUREE_FONDU_SEC: f32 = 0.95;

/// État persistant des visualisations animées + minuterie Showcase et transition en fondu.
pub struct EtatVisualiseur {
    pub constellation: constellation::EtatConstellation,
    pub pulsar: pulsar::EtatPulsar,
    pub cosmos: cosmos::EtatCosmos,
    pub flux: flux::EtatFlux,
    pub grille3d: grille3d::EtatGrille3d,
    pub polygones: polygones::EtatPolygones,
    pub sinusoides: sinusoides::EtatSinusoides,
    pub sismographe: sismographe::EtatSismographe,
    pub relief: relief::EtatRelief,
    pub decibel: decibel::EtatDecibel,
    pub spectro: SpectrogrammeGpu,
    derniere_palette_spectro: Option<PaletteVisu>,
    temps_dans_mode: f32,
    transition: Option<TransitionFondu>,
    graine: u64,
    curseur_ordre: usize,
}

impl Default for EtatVisualiseur {
    fn default() -> Self {
        Self::nouveau()
    }
}

impl EtatVisualiseur {
    pub fn nouveau() -> Self {
        Self {
            constellation: constellation::EtatConstellation::default(),
            pulsar: pulsar::EtatPulsar::default(),
            cosmos: cosmos::EtatCosmos::default(),
            flux: flux::EtatFlux::default(),
            grille3d: grille3d::EtatGrille3d::default(),
            polygones: polygones::EtatPolygones::default(),
            sinusoides: sinusoides::EtatSinusoides::default(),
            sismographe: sismographe::EtatSismographe::default(),
            relief: relief::EtatRelief::default(),
            decibel: decibel::EtatDecibel::default(),
            spectro: SpectrogrammeGpu::nouveau(),
            derniere_palette_spectro: None,
            temps_dans_mode: 0.0,
            transition: None,
            graine: 0x5EED_B14A_0011_2233,
            curseur_ordre: 0,
        }
    }

    fn alea_usize(&mut self, max: usize) -> usize {
        if max <= 1 {
            return 0;
        }
        let mut x = self.graine;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.graine = x;
        (x as usize) % max
    }

    fn avancer_mode(&mut self, mode: ModeVisualiseur, dt: f32, trame: &TrameAnalyse) {
        match mode {
            ModeVisualiseur::Constellation => self.constellation.avancer(dt, trame),
            ModeVisualiseur::OrbitePulsar => self.pulsar.avancer(dt, trame),
            ModeVisualiseur::CosmosBulle => self.cosmos.avancer(dt, trame),
            ModeVisualiseur::Flux => self.flux.avancer(dt, trame),
            ModeVisualiseur::GrillePerspective => self.grille3d.avancer(dt, trame),
            ModeVisualiseur::Polygones => self.polygones.avancer(dt, trame),
            ModeVisualiseur::Sinusoides => self.sinusoides.avancer(dt, trame),
            ModeVisualiseur::Sismographe => self.sismographe.avancer(dt, trame),
            ModeVisualiseur::Relief => self.relief.avancer(dt, trame),
            ModeVisualiseur::Decibel => self.decibel.avancer(dt, trame),
            ModeVisualiseur::Spectrogramme
            | ModeVisualiseur::SpectreFft
            | ModeVisualiseur::Oscilloscope => {}
        }
    }

    /// Oublie les handles GPU périmés tout en conservant le mode et l'état d'animation.
    pub fn oublier_gpu(&mut self) {
        self.spectro.oublier_gpu();
    }

    /// Déclenche une transition douce en fondu (`950 ms`) vers une nouvelle visualisation.
    pub fn declencher_transition(&mut self, vers: ModeVisualiseur) {
        self.temps_dans_mode = 0.0;
        self.transition = Some(TransitionFondu {
            vers,
            progression: 0.0,
            basculee: false,
        });
    }

    /// Vrai lorsqu'une transition en fondu entre deux visualisations est en cours.
    pub fn en_transition(&self) -> bool {
        self.transition.is_some()
    }

    /// Opacité du voile de fondu (0 en régime stable, 1 au point de bascule `t = 0.5`).
    pub fn opacite_voile_transition(&self) -> f32 {
        let Some(ref tr) = self.transition else {
            return 0.0;
        };
        let p = tr.progression.clamp(0.0, 1.0);
        // Courbe sinusoïdale douce : 0 -> 1 à 0.5 -> 0 à 1.0
        (p * std::f32::consts::PI).sin().powf(1.25)
    }

    /// Avance la physique active, pilote la transition en fondu et gère la rotation Showcase / Aléatoire.
    pub fn avancer_showcase(
        &mut self,
        dt: f32,
        mode_actif: &mut ModeVisualiseur,
        cfg: &ConfigShowcase,
        trame: &TrameAnalyse,
        en_lecture: bool,
    ) {
        let dt = dt.clamp(0.002, 0.05);
        self.avancer_mode(*mode_actif, dt, trame);

        // Pré-avance la scène entrante pendant la transition pour éviter tout figement
        if let Some(ref tr) = self.transition {
            if tr.vers != *mode_actif {
                let cible = tr.vers;
                self.avancer_mode(cible, dt, trame);
            }
        }

        if let Some(ref mut tr) = self.transition {
            tr.progression += dt / DUREE_FONDU_SEC;
            if !tr.basculee && tr.progression >= 0.5 {
                *mode_actif = tr.vers;
                tr.basculee = true;
            }
            if tr.progression >= 1.0 {
                self.transition = None;
            }
            return;
        }

        if !en_lecture || cfg.mode_rotation == ModeRotationVisu::Fixe {
            return;
        }

        self.temps_dans_mode += dt;
        let duree = cfg.duree_sec.clamp(4.0, 300.0);
        if self.temps_dans_mode >= duree {
            self.temps_dans_mode = 0.0;
            if let Some(suivante) = self.choisir_suivante(*mode_actif, cfg) {
                if suivante != *mode_actif {
                    self.declencher_transition(suivante);
                }
            }
        }
    }

    fn choisir_suivante(
        &mut self,
        courant: ModeVisualiseur,
        cfg: &ConfigShowcase,
    ) -> Option<ModeVisualiseur> {
        let pool: &[ModeVisualiseur] = match cfg.mode_rotation {
            ModeRotationVisu::Fixe => return None,
            ModeRotationVisu::Aleatoire => &ModeVisualiseur::TOUS,
            ModeRotationVisu::Showcase => {
                if cfg.favoris.is_empty() {
                    &ModeVisualiseur::FAVORIS_DEFAUT
                } else {
                    &cfg.favoris
                }
            }
        };
        if pool.len() <= 1 {
            return pool.first().copied();
        }

        let utiliser_alea =
            cfg.mode_rotation == ModeRotationVisu::Aleatoire || cfg.shuffle;
        if utiliser_alea {
            for _ in 0..8 {
                let idx = self.alea_usize(pool.len());
                if pool[idx] != courant {
                    return Some(pool[idx]);
                }
            }
            pool.iter().copied().find(|&m| m != courant)
        } else {
            let pos = pool
                .iter()
                .position(|&m| m == courant)
                .unwrap_or(self.curseur_ordre % pool.len());
            let next = (pos + 1) % pool.len();
            self.curseur_ordre = next;
            Some(pool[next])
        }
    }

    /// Pré-chauffe les états animés et le spectrogramme pour un rendu immédiatement vivant (mode démo / capture).
    pub fn pre_remplir_demo(
        &mut self,
        toile: &mut Toile,
        theme: &ThemeBinamp,
        palette: PaletteVisu,
        t_fin: f32,
    ) {
        let c = palette.couleurs(theme);
        self.spectro.pre_remplir_demo(toile, &c, t_fin);
        self.derniere_palette_spectro = Some(palette);

        let pas = 1.0 / 60.0;
        let nb = 360usize;
        let debut = (t_fin - nb as f32 * pas).max(0.0);
        for i in 0..nb {
            let t = debut + i as f32 * pas;
            let trame = binamp_audio::trame_demonstration(t);
            self.decibel.avancer(pas, &trame);
            if i + 200 >= nb {
                self.sismographe.avancer(pas, &trame);
            }
            if i + 48 >= nb {
                self.constellation.avancer(pas, &trame);
                self.pulsar.avancer(pas, &trame);
                self.cosmos.avancer(pas, &trame);
                self.flux.avancer(pas, &trame);
                self.grille3d.avancer(pas, &trame);
                self.polygones.avancer(pas, &trame);
                self.sinusoides.avancer(pas, &trame);
                self.relief.avancer(pas, &trame);
            }
        }
    }
}

/// Zone interactive du panneau Visualisation (double-clic plein écran, clic droit menu contextuel).
#[derive(Clone, Copy, Debug, Default)]
pub struct GeometrieVisu {
    pub zone_ecran: Zone,
}

/// Peint le module Visualisation pur (sans barre de boutons), avec fondu de transition automatique
/// et micro-HUD discret optionnel façon ESV.
#[allow(clippy::too_many_arguments)]
pub fn peindre_module_visu(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    mode: ModeVisualiseur,
    palette: PaletteVisu,
    couleurs_perso: Option<&CouleursVisuPerso>,
    cfg: &ConfigShowcase,
    trame: &TrameAnalyse,
    etat: &mut EtatVisualiseur,
    titre_piste: Option<&str>,
    plein_ecran: bool,
    survole: bool,
    densite: f32,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometrieVisu {
    let mut geo = GeometrieVisu::default();
    if z.l < 32.0 || z.h < 32.0 {
        return geo;
    }

    let theme_eff = theme.pour_module(ModuleSkin::Visualisation);
    let theme = &theme_eff;
    let disp_visu = theme.disposition_visu();
    let est_tele_uhd = !plein_ecran && disp_visu == DispositionVisu::TeleUhd;
    let est_golden = !plein_ecran && disp_visu == DispositionVisu::GoldenHifi;
    let z_ecran = if plein_ecran {
        z
    } else if est_golden {
        preparer_cadre_visu_golden_hifi(img, rep, theme, z, sprites_hifi)
    } else if est_tele_uhd {
        preparer_cadre_tele_uhd(img, rep, theme, z)
    } else if theme.style == StyleTheme::Papier {
        z.retrait(7.0)
    } else {
        z.retrait(4.0)
    };
    geo.zone_ecran = z_ecran;

    let rayon_coins = if plein_ecran || est_tele_uhd || est_golden {
        0.0
    } else {
        theme.rayon_boite(z_ecran.l, z_ecran.h, 16.0)
    };

    peindre_visualiseur_interne(
        toile,
        img,
        rep,
        theme,
        z_ecran,
        rayon_coins,
        !plein_ecran && !est_tele_uhd && !est_golden,
        mode,
        palette,
        couleurs_perso,
        trame,
        etat,
        densite,
    );

    // Voile doux de fondu lors d'une transition Showcase / Aléatoire
    let alpha_voile = etat.opacite_voile_transition();
    if alpha_voile > 0.005 {
        let base_c = palette.couleurs(theme);
        let c = match couleurs_perso {
            Some(cp) => cp.appliquer(&base_c),
            None => base_c,
        };
        rect_arrondi(
            img,
            rep,
            z_ecran,
            c.fond.alpha(alpha_voile.clamp(0.0, 1.0)),
            rayon_coins,
        );
    }

    if est_golden {
        finaliser_cadre_visu_golden_hifi(img, rep, theme, z_ecran);
    } else if est_tele_uhd {
        finaliser_cadre_tele_uhd(img, rep, theme, z_ecran);
    }

    // HUD discret optionnel (surimpression légère façon ESV)
    if cfg.afficher_hud && z_ecran.l >= 220.0 && z_ecran.h >= 84.0 {
        let mode_lbl = match cfg.mode_rotation {
            ModeRotationVisu::Showcase => format!(
                "SHOWCASE · {}s{}",
                cfg.duree_sec.round() as u32,
                if cfg.shuffle { " · ALÉA" } else { "" }
            ),
            ModeRotationVisu::Aleatoire => {
                format!("ALÉATOIRE · {}s", cfg.duree_sec.round() as u32)
            }
            ModeRotationVisu::Fixe => "FIXE".into(),
        };

        let y_hud = z_ecran.bas() - if rayon_coins > 0.5 { 20.0 } else { 18.0 };
        let est_clair = theme.mode == ModeTheme::Clair;
        let col_hud = if est_clair {
            theme
                .texte_secondaire
                .alpha(if survole || plein_ecran { 0.82 } else { 0.62 })
        } else {
            Couleur([212, 218, 228, if survole || plein_ecran { 165 } else { 105 }])
        };
        let col_titre_hud = if est_clair {
            theme.texte.alpha(0.88)
        } else {
            Couleur([232, 236, 244, 190])
        };

        if plein_ecran {
            if let Some(titre) = titre_piste.filter(|t| !t.is_empty()) {
                texte(
                    toile,
                    img,
                    rep,
                    &format!("{}  ·  {}", titre, mode.etiquette()),
                    &theme.police_mono,
                    10.0,
                    600.0,
                    z_ecran.x + 14.0,
                    y_hud - 2.0,
                    col_titre_hud,
                    densite,
                );
            }
            let droite_txt = format!("{mode_lbl}  ·  CLIC DROIT : MENU  ·  2×CLIC / ÉCHAP : QUITTER");
            texte_droite(
                toile,
                img,
                rep,
                &droite_txt,
                &theme.police_mono,
                9.0,
                500.0,
                Zone::new(z_ecran.x, y_hud - 2.0, z_ecran.l, 14.0),
                14.0,
                col_hud,
                densite,
            );
        } else {
            let droite_txt = if survole {
                format!("{mode_lbl}  ·  CLIC DROIT : OPTIONS  ·  2×CLIC : PLEIN ÉCRAN")
            } else {
                mode_lbl
            };
            let retrait_d = if rayon_coins > 0.5 { 16.0 } else { 10.0 };
            texte_droite(
                toile,
                img,
                rep,
                &droite_txt,
                &theme.police_mono,
                8.5,
                500.0,
                Zone::new(z_ecran.x, y_hud, z_ecran.l, 14.0),
                retrait_d,
                col_hud,
                densite,
            );
        }
    }

    geo
}

/// Peint uniquement la toile de visualisation, utilisable dans Binamp, Eiko ou toute application BVue.
#[allow(clippy::too_many_arguments)]
pub fn peindre_visualiseur(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    mode: ModeVisualiseur,
    palette: PaletteVisu,
    trame: &TrameAnalyse,
    etat: &mut EtatVisualiseur,
    densite: f32,
) {
    let rayon = theme.rayon_boite(z.l, z.h, 16.0);
    peindre_visualiseur_interne(
        toile, img, rep, theme, z, rayon, true, mode, palette, None, trame, etat, densite,
    );
}

#[allow(clippy::too_many_arguments)]
fn peindre_visualiseur_interne(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    rayon_coins: f32,
    avec_bordure: bool,
    mode: ModeVisualiseur,
    palette: PaletteVisu,
    couleurs_perso: Option<&CouleursVisuPerso>,
    trame: &TrameAnalyse,
    etat: &mut EtatVisualiseur,
    densite: f32,
) {
    if z.l < 24.0 || z.h < 24.0 {
        return;
    }

    // En thème Hi-Fi (dalle téléviseur UHD), la visualisation tourne toujours sur fond sombre OLED
    let base_c = if theme.style == StyleTheme::Hifi && theme.mode == ModeTheme::Clair {
        let sombre = theme.avec_mode(ModeTheme::Sombre);
        palette.couleurs(&sombre)
    } else {
        palette.couleurs(theme)
    };
    let c = match couleurs_perso {
        Some(cp) => cp.appliquer(&base_c),
        None => base_c,
    };
    let r = rayon_coins.min(z.l * 0.5).min(z.h * 0.5).max(0.0);
    if r > 0.5 {
        rect_arrondi(img, rep, z, c.fond, r);
    } else if avec_bordure {
        cadre(img, rep, z, c.fond, theme.bord, 1.0);
    } else {
        rect_arrondi(img, rep, z, c.fond, 0.0);
    }

    // Découpage strict sur la zone : aucun trait, particule ou fond carré ne déborde
    img.decouper(Some([
        z.x * densite,
        z.y * densite,
        z.l * densite,
        z.h * densite,
    ]));

    let inner = if avec_bordure { z.retrait(1.0) } else { z };
    match mode {
        ModeVisualiseur::Constellation => {
            constellation::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &mut etat.constellation,
                densite,
            );
        }
        ModeVisualiseur::OrbitePulsar => {
            pulsar::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &mut etat.pulsar,
                densite,
            );
        }
        ModeVisualiseur::CosmosBulle => {
            cosmos::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &mut etat.cosmos,
                densite,
            );
        }
        ModeVisualiseur::Flux => {
            flux::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &etat.flux,
                densite,
            );
        }
        ModeVisualiseur::GrillePerspective => {
            grille3d::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &mut etat.grille3d,
                densite,
            );
        }
        ModeVisualiseur::Polygones => {
            polygones::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &mut etat.polygones,
                densite,
            );
        }
        ModeVisualiseur::Sinusoides => {
            sinusoides::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &mut etat.sinusoides,
                densite,
            );
        }
        ModeVisualiseur::Sismographe => {
            sismographe::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &etat.sismographe,
                densite,
            );
        }
        ModeVisualiseur::Relief => {
            relief::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &mut etat.relief,
                densite,
            );
        }
        ModeVisualiseur::Decibel => {
            decibel::peindre(
                toile,
                img,
                rep,
                theme,
                &c,
                inner,
                trame,
                &etat.decibel,
                densite,
            );
        }
        ModeVisualiseur::Spectrogramme => {
            if etat.derniere_palette_spectro != Some(palette) {
                etat.derniere_palette_spectro = Some(palette);
            }
            etat.spectro
                .peindre(toile, img, rep, theme, &c, inner, trame, densite);
        }
        ModeVisualiseur::SpectreFft => {
            fft::peindre(toile, img, rep, theme, &c, inner, trame, densite);
        }
        ModeVisualiseur::Oscilloscope => {
            oscillo::peindre(toile, img, rep, theme, &c, inner, trame, densite);
        }
    }

    // Arrondir proprement les 4 coins (anti-aliasé GPU) pour tous les moteurs (y compris spectrogramme GPU)
    if r > 0.5 {
        img.boite(Cadre::coins([z.x, z.y, z.l, z.h], r, theme.surface, rep));
    }
    img.decouper(None);

    if avec_bordure {
        if r > 0.5 {
            cadre_arrondi(img, rep, z, Couleur::TRANSPARENT, theme.bord, 1.15, r);
        } else {
            cadre(img, rep, z, Couleur::TRANSPARENT, theme.bord, 1.0);
        }
    }
}
