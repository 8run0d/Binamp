//! Commandes de lecture Winamp militaires (plein, angles droits, icônes vectorielles)
//! et variante légère / compacte (« mode barre »).

use crate::carte_perforee::{peindre_carte_perforee, EtatCartePerforee, StyleCartePerforee};
use crate::cassette::{peindre_cassette, StyleCassette};
use crate::deco::{PaletteDecoPerso, StyleLecteurVertical, TypeDecoration};
use crate::dessin::{
    bouton_texte, cadre, cadre_arrondi, cadre_theme, ligne, lueur_rect, ombre_portee_theme,
    onglet_minimal, rect, rect_arrondi, rect_theme, texte, texte_centre, texte_droite, tronquer,
    Zone,
};
use crate::disque::{
    peindre_disque_complet, EtatDisque, GeometrieDisque, OptionsDisque,
};
use crate::hifi_pbr::{
    largeur_texte_dot_matrix, peindre_sprite_teinte, peindre_texte_dot_matrix, JeuSpritesHifi,
};
use crate::kinetik::{
    encre_contour_kinetik, encre_sur_aplat, facteur_animation_budget, peindre_carte_kinetik,
    peindre_collage_deco_kinetik, peindre_conduit_a_billes, peindre_cube_iso, peindre_fond_kinetik,
    peindre_levier_anime, peindre_logo_commande_kinetik, peindre_navette_okazz,
    peindre_onde_concentrique_kinetik, peindre_onde_kinetik, peindre_roue_okazz,
    peindre_slider_circulaire_kinetik, peindre_vumetre_okazz, AnneauCirculaire,
    LogoCommandeKinetik,
};
use crate::lecteur_vertical::peindre_lecteur_vertical;
use crate::metal::{peindre_corps_bouton_hifi, peindre_ecran_verre_hifi};
use crate::papier::{
    peindre_papier_millimetre, peindre_postit_photo, peindre_relief_papier, JeuTexturesPapier,
    NiveauPapier,
};
use crate::theme::{
    melanger, BudgetGraphique, CommandeTransport, DispositionTransport, DispositionTransportPerso,
    ModeTheme, ModuleSkin, StyleTheme, ThemeBinamp,
};
use crate::visu::{
    courbe_dynamique_onde, peindre_barre_navigation, peindre_mini_spectre,
    peindre_vumetres_verticaux, ModeFormeOnde,
};
use binamp_audio::{EtatLecture, FormeOndePiste, InfosFlux, TrameAnalyse};
use binamp_biblio::{formater_duree, ModeRepetition};
use glam::Mat4;
use toile::{Couleur, Image, Lecture, Toile, Vignette};

/// Données affichées par le panneau de lecture.
pub struct DonneesTransport<'a> {
    pub titre: &'a str,
    pub artiste: &'a str,
    pub album: &'a str,
    pub infos: &'a InfosFlux,
    pub etat: EtatLecture,
    pub position_sec: f64,
    pub duree_sec: f64,
    pub volume: f32,
    pub balance: f32,
    pub muet: bool,
    pub aleatoire: bool,
    pub repetition: ModeRepetition,
    pub backend: &'a str,
    pub options_disque: OptionsDisque,
    pub decoration: TypeDecoration,
    pub style_cassette: StyleCassette,
    pub style_lecteur_vertical: StyleLecteurVertical,
    pub style_carte: StyleCartePerforee,
    pub palette_deco: Option<&'a PaletteDecoPerso>,
    pub mode_forme_onde: ModeFormeOnde,
    pub minutage_restant: bool,
    pub minutage_millisecondes: bool,
    pub vitesse_lecture: f32,
    /// Miniature couleur 16×16 pixels de la pochette de la piste (affichée sur l'écran OLED Hi-Fi).
    pub pochette_oled: Option<&'a [[u8; 3]; 256]>,
    /// Horloge d'animation en secondes (pour les animations cinétiques Okazz / Kinétik / Carte perforée).
    pub temps_anim: f32,
    /// Jeu de textures papier & Post-it photo réalistes (fourni lorsque le thème Papier est actif).
    pub textures_papier: Option<JeuTexturesPapier>,
}

/// Échantillonne une pochette RGBA carrée en une matrice couleur 16×16 nette (style écran OLED couleur).
pub fn echantillonner_pochette_oled_16x16(
    rgba: &[u8],
    largeur: u32,
    hauteur: u32,
) -> [[u8; 3]; 256] {
    let mut out = [[18u8, 22u8, 28u8]; 256];
    if largeur == 0 || hauteur == 0 || rgba.len() < (largeur as usize * hauteur as usize * 4) {
        return out;
    }
    let lw = largeur as usize;
    let lh = hauteur as usize;
    for gy in 0..16usize {
        let y0 = (gy * lh) / 16;
        let y1 = (((gy + 1) * lh) / 16).max(y0 + 1).min(lh);
        for gx in 0..16usize {
            let x0 = (gx * lw) / 16;
            let x1 = (((gx + 1) * lw) / 16).max(x0 + 1).min(lw);
            let mut sr = 0u64;
            let mut sg = 0u64;
            let mut sb = 0u64;
            let mut n = 0u64;
            for y in y0..y1 {
                let row = y * lw;
                for x in x0..x1 {
                    let i = (row + x) * 4;
                    sr += rgba[i] as u64;
                    sg += rgba[i + 1] as u64;
                    sb += rgba[i + 2] as u64;
                    n += 1;
                }
            }
            if n > 0 {
                // Légère quantification & éclat OLED pour renforcer l'aspect écran couleur matriciel
                let r = (((sr / n) as u8 / 12) * 12).saturating_add(8);
                let g = (((sg / n) as u8 / 12) * 12).saturating_add(8);
                let b = (((sb / n) as u8 / 12) * 12).saturating_add(8);
                out[gy * 16 + gx] = [r, g, b];
            }
        }
    }
    out
}

/// Zones cliquables du panneau de lecture.
#[derive(Clone, Debug, Default)]
pub struct GeometrieTransport {
    /// Disque rotatif principal (CD/vinyle en Classique, bobine gauche de la cassette en Papier).
    pub disque: GeometrieDisque,
    /// Bobine droite de la cassette audio en thème Papier.
    pub disque_secondaire: Option<GeometrieDisque>,
    /// Boîte englobante du corps (transport) pour le clic droit décoration sur zones libres.
    pub zone_corps: Zone,
    /// Boîte englobante de la cassette (thème Papier, pour le clic droit).
    pub zone_cassette: Zone,
    /// Boîte englobante de l'écran OLED (thème Hi-Fi, pour ouvrir le choix VU-mètre au clic droit).
    pub zone_ecran_oled: Zone,
    /// Boîte de la miniature pochette couleur dans l'écran OLED (clic droit décoration).
    pub zone_miniature_oled: Zone,
    pub zone_titre: Zone,
    pub zone_minutage: Zone,
    pub badge_vitesse: Zone,
    pub precedent: Zone,
    pub lecture: Zone,
    pub stop: Zone,
    pub suivant: Zone,
    pub aleatoire: Zone,
    pub repetition: Zone,
    pub muet: Zone,
    pub barre_volume: Zone,
    /// Contrôle de volume vertical secondaire synchronisé (ex. fader droit du thème Golden Hi-Fi).
    pub barre_volume_secondaire: Zone,
    pub barre_balance: Zone,
    /// Vrai lorsque le contrôle de volume est un potentiomètre rotatif (glisser vertical).
    pub volume_rotatif: bool,
    /// Vrai lorsque le contrôle de volume est une colonne verticale cliquable/glissable (thème Kinétik).
    pub volume_vertical: bool,
    /// Vrai lorsque le contrôle de balance est un potentiomètre rotatif (glisser vertical).
    pub balance_rotatif: bool,
    /// Contrôle circulaire concentrique de volume (thème Kinétik).
    pub anneau_volume: Option<AnneauCirculaire>,
    /// Contrôle circulaire concentrique de balance/pan (thème Kinétik).
    pub anneau_balance: Option<AnneauCirculaire>,
    /// Forme d'onde concentrique 360° interactive (thème Kinétik).
    pub anneau_onde: Option<AnneauCirculaire>,
    pub forme_onde: Zone,
    pub bouton_tags: Zone,
    pub bouton_ouvrir: Zone,
}

impl GeometrieTransport {
    /// Retourne `(index_bobine, geometrie)` si `(x, y)` touche le CD ou l'une des deux bobines.
    pub fn disque_sous(&self, x: f32, y: f32) -> Option<(u8, GeometrieDisque)> {
        if self.disque.contient(x, y) {
            return Some((0, self.disque));
        }
        if let Some(d2) = self.disque_secondaire {
            if d2.contient(x, y) {
                return Some((1, d2));
            }
        }
        None
    }

    pub fn contient_disque(&self, x: f32, y: f32) -> bool {
        self.disque_sous(x, y).is_some()
    }

    pub fn centre_bobine(&self, bobine: u8) -> [f32; 2] {
        if bobine == 1 {
            self.disque_secondaire
                .map(|d| d.centre)
                .unwrap_or(self.disque.centre)
        } else {
            self.disque.centre
        }
    }
}

/// Peint le panneau de lecture principal (disque interactif, informations piste, chronomètre,
/// forme d'onde, vumètres, commandes de transport, volume et balance).
#[allow(clippy::too_many_arguments)]
pub fn peindre_transport(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    disque: &EtatDisque,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    survol: Option<[f32; 2]>,
    densite: f32,
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometrieTransport {
    // Repli automatique sur Binamp Classique si le thème actif ne couvre pas le Transport
    let theme_eff = theme.pour_module(ModuleSkin::Transport);
    let theme = &theme_eff;
    let disp = theme.disposition_transport();
    if disp.mode == DispositionTransport::MarantzCd70 {
        if let Some(sprites) = sprites_hifi {
            return peindre_transport_marantz(
                toile, img, rep, theme, z, d, disque, forme, trame, &disp, sprites, survol, densite,
            );
        }
    }
    if disp.mode == DispositionTransport::GoldenHifi || theme.style == StyleTheme::GoldenHifi {
        if let Some(sprites_g) = sprites_hifi.and_then(|s| s.golden.as_ref()) {
            return crate::golden_hifi::peindre_transport_golden_hifi(
                toile, img, rep, ecran_mat, theme, z, d, disque, forme, trame, sprites_g, survol,
                densite,
            );
        }
    }
    if disp.mode == DispositionTransport::KinetikPicasso || theme.style == StyleTheme::Kinetik {
        return peindre_transport_kinetik(
            toile, img, rep, ecran_mat, theme, z, d, disque, forme, trame, survol, densite,
        );
    }
    if disp.mode == DispositionTransport::NothingPortrait || theme.style == StyleTheme::Nothing {
        return crate::nothing::peindre_transport_nothing(
            toile, img, rep, ecran_mat, theme, z, d, disque, forme, trame, survol, densite,
        );
    }

    let mut geo = GeometrieTransport {
        zone_corps: z,
        ..Default::default()
    };
    let tout = z.retrait(10.0);
    if tout.l < 200.0 || tout.h < 110.0 {
        return geo;
    }

    // Emplacement libre de la décoration de platine à gauche (indépendante du thème) :
    // - Disque CD / vinyle rotatif
    // - Cassette audio à 2 bobines proportionnelles
    // - Lecteur CD vertical métallique (sans boutons)
    // - Image fixe : pochette carrée fixe intégrée au thème (sans rotation)
    // - Aucune / FullTheme : le corps comble immédiatement 100 % de la largeur sans laisser de vide
    let inner = if tout.l >= 340.0 && d.decoration.occupe_emplacement_corps() {
        match d.decoration {
            TypeDecoration::Aucune | TypeDecoration::FullTheme => tout,
            TypeDecoration::ImageFixe => {
                let cote = if tout.l >= 560.0 {
                    (tout.h - 4.0).clamp(112.0, 168.0)
                } else {
                    (tout.h - 4.0).clamp(80.0, 114.0)
                };
                let z_img = Zone::new(tout.x + 2.0, tout.y + (tout.h - cote) * 0.5, cote, cote);
                peindre_image_fixe_corps(
                    toile,
                    img,
                    rep,
                    theme,
                    z_img,
                    d.options_disque.texture_jaquette,
                    d.pochette_oled,
                    survol.is_some_and(|[px, py]| z_img.contient(px, py)),
                    densite,
                );
                geo.zone_cassette = z_img;
                Zone::new(
                    z_img.droite() + 18.0,
                    tout.y,
                    (tout.l - cote - 20.0).max(200.0),
                    tout.h,
                )
            }
            TypeDecoration::Cassette => {
                let w_cass = if tout.l >= 560.0 {
                    (tout.h * 1.38).clamp(176.0, 224.0)
                } else {
                    (tout.h * 1.15).clamp(124.0, 154.0)
                };
                let h_cass = (tout.h - 8.0).clamp(78.0, 142.0);
                let z_cass = Zone::new(tout.x + 2.0, tout.y + (tout.h - h_cass) * 0.5, w_cass, h_cass);
                let prog_cass = if d.duree_sec > 0.01 {
                    (d.position_sec / d.duree_sec) as f32
                } else {
                    0.0
                };
                let badge = if !d.infos.codec.is_empty() {
                    d.infos.codec.as_str()
                } else {
                    "C-90"
                };
                let gc = peindre_cassette(
                    toile,
                    img,
                    rep,
                    theme,
                    z_cass,
                    disque,
                    d.style_cassette,
                    prog_cass,
                    d.titre,
                    d.artiste,
                    badge,
                    d.options_disque.texture_jaquette,
                    d.palette_deco,
                    survol,
                    densite,
                );
                geo.zone_cassette = gc.boite;
                geo.disque = gc.bobine_gauche;
                geo.disque_secondaire = Some(gc.bobine_droite);
                Zone::new(
                    z_cass.droite() + 18.0,
                    tout.y,
                    (tout.l - w_cass - 20.0).max(200.0),
                    tout.h,
                )
            }
            TypeDecoration::CartePerforee => {
                let h_cp = (tout.h - 2.0).clamp(112.0, 174.0);
                let w_cp = (h_cp * 0.96).clamp(108.0, 176.0);
                let z_cp = Zone::new(tout.x + 2.0, tout.y + (tout.h - h_cp) * 0.5, w_cp, h_cp);
                if theme.style == StyleTheme::Papier {
                    let z_socle = z_cp.retrait(-2.0);
                    cadre(img, rep, z_socle, theme.surface_ecran, theme.bord, 1.0);
                    if let Some(jeu_p) = d.textures_papier {
                        peindre_relief_papier(
                            img,
                            rep,
                            z_socle,
                            0.0,
                            jeu_p,
                            NiveauPapier::Panneau,
                            0.92,
                            densite,
                        );
                    }
                }
                let prog = if d.duree_sec > 0.01 {
                    (d.position_sec / d.duree_sec) as f32
                } else {
                    0.0
                };
                let etat_cp = EtatCartePerforee {
                    phase: d.temps_anim * 0.72 + disque.angle_rad * 0.14,
                    progression: prog,
                    en_lecture: d.etat == EtatLecture::EnLecture,
                    energie: trame.rms_g.max(trame.rms_d),
                    bandes: &trame.bandes,
                    titre: d.titre,
                    format_audio: &d.infos.codec,
                };
                let gcp = peindre_carte_perforee(
                    img,
                    rep,
                    z_cp,
                    &etat_cp,
                    d.style_carte,
                    theme,
                    d.palette_deco,
                    densite,
                );
                geo.zone_cassette = gcp.cadre;
                Zone::new(
                    z_cp.droite() + 18.0,
                    tout.y,
                    (tout.l - w_cp - 20.0).max(200.0),
                    tout.h,
                )
            }
            TypeDecoration::LecteurVertical => {
                let h_lec = (tout.h - 4.0).clamp(102.0, 166.0);
                let w_lec = (h_lec * 0.94).clamp(96.0, 156.0);
                let z_lec = Zone::new(tout.x + 4.0, tout.y + (tout.h - h_lec) * 0.5, w_lec, h_lec);
                let gl = peindre_lecteur_vertical(
                    toile,
                    img,
                    rep,
                    ecran_mat,
                    theme,
                    z_lec,
                    disque,
                    d.style_lecteur_vertical,
                    &d.options_disque,
                    d.palette_deco,
                    d.etat == EtatLecture::EnLecture,
                    survol,
                    densite,
                );
                geo.zone_cassette = gl.boite;
                geo.disque = gl.disque;
                Zone::new(
                    z_lec.droite() + 18.0,
                    tout.y,
                    (tout.l - w_lec - 22.0).max(200.0),
                    tout.h,
                )
            }
            TypeDecoration::Disque => {
                let cote = if tout.l >= 560.0 {
                    tout.h.clamp(124.0, 178.0)
                } else {
                    tout.h.clamp(84.0, 118.0)
                };
                let z_disque = Zone::new(tout.x + 2.0, tout.y + (tout.h - cote) * 0.5, cote, cote);

                let texte_bande = if d.infos.frequence_hz > 0 {
                    format!("{} {:.0}k", d.infos.codec, d.infos.frequence_hz as f32 / 1000.0)
                } else if !d.titre.is_empty() {
                    d.titre.to_string()
                } else {
                    "BINAMP".into()
                };
                let surv_disque = survol.is_some_and(|[px, py]| {
                    let c = z_disque.centre();
                    let r = z_disque.l.min(z_disque.h) * 0.5;
                    (px - c[0]).powi(2) + (py - c[1]).powi(2) <= r * r
                });
                let niveau = 0.5 * (trame.rms_g + trame.rms_d);
                let theme_disque = if let Some(acc) = d.palette_deco.and_then(|p| p.accent_couleur()) {
                    let mut td = theme.clone();
                    td.accent = acc;
                    td.accent_vif = acc;
                    Some(td)
                } else {
                    None
                };
                geo.disque = peindre_disque_complet(
                    toile,
                    img,
                    rep,
                    ecran_mat,
                    theme_disque.as_ref().unwrap_or(theme),
                    z_disque,
                    disque,
                    &texte_bande,
                    d.titre,
                    &d.options_disque,
                    niveau,
                    surv_disque,
                    densite,
                );
                // Indication discrète au survol avant saisie
                if surv_disque && !disque.saisi {
                    texte(
                        toile,
                        img,
                        rep,
                        "TOURNER · RETENIR",
                        &theme.police_mono,
                        8.0,
                        600.0,
                        z_disque.x + (z_disque.l - 84.0) * 0.5,
                        z_disque.bas() - 2.0,
                        theme.texte_discret,
                        densite,
                    );
                }
                Zone::new(
                    z_disque.droite() + 18.0,
                    tout.y,
                    (tout.l - cote - 20.0).max(200.0),
                    tout.h,
                )
            }
        }
    } else {
        tout
    };

    // En thème Hi-Fi : encastrer l'afficheur piste/minutage dans un écran verre OLED noir profond
    let est_hifi = theme.style == StyleTheme::Hifi;
    let theme_oled_stock;
    let theme_tete: &ThemeBinamp = if est_hifi {
        let z_oled = Zone::new(inner.x - 4.0, inner.y - 3.0, inner.l + 8.0, 58.0);
        peindre_ecran_verre_hifi(img, rep, theme, z_oled, 4.0);
        if theme.mode == ModeTheme::Clair {
            theme_oled_stock = theme.avec_mode(ModeTheme::Sombre);
            &theme_oled_stock
        } else {
            theme
        }
    } else {
        theme
    };

    // 1. Bande d'identité piste + chronomètre prioritaire (cliquable) + petit vumètre vertical à droite
    // (le vumètre disparaît automatiquement dès que la fenêtre devient serrée)
    let z_tete = Zone::new(inner.x, inner.y, inner.l, 52.0);
    let w_chrono = if d.minutage_millisecondes { 142.0 } else { 114.0 };
    let seuil_vu = if d.minutage_millisecondes { 452.0 } else { 420.0 };
    let afficher_vu = z_tete.l >= seuil_vu;
    let w_vu = if afficher_vu { 20.0 } else { 0.0 };
    let ecart_vu = if afficher_vu { 10.0 } else { 0.0 };

    let z_chrono = Zone::new(
        z_tete.droite() - w_vu - ecart_vu - w_chrono,
        z_tete.y,
        w_chrono,
        z_tete.h,
    );
    geo.zone_minutage = z_chrono;
    let z_meta = Zone::new(z_tete.x, z_tete.y, (z_chrono.x - z_tete.x - 10.0).max(80.0), z_tete.h);

    if afficher_vu {
        let z_vu = Zone::new(z_tete.droite() - w_vu, z_tete.y + 2.0, w_vu, z_tete.h - 4.0);
        peindre_vumetres_verticaux(img, rep, theme_tete, z_vu, trame);
    }

    let surv_chrono = survol.is_some_and(|[px, py]| z_chrono.contient(px, py));
    let sur_postit_chrono = theme.style == StyleTheme::Papier && d.textures_papier.is_some();
    if let (true, Some(jeu_p)) = (theme.style == StyleTheme::Papier, d.textures_papier) {
        // Encart chronomètre posé sur un véritable Post-it photographique réaliste
        let z_postit = Zone::new(z_chrono.x - 8.0, z_chrono.y - 3.0, z_chrono.l + 10.0, z_chrono.h + 7.0);
        peindre_postit_photo(img, rep, z_postit, jeu_p, theme.mode == ModeTheme::Sombre, 1.0);
    }
    let etat_tag = match d.etat {
        EtatLecture::EnLecture => "● LECTURE",
        EtatLecture::EnPause => "❚❚ PAUSE",
        EtatLecture::Arrete => "■ ARRÊT",
    };
    let (c_etat_ch, c_princ_ch, c_sec_ch) = if sur_postit_chrono {
        let encre_postit = Couleur([34, 29, 22, 255]);
        let encre_acc = Couleur([178, 44, 26, 255]);
        let encre_discr = Couleur([96, 84, 66, 255]);
        (
            if d.etat == EtatLecture::EnLecture { encre_acc } else { encre_discr },
            if surv_chrono { encre_acc } else { encre_postit },
            encre_discr,
        )
    } else {
        (
            if d.etat == EtatLecture::EnLecture {
                theme_tete.accent
            } else {
                theme_tete.texte_discret
            },
            if surv_chrono { theme_tete.accent } else { theme_tete.texte },
            theme_tete.texte_discret,
        )
    };
    let marge_droite_ch = if sur_postit_chrono { 4.0 } else { 0.0 };
    texte_droite(
        toile,
        img,
        rep,
        etat_tag,
        &theme_tete.police_mono,
        9.0,
        700.0,
        Zone::new(z_chrono.x, z_chrono.y + 1.0, z_chrono.l, 12.0),
        marge_droite_ch,
        c_etat_ch,
        densite,
    );
    let (temps_principal, temps_secondaire) = if d.minutage_restant && d.duree_sec > 0.01 {
        let restant = (d.duree_sec - d.position_sec).max(0.0);
        let princ = format!(
            "-{}",
            formater_temps_transport(restant, d.minutage_millisecondes)
        );
        let sec = format!("ÉCOULÉ {}", formater_duree(d.position_sec));
        (princ, sec)
    } else {
        let princ = formater_temps_transport(d.position_sec, d.minutage_millisecondes);
        let sec = format!("TOTAL {}", formater_duree(d.duree_sec));
        (princ, sec)
    };
    let taille_chrono = if d.minutage_millisecondes {
        if d.minutage_restant { 17.5 } else { 19.0 }
    } else if d.minutage_restant {
        22.0
    } else {
        24.0
    };
    texte_droite(
        toile,
        img,
        rep,
        &temps_principal,
        &theme_tete.police_mono,
        taille_chrono,
        700.0,
        Zone::new(z_chrono.x, z_chrono.y + 13.0, z_chrono.l, 26.0),
        marge_droite_ch,
        c_princ_ch,
        densite,
    );
    texte_droite(
        toile,
        img,
        rep,
        &temps_secondaire,
        &theme_tete.police_mono,
        9.5,
        500.0,
        Zone::new(z_chrono.x, z_chrono.y + 40.0, z_chrono.l, 12.0),
        marge_droite_ch,
        c_sec_ch,
        densite,
    );

    // Titre (cliquable pour ouvrir la fiche Infos & Tags), artiste, album et badge technique
    let max_c = ((z_meta.l / 9.2) as usize).max(16);
    let titre_aff = if d.titre.is_empty() {
        "Aucune piste chargée — glisser ou ouvrir un fichier"
    } else {
        d.titre
    };
    let titre_tronque = tronquer(titre_aff, max_c);
    let z_titre_pre = Zone::new(z_meta.x, z_meta.y, z_meta.l, 22.0);
    let surv_titre = !d.titre.is_empty() && survol.is_some_and(|[px, py]| z_titre_pre.contient(px, py));
    let w_titre = texte(
        toile,
        img,
        rep,
        &titre_tronque,
        &theme_tete.police_sans,
        17.5,
        700.0,
        z_meta.x,
        z_meta.y + 1.0,
        if surv_titre {
            if theme_tete.mode == ModeTheme::Clair {
                theme_tete.accent
            } else {
                theme_tete.accent_vif
            }
        } else {
            theme_tete.texte
        },
        densite,
    );
    if !d.titre.is_empty() {
        geo.zone_titre = Zone::new(z_meta.x, z_meta.y, w_titre.clamp(40.0, z_meta.l), 22.0);
        if surv_titre {
            ligne(
                img,
                rep,
                geo.zone_titre.x,
                geo.zone_titre.bas() - 1.0,
                geo.zone_titre.droite(),
                geo.zone_titre.bas() - 1.0,
                theme_tete.accent,
                1.0,
            );
        }
    }

    let sous_titre = match (d.artiste.is_empty(), d.album.is_empty()) {
        (false, false) => format!("{}  ·  {}", d.artiste, d.album),
        (false, true) => d.artiste.to_string(),
        (true, false) => d.album.to_string(),
        (true, true) => "PRÊT · FLAC · MP3 · OGG · OPUS · WAV · AAC".into(),
    };
    texte(
        toile,
        img,
        rep,
        &tronquer(&sous_titre, (max_c as f32 * 1.25) as usize),
        &theme_tete.police_sans,
        12.0,
        500.0,
        z_meta.x,
        z_meta.y + 23.0,
        theme_tete.texte_secondaire,
        densite,
    );

    let fiche_tech_brut = if d.infos.frequence_hz > 0 {
        let khz = d.infos.frequence_hz as f32 / 1000.0;
        let bits = d
            .infos
            .bits_par_echantillon
            .map(|b| format!(" · {b} BIT"))
            .unwrap_or_default();
        let kbps = d
            .infos
            .debit_kbps
            .map(|k| format!(" · {k} KBPS"))
            .unwrap_or_default();
        let ch = if d.infos.canaux == 1 { "MONO" } else { "STÉRÉO" };
        format!("{} · {:.1} kHz{}{} · {}", d.infos.codec, khz, bits, kbps, ch)
    } else if !d.backend.is_empty() {
        format!("SORTIE : {}", d.backend.to_ascii_uppercase())
    } else {
        "MOTEUR AUDIO PRÊT".into()
    };
    let fiche_tech = if theme.style == StyleTheme::Papier || theme.style == StyleTheme::Hifi {
        fiche_tech_brut
    } else {
        format!("[ {fiche_tech_brut} ]")
    };
    let max_tech = ((z_meta.l / 5.9) as usize).max(12);
    texte(
        toile,
        img,
        rep,
        &tronquer(&fiche_tech, max_tech),
        &theme_tete.police_mono,
        9.5,
        600.0,
        z_meta.x,
        z_meta.y + 40.0,
        theme_tete.accent,
        densite,
    );

    // 2. Barre de forme d'onde complète cliquable (plus généreuse sans vumètre horizontal dessous)
    let y_onde = z_tete.bas() + 12.0;
    let h_onde = 56.0;
    geo.forme_onde = Zone::new(inner.x, y_onde, inner.l, h_onde);
    if est_hifi {
        peindre_ecran_verre_hifi(img, rep, theme, geo.forme_onde.retrait(-1.0), 4.0);
    }
    let prog = if d.duree_sec > 0.01 {
        (d.position_sec / d.duree_sec) as f32
    } else {
        0.0
    };
    let survol_part = survol.and_then(|[px, py]| {
        if geo.forme_onde.contient(px, py) {
            Some(((px - geo.forme_onde.x) / geo.forme_onde.l).clamp(0.0, 1.0))
        } else {
            None
        }
    });
    peindre_barre_navigation(
        toile,
        img,
        rep,
        theme_tete,
        geo.forme_onde,
        d.mode_forme_onde,
        forme,
        trame,
        prog,
        survol_part,
        densite,
    );
    if theme.style == StyleTheme::Papier {
        peindre_papier_millimetre(img, rep, geo.forme_onde, theme);
        if let Some(jeu_p) = d.textures_papier {
            peindre_relief_papier(
                img,
                rep,
                geo.forme_onde,
                0.0,
                jeu_p,
                NiveauPapier::Ecran,
                0.92,
                densite,
            );
        }
        cadre(img, rep, geo.forme_onde, Couleur::TRANSPARENT, theme.bord_fort.alpha(0.65), 1.0);
    }

    // Temps survolé sur la forme d'onde
    if let Some(sp) = survol_part {
        if d.duree_sec > 0.1 {
            let t_survol = formater_duree(sp as f64 * d.duree_sec);
            let bx = (geo.forme_onde.x + sp * geo.forme_onde.l - 22.0)
                .clamp(geo.forme_onde.x + 2.0, geo.forme_onde.droite() - 46.0);
            let bz = Zone::new(bx, geo.forme_onde.y + 2.0, 44.0, 15.0);
            rect(img, rep, bz, theme.accent);
            texte(
                toile,
                img,
                rep,
                &t_survol,
                &theme.police_mono,
                9.5,
                700.0,
                bz.x + 6.0,
                bz.y + 2.0,
                theme.bouton_texte_survol,
                densite,
            );
        }
    }

    // 3. Ligne des commandes Winamp + volume + balance + tags/ouvrir
    let y_cmd = geo.forme_onde.bas() + 12.0;
    let bh = 28.0;
    let mut cx = inner.x;

    geo.precedent = Zone::new(cx, y_cmd, 30.0, bh);
    cx += 33.0;
    if est_hifi {
        geo.lecture = Zone::new(cx, y_cmd - 3.0, 50.0, bh + 6.0);
        cx += 53.0;
    } else {
        geo.lecture = Zone::new(cx, y_cmd, 42.0, bh);
        cx += 45.0;
    }
    geo.stop = Zone::new(cx, y_cmd, 30.0, bh);
    cx += 33.0;
    geo.suivant = Zone::new(cx, y_cmd, 30.0, bh);
    cx += 38.0;

    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));

    peindre_bouton_symbole(img, rep, theme, geo.precedent, Symbole::Precedent, false, sur(geo.precedent));
    peindre_bouton_symbole(
        img,
        rep,
        theme,
        geo.lecture,
        if d.etat == EtatLecture::EnLecture {
            Symbole::Pause
        } else {
            Symbole::Lecture
        },
        d.etat == EtatLecture::EnLecture,
        sur(geo.lecture),
    );
    // Micro-indicateur de vitesse (ou discret triangle clic-long) en coin bas-droit du bouton Play
    if (d.vitesse_lecture - 1.0).abs() >= 0.015 {
        let lbl_v = format!("{:.2}×", d.vitesse_lecture);
        let z_bv = Zone::new(geo.lecture.x, geo.lecture.y - 15.0, geo.lecture.l + 4.0, 14.0);
        geo.badge_vitesse = z_bv;
        let s_bv = sur(z_bv);
        cadre_theme(
            img,
            rep,
            theme,
            z_bv,
            if s_bv { theme.accent } else { theme.surface_haute },
            theme.accent,
            1.0,
            4.0,
        );
        texte_centre(
            toile,
            img,
            rep,
            &lbl_v,
            &theme.police_mono,
            7.8,
            700.0,
            z_bv,
            if s_bv { theme.bouton_texte_survol } else { theme.accent },
            densite,
        );
    } else {
        // Fin coin discret suggérant le clic long sur Play pour déployer le curseur de vitesse
        let c_tri = if d.etat == EtatLecture::EnLecture || sur(geo.lecture) {
            theme.bouton_texte_survol.alpha(0.55)
        } else {
            theme.texte_discret.alpha(0.65)
        };
        let tx = geo.lecture.droite() - 4.0;
        let ty = geo.lecture.bas() - 4.0;
        img.polygone(
            rep,
            &[[tx, ty - 3.5, 0.0], [tx, ty, 0.0], [tx - 3.5, ty, 0.0]],
            c_tri,
        );
    }
    peindre_bouton_symbole(img, rep, theme, geo.stop, Symbole::Stop, false, sur(geo.stop));
    peindre_bouton_symbole(img, rep, theme, geo.suivant, Symbole::Suivant, false, sur(geo.suivant));

    // À droite : TAGS + OUVRIR (le bouton LÉGER vit uniquement dans la barre supérieure)
    geo.bouton_ouvrir = Zone::new(inner.droite() - 54.0, y_cmd, 54.0, bh);
    geo.bouton_tags = Zone::new(geo.bouton_ouvrir.x - 48.0, y_cmd, 44.0, bh);
    let limite_gauche_droite = if geo.bouton_tags.x >= cx + 8.0 {
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_tags,
            "INFOS",
            false,
            sur(geo.bouton_tags),
            true,
            9.0,
            densite,
        );
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_ouvrir,
            "OUVRIR",
            false,
            sur(geo.bouton_ouvrir),
            true,
            9.0,
            densite,
        );
        geo.bouton_tags.x - 8.0
    } else {
        geo.bouton_tags = Zone::default();
        if geo.bouton_ouvrir.x >= cx + 8.0 {
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                geo.bouton_ouvrir,
                "OUVRIR",
                false,
                sur(geo.bouton_ouvrir),
                true,
                9.0,
                densite,
            );
            geo.bouton_ouvrir.x - 8.0
        } else {
            geo.bouton_ouvrir = Zone::default();
            inner.droite()
        }
    };

    // Priorité au volume sur fenêtre étroite : ALÉAT./REP ne s'affichent que si le volume garde sa place
    let espace_cmd = limite_gauche_droite - cx;
    if espace_cmd >= 230.0 {
        geo.aleatoire = Zone::new(cx, y_cmd, 52.0, bh);
        cx += 55.0;
        geo.repetition = Zone::new(cx, y_cmd, 74.0, bh);
        cx += 80.0;

        onglet_minimal(
            toile,
            img,
            rep,
            theme,
            geo.aleatoire,
            "ALÉAT.",
            d.aleatoire,
            sur(geo.aleatoire),
            densite,
        );
        onglet_minimal(
            toile,
            img,
            rep,
            theme,
            geo.repetition,
            d.repetition.etiquette(),
            d.repetition != ModeRepetition::Aucune,
            sur(geo.repetition),
            densite,
        );
    }

    // Volume + Muet + Balance dans l'espace restant
    let dispo_droite = limite_gauche_droite;
    if dispo_droite - cx >= 84.0 {
        geo.muet = Zone::new(cx, y_cmd, 36.0, bh);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.muet,
            if d.muet { "MUET" } else { "VOL" },
            d.muet,
            sur(geo.muet),
            true,
            9.0,
            densite,
        );
        let x_vol = geo.muet.droite() + 5.0;
        let reste = dispo_droite - x_vol;
        let w_bal = if reste >= 150.0 { 64.0 } else { 0.0 };
        let w_vol = (reste - if w_bal > 0.0 { w_bal + 6.0 } else { 0.0 }).max(48.0);

        geo.barre_volume = Zone::new(x_vol, y_cmd, w_vol, bh);
        peindre_jauge_volume(toile, img, rep, theme, geo.barre_volume, d.volume, d.muet, sur(geo.barre_volume), densite);
        if let (true, Some(jeu_p)) = (theme.style == StyleTheme::Papier, d.textures_papier) {
            peindre_relief_papier(
                img,
                rep,
                geo.barre_volume,
                0.0,
                jeu_p,
                NiveauPapier::Ecran,
                0.90,
                densite,
            );
        }

        if w_bal > 0.0 {
            geo.barre_balance = Zone::new(geo.barre_volume.droite() + 6.0, y_cmd, w_bal, bh);
            peindre_jauge_balance(toile, img, rep, theme, geo.barre_balance, d.balance, sur(geo.barre_balance), densite);
            if let (true, Some(jeu_p)) = (theme.style == StyleTheme::Papier, d.textures_papier) {
                peindre_relief_papier(
                    img,
                    rep,
                    geo.barre_balance,
                    0.0,
                    jeu_p,
                    NiveauPapier::Ecran,
                    0.90,
                    densite,
                );
            }
        }
    }

    geo
}

/// Zones cliquables de la variante légère / compacte (barre Winamp "shade").
#[derive(Clone, Debug, Default)]
pub struct GeometrieLegere {
    pub disque: GeometrieDisque,
    pub zone_titre: Zone,
    pub badge_vitesse: Zone,
    pub precedent: Zone,
    pub lecture: Zone,
    pub stop: Zone,
    pub suivant: Zone,
    pub barre_prog: Zone,
    pub barre_volume: Zone,
    pub bouton_complet: Zone,
}

/// Peint la variante légère / compacte sur une seule barre horizontale haute densité.
#[allow(clippy::too_many_arguments)]
pub fn peindre_barre_legere(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    disque: &EtatDisque,
    trame: &TrameAnalyse,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieLegere {
    let mut geo = GeometrieLegere::default();
    if theme.style == StyleTheme::Nothing {
        return crate::nothing::peindre_barre_legere_nothing(
            toile, img, rep, ecran_mat, theme, z, d, disque, trame, survol, densite,
        );
    }
    if theme.style == StyleTheme::Kinetik {
        peindre_carte_kinetik(img, rep, theme, z, theme.surface, 12.0, 2.5);
        let pal = theme.couleurs_kinetik();
        let bh = (z.h - 14.0).clamp(22.0, 30.0);
        let by = z.y + (z.h - bh) * 0.5;
        let mut cx = z.x + 10.0;
        let cote_d = (z.h - 10.0).clamp(28.0, 42.0);
        let z_micro_d = Zone::new(cx, z.y + (z.h - cote_d) * 0.5, cote_d, cote_d);
        let surv_d = survol.is_some_and(|[px, py]| z_micro_d.contient(px, py));
        peindre_collage_deco_kinetik(
            img,
            rep,
            theme,
            z_micro_d,
            disque.angle_rad,
            d.options_disque.texture_pochette,
            trame,
            d.etat == EtatLecture::EnLecture,
            surv_d,
            d.temps_anim,
        );
        geo.disque = GeometrieDisque {
            centre: [z_micro_d.x + z_micro_d.l * 0.5, z_micro_d.y + z_micro_d.h * 0.5],
            rayon: z_micro_d.l.min(z_micro_d.h) * 0.48,
        };
        cx = z_micro_d.droite() + 8.0;
        let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
        geo.precedent = Zone::new(cx, by + 2.0, 26.0, bh - 4.0);
        cx += 30.0;
        let r_play = (bh * 0.50).clamp(12.0, 16.0);
        let p_cx = cx + r_play + 4.0;
        let p_cy = z.y + z.h * 0.5;
        geo.lecture = Zone::new(p_cx - r_play - 2.0, p_cy - r_play, (r_play + 2.0) * 2.0, r_play * 2.0);
        cx = geo.lecture.droite() + 8.0;
        geo.stop = Zone::new(cx, by + 2.0, 24.0, bh - 4.0);
        cx += 28.0;
        geo.suivant = Zone::new(cx, by + 2.0, 26.0, bh - 4.0);
        cx += 30.0;

        peindre_logo_commande_kinetik(toile, img, rep, theme, geo.precedent, LogoCommandeKinetik::Precedent, false, sur(geo.precedent), survol, d.temps_anim, trame, None, densite);
        peindre_logo_commande_kinetik(toile, img, rep, theme, geo.lecture, LogoCommandeKinetik::PlayPause, d.etat == EtatLecture::EnLecture, sur(geo.lecture), survol, d.temps_anim, trame, None, densite);
        peindre_logo_commande_kinetik(toile, img, rep, theme, geo.stop, LogoCommandeKinetik::Stop, false, sur(geo.stop), survol, d.temps_anim, trame, None, densite);
        peindre_logo_commande_kinetik(toile, img, rep, theme, geo.suivant, LogoCommandeKinetik::Suivant, false, sur(geo.suivant), survol, d.temps_anim, trame, None, densite);

        let w_droite = 148.0;
        let z_info = Zone::new(cx, z.y + 5.0, (z.droite() - w_droite - cx - 8.0).max(60.0), z.h - 10.0);
        geo.zone_titre = Zone::new(z_info.x, z_info.y, z_info.l, 16.0);
        let titre_aff = if d.titre.is_empty() { "Aucune piste" } else { d.titre };
        texte(
            toile,
            img,
            rep,
            &tronquer(titre_aff, ((z_info.l / 7.0) as usize).max(10)),
            &theme.police_sans,
            11.5,
            800.0,
            z_info.x,
            z_info.y + 1.0,
            theme.texte,
            densite,
        );
        geo.barre_prog = Zone::new(z_info.x, z_info.y + 18.0, z_info.l, (z_info.h - 20.0).max(12.0));
        let prog = if d.duree_sec > 0.01 { (d.position_sec / d.duree_sec) as f32 } else { 0.0 };
        peindre_onde_kinetik(
            img,
            rep,
            theme,
            geo.barre_prog,
            &[],
            trame,
            prog,
            d.etat == EtatLecture::EnLecture,
            sur(geo.barre_prog),
            d.temps_anim,
        );

        let x_d = z.droite() - w_droite;
        geo.barre_volume = Zone::new(x_d, by + 5.0, 68.0, bh - 10.0);
        let v_eff = if d.muet { 0.0 } else { d.volume.clamp(0.0, 1.0) };
        let cy_v = geo.barre_volume.y + geo.barre_volume.h * 0.5;
        ligne(img, rep, geo.barre_volume.x + 2.0, cy_v, geo.barre_volume.droite() - 2.0, cy_v, encre_contour_kinetik(theme).alpha(0.35), 4.0);
        if v_eff > 0.01 {
            ligne(img, rep, geo.barre_volume.x + 2.0, cy_v, geo.barre_volume.x + 2.0 + (geo.barre_volume.l - 4.0) * v_eff, cy_v, pal[2], 4.5);
        }
        let vx = geo.barre_volume.x + 2.0 + (geo.barre_volume.l - 4.0) * v_eff;
        img.disque(toile::Disque::plein([vx, cy_v], 5.6, encre_contour_kinetik(theme), rep), toile::Melange::Normal);
        img.disque(toile::Disque::plein([vx, cy_v], 4.0, pal[0], rep), toile::Melange::Normal);
        geo.bouton_complet = Zone::new(x_d + 76.0, by + 2.0, 64.0, bh - 4.0);
        bouton_texte(toile, img, rep, theme, geo.bouton_complet, "COMPLET", true, sur(geo.bouton_complet), true, 8.6, densite);
        return geo;
    }

    cadre(img, rep, z, theme.surface, theme.bord_fort, 1.0);
    rect(img, rep, Zone::new(z.x, z.y, 4.0, z.h), theme.accent);

    let bh = (z.h - 14.0).clamp(22.0, 30.0);
    let by = z.y + (z.h - bh) * 0.5;
    let mut cx = z.x + 10.0;

    // Micro-disque rotatif interactif (démonstration multi-échelle)
    let cote_d = (z.h - 8.0).clamp(28.0, 44.0);
    let z_micro_d = Zone::new(cx, z.y + (z.h - cote_d) * 0.5, cote_d, cote_d);
    let surv_d = survol.is_some_and(|[px, py]| z_micro_d.contient(px, py));
    geo.disque = peindre_disque_complet(
        toile,
        img,
        rep,
        ecran_mat,
        theme,
        z_micro_d,
        disque,
        "",
        "",
        &d.options_disque,
        0.5 * (trame.rms_g + trame.rms_d),
        surv_d,
        densite,
    );
    cx = z_micro_d.droite() + 8.0;

    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    geo.precedent = Zone::new(cx, by, 26.0, bh);
    cx += 29.0;
    geo.lecture = Zone::new(cx, by, 32.0, bh);
    cx += 35.0;
    geo.stop = Zone::new(cx, by, 26.0, bh);
    cx += 29.0;
    geo.suivant = Zone::new(cx, by, 26.0, bh);
    cx += 34.0;

    peindre_bouton_symbole(img, rep, theme, geo.precedent, Symbole::Precedent, false, sur(geo.precedent));
    peindre_bouton_symbole(
        img,
        rep,
        theme,
        geo.lecture,
        if d.etat == EtatLecture::EnLecture {
            Symbole::Pause
        } else {
            Symbole::Lecture
        },
        d.etat == EtatLecture::EnLecture,
        sur(geo.lecture),
    );
    // Micro-indicateur de vitesse (ou discret triangle clic-long) en coin bas-droit du bouton Play
    if (d.vitesse_lecture - 1.0).abs() >= 0.015 {
        let lbl_v = format!("{:.2}×", d.vitesse_lecture);
        let z_bv = Zone::new(geo.lecture.x, geo.lecture.y - 15.0, geo.lecture.l + 4.0, 14.0);
        geo.badge_vitesse = z_bv;
        let s_bv = sur(z_bv);
        cadre_theme(
            img,
            rep,
            theme,
            z_bv,
            if s_bv { theme.accent } else { theme.surface_haute },
            theme.accent,
            1.0,
            4.0,
        );
        texte_centre(
            toile,
            img,
            rep,
            &lbl_v,
            &theme.police_mono,
            7.8,
            700.0,
            z_bv,
            if s_bv { theme.bouton_texte_survol } else { theme.accent },
            densite,
        );
    } else {
        // Fin coin discret suggérant le clic long sur Play pour déployer le curseur de vitesse
        let c_tri = if d.etat == EtatLecture::EnLecture || sur(geo.lecture) {
            theme.bouton_texte_survol.alpha(0.55)
        } else {
            theme.texte_discret.alpha(0.65)
        };
        let tx = geo.lecture.droite() - 4.0;
        let ty = geo.lecture.bas() - 4.0;
        img.polygone(
            rep,
            &[[tx, ty - 3.5, 0.0], [tx, ty, 0.0], [tx - 3.5, ty, 0.0]],
            c_tri,
        );
    }
    peindre_bouton_symbole(img, rep, theme, geo.stop, Symbole::Stop, false, sur(geo.stop));
    peindre_bouton_symbole(img, rep, theme, geo.suivant, Symbole::Suivant, false, sur(geo.suivant));

    // Micro-spectre 24 barres
    let z_spec = Zone::new(cx, by, 92.0, bh);
    peindre_mini_spectre(img, rep, theme, z_spec, trame);
    cx = z_spec.droite() + 10.0;

    // Bouton retour mode complet à droite + volume
    geo.bouton_complet = Zone::new(z.droite() - 78.0, by, 70.0, bh);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_complet,
        "COMPLET",
        false,
        sur(geo.bouton_complet),
        true,
        9.5,
        densite,
    );

    geo.barre_volume = Zone::new(geo.bouton_complet.x - 86.0, by, 78.0, bh);
    peindre_jauge_volume(
        toile,
        img,
        rep,
        theme,
        geo.barre_volume,
        d.volume,
        d.muet,
        sur(geo.barre_volume),
        densite,
    );

    // Centre : titre + temps + barre de progression fine
    let w_centre = (geo.barre_volume.x - cx - 10.0).max(80.0);
    let libelle = if d.titre.is_empty() {
        "BINAMP — Prêt".to_string()
    } else if d.artiste.is_empty() {
        d.titre.to_string()
    } else {
        format!("{} — {}", d.artiste, d.titre)
    };
    let temps = format!(
        "{} / {}",
        formater_duree(d.position_sec),
        formater_duree(d.duree_sec)
    );
    let w_titre_leg = (w_centre - 94.0).max(40.0);
    let z_titre_leg = Zone::new(cx, by, w_titre_leg, 18.0);
    let surv_titre_leg = !d.titre.is_empty() && sur(z_titre_leg);
    let w_txt_leg = texte(
        toile,
        img,
        rep,
        &tronquer(&libelle, ((w_centre - 92.0) / 7.5).max(8.0) as usize),
        &theme.police_sans,
        12.5,
        600.0,
        cx,
        by,
        if surv_titre_leg { theme.accent } else { theme.texte },
        densite,
    );
    if !d.titre.is_empty() {
        geo.zone_titre = Zone::new(cx, by, w_txt_leg.min(w_titre_leg), 18.0);
    }
    texte_droite(
        toile,
        img,
        rep,
        &temps,
        &theme.police_mono,
        10.5,
        600.0,
        Zone::new(cx, by, w_centre, 15.0),
        0.0,
        theme.accent_vif,
        densite,
    );

    geo.barre_prog = Zone::new(cx, by + bh - 8.0, w_centre, 8.0);
    cadre_theme(img, rep, theme, geo.barre_prog, theme.surface_ecran, theme.bord, 1.0, 4.0);
    let prog = if d.duree_sec > 0.01 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    rect_theme(
        img,
        rep,
        theme,
        Zone::new(
            geo.barre_prog.x + 1.0,
            geo.barre_prog.y + 1.0,
            (geo.barre_prog.l - 2.0) * prog,
            geo.barre_prog.h - 2.0,
        ),
        theme.accent,
        3.0,
    );

    geo
}

#[derive(Clone, Copy)]
enum Symbole {
    Precedent,
    Lecture,
    Pause,
    Stop,
    Suivant,
}

fn peindre_bouton_symbole(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    symbole: Symbole,
    actif: bool,
    survole: bool,
) {
    let encre = if theme.style == StyleTheme::Hifi {
        peindre_corps_bouton_hifi(img, rep, theme, z, actif, survole, false);
        if actif {
            let lx = z.x + z.l * 0.5;
            let ly = z.y + 4.2;
            img.disque(
                toile::Disque::plein([lx, ly], 3.4, theme.accent.alpha(0.36), rep)
                    .degrade(theme.accent.alpha(0.40), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
                toile::Melange::Normal,
            );
            img.disque(
                toile::Disque::plein([lx, ly], 1.45, theme.accent, rep),
                toile::Melange::Normal,
            );
            theme.accent
        } else if survole {
            theme.accent
        } else {
            theme.texte
        }
    } else {
        let (fond, encre, bord) = if survole {
            (theme.bouton_survol, theme.bouton_texte_survol, theme.accent_vif)
        } else if actif {
            (theme.accent, theme.bouton_texte_survol, theme.accent)
        } else {
            (theme.bouton_fond, theme.texte, theme.bord)
        };
        if actif || survole {
            lueur_rect(img, rep, theme, z, theme.accent, if survole { 1.0 } else { 0.85 });
        }
        if theme.style == StyleTheme::Papier && (actif || survole) {
            let r_o = theme.rayon_boite(z.l, z.h, theme.rayon_bouton);
            rect_theme(
                img,
                rep,
                theme,
                Zone::new(z.x + 1.0, z.y + 2.0, z.l, z.h),
                theme.ombre_encre.alpha(0.35),
                r_o,
            );
        }
        cadre_theme(img, rep, theme, z, fond, bord, 1.15, theme.rayon_bouton);
        encre
    };

    let [cx, cy] = z.centre();
    let s = (z.h * 0.24).clamp(4.5, 7.0);

    match symbole {
        Symbole::Lecture => {
            img.polygone(
                rep,
                &[
                    [cx - s * 0.7, cy - s, 0.0],
                    [cx + s * 1.05, cy, 0.0],
                    [cx - s * 0.7, cy + s, 0.0],
                ],
                encre,
            );
        }
        Symbole::Pause => {
            let bw = (s * 0.45).max(2.5);
            rect(img, rep, Zone::new(cx - bw - 2.0, cy - s, bw, s * 2.0), encre);
            rect(img, rep, Zone::new(cx + 2.0, cy - s, bw, s * 2.0), encre);
        }
        Symbole::Stop => {
            rect(img, rep, Zone::new(cx - s * 0.85, cy - s * 0.85, s * 1.7, s * 1.7), encre);
        }
        Symbole::Precedent => {
            rect(img, rep, Zone::new(cx - s * 1.0, cy - s * 0.85, 2.2, s * 1.7), encre);
            img.polygone(
                rep,
                &[
                    [cx + s * 0.9, cy - s * 0.85, 0.0],
                    [cx - s * 0.5, cy, 0.0],
                    [cx + s * 0.9, cy + s * 0.85, 0.0],
                ],
                encre,
            );
        }
        Symbole::Suivant => {
            img.polygone(
                rep,
                &[
                    [cx - s * 0.9, cy - s * 0.85, 0.0],
                    [cx + s * 0.5, cy, 0.0],
                    [cx - s * 0.9, cy + s * 0.85, 0.0],
                ],
                encre,
            );
            rect(img, rep, Zone::new(cx + s * 0.75, cy - s * 0.85, 2.2, s * 1.7), encre);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn peindre_jauge_volume(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    volume: f32,
    muet: bool,
    survole: bool,
    densite: f32,
) {
    cadre_theme(
        img,
        rep,
        theme,
        z,
        theme.surface_ecran,
        if survole { theme.accent } else { theme.bord },
        1.0,
        theme.rayon_bouton,
    );
    let inner = z.retrait(3.0);
    let norm = (volume / 1.0).clamp(0.0, 1.0);
    if theme.style == StyleTheme::Papier {
        // Règle graduée de papeterie : encoches millimétrées + bandeau d'encre net à 90°
        let c_tick = theme.bord_fort.alpha(0.50);
        for i in 1..10 {
            let tx = inner.x + inner.l * (i as f32 / 10.0);
            let th = if i == 5 { 6.0 } else { 3.5 };
            ligne(img, rep, tx, z.bas() - th, tx, z.bas() - 1.0, c_tick, 0.8);
        }
    }
    let c_rempl = if muet {
        theme.texte_discret
    } else if survole {
        theme.accent_vif
    } else {
        theme.accent
    };
    let z_rempl = Zone::new(inner.x, inner.y, inner.l * norm, inner.h);
    if !muet && z_rempl.l > 1.0 {
        lueur_rect(img, rep, theme, z_rempl, c_rempl, 0.55);
    }
    rect_theme(img, rep, theme, z_rempl, c_rempl.alpha(0.92), theme.rayon_bouton);
    let pct = format!("{}%", (volume * 100.0).round() as u32);
    let c_pct = if norm > 0.38 && !muet {
        theme.bouton_texte_survol
    } else {
        theme.texte
    };
    texte(
        toile,
        img,
        rep,
        &pct,
        &theme.police_mono,
        9.5,
        700.0,
        inner.x + 4.0,
        inner.y + (inner.h - 11.5) * 0.5,
        c_pct,
        densite,
    );
}

#[allow(clippy::too_many_arguments)]
fn peindre_jauge_balance(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    balance: f32,
    survole: bool,
    densite: f32,
) {
    cadre_theme(
        img,
        rep,
        theme,
        z,
        theme.surface_ecran,
        if survole { theme.accent } else { theme.bord },
        1.0,
        theme.rayon_bouton,
    );
    let inner = z.retrait(3.0);
    let cx = inner.x + inner.l * 0.5;
    ligne(img, rep, cx, inner.y, cx, inner.bas(), theme.bord_fort, 1.0);
    let bx = cx + balance.clamp(-1.0, 1.0) * (inner.l * 0.45);
    let (rx, rw) = if bx >= cx { (cx, bx - cx) } else { (bx, cx - bx) };
    if rw > 0.5 {
        let z_bal = Zone::new(rx, inner.y + 2.0, rw, inner.h - 4.0);
        lueur_rect(img, rep, theme, z_bal, theme.accent, 0.55);
        rect(img, rep, z_bal, theme.accent);
    }
    let c_repere = if theme.mode == ModeTheme::Clair {
        Couleur([22, 24, 28, 235])
    } else {
        Couleur([245, 246, 250, 240])
    };
    rect(img, rep, Zone::new(bx - 1.5, inner.y, 3.0, inner.h), c_repere);
    let lbl = if balance.abs() < 0.05 {
        "C".to_string()
    } else if balance < 0.0 {
        format!("G{}", (-balance * 100.0).round() as u32)
    } else {
        format!("D{}", (balance * 100.0).round() as u32)
    };
    texte(
        toile,
        img,
        rep,
        &lbl,
        &theme.police_mono,
        8.5,
        600.0,
        inner.x + 3.0,
        inner.y + 1.0,
        if theme.mode == ModeTheme::Clair {
            theme.texte_secondaire
        } else {
            Couleur([195, 200, 210, 210])
        },
        densite,
    );
}

fn formater_temps_transport(secondes: f64, avec_ms: bool) -> String {
    let base = formater_duree(secondes);
    if !avec_ms {
        return base;
    }
    let s = secondes.max(0.0);
    let ms = ((s - s.floor()) * 1000.0).floor() as u32 % 1000;
    format!("{base}.{ms:03}")
}

/// Géométrie interactive du curseur de vitesse déployé par clic long sur Play ou raccourci.
#[derive(Clone, Debug, Default)]
pub struct GeometriePopoverVitesse {
    pub boite: Zone,
    pub barre: Zone,
    pub bouton_raz: Zone,
    pub bouton_fermer: Zone,
    pub presets: [(Zone, f32); 6],
}

/// Convertit une position horizontale sur la barre en vitesse (`0.25..=2.0`) avec légère aimantation sur `1.00×`.
pub fn vitesse_depuis_x(barre: Zone, x: f32) -> f32 {
    if barre.l <= 1.0 {
        return 1.0;
    }
    let t = ((x - barre.x) / barre.l).clamp(0.0, 1.0);
    let v = 0.25 + t * 1.75;
    if (v - 1.0).abs() < 0.035 {
        1.0
    } else {
        (v * 20.0).round() / 20.0
    }
}

/// Peint le popover flottant de réglage de vitesse de lecture (`0.25×` à `2.00×`),
/// ancré près du bouton Lecture/Pause.
#[allow(clippy::too_many_arguments)]
pub fn peindre_popover_vitesse(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre_play: Zone,
    vitesse: f32,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometriePopoverVitesse {
    let mut geo = GeometriePopoverVitesse::default();
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));

    let pw = 296.0_f32.min((ecran.l - 24.0).max(200.0));
    let ph = 98.0_f32;
    let bx = (ancre_play.x - 16.0).clamp(ecran.x + 10.0, (ecran.droite() - pw - 10.0).max(ecran.x + 10.0));
    let by = if ancre_play.y - ph - 18.0 >= ecran.y + 38.0 {
        ancre_play.y - ph - 18.0
    } else {
        (ancre_play.bas() + 6.0).min((ecran.bas() - ph - 10.0).max(ecran.y + 10.0))
    };
    let boite = Zone::new(bx, by, pw, ph);
    geo.boite = boite;

    ombre_portee_theme(img, rep, theme, boite);
    cadre_theme(
        img,
        rep,
        theme,
        boite,
        theme.surface,
        theme.accent,
        1.3,
        theme.rayon_panneau,
    );

    let ri = boite.retrait(10.0);
    // En-tête : titre + vitesse + bouton 1.0× + ×
    let titre = if theme.style == StyleTheme::Papier {
        format!("Vitesse · {:.2}×", vitesse)
    } else {
        format!("[ VITESSE · {:.2}× ]", vitesse)
    };
    texte(
        toile,
        img,
        rep,
        &titre,
        if theme.style == StyleTheme::Papier {
            &theme.police_sans
        } else {
            &theme.police_mono
        },
        10.0,
        700.0,
        ri.x,
        ri.y + 2.0,
        theme.texte,
        densite,
    );

    geo.bouton_fermer = Zone::new(ri.droite() - 20.0, ri.y - 1.0, 20.0, 18.0);
    geo.bouton_raz = Zone::new(geo.bouton_fermer.x - 42.0, ri.y - 1.0, 38.0, 18.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_raz,
        "1.0×",
        (vitesse - 1.0).abs() < 0.015,
        sur(geo.bouton_raz),
        true,
        8.2,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_fermer,
        "×",
        false,
        sur(geo.bouton_fermer),
        true,
        10.0,
        densite,
    );

    // Curseur fluide 0.25× .. 2.00×
    let y_bar = ri.y + 24.0;
    geo.barre = Zone::new(ri.x, y_bar, ri.l, 20.0);
    cadre_theme(
        img,
        rep,
        theme,
        geo.barre,
        theme.surface_ecran,
        if sur(geo.barre) { theme.accent } else { theme.bord },
        1.0,
        6.0,
    );
    let ib = geo.barre.retrait(6.0);
    let y_rail = ib.y + ib.h * 0.5;
    ligne(img, rep, ib.x, y_rail, ib.droite(), y_rail, theme.bord_fort, 2.0);
    // Repère central à 1.00× (t = 0.75 / 1.75)
    let t_un = (1.0 - 0.25) / 1.75;
    let x_un = ib.x + ib.l * t_un;
    ligne(img, rep, x_un, ib.y, x_un, ib.bas(), theme.bord_fort, 1.5);

    let norm = ((vitesse.clamp(0.25, 2.0) - 0.25) / 1.75).clamp(0.0, 1.0);
    let hx = ib.x + ib.l * norm;
    let (rx0, rx1) = if hx >= x_un { (x_un, hx) } else { (hx, x_un) };
    if (rx1 - rx0) > 1.0 {
        ligne(img, rep, rx0, y_rail, rx1, y_rail, theme.accent, 3.0);
    }
    let poignee = Zone::new(
        (hx - 5.0).clamp(geo.barre.x + 2.0, geo.barre.droite() - 12.0),
        geo.barre.y + 3.0,
        10.0,
        geo.barre.h - 6.0,
    );
    rect_theme(img, rep, theme, poignee, theme.accent, 4.0);

    // 6 crans rapides
    let y_pre = y_bar + 26.0;
    let vals = [0.5_f32, 0.75, 1.0, 1.25, 1.5, 2.0];
    let gap = 4.0;
    let bw = ((ri.l - gap * 5.0) / 6.0).floor();
    for (i, v) in vals.into_iter().enumerate() {
        let zp = Zone::new(ri.x + i as f32 * (bw + gap), y_pre, bw, 20.0);
        let actif = (vitesse - v).abs() < 0.02;
        let lbl = if (v - v.round()).abs() < 0.01 {
            format!("{:.0}×", v)
        } else {
            let num = format!("{:.2}", v);
            format!("{}×", num.trim_end_matches('0'))
        };
        bouton_texte(toile, img, rep, theme, zp, &lbl, actif, sur(zp), true, 8.2, densite);
        geo.presets[i] = (zp, v);
    }

    geo
}

/* ——— Façade photoréaliste Marantz CD 70 (Noir Anodisé & Argent/Champagne) ——— */

#[inline]
fn seg_marantz(img: &mut Image, rep: u32, p0: [f32; 2], p1: [f32; 2], ep: f32, c: Couleur) {
    ligne(img, rep, p0[0], p0[1], p1[0], p1[1], c, ep);
}

fn peindre_icone_gravee_marantz(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    cmd: CommandeTransport,
    cx: f32,
    cy: f32,
    couleur: Couleur,
    rep_mode: ModeRepetition,
    densite: f32,
) {
    let ep = 1.25;
    match cmd {
        CommandeTransport::Aleatoire => {
            seg_marantz(img, rep, [cx - 5.5, cy - 2.6], [cx - 1.5, cy - 2.6], ep, couleur);
            seg_marantz(img, rep, [cx - 1.5, cy - 2.6], [cx + 2.0, cy + 2.6], ep, couleur);
            seg_marantz(img, rep, [cx + 2.0, cy + 2.6], [cx + 5.5, cy + 2.6], ep, couleur);
            seg_marantz(img, rep, [cx - 5.5, cy + 2.6], [cx - 1.5, cy + 2.6], ep, couleur);
            seg_marantz(img, rep, [cx - 1.5, cy + 2.6], [cx + 2.0, cy - 2.6], ep, couleur);
            seg_marantz(img, rep, [cx + 2.0, cy - 2.6], [cx + 5.5, cy - 2.6], ep, couleur);
            seg_marantz(img, rep, [cx + 3.6, cy - 4.3], [cx + 5.6, cy - 2.6], ep, couleur);
            seg_marantz(img, rep, [cx + 3.6, cy - 0.9], [cx + 5.6, cy - 2.6], ep, couleur);
            seg_marantz(img, rep, [cx + 3.6, cy + 0.9], [cx + 5.6, cy + 2.6], ep, couleur);
            seg_marantz(img, rep, [cx + 3.6, cy + 4.3], [cx + 5.6, cy + 2.6], ep, couleur);
        }
        CommandeTransport::Repeter => {
            seg_marantz(img, rep, [cx - 5.0, cy - 2.6], [cx + 4.5, cy - 2.6], ep, couleur);
            seg_marantz(img, rep, [cx + 4.5, cy - 2.6], [cx + 4.5, cy + 0.4], ep, couleur);
            seg_marantz(img, rep, [cx + 5.0, cy + 2.6], [cx - 4.5, cy + 2.6], ep, couleur);
            seg_marantz(img, rep, [cx - 4.5, cy + 2.6], [cx - 4.5, cy - 0.4], ep, couleur);
            seg_marantz(img, rep, [cx + 2.6, cy - 4.2], [cx + 4.6, cy - 2.6], ep, couleur);
            seg_marantz(img, rep, [cx - 2.6, cy + 4.2], [cx - 4.6, cy + 2.6], ep, couleur);
            if rep_mode == ModeRepetition::Piste {
                texte_centre(
                    toile,
                    img,
                    rep,
                    "1",
                    &theme.police_mono,
                    6.8,
                    700.0,
                    Zone::new(cx - 5.0, cy - 5.0, 10.0, 10.0),
                    couleur,
                    densite,
                );
            }
        }
        CommandeTransport::Infos => {
            texte_centre(
                toile,
                img,
                rep,
                "INFO",
                &theme.police_sans,
                7.0,
                600.0,
                Zone::new(cx - 16.0, cy - 5.0, 32.0, 10.0),
                couleur,
                densite,
            );
        }
        CommandeTransport::Precedent => {
            seg_marantz(img, rep, [cx - 5.2, cy - 3.6], [cx - 5.2, cy + 3.6], 1.3, couleur);
            seg_marantz(img, rep, [cx - 4.2, cy], [cx + 0.2, cy - 3.4], ep, couleur);
            seg_marantz(img, rep, [cx - 4.2, cy], [cx + 0.2, cy + 3.4], ep, couleur);
            seg_marantz(img, rep, [cx + 0.2, cy - 3.4], [cx + 0.2, cy + 3.4], ep, couleur);
            seg_marantz(img, rep, [cx + 0.8, cy], [cx + 5.2, cy - 3.4], ep, couleur);
            seg_marantz(img, rep, [cx + 0.8, cy], [cx + 5.2, cy + 3.4], ep, couleur);
            seg_marantz(img, rep, [cx + 5.2, cy - 3.4], [cx + 5.2, cy + 3.4], ep, couleur);
        }
        CommandeTransport::PlayPause => {
            seg_marantz(img, rep, [cx - 5.6, cy - 3.6], [cx - 5.6, cy + 3.6], ep, couleur);
            seg_marantz(img, rep, [cx - 5.6, cy - 3.6], [cx - 0.4, cy], ep, couleur);
            seg_marantz(img, rep, [cx - 5.6, cy + 3.6], [cx - 0.4, cy], ep, couleur);
            seg_marantz(img, rep, [cx + 1.8, cy - 3.5], [cx + 1.8, cy + 3.5], 1.4, couleur);
            seg_marantz(img, rep, [cx + 4.8, cy - 3.5], [cx + 4.8, cy + 3.5], 1.4, couleur);
        }
        CommandeTransport::Stop => {
            cadre(img, rep, Zone::new(cx - 3.6, cy - 3.6, 7.2, 7.2), Couleur::TRANSPARENT, couleur, 1.25);
        }
        CommandeTransport::Suivant => {
            seg_marantz(img, rep, [cx - 5.2, cy - 3.4], [cx - 5.2, cy + 3.4], ep, couleur);
            seg_marantz(img, rep, [cx - 5.2, cy - 3.4], [cx - 0.8, cy], ep, couleur);
            seg_marantz(img, rep, [cx - 5.2, cy + 3.4], [cx - 0.8, cy], ep, couleur);
            seg_marantz(img, rep, [cx - 0.2, cy - 3.4], [cx - 0.2, cy + 3.4], ep, couleur);
            seg_marantz(img, rep, [cx - 0.2, cy - 3.4], [cx + 4.2, cy], ep, couleur);
            seg_marantz(img, rep, [cx - 0.2, cy + 3.4], [cx + 4.2, cy], ep, couleur);
            seg_marantz(img, rep, [cx + 5.2, cy - 3.6], [cx + 5.2, cy + 3.6], 1.3, couleur);
        }
        CommandeTransport::Ouvrir => {
            seg_marantz(img, rep, [cx - 4.4, cy + 0.6], [cx, cy - 3.8], ep, couleur);
            seg_marantz(img, rep, [cx + 4.4, cy + 0.6], [cx, cy - 3.8], ep, couleur);
            seg_marantz(img, rep, [cx - 4.4, cy + 0.6], [cx + 4.4, cy + 0.6], ep, couleur);
            seg_marantz(img, rep, [cx - 4.4, cy + 3.4], [cx + 4.4, cy + 3.4], 1.4, couleur);
        }
        CommandeTransport::Muet => {
            texte_centre(
                toile,
                img,
                rep,
                "MUTE",
                &theme.police_sans,
                6.8,
                600.0,
                Zone::new(cx - 16.0, cy - 5.0, 32.0, 10.0),
                couleur,
                densite,
            );
        }
    }
}

fn enregistrer_zone_commande(geo: &mut GeometrieTransport, cmd: CommandeTransport, zone: Zone) {
    match cmd {
        CommandeTransport::Aleatoire => geo.aleatoire = zone,
        CommandeTransport::Repeter => geo.repetition = zone,
        CommandeTransport::Infos => geo.bouton_tags = zone,
        CommandeTransport::Precedent => geo.precedent = zone,
        CommandeTransport::PlayPause => geo.lecture = zone,
        CommandeTransport::Stop => geo.stop = zone,
        CommandeTransport::Suivant => geo.suivant = zone,
        CommandeTransport::Ouvrir => geo.bouton_ouvrir = zone,
        CommandeTransport::Muet => geo.muet = zone,
    }
}

fn commande_est_active(cmd: CommandeTransport, d: &DonneesTransport<'_>) -> bool {
    match cmd {
        CommandeTransport::Aleatoire => d.aleatoire,
        CommandeTransport::Repeter => d.repetition != ModeRepetition::Aucune,
        CommandeTransport::PlayPause => d.etat == EtatLecture::EnLecture,
        CommandeTransport::Muet => d.muet,
        _ => false,
    }
}

/// Peint la façade complète du Transport façon Marantz CD 70 (Noir Anodisé ou Argent Satiné) :
/// - Aile gauche guillochée diamant : gros knob de Volume (style ampli Marantz PM6007)
/// - Plaque centrale satinée flottante : 3 boutons ronds à gauche (Aléatoire, Répéter, Infos),
///   écran OLED noir cerclé chrome avec police matricielle pixel LED (titre, minutage, barre
///   de progression), 4 boutons ronds à droite (Précédent, Play/Pause, Stop, Suivant) + petit
///   knob Panoramique dessous
/// - Aile droite guillochée diamant : gros bouton rond encastré « Ouvrir ».
#[allow(clippy::too_many_arguments)]
fn peindre_transport_marantz(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    disque: &EtatDisque,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    disp: &DispositionTransportPerso,
    sprites: &JeuSpritesHifi,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieTransport {
    let mut geo = GeometrieTransport {
        zone_corps: z,
        ..Default::default()
    };
    let fac = z.retrait(4.0);
    if fac.l < 280.0 || fac.h < 96.0 {
        return geo;
    }

    let clair = theme.mode == ModeTheme::Clair;
    let ft = theme.full_theme_actif();
    // Si la jaquette est déjà incrustée dans les textures PBR (diamants + plaque centrale),
    // on peint en blanc pur afin de préserver toutes les couleurs et les reflets réfractifs de l'image.
    let teinte_fac = if sprites.a_jaquette {
        Couleur([255, 255, 255, 255])
    } else {
        theme.teinte_sprite_facade()
    };
    let teinte_ctl = theme.teinte_sprite_controle();
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    // Proportions exactes du Marantz CD 70 : ailes guillochées latérales (~14.5% chacune) + façade centrale flottante (~71%)
    let w_aile = (fac.l * 0.148).clamp(56.0, 178.0);
    let z_aile_g = Zone::new(fac.x, fac.y, w_aile, fac.h);
    let z_aile_d = Zone::new(fac.droite() - w_aile, fac.y, w_aile, fac.h);
    let z_centre = Zone::new(fac.x + w_aile, fac.y, (fac.l - 2.0 * w_aile).max(120.0), fac.h);

    // 1. Ailes latérales guillochées diamant (PBR, anodisées aux couleurs de la piste en FullTheme)
    peindre_sprite_teinte(img, rep, sprites.aile_marantz_g, z_aile_g, teinte_fac);
    peindre_sprite_teinte(img, rep, sprites.aile_marantz_d, z_aile_d, teinte_fac);

    // Contour chanfreiné extérieur du châssis Marantz
    let c_bord_ext = if ft {
        theme.bord_fort
    } else if clair {
        Couleur([156, 162, 170, 220])
    } else {
        Couleur([56, 62, 72, 230])
    };
    cadre_arrondi(img, rep, fac, Couleur::TRANSPARENT, c_bord_ext, 1.2, 6.0);
    // Filet de lumière supérieur traversant tout l'appareil
    seg_marantz(
        img,
        rep,
        [fac.x + 6.0, fac.y + 1.0],
        [fac.droite() - 6.0, fac.y + 1.0],
        1.1,
        if clair {
            Couleur([255, 255, 255, 170])
        } else {
            Couleur([186, 196, 214, 72])
        },
    );

    // 2. Façade centrale flottante en aluminium lisse microbillé
    peindre_sprite_teinte(img, rep, sprites.plaque_marantz, z_centre, teinte_fac);
    // Fines arêtes verticales marquant le décrochement de la plaque centrale devant les ailes
    let c_joint_ombre = Couleur([0, 0, 0, if clair { 85 } else { 190 }]);
    let c_joint_clair = if clair {
        Couleur([255, 255, 255, 165])
    } else {
        Couleur([140, 148, 164, 70])
    };
    seg_marantz(img, rep, [z_centre.x - 1.0, z_centre.y + 1.0], [z_centre.x - 1.0, z_centre.bas() - 1.0], 1.6, c_joint_ombre);
    seg_marantz(img, rep, [z_centre.x + 0.5, z_centre.y + 1.0], [z_centre.x + 0.5, z_centre.bas() - 1.0], 1.0, c_joint_clair);
    seg_marantz(img, rep, [z_centre.droite() + 1.0, z_centre.y + 1.0], [z_centre.droite() + 1.0, z_centre.bas() - 1.0], 1.6, c_joint_ombre);
    seg_marantz(img, rep, [z_centre.droite() - 0.5, z_centre.y + 1.0], [z_centre.droite() - 0.5, z_centre.bas() - 1.0], 1.0, c_joint_clair);

    // Sérigraphies de façade en haut (façon Marantz CD 70 : logo or centré, modèle à gauche, titre à droite)
    let c_or = if ft {
        theme.accent_vif
    } else if clair {
        Couleur([174, 146, 98, 240])
    } else {
        Couleur([198, 168, 114, 240])
    };
    let c_serig = if ft {
        theme.texte
    } else if clair {
        Couleur([78, 84, 94, 210])
    } else {
        Couleur([178, 184, 196, 200])
    };
    let h_bandeau = (fac.h * 0.16).clamp(16.0, 22.0);
    texte_centre(
        toile,
        img,
        rep,
        "b i n a m p",
        &theme.police_sans,
        if fac.l >= 760.0 { 11.5 } else { 9.5 },
        800.0,
        Zone::new(z_centre.x, z_centre.y + 2.0, z_centre.l, h_bandeau),
        c_or,
        densite,
    );
    if z_centre.l >= 520.0 {
        texte(
            toile,
            img,
            rep,
            "CD 70",
            &theme.police_sans,
            8.2,
            600.0,
            z_centre.x + 14.0,
            z_centre.y + 5.0,
            c_serig.alpha(0.72),
            densite,
        );
        texte_droite(
            toile,
            img,
            rep,
            "Digital Audio Player",
            &theme.police_sans,
            7.6,
            500.0,
            Zone::new(z_centre.droite() - 150.0, z_centre.y + 4.0, 136.0, 14.0),
            0.0,
            c_serig.alpha(0.72),
            densite,
        );
    }

    // 3. Aile gauche guillochée : GROS KNOB DE VOLUME (style ampli Marantz PM6007)
    if disp.volume_a_gauche {
        let diam_vol = (fac.h * 0.68).min(w_aile * 0.78).clamp(54.0, 102.0);
        let cx_v = z_aile_g.x + z_aile_g.l * 0.50;
        let cy_v = z_aile_g.y + z_aile_g.h * 0.52;
        let z_vol = Zone::new(cx_v - diam_vol * 0.5, cy_v - diam_vol * 0.5, diam_vol, diam_vol);
        peindre_sprite_teinte(img, rep, sprites.knob_marantz_vol, z_vol, teinte_ctl);

        // Encoche/repère gravé dynamique sur 270° (de 135° à 405°)
        let vol_eff = if d.muet { 0.0 } else { d.volume.clamp(0.0, 1.0) };
        let a_vol = (135.0 + vol_eff * 270.0).to_radians();
        let r_face = diam_vol * 0.30;
        let p0 = [cx_v + a_vol.cos() * (r_face * 0.36), cy_v + a_vol.sin() * (r_face * 0.36)];
        let p1 = [cx_v + a_vol.cos() * (r_face * 0.90), cy_v + a_vol.sin() * (r_face * 0.90)];
        let c_encoche = if d.muet {
            Couleur([224, 72, 62, 240])
        } else if sur(z_vol) {
            theme.accent
        } else if clair {
            Couleur([28, 32, 40, 235])
        } else {
            Couleur([238, 242, 250, 240])
        };
        seg_marantz(img, rep, p0, p1, 2.2, c_encoche);
        img.disque(
            toile::Disque::plein(p1, 1.8, c_encoche, rep),
            toile::Melange::Normal,
        );
        // Sérigraphie VOLUME & MIN/MAX très propre
        texte_centre(
            toile,
            img,
            rep,
            if sur(z_vol) {
                if d.muet { "MUET" } else { "VOLUME" }
            } else {
                "VOLUME"
            },
            &theme.police_sans,
            7.0,
            600.0,
            Zone::new(z_aile_g.x, z_vol.y - 13.0, z_aile_g.l, 11.0),
            c_serig,
            densite,
        );
        let pct_str = if d.muet {
            "MUET".to_string()
        } else {
            format!("{}%", (d.volume * 100.0).round() as u32)
        };
        texte_centre(
            toile,
            img,
            rep,
            &pct_str,
            &theme.police_mono,
            7.2,
            600.0,
            Zone::new(z_aile_g.x, z_vol.bas() + 1.0, z_aile_g.l, 12.0),
            if sur(z_vol) { theme.accent } else { c_serig.alpha(0.85) },
            densite,
        );
        geo.barre_volume = z_vol;
        geo.volume_rotatif = true;
    }

    // 4. Aile droite guillochée : GROS BOUTON ROND « OUVRIR » (format Power du CD 70)
    if disp.ouvrir_a_droite {
        let diam_o = (fac.h * 0.42).min(w_aile * 0.52).clamp(36.0, 56.0);
        let cx_o = z_aile_d.x + z_aile_d.l * 0.50;
        let cy_o = z_aile_d.y + z_aile_d.h * 0.52;
        let z_ouv = Zone::new(cx_o - diam_o * 0.5, cy_o - diam_o * 0.5, diam_o, diam_o);
        peindre_sprite_teinte(img, rep, sprites.bouton_marantz_gros, z_ouv, teinte_ctl);
        let c_ic_o = if sur(z_ouv) {
            theme.accent
        } else if clair {
            Couleur([46, 52, 60, 235])
        } else {
            Couleur([222, 228, 238, 235])
        };
        let s = diam_o * 0.14;
        seg_marantz(img, rep, [cx_o - s, cy_o + s * 0.15], [cx_o, cy_o - s * 0.85], 1.5, c_ic_o);
        seg_marantz(img, rep, [cx_o + s, cy_o + s * 0.15], [cx_o, cy_o - s * 0.85], 1.5, c_ic_o);
        seg_marantz(img, rep, [cx_o - s, cy_o + s * 0.15], [cx_o + s, cy_o + s * 0.15], 1.5, c_ic_o);
        seg_marantz(img, rep, [cx_o - s, cy_o + s * 0.72], [cx_o + s, cy_o + s * 0.72], 1.6, c_ic_o);
        if sur(z_ouv) {
            img.disque(
                toile::Disque::plein([cx_o, cy_o], diam_o * 0.34, theme.accent.alpha(0.14), rep),
                toile::Melange::Normal,
            );
        }
        texte_centre(
            toile,
            img,
            rep,
            "OUVRIR",
            &theme.police_sans,
            7.0,
            600.0,
            Zone::new(z_aile_d.x, z_ouv.y - 14.0, z_aile_d.l, 11.0),
            if sur(z_ouv) { theme.accent } else { c_serig },
            densite,
        );
        geo.bouton_ouvrir = z_ouv;
    }

    // 5. Découpage interne de la façade centrale : [ Boutons gauche | Écran OLED | Boutons droite + Pan ]
    let marge_lat = (z_centre.l * 0.028).clamp(6.0, 26.0);
    let w_dispo = (z_centre.l - 2.0 * marge_lat).max(100.0);
    let gap_ecran = (w_dispo * 0.022).clamp(5.0, 18.0);
    let w_utile = (w_dispo - 2.0 * gap_ecran).max(80.0);
    // Largeurs strictement bornées pour ne jamais déborder sur les ailes même en fenêtre étroite
    let w_gauche = (w_utile * 0.24).clamp(48.0, 210.0).min(w_utile * 0.26);
    let w_droite = (w_utile * 0.29).clamp(62.0, 250.0).min(w_utile * 0.31);
    let w_ecran = (w_utile - w_gauche - w_droite).max(64.0);

    let x_g = z_centre.x + marge_lat;
    let x_ecran = x_g + w_gauche + gap_ecran;
    let x_d = x_ecran + w_ecran + gap_ecran;

    // 5a-5b. Boutons ronds de part et d'autre de l'écran OLED.
    // Sur une façade Hi-Fi, Play/Pause est nettement plus gros que les autres touches de transport.
    let y_rangee_btn = z_centre.y + fac.h * 0.44;
    let n_g = disp.commandes_gauche.len().max(1);
    let n_d_count = disp.commandes_droite.len().max(1);
    let pas_min = (w_gauche / n_g as f32).min(w_droite / n_d_count as f32);
    let diam_petit = (fac.h * 0.19).min(pas_min * 0.84).clamp(13.0, 26.0);
    let diam_play_base = (diam_petit * 1.48).min(fac.h * 0.30).clamp(19.0, 39.0);

    let calculer_rangee = |cmds: &[CommandeTransport], x_zone: f32, w_zone: f32| -> (Vec<(CommandeTransport, f32, f32)>, f32) {
        if cmds.is_empty() {
            return (Vec::new(), diam_petit);
        }
        let diams_bruts: Vec<f32> = cmds
            .iter()
            .map(|&c| {
                if c == CommandeTransport::PlayPause {
                    diam_play_base
                } else {
                    diam_petit
                }
            })
            .collect();
        let somme_brut: f32 = diams_bruts.iter().sum();
        let n = cmds.len();
        let ecart_min = 4.0;
        let ecart_cible = ((w_zone - somme_brut) / n.max(1) as f32).clamp(ecart_min, 15.0);
        let dispo_diams = (w_zone - ecart_min * (n.saturating_sub(1) as f32)).max(12.0);
        let echelle = if somme_brut > dispo_diams {
            dispo_diams / somme_brut
        } else {
            1.0
        };
        let diams: Vec<f32> = diams_bruts.iter().map(|&dm| dm * echelle).collect();
        let somme_eff: f32 = diams.iter().sum();
        let ecart = if n > 1 {
            ((w_zone - somme_eff) / (n as f32)).clamp(ecart_min, ecart_cible)
        } else {
            0.0
        };
        let largeur_totale = somme_eff + ecart * (n.saturating_sub(1) as f32);
        let mut x_cur = x_zone + (w_zone - largeur_totale) * 0.5;
        let mut out = Vec::with_capacity(n);
        let mut max_d = diam_petit;
        for (&cmd, dm) in cmds.iter().zip(diams.into_iter()) {
            let cx = x_cur + dm * 0.5;
            x_cur += dm + ecart;
            max_d = max_d.max(dm);
            out.push((cmd, cx, dm));
        }
        (out, max_d)
    };

    let mut peindre_rangee_boutons = |items: &[(CommandeTransport, f32, f32)], geo: &mut GeometrieTransport| {
        for &(cmd, cx, diam) in items {
            let est_play = cmd == CommandeTransport::PlayPause;
            let zb = Zone::new(cx - diam * 0.5, y_rangee_btn - diam * 0.5, diam, diam);
            let actif = commande_est_active(cmd, d);
            let surv = sur(zb);
            let sprite = if est_play {
                sprites.bouton_marantz_gros
            } else {
                sprites.bouton_marantz_petit
            };
            peindre_sprite_teinte(img, rep, sprite, zb, teinte_ctl);
            if est_play {
                if actif {
                    img.disque(
                        toile::Disque::plein([cx, y_rangee_btn], diam * 0.34, theme.accent.alpha(0.18), rep),
                        toile::Melange::Normal,
                    );
                } else if surv {
                    img.disque(
                        toile::Disque::plein([cx, y_rangee_btn], diam * 0.34, theme.accent.alpha(0.14), rep),
                        toile::Melange::Normal,
                    );
                }
                let c_ic = if actif || surv {
                    theme.accent
                } else if clair {
                    Couleur([46, 52, 60, 235])
                } else {
                    Couleur([222, 228, 238, 235])
                };
                let s = (diam * 0.16).clamp(3.2, 6.2);
                if actif {
                    // En lecture : deux barres Pause bien nettes au centre du gros bouton
                    let w_bar = (s * 0.42).clamp(1.6, 2.4);
                    let h_bar = s * 1.7;
                    let dx = s * 0.52;
                    rect(img, rep, Zone::new(cx - dx - w_bar * 0.5, y_rangee_btn - h_bar * 0.5, w_bar, h_bar), c_ic);
                    rect(img, rep, Zone::new(cx + dx - w_bar * 0.5, y_rangee_btn - h_bar * 0.5, w_bar, h_bar), c_ic);
                } else {
                    // En pause/arrêt : triangle Play centré optiquement (+0.12*s)
                    let x0 = cx - s * 0.62;
                    let x1 = cx + s * 0.92;
                    img.polygone(
                        rep,
                        &[
                            [x0, y_rangee_btn - s * 0.92, 0.0],
                            [x1, y_rangee_btn, 0.0],
                            [x0, y_rangee_btn + s * 0.92, 0.0],
                        ],
                        c_ic,
                    );
                }
            } else if actif {
                img.disque(
                    toile::Disque::plein([cx, y_rangee_btn], 2.4, theme.accent, rep),
                    toile::Melange::Normal,
                );
            } else if surv {
                img.disque(
                    toile::Disque::plein([cx, y_rangee_btn], diam * 0.30, theme.accent.alpha(0.22), rep),
                    toile::Melange::Normal,
                );
            }
            // Logo gravé juste au-dessus du bouton, comme sur la photo du CD 70
            let c_lbl = if actif || surv { theme.accent } else { c_serig };
            let y_lbl = (zb.y - if est_play { 9.0 } else { 10.5 }).max(z_centre.y + h_bandeau + 3.0);
            peindre_icone_gravee_marantz(
                toile,
                img,
                rep,
                theme,
                cmd,
                cx,
                y_lbl,
                c_lbl,
                d.repetition,
                densite,
            );
            enregistrer_zone_commande(geo, cmd, zb);
        }
    };

    let (items_g, _diam_max_g) = calculer_rangee(&disp.commandes_gauche, x_g, w_gauche);
    peindre_rangee_boutons(&items_g, &mut geo);

    let (items_d, diam_max_d) = calculer_rangee(&disp.commandes_droite, x_d, w_droite);
    peindre_rangee_boutons(&items_d, &mut geo);

    // 5c. Petit knob de PANORAMIQUE sous les boutons de droite (à la place de PHONES LEVEL sur le CD 70)
    if disp.pan_sous_droite {
        let diam_p = (fac.h * 0.24).clamp(24.0, 34.0);
        let cx_p = items_d
            .first()
            .map(|&(_, cx, _)| cx + 10.0)
            .unwrap_or(x_d + w_droite * 0.25);
        let cy_p = (y_rangee_btn + diam_max_d * 0.5 + diam_p * 0.5 + 12.0).min(z_centre.bas() - diam_p * 0.5 - 5.0);
        let z_pan = Zone::new(cx_p - diam_p * 0.5, cy_p - diam_p * 0.5, diam_p, diam_p);
        peindre_sprite_teinte(img, rep, sprites.knob_marantz_pan, z_pan, teinte_ctl);

        let norm_pan = ((d.balance + 1.0) * 0.5).clamp(0.0, 1.0);
        let a_pan = (135.0 + norm_pan * 270.0).to_radians();
        let rp = diam_p * 0.28;
        let c_rep = if sur(z_pan) || d.balance.abs() > 0.03 {
            theme.accent
        } else if clair {
            Couleur([32, 36, 44, 235])
        } else {
            Couleur([232, 236, 244, 235])
        };
        seg_marantz(
            img,
            rep,
            [cx_p + a_pan.cos() * (rp * 0.25), cy_p + a_pan.sin() * (rp * 0.25)],
            [cx_p + a_pan.cos() * (rp * 0.92), cy_p + a_pan.sin() * (rp * 0.92)],
            1.7,
            c_rep,
        );
        texte_centre(
            toile,
            img,
            rep,
            "PAN",
            &theme.police_sans,
            6.6,
            600.0,
            Zone::new(cx_p - 24.0, z_pan.y - 10.0, 48.0, 9.0),
            c_serig,
            densite,
        );
        // Valeur Pan discrète à droite du petit knob (L / C / R)
        let pan_lbl = if d.balance.abs() < 0.03 {
            "C".to_string()
        } else if d.balance < 0.0 {
            format!("L{}", (-d.balance * 100.0).round() as u32)
        } else {
            format!("R{}", (d.balance * 100.0).round() as u32)
        };
        texte(
            toile,
            img,
            rep,
            &pan_lbl,
            &theme.police_mono,
            7.4,
            600.0,
            z_pan.droite() + 6.0,
            cy_p - 4.5,
            if d.balance.abs() > 0.03 || sur(z_pan) { theme.accent } else { c_serig.alpha(0.85) },
            densite,
        );
        geo.barre_balance = z_pan;
        geo.balance_rotatif = true;
    }

    // 6. Grand écran OLED central noir laqué encadré d'un liseré chromé biseauté (Marantz CD 70)
    let y_ecran = z_centre.y + h_bandeau + 2.0;
    let h_ecran = (z_centre.bas() - y_ecran - 10.0).max(58.0);
    let z_ecran = Zone::new(x_ecran, y_ecran, w_ecran, h_ecran);

    cadre_arrondi(
        img,
        rep,
        z_ecran.retrait(-2.2),
        Couleur([0, 0, 0, if clair { 110 } else { 200 }]),
        if clair {
            Couleur([112, 118, 128, 220])
        } else {
            Couleur([186, 194, 208, 200])
        },
        1.4,
        4.5,
    );
    rect_arrondi(
        img,
        rep,
        z_ecran,
        if ft { theme.surface_ecran } else { Couleur([5, 6, 9, 255]) },
        3.0,
    );
    let h_fente = (h_ecran * 0.16).clamp(8.0, 14.0);
    rect_arrondi(
        img,
        rep,
        Zone::new(z_ecran.x + 2.0, z_ecran.y + 2.0, z_ecran.l - 4.0, h_fente),
        Couleur([18, 20, 24, 150]),
        1.5,
    );
    seg_marantz(
        img,
        rep,
        [z_ecran.x + 3.0, z_ecran.y + h_fente + 2.5],
        [z_ecran.droite() - 3.0, z_ecran.y + h_fente + 2.5],
        1.0,
        Couleur([46, 52, 62, 120]),
    );
    seg_marantz(
        img,
        rep,
        [z_ecran.x + 4.0, z_ecran.y + 1.2],
        [z_ecran.droite() - 4.0, z_ecran.y + 1.2],
        1.0,
        Couleur([255, 255, 255, 38]),
    );

    // Contenu de l'écran OLED en VRAIE police matricielle pixel LED 5×7
    geo.zone_ecran_oled = z_ecran;
    let pad_e = 9.0;
    let z_oled_int = Zone::new(
        z_ecran.x + pad_e,
        z_ecran.y + h_fente + 6.0,
        (z_ecran.l - 2.0 * pad_e).max(60.0),
        (z_ecran.h - h_fente - 11.0).max(38.0),
    );
    let c_led_principal = if ft {
        melanger(Couleur([242, 246, 252, 248]), theme.accent, 0.22)
    } else {
        Couleur([232, 238, 246, 245]) // Blanc-glacé OLED fidèle au CD 70
    };
    let c_led_dim = if ft {
        melanger(Couleur([158, 168, 184, 215]), theme.accent, 0.30)
    } else {
        Couleur([146, 158, 174, 210])
    };
    let c_led_accent = if ft {
        theme.accent_vif
    } else {
        melanger(c_led_principal, theme.accent, 0.55)
    };

    // Ligne 1 (pleine largeur OLED) : État (> / ‖ / ■) + Titre en dot-matrix LED
    let prefixe_etat = match d.etat {
        EtatLecture::EnLecture => "> ",
        EtatLecture::EnPause => "‖ ",
        EtatLecture::Arrete => "■ ",
    };
    let titre_affiche = if d.titre.is_empty() {
        "BINAMP CD 70  PRET".to_string()
    } else if !d.artiste.is_empty() && z_oled_int.l >= 230.0 {
        format!("{prefixe_etat}{} - {}", d.titre, d.artiste)
    } else {
        format!("{prefixe_etat}{}", d.titre)
    };
    let pas_titre = if z_oled_int.h >= 72.0 { 1.60 } else { 1.40 };
    peindre_texte_dot_matrix(
        img,
        rep,
        &titre_affiche,
        z_oled_int.x,
        z_oled_int.y,
        pas_titre,
        c_led_principal,
        0.55,
        z_oled_int.l,
    );
    geo.zone_titre = Zone::new(
        z_oled_int.x,
        z_oled_int.y - 2.0,
        z_oled_int.l,
        pas_titre * 8.0 + 3.0,
    );

    // Corps bas de l'écran OLED : décoration matricielle OLED à gauche selon le choix de l'utilisateur
    // (ImageFixe = miniature pochette 16×16 ; Disque / Cassette / LecteurVertical = graphisme OLED dédié ;
    // Aucune / FullTheme = 100 % de la largeur réallouée aux textes et au VU-mètre/onde).
    let y_bas = z_oled_int.y + pas_titre * 7.0 + 5.0;
    let h_bas = (z_oled_int.bas() - y_bas).max(32.0);
    let z_txt_oled =
        if d.decoration.occupe_emplacement_corps() && z_oled_int.l >= 210.0 && h_bas >= 36.0 {
            let cote = h_bas.clamp(38.0, 62.0);
            let z_art = Zone::new(
                z_oled_int.x,
                y_bas + (h_bas - cote) * 0.5,
                cote,
                cote,
            );
            match d.decoration {
                TypeDecoration::ImageFixe => {
                    peindre_miniature_pochette_oled(
                        img,
                        rep,
                        z_art,
                        d.pochette_oled,
                        c_led_accent,
                        c_led_dim,
                    );
                }
                TypeDecoration::Disque => {
                    peindre_disque_oled(
                        img,
                        rep,
                        z_art,
                        disque.angle_rad,
                        d.pochette_oled,
                        c_led_principal,
                        c_led_accent,
                        c_led_dim,
                    );
                }
                TypeDecoration::Cassette => {
                    peindre_cassette_oled(
                        img,
                        rep,
                        z_art,
                        disque.angle_bobine_g,
                        c_led_principal,
                        c_led_accent,
                        c_led_dim,
                    );
                }
                TypeDecoration::LecteurVertical => {
                    peindre_lecteur_vertical_oled(
                        img,
                        rep,
                        z_art,
                        disque.angle_rad,
                        d.etat == EtatLecture::EnLecture,
                        c_led_principal,
                        c_led_accent,
                        c_led_dim,
                    );
                }
                TypeDecoration::CartePerforee => {
                    let etat_cp = EtatCartePerforee {
                        phase: d.temps_anim * 0.72 + disque.angle_rad * 0.14,
                        progression: if d.duree_sec > 0.01 {
                            (d.position_sec / d.duree_sec) as f32
                        } else {
                            0.0
                        },
                        en_lecture: d.etat == EtatLecture::EnLecture,
                        energie: trame.rms_g.max(trame.rms_d),
                        bandes: &trame.bandes,
                        titre: d.titre,
                        format_audio: &d.infos.codec,
                    };
                    let _ = peindre_carte_perforee(
                        img,
                        rep,
                        z_art,
                        &etat_cp,
                        d.style_carte,
                        theme,
                        d.palette_deco,
                        densite,
                    );
                }
                TypeDecoration::Aucune | TypeDecoration::FullTheme => {}
            }
            geo.zone_miniature_oled = z_art;
            let x_d = z_art.droite() + 9.0;
            Zone::new(x_d, y_bas, (z_oled_int.droite() - x_d).max(80.0), h_bas)
        } else {
            Zone::new(z_oled_int.x, y_bas, z_oled_int.l, h_bas)
        };

    // Ligne 2 (haut de la zone droite) : Codec + mode à gauche (si place) et minutage COMPLET à droite
    let y_temps = z_txt_oled.y;
    let sec_affichee = if d.minutage_restant && d.duree_sec > 0.01 {
        (d.duree_sec - d.position_sec).max(0.0)
    } else {
        d.position_sec.max(0.0)
    };
    let signe = if d.minutage_restant && d.duree_sec > 0.01 { "-" } else { "" };
    let str_pos = format!("{signe}{}", formater_duree(sec_affichee));
    let str_dur = formater_duree(d.duree_sec.max(0.0));
    let str_temps = format!("{str_pos} / {str_dur}");

    // Adapter le pas des pixels LED pour que le minutage complet ne soit jamais tronqué
    let pas_max_largeur = (z_txt_oled.l / (str_temps.chars().count().max(10) as f32 * 6.1)).min(1.95);
    let pas_temps = pas_max_largeur.clamp(1.25, 1.95);

    let etiquette_vu = match d.mode_forme_onde {
        ModeFormeOnde::PisteComplete => "PISTE",
        ModeFormeOnde::OndeHorizontale => "ONDE",
        ModeFormeOnde::OndeStereo => "STEREO",
        ModeFormeOnde::Vumetre => "VU",
        ModeFormeOnde::BarresDynamiques => "SPEC",
    };
    let info_flux = if !d.infos.codec.is_empty() && d.infos.frequence_hz > 0 {
        format!("{} {}K", d.infos.codec, d.infos.frequence_hz / 1000)
    } else {
        etiquette_vu.to_string()
    };
    let w_temps = largeur_texte_dot_matrix(&str_temps, pas_temps);
    let x_temps = (z_txt_oled.droite() - w_temps).max(z_txt_oled.x);
    let espace_gauche = x_temps - z_txt_oled.x - 6.0;
    if espace_gauche > 44.0 {
        peindre_texte_dot_matrix(
            img,
            rep,
            &info_flux,
            z_txt_oled.x,
            y_temps + (pas_temps - 1.15).max(0.0) * 3.0,
            1.15,
            c_led_dim,
            0.25,
            espace_gauche,
        );
    }
    peindre_texte_dot_matrix(
        img,
        rep,
        &str_temps,
        x_temps,
        y_temps,
        pas_temps,
        c_led_principal,
        0.70,
        z_txt_oled.l,
    );
    geo.zone_minutage = Zone::new(x_temps - 4.0, y_temps - 2.0, w_temps + 8.0, pas_temps * 7.5 + 4.0);

    // Badge vitesse si != 1.0×
    if (d.vitesse_lecture - 1.0).abs() > 0.02 {
        let vit_txt = format!("{:.2}×", d.vitesse_lecture);
        let z_vit = Zone::new(z_txt_oled.x, y_temps - 2.0, 52.0, 14.0);
        peindre_texte_dot_matrix(
            img,
            rep,
            &vit_txt,
            z_vit.x,
            y_temps + 1.0,
            1.2,
            c_led_accent,
            0.55,
            52.0,
        );
        geo.badge_vitesse = z_vit;
    }

    // Ligne 3 : Afficheur VU-mètre / forme d'onde au choix en pur graphisme matriciel OLED LED
    // (clic droit pour choisir le mode, clic gauche / glisser pour le seek).
    let y_vu = y_temps + pas_temps * 7.0 + 5.0;
    let h_vu = (z_txt_oled.bas() - y_vu).max(16.0);
    let z_vu = Zone::new(z_txt_oled.x, y_vu, z_txt_oled.l, h_vu);
    let prog = if d.duree_sec > 0.01 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    peindre_afficheur_oled_marantz(
        img,
        rep,
        z_vu,
        d.mode_forme_onde,
        forme,
        trame,
        prog,
        c_led_principal,
        c_led_accent,
        c_led_dim,
        sur(z_vu),
    );
    geo.forme_onde = z_vu;

    geo
}

/// Peint la miniature carrée statique de la pochette dans l'écran OLED Hi-Fi sous forme de
/// matrice couleur pixélisée 16×16 (petit écran OLED couleur avec grille inter-pixels).
fn peindre_miniature_pochette_oled(
    img: &mut Image,
    rep: u32,
    z: Zone,
    pixels: Option<&[[u8; 3]; 256]>,
    c_accent: Couleur,
    c_dim: Couleur,
) {
    cadre(
        img,
        rep,
        z,
        Couleur([3, 4, 6, 255]),
        Couleur([54, 62, 74, 210]),
        1.0,
    );
    let inner = z.retrait(2.0);
    let pas = inner.l / 16.0;
    let gap = (pas * 0.18).clamp(0.4, 1.0);
    let cote_px = (pas - gap).max(1.2);

    if let Some(grille) = pixels {
        for gy in 0..16usize {
            let py = inner.y + gy as f32 * pas + gap * 0.5;
            for gx in 0..16usize {
                let px = inner.x + gx as f32 * pas + gap * 0.5;
                let [r, g, b] = grille[gy * 16 + gx];
                rect(
                    img,
                    rep,
                    Zone::new(px, py, cote_px, cote_px),
                    Couleur([r, g, b, 245]),
                );
            }
        }
    } else {
        // Motif pixel-art discret de disque OLED lorsqu'aucune pochette n'est disponible
        for gy in 0..16usize {
            let py = inner.y + gy as f32 * pas + gap * 0.5;
            let dy = gy as f32 - 7.5;
            for gx in 0..16usize {
                let px = inner.x + gx as f32 * pas + gap * 0.5;
                let dx = gx as f32 - 7.5;
                let dist = (dx * dx + dy * dy).sqrt();
                let col = if dist < 2.1 {
                    c_accent
                } else if (dist - 5.6).abs() < 1.15 {
                    c_dim.alpha(0.75)
                } else if dist < 6.8 {
                    Couleur([24, 30, 38, 220])
                } else {
                    Couleur([10, 13, 18, 210])
                };
                rect(img, rep, Zone::new(px, py, cote_px, cote_px), col);
            }
        }
    }
    // Micro reflet de verre en haut de l'écran couleur
    rect(
        img,
        rep,
        Zone::new(inner.x, inner.y, inner.l, (inner.h * 0.14).max(3.0)),
        Couleur([255, 255, 255, 16]),
    );
}

/// Peint la décoration `ImageFixe` dans le corps standard (Classique, Papier, packs) :
/// miniature carrée fixe de la pochette de la piste, intégrée dans un cadre aux codes du thème.
#[allow(clippy::too_many_arguments)]
fn peindre_image_fixe_corps(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    tex_jaquette: Option<toile::Texture>,
    pochette_oled: Option<&[[u8; 3]; 256]>,
    survole: bool,
    densite: f32,
) {
    let bord = if survole { theme.accent } else { theme.bord_fort };
    if theme.style == StyleTheme::Papier {
        ombre_portee_theme(img, rep, theme, z);
    }
    cadre_theme(
        img,
        rep,
        theme,
        z,
        theme.surface_ecran,
        bord,
        if survole { 1.4 } else { 1.0 },
        theme.rayon_bouton.min(10.0),
    );
    let inner = z.retrait(3.0);
    if let Some(tex) = tex_jaquette {
        img.vignette(
            tex,
            Vignette {
                rect: [inner.x, inner.y, inner.l, inner.h],
                uv: [0.0, 0.0, 1.0, 1.0],
                teinte: Couleur([255, 255, 255, 255]),
                repere: rep,
                lecture: Lecture::Image as u32,
            },
        );
        // Fin cadre intérieur de finition
        cadre(img, rep, inner, Couleur::TRANSPARENT, theme.bord.alpha(0.65), 1.0);
    } else if let Some(grille) = pochette_oled {
        peindre_miniature_pochette_oled(img, rep, inner, Some(grille), theme.accent, theme.texte_discret);
    } else {
        // Repli sobre intégré au thème lorsque la piste n'a pas de pochette
        let c = inner.centre();
        let r_ext = inner.l.min(inner.h) * 0.34;
        img.disque(
            toile::Disque::plein(c, r_ext, theme.surface_haute, rep),
            toile::Melange::Normal,
        );
        img.disque(
            toile::Disque::plein(c, r_ext * 0.36, theme.accent.alpha(0.85), rep),
            toile::Melange::Normal,
        );
        img.disque(
            toile::Disque::plein(c, r_ext * 0.14, theme.surface_ecran, rep),
            toile::Melange::Normal,
        );
        texte_centre(
            toile,
            img,
            rep,
            "POCHETTE",
            &theme.police_mono,
            7.6,
            600.0,
            Zone::new(inner.x, inner.bas() - 14.0, inner.l, 12.0),
            theme.texte_discret,
            densite,
        );
    }
}

/// Peint un disque CD / vinyle OLED matriciel 16×16 animé (sillons, reflet rotatif, étiquette centrale).
#[allow(clippy::too_many_arguments)]
fn peindre_disque_oled(
    img: &mut Image,
    rep: u32,
    z: Zone,
    angle: f32,
    pochette: Option<&[[u8; 3]; 256]>,
    c_blanc: Couleur,
    c_accent: Couleur,
    c_dim: Couleur,
) {
    cadre(
        img,
        rep,
        z,
        Couleur([3, 4, 6, 255]),
        Couleur([54, 62, 74, 210]),
        1.0,
    );
    let inner = z.retrait(2.0);
    let pas = inner.l / 16.0;
    let gap = (pas * 0.18).clamp(0.4, 1.0);
    let cote_px = (pas - gap).max(1.2);
    let c_etiquette = pochette
        .map(|g| {
            let [r, gr, b] = g[8 * 16 + 8];
            Couleur([r.max(70), gr.max(70), b.max(70), 245])
        })
        .unwrap_or(c_accent);
    let ca = angle.cos();
    let sa = angle.sin();

    for gy in 0..16usize {
        let py = inner.y + gy as f32 * pas + gap * 0.5;
        let dy = gy as f32 - 7.5;
        for gx in 0..16usize {
            let px = inner.x + gx as f32 * pas + gap * 0.5;
            let dx = gx as f32 - 7.5;
            let dist = (dx * dx + dy * dy).sqrt();
            let col = if dist > 7.4 {
                Couleur([8, 10, 14, 210])
            } else if dist < 1.15 {
                // Moyeu central percé
                Couleur([4, 5, 8, 255])
            } else if dist < 2.95 {
                // Étiquette centrale colorée avec repère tournant
                let proj = dx * ca + dy * sa;
                if proj > 1.35 {
                    c_blanc
                } else {
                    c_etiquette
                }
            } else if dist > 6.65 {
                // Tranche lumineuse extérieure du CD
                c_dim.alpha(0.85)
            } else {
                // Sillons + double faisceau spéculaire tournant façon CD
                let a_px = dy.atan2(dx) - angle;
                let reflet = a_px.cos().abs().powf(6.0);
                let sillon = if ((dist * 1.8).floor() as i32) % 2 == 0 {
                    0.85
                } else {
                    0.55
                };
                if reflet > 0.52 {
                    melanger(c_accent, c_blanc, (reflet - 0.52) * 1.9)
                } else {
                    melanger(Couleur([22, 27, 36, 235]), c_dim, sillon * 0.42)
                }
            };
            rect(img, rep, Zone::new(px, py, cote_px, cote_px), col);
        }
    }
}

/// Peint une cassette audio OLED matricielle 16×16 animée (coque, étiquette, deux bobines qui tournent).
fn peindre_cassette_oled(
    img: &mut Image,
    rep: u32,
    z: Zone,
    angle: f32,
    c_blanc: Couleur,
    c_accent: Couleur,
    c_dim: Couleur,
) {
    cadre(
        img,
        rep,
        z,
        Couleur([3, 4, 6, 255]),
        Couleur([54, 62, 74, 210]),
        1.0,
    );
    let inner = z.retrait(2.0);
    let pas = inner.l / 16.0;
    let gap = (pas * 0.18).clamp(0.4, 1.0);
    let cote_px = (pas - gap).max(1.2);
    // Position angulaire des dents sur les 2 bobines (4 états nets)
    let phase = ((angle * 2.0).rem_euclid(std::f32::consts::TAU) / (std::f32::consts::FRAC_PI_2)) as usize;

    for gy in 0..16usize {
        let py = inner.y + gy as f32 * pas + gap * 0.5;
        for gx in 0..16usize {
            let px = inner.x + gx as f32 * pas + gap * 0.5;
            let dans_boitier = (2..=13).contains(&gy) && (1..=14).contains(&gx);
            let col = if !dans_boitier {
                Couleur([8, 10, 14, 210])
            } else if gy == 2 || gy == 13 || gx == 1 || gx == 14 {
                // Bordure de la coque cassette
                c_dim.alpha(0.92)
            } else if gy == 3 || gy == 4 {
                // Bandeau d'étiquette coloré en haut de la cassette
                if gx >= 3 && gx <= 12 {
                    c_accent
                } else {
                    Couleur([28, 34, 44, 235])
                }
            } else if gy >= 11 {
                // Trapèze inférieur de passage de bande magnétique
                if gx >= 4 && gx <= 11 {
                    if gy == 12 && (gx == 5 || gx == 10) {
                        c_blanc.alpha(0.85)
                    } else {
                        Couleur([14, 18, 24, 240])
                    }
                } else {
                    Couleur([30, 36, 46, 235])
                }
            } else if (6..=9).contains(&gy) && (3..=12).contains(&gx) {
                // Fenêtre transparente avec 2 bobines tournantes aux centres (4.5, 7.5) et (10.5, 7.5)
                let d_g = ((gx as f32 - 4.5).powi(2) + (gy as f32 - 7.5).powi(2)).sqrt();
                let d_d = ((gx as f32 - 10.5).powi(2) + (gy as f32 - 7.5).powi(2)).sqrt();
                let est_dent = |cx: f32, cy: f32, ph: usize| -> bool {
                    let dx = gx as f32 - cx;
                    let dy = gy as f32 - cy;
                    match ph % 2 {
                        0 => dx.abs() < 0.7 || dy.abs() < 0.7,
                        _ => (dx - dy).abs() < 0.8 || (dx + dy).abs() < 0.8,
                    }
                };
                if d_g < 1.9 {
                    if est_dent(4.5, 7.5, phase) { c_blanc } else { c_accent }
                } else if d_d < 1.9 {
                    if est_dent(10.5, 7.5, phase + 1) { c_blanc } else { c_accent }
                } else if (gx == 7 || gx == 8) && (gy == 7 || gy == 8) {
                    // Bande visible entre les 2 bobines
                    c_dim.alpha(0.55)
                } else {
                    Couleur([9, 12, 17, 245])
                }
            } else {
                Couleur([26, 32, 42, 235])
            };
            rect(img, rep, Zone::new(px, py, cote_px, cote_px), col);
        }
    }
}

/// Peint un lecteur CD vertical OLED matriciel 16×16 animé (châssis vertical, plateau supérieur, bras laser).
#[allow(clippy::too_many_arguments)]
fn peindre_lecteur_vertical_oled(
    img: &mut Image,
    rep: u32,
    z: Zone,
    angle: f32,
    en_lecture: bool,
    c_blanc: Couleur,
    c_accent: Couleur,
    c_dim: Couleur,
) {
    cadre(
        img,
        rep,
        z,
        Couleur([3, 4, 6, 255]),
        Couleur([54, 62, 74, 210]),
        1.0,
    );
    let inner = z.retrait(2.0);
    let pas = inner.l / 16.0;
    let gap = (pas * 0.18).clamp(0.4, 1.0);
    let cote_px = (pas - gap).max(1.2);
    let ca = angle.cos();
    let sa = angle.sin();

    for gy in 0..16usize {
        let py = inner.y + gy as f32 * pas + gap * 0.5;
        for gx in 0..16usize {
            let px = inner.x + gx as f32 * pas + gap * 0.5;
            let dans_chassis = (3..=12).contains(&gx) && (1..=14).contains(&gy);
            let dx = gx as f32 - 7.5;
            let dy = gy as f32 - 6.0;
            let dist = (dx * dx + dy * dy).sqrt();

            let col = if !dans_chassis {
                Couleur([8, 10, 14, 210])
            } else if gx == 3 || gx == 12 || gy == 1 || gy == 14 {
                // Cadre aluminium vertical fin
                c_dim.alpha(0.90)
            } else if gy == 12 && (5..=10).contains(&gx) {
                // Socle / fente inférieure avec témoin LED d'état
                if gx == 10 && en_lecture {
                    c_accent
                } else {
                    Couleur([14, 18, 25, 240])
                }
            } else if gx == 11 && (6..=11).contains(&gy) {
                // Bras / glissière verticale lumineuse sur la tranche droite
                if gy == 7 { c_blanc } else { c_accent.alpha(0.85) }
            } else if dist < 4.3 {
                // Disque suspendu dans le lecteur vertical
                if dist < 1.0 {
                    Couleur([6, 8, 12, 255])
                } else if dist < 2.0 {
                    c_accent
                } else {
                    let proj = (dx * ca + dy * sa) / dist.max(0.1);
                    if proj > 0.55 {
                        c_blanc
                    } else {
                        melanger(Couleur([34, 40, 52, 235]), c_dim, 0.50)
                    }
                }
            } else {
                Couleur([20, 25, 34, 235])
            };
            rect(img, rep, Zone::new(px, py, cote_px, cote_px), col);
        }
    }
}

/// Peint l'afficheur VU-mètre / forme d'onde au choix dans l'écran OLED Hi-Fi, en conservant
/// strictement l'esthétique matricielle pixel LED (blocs discrets, crêtes blanc-glacé, piste seek).
#[allow(clippy::too_many_arguments)]
fn peindre_afficheur_oled_marantz(
    img: &mut Image,
    rep: u32,
    z: Zone,
    mode: ModeFormeOnde,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    prog: f32,
    c_blanc: Couleur,
    c_accent: Couleur,
    c_dim: Couleur,
    survole: bool,
) {
    let c_eteint = Couleur([24, 30, 38, 190]);
    let c_vert_oled = Couleur([86, 224, 152, 240]);
    let c_rouge_oled = Couleur([244, 84, 78, 245]);

    // Réserver 4 px en bas pour la fine piste de progression LED (sauf en mode PisteComplete qui l'intègre)
    let h_piste = if mode == ModeFormeOnde::PisteComplete { 0.0 } else { 4.5 };
    let z_visu = Zone::new(z.x, z.y, z.l, (z.h - h_piste - if h_piste > 0.0 { 2.0 } else { 0.0 }).max(10.0));

    match mode {
        ModeFormeOnde::PisteComplete => {
            let nb_col = ((z_visu.l / 4.2).floor() as usize).clamp(24, 96);
            let pas_x = z_visu.l / nb_col as f32;
            let l_px = (pas_x - 1.3).max(1.5);
            let nb_rangees = ((z_visu.h / 3.4).floor() as usize).clamp(4, 10);
            let pas_y = z_visu.h / nb_rangees as f32;
            let h_px = (pas_y - 1.0).max(1.3);
            let col_tete = (prog * nb_col as f32).round() as usize;
            let mid = nb_rangees as f32 * 0.5;

            for c in 0..nb_col {
                let amp = if !forme.pics.is_empty() {
                    let idx = (c * forme.pics.len()) / nb_col.max(1);
                    forme.pics.get(idx).copied().unwrap_or(0.2).clamp(0.08, 1.0)
                } else {
                    0.18 + 0.12 * ((c as f32 * 0.45).sin().abs())
                };
                let demi = (amp * mid).max(0.6);
                let est_tete = c == col_tete && prog > 0.002;
                let lu = c < col_tete;
                let x = z_visu.x + c as f32 * pas_x;
                for r in 0..nb_rangees {
                    let d_mid = ((r as f32 + 0.5) - mid).abs();
                    let allume = d_mid <= demi || est_tete;
                    let col = if est_tete {
                        c_blanc
                    } else if allume {
                        if lu { c_accent } else { c_dim.alpha(0.65) }
                    } else {
                        c_eteint.alpha(0.45)
                    };
                    rect(img, rep, Zone::new(x, z_visu.y + r as f32 * pas_y, l_px, h_px), col);
                }
            }
        }
        ModeFormeOnde::Vumetre => {
            // Double VU-mètre stéréo L / R en segments LED OLED classiques (vert -> accent -> rouge + peak hold)
            let w_lbl = 12.0;
            let x_bar = z_visu.x + w_lbl;
            let w_bar = (z_visu.l - w_lbl).max(40.0);
            let gap_lr = 3.0;
            let h_bar = ((z_visu.h - gap_lr) * 0.5).max(4.0);
            let nb_seg = ((w_bar / 5.2).floor() as usize).clamp(18, 64);
            let pas_s = w_bar / nb_seg as f32;
            let l_s = (pas_s - 1.5).max(1.8);

            let canaux = [
                ("L", trame.rms_g.clamp(0.0, 1.0), trame.crete_g.clamp(0.0, 1.0)),
                ("R", trame.rms_d.clamp(0.0, 1.0), trame.crete_d.clamp(0.0, 1.0)),
            ];
            for (ci, (lbl, rms, crete)) in canaux.into_iter().enumerate() {
                let y = z_visu.y + ci as f32 * (h_bar + gap_lr);
                peindre_texte_dot_matrix(
                    img,
                    rep,
                    lbl,
                    z_visu.x,
                    y + (h_bar - 6.0).max(0.0) * 0.5,
                    1.0,
                    c_dim,
                    0.2,
                    w_lbl,
                );
                let n_rms = (rms * nb_seg as f32).round() as usize;
                let idx_peak = ((crete * nb_seg as f32).round() as usize).min(nb_seg.saturating_sub(1));
                for s in 0..nb_seg {
                    let frac = s as f32 / nb_seg.max(1) as f32;
                    let est_peak = crete > 0.03 && s == idx_peak;
                    let col = if est_peak {
                        c_blanc
                    } else if s < n_rms {
                        if frac > 0.86 {
                            c_rouge_oled
                        } else if frac > 0.65 {
                            c_accent
                        } else {
                            c_vert_oled
                        }
                    } else {
                        c_eteint
                    };
                    rect(img, rep, Zone::new(x_bar + s as f32 * pas_s, y, l_s, h_bar), col);
                }
            }
        }
        ModeFormeOnde::BarresDynamiques => {
            // Analyseur de spectre en colonnes de briques LED OLED + pics tombants blanc-glacé
            let nb_col = ((z_visu.l / 6.5).floor() as usize).clamp(16, 48);
            let pas_x = z_visu.l / nb_col as f32;
            let l_b = (pas_x - 1.8).max(2.2);
            let nb_etages = ((z_visu.h / 3.4).floor() as usize).clamp(5, 10);
            let pas_y = z_visu.h / nb_etages as f32;
            let h_b = (pas_y - 1.1).max(1.4);

            for c in 0..nb_col {
                let idx = (c * trame.bandes.len()) / nb_col.max(1);
                let val = trame.bandes.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                let pic = trame.pics.get(idx).copied().unwrap_or(val).clamp(0.0, 1.0);
                let h_val = (val * nb_etages as f32).round() as usize;
                let h_pic = ((pic * nb_etages as f32).round() as usize).min(nb_etages);
                let x = z_visu.x + c as f32 * pas_x;
                for e in 0..nb_etages {
                    let y = z_visu.bas() - (e + 1) as f32 * pas_y;
                    let frac = e as f32 / nb_etages.max(1) as f32;
                    let col = if h_pic > 0 && e + 1 == h_pic && pic > 0.05 {
                        c_blanc
                    } else if e < h_val {
                        if frac > 0.80 {
                            c_rouge_oled
                        } else if frac > 0.55 {
                            c_accent
                        } else {
                            c_vert_oled
                        }
                    } else {
                        c_eteint.alpha(0.55)
                    };
                    rect(img, rep, Zone::new(x, y, l_b, h_b), col);
                }
            }
        }
        ModeFormeOnde::OndeHorizontale => {
            // Oscilloscope matriciel fin LED OLED avec gain adaptatif doux et liaison verticale continue
            let nb_col = ((z_visu.l / 2.2).floor() as usize).clamp(48, 160);
            let pas_x = z_visu.l / nb_col as f32;
            let l_px = (pas_x - 0.7).clamp(1.15, 1.8);
            let h_px = 1.45_f32;
            let mid_y = z_visu.y + z_visu.h * 0.5;
            let amp = (z_visu.h * 0.45).max(3.0);

            // Ligne médiane très discrète
            rect(img, rep, Zone::new(z_visu.x, mid_y - 0.5, z_visu.l, 1.0), c_eteint);

            let n_osc = trame.oscillo_g.len().max(2);
            let mut y_prec: Option<f32> = None;
            for c in 0..nb_col {
                let f = c as f32 * (n_osc - 1) as f32 / (nb_col - 1).max(1) as f32;
                let i0 = (f.floor() as usize).min(n_osc - 1);
                let i1 = (i0 + 1).min(n_osc - 1);
                let fr = f - i0 as f32;
                let g = trame.oscillo_g[i0] + (trame.oscillo_g[i1] - trame.oscillo_g[i0]) * fr;
                let d = trame.oscillo_d[i0] + (trame.oscillo_d[i1] - trame.oscillo_d[i0]) * fr;
                let v = courbe_dynamique_onde(0.5 * (g + d));
                let py = (mid_y - v * amp).clamp(z_visu.y + 0.5, z_visu.bas() - h_px - 0.5);
                let x = z_visu.x + c as f32 * pas_x;
                if let Some(yp) = y_prec {
                    let y_min = yp.min(py);
                    let y_max = yp.max(py);
                    if y_max - y_min > h_px {
                        rect(
                            img,
                            rep,
                            Zone::new(x, y_min, l_px, (y_max - y_min).max(h_px)),
                            c_accent.alpha(0.75),
                        );
                    }
                }
                rect(img, rep, Zone::new(x, py, l_px, h_px), c_blanc);
                y_prec = Some(py);
            }
        }
        ModeFormeOnde::OndeStereo => {
            // Double oscilloscope stéréo L / R fin en micro-pixels LED OLED + gain adaptatif doux
            let gap_lr = 2.0;
            let h_demi = ((z_visu.h - gap_lr) * 0.5).max(5.0);
            let nb_col = ((z_visu.l / 2.4).floor() as usize).clamp(44, 150);
            let pas_x = z_visu.l / nb_col as f32;
            let l_px = (pas_x - 0.7).clamp(1.15, 1.75);
            let h_px = 1.35_f32;
            let n_osc = trame.oscillo_g.len().max(2);

            for (ci, (buf, col)) in [(&trame.oscillo_g, c_accent), (&trame.oscillo_d, c_blanc)]
                .into_iter()
                .enumerate()
            {
                let y0 = z_visu.y + ci as f32 * (h_demi + gap_lr);
                let ym = y0 + h_demi * 0.5;
                let amp = (h_demi * 0.44).max(2.0);
                rect(img, rep, Zone::new(z_visu.x, ym - 0.5, z_visu.l, 1.0), c_eteint);
                let mut y_prec: Option<f32> = None;
                for c in 0..nb_col {
                    let f = c as f32 * (n_osc - 1) as f32 / (nb_col - 1).max(1) as f32;
                    let i0 = (f.floor() as usize).min(n_osc - 1);
                    let i1 = (i0 + 1).min(n_osc - 1);
                    let fr = f - i0 as f32;
                    let v = courbe_dynamique_onde(buf[i0] + (buf[i1] - buf[i0]) * fr);
                    let py = (ym - v * amp - h_px * 0.5).clamp(y0, y0 + h_demi - h_px);
                    let x = z_visu.x + c as f32 * pas_x;
                    if let Some(yp) = y_prec {
                        let y_min = yp.min(py);
                        let y_max = yp.max(py);
                        if y_max - y_min > h_px {
                            rect(
                                img,
                                rep,
                                Zone::new(x, y_min, l_px, (y_max - y_min).max(h_px)),
                                col.alpha(0.65),
                            );
                        }
                    }
                    rect(img, rep, Zone::new(x, py, l_px, h_px), col);
                    y_prec = Some(py);
                }
            }
        }
    }

    // Fine piste de progression LED en bas pour les modes temps réel (cliquable / glissable)
    if h_piste > 0.0 {
        let z_p = Zone::new(z.x, z.bas() - h_piste, z.l, h_piste);
        let nb_seg = ((z_p.l / 5.0).floor() as usize).clamp(18, 84);
        let pas_s = z_p.l / nb_seg as f32;
        let l_s = (pas_s - 1.4).max(1.5);
        let actifs = (prog * nb_seg as f32).round() as usize;
        for i in 0..nb_seg {
            let col = if i == actifs && prog > 0.002 {
                c_blanc
            } else if i < actifs {
                c_accent
            } else {
                c_eteint
            };
            rect(img, rep, Zone::new(z_p.x + i as f32 * pas_s, z_p.y + 1.0, l_s, 2.5), col);
        }
    }

    if survole {
        cadre(img, rep, z.retrait(-1.0), Couleur::TRANSPARENT, c_accent.alpha(0.45), 1.0);
    }
}

/// Peint le panneau Transport du thème **Kinétik** (Okazz × cubisme utilitaire) :
/// - **Noyau concentrique AU CENTRE** : décoration centrée (collage Okazz rotatif / cassette / lecteur vertical /
///   image fixe) entourée de la **forme d'onde concentrique 360°** puis des **sliders circulaires concentriques
///   Volume (arc gauche) et Pan (arc droit)**.
/// - **Flancs extrêmes gauche & droite** : **VU-mètres isométriques Okazz** (briques 3D rebondissantes).
/// - **Gros logos stylisés SANS conteneur** intégrés au décor (`Play/Pause`, `Précédent`, `Suivant`, `Stop`,
///   `Ouvrir`, `Aléatoire`, `Répéter`, `Infos`, `Muet`).
/// - **Interface grouillante de petits détails vivants** : conduits coudés à billes circulantes, petits leviers
///   oscillants, cubes isométriques 3D animés, roues-croix tournantes et rails-navettes.
#[allow(clippy::too_many_arguments)]
fn peindre_transport_kinetik(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    ecran_mat: Mat4,
    theme: &ThemeBinamp,
    z: Zone,
    d: &DonneesTransport<'_>,
    disque: &EtatDisque,
    forme: &FormeOndePiste,
    trame: &TrameAnalyse,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieTransport {
    let mut geo = GeometrieTransport {
        zone_corps: z,
        ..Default::default()
    };
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let en_lecture = d.etat == EtatLecture::EnLecture;
    let k_anim = facteur_animation_budget(theme.budget);
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    // 1. Fond de façade Kinétik + géométrie d'atelier Okazz
    peindre_carte_kinetik(
        img,
        rep,
        theme,
        z,
        if theme.full_theme_actif() {
            theme.surface.alpha(0.76)
        } else {
            theme.surface
        },
        theme.rayon_panneau,
        4.0,
    );
    peindre_fond_kinetik(img, rep, theme, z, d.temps_anim, trame, en_lecture);

    let tout = z.retrait(10.0);
    if tout.l < 240.0 || tout.h < 120.0 {
        return geo;
    }

    // 2. Géométrie du SYSTÈME CONCENTRIQUE CENTRAL
    let w_vu = if tout.l >= 560.0 { 26.0 } else { 0.0 };
    let z_utile = Zone::new(tout.x + w_vu + if w_vu > 0.0 { 6.0 } else { 0.0 }, tout.y, (tout.l - 2.0 * (w_vu + if w_vu > 0.0 { 6.0 } else { 0.0 })).max(200.0), tout.h);

    let cx_c = z_utile.x + z_utile.l * 0.5;
    let cy_c = z_utile.y + z_utile.h * 0.51;
    let r_tot = (z_utile.h * 0.455).min(z_utile.l * 0.22).clamp(62.0, 96.0);
    let r_deco = r_tot * 0.44;
    let r_onde_int = r_tot * 0.48;
    let r_onde_ext = r_tot * 0.74;
    let r_ctl_int = r_tot * 0.80;
    let r_ctl_ext = r_tot * 0.98;

    // 3. MICRO-MÉCANISMES GROUILLANTS OKAZZ EN ARRIÈRE-PLAN (conduits à billes, leviers, roues, cubes iso, navettes)
    let x_aile_g_fin = (cx_c - r_tot - 14.0).max(z_utile.x + 70.0);
    let x_aile_d_deb = (cx_c + r_tot + 14.0).min(z_utile.droite() - 70.0);
    let w_aile_g = (x_aile_g_fin - z_utile.x).max(40.0);
    let w_aile_d = (z_utile.droite() - x_aile_d_deb).max(40.0);
    let vit_bille = if en_lecture { 0.36 } else { 0.14 } * k_anim;

    // Conduits coudés à billes reliant les deux ailes au système concentrique central
    peindre_conduit_a_billes(
        img,
        rep,
        theme,
        &[
            [z_utile.x + 8.0, z_utile.y + 42.0],
            [z_utile.x + w_aile_g * 0.52, z_utile.y + 42.0],
            [z_utile.x + w_aile_g * 0.68, cy_c - r_tot * 0.58],
            [cx_c - r_tot * 0.84, cy_c - r_tot * 0.58],
        ],
        if theme.budget == BudgetGraphique::Sobre { 1 } else { 2 },
        vit_bille,
        d.temps_anim,
        0.0,
        pal[0],
    );
    peindre_conduit_a_billes(
        img,
        rep,
        theme,
        &[
            [cx_c + r_tot * 0.84, cy_c - r_tot * 0.54],
            [x_aile_d_deb + w_aile_d * 0.34, cy_c - r_tot * 0.54],
            [x_aile_d_deb + w_aile_d * 0.50, z_utile.y + 42.0],
            [z_utile.droite() - 8.0, z_utile.y + 42.0],
        ],
        if theme.budget == BudgetGraphique::Sobre { 1 } else { 2 },
        vit_bille * 1.15,
        d.temps_anim,
        0.42,
        pal[3],
    );
    peindre_conduit_a_billes(
        img,
        rep,
        theme,
        &[
            [z_utile.x + 12.0, z_utile.bas() - 14.0],
            [x_aile_g_fin - 22.0, z_utile.bas() - 14.0],
            [cx_c - r_tot * 0.62, cy_c + r_tot * 0.78],
        ],
        1,
        vit_bille * 0.9,
        d.temps_anim,
        0.25,
        pal[2],
    );
    peindre_conduit_a_billes(
        img,
        rep,
        theme,
        &[
            [cx_c + r_tot * 0.62, cy_c + r_tot * 0.78],
            [x_aile_d_deb + 22.0, z_utile.bas() - 14.0],
            [z_utile.droite() - 12.0, z_utile.bas() - 14.0],
        ],
        1,
        vit_bille * 1.05,
        d.temps_anim,
        0.67,
        pal[1],
    );

    // Petits leviers oscillants, roues-croix, cubes isométriques mouvants et rails-navettes
    if w_aile_g >= 115.0 {
        peindre_levier_anime(
            img,
            rep,
            theme,
            [z_utile.x + 22.0, z_utile.bas() - 26.0],
            18.0,
            -std::f32::consts::FRAC_PI_2 + 0.35,
            0.48,
            d.temps_anim,
            0.2,
            pal[1],
        );
        peindre_roue_okazz(
            img,
            rep,
            theme,
            [x_aile_g_fin - 14.0, z_utile.y + 18.0],
            10.5,
            d.temps_anim * if en_lecture { 1.4 } else { 0.4 } * k_anim,
            pal[2],
        );
        let dy_iso = (d.temps_anim * 2.3 * k_anim).sin() * 3.5;
        peindre_cube_iso(
            img,
            rep,
            theme,
            [z_utile.x + 18.0, cy_c - 6.0 + dy_iso],
            9.5,
            9.5,
            pal[0],
            melanger(pal[0], Couleur([14, 14, 20, 255]), 0.25),
            pal[3],
        );
    }
    if w_aile_d >= 115.0 {
        peindre_levier_anime(
            img,
            rep,
            theme,
            [z_utile.droite() - 22.0, z_utile.bas() - 26.0],
            18.0,
            -std::f32::consts::FRAC_PI_2 - 0.35,
            0.48,
            d.temps_anim,
            1.7,
            pal[3],
        );
        peindre_roue_okazz(
            img,
            rep,
            theme,
            [x_aile_d_deb + 14.0, z_utile.y + 18.0],
            10.5,
            -d.temps_anim * if en_lecture { 1.25 } else { 0.35 } * k_anim,
            pal[0],
        );
        // Pile de deux petits cubes isométriques respirants en bordure droite
        let dy1 = (d.temps_anim * 2.5 * k_anim + 0.8).sin() * 3.0;
        let dy2 = (d.temps_anim * 2.5 * k_anim + 2.1).sin() * 3.0;
        peindre_cube_iso(
            img,
            rep,
            theme,
            [z_utile.droite() - 18.0, cy_c + 10.0 + dy1],
            9.0,
            8.0,
            pal[2],
            melanger(pal[2], Couleur([14, 14, 20, 255]), 0.28),
            pal[0],
        );
        peindre_cube_iso(
            img,
            rep,
            theme,
            [z_utile.droite() - 18.0, cy_c - 7.0 + dy2],
            7.5,
            7.0,
            pal[1],
            melanger(pal[1], Couleur([14, 14, 20, 255]), 0.28),
            pal[3],
        );
        // Petit rail-navette sous le minutage
        peindre_navette_okazz(
            img,
            rep,
            theme,
            [x_aile_d_deb + 30.0, z_utile.y + 52.0],
            [z_utile.droite() - 16.0, z_utile.y + 52.0],
            d.temps_anim,
            0.5,
            pal[2],
        );
    }

    // 4. VU-MÈTRES ISOMÉTRIQUES OKAZZ sur les flancs gauche & droite
    if w_vu > 0.0 {
        let z_vu_g = Zone::new(tout.x, tout.y + 4.0, w_vu, tout.h - 8.0);
        let z_vu_d = Zone::new(tout.droite() - w_vu, tout.y + 4.0, w_vu, tout.h - 8.0);
        peindre_vumetre_okazz(img, rep, theme, z_vu_g, trame.rms_g, &trame.bandes, d.temps_anim, en_lecture, false);
        peindre_vumetre_okazz(img, rep, theme, z_vu_d, trame.rms_d, &trame.bandes, d.temps_anim, en_lecture, true);
    }

    // 5. ANNEAU 1 — FORME D'ONDE CONCENTRIQUE 360° autour du centre
    let prog = if d.duree_sec > 0.01 {
        (d.position_sec / d.duree_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let a_onde = peindre_onde_concentrique_kinetik(
        img,
        rep,
        theme,
        [cx_c, cy_c],
        r_onde_int,
        r_onde_ext,
        &forme.pics,
        trame,
        prog,
        en_lecture,
        survol,
        d.temps_anim,
    );
    geo.anneau_onde = Some(a_onde);
    geo.forme_onde = Zone::new(cx_c - r_onde_ext, cy_c - r_onde_ext, r_onde_ext * 2.0, r_onde_ext * 2.0);

    // 6. ANNEAU 2 — SLIDERS CIRCULAIRES CONCENTRIQUES VOLUME (gauche) & PAN (droit)
    let a_vol = AnneauCirculaire {
        centre: [cx_c, cy_c],
        rayon_int: r_ctl_int,
        rayon_ext: r_ctl_ext,
        angle_debut: 128.0_f32.to_radians(),
        angle_span: 104.0_f32.to_radians(),
    };
    let vol_eff = if d.muet { 0.0 } else { d.volume.clamp(0.0, 1.0) };
    let vol_lbl = if d.muet {
        "MUET".to_string()
    } else {
        format!("{}%", (vol_eff * 100.0).round() as u32)
    };
    peindre_slider_circulaire_kinetik(
        toile,
        img,
        rep,
        theme,
        a_vol,
        vol_eff,
        false,
        "VOL",
        &vol_lbl,
        pal[0],
        !d.muet,
        survol,
        densite,
    );
    geo.anneau_volume = Some(a_vol);
    geo.barre_volume = Zone::new(cx_c - r_ctl_ext, cy_c - r_ctl_ext, r_ctl_ext, r_ctl_ext * 2.0);

    let a_pan = AnneauCirculaire {
        centre: [cx_c, cy_c],
        rayon_int: r_ctl_int,
        rayon_ext: r_ctl_ext,
        angle_debut: 52.0_f32.to_radians(),
        angle_span: -104.0_f32.to_radians(),
    };
    let pan_norm = ((d.balance + 1.0) * 0.5).clamp(0.0, 1.0);
    let pan_lbl = if d.balance.abs() < 0.03 {
        "C".to_string()
    } else if d.balance < 0.0 {
        format!("L{}", (-d.balance * 100.0).round() as u32)
    } else {
        format!("R{}", (d.balance * 100.0).round() as u32)
    };
    peindre_slider_circulaire_kinetik(
        toile,
        img,
        rep,
        theme,
        a_pan,
        pan_norm,
        true,
        "PAN",
        &pan_lbl,
        pal[3],
        true,
        survol,
        densite,
    );
    geo.anneau_balance = Some(a_pan);
    geo.barre_balance = Zone::new(cx_c, cy_c - r_ctl_ext, r_ctl_ext, r_ctl_ext * 2.0);

    // 7. DÉCORATION AU CENTRE EXACT DU SYSTÈME CONCENTRIQUE
    let z_noyau = Zone::new(cx_c - r_deco, cy_c - r_deco, r_deco * 2.0, r_deco * 2.0);
    geo.zone_cassette = z_noyau;
    match d.decoration {
        TypeDecoration::Disque => {
            peindre_collage_deco_kinetik(
                img,
                rep,
                theme,
                z_noyau,
                disque.angle_rad,
                d.options_disque.texture_pochette,
                trame,
                en_lecture,
                sur(z_noyau),
                d.temps_anim,
            );
            geo.disque = GeometrieDisque {
                centre: [cx_c, cy_c],
                rayon: r_deco,
            };
        }
        TypeDecoration::ImageFixe => {
            peindre_image_fixe_corps(
                toile,
                img,
                rep,
                theme,
                z_noyau.retrait(2.0),
                d.options_disque.texture_jaquette,
                d.pochette_oled,
                sur(z_noyau),
                densite,
            );
        }
        TypeDecoration::Cassette => {
            let w_cas = (r_deco * 2.05).max(74.0);
            let h_cas = (w_cas / 1.56).min(r_deco * 1.55);
            let z_cas = Zone::new(cx_c - w_cas * 0.5, cy_c - h_cas * 0.5, w_cas, h_cas);
            let badge = if !d.infos.codec.is_empty() { d.infos.codec.as_str() } else { "C-90" };
            let gc = peindre_cassette(
                toile,
                img,
                rep,
                theme,
                z_cas,
                disque,
                d.style_cassette,
                prog,
                d.titre,
                d.artiste,
                badge,
                d.options_disque.texture_jaquette,
                d.palette_deco,
                survol,
                densite,
            );
            geo.zone_cassette = gc.boite;
            geo.disque = gc.bobine_gauche;
            geo.disque_secondaire = Some(gc.bobine_droite);
        }
        TypeDecoration::LecteurVertical => {
            let gl = peindre_lecteur_vertical(
                toile,
                img,
                rep,
                ecran_mat,
                theme,
                z_noyau,
                disque,
                d.style_lecteur_vertical,
                &d.options_disque,
                d.palette_deco,
                en_lecture,
                survol,
                densite,
            );
            geo.zone_cassette = gl.boite;
            geo.disque = gl.disque;
        }
        TypeDecoration::CartePerforee => {
            let etat_cp = EtatCartePerforee {
                phase: d.temps_anim * 0.72 + disque.angle_rad * 0.14,
                progression: prog,
                en_lecture,
                energie: trame.rms_g.max(trame.rms_d),
                bandes: &trame.bandes,
                titre: d.titre,
                format_audio: &d.infos.codec,
            };
            let gcp = peindre_carte_perforee(
                img,
                rep,
                z_noyau,
                &etat_cp,
                d.style_carte,
                theme,
                d.palette_deco,
                densite,
            );
            geo.zone_cassette = gcp.cadre;
        }
        TypeDecoration::Aucune | TypeDecoration::FullTheme => {
            // Cœur cinétique minimaliste pulsant lorsque aucune platine dédiée n'est affichée
            let pulse = 1.0 + if en_lecture { trame.rms_g.max(trame.rms_d) * 0.14 * k_anim } else { 0.0 };
            let r_hub = r_deco * 0.52 * pulse;
            img.disque(toile::Disque::plein([cx_c, cy_c], r_hub + 2.0, c_encre, rep), toile::Melange::Normal);
            img.disque(toile::Disque::plein([cx_c, cy_c], r_hub, pal[2], rep), toile::Melange::Normal);
            peindre_cube_iso(
                img,
                rep,
                theme,
                [cx_c, cy_c + (d.temps_anim * 2.2 * k_anim).sin() * 2.5],
                r_hub * 0.56,
                r_hub * 0.52,
                pal[0],
                pal[1],
                pal[3],
            );
        }
    }

    // 8. AILE GAUCHE — Titre sans cadre + GROS LOGOS SANS CONTENEUR (Play/Pause, Précédent, Aléatoire, Répéter, Muet)
    let w_titre = (x_aile_g_fin - z_utile.x - 10.0).max(60.0);
    geo.zone_titre = Zone::new(z_utile.x + 4.0, z_utile.y + 2.0, w_titre, 36.0);
    let titre_aff = if d.titre.is_empty() { "Aucune piste" } else { d.titre };
    texte(
        toile,
        img,
        rep,
        &tronquer(titre_aff, ((w_titre / 8.0) as usize).max(10)),
        &theme.police_sans,
        14.5,
        800.0,
        geo.zone_titre.x,
        geo.zone_titre.y + 1.0,
        if sur(geo.zone_titre) { pal[1] } else { theme.texte },
        densite,
    );
    let sous_titre = if !d.artiste.is_empty() {
        d.artiste.to_string()
    } else {
        "KINÉTIK".to_string()
    };
    texte(
        toile,
        img,
        rep,
        &tronquer(&sous_titre, ((w_titre / 6.2) as usize).max(10)),
        &theme.police_mono,
        9.4,
        700.0,
        geo.zone_titre.x,
        geo.zone_titre.y + 20.0,
        theme.texte_secondaire,
        densite,
    );

    // Zone des commandes gauches (sous le titre)
    let y_cmd_g = z_utile.y + 56.0;
    let h_cmd_g = (z_utile.bas() - y_cmd_g - 22.0).max(76.0);
    let play_w = (w_aile_g * 0.44).clamp(52.0, 74.0);
    let play_h = (h_cmd_g * 0.56).clamp(44.0, 62.0);
    let play_cx = z_utile.x + w_aile_g * 0.56;
    let play_cy = y_cmd_g + h_cmd_g * 0.44;
    geo.lecture = Zone::new(play_cx - play_w * 0.5, play_cy - play_h * 0.5, play_w, play_h);

    geo.precedent = Zone::new(
        (play_cx - play_w * 0.5 - 38.0).max(z_utile.x + 28.0),
        (play_cy - 34.0).max(y_cmd_g),
        34.0,
        30.0,
    );
    geo.aleatoire = Zone::new(
        (play_cx - play_w * 0.5 - 40.0).max(z_utile.x + 30.0),
        (play_cy + 14.0).min(z_utile.bas() - 46.0),
        32.0,
        28.0,
    );
    geo.repetition = Zone::new(
        (play_cx + 4.0).min(x_aile_g_fin - 34.0),
        (play_cy + play_h * 0.5 + 4.0).min(z_utile.bas() - 44.0),
        30.0,
        28.0,
    );
    // Logo Muet bien dégagé au-dessus du conduit inférieur, près de l'arc Volume
    geo.muet = Zone::new(
        (x_aile_g_fin - 34.0).max(z_utile.x + 60.0),
        (z_utile.bas() - 48.0).max(y_cmd_g + 34.0),
        24.0,
        22.0,
    );

    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.precedent, LogoCommandeKinetik::Precedent,
        false, sur(geo.precedent), survol, d.temps_anim, trame, None, densite,
    );
    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.aleatoire, LogoCommandeKinetik::Aleatoire,
        d.aleatoire, sur(geo.aleatoire), survol, d.temps_anim, trame, None, densite,
    );
    let rep_badge = match d.repetition {
        ModeRepetition::Piste => Some("1"),
        _ => None,
    };
    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.repetition, LogoCommandeKinetik::Repeter,
        d.repetition != ModeRepetition::Aucune, sur(geo.repetition), survol, d.temps_anim, trame, rep_badge, densite,
    );
    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.muet, LogoCommandeKinetik::Muet,
        d.muet, sur(geo.muet), survol, d.temps_anim, trame, None, densite,
    );
    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.lecture, LogoCommandeKinetik::PlayPause,
        en_lecture, sur(geo.lecture), survol, d.temps_anim, trame, None, densite,
    );

    if (d.vitesse_lecture - 1.0).abs() >= 0.015 {
        let lbl_v = format!("{:.2}×", d.vitesse_lecture);
        let z_bv = Zone::new(play_cx - 24.0, (geo.lecture.y - 16.0).max(z_utile.y + 38.0), 48.0, 15.0);
        geo.badge_vitesse = z_bv;
        let fond_v = if sur(z_bv) { pal[1] } else { pal[0] };
        cadre_arrondi(img, rep, z_bv, fond_v, c_encre, 1.5, 7.0);
        texte_centre(toile, img, rep, &lbl_v, &theme.police_mono, 8.0, 800.0, z_bv, encre_sur_aplat(fond_v), densite);
    }

    // 9. AILE DROITE — Minutage géant sans cadre + GROS LOGOS SANS CONTENEUR (Suivant, Stop, Ouvrir, Infos)
    let sec_aff = if d.minutage_restant && d.duree_sec > 0.01 {
        (d.duree_sec - d.position_sec).max(0.0)
    } else {
        d.position_sec.max(0.0)
    };
    let signe = if d.minutage_restant && d.duree_sec > 0.01 { "-" } else { "" };
    let str_temps = if d.minutage_millisecondes {
        let ms = ((sec_aff.fract().max(0.0)) * 100.0).floor() as u32;
        format!("{signe}{}.{:02}", formater_duree(sec_aff), ms.min(99))
    } else {
        format!("{signe}{}", formater_duree(sec_aff))
    };
    let str_total = formater_duree(d.duree_sec.max(0.0));
    let w_min_d = (w_aile_d - 22.0).max(70.0);
    geo.zone_minutage = Zone::new(z_utile.droite() - w_min_d - 4.0, z_utile.y + 1.0, w_min_d, 38.0);
    let c_min_txt = if sur(geo.zone_minutage) {
        pal[1]
    } else if theme.mode == ModeTheme::Clair {
        melanger(pal[0], Couleur([24, 22, 20, 255]), 0.44)
    } else {
        pal[0]
    };
    texte_droite(
        toile,
        img,
        rep,
        &str_temps,
        &theme.police_mono,
        17.0,
        800.0,
        Zone::new(geo.zone_minutage.x, geo.zone_minutage.y, geo.zone_minutage.l, 22.0),
        0.0,
        c_min_txt,
        densite,
    );
    let meta_d = if !d.infos.codec.is_empty() {
        format!("{} · / {str_total}", d.infos.codec)
    } else {
        format!("/ {str_total}")
    };
    texte_droite(
        toile,
        img,
        rep,
        &meta_d,
        &theme.police_mono,
        8.6,
        700.0,
        Zone::new(geo.zone_minutage.x, geo.zone_minutage.y + 22.0, geo.zone_minutage.l, 14.0),
        0.0,
        theme.texte_secondaire,
        densite,
    );

    // Gros logos sans conteneur de l'aile droite (en diagonale vivante)
    let y_cmd_d = z_utile.y + 62.0;
    let h_cmd_d = (z_utile.bas() - y_cmd_d - 22.0).max(74.0);
    let d_cx1 = x_aile_d_deb + w_aile_d * 0.30;
    let d_cx2 = (x_aile_d_deb + w_aile_d * 0.68).min(z_utile.droite() - 48.0);

    geo.suivant = Zone::new(d_cx1 - 18.0, y_cmd_d + h_cmd_d * 0.08, 36.0, 32.0);
    geo.stop = Zone::new(d_cx1 - 16.0, y_cmd_d + h_cmd_d * 0.56, 34.0, 34.0);
    geo.bouton_ouvrir = Zone::new(d_cx2 - 19.0, y_cmd_d + h_cmd_d * 0.14, 38.0, 36.0);
    geo.bouton_tags = Zone::new(d_cx2 - 15.0, y_cmd_d + h_cmd_d * 0.60, 30.0, 30.0);

    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.suivant, LogoCommandeKinetik::Suivant,
        false, sur(geo.suivant), survol, d.temps_anim, trame, None, densite,
    );
    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.stop, LogoCommandeKinetik::Stop,
        false, sur(geo.stop), survol, d.temps_anim, trame, None, densite,
    );
    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.bouton_ouvrir, LogoCommandeKinetik::Ouvrir,
        false, sur(geo.bouton_ouvrir), survol, d.temps_anim, trame, None, densite,
    );
    peindre_logo_commande_kinetik(
        toile, img, rep, theme, geo.bouton_tags, LogoCommandeKinetik::Infos,
        false, sur(geo.bouton_tags), survol, d.temps_anim, trame, None, densite,
    );

    geo
}
