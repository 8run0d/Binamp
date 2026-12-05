//! Disque rotatif interactif multi-échelles (souris et tactile) :
//! plateau CD/vinyle à styles multiples ou pochette d'album tournante, fine bande radiale couleur
//! d'accent (portant un texte tournant), lueur subtile en rotation, moyeu central épuré et
//! manipulation tactile/souris avec inertie.

use crate::dessin::{rect, texte, tronquer, Zone};
use crate::theme::{BudgetGraphique, ModeTheme, ThemeBinamp};
use glam::{Mat4, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use toile::{Couleur, Disque, Image, Lecture, Melange, StyleTexte, Texture, Toile, Vignette};

/// Vitesse angulaire nominale à 1,0× : 33⅓ tours par minute (≈ 3,49 rad/s).
pub const VITESSE_ANGULAIRE_BASE: f32 = (33.333_333 / 60.0) * 2.0 * PI;

/// Apparence de la surface du disque rotatif.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StyleDisque {
    #[default]
    AlbumAuto,
    Aluminium,
    VinyleNoir,
    TitaneFume,
    Minimal,
}

impl StyleDisque {
    pub const TOUS: [StyleDisque; 5] = [
        Self::AlbumAuto,
        Self::Aluminium,
        Self::VinyleNoir,
        Self::TitaneFume,
        Self::Minimal,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::AlbumAuto => "POCHETTE ALBUM",
            Self::Aluminium => "ALUMINIUM",
            Self::VinyleNoir => "VINYLE",
            Self::TitaneFume => "TITANE",
            Self::Minimal => "MINIMAL",
        }
    }

    pub fn suivant(self) -> Self {
        let idx = Self::TOUS.iter().position(|&s| s == self).unwrap_or(0);
        Self::TOUS[(idx + 1) % Self::TOUS.len()]
    }
}

/// Options de rendu du disque rotatif (style de surface, lueur en rotation, texture de pochette).
#[derive(Clone, Copy, Debug)]
pub struct OptionsDisque {
    pub style: StyleDisque,
    pub glow_rotation: bool,
    /// Texture circulaire avec trou central (plateau CD du thème Classique).
    pub texture_pochette: Option<Texture>,
    /// Texture carrée pleine 256×256 (jaquette imprimée de la cassette du thème Papier).
    pub texture_jaquette: Option<Texture>,
}

impl Default for OptionsDisque {
    fn default() -> Self {
        Self {
            style: StyleDisque::AlbumAuto,
            glow_rotation: true,
            texture_pochette: None,
            texture_jaquette: None,
        }
    }
}

/// État physique et tactile/souris du disque rotatif (et des deux bobines de la cassette Papier).
#[derive(Clone, Debug)]
pub struct EtatDisque {
    pub angle_rad: f32,
    /// Angle courant de la bobine gauche (débitrice) de la cassette Papier.
    pub angle_bobine_g: f32,
    /// Angle courant de la bobine droite (réceptrice) de la cassette Papier.
    pub angle_bobine_d: f32,
    /// Identifiant de la bobine saisie (`0` = disque ou bobine gauche, `1` = bobine droite).
    pub bobine_saisie: u8,
    pub vitesse_courante: f32,
    pub vitesse_cible_geste: Option<f32>,
    pub saisi: bool,
    pub contact_tactile: Option<u64>,
    dernier_angle_main: f32,
    temps_sans_mouvement: f32,
}

impl Default for EtatDisque {
    fn default() -> Self {
        Self {
            angle_rad: -0.52,
            angle_bobine_g: 0.35,
            angle_bobine_d: 1.42,
            bobine_saisie: 0,
            vitesse_courante: 0.0,
            vitesse_cible_geste: None,
            saisi: false,
            contact_tactile: None,
            dernier_angle_main: 0.0,
            temps_sans_mouvement: 0.0,
        }
    }
}

/// Rayons normalisés (relatifs au rayon maximal de bande) des deux bobines de cassette
/// selon la progression du morceau (`0.0` = début, gauche pleine ; `1.0` = fin, droite pleine).
#[inline]
fn rayons_bobines_norm(progression: f32) -> (f32, f32) {
    let p = progression.clamp(0.0, 1.0);
    let r_hub2 = 0.41_f32 * 0.41_f32;
    let diff = 1.0 - r_hub2;
    let rg = (r_hub2 + (1.0 - p) * diff).sqrt();
    let rd = (r_hub2 + p * diff).sqrt();
    (rg, rd)
}

impl EtatDisque {
    pub fn saisir(&mut self, centre: [f32; 2], px: f32, py: f32, contact_id: Option<u64>) {
        self.saisir_bobine(0, centre, px, py, contact_id);
    }

    pub fn saisir_bobine(
        &mut self,
        bobine: u8,
        centre: [f32; 2],
        px: f32,
        py: f32,
        contact_id: Option<u64>,
    ) {
        self.saisi = true;
        self.bobine_saisie = bobine;
        self.contact_tactile = contact_id;
        self.dernier_angle_main = (py - centre[1]).atan2(px - centre[0]);
        self.vitesse_cible_geste = Some(0.0);
        self.temps_sans_mouvement = 0.0;
    }

    pub fn deplacer(&mut self, centre: [f32; 2], px: f32, py: f32, dt: f32) -> f32 {
        self.deplacer_avec_progression(centre, px, py, dt, 0.38)
    }

    pub fn deplacer_avec_progression(
        &mut self,
        centre: [f32; 2],
        px: f32,
        py: f32,
        dt: f32,
        progression: f32,
    ) -> f32 {
        if !self.saisi {
            return self.vitesse_courante;
        }
        let dx = px - centre[0];
        let dy = py - centre[1];
        if dx * dx + dy * dy < 25.0 {
            return self.vitesse_cible_geste.unwrap_or(0.0);
        }
        let angle = dy.atan2(dx);
        let mut delta = angle - self.dernier_angle_main;
        while delta > PI {
            delta -= 2.0 * PI;
        }
        while delta < -PI {
            delta += 2.0 * PI;
        }
        self.dernier_angle_main = angle;

        if delta.abs() > 0.0008 {
            self.angle_rad = (self.angle_rad + delta).rem_euclid(2.0 * PI);
            // Couplage mécanique réaliste entre les deux bobines de la cassette
            let (rg, rd) = rayons_bobines_norm(progression);
            let (dg, dd) = if self.bobine_saisie == 1 {
                (delta * (rd / rg), delta)
            } else {
                (delta, delta * (rg / rd))
            };
            self.angle_bobine_g = (self.angle_bobine_g + dg).rem_euclid(2.0 * PI);
            self.angle_bobine_d = (self.angle_bobine_d + dd).rem_euclid(2.0 * PI);

            let dt_s = dt.clamp(0.004, 0.05);
            let brut = (delta / dt_s) / VITESSE_ANGULAIRE_BASE;
            let borne = brut.clamp(-4.0, 4.0);
            let prev = self.vitesse_cible_geste.unwrap_or(0.0);
            let lisse = prev + (borne - prev) * 0.42;
            self.vitesse_cible_geste = Some(lisse);
            self.vitesse_courante = lisse;
            self.temps_sans_mouvement = 0.0;
            lisse
        } else {
            self.vitesse_cible_geste.unwrap_or(0.0)
        }
    }

    pub fn relacher(&mut self) {
        self.saisi = false;
        self.bobine_saisie = 0;
        self.contact_tactile = None;
        self.vitesse_cible_geste = None;
        self.temps_sans_mouvement = 0.0;
    }

    pub fn avancer(&mut self, dt: f32, en_lecture: bool) -> Option<f32> {
        self.avancer_avec_progression(dt, en_lecture, 0.38)
    }

    pub fn avancer_avec_progression(
        &mut self,
        dt: f32,
        en_lecture: bool,
        progression: f32,
    ) -> Option<f32> {
        let dt_s = dt.clamp(0.0, 0.05);
        if self.saisi {
            self.temps_sans_mouvement += dt_s;
            if self.temps_sans_mouvement > 0.055 {
                let cur = self.vitesse_cible_geste.unwrap_or(0.0);
                let decay = (-dt_s * 18.0).exp();
                let next = if cur.abs() < 0.03 { 0.0 } else { cur * decay };
                self.vitesse_cible_geste = Some(next);
                self.vitesse_courante = next;
            }
            return self.vitesse_cible_geste;
        }

        let cible = if en_lecture { 1.0 } else { 0.0 };
        let taux = if cible > self.vitesse_courante { 8.5 } else { 11.0 };
        let alpha = 1.0 - (-dt_s * taux).exp();
        self.vitesse_courante += (cible - self.vitesse_courante) * alpha;
        if (self.vitesse_courante - cible).abs() < 0.002 {
            self.vitesse_courante = cible;
        }
        let d_ang = self.vitesse_courante * VITESSE_ANGULAIRE_BASE * dt_s;
        self.angle_rad = (self.angle_rad + d_ang).rem_euclid(2.0 * PI);
        // Vitesse angulaire inversement proportionnelle au rayon de bande de chaque bobine
        let (rg, rd) = rayons_bobines_norm(progression);
        let d_bande = self.vitesse_courante * 1.95 * dt_s;
        self.angle_bobine_g = (self.angle_bobine_g + d_bande / rg).rem_euclid(2.0 * PI);
        self.angle_bobine_d = (self.angle_bobine_d + d_bande / rd).rem_euclid(2.0 * PI);
        None
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GeometrieDisque {
    pub centre: [f32; 2],
    pub rayon: f32,
}

impl GeometrieDisque {
    #[inline]
    pub fn contient(&self, px: f32, py: f32) -> bool {
        if self.rayon <= 1.0 {
            return false;
        }
        let dx = px - self.centre[0];
        let dy = py - self.centre[1];
        dx * dx + dy * dy <= self.rayon * self.rayon
    }
}

/// Peint le disque rotatif avec les options par défaut et sans anneau de titre.
#[allow(clippy::too_many_arguments)]
pub fn peindre_disque(
    toile: &mut Toile,
    img: &mut Image,
    rep_ecran: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    zone: Zone,
    etat: &EtatDisque,
    texte_bande: &str,
    niveau_audio: f32,
    survole: bool,
    densite: f32,
) -> GeometrieDisque {
    peindre_disque_complet(
        toile,
        img,
        rep_ecran,
        ecran_mat,
        theme,
        zone,
        etat,
        texte_bande,
        "",
        &OptionsDisque::default(),
        niveau_audio,
        survole,
        densite,
    )
}

/// Peint le disque rotatif avec anneau circulaire de titre et options par défaut.
#[allow(clippy::too_many_arguments)]
pub fn peindre_disque_avec_titre(
    toile: &mut Toile,
    img: &mut Image,
    rep_ecran: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    zone: Zone,
    etat: &EtatDisque,
    texte_bande: &str,
    titre_anneau: &str,
    niveau_audio: f32,
    survole: bool,
    densite: f32,
) -> GeometrieDisque {
    peindre_disque_complet(
        toile,
        img,
        rep_ecran,
        ecran_mat,
        theme,
        zone,
        etat,
        texte_bande,
        titre_anneau,
        &OptionsDisque::default(),
        niveau_audio,
        survole,
        densite,
    )
}

/// Variante complète du disque rotatif : gère la pochette d'album tournante ou les styles
/// procéduraux, l'assombrissement subtil au repos, la fine bande radiale couleur d'accent,
/// la lueur douce en rotation, l'anneau typographique périphérique et un moyeu central épuré.
#[allow(clippy::too_many_arguments)]
pub fn peindre_disque_complet(
    toile: &mut Toile,
    img: &mut Image,
    rep_ecran: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    zone: Zone,
    etat: &EtatDisque,
    texte_bande: &str,
    titre_anneau: &str,
    opts: &OptionsDisque,
    niveau_audio: f32,
    survole: bool,
    densite: f32,
) -> GeometrieDisque {
    let _ = niveau_audio;
    let rayon = (zone.l.min(zone.h) * 0.5 - 2.0).max(10.0);
    let centre = zone.centre();
    let geo = GeometrieDisque { centre, rayon };

    let actif = survole || etat.saisi;
    let facteur_lum = if actif { 1.0 } else { 0.86 };
    let vitesse_abs = etat.vitesse_courante.abs();
    let glow_actif =
        opts.glow_rotation && vitesse_abs > 0.08 && theme.budget != BudgetGraphique::Sobre;
    let boost = vitesse_abs.clamp(0.0, 1.4);

    // 1. Subtile ombre d'assise sous le CD pour le détacher du fond sans cadre
    if rayon >= 24.0 {
        let ombre = Disque::plein(
            [centre[0], centre[1] + 2.5],
            rayon + 2.0,
            Couleur([0, 0, 0, if theme.mode == ModeTheme::Sombre { 95 } else { 42 }]),
            rep_ecran,
        )
        .flou(5.0);
        img.disque(ombre, Melange::Normal);
    }

    let ep_ext = if etat.saisi {
        2.2
    } else if survole {
        1.8
    } else if rayon >= 40.0 {
        1.4
    } else {
        1.1
    };
    let halo_ext = if glow_actif {
        4.5 + 2.0 * boost
    } else if etat.saisi && theme.budget != BudgetGraphique::Sobre {
        3.5
    } else {
        0.0
    };
    let c_accent = if actif {
        theme.accent
    } else {
        moduler_luminosite(theme.accent, 0.92)
    };

    // 2. Surface du disque : vraie pochette circulaire tournante ou matière procédurale selon le style
    let angle = etat.angle_rad;
    let a_pochette = opts.style == StyleDisque::AlbumAuto && opts.texture_pochette.is_some();

    if let (StyleDisque::AlbumAuto, Some(tex)) = (opts.style, opts.texture_pochette) {
        let mat_disque = ecran_mat
            * Mat4::from_translation(Vec3::new(centre[0], centre[1], 0.0))
            * Mat4::from_rotation_z(angle);
        let rep_disque = img.repere(mat_disque);
        let teinte = if actif {
            Couleur([255, 255, 255, 255])
        } else {
            Couleur([222, 222, 222, 255])
        };
        img.vignette(
            tex,
            Vignette {
                rect: [-rayon, -rayon, 2.0 * rayon, 2.0 * rayon],
                uv: [0.0, 0.0, 1.0, 1.0],
                teinte,
                repere: rep_disque,
                lecture: Lecture::Image as u32,
            },
        );
        // Liseré externe couleur d'accent posé par-dessus la pochette
        img.disque(
            Disque::plein(centre, rayon, Couleur::TRANSPARENT, rep_ecran)
                .lisere(c_accent, ep_ext, halo_ext, 0.0, 0.0)
                .lisere_seul(),
            Melange::Normal,
        );
    } else {
        let style_effectif = match opts.style {
            StyleDisque::AlbumAuto => StyleDisque::Aluminium,
            autre => autre,
        };
        match style_effectif {
            StyleDisque::Aluminium | StyleDisque::AlbumAuto => {
                let (c_clair, c_profond) = match theme.mode {
                    ModeTheme::Sombre => (
                        moduler_luminosite(Couleur([76, 82, 92, 255]), facteur_lum),
                        moduler_luminosite(Couleur([46, 50, 58, 255]), facteur_lum),
                    ),
                    ModeTheme::Clair => (
                        moduler_luminosite(Couleur([192, 188, 180, 255]), facteur_lum),
                        moduler_luminosite(Couleur([154, 150, 142, 255]), facteur_lum),
                    ),
                };
                let mut plateau = Disque::plein(centre, rayon, c_clair, rep_ecran)
                    .degrade(c_clair, c_profond, [-0.26, -0.28], 1.10)
                    .lisere(c_accent, ep_ext, halo_ext, 0.0, 0.0);
                plateau.grain = if theme.budget == BudgetGraphique::Sobre {
                    0.055
                } else {
                    0.11
                };
                img.disque(plateau, Melange::Normal);
            }
            StyleDisque::VinyleNoir => {
                let (c_clair, c_profond) = match theme.mode {
                    ModeTheme::Sombre => (
                        moduler_luminosite(Couleur([30, 32, 36, 255]), facteur_lum),
                        moduler_luminosite(Couleur([14, 15, 18, 255]), facteur_lum),
                    ),
                    ModeTheme::Clair => (
                        moduler_luminosite(Couleur([40, 42, 46, 255]), facteur_lum),
                        moduler_luminosite(Couleur([20, 22, 26, 255]), facteur_lum),
                    ),
                };
                let mut plateau = Disque::plein(centre, rayon, c_clair, rep_ecran)
                    .degrade(c_clair, c_profond, [-0.24, -0.26], 1.20)
                    .lisere(c_accent, ep_ext, halo_ext, 0.0, 0.0);
                plateau.grain = if theme.budget == BudgetGraphique::Sobre {
                    0.015
                } else {
                    0.032
                };
                img.disque(plateau, Melange::Normal);

                // Cinq fins sillons concentriques très subtils
                if rayon >= 24.0 {
                    let c_sillon = Couleur([220, 226, 236, if actif { 18 } else { 13 }]);
                    for &ratio in &[0.34_f32, 0.47, 0.60, 0.73, 0.85] {
                        img.disque(
                            Disque::plein(centre, rayon * ratio, Couleur::TRANSPARENT, rep_ecran)
                                .lisere(c_sillon, 0.8, 0.0, 0.0, 0.0)
                                .lisere_seul(),
                            Melange::Normal,
                        );
                    }
                }
            }
            StyleDisque::TitaneFume => {
                let (c_clair, c_profond) = match theme.mode {
                    ModeTheme::Sombre => (
                        moduler_luminosite(Couleur([64, 73, 86, 255]), facteur_lum),
                        moduler_luminosite(Couleur([36, 42, 52, 255]), facteur_lum),
                    ),
                    ModeTheme::Clair => (
                        moduler_luminosite(Couleur([148, 156, 168, 255]), facteur_lum),
                        moduler_luminosite(Couleur([108, 116, 128, 255]), facteur_lum),
                    ),
                };
                let mut plateau = Disque::plein(centre, rayon, c_clair, rep_ecran)
                    .degrade(c_clair, c_profond, [-0.22, -0.30], 1.15)
                    .lisere(c_accent, ep_ext, halo_ext, 0.0, 0.0);
                plateau.grain = if theme.budget == BudgetGraphique::Sobre {
                    0.03
                } else {
                    0.06
                };
                img.disque(plateau, Melange::Normal);
            }
            StyleDisque::Minimal => {
                let c_uni = match theme.mode {
                    ModeTheme::Sombre => moduler_luminosite(Couleur([44, 47, 54, 255]), facteur_lum),
                    ModeTheme::Clair => {
                        moduler_luminosite(Couleur([176, 172, 164, 255]), facteur_lum)
                    }
                };
                let plateau = Disque::plein(centre, rayon, c_uni, rep_ecran)
                    .lisere(c_accent, ep_ext, halo_ext, 0.0, 0.0);
                img.disque(plateau, Melange::Normal);
            }
        }
    }

    // 3. Fine bande radiale couleur d'accent du centre jusqu'à la circonférence
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let demi_ep = if rayon < 30.0 {
        (rayon * 0.16).clamp(2.4, 4.6)
    } else {
        (rayon * 0.105).clamp(2.8, 10.2)
    };
    let r_depart = (rayon * 0.06).max(1.0);
    // Corde exacte en deçà du liseré externe pour que la bande reste proprement inscrite dans le CD
    let r_interne = (rayon - ep_ext * 0.8).max(r_depart + 1.0);

    if glow_actif {
        let atten_mode = if theme.mode == ModeTheme::Clair {
            0.65
        } else {
            1.0
        };
        let k_vit = ((vitesse_abs - 0.08) / 0.92).clamp(0.15, 1.15);
        let alpha_ext_glow = (0.08 * k_vit * atten_mode).clamp(0.0, 0.25);
        let alpha_int_glow = (0.18 * k_vit * atten_mode).clamp(0.0, 0.40);

        let poly_exterieur =
            polygone_bande(centre, cos_a, sin_a, r_depart, r_interne, demi_ep + 5.5);
        img.polygone(
            rep_ecran,
            &poly_exterieur,
            theme.accent.alpha(alpha_ext_glow),
        );

        let poly_interieur =
            polygone_bande(centre, cos_a, sin_a, r_depart, r_interne, demi_ep + 2.8);
        img.polygone(
            rep_ecran,
            &poly_interieur,
            theme.accent.alpha(alpha_int_glow),
        );
    }

    let poly_bande = polygone_bande(centre, cos_a, sin_a, r_depart, r_interne, demi_ep);
    img.polygone(rep_ecran, &poly_bande, c_accent);

    // 3 bis. Fin anneau circulaire typographique du titre sur le bord extérieur (grand CD uniquement) :
    // lettres serrées dans chaque mot, espacement naturel entre les mots.
    if rayon >= 58.0 && !titre_anneau.is_empty() {
        let surface_sombre = theme.mode == ModeTheme::Sombre
            || (!a_pochette && opts.style == StyleDisque::VinyleNoir);
        peindre_anneau_titre(
            toile,
            img,
            ecran_mat,
            theme,
            surface_sombre,
            centre,
            rayon,
            ep_ext,
            demi_ep,
            angle,
            titre_anneau,
            densite,
        );
    }

    // 4. Texte à l'intérieur de la bande radiale couleur d'accent (contraste automatique)
    let r_fin = (r_interne * r_interne - demi_ep * demi_ep)
        .max(r_depart * r_depart)
        .sqrt();
    if rayon >= 38.0 && !texte_bande.is_empty() {
        let taille_police = (demi_ep * 1.15).clamp(6.8, 9.2);
        let longueur_dispo = (r_fin - rayon * 0.21).max(16.0);
        let max_chars = ((longueur_dispo / (taille_police * 0.56)) as usize).max(6);
        let libelle = tronquer(&texte_bande.to_ascii_uppercase(), max_chars);

        let mat_bande = ecran_mat
            * Mat4::from_translation(Vec3::new(centre[0], centre[1], 0.0))
            * Mat4::from_rotation_z(angle);
        let rep_bande = img.repere(mat_bande);

        let style = StyleTexte::new(&theme.police_mono, taille_police, 600.0);
        let paragraphe = toile.paragraphe(&libelle, &style);
        let x_txt = rayon * 0.19 + ((longueur_dispo - paragraphe.largeur).max(0.0)) * 0.32;
        let y_txt = -paragraphe.hauteur * 0.5;
        toile.poser(
            img,
            &paragraphe,
            rep_bande,
            Vec2::new(x_txt, y_txt),
            theme.bouton_texte_survol,
            densite,
            1.0,
        );
    }

    // 5. Moyeu central épuré : trou couleur fond uniquement (avec très léger filet d'assise sur pochette)
    let r_trou = (rayon * 0.115).max(2.2);
    if a_pochette {
        img.disque(
            Disque::plein(centre, r_trou + 0.5, Couleur::TRANSPARENT, rep_ecran)
                .lisere(Couleur([0, 0, 0, 52]), 1.0, 0.0, 0.0, 0.0)
                .lisere_seul(),
            Melange::Normal,
        );
    }
    img.disque(
        Disque::plein(centre, r_trou, theme.fond, rep_ecran),
        Melange::Normal,
    );

    // 6. Micro-badge de vitesse lors de la manipulation manuelle
    if etat.saisi && rayon >= 36.0 {
        let txt = if etat.vitesse_courante.abs() < 0.06 {
            "HOLD".to_string()
        } else {
            format!("{:+.1}×", etat.vitesse_courante)
        };
        let bw = 42.0;
        let bh = 15.0;
        let bz = Zone::new(centre[0] - bw * 0.5, centre[1] + rayon - bh - 2.0, bw, bh);
        rect(img, rep_ecran, bz, theme.accent);
        texte(
            toile,
            img,
            rep_ecran,
            &txt,
            &theme.police_mono,
            9.0,
            700.0,
            bz.x + 6.0,
            bz.y + 2.0,
            theme.bouton_texte_survol,
            densite,
        );
    }

    geo
}

/// Calcule les quatre sommets d'une bande radiale centrée sur l'angle `(cos_a, sin_a)`
/// et exactement inscrite dans la corde de rayon `r_interne`.
#[inline]
fn polygone_bande(
    centre: [f32; 2],
    cos_a: f32,
    sin_a: f32,
    r_depart: f32,
    r_interne: f32,
    demi_largeur: f32,
) -> [[f32; 3]; 4] {
    let perp_x = -sin_a;
    let perp_y = cos_a;
    let demi = demi_largeur.min((r_interne - 0.5).max(0.5));
    let r_fin = (r_interne * r_interne - demi * demi)
        .max(r_depart * r_depart)
        .sqrt();
    [
        [
            centre[0] + cos_a * r_depart + perp_x * demi,
            centre[1] + sin_a * r_depart + perp_y * demi,
            0.0,
        ],
        [
            centre[0] + cos_a * r_fin + perp_x * demi,
            centre[1] + sin_a * r_fin + perp_y * demi,
            0.0,
        ],
        [
            centre[0] + cos_a * r_fin - perp_x * demi,
            centre[1] + sin_a * r_fin - perp_y * demi,
            0.0,
        ],
        [
            centre[0] + cos_a * r_depart - perp_x * demi,
            centre[1] + sin_a * r_depart - perp_y * demi,
            0.0,
        ],
    ]
}

/// Multiplie les composantes RVB d'une couleur par un facteur de luminosité en préservant son alpha.
#[inline]
fn moduler_luminosite(c: Couleur, facteur: f32) -> Couleur {
    let [r, g, b, a] = c.0;
    Couleur([
        (r as f32 * facteur).clamp(0.0, 255.0).round() as u8,
        (g as f32 * facteur).clamp(0.0, 255.0).round() as u8,
        (b as f32 * facteur).clamp(0.0, 255.0).round() as u8,
        a,
    ])
}

/// Peint le fin anneau circulaire de texte du titre sur la périphérie du grand disque.
/// Les lettres de chaque mot sont serrées en paquets compacts, avec un espacement naturel
/// entre les mots (sans étirement artificiel jusqu'à couvrir tout le tour du disque).
#[allow(clippy::too_many_arguments)]
fn peindre_anneau_titre(
    toile: &mut Toile,
    img: &mut Image,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    surface_sombre: bool,
    centre: [f32; 2],
    rayon: f32,
    ep_ext: f32,
    demi_ep_bande: f32,
    angle_bande: f32,
    titre: &str,
    densite: f32,
) {
    // Extraire les vrais paquets de mots en majuscules (sans séparateurs isolés)
    let mots: Vec<Vec<char>> = titre
        .split(|c: char| c.is_whitespace() || matches!(c, '—' | '–' | '|' | '/' | '·'))
        .map(|s| s.trim_matches(|c: char| matches!(c, '-' | '_' | '.' | ',' | ':')))
        .filter(|s| !s.is_empty())
        .map(|s| s.to_uppercase().chars().collect::<Vec<char>>())
        .collect();

    if mots.is_empty() {
        return;
    }

    let r_texte = (rayon - ep_ext - 7.5).max(rayon * 0.78);
    let taille = (rayon * 0.082).clamp(6.2, 7.6);
    // Pas angulaire serré entre lettres d'un même mot (paquets bien groupés)
    let pas_lettre = (taille * 0.56) / r_texte;
    let demi_bande = ((demi_ep_bande + 4.5) / r_texte).clamp(0.05, 0.55).asin();
    let marge_depart = pas_lettre * 2.4;
    let arc_libre = (2.0 * PI - 2.0 * demi_bande - marge_depart * 2.0).max(0.8);

    // Espacement naturel mais rythmé entre les mots (varie subtilement selon le mot,
    // sans jamais forcer le titre à s'étaler sur les 360°)
    let ecart_base = pas_lettre * 3.6;
    let mut retenus: Vec<(Vec<char>, f32)> = Vec::with_capacity(mots.len());
    let mut somme_arc = 0.0_f32;
    for (idx, mot) in mots.into_iter().enumerate() {
        let arc_mot = mot.len() as f32 * pas_lettre;
        // Légère respiration organique entre les paquets de mots (3.2× à 5.2× un pas de lettre)
        let h_mot = mot.iter().fold(idx as u32 * 31 + 7, |acc, &c| {
            acc.wrapping_mul(33).wrapping_add(c as u32)
        });
        let facteur = 0.88 + ((h_mot % 7) as f32 / 6.0) * 0.58;
        let ecart_apres = ecart_base * facteur;
        let ajout = arc_mot + if retenus.is_empty() { 0.0 } else { ecart_apres };

        if somme_arc + ajout <= arc_libre {
            somme_arc += ajout;
            retenus.push((mot, ecart_apres));
        } else if retenus.is_empty() {
            let max_c = ((arc_libre * 0.75) / pas_lettre).floor() as usize;
            let coupe: Vec<char> = mot.into_iter().take(max_c.max(3)).collect();
            retenus.push((coupe, ecart_base));
            break;
        } else {
            break;
        }
    }

    if retenus.is_empty() {
        return;
    }

    let couleur_texte = if surface_sombre {
        Couleur([228, 232, 240, 165])
    } else {
        Couleur([24, 26, 32, 185])
    };
    let style = StyleTexte::new(&theme.police_mono, taille, 500.0);

    let mut cur_angle = angle_bande + demi_bande + marge_depart;
    let mut buf = [0u8; 4];

    for (i, (mot, ecart_apres)) in retenus.iter().enumerate() {
        for &ch in mot {
            let a_char = cur_angle + pas_lettre * 0.5;
            let px = centre[0] + r_texte * a_char.cos();
            let py = centre[1] + r_texte * a_char.sin();

            let mat = ecran_mat
                * Mat4::from_translation(Vec3::new(px, py, 0.0))
                * Mat4::from_rotation_z(a_char + PI * 0.5);
            let rep_ch = img.repere(mat);

            let s = ch.encode_utf8(&mut buf);
            let para = toile.paragraphe(s, &style);
            toile.poser(
                img,
                &para,
                rep_ch,
                Vec2::new(-para.largeur * 0.5, -para.hauteur * 0.5),
                couleur_texte,
                densite,
                1.0,
            );
            cur_angle += pas_lettre;
        }
        if i + 1 < retenus.len() {
            cur_angle += *ecart_apres;
        }
    }
}
