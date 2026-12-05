//! Cassette audio réaliste interactive (thème Papier) remplaçant le plateau CD :
//! - trois finitions physiques (Type I Crème Vintage opaque, Type II Chrome Studio opaque,
//!   Coque Fumée dépolie très floutée) ;
//! - bobines de bande visibles uniquement par la petite fenêtre centrale dédiée (et les deux
//!   logements ronds des moyeux dentés), comme une vraie cassette audio ;
//! - remplissage et vidage proportionnels des galettes de bande magnétique selon la progression
//!   du morceau (conservation exacte de l'aire de bande) ;
//! - deux bobines manipulables indépendamment à la souris ou au tactile comme deux petits disques.

use crate::deco::PaletteDecoPerso;
use crate::dessin::{cadre_arrondi, ligne, rect, rect_arrondi, texte, texte_centre, tronquer, Zone};
use crate::disque::{EtatDisque, GeometrieDisque};
use crate::theme::{melanger, ModeTheme, ThemeBinamp};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use toile::{Cadre, Couleur, Disque, Image, Melange, Texture, Toile, Vignette};

/// Finition matérielle de la cassette audio dans le thème Papier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StyleCassette {
    /// Boîtier crème / ivoire mat opaque années 70-80 (type TDK AD / Maxell UR).
    #[default]
    CremeVintage,
    /// Boîtier anthracite mat opaque studio (type TDK SA-X / Sony UX).
    ChromeStudio,
    /// Coque plastique fumée dépolie (silhouettes de bobines très floutées sous la coque,
    /// bande nette dans la petite fenêtre dédiée).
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
    fumee_depolie: bool,
}

fn palette_cassette(style: StyleCassette, mode: ModeTheme) -> PaletteCassette {
    match style {
        StyleCassette::CremeVintage => {
            let coque = if mode == ModeTheme::Clair {
                Couleur([232, 222, 200, 255])
            } else {
                Couleur([210, 200, 178, 255])
            };
            PaletteCassette {
                coque,
                coque_bord: Couleur([120, 108, 90, 255]),
                coque_biseau_haut: Couleur([254, 250, 240, 210]),
                coque_biseau_bas: Couleur([138, 125, 106, 195]),
                coque_interieur: Couleur([34, 29, 26, 255]),
                pont: Couleur([216, 205, 182, 255]),
                pont_bord: Couleur([128, 116, 98, 255]),
                etiquette_fond: Couleur([252, 248, 236, 255]),
                etiquette_ligne: Couleur([208, 198, 176, 255]),
                etiquette_encre: Couleur([49, 52, 59, 255]),
                bande: Couleur([68, 40, 27, 255]),
                bande_spire_clair: Couleur([102, 64, 44, 200]),
                bande_spire_sombre: Couleur([40, 22, 14, 220]),
                moyeu: Couleur([248, 244, 232, 255]),
                moyeu_bord: Couleur([148, 140, 128, 255]),
                vis: Couleur([164, 158, 148, 255]),
                vis_fente: Couleur([72, 68, 62, 255]),
                fumee_depolie: false,
            }
        }
        StyleCassette::ChromeStudio => PaletteCassette {
            coque: Couleur([46, 49, 56, 255]),
            coque_bord: Couleur([22, 24, 29, 255]),
            coque_biseau_haut: Couleur([96, 102, 114, 175]),
            coque_biseau_bas: Couleur([16, 18, 22, 220]),
            coque_interieur: Couleur([20, 21, 25, 255]),
            pont: Couleur([56, 60, 68, 255]),
            pont_bord: Couleur([26, 28, 34, 255]),
            etiquette_fond: Couleur([246, 240, 224, 255]),
            etiquette_ligne: Couleur([200, 190, 170, 255]),
            etiquette_encre: Couleur([42, 44, 50, 255]),
            bande: Couleur([46, 40, 38, 255]),
            bande_spire_clair: Couleur([80, 72, 70, 185]),
            bande_spire_sombre: Couleur([26, 22, 21, 220]),
            moyeu: Couleur([236, 232, 220, 255]),
            moyeu_bord: Couleur([120, 122, 128, 255]),
            vis: Couleur([132, 136, 144, 255]),
            vis_fente: Couleur([46, 48, 54, 255]),
            fumee_depolie: false,
        },
        StyleCassette::FumeeTransparente => PaletteCassette {
            coque: Couleur([64, 58, 53, 255]),
            coque_bord: Couleur([34, 30, 28, 255]),
            coque_biseau_haut: Couleur([192, 182, 168, 150]),
            coque_biseau_bas: Couleur([24, 20, 18, 220]),
            coque_interieur: Couleur([32, 28, 25, 255]),
            pont: Couleur([74, 67, 61, 248]),
            pont_bord: Couleur([40, 35, 32, 255]),
            etiquette_fond: Couleur([250, 244, 230, 255]),
            etiquette_ligne: Couleur([198, 186, 166, 240]),
            etiquette_encre: Couleur([45, 42, 38, 255]),
            bande: Couleur([72, 42, 28, 255]),
            bande_spire_clair: Couleur([110, 68, 46, 210]),
            bande_spire_sombre: Couleur([40, 22, 14, 225]),
            moyeu: Couleur([246, 240, 228, 255]),
            moyeu_bord: Couleur([136, 126, 112, 255]),
            vis: Couleur([156, 148, 138, 240]),
            vis_fente: Couleur([56, 50, 44, 255]),
            fumee_depolie: true,
        },
    }
}

fn peindre_vis(img: &mut Image, rep: u32, cx: f32, cy: f32, r: f32, pal: &PaletteCassette) {
    img.disque(
        Disque::plein([cx, cy + 0.5], r + 0.4, Couleur([0, 0, 0, 72]), rep),
        Melange::Normal,
    );
    img.disque(Disque::plein([cx, cy], r, pal.vis, rep), Melange::Normal);
    let d = r * 0.62;
    ligne(img, rep, cx - d, cy - d * 0.5, cx + d, cy + d * 0.5, pal.vis_fente, 0.9);
}

/// Peint uniquement la galette de bande magnétique (spires concentriques + reflet).
/// Toujours appelée à l'intérieur de la découpe de la petite fenêtre centrale dédiée.
fn peindre_galette_bande(
    img: &mut Image,
    rep: u32,
    centre: [f32; 2],
    r_moyeu: f32,
    r_bande: f32,
    pal: &PaletteCassette,
) {
    if r_bande <= r_moyeu + 0.6 {
        return;
    }
    let [cx, cy] = centre;
    img.disque(Disque::plein(centre, r_bande, pal.bande, rep), Melange::Normal);
    let ep_bande = r_bande - r_moyeu;
    let nb_spires = ((ep_bande / 2.3).floor() as usize).clamp(2, 12);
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
    img.disque(
        Disque::plein(
            [cx - r_bande * 0.14, cy - r_bande * 0.14],
            r_bande * 0.78,
            Couleur([255, 240, 220, 14]),
            rep,
        ),
        Melange::Normal,
    );
    img.disque(
        Disque::plein(centre, r_bande, Couleur::TRANSPARENT, rep)
            .lisere(pal.bande_spire_sombre, 1.0, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
}

/// Peint un logement circulaire de moyeu denté (6 dents d'entraînement tournant avec `angle`).
#[allow(clippy::too_many_arguments)]
fn peindre_moyeu_seul(
    img: &mut Image,
    rep: u32,
    centre: [f32; 2],
    r_moyeu: f32,
    angle: f32,
    pal: &PaletteCassette,
    accent: Couleur,
    en_interaction: bool,
) {
    let [cx, cy] = centre;
    // Logement biseauté encastré autour du moyeu (comme une vraie cassette)
    img.disque(
        Disque::plein(centre, r_moyeu + 1.8, pal.coque_interieur, rep)
            .lisere(pal.coque_bord, 1.1, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    // Couronne blanche/ivoire du moyeu denté
    img.disque(
        Disque::plein(centre, r_moyeu, pal.moyeu, rep)
            .lisere(pal.moyeu_bord, 0.9, 0.0, 0.0, 0.0),
        Melange::Normal,
    );
    // Trou central sombre de l'axe d'entraînement
    let r_trou = r_moyeu * 0.60;
    img.disque(
        Disque::plein(centre, r_trou, pal.coque_interieur, rep),
        Melange::Normal,
    );
    // 6 dents d'entraînement
    let r_dent_ext = r_trou + 0.6;
    let r_dent_int = r_trou * 0.50;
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
            (r_moyeu * 0.19).clamp(1.5, 2.6),
        );
    }
    // 3 repères sur la couronne pour rendre le sens et la vitesse immédiatement lisibles
    let r_rep_0 = r_trou + (r_moyeu - r_trou) * 0.25;
    let r_rep_1 = r_moyeu - 1.1;
    for k in 0..3 {
        let a = angle + (k as f32) * (TAU / 3.0) + 0.52;
        let (ca, sa) = (a.cos(), a.sin());
        let c_rep = if k == 0 { accent } else { pal.moyeu_bord };
        ligne(
            img,
            rep,
            cx + ca * r_rep_0,
            cy + sa * r_rep_0,
            cx + ca * r_rep_1,
            cy + sa * r_rep_1,
            c_rep,
            if k == 0 { 1.6 } else { 1.0 },
        );
    }
    if en_interaction {
        img.disque(
            Disque::plein(centre, r_moyeu + 2.8, Couleur::TRANSPARENT, rep)
                .lisere(accent, 1.7, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
    }
}

/// Peint la cassette audio complète (proportion authentique ~1,58:1) dans `zone`.
/// Les bobines de bande ne sont visibles qu'à travers la petite fenêtre centrale dédiée
/// (avec une silhouette très floutée sous le plastique dépoli en finition `FumeeTransparente`).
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
    texture_jaquette: Option<Texture>,
    perso: Option<&PaletteDecoPerso>,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieCassette {
    let mut geo = GeometrieCassette::default();
    if zone.l < 80.0 || zone.h < 52.0 {
        return geo;
    }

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

    let mut pal = palette_cassette(style, theme.mode);
    let mut accent_cass = theme.accent;
    if let Some(p) = perso {
        if let Some(c) = p.coque_couleur() {
            pal.coque = c;
            pal.pont = melanger(c, pal.coque_interieur, 0.12);
        }
        if let Some(b) = p.biseau_couleur() {
            pal.coque_biseau_haut = b;
        }
        if let Some(e) = p.etiquette_couleur() {
            pal.etiquette_fond = e;
        }
        if let Some(bd) = p.bande_couleur() {
            pal.bande = bd;
        }
        if let Some(m) = p.moyeu_couleur() {
            pal.moyeu = m;
        }
        if let Some(a) = p.accent_couleur() {
            accent_cass = a;
        }
    }
    let r_coin = (ch * 0.075).clamp(4.5, 8.5);
    let prog = progression.clamp(0.0, 1.0);

    // Centres et rayons des 2 bobines (gauche = débitrice, droite = réceptrice)
    let y_bob = boite.y + ch * 0.505;
    let c_gauche = [boite.x + cw * 0.285, y_bob];
    let c_droite = [boite.x + cw * 0.715, y_bob];
    let r_moyeu = (ch * 0.122).clamp(7.0, 14.5);
    // Rayon maximal de bande pour que la galette avance bien dans la petite fenêtre centrale
    let r_bande_max = (cw * 0.212).max(r_moyeu + 8.0);
    let r2_hub = r_moyeu * r_moyeu;
    let r2_diff = (r_bande_max * r_bande_max - r2_hub).max(1.0);
    let r_bande_g = (r2_hub + (1.0 - prog) * r2_diff).sqrt();
    let r_bande_d = (r2_hub + prog * r2_diff).sqrt();

    let r_clic = (cw * 0.18).clamp(r_moyeu + 5.0, r_bande_max + 2.0);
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

    // 1. Double ombre portée réaliste posant la cassette sur la feuille de papier
    let a_omb_large = if theme.mode == ModeTheme::Clair { 34 } else { 88 };
    let a_omb_contact = if theme.mode == ModeTheme::Clair { 52 } else { 118 };
    rect_arrondi(
        img,
        rep,
        Zone::new(boite.x + 4.0, boite.y + 5.5, boite.l, boite.h),
        Couleur([36, 30, 24, a_omb_large]),
        r_coin + 2.0,
    );
    rect_arrondi(
        img,
        rep,
        Zone::new(boite.x + 1.5, boite.y + 2.2, boite.l, boite.h),
        Couleur([24, 20, 16, a_omb_contact]),
        r_coin,
    );

    // 2. Coque principale opaque (ou coque fumée très floutée/dépolie)
    cadre_arrondi(img, rep, boite, pal.coque, pal.coque_bord, 1.35, r_coin);

    if pal.fumee_depolie {
        // Silhouette TRÈS FLOUTÉE des 2 galettes vue à travers le plastique fumé dépoli
        let z_int = boite.retrait(5.0);
        img.decouper(Some([
            z_int.x * densite,
            z_int.y * densite,
            z_int.l * densite,
            z_int.h * densite,
        ]));
        img.disque(
            Disque::plein(c_gauche, r_bande_g, Couleur([24, 14, 10, 145]), rep).flou(9.0),
            Melange::Normal,
        );
        img.disque(
            Disque::plein(c_droite, r_bande_d, Couleur([24, 14, 10, 145]), rep).flou(9.0),
            Melange::Normal,
        );
        // Voile plastique dépoli uniforme par-dessus le flou + fin reflet oblique
        rect_arrondi(img, rep, z_int, Couleur([70, 64, 58, 128]), r_coin * 0.8);
        ligne(
            img,
            rep,
            boite.x + cw * 0.14,
            boite.y + 4.0,
            boite.x + cw * 0.04,
            boite.y + ch * 0.44,
            Couleur([255, 250, 240, 26]),
            2.4,
        );
        img.decouper(None);
        cadre_arrondi(img, rep, boite, Couleur::TRANSPARENT, pal.coque_bord, 1.35, r_coin);
    }

    // Biseau supérieur et ombre inférieure du moulage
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

    // 3. Étiquette papier adhésive (texturée avec la pochette de l'album si disponible,
    // sinon papier crème vintage ligné) + bandeau d'accent + titre lisible
    let m_et = (cw * 0.068).max(7.0);
    let h_et = if pal.fumee_depolie {
        (ch * 0.27).max(22.0)
    } else {
        (ch * 0.62).max(36.0)
    };
    let z_et = Zone::new(boite.x + m_et, boite.y + ch * 0.072, cw - 2.0 * m_et, h_et);
    let r_et = (r_coin * 0.65).max(3.5);
    let a_jaquette = texture_jaquette.is_some();

    if let Some(tex_jaq) = texture_jaquette {
        // Recadrage proportionnel centré (sans écraser ni étirer l'image carrée de la pochette)
        let h_uv = (z_et.h / z_et.l.max(1.0)).clamp(0.18, 1.0);
        let v0 = (1.0 - h_uv) * 0.5;
        let v1 = v0 + h_uv;
        let autour_et = if pal.fumee_depolie {
            Couleur([66, 60, 54, 255])
        } else {
            pal.coque
        };
        img.decouper(Some([
            z_et.x * densite,
            z_et.y * densite,
            z_et.l * densite,
            z_et.h * densite,
        ]));
        img.vignette(
            tex_jaq,
            Vignette {
                rect: [z_et.x, z_et.y, z_et.l, z_et.h],
                uv: [0.0, v0, 1.0, v1],
                teinte: Couleur([248, 244, 236, 255]),
                repere: rep,
                lecture: 0,
            },
        );
        // Léger glaçage papier mat imprimé pour intégrer la pochette à la matière de la cassette
        rect(img, rep, z_et, Couleur([246, 240, 226, 26]));
        // Bandeau papier discret sous l'en-tête pour garantir un contraste net du titre sur toute pochette
        let h_bandeau_tmp = (ch * 0.115).clamp(9.0, 14.0);
        let z_bande_titre = Zone::new(z_et.x, z_et.y + h_bandeau_tmp + 0.5, z_et.l, 12.5);
        rect(
            img,
            rep,
            z_bande_titre,
            Couleur([
                pal.etiquette_fond.0[0],
                pal.etiquette_fond.0[1],
                pal.etiquette_fond.0[2],
                214,
            ]),
        );
        img.boite(Cadre::coins([z_et.x, z_et.y, z_et.l, z_et.h], r_et, autour_et, rep));
        img.decouper(None);
        cadre_arrondi(
            img,
            rep,
            z_et,
            Couleur::TRANSPARENT,
            pal.coque_bord.alpha(0.68),
            0.95,
            r_et,
        );
    } else {
        cadre_arrondi(
            img,
            rep,
            z_et,
            pal.etiquette_fond,
            pal.coque_bord.alpha(0.55),
            0.9,
            r_et,
        );
    }

    // Bande supérieure colorée (couleur d'accent)
    let h_bandeau = (ch * 0.115).clamp(9.0, 14.0);
    let z_bandeau = Zone::new(z_et.x + 1.0, z_et.y + 1.0, z_et.l - 2.0, h_bandeau);
    let col_bandeau = if a_jaquette {
        accent_cass.alpha(0.90)
    } else {
        accent_cass
    };
    rect_arrondi(img, rep, z_bandeau, col_bandeau, (r_et - 0.5).max(1.5));
    rect(
        img,
        rep,
        Zone::new(
            z_bandeau.x,
            z_bandeau.y + z_bandeau.h * 0.5,
            z_bandeau.l,
            z_bandeau.h * 0.5,
        ),
        col_bandeau,
    );

    let c_txt_bandeau = theme.bouton_texte_survol;
    let z_face = Zone::new(
        z_bandeau.x + 3.0,
        z_bandeau.y + 1.5,
        h_bandeau - 3.0,
        h_bandeau - 3.0,
    );
    rect_arrondi(img, rep, z_face, c_txt_bandeau, 2.0);
    texte_centre(
        toile,
        img,
        rep,
        "A",
        &theme.police_mono,
        (h_bandeau * 0.68).clamp(6.8, 8.8),
        700.0,
        z_face,
        accent_cass,
        densite,
    );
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

    // Titre imprimé sur la ligne réglée de l'étiquette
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

    // 4. PETITE FENÊTRE CENTRALE DÉDIÉE (entre les deux moyeux) :
    // C'est UNIQUEMENT par cette petite fenêtre vitrée graduée qu'on voit nettement les
    // deux galettes de bande magnétique grandir / rétrécir proportionnellement !
    let x_fen_g = c_gauche[0] + r_moyeu + 4.0;
    let x_fen_d = c_droite[0] - r_moyeu - 4.0;
    let w_fen = (x_fen_d - x_fen_g).max(20.0);
    let h_fen = (r_moyeu * 1.72).clamp(16.0, ch * 0.25);
    let z_fen = Zone::new(x_fen_g, y_bob - h_fen * 0.5, w_fen, h_fen);
    let r_fen = (h_fen * 0.20).clamp(3.0, 5.5);

    // Cadre sombre encastré de la petite fenêtre
    cadre_arrondi(
        img,
        rep,
        z_fen,
        pal.coque_interieur,
        pal.coque_bord,
        1.2,
        r_fen,
    );

    // Découpe stricte dans la petite fenêtre dédiée : les galettes de bande ne débordent JAMAIS !
    let z_fen_int = z_fen.retrait(1.2);
    img.decouper(Some([
        z_fen_int.x * densite,
        z_fen_int.y * densite,
        z_fen_int.l * densite,
        z_fen_int.h * densite,
    ]));
    // Fond léger de la chambre interne
    rect(img, rep, z_fen_int, Couleur([24, 21, 19, 255]));
    // Les deux galettes de bande magnétique (proportionnelles à la progression !)
    peindre_galette_bande(img, rep, c_gauche, r_moyeu, r_bande_g, &pal);
    peindre_galette_bande(img, rep, c_droite, r_moyeu, r_bande_d, &pal);
    // Reflet diagonal de la vitre transparente
    ligne(
        img,
        rep,
        z_fen.x + w_fen * 0.56,
        z_fen.y + 1.0,
        z_fen.x + w_fen * 0.36,
        z_fen.bas() - 1.0,
        Couleur([255, 252, 245, 32]),
        2.8,
    );
    img.decouper(None);

    // Rebord net + graduations de jauge de bande (100 · 50 · 0) sur la fenêtre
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
        let gx = x_mid + (k as f32) * (w_fen * 0.16);
        let gh = if k == 0 { 4.2 } else { 2.4 };
        ligne(
            img,
            rep,
            gx,
            z_fen.bas() - gh - 1.2,
            gx,
            z_fen.bas() - 1.2,
            Couleur([232, 224, 206, 175]),
            0.9,
        );
    }

    // 5. Les 2 logements circulaires dédiés des moyeux dentés (gauche & droite)
    peindre_moyeu_seul(
        img,
        rep,
        c_gauche,
        r_moyeu,
        etat.angle_bobine_g,
        &pal,
        accent_cass,
        surv_g || saisi_g,
    );
    peindre_moyeu_seul(
        img,
        rep,
        c_droite,
        r_moyeu,
        etat.angle_bobine_d,
        &pal,
        accent_cass,
        surv_d || saisi_d,
    );

    // Fine bande d'accent de rappel en bas de l'étiquette opaque
    if !pal.fumee_depolie && z_et.bas() > y_bob + r_moyeu + 5.0 {
        let y_l_bas = z_et.bas() - 3.0;
        ligne(
            img,
            rep,
            z_et.x + 5.0,
            y_l_bas,
            z_et.droite() - 5.0,
            y_l_bas,
            melanger(theme.accent, pal.etiquette_fond, 0.30),
            1.6,
        );
    }

    // 6. Pont inférieur (trapèze de tête de lecture magnétique)
    let w_pont = cw * 0.68;
    let h_pont = ch * 0.215;
    let z_pont = Zone::new(
        boite.x + (cw - w_pont) * 0.5,
        boite.bas() - h_pont,
        w_pont,
        h_pont,
    );
    cadre_arrondi(img, rep, z_pont, pal.pont, pal.pont_bord, 1.0, 3.0);
    ligne(
        img,
        rep,
        z_pont.x + 2.5,
        z_pont.y + 1.2,
        z_pont.droite() - 2.5,
        z_pont.y + 1.2,
        pal.coque_biseau_haut.alpha(0.65),
        0.9,
    );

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
    let w_patin = (w_pont * 0.13).clamp(10.0, 18.0);
    let z_patin = Zone::new(
        z_pont.x + (w_pont - w_patin) * 0.5,
        z_pont.bas() - 4.0,
        w_patin,
        3.2,
    );
    rect_arrondi(img, rep, z_patin, Couleur([178, 122, 74, 240]), 1.2);

    // 7. Les 4 vis d'angle + la vis centrale du pont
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
