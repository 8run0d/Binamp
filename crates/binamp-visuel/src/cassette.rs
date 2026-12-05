//! Cassette audio réaliste interactive (thème Papier) remplaçant le plateau CD :
//! - trois finitions physiques (Type I Crème Vintage, Type II Chrome Studio, Coque Fumée) ;
//! - deux bobines dentées interactives (gauche débitrice, droite réceptrice) manipulables
//!   indépendamment à la souris ou au tactile comme deux petits disques ;
//! - remplissage et vidage proportionnels des galettes de bande magnétique selon la progression
//!   du morceau (conservation exacte de l'aire de bande) ;
//! - étiquette papier lignée avec titre/artiste, vis fendues, pont de tête magnétique et patin feutré.

use crate::dessin::{cadre_arrondi, ligne, rect, rect_arrondi, texte, texte_centre, tronquer, Zone};
use crate::disque::{EtatDisque, GeometrieDisque};
use crate::theme::{melanger, ModeTheme, ThemeBinamp};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use toile::{Couleur, Disque, Image, Melange, Toile};

/// Finition matérielle de la cassette audio dans le thème Papier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StyleCassette {
    /// Boîtier crème / ivoire chaud années 70-80 (type TDK AD / Maxell UR).
    #[default]
    CremeVintage,
    /// Boîtier anthracite satiné studio (type TDK SA-X / Sony UX).
    ChromeStudio,
    /// Coque translucide fumée laissant voir l'intégralité des deux galettes de bande.
    FumeeTransparente,
}

impl StyleCassette {
    pub const TOUS: [Self; 3] = [
        Self::CremeVintage,
        Self::ChromeStudio,
        Self::FumeeTransparente,
    ];

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::CremeVintage => "TYPE I · CRÈME",
            Self::ChromeStudio => "TYPE II · CHROME",
            Self::FumeeTransparente => "COQUE FUMÉE",
        }
    }

    pub fn libelle_court(self) -> &'static str {
        match self {
            Self::CremeVintage => "CRÈME",
            Self::ChromeStudio => "CHROME",
            Self::FumeeTransparente => "FUMÉE",
        }
    }

    pub fn suivant(self) -> Self {
        let idx = Self::TOUS.iter().position(|&s| s == self).unwrap_or(0);
        Self::TOUS[(idx + 1) % Self::TOUS.len()]
    }
}

/// Zones interactives de la cassette audio : le boîtier global et les deux bobines manipulables.
#[derive(Clone, Copy, Debug, Default)]
pub struct GeometrieCassette {
    pub boite: Zone,
    pub bobine_gauche: GeometrieDisque,
    pub bobine_droite: GeometrieDisque,
}

/// Palette interne d'une coque de cassette selon sa finition et le climat jour/nuit.
struct PaletteCassette {
    coque: Couleur,
    coque_bord: Couleur,
    coque_biseau_haut: Couleur,
    coque_biseau_bas: Couleur,
    coque_interieur: Couleur,
    pont: Couleur,
    pont_bord: Couleur,
    etiquette_fond: Couleur,
    etiquette_ligne: Couleur,
    etiquette_encre: Couleur,
    bande: Couleur,
    bande_spire_clair: Couleur,
    bande_spire_sombre: Couleur,
    moyeu: Couleur,
    moyeu_bord: Couleur,
    vis: Couleur,
    vis_fente: Couleur,
    transparente: bool,
}

fn palette_cassette(style: StyleCassette, mode: ModeTheme) -> PaletteCassette {
    match style {
        StyleCassette::CremeVintage => {
            let coque = if mode == ModeTheme::Clair {
                Couleur([229, 219, 198, 255])
            } else {
                Couleur([205, 196, 176, 255])
            };
            PaletteCassette {
                coque,
                coque_bord: Couleur([126, 114, 96, 255]),
                coque_biseau_haut: Couleur([252, 248, 238, 200]),
                coque_biseau_bas: Couleur([142, 130, 110, 190]),
                coque_interieur: Couleur([36, 31, 28, 255]),
                pont: Couleur([214, 203, 181, 255]),
                pont_bord: Couleur([132, 120, 102, 255]),
                etiquette_fond: Couleur([251, 247, 236, 255]),
                etiquette_ligne: Couleur([206, 196, 176, 255]),
                etiquette_encre: Couleur([44, 42, 40, 255]),
                bande: Couleur([64, 38, 26, 255]),
                bande_spire_clair: Couleur([94, 58, 40, 190]),
                bande_spire_sombre: Couleur([42, 24, 16, 210]),
                moyeu: Couleur([246, 242, 232, 255]),
                moyeu_bord: Couleur([152, 144, 132, 255]),
                vis: Couleur([164, 158, 148, 255]),
                vis_fente: Couleur([74, 70, 64, 255]),
                transparente: false,
            }
        }
        StyleCassette::ChromeStudio => PaletteCassette {
            coque: Couleur([44, 46, 52, 255]),
            coque_bord: Couleur([22, 23, 27, 255]),
            coque_biseau_haut: Couleur([96, 100, 110, 170]),
            coque_biseau_bas: Couleur([16, 17, 20, 220]),
            coque_interieur: Couleur([20, 21, 24, 255]),
            pont: Couleur([54, 57, 64, 255]),
            pont_bord: Couleur([26, 28, 33, 255]),
            etiquette_fond: Couleur([244, 238, 222, 255]),
            etiquette_ligne: Couleur([198, 188, 168, 255]),
            etiquette_encre: Couleur([34, 36, 40, 255]),
            bande: Couleur([44, 38, 36, 255]),
            bande_spire_clair: Couleur([76, 68, 66, 180]),
            bande_spire_sombre: Couleur([26, 22, 21, 215]),
            moyeu: Couleur([232, 228, 218, 255]),
            moyeu_bord: Couleur([120, 122, 128, 255]),
            vis: Couleur([132, 136, 144, 255]),
            vis_fente: Couleur([46, 48, 54, 255]),
            transparente: false,
        },
        StyleCassette::FumeeTransparente => PaletteCassette {
            coque: Couleur([58, 52, 48, 225]),
            coque_bord: Couleur([34, 30, 28, 255]),
            coque_biseau_haut: Couleur([184, 174, 160, 140]),
            coque_biseau_bas: Couleur([24, 20, 18, 215]),
            coque_interieur: Couleur([38, 34, 31, 240]),
            pont: Couleur([72, 65, 59, 215]),
            pont_bord: Couleur([42, 37, 34, 255]),
            etiquette_fond: Couleur([248, 242, 228, 238]),
            etiquette_ligne: Couleur([196, 184, 164, 220]),
            etiquette_encre: Couleur([42, 38, 34, 255]),
            bande: Couleur([68, 39, 26, 255]),
            bande_spire_clair: Couleur([108, 66, 44, 205]),
            bande_spire_sombre: Couleur([40, 22, 14, 220]),
            moyeu: Couleur([244, 238, 226, 255]),
            moyeu_bord: Couleur([138, 128, 114, 255]),
            vis: Couleur([156, 148, 138, 230]),
            vis_fente: Couleur([58, 52, 46, 255]),
            transparente: true,
        },
    }
}

/// Peint une petite vis métallique réaliste avec fente diagonale.
fn peindre_vis(img: &mut Image, rep: u32, cx: f32, cy: f32, r: f32, pal: &PaletteCassette) {
    img.disque(
        Disque::plein([cx, cy + 0.5], r + 0.4, Couleur([0, 0, 0, 72]), rep),
        Melange::Normal,
    );
    img.disque(Disque::plein([cx, cy], r, pal.vis, rep), Melange::Normal);
    let d = r * 0.62;
    ligne(img, rep, cx - d, cy - d * 0.5, cx + d, cy + d * 0.5, pal.vis_fente, 0.9);
}

/// Peint une galette de bande magnétique enroulée (spires concentriques + reflet subtil)
/// puis son moyeu blanc denté (6 crans d'entraînement tournants).
#[allow(clippy::too_many_arguments)]
fn peindre_bobine(
    img: &mut Image,
    rep: u32,
    centre: [f32; 2],
    r_moyeu: f32,
    r_bande: f32,
    angle: f32,
    pal: &PaletteCassette,
    accent: Couleur,
    en_interaction: bool,
) {
    let [cx, cy] = centre;

    // 1. Galette de bande magnétique (se remplit/vide proportionnellement à la progression)
    if r_bande > r_moyeu + 0.8 {
        img.disque(
            Disque::plein(centre, r_bande, pal.bande, rep),
            Melange::Normal,
        );
        // Spires concentriques très fines (effet enroulement réel)
        let ep_bande = r_bande - r_moyeu;
        let nb_spires = ((ep_bande / 2.6).floor() as usize).clamp(2, 11);
        for i in 1..=nb_spires {
            let t = i as f32 / (nb_spires as f32 + 0.5);
            let r_s = r_moyeu + ep_bande * t;
            let c_s = if i % 2 == 0 {
                pal.bande_spire_clair
            } else {
                pal.bande_spire_sombre
            };
            img.disque(
                Disque::plein(centre, r_s, Couleur::TRANSPARENT, rep)
                    .lisere(c_s, 0.75, 0.0, 0.0, 0.0),
                Melange::Normal,
            );
        }
        // Fin reflet satiné en haut à gauche de la galette
        img.disque(
            Disque::plein(
                [cx - r_bande * 0.14, cy - r_bande * 0.14],
                r_bande * 0.78,
                Couleur([255, 240, 220, 14]),
                rep,
            ),
            Melange::Normal,
        );
        // Rebord net extérieur du ruban
        img.disque(
            Disque::plein(centre, r_bande, Couleur::TRANSPARENT, rep)
                .lisere(pal.bande_spire_sombre, 0.9, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }

    // 2. Couronne blanche/ivoire du moyeu denté
    img.disque(
        Disque::plein(centre, r_moyeu, pal.moyeu, rep)
            .lisere(pal.moyeu_bord, 1.0, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    // Trou central de l'axe d'entraînement
    let r_trou = r_moyeu * 0.60;
    img.disque(
        Disque::plein(centre, r_trou, pal.coque_interieur, rep),
        Melange::Normal,
    );

    // 3. Six dents d'entraînement caractéristiques tournant avec `angle`
    let r_dent_ext = r_trou + 0.6;
    let r_dent_int = r_trou * 0.52;
    for k in 0..6 {
        let a = angle + (k as f32) * (TAU / 6.0);
        let (ca, sa) = (a.cos(), a.sin());
        ligne(
            img,
            rep,
            cx + ca * r_dent_int,
            cy + sa * r_dent_int,
            cx + ca * r_dent_ext,
            cy + sa * r_dent_ext,
            pal.moyeu,
            (r_moyeu * 0.19).clamp(1.6, 2.8),
        );
    }

    // 4. Trois micro-encoches de repère sur la couronne du moyeu pour rendre la rotation ultra-lisible
    let r_rep_0 = r_trou + (r_moyeu - r_trou) * 0.28;
    let r_rep_1 = r_moyeu - 1.2;
    for k in 0..3 {
        let a = angle + (k as f32) * (TAU / 3.0) + 0.52;
        let (ca, sa) = (a.cos(), a.sin());
        let c_rep = if k == 0 {
            accent
        } else {
            pal.moyeu_bord
        };
        ligne(
            img,
            rep,
            cx + ca * r_rep_0,
            cy + sa * r_rep_0,
            cx + ca * r_rep_1,
            cy + sa * r_rep_1,
            c_rep,
            if k == 0 { 1.6 } else { 1.1 },
        );
    }

    // 5. Anneau fin de survol / saisie sur la bobine manipulée
    if en_interaction {
        img.disque(
            Disque::plein(centre, r_moyeu + 2.2, Couleur::TRANSPARENT, rep)
                .lisere(accent, 1.5, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }
}

/// Peint la cassette audio complète (proportion authentique ~1,58:1) dans `zone`.
/// Retourne la géométrie de la boîte et des deux bobines interactives (gauche & droite).
#[allow(clippy::too_many_arguments)]
pub fn peindre_cassette(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    etat: &EtatDisque,
    style: StyleCassette,
    progression: f32,
    titre: &str,
    artiste: &str,
    badge_codec: &str,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieCassette {
    let mut geo = GeometrieCassette::default();
    if zone.l < 80.0 || zone.h < 52.0 {
        return geo;
    }

    // Proportions fidèles d'une compact cassette (100 mm × 63,5 mm ≈ 1,575)
    let ratio = 1.575_f32;
    let (cw, ch) = if zone.l / zone.h > ratio {
        let h = zone.h;
        (h * ratio, h)
    } else {
        let w = zone.l;
        (w, w / ratio)
    };
    let boite = Zone::new(
        (zone.x + (zone.l - cw) * 0.5).floor(),
        (zone.y + (zone.h - ch) * 0.5).floor(),
        cw.floor(),
        ch.floor(),
    );
    geo.boite = boite;

    let pal = palette_cassette(style, theme.mode);
    let r_coin = (ch * 0.055).clamp(3.5, 6.5);
    let prog = progression.clamp(0.0, 1.0);

    // Centres et rayons physiques des 2 bobines (gauche = débitrice, droite = réceptrice)
    let y_bob = boite.y + ch * 0.495;
    let c_gauche = [boite.x + cw * 0.305, y_bob];
    let c_droite = [boite.x + cw * 0.695, y_bob];
    let r_moyeu = (ch * 0.128).clamp(7.5, 16.0);
    let r_bande_max = (ch * 0.315).max(r_moyeu + 5.5);
    let r2_hub = r_moyeu * r_moyeu;
    let r2_diff = (r_bande_max * r_bande_max - r2_hub).max(1.0);
    let r_bande_g = (r2_hub + (1.0 - prog) * r2_diff).sqrt();
    let r_bande_d = (r2_hub + prog * r2_diff).sqrt();

    // Rayon interactif généreux sur chaque bobine (comme 2 petits disques)
    let r_clic = (cw * 0.185).clamp(r_moyeu + 4.0, r_bande_max + 2.0);
    geo.bobine_gauche = GeometrieDisque {
        centre: c_gauche,
        rayon: r_clic,
    };
    geo.bobine_droite = GeometrieDisque {
        centre: c_droite,
        rayon: r_clic,
    };

    let surv_g = survol.is_some_and(|[px, py]| geo.bobine_gauche.contient(px, py));
    let surv_d = survol.is_some_and(|[px, py]| geo.bobine_droite.contient(px, py));
    let saisi_g = etat.saisi && etat.bobine_saisie == 0;
    let saisi_d = etat.saisi && etat.bobine_saisie == 1;

    // 1. Double ombre portée réaliste (pose physiquement la cassette sur la texture papier)
    let a_omb_large = if theme.mode == ModeTheme::Clair { 36 } else { 88 };
    let a_omb_contact = if theme.mode == ModeTheme::Clair { 52 } else { 118 };
    rect_arrondi(
        img,
        rep,
        Zone::new(boite.x + 4.0, boite.y + 5.0, boite.l, boite.h),
        Couleur([24, 20, 16, a_omb_large]),
        r_coin + 1.5,
    );
    rect_arrondi(
        img,
        rep,
        Zone::new(boite.x + 1.5, boite.y + 2.2, boite.l, boite.h),
        Couleur([20, 16, 12, a_omb_contact]),
        r_coin,
    );

    // 2. Boîtier principal de la cassette
    if pal.transparente {
        // Coque translucide fumée : fond interne d'abord, puis galettes complètes visibles à travers !
        cadre_arrondi(img, rep, boite, pal.coque_interieur, pal.coque_bord, 1.4, r_coin);
        let z_int = boite.retrait(4.5);
        img.decouper(Some([
            z_int.x * densite,
            z_int.y * densite,
            z_int.l * densite,
            z_int.h * densite,
        ]));
        // Brin de bande magnétique tendu en bas vers les galets de renvoi
        let y_galet = boite.bas() - ch * 0.14;
        let x_galet_g = boite.x + cw * 0.11;
        let x_galet_d = boite.x + cw * 0.89;
        ligne(
            img,
            rep,
            c_gauche[0] - r_bande_g * 0.85,
            c_gauche[1] + r_bande_g * 0.45,
            x_galet_g,
            y_galet,
            pal.bande,
            1.6,
        );
        ligne(
            img,
            rep,
            c_droite[0] + r_bande_d * 0.85,
            c_droite[1] + r_bande_d * 0.45,
            x_galet_d,
            y_galet,
            pal.bande,
            1.6,
        );
        ligne(img, rep, x_galet_g, y_galet, x_galet_d, y_galet, pal.bande, 1.8);
        // Galets de renvoi inférieurs
        img.disque(
            Disque::plein([x_galet_g, y_galet], 3.2, pal.moyeu_bord, rep),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([x_galet_d, y_galet], 3.2, pal.moyeu_bord, rep),
            Melange::Normal,
        );

        peindre_bobine(
            img,
            rep,
            c_gauche,
            r_moyeu,
            r_bande_g,
            etat.angle_bobine_g,
            &pal,
            theme.accent,
            surv_g || saisi_g,
        );
        peindre_bobine(
            img,
            rep,
            c_droite,
            r_moyeu,
            r_bande_d,
            etat.angle_bobine_d,
            &pal,
            theme.accent,
            surv_d || saisi_d,
        );
        img.decouper(None);

        // Voile fumé translucide par-dessus + reflets cristal diagonaux
        rect_arrondi(img, rep, boite.retrait(1.5), Couleur([46, 40, 36, 62]), r_coin);
        ligne(
            img,
            rep,
            boite.x + cw * 0.14,
            boite.y + 4.0,
            boite.x + cw * 0.04,
            boite.y + ch * 0.44,
            Couleur([255, 250, 240, 32]),
            2.2,
        );
        ligne(
            img,
            rep,
            boite.x + cw * 0.88,
            boite.y + ch * 0.12,
            boite.x + cw * 0.72,
            boite.y + ch * 0.62,
            Couleur([255, 250, 240, 24]),
            1.8,
        );
        cadre_arrondi(img, rep, boite, Couleur::TRANSPARENT, pal.coque_bord, 1.4, r_coin);
    } else {
        // Coque opaque moulée (Crème Vintage ou Chrome Studio)
        cadre_arrondi(img, rep, boite, pal.coque, pal.coque_bord, 1.35, r_coin);
    }

    // Biseau lumineux supérieur et ombre inférieure du moulage
    ligne(
        img,
        rep,
        boite.x + r_coin,
        boite.y + 1.4,
        boite.droite() - r_coin,
        boite.y + 1.4,
        pal.coque_biseau_haut,
        1.0,
    );
    ligne(
        img,
        rep,
        boite.x + r_coin,
        boite.bas() - 1.4,
        boite.droite() - r_coin,
        boite.bas() - 1.4,
        pal.coque_biseau_bas,
        1.1,
    );

    // 3. Étiquette papier adhésive supérieure (avec bandeau d'accent + titre manuscrit/imprimé)
    let m_et = (cw * 0.068).max(7.0);
    let h_et = (ch * 0.62).max(34.0);
    let z_et = Zone::new(boite.x + m_et, boite.y + ch * 0.075, cw - 2.0 * m_et, h_et);
    let r_et = (r_coin * 0.6).max(2.5);

    if !pal.transparente {
        cadre_arrondi(
            img,
            rep,
            z_et,
            pal.etiquette_fond,
            pal.coque_bord.alpha(0.55),
            0.9,
            r_et,
        );
    } else {
        // Étiquette haute plus fine sur coque fumée pour laisser voir les galettes
        let z_et_haut = Zone::new(z_et.x, z_et.y, z_et.l, ch * 0.26);
        cadre_arrondi(
            img,
            rep,
            z_et_haut,
            pal.etiquette_fond,
            pal.coque_bord.alpha(0.65),
            0.9,
            r_et,
        );
    }

    // Bande supérieure colorée (couleur d'accent du thème Papier !)
    let h_bandeau = (ch * 0.115).clamp(9.0, 14.0);
    let z_bandeau = Zone::new(z_et.x + 1.0, z_et.y + 1.0, z_et.l - 2.0, h_bandeau);
    rect_arrondi(img, rep, z_bandeau, theme.accent, (r_et - 0.5).max(1.0));
    // Couper le bas de l'arrondi du bandeau pour qu'il soit bien droit sur le bas
    rect(
        img,
        rep,
        Zone::new(z_bandeau.x, z_bandeau.y + z_bandeau.h * 0.5, z_bandeau.l, z_bandeau.h * 0.5),
        theme.accent,
    );

    let c_txt_bandeau = theme.bouton_texte_survol;
    // Petit carré [A] face A à gauche du bandeau
    let z_face = Zone::new(z_bandeau.x + 3.0, z_bandeau.y + 1.5, h_bandeau - 3.0, h_bandeau - 3.0);
    rect(img, rep, z_face, c_txt_bandeau);
    texte_centre(
        toile,
        img,
        rep,
        "A",
        &theme.police_mono,
        (h_bandeau * 0.68).clamp(6.8, 8.8),
        700.0,
        z_face,
        theme.accent,
        densite,
    );
    // Mention C-90 / codec à droite du bandeau
    let tag_droit = if badge_codec.is_empty() {
        "C-90"
    } else {
        badge_codec
    };
    texte(
        toile,
        img,
        rep,
        &tronquer(tag_droit, 9),
        &theme.police_mono,
        (h_bandeau * 0.64).clamp(6.6, 8.2),
        700.0,
        z_bandeau.droite() - (tag_droit.chars().count().min(9) as f32 * 4.8 + 5.0),
        z_bandeau.y + (h_bandeau - 8.5) * 0.5,
        c_txt_bandeau,
        densite,
    );
    // Petit sous-libellé "BINAMP" dans le bandeau
    if cw >= 135.0 {
        texte(
            toile,
            img,
            rep,
            "BINAMP TAPE",
            &theme.police_mono,
            (h_bandeau * 0.58).clamp(6.2, 7.6),
            700.0,
            z_face.droite() + 5.0,
            z_bandeau.y + (h_bandeau - 7.8) * 0.5,
            c_txt_bandeau.alpha(0.92),
            densite,
        );
    }

    // Lignes d'écriture sur l'étiquette + titre du morceau
    let y_txt_titre = z_bandeau.bas() + 2.0;
    let max_c_et = ((z_et.l / 5.4) as usize).clamp(12, 28);
    let label_piste = if !titre.is_empty() {
        tronquer(titre, max_c_et)
    } else if !artiste.is_empty() {
        tronquer(artiste, max_c_et)
    } else {
        "Face A — Prêt".into()
    };
    let y_ligne_1 = y_txt_titre + 9.5;
    ligne(
        img,
        rep,
        z_et.x + 5.0,
        y_ligne_1,
        z_et.droite() - 5.0,
        y_ligne_1,
        pal.etiquette_ligne,
        0.75,
    );
    texte(
        toile,
        img,
        rep,
        &label_piste,
        &theme.police_sans,
        (ch * 0.088).clamp(7.5, 9.8),
        700.0,
        z_et.x + 6.0,
        y_txt_titre,
        pal.etiquette_encre,
        densite,
    );

    // 4. Fenêtre centrale transparente (pour coques opaques) + les 2 bobines
    let w_fen = cw * 0.62;
    let h_fen = ch * 0.34;
    let z_fen = Zone::new(
        boite.x + (cw - w_fen) * 0.5,
        y_bob - h_fen * 0.5,
        w_fen,
        h_fen,
    );
    let r_fen = (h_fen * 0.22).clamp(4.0, 9.0);

    if !pal.transparente {
        // Cadre sombre encastré de la fenêtre
        cadre_arrondi(
            img,
            rep,
            z_fen,
            pal.coque_interieur,
            pal.coque_bord,
            1.2,
            r_fen,
        );

        // On découpe les deux galettes de bande proprement dans la fenêtre (comme une vraie cassette !)
        let z_fen_int = z_fen.retrait(1.2);
        img.decouper(Some([
            z_fen_int.x * densite,
            z_fen_int.y * densite,
            z_fen_int.l * densite,
            z_fen_int.h * densite,
        ]));

        // Petit pont central vitré foncé + brin de bande visible entre les deux bobines
        ligne(
            img,
            rep,
            c_gauche[0],
            c_gauche[1] + r_bande_g * 0.72,
            c_droite[0],
            c_droite[1] + r_bande_d * 0.72,
            pal.bande,
            1.5,
        );

        peindre_bobine(
            img,
            rep,
            c_gauche,
            r_moyeu,
            r_bande_g,
            etat.angle_bobine_g,
            &pal,
            theme.accent,
            surv_g || saisi_g,
        );
        peindre_bobine(
            img,
            rep,
            c_droite,
            r_moyeu,
            r_bande_d,
            etat.angle_bobine_d,
            &pal,
            theme.accent,
            surv_d || saisi_d,
        );

        // Fin reflet vitre diagonal sur la fenêtre transparente
        ligne(
            img,
            rep,
            z_fen.x + w_fen * 0.42,
            z_fen.y + 1.0,
            z_fen.x + w_fen * 0.34,
            z_fen.bas() - 1.0,
            Couleur([255, 252, 245, 26]),
            3.2,
        );
        ligne(
            img,
            rep,
            z_fen.x + w_fen * 0.47,
            z_fen.y + 1.0,
            z_fen.x + w_fen * 0.39,
            z_fen.bas() - 1.0,
            Couleur([255, 252, 245, 14]),
            1.5,
        );
        img.decouper(None);

        // Rebord de fenêtre net + petites graduations de bande au centre (100 · 50 · 0)
        cadre_arrondi(
            img,
            rep,
            z_fen,
            Couleur::TRANSPARENT,
            pal.coque_bord,
            1.1,
            r_fen,
        );
        let x_mid = z_fen.x + z_fen.l * 0.5;
        for k in -2..=2 {
            let gx = x_mid + (k as f32) * (w_fen * 0.058);
            let gh = if k == 0 { 4.5 } else { 2.8 };
            ligne(
                img,
                rep,
                gx,
                z_fen.bas() - gh - 1.5,
                gx,
                z_fen.bas() - 1.5,
                Couleur([220, 212, 196, 150]),
                0.85,
            );
        }
    } else {
        // Sur coque fumée : discret cadre de repère autour de la fenêtre de lecture
        cadre_arrondi(
            img,
            rep,
            z_fen,
            Couleur::TRANSPARENT,
            Couleur([220, 212, 198, 72]),
            0.9,
            r_fen,
        );
    }

    // Fine bande d'accent de rappel en bas de l'étiquette (sous la fenêtre) pour les coques opaques
    if !pal.transparente && z_et.bas() > z_fen.bas() + 3.0 {
        let y_l_bas = z_et.bas() - 3.0;
        ligne(
            img,
            rep,
            z_et.x + 5.0,
            y_l_bas,
            z_et.droite() - 5.0,
            y_l_bas,
            melanger(theme.accent, pal.etiquette_fond, 0.35),
            1.6,
        );
    }

    // 5. Pont inférieur (trapèze caractéristique de la tête de lecture magnétique)
    let w_pont = cw * 0.68;
    let h_pont = ch * 0.215;
    let z_pont = Zone::new(
        boite.x + (cw - w_pont) * 0.5,
        boite.bas() - h_pont,
        w_pont,
        h_pont,
    );
    cadre_arrondi(img, rep, z_pont, pal.pont, pal.pont_bord, 1.0, 2.5);
    // Fin biseau haut du pont
    ligne(
        img,
        rep,
        z_pont.x + 2.0,
        z_pont.y + 1.2,
        z_pont.droite() - 2.0,
        z_pont.y + 1.2,
        pal.coque_biseau_haut.alpha(0.65),
        0.9,
    );

    // 2 trous d'entraînement capstan (externes) + 2 trous de guidage (internes)
    let y_trous = z_pont.y + h_pont * 0.56;
    let r_cap = (ch * 0.036).clamp(2.2, 4.0);
    let r_guid = (ch * 0.028).clamp(1.7, 3.2);
    for dx_ratio in [-0.34_f32, 0.34] {
        let tx = z_pont.x + w_pont * (0.5 + dx_ratio);
        img.disque(
            Disque::plein([tx, y_trous], r_cap, pal.coque_interieur, rep)
                .lisere(pal.pont_bord, 0.7, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }
    for dx_ratio in [-0.18_f32, 0.18] {
        let tx = z_pont.x + w_pont * (0.5 + dx_ratio);
        img.disque(
            Disque::plein([tx, y_trous + 1.2], r_guid, pal.coque_interieur, rep),
            Melange::Normal,
        );
    }

    // Petit patin presseur feutré couleur cuivre au centre tout en bas
    let w_patin = (w_pont * 0.13).clamp(10.0, 18.0);
    let z_patin = Zone::new(
        z_pont.x + (w_pont - w_patin) * 0.5,
        z_pont.bas() - 4.0,
        w_patin,
        3.2,
    );
    rect(img, rep, z_patin, Couleur([178, 122, 74, 240]));

    // 6. Les 4 vis d'angle + la 5e vis centrale du pont
    let m_vis = (ch * 0.058).clamp(4.5, 7.0);
    let r_vis = (ch * 0.024).clamp(1.8, 3.0);
    peindre_vis(img, rep, boite.x + m_vis, boite.y + m_vis, r_vis, &pal);
    peindre_vis(img, rep, boite.droite() - m_vis, boite.y + m_vis, r_vis, &pal);
    peindre_vis(img, rep, boite.x + m_vis, boite.bas() - m_vis, r_vis, &pal);
    peindre_vis(img, rep, boite.droite() - m_vis, boite.bas() - m_vis, r_vis, &pal);
    peindre_vis(
        img,
        rep,
        z_pont.x + w_pont * 0.5,
        z_pont.y + h_pont * 0.34,
        r_vis * 0.9,
        &pal,
    );

    // 7. Indication discrète sous la cassette au survol d'une bobine
    if (surv_g || surv_d) && !etat.saisi {
        let label = if surv_g {
            "BOBINE G · TOURNER"
        } else {
            "BOBINE D · TOURNER"
        };
        texte_centre(
            toile,
            img,
            rep,
            label,
            &theme.police_mono,
            7.6,
            600.0,
            Zone::new(boite.x, boite.bas() + 2.0, boite.l, 11.0),
            theme.texte_discret,
            densite,
        );
    }

    geo
}
