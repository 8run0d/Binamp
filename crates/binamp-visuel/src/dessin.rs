//! Primitives de dessin industriel sur `toile::Image` : châssis matériels biseautés,
//! textures ergonomiques micro-perforées, boutons pleins au survol vif et typographie
//! embarquée (Hanken Grotesk + chasse fixe).

use crate::kinetik::{couleur_volet_kinetik, encre_contour_kinetik, peindre_carte_kinetik};
use crate::metal::peindre_corps_bouton_hifi;
use crate::theme::{BudgetGraphique, ModeTheme, StyleTheme, ThemeBinamp};
use glam::{Vec2, Vec3};
use toile::{Boite, Couleur, Disque, Image, Lecture, Melange, StyleTexte, Texture, Toile, Vignette};

const POLICE_HANKEN: &[u8] = include_bytes!("../polices/HankenGrotesk-wght.ttf");

/// Enregistre les polices embarquées de Binamp dans une `Toile` (à appeler au démarrage).
pub fn enregistrer_polices(toile: &mut Toile) {
    toile.enregistrer_police(POLICE_HANKEN.to_vec());
}

/// Rectangle d'interface en pixels CSS.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Zone {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
}

impl Zone {
    pub const fn new(x: f32, y: f32, l: f32, h: f32) -> Self {
        Self { x, y, l, h }
    }

    #[inline]
    pub fn contient(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.l && py >= self.y && py <= self.y + self.h
    }

    pub fn retrait(&self, m: f32) -> Self {
        Self {
            x: self.x + m,
            y: self.y + m,
            l: (self.l - 2.0 * m).max(0.0),
            h: (self.h - 2.0 * m).max(0.0),
        }
    }

    pub fn droite(&self) -> f32 {
        self.x + self.l
    }

    pub fn bas(&self) -> f32 {
        self.y + self.h
    }

    pub fn centre(&self) -> [f32; 2] {
        [self.x + self.l * 0.5, self.y + self.h * 0.5]
    }
}

/// Rectangle plein à angles droits (rayon 0, règle du thème militaire).
#[inline]
pub fn rect(img: &mut Image, rep: u32, z: Zone, fond: Couleur) {
    img.boite(Boite {
        rect: [z.x, z.y, z.l, z.h],
        fond,
        bord: Couleur::TRANSPARENT,
        forme: [0.0, 0.0],
        repere: rep,
    });
}

/// Cadre à angles droits avec bordure nette de `ep` pixels.
#[inline]
pub fn cadre(img: &mut Image, rep: u32, z: Zone, fond: Couleur, bord: Couleur, ep: f32) {
    img.boite(Boite {
        rect: [z.x, z.y, z.l, z.h],
        fond,
        bord,
        forme: [ep, 0.0],
        repere: rep,
    });
}

/// Rectangle plein aux coins arrondis (rayon en pixels CSS).
#[inline]
pub fn rect_arrondi(img: &mut Image, rep: u32, z: Zone, fond: Couleur, rayon: f32) {
    img.boite(Boite {
        rect: [z.x, z.y, z.l, z.h],
        fond,
        bord: Couleur::TRANSPARENT,
        forme: [0.0, rayon.max(0.0)],
        repere: rep,
    });
}

/// Cadre aux coins arrondis avec bordure nette de `ep` pixels.
#[inline]
pub fn cadre_arrondi(
    img: &mut Image,
    rep: u32,
    z: Zone,
    fond: Couleur,
    bord: Couleur,
    ep: f32,
    rayon: f32,
) {
    img.boite(Boite {
        rect: [z.x, z.y, z.l, z.h],
        fond,
        bord,
        forme: [ep, rayon.max(0.0)],
        repere: rep,
    });
}

/// Cadre qui s'adapte automatiquement au thème actif (`Binamp Classique` = angles droits,
/// `Papier` = coins arrondis proportionnés).
#[inline]
pub fn cadre_theme(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    fond: Couleur,
    bord: Couleur,
    ep: f32,
    rayon_base: f32,
) {
    let r = theme.rayon_boite(z.l, z.h, rayon_base);
    cadre_arrondi(img, rep, z, fond, bord, ep, r);
}

/// Rectangle plein qui s'adapte automatiquement au thème actif.
#[inline]
pub fn rect_theme(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    fond: Couleur,
    rayon_base: f32,
) {
    let r = theme.rayon_boite(z.l, z.h, rayon_base);
    rect_arrondi(img, rep, z, fond, r);
}

/// Segment droit 2D dans le repère écran.
#[inline]
pub fn ligne(img: &mut Image, rep: u32, x0: f32, y0: f32, x1: f32, y1: f32, c: Couleur, ep: f32) {
    img.segment(rep, Vec3::new(x0, y0, 0.0), Vec3::new(x1, y1, 0.0), c, ep);
}

/// Produit une version carrée doucement floutée (128×128 RGBA) de la jaquette afin de la poser
/// en arrière-plan plein cadre (`FullTheme`) sans bruit visuel derrière le texte.
pub fn adoucir_jaquette_fond(rgba: &[u8], largeur: u32, hauteur: u32) -> (Vec<u8>, u32, u32) {
    const N: usize = 128;
    let l = largeur.max(1) as usize;
    let h = hauteur.max(1) as usize;
    let mut buf = vec![0.0_f32; N * N * 3];
    if rgba.len() >= l * h * 4 {
        for y in 0..N {
            let sy0 = (y * h) / N;
            let sy1 = (((y + 1) * h) / N).max(sy0 + 1).min(h);
            for x in 0..N {
                let sx0 = (x * l) / N;
                let sx1 = (((x + 1) * l) / N).max(sx0 + 1).min(l);
                let mut sr = 0.0_f32;
                let mut sg = 0.0_f32;
                let mut sb = 0.0_f32;
                let mut nb = 0.0_f32;
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        let i = (sy * l + sx) * 4;
                        sr += rgba[i] as f32;
                        sg += rgba[i + 1] as f32;
                        sb += rgba[i + 2] as f32;
                        nb += 1.0;
                    }
                }
                let inv = 1.0 / nb.max(1.0);
                let o = (y * N + x) * 3;
                buf[o] = sr * inv;
                buf[o + 1] = sg * inv;
                buf[o + 2] = sb * inv;
            }
        }
    }
    // Flou séparable doux (2 passes de rayon 3) pour conserver les formes tout en lissant le grain
    let mut tmp = vec![0.0_f32; N * N * 3];
    for _ in 0..2 {
        for y in 0..N {
            for x in 0..N {
                let mut sr = 0.0_f32;
                let mut sg = 0.0_f32;
                let mut sb = 0.0_f32;
                let mut w = 0.0_f32;
                for dx in -3_i32..=3 {
                    let nx = (x as i32 + dx).clamp(0, (N - 1) as i32) as usize;
                    let k = (4 - dx.abs()) as f32;
                    let i = (y * N + nx) * 3;
                    sr += buf[i] * k;
                    sg += buf[i + 1] * k;
                    sb += buf[i + 2] * k;
                    w += k;
                }
                let o = (y * N + x) * 3;
                tmp[o] = sr / w;
                tmp[o + 1] = sg / w;
                tmp[o + 2] = sb / w;
            }
        }
        for y in 0..N {
            for x in 0..N {
                let mut sr = 0.0_f32;
                let mut sg = 0.0_f32;
                let mut sb = 0.0_f32;
                let mut w = 0.0_f32;
                for dy in -3_i32..=3 {
                    let ny = (y as i32 + dy).clamp(0, (N - 1) as i32) as usize;
                    let k = (4 - dy.abs()) as f32;
                    let i = (ny * N + x) * 3;
                    sr += tmp[i] * k;
                    sg += tmp[i + 1] * k;
                    sb += tmp[i + 2] * k;
                    w += k;
                }
                let o = (y * N + x) * 3;
                buf[o] = sr / w;
                buf[o + 1] = sg / w;
                buf[o + 2] = sb / w;
            }
        }
    }
    let mut out = vec![255_u8; N * N * 4];
    for i in 0..(N * N) {
        out[i * 4] = buf[i * 3].round().clamp(0.0, 255.0) as u8;
        out[i * 4 + 1] = buf[i * 3 + 1].round().clamp(0.0, 255.0) as u8;
        out[i * 4 + 2] = buf[i * 3 + 2].round().clamp(0.0, 255.0) as u8;
        out[i * 4 + 3] = 255;
    }
    (out, N as u32, N as u32)
}

/// Peint la jaquette de la piste en arrière-plan plein cadre (`FullTheme`) en conservant son ratio 1:1
/// (recadrage centré *cover*), puis pose un voile harmonisé aux couleurs de la piste pour garantir la lisibilité.
pub fn peindre_fond_jaquette_full_theme(
    img: &mut Image,
    rep: u32,
    zone: Zone,
    tex_jaquette: Option<Texture>,
    theme: &ThemeBinamp,
) {
    if zone.l <= 1.0 || zone.h <= 1.0 {
        return;
    }
    if let Some(tex) = tex_jaquette {
        // Recadrage proportionnel centré d'une texture carrée 1:1 sur la zone (w, h)
        let (u0, v0, u1, v1) = if zone.l >= zone.h {
            let ratio_v = (zone.h / zone.l).clamp(0.05, 1.0);
            let m = (1.0 - ratio_v) * 0.5;
            (0.0, m, 1.0, 1.0 - m)
        } else {
            let ratio_u = (zone.l / zone.h).clamp(0.05, 1.0);
            let m = (1.0 - ratio_u) * 0.5;
            (m, 0.0, 1.0 - m, 1.0)
        };
        img.vignette(
            tex,
            Vignette {
                rect: [zone.x, zone.y, zone.l, zone.h],
                uv: [u0, v0, u1, v1],
                teinte: Couleur([255, 255, 255, 255]),
                repere: rep,
                lecture: Lecture::Image as u32,
            },
        );
        // Voile chromatique léger pour laisser la jaquette bien nette et reconnaissable tout en protégeant la lisibilité
        let alpha_voile = match (theme.mode, theme.style) {
            (ModeTheme::Sombre, StyleTheme::Hifi | StyleTheme::GoldenHifi) => 0.24,
            (ModeTheme::Sombre, StyleTheme::Papier) => 0.30,
            (ModeTheme::Sombre, StyleTheme::Kinetik) => 0.30,
            (ModeTheme::Sombre, StyleTheme::Nothing) => 0.26,
            (ModeTheme::Sombre, StyleTheme::Classique) => 0.28,
            (ModeTheme::Clair, StyleTheme::Papier) => 0.40,
            (ModeTheme::Clair, _) => 0.36,
        };
        rect(img, rep, zone, theme.fond.alpha(alpha_voile));
    } else {
        // Repli dégradé radial harmonieux lorsque la piste n'a pas de pochette embarquée
        let r = zone.l.max(zone.h) * 0.85;
        img.disque(
            Disque::plein(
                [zone.x + zone.l * 0.25, zone.y + zone.h * 0.20],
                r,
                theme.accent.alpha(0.22),
                rep,
            )
            .degrade(
                theme.accent.alpha(0.22),
                Couleur::TRANSPARENT,
                [0.0, 0.0],
                1.6,
            ),
            Melange::Normal,
        );
    }
}

/// Conservée pour compatibilité de signature ; le repérage par coins de visée
/// est remplacé par les châssis matériels (`cadre_materiel`) et les prises
/// micro-perforées (`grip_perfore`, `poignet_redim_perfore`).
#[inline]
pub fn coins_visee(img: &mut Image, rep: u32, z: Zone, c: Couleur, taille: f32, ep: f32) {
    let _ = (img, rep, z, c, taille, ep);
}

/// Châssis matériel sobre : en `Binamp Classique`, fond droit avec fin biseau supérieur
/// et lèvre inférieure ; en `Papier`, fiche papier arrondie avec ombre douce d'encre.
/// Lorsque la décoration `FullTheme` est active, le fond des panneaux devient légèrement
/// translucide afin que la jaquette en arrière-plan reste perceptible tout en préservant
/// la lisibilité, les bordures, biseaux et ombres du thème choisi.
pub fn cadre_materiel(img: &mut Image, rep: u32, theme: &ThemeBinamp, z: Zone, fond: Couleur) {
    let fond = if theme.full_theme_actif() && fond.0[3] == 255 {
        let alpha = if theme.mode == ModeTheme::Clair { 0.48 } else { 0.44 };
        fond.alpha(alpha)
    } else {
        fond
    };
    if theme.style == StyleTheme::Papier {
        // Feuille de papier massicotée posée sur le bureau : angles droits nets à 90°,
        // double ombre sèche très courte (épaisseur du papier) et fine arête claire haut-gauche.
        let clair = theme.mode == ModeTheme::Clair;
        rect(
            img,
            rep,
            Zone::new(z.x + 2.5, z.y + 3.0, z.l, z.h),
            theme.ombre_encre.alpha(if clair { 0.22 } else { 0.36 }),
        );
        rect(
            img,
            rep,
            Zone::new(z.x + 1.0, z.y + 1.5, z.l, z.h),
            theme.ombre_encre.alpha(if clair { 0.34 } else { 0.48 }),
        );
        cadre(img, rep, z, fond, theme.bord, 1.0);
        // Très fine arête lumineuse sur la tranche haute et gauche de la feuille
        if z.l > 6.0 && z.h > 6.0 {
            let tranche = if clair {
                Couleur([255, 253, 247, 175])
            } else {
                Couleur([225, 218, 200, 34])
            };
            ligne(img, rep, z.x + 1.0, z.y + 1.0, z.droite() - 1.0, z.y + 1.0, tranche, 0.8);
            ligne(img, rep, z.x + 1.0, z.y + 1.0, z.x + 1.0, z.bas() - 1.0, tranche.alpha(0.6), 0.8);
        }
        return;
    }
    if theme.style == StyleTheme::Kinetik {
        let r = theme.rayon_boite(z.l, z.h, theme.rayon_panneau);
        peindre_carte_kinetik(img, rep, theme, z, fond, r, 3.5);
        return;
    }
    if theme.style == StyleTheme::Hifi {
        let r = theme.rayon_boite(z.l, z.h, theme.rayon_panneau);
        cadre_arrondi(img, rep, z, fond, theme.bord_fort, 1.0, r);
        return;
    }
    if theme.style == StyleTheme::GoldenHifi {
        let clair = theme.mode == ModeTheme::Clair;
        let r = theme.rayon_boite(z.l, z.h, theme.rayon_panneau);
        let c_bord = if clair {
            Couleur([174, 142, 78, 225])
        } else {
            Couleur([154, 128, 76, 220])
        };
        cadre_arrondi(img, rep, z, fond, c_bord, 1.15, r);
        if z.l > 8.0 && z.h > 4.0 {
            ligne(
                img,
                rep,
                z.x + r.max(3.0),
                z.y + 1.0,
                z.droite() - r.max(3.0),
                z.y + 1.0,
                if clair {
                    Couleur([255, 250, 236, 175])
                } else {
                    Couleur([238, 208, 146, 82])
                },
                0.9,
            );
        }
        return;
    }
    cadre(img, rep, z, fond, theme.bord, 1.0);
    if z.l <= 2.0 || z.h <= 2.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let biseau_haut = if clair {
        Couleur([255, 255, 255, 166])
    } else {
        Couleur([255, 255, 255, 15])
    };
    let levre_bas = if clair {
        Couleur([0, 0, 0, 20])
    } else {
        Couleur([0, 0, 0, 89])
    };
    rect(img, rep, Zone::new(z.x + 1.0, z.y + 1.0, z.l - 2.0, 1.0), biseau_haut);
    if z.h > 3.0 {
        rect(img, rep, Zone::new(z.x + 1.0, z.bas() - 2.0, z.l - 2.0, 1.0), levre_bas);
    }
}

/// Empile un micro-point usiné fin avec atténuation `opacite` (0..=1) pour le fondu aux extrémités :
/// lèvre spéculaire inférieure droite et puits sombre net, lisible en thème sombre comme en thème clair.
#[inline]
fn ajouter_point_motif(
    out: &mut Vec<Disque>,
    rep: u32,
    clair: bool,
    cx: f32,
    cy: f32,
    r: f32,
    opacite: f32,
) {
    let op = opacite.clamp(0.0, 1.0);
    if op < 0.04 {
        return;
    }
    let (speculaire, puits) = if clair {
        (
            Couleur([255, 255, 255, (180.0 * op).round() as u8]),
            Couleur([62, 64, 70, (148.0 * op).round() as u8]),
        )
    } else {
        (
            Couleur([205, 214, 228, (112.0 * op).round() as u8]),
            Couleur([4, 5, 8, (225.0 * op).round() as u8]),
        )
    };
    out.push(Disque::plein([cx + 0.35, cy + 0.45], r * 0.96, speculaire, rep));
    out.push(Disque::plein([cx, cy], r, puits, rep));
}

/// Fondu doux aux deux extrémités d'un motif linéaire (`t` dans `0..=1`).
#[inline]
fn enveloppe_extrems(t: f32) -> f32 {
    let bord = t.min(1.0 - t);
    let u = (bord / 0.28).clamp(0.0, 1.0);
    // Smoothstep cubique : 0.06 aux bouts -> 1.0 sur le cœur
    0.06 + 0.94 * (u * u * (3.0 - 2.0 * u))
}

/// Motif ergonomique micro-perforé fin et régulier, intégré directement dans la matière du châssis
/// (sans boîte ni platine rapportée) avec fondu progressif aux extrémités.
pub fn grip_perfore(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    colonnes: usize,
    rangees: usize,
    quinconce: bool,
) {
    if theme.style == StyleTheme::Papier || colonnes == 0 || rangees == 0 || z.l < 4.0 || z.h < 4.0 {
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let horizontal = z.l >= z.h;

    // Entraxe fin et strictement régulier adapté à la zone, sans écraser ni étirer
    let pas_cible = 3.8_f32;
    let r = 0.88_f32;

    let (nb_col, nb_lig) = if horizontal {
        let max_c = ((z.l - 2.0) / pas_cible).floor().max(1.0) as usize;
        let c = colonnes.max(max_c).min(max_c);
        let max_l = ((z.h - 2.0) / pas_cible).floor().max(1.0) as usize;
        (c.max(1), rangees.min(max_l).max(1))
    } else {
        let max_c = ((z.l - 2.0) / pas_cible).floor().max(1.0) as usize;
        let max_l = ((z.h - 2.0) / pas_cible).floor().max(1.0) as usize;
        let l = rangees.max(max_l).min(max_l);
        (colonnes.min(max_c).max(1), l.max(1))
    };

    let decale_quinconce = quinconce && nb_lig > 1 && nb_col > 1;
    let pas_x = pas_cible;
    let pas_y = pas_cible;

    let spans_x = if nb_col > 1 {
        (nb_col - 1) as f32 + if decale_quinconce { 0.5 } else { 0.0 }
    } else {
        0.0
    };
    let spans_y = if nb_lig > 1 { (nb_lig - 1) as f32 } else { 0.0 };

    let largeur_grille = spans_x * pas_x;
    let hauteur_grille = spans_y * pas_y;
    let ox = z.x + (z.l - largeur_grille) * 0.5;
    let oy = z.y + (z.h - hauteur_grille) * 0.5;

    let mut disques = Vec::with_capacity(nb_col * nb_lig * 2);
    for lig in 0..nb_lig {
        let dec_x = if decale_quinconce && lig % 2 == 1 {
            pas_x * 0.5
        } else {
            0.0
        };
        let cy = oy + lig as f32 * pas_y;
        for col in 0..nb_col {
            let cx = ox + col as f32 * pas_x + dec_x;
            let t_axe = if horizontal {
                if nb_col <= 1 {
                    0.5
                } else {
                    (cx - ox) / largeur_grille.max(1.0)
                }
            } else if nb_lig <= 1 {
                0.5
            } else {
                (cy - oy) / hauteur_grille.max(1.0)
            };
            let op = enveloppe_extrems(t_axe);
            ajouter_point_motif(&mut disques, rep, clair, cx, cy, r, op);
        }
    }
    img.disques(&disques, Melange::Normal);
}

/// Poignée triangulaire fine de redimensionnement en bas à droite d'une fenêtre :
/// micro-points réguliers en 4 + 3 + 2 + 1 avec léger fondu vers les pointes.
pub fn poignet_redim_perfore(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    coin_bas_droite: [f32; 2],
) {
    let [x1, y1] = coin_bas_droite;
    if theme.style == StyleTheme::Papier {
        // Deux fins traits obliques d'encre douce dans le coin bas-droit (sobre et lisible)
        let c = theme.texte_discret.alpha(0.65);
        ligne(img, rep, x1 - 11.0, y1 - 4.0, x1 - 4.0, y1 - 11.0, c, 1.15);
        ligne(img, rep, x1 - 7.0, y1 - 4.0, x1 - 4.0, y1 - 7.0, c, 1.15);
        return;
    }
    let clair = theme.mode == ModeTheme::Clair;
    let marge = 3.5_f32;
    let pas = 3.3_f32;
    let r = 0.82_f32;

    let mut disques = Vec::with_capacity(20);
    for lig in 0..4 {
        let nb = 4 - lig;
        let cy = y1 - marge - lig as f32 * pas;
        for col in 0..nb {
            let cx = x1 - marge - col as f32 * pas;
            let dist = (lig + col) as f32 / 3.0;
            let op = (1.0 - dist * 0.58).clamp(0.28, 1.0);
            ajouter_point_motif(&mut disques, rep, clair, cx, cy, r, op);
        }
    }
    img.disques(&disques, Melange::Normal);
}

/// Pose un texte sur une ligne à `(x, y)` (origine haut-gauche).
#[allow(clippy::too_many_arguments)]
pub fn texte(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    contenu: &str,
    famille: &str,
    taille: f32,
    graisse: f32,
    x: f32,
    y: f32,
    couleur: Couleur,
    densite: f32,
) -> f32 {
    if contenu.is_empty() {
        return 0.0;
    }
    let style = StyleTexte::new(famille, taille, graisse);
    let p = toile.paragraphe(contenu, &style);
    let largeur = p.largeur;
    toile.poser(img, &p, rep, Vec2::new(x, y), couleur, densite, 1.0);
    largeur
}

/// Pose un texte centré horizontalement et verticalement dans `z`.
#[allow(clippy::too_many_arguments)]
pub fn texte_centre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    contenu: &str,
    famille: &str,
    taille: f32,
    graisse: f32,
    z: Zone,
    couleur: Couleur,
    densite: f32,
) {
    if contenu.is_empty() {
        return;
    }
    let style = StyleTexte::new(famille, taille, graisse);
    let p = toile.paragraphe(contenu, &style);
    let ox = z.x + (z.l - p.largeur) * 0.5;
    let oy = z.y + (z.h - p.hauteur) * 0.5;
    toile.poser(img, &p, rep, Vec2::new(ox, oy), couleur, densite, 1.0);
}

/// Pose un texte aligné à droite dans `z`, centré verticalement.
#[allow(clippy::too_many_arguments)]
pub fn texte_droite(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    contenu: &str,
    famille: &str,
    taille: f32,
    graisse: f32,
    z: Zone,
    marge_droite: f32,
    couleur: Couleur,
    densite: f32,
) {
    if contenu.is_empty() {
        return;
    }
    let style = StyleTexte::new(famille, taille, graisse);
    let p = toile.paragraphe(contenu, &style);
    let ox = z.droite() - marge_droite - p.largeur;
    let oy = z.y + (z.h - p.hauteur) * 0.5;
    toile.poser(img, &p, rep, Vec2::new(ox, oy), couleur, densite, 1.0);
}

/// Légère ombre portée multi-couches sous une modale ou un panneau flottant,
/// pour percevoir immédiatement qui est au-dessus et qui est en dessous.
pub fn ombre_portee(img: &mut Image, rep: u32, z: Zone, clair: bool) {
    let base_alpha = if clair { 18.0_f32 } else { 36.0_f32 };
    // Cinq couches progressives décalées vers le bas : ombre douce, propre, non baveuse
    let couches: [(f32, f32, f32); 5] = [
        (2.0, 3.0, 1.0),
        (5.0, 6.0, 0.72),
        (9.0, 10.0, 0.48),
        (14.0, 15.0, 0.28),
        (20.0, 21.0, 0.14),
    ];
    for (etendue, dy, poids) in couches {
        let a = (base_alpha * poids).round().clamp(1.0, 255.0) as u8;
        rect(
            img,
            rep,
            Zone::new(
                z.x - etendue,
                z.y + dy - etendue * 0.45,
                z.l + etendue * 2.0,
                z.h + etendue * 1.45,
            ),
            Couleur([0, 0, 0, a]),
        );
    }
}

/// Ombre portée adaptée au thème actif :
/// - `Binamp Classique` : ombre multi-couches douce.
/// - `Papier` : ombre d'imprimerie nette décalée (style affiche / Timplanning).
pub fn ombre_portee_theme(img: &mut Image, rep: u32, theme: &ThemeBinamp, z: Zone) {
    if theme.style == StyleTheme::Papier {
        rect(
            img,
            rep,
            Zone::new(z.x + 4.0, z.y + 4.5, z.l, z.h),
            theme.ombre_encre,
        );
        return;
    }
    ombre_portee(img, rep, z, theme.mode == ModeTheme::Clair);
}

/// Légère lueur douce (glow) autour d'un élément couleur d'accent (bouton, indicateur,
/// barre ou repère), pilotée par `theme.glow_accent` et désactivée en budget Sobre ou thème Papier.
pub fn lueur_rect(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    couleur: Couleur,
    intensite: f32,
) {
    if theme.style == StyleTheme::Papier {
        return;
    }
    let g = (theme.glow_accent * intensite).clamp(0.0, 1.2);
    if g <= 0.02 || theme.budget == BudgetGraphique::Sobre || z.l <= 0.5 || z.h <= 0.5 {
        return;
    }
    let atten = if theme.mode == ModeTheme::Clair { 0.55 } else { 1.0 };
    let couches: [(f32, f32); 3] = [(1.8, 0.22), (4.2, 0.11), (7.5, 0.045)];
    for (etendue, poids) in couches {
        let a = (poids * g * atten).clamp(0.0, 0.42);
        if a > 0.008 {
            rect(
                img,
                rep,
                Zone::new(
                    z.x - etendue,
                    z.y - etendue,
                    z.l + 2.0 * etendue,
                    z.h + 2.0 * etendue,
                ),
                couleur.alpha(a),
            );
        }
    }
}

/// Onglet / bascule : minimaliste droit en `Binamp Classique`, pastille papier arrondie en `Papier`.
#[allow(clippy::too_many_arguments)]
pub fn onglet_minimal(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    libelle: &str,
    actif: bool,
    survole: bool,
    densite: f32,
) {
    if theme.style == StyleTheme::Papier {
        // Intercalaire / cavalier de dossier papier à angles droits nets (zéro pilule arrondie)
        let (fond, bord, encre) = if survole {
            (theme.bouton_survol, theme.accent, theme.bouton_texte_survol)
        } else if actif {
            (theme.surface_haute, theme.bord_fort, theme.texte)
        } else {
            (Couleur::TRANSPARENT, theme.bord.alpha(0.55), theme.texte_secondaire)
        };
        if actif || survole {
            rect(
                img,
                rep,
                Zone::new(z.x + 1.0, z.y + 1.5, z.l, z.h),
                theme.ombre_encre.alpha(0.24),
            );
        }
        cadre(img, rep, z, fond, bord, if actif { 1.0 } else { 0.75 });
        if actif && !survole {
            // Fin trait d'encre accent au sommet de l'intercalaire actif
            rect(img, rep, Zone::new(z.x, z.y, z.l, 2.2), theme.accent);
        }
        texte_centre(
            toile,
            img,
            rep,
            libelle,
            &theme.police_mono,
            9.4,
            if actif { 700.0 } else { 600.0 },
            z,
            encre,
            densite,
        );
        return;
    }

    if theme.style == StyleTheme::Kinetik {
        // Onglet stylisé SANS conteneur : micro-logo géométrique + texte fort + conduit souligné à bille
        let pal = theme.couleurs_kinetik();
        let c_encre = encre_contour_kinetik(theme);
        let col_ong = match libelle {
            "VISU" | "TONALITÉ" => pal[2],
            "FX" | "COMPRESSEUR" => pal[1],
            "PLAYLIST" | "STÉRÉO" => pal[3],
            _ => pal[0],
        };
        let cy = z.y + z.h * 0.5;
        let ix = z.x + 8.0;
        let c_ic = if actif || survole { col_ong } else { theme.texte_discret };
        match libelle {
            "VISU" => {
                img.disque(Disque::plein([ix, cy], 4.2, c_encre, rep), Melange::Normal);
                img.disque(Disque::plein([ix, cy], 2.8, c_ic, rep), Melange::Normal);
            }
            "FX" | "COMPRESSEUR" | "EQ" => {
                img.polygone(
                    rep,
                    &[
                        [ix, cy - 4.4, 0.0],
                        [ix + 4.4, cy, 0.0],
                        [ix, cy + 4.4, 0.0],
                        [ix - 4.4, cy, 0.0],
                    ],
                    c_ic,
                );
            }
            "PLAYLIST" => {
                for k in 0..3 {
                    let yk = cy - 3.2 + k as f32 * 3.0;
                    rect(img, rep, Zone::new(ix - 3.6, yk, 7.2 - k as f32 * 1.4, 1.8), c_ic);
                }
            }
            _ => {
                img.disque(Disque::plein([ix, cy], 3.2, c_ic, rep), Melange::Normal);
            }
        }
        let z_txt = Zone::new(z.x + 15.0, z.y, (z.l - 17.0).max(12.0), z.h);
        let encre = if survole {
            col_ong
        } else if actif {
            theme.texte
        } else {
            theme.texte_secondaire
        };
        texte_centre(
            toile,
            img,
            rep,
            libelle,
            &theme.police_mono,
            9.2,
            if actif || survole { 800.0 } else { 700.0 },
            z_txt,
            encre,
            densite,
        );
        // Conduit souligné sans boîte autour
        let y_sol = z.bas() - 1.5;
        if actif || survole {
            ligne(img, rep, z.x + 4.0, y_sol, z.droite() - 4.0, y_sol, col_ong, 2.6);
            img.disque(Disque::plein([z.droite() - 4.0, y_sol], 2.6, c_encre, rep), Melange::Normal);
            img.disque(Disque::plein([z.droite() - 4.0, y_sol], 1.7, col_ong, rep), Melange::Normal);
        } else {
            ligne(img, rep, z.x + 8.0, y_sol, z.droite() - 8.0, y_sol, c_encre.alpha(0.18), 1.0);
        }
        return;
    }

    if theme.style == StyleTheme::Hifi {
        peindre_corps_bouton_hifi(img, rep, theme, z, actif, survole, true);
        let encre = if actif {
            theme.accent
        } else if survole {
            theme.texte
        } else {
            theme.texte_secondaire
        };
        let z_txt = if actif && z.l >= 44.0 {
            Zone::new(z.x + 8.0, z.y, (z.l - 8.0).max(8.0), z.h)
        } else {
            z
        };
        texte_centre(
            toile,
            img,
            rep,
            libelle,
            &theme.police_mono,
            9.2,
            if actif { 700.0 } else { 600.0 },
            z_txt,
            encre,
            densite,
        );
        return;
    }

    let (fond, encre) = if survole {
        (theme.bouton_survol, theme.bouton_texte_survol)
    } else if actif {
        (theme.surface_haute, theme.texte)
    } else {
        (Couleur::TRANSPARENT, theme.texte_secondaire)
    };
    if survole {
        lueur_rect(img, rep, theme, z, theme.accent, 0.85);
    }
    if fond != Couleur::TRANSPARENT {
        rect(img, rep, z, fond);
    }
    if actif && !survole {
        let repere = Zone::new(z.x, z.bas() - 2.0, z.l, 2.0);
        lueur_rect(img, rep, theme, repere, theme.accent, 0.75);
        rect(img, rep, repere, theme.accent);
    }
    texte_centre(
        toile,
        img,
        rep,
        libelle,
        &theme.police_mono,
        9.5,
        if actif { 700.0 } else { 500.0 },
        z,
        encre,
        densite,
    );
}

/// Bouton plein : angles droits + glow en `Binamp Classique`, pastille organique imprimée en `Papier`.
#[allow(clippy::too_many_arguments)]
pub fn bouton_texte(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    libelle: &str,
    actif: bool,
    survole: bool,
    mono: bool,
    taille_texte: f32,
    densite: f32,
) {
    if theme.style == StyleTheme::Kinetik {
        // Bouton SANS CONTENEUR lourd : glyphe pur pour icônes, ou puce géométrique + texte fort + trait souligné
        let pal = theme.couleurs_kinetik();
        let c_encre = encre_contour_kinetik(theme);
        let idx = libelle.bytes().fold(0usize, |a, b| a.wrapping_add(b as usize)) % 4;
        let col = if actif { pal[0] } else { pal[idx] };
        let fam = if mono { &theme.police_mono } else { &theme.police_sans };

        if z.l <= 26.0 {
            let c_sym = if survole {
                pal[1]
            } else if actif {
                pal[0]
            } else {
                theme.texte_secondaire
            };
            if survole || actif {
                let [cx, cy] = z.centre();
                let r = (z.l.min(z.h) * 0.42).max(6.0);
                img.disque(Disque::plein([cx, cy], r, c_sym.alpha(0.18), rep), Melange::Normal);
            }
            texte_centre(
                toile,
                img,
                rep,
                libelle,
                fam,
                taille_texte + if survole { 0.8 } else { 0.0 },
                800.0,
                z,
                c_sym,
                densite,
            );
            return;
        }

        // Bouton texte sans boîte : puce géométrique à gauche (si largeur suffisante) + libellé + conduit souligné
        let cy = z.y + z.h * 0.5;
        let avec_puce = z.l >= 48.0;
        let z_txt = if avec_puce {
            let px = z.x + 7.5;
            let c_p = if actif || survole { col } else { col.alpha(0.72) };
            if idx % 2 == 0 {
                img.disque(Disque::plein([px, cy], 3.0, c_encre, rep), Melange::Normal);
                img.disque(Disque::plein([px, cy], 2.0, c_p, rep), Melange::Normal);
            } else {
                img.polygone(
                    rep,
                    &[[px, cy - 3.4, 0.0], [px + 3.4, cy, 0.0], [px, cy + 3.4, 0.0], [px - 3.4, cy, 0.0]],
                    c_p,
                );
            }
            Zone::new(z.x + 12.0, z.y, (z.l - 14.0).max(12.0), z.h)
        } else {
            z
        };
        let c_txt = if survole {
            col
        } else if actif {
            theme.texte
        } else {
            theme.texte_secondaire
        };
        texte_centre(
            toile,
            img,
            rep,
            libelle,
            fam,
            taille_texte,
            if actif || survole { 800.0 } else { 700.0 },
            z_txt,
            c_txt,
            densite,
        );
        let y_sol = z.bas() - 1.5;
        if actif {
            ligne(img, rep, z.x + 4.0, y_sol, z.droite() - 4.0, y_sol, col, 2.6);
            img.disque(Disque::plein([z.droite() - 4.0, y_sol], 2.2, col, rep), Melange::Normal);
        } else if survole {
            ligne(img, rep, z.x + 4.0, y_sol, z.droite() - 4.0, y_sol, col, 2.0);
        } else {
            ligne(img, rep, z.x + 6.0, y_sol, z.droite() - 6.0, y_sol, c_encre.alpha(0.22), 1.0);
        }
        return;
    }

    if theme.style == StyleTheme::Hifi {
        let afficher_led = actif && z.l >= 38.0;
        peindre_corps_bouton_hifi(img, rep, theme, z, actif, survole, afficher_led);
        let encre = if actif {
            theme.accent
        } else if survole {
            theme.texte
        } else {
            theme.texte
        };
        let fam = if mono { &theme.police_mono } else { &theme.police_sans };
        let z_txt = if afficher_led {
            Zone::new(z.x + 8.0, z.y, (z.l - 8.0).max(8.0), z.h)
        } else {
            z
        };
        texte_centre(
            toile,
            img,
            rep,
            libelle,
            fam,
            taille_texte,
            if actif { 700.0 } else { 600.0 },
            z_txt,
            encre,
            densite,
        );
        return;
    }

    if theme.style == StyleTheme::GoldenHifi {
        let clair = theme.mode == ModeTheme::Clair;
        let r = theme.rayon_boite(z.l, z.h, theme.rayon_bouton);
        let (fond, bord, encre) = if survole {
            (theme.bouton_survol, theme.bord_fort, theme.bouton_texte_survol)
        } else if actif {
            if clair {
                (Couleur([210, 222, 240, 255]), Couleur([174, 134, 54, 245]), Couleur([24, 28, 38, 255]))
            } else {
                (Couleur([38, 46, 64, 255]), theme.accent, theme.accent)
            }
        } else if clair {
            (Couleur([224, 232, 244, 255]), Couleur([170, 144, 92, 220]), theme.texte)
        } else {
            (Couleur([24, 32, 46, 255]), Couleur([128, 106, 66, 215]), theme.texte)
        };
        if actif || survole {
            lueur_rect(img, rep, theme, z, theme.accent, if survole { 0.85 } else { 0.55 });
        }
        cadre_arrondi(img, rep, z, fond, bord, 1.0, r);
        if z.l > 6.0 && z.h > 6.0 && !survole {
            ligne(
                img,
                rep,
                z.x + 2.0,
                z.y + 1.0,
                z.droite() - 2.0,
                z.y + 1.0,
                Couleur([255, 246, 222, if clair { 155 } else { 42 }]),
                0.85,
            );
        }
        if actif && !survole && z.l >= 24.0 {
            let lw = (z.l * 0.44).clamp(6.0, 18.0);
            rect_arrondi(
                img,
                rep,
                Zone::new(z.x + (z.l - lw) * 0.5, z.bas() - 2.4, lw, 1.5),
                theme.accent,
                0.8,
            );
        }
        let fam = if mono { &theme.police_mono } else { &theme.police_sans };
        texte_centre(
            toile,
            img,
            rep,
            libelle,
            fam,
            taille_texte,
            if actif { 700.0 } else { 600.0 },
            z,
            encre,
            densite,
        );
        return;
    }

    if theme.style == StyleTheme::Papier {
        // Étiquette bristol / tampon d'imprimerie massicoté à 90° (jamais d'arrondi)
        let (fond, encre, bord) = if survole {
            (theme.bouton_survol, theme.bouton_texte_survol, theme.accent)
        } else if actif {
            (theme.accent, theme.bouton_texte_survol, theme.bord_fort)
        } else {
            (theme.bouton_fond, theme.texte, theme.bord)
        };
        rect(
            img,
            rep,
            Zone::new(z.x + 1.0, z.y + 1.5, z.l, z.h),
            theme.ombre_encre.alpha(if actif || survole { 0.34 } else { 0.18 }),
        );
        cadre(img, rep, z, fond, bord, if actif { 1.1 } else { 0.9 });
        if actif && !survole && z.l > 10.0 && z.h > 10.0 {
            // Fin cadre intérieur façon tampon encreur
            cadre(img, rep, z.retrait(2.2), Couleur::TRANSPARENT, encre.alpha(0.35), 0.7);
        }
        let fam = if mono { &theme.police_mono } else { &theme.police_sans };
        texte_centre(
            toile,
            img,
            rep,
            libelle,
            fam,
            taille_texte,
            if actif { 700.0 } else { 600.0 },
            z,
            encre,
            densite,
        );
        return;
    }

    let (fond, encre, bord) = if survole {
        (theme.bouton_survol, theme.bouton_texte_survol, theme.accent_vif)
    } else if actif {
        (theme.accent, theme.bouton_texte_survol, theme.accent)
    } else {
        (theme.bouton_fond, theme.texte, theme.bord)
    };
    if actif || survole {
        lueur_rect(img, rep, theme, z, theme.accent, if survole { 1.0 } else { 0.8 });
    }
    let r = theme.rayon_boite(z.l, z.h, theme.rayon_bouton);
    cadre_arrondi(img, rep, z, fond, bord, 1.0, r);
    let fam = if mono {
        &theme.police_mono
    } else {
        &theme.police_sans
    };
    texte_centre(toile, img, rep, libelle, fam, taille_texte, 600.0, z, encre, densite);
}

/// Peint le logotype minimaliste de Binamp : une forme d'onde continue, large et légèrement
/// tassée, aux courbes parfaitement arrondies sans angles et sur fond transparent, dans la couleur d'accent.
pub fn peindre_logo_binamp(img: &mut Image, rep: u32, theme: &ThemeBinamp, z: Zone) {
    if z.l < 8.0 || z.h < 8.0 {
        return;
    }
    let cy = z.y + z.h * 0.5;
    let accent = theme.accent;

    // Forme d'onde large et tassée (courbes rondes, zéro angle, fond transparent)
    let marge_x = (z.l * 0.04).max(1.2);
    let l_utile = (z.l - 2.0 * marge_x).max(6.0);
    let amp = z.h * 0.28;
    let ep = (z.h * 0.125).clamp(1.7, 3.2);
    let r_joint = ep * 0.5;

    let nb_pts = 44usize;
    let mut pts = Vec::with_capacity(nb_pts);
    let mut joints = Vec::with_capacity(nb_pts);
    for i in 0..nb_pts {
        let u = i as f32 / (nb_pts - 1) as f32;
        let s = (u - 0.5) * 2.0; // -1..=1
        let env = (-2.35 * s * s).exp();
        let onde = (s * std::f32::consts::PI * 1.65).cos() * env;
        let px = z.x + marge_x + u * l_utile;
        let py = cy - onde * amp;
        pts.push([px, py]);
        joints.push(Disque::plein([px, py], r_joint, accent, rep));
    }

    if theme.glow_accent > 0.04 && theme.budget != BudgetGraphique::Sobre {
        let a_glow = (0.20 * theme.glow_accent * if theme.mode == ModeTheme::Clair { 0.55 } else { 1.0 })
            .clamp(0.0, 0.30);
        let c_glow = accent.alpha(a_glow);
        let ep_glow = ep * 2.3;
        for w in pts.windows(2) {
            ligne(img, rep, w[0][0], w[0][1], w[1][0], w[1][1], c_glow, ep_glow);
        }
    }

    for w in pts.windows(2) {
        ligne(img, rep, w[0][0], w[0][1], w[1][0], w[1][1], accent, ep);
    }
    img.disques(&joints, Melange::Normal);
}

/// Bouton carré portant un pictogramme vectoriel « Détacher » (flèche sortante) ou « Ancrer » (flèche rentrante).
fn bouton_icone_detacher(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    est_detache: bool,
    survole: bool,
) {
    let encre = if theme.style == StyleTheme::Kinetik {
        let pal = theme.couleurs_kinetik();
        if survole {
            let [cx, cy] = z.centre();
            img.disque(Disque::plein([cx, cy], (z.l.min(z.h) * 0.44).max(6.0), pal[2].alpha(0.20), rep), Melange::Normal);
            pal[2]
        } else {
            theme.texte_secondaire
        }
    } else if theme.style == StyleTheme::Hifi {
        peindre_corps_bouton_hifi(img, rep, theme, z, false, survole, false);
        if survole { theme.accent } else { theme.texte_secondaire }
    } else if theme.style == StyleTheme::GoldenHifi {
        let clair = theme.mode == ModeTheme::Clair;
        let r = theme.rayon_boite(z.l, z.h, theme.rayon_bouton);
        let (fond, bord, encre) = if survole {
            (theme.bouton_survol, theme.bord_fort, theme.bouton_texte_survol)
        } else if clair {
            (Couleur([224, 232, 244, 255]), Couleur([170, 144, 92, 220]), theme.texte_secondaire)
        } else {
            (Couleur([24, 32, 46, 255]), Couleur([128, 106, 66, 215]), theme.texte_secondaire)
        };
        cadre_arrondi(img, rep, z, fond, bord, 1.0, r);
        encre
    } else {
        let (fond, encre, bord) = if survole {
            (theme.bouton_survol, theme.bouton_texte_survol, theme.accent_vif)
        } else {
            (theme.bouton_fond, theme.texte_secondaire, theme.bord)
        };
        let r = theme.rayon_boite(z.l, z.h, theme.rayon_bouton);
        cadre_arrondi(img, rep, z, fond, bord, 1.0, r);
        encre
    };

    let [cx, cy] = z.centre();
    let s = (z.l.min(z.h) * 0.28).clamp(3.6, 5.4);
    let x0 = cx - s;
    let y0 = cy - s;
    let x1 = cx + s;
    let y1 = cy + s;
    let ep = 1.25;

    if !est_detache {
        // Icône Détacher : cadre ouvert en haut-droite + flèche sortante ↗
        ligne(img, rep, x0, y0, cx - s * 0.1, y0, encre, ep); // haut gauche
        ligne(img, rep, x0, y0, x0, y1, encre, ep); // gauche
        ligne(img, rep, x0, y1, x1, y1, encre, ep); // bas
        ligne(img, rep, x1, y1, x1, cy + s * 0.1, encre, ep); // droite bas
        // Flèche sortante vers (x1, y0)
        ligne(img, rep, cx - s * 0.15, cy + s * 0.15, x1, y0, encre, ep);
        ligne(img, rep, x1 - s * 0.72, y0, x1, y0, encre, ep);
        ligne(img, rep, x1, y0, x1, y0 + s * 0.72, encre, ep);
    } else {
        // Icône Réancrer : cadre complet + flèche rentrante ↙
        ligne(img, rep, x0, y0, x1, y0, encre, ep);
        ligne(img, rep, x0, y0, x0, y1, encre, ep);
        ligne(img, rep, x0, y1, x1, y1, encre, ep);
        ligne(img, rep, x1, y0, x1, y1, encre, ep);
        // Petite flèche rentrante vers le coin bas-gauche interne
        let ax0 = x1 - 1.2;
        let ay0 = y0 + 1.2;
        let ax1 = x0 + 2.2;
        let ay1 = y1 - 2.2;
        ligne(img, rep, ax0, ay0, ax1, ay1, encre, ep);
        ligne(img, rep, ax1, ay1, ax1 + s * 0.65, ay1, encre, ep);
        ligne(img, rep, ax1, ay1, ax1, ay1 - s * 0.65, encre, ep);
    }
}

/// En-tête d'un panneau modulaire avec titre, bouton icône détacher et bouton masquer.
/// Retourne `(zone_detacher, zone_masquer)`.
#[allow(clippy::too_many_arguments)]
pub fn entete_panneau(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    code: &str,
    titre: &str,
    est_detache: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> (Zone, Zone) {
    let bh = (z.h - 6.0).max(16.0);
    let by = z.y + (z.h - bh) * 0.5;
    let z_masquer = Zone::new(z.droite() - 26.0, by, 22.0, bh);
    let z_detacher = Zone::new(z_masquer.x - 26.0, by, 22.0, bh);
    let s_det = survol.is_some_and(|[px, py]| z_detacher.contient(px, py));
    let s_mas = survol.is_some_and(|[px, py]| z_masquer.contient(px, py));

    if theme.style == StyleTheme::Kinetik {
        // En-tête de volet SANS conteneur plein : conduit coloré + forme géométrique signature + titre net
        let c_band = match code {
            "02" => couleur_volet_kinetik(theme, 2),
            "03" => couleur_volet_kinetik(theme, 1),
            "04" => couleur_volet_kinetik(theme, 3),
            _ => couleur_volet_kinetik(theme, 0),
        };
        let c_encre = encre_contour_kinetik(theme);
        // Conduit-ligne inférieur bicolore avec pastille-bille
        let y_sep = z.bas() - 1.0;
        ligne(img, rep, z.x + 10.0, y_sep, z.droite() - 10.0, y_sep, c_encre.alpha(0.22), 1.4);
        let l_seg = (z.l * 0.34).clamp(48.0, 180.0);
        ligne(img, rep, z.x + 10.0, y_sep, z.x + 10.0 + l_seg, y_sep, c_band, 2.8);
        img.disque(Disque::plein([z.x + 10.0 + l_seg, y_sep], 3.2, c_encre, rep), Melange::Normal);
        img.disque(Disque::plein([z.x + 10.0 + l_seg, y_sep], 2.0, c_band, rep), Melange::Normal);

        // Forme géométrique signature du volet à gauche du titre
        let px = z.x + 16.0;
        let py = z.y + z.h * 0.48;
        if code == "03" {
            cadre_arrondi(img, rep, Zone::new(px - 4.8, py - 4.8, 9.6, 9.6), c_band, c_encre, 1.4, 2.0);
        } else if code == "04" {
            img.polygone(
                rep,
                &[[px, py - 5.4, 0.0], [px + 5.4, py, 0.0], [px, py + 5.4, 0.0], [px - 5.4, py, 0.0]],
                c_band,
            );
        } else {
            img.disque(Disque::plein([px, py], 5.0, c_encre, rep), Melange::Normal);
            img.disque(Disque::plein([px, py], 3.5, c_band, rep), Melange::Normal);
        }
        let titre_propre = titre.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        texte(
            toile,
            img,
            rep,
            titre_propre,
            &theme.police_mono,
            10.2,
            800.0,
            z.x + 28.0,
            z.y + (z.h - 13.0) * 0.5,
            theme.texte,
            densite,
        );
        let bh_k = (z.h - 6.0).clamp(16.0, 22.0);
        let by_k = z.y + (z.h - bh_k) * 0.5;
        let z_mas_k = Zone::new(z.droite() - bh_k - 6.0, by_k, bh_k, bh_k);
        let z_det_k = Zone::new(z_mas_k.x - bh_k - 4.0, by_k, bh_k, bh_k);
        let s_det_k = survol.is_some_and(|[px, py]| z_det_k.contient(px, py));
        let s_mas_k = survol.is_some_and(|[px, py]| z_mas_k.contient(px, py));
        bouton_icone_detacher(img, rep, theme, z_det_k, est_detache, s_det_k);
        bouton_texte(
            toile, img, rep, theme, z_mas_k, "×", false, s_mas_k, true, 12.0, densite,
        );
        return (z_det_k, z_mas_k);
    }

    if theme.style == StyleTheme::Papier {
        // En-tête de fiche de papeterie : filet vertical d'encre colorée (carré, zéro pastille ronde),
        // double filet d'imprimerie sous le titre, et boutons carrés nets à 90°.
        let c_repere = match (code, theme.mode) {
            ("02", ModeTheme::Clair) => Couleur([42, 74, 122, 255]),   // Encre Plume
            ("02", ModeTheme::Sombre) => Couleur([128, 166, 224, 255]),
            ("03", ModeTheme::Clair) => Couleur([188, 56, 36, 255]),   // Vermillon Tampon
            ("03", ModeTheme::Sombre) => Couleur([232, 88, 56, 255]),
            ("04", ModeTheme::Clair) => Couleur([44, 106, 68, 255]),   // Vert Sapin
            ("04", ModeTheme::Sombre) => Couleur([124, 198, 142, 255]),
            _ => theme.accent,
        };
        // Double filet fin d'imprimerie sous l'en-tête de la feuille
        ligne(
            img,
            rep,
            z.x + 10.0,
            z.bas() - 2.0,
            z.droite() - 10.0,
            z.bas() - 2.0,
            theme.bord_fort.alpha(0.55),
            0.9,
        );
        ligne(
            img,
            rep,
            z.x + 10.0,
            z.bas(),
            z.droite() - 10.0,
            z.bas(),
            theme.bord.alpha(0.75),
            0.7,
        );
        // Repère vertical carré d'encre (marque-page / onglet)
        rect(
            img,
            rep,
            Zone::new(z.x + 10.0, z.y + (z.h - 11.0) * 0.5, 3.0, 11.0),
            c_repere,
        );
        let titre_propre = titre.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        texte(
            toile,
            img,
            rep,
            titre_propre,
            &theme.police_mono,
            10.5,
            700.0,
            z.x + 19.0,
            z.y + (z.h - 13.0) * 0.5,
            theme.texte,
            densite,
        );
        let z_mas_r = Zone::new(z.droite() - bh - 8.0, by, bh, bh);
        let z_det_r = Zone::new(z_mas_r.x - bh - 4.0, by, bh, bh);
        let s_det_r = survol.is_some_and(|[px, py]| z_det_r.contient(px, py));
        let s_mas_r = survol.is_some_and(|[px, py]| z_mas_r.contient(px, py));
        bouton_icone_detacher(img, rep, theme, z_det_r, est_detache, s_det_r);
        bouton_texte(
            toile, img, rep, theme, z_mas_r, "×", false, s_mas_r, true, 11.5, densite,
        );
        return (z_det_r, z_mas_r);
    }

    if theme.style == StyleTheme::GoldenHifi {
        // En-tête haute couture Golden Hi-Fi : bandeau bleu-nuit (Sombre) ou chrome-azur (Clair)
        // avec double filet doré fin, diode dorée lumineuse et titre propre sans crochets.
        let clair = theme.mode == ModeTheme::Clair;
        rect(
            img,
            rep,
            Zone::new(z.x + 1.0, z.y + 1.0, (z.l - 2.0).max(0.0), (z.h - 1.0).max(1.0)),
            if clair {
                Couleur([222, 230, 242, 235])
            } else {
                Couleur([15, 24, 40, 240])
            },
        );
        // Fin reflet doré sur l'arête supérieure
        ligne(
            img,
            rep,
            z.x + 6.0,
            z.y + 1.0,
            z.droite() - 6.0,
            z.y + 1.0,
            if clair {
                Couleur([255, 250, 234, 195])
            } else {
                Couleur([238, 206, 138, 95])
            },
            0.9,
        );
        // Double filet doré en pied d'en-tête
        ligne(
            img,
            rep,
            z.x + 6.0,
            z.bas() - 1.0,
            z.droite() - 6.0,
            z.bas() - 1.0,
            if clair {
                Couleur([174, 140, 72, 225])
            } else {
                Couleur([186, 152, 86, 205])
            },
            1.0,
        );
        ligne(
            img,
            rep,
            z.x + 6.0,
            z.bas(),
            z.droite() - 6.0,
            z.bas(),
            if clair {
                Couleur([255, 250, 234, 155])
            } else {
                Couleur([6, 10, 18, 220])
            },
            0.85,
        );
        // Diode dorée lumineuse à gauche du titre
        let x_led = z.x + 14.0;
        let y_led = z.y + z.h * 0.5;
        let c_led = crate::theme::melanger(Couleur([255, 226, 146, 255]), theme.accent, 0.45);
        img.disque(
            Disque::plein([x_led, y_led], 4.4, theme.accent.alpha(0.32), rep)
                .degrade(theme.accent.alpha(0.36), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([x_led, y_led], 2.1, c_led, rep)
                .lisere(Couleur([52, 38, 16, 180]), 0.55, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        let titre_propre = titre.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        texte(
            toile,
            img,
            rep,
            titre_propre,
            &theme.police_mono,
            9.6,
            700.0,
            z.x + 24.0,
            z.y + (z.h - 11.5) * 0.5,
            theme.texte,
            densite,
        );
        let z_mas_g = Zone::new(z.droite() - 28.0, by, 21.0, bh);
        let z_det_g = Zone::new(z_mas_g.x - 25.0, by, 21.0, bh);
        let s_det_g = survol.is_some_and(|[px, py]| z_det_g.contient(px, py));
        let s_mas_g = survol.is_some_and(|[px, py]| z_mas_g.contient(px, py));
        bouton_icone_detacher(img, rep, theme, z_det_g, est_detache, s_det_g);
        bouton_texte(
            toile, img, rep, theme, z_mas_g, "×", false, s_mas_g, true, 11.0, densite,
        );
        return (z_det_g, z_mas_g);
    }

    if theme.style == StyleTheme::Hifi {
        // En-tête de plaque aluminium usinée : sérigraphie hi-fi + micro-LED + filet gravé
        // (laisse les marges latérales pour les micro-vis fraisées aux angles des plaques)
        let clair = theme.mode == ModeTheme::Clair;
        rect(
            img,
            rep,
            Zone::new(z.x + 1.0, z.y + 1.0, (z.l - 2.0).max(0.0), (z.h - 1.0).max(1.0)),
            if clair {
                Couleur([222, 226, 233, 185])
            } else {
                Couleur([40, 45, 54, 195])
            },
        );
        ligne(
            img,
            rep,
            z.x + 14.0,
            z.bas(),
            z.droite() - 14.0,
            z.bas(),
            if clair {
                Couleur([118, 125, 136, 175])
            } else {
                Couleur([14, 16, 20, 220])
            },
            1.0,
        );
        ligne(
            img,
            rep,
            z.x + 14.0,
            z.bas() + 1.0,
            z.droite() - 14.0,
            z.bas() + 1.0,
            if clair {
                Couleur([255, 255, 255, 165])
            } else {
                Couleur([112, 120, 136, 75])
            },
            0.8,
        );
        let x_led = z.x + 19.0;
        let y_led = z.y + z.h * 0.5;
        img.disque(
            Disque::plein([x_led, y_led], 3.8, theme.accent.alpha(0.32), rep)
                .degrade(theme.accent.alpha(0.35), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([x_led, y_led], 1.8, theme.accent, rep)
                .lisere(Couleur([0, 0, 0, 120]), 0.55, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        let titre_propre = titre.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        texte(
            toile,
            img,
            rep,
            titre_propre,
            &theme.police_mono,
            9.4,
            700.0,
            z.x + 28.0,
            z.y + (z.h - 11.0) * 0.5,
            theme.texte,
            densite,
        );
        let z_mas_h = Zone::new(z.droite() - 36.0, by, 21.0, bh);
        let z_det_h = Zone::new(z_mas_h.x - 25.0, by, 21.0, bh);
        let s_det_h = survol.is_some_and(|[px, py]| z_det_h.contient(px, py));
        let s_mas_h = survol.is_some_and(|[px, py]| z_mas_h.contient(px, py));
        bouton_icone_detacher(img, rep, theme, z_det_h, est_detache, s_det_h);
        bouton_texte(
            toile, img, rep, theme, z_mas_h, "×", false, s_mas_h, true, 11.0, densite,
        );
        return (z_det_h, z_mas_h);
    }

    rect(img, rep, z, theme.surface_haute);
    let biseau_haut = if theme.mode == ModeTheme::Clair {
        Couleur([255, 255, 255, 166])
    } else {
        Couleur([255, 255, 255, 15])
    };
    rect(img, rep, Zone::new(z.x, z.y, z.l, 1.0), biseau_haut);
    ligne(img, rep, z.x, z.bas(), z.droite(), z.bas(), theme.bord, 1.0);

    // Motif ergonomique micro-perforé fin avec fondu aux extrémités
    let gh = (z.h - 10.0).clamp(8.0, 11.0).min((z.h - 2.0).max(4.0));
    let z_grip = Zone::new(z.x + 8.0, z.y + (z.h - gh) * 0.5, 42.0, gh);
    grip_perfore(img, rep, theme, z_grip, 10, 2, false);

    // Fin repère vertical d'accent avant le code
    let z_rep = Zone::new(z_grip.droite() + 6.0, z.y + (z.h - 8.0) * 0.5, 3.0, 8.0);
    lueur_rect(img, rep, theme, z_rep, theme.accent, 0.8);
    rect(img, rep, z_rep, theme.accent);

    let mut cx = z_grip.droite() + 15.0;
    if !code.is_empty() {
        let w = texte(
            toile,
            img,
            rep,
            code,
            &theme.police_mono,
            10.5,
            600.0,
            cx,
            z.y + (z.h - 13.0) * 0.5,
            theme.accent,
            densite,
        );
        cx += w + 8.0;
    }
    texte(
        toile,
        img,
        rep,
        titre,
        &theme.police_mono,
        11.0,
        700.0,
        cx,
        z.y + (z.h - 13.5) * 0.5,
        theme.texte,
        densite,
    );

    bouton_icone_detacher(img, rep, theme, z_detacher, est_detache, s_det);
    bouton_texte(
        toile, img, rep, theme, z_masquer, "×", false, s_mas, true, 12.0, densite,
    );

    (z_detacher, z_masquer)
}

/// En-tête d'une fenêtre flottante / modale déplaçable (sans bouton Détacher).
/// Retourne la zone du bouton Fermer `×`.
#[allow(clippy::too_many_arguments)]
pub fn entete_modale(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    code: &str,
    titre: &str,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> Zone {
    let bh = (z.h - 6.0).max(16.0);
    let by = z.y + (z.h - bh) * 0.5;
    let z_fermer = Zone::new(z.droite() - 26.0, by, 22.0, bh);
    let s_fer = survol.is_some_and(|[px, py]| z_fermer.contient(px, py));

    if theme.style == StyleTheme::Papier {
        ligne(
            img,
            rep,
            z.x + 10.0,
            z.bas() - 2.0,
            z.droite() - 10.0,
            z.bas() - 2.0,
            theme.bord_fort.alpha(0.55),
            0.9,
        );
        ligne(
            img,
            rep,
            z.x + 10.0,
            z.bas(),
            z.droite() - 10.0,
            z.bas(),
            theme.bord.alpha(0.75),
            0.7,
        );
        rect(
            img,
            rep,
            Zone::new(z.x + 10.0, z.y + (z.h - 11.0) * 0.5, 3.0, 11.0),
            theme.accent,
        );
        let titre_propre = titre.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        texte(
            toile,
            img,
            rep,
            titre_propre,
            &theme.police_sans,
            12.0,
            700.0,
            z.x + 28.0,
            z.y + (z.h - 14.5) * 0.5,
            theme.texte,
            densite,
        );
        bouton_texte(
            toile, img, rep, theme, z_fermer, "×", false, s_fer, false, 12.0, densite,
        );
        return z_fermer;
    }

    if theme.style == StyleTheme::GoldenHifi {
        // En-tête haute couture Golden Hi-Fi : bandeau bleu-nuit (Sombre) ou chrome-azur (Clair)
        // avec double filet doré fin, diode dorée lumineuse et titre propre sans crochets.
        let clair = theme.mode == ModeTheme::Clair;
        rect(
            img,
            rep,
            Zone::new(z.x + 1.0, z.y + 1.0, (z.l - 2.0).max(0.0), (z.h - 1.0).max(1.0)),
            if clair {
                Couleur([222, 230, 242, 235])
            } else {
                Couleur([15, 24, 40, 240])
            },
        );
        // Fin reflet doré sur l'arête supérieure
        ligne(
            img,
            rep,
            z.x + 6.0,
            z.y + 1.0,
            z.droite() - 6.0,
            z.y + 1.0,
            if clair {
                Couleur([255, 250, 234, 195])
            } else {
                Couleur([238, 206, 138, 95])
            },
            0.9,
        );
        // Double filet doré en pied d'en-tête
        ligne(
            img,
            rep,
            z.x + 6.0,
            z.bas() - 1.0,
            z.droite() - 6.0,
            z.bas() - 1.0,
            if clair {
                Couleur([174, 140, 72, 225])
            } else {
                Couleur([186, 152, 86, 205])
            },
            1.0,
        );
        ligne(
            img,
            rep,
            z.x + 6.0,
            z.bas(),
            z.droite() - 6.0,
            z.bas(),
            if clair {
                Couleur([255, 250, 234, 155])
            } else {
                Couleur([6, 10, 18, 220])
            },
            0.85,
        );
        // Diode dorée lumineuse à gauche du titre
        let x_led = z.x + 14.0;
        let y_led = z.y + z.h * 0.5;
        let c_led = crate::theme::melanger(Couleur([255, 226, 146, 255]), theme.accent, 0.45);
        img.disque(
            Disque::plein([x_led, y_led], 4.4, theme.accent.alpha(0.32), rep)
                .degrade(theme.accent.alpha(0.36), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([x_led, y_led], 2.1, c_led, rep)
                .lisere(Couleur([52, 38, 16, 180]), 0.55, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        let titre_propre = titre.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        texte(
            toile,
            img,
            rep,
            titre_propre,
            &theme.police_mono,
            9.6,
            700.0,
            z.x + 24.0,
            z.y + (z.h - 11.5) * 0.5,
            theme.texte,
            densite,
        );
        let z_mas_g = Zone::new(z.droite() - 26.0, by, 21.0, bh);
        let s_mas_g = survol.is_some_and(|[px, py]| z_mas_g.contient(px, py));
        bouton_texte(
            toile, img, rep, theme, z_mas_g, "×", false, s_mas_g, true, 11.0, densite,
        );
        return z_mas_g;
    }

    if theme.style == StyleTheme::Hifi {
        // En-tête de plaque aluminium usinée : sérigraphie hi-fi + micro-LED + filet gravé
        // (laisse les marges latérales pour les micro-vis fraisées aux angles des plaques)
        let clair = theme.mode == ModeTheme::Clair;
        rect(
            img,
            rep,
            Zone::new(z.x + 1.0, z.y + 1.0, (z.l - 2.0).max(0.0), (z.h - 1.0).max(1.0)),
            if clair {
                Couleur([222, 226, 233, 185])
            } else {
                Couleur([40, 45, 54, 195])
            },
        );
        ligne(
            img,
            rep,
            z.x + 14.0,
            z.bas(),
            z.droite() - 14.0,
            z.bas(),
            if clair {
                Couleur([118, 125, 136, 175])
            } else {
                Couleur([14, 16, 20, 220])
            },
            1.0,
        );
        ligne(
            img,
            rep,
            z.x + 14.0,
            z.bas() + 1.0,
            z.droite() - 14.0,
            z.bas() + 1.0,
            if clair {
                Couleur([255, 255, 255, 165])
            } else {
                Couleur([112, 120, 136, 75])
            },
            0.8,
        );
        let x_led = z.x + 19.0;
        let y_led = z.y + z.h * 0.5;
        img.disque(
            Disque::plein([x_led, y_led], 3.8, theme.accent.alpha(0.32), rep)
                .degrade(theme.accent.alpha(0.35), Couleur::TRANSPARENT, [0.0, 0.0], 1.8),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([x_led, y_led], 1.8, theme.accent, rep)
                .lisere(Couleur([0, 0, 0, 120]), 0.55, 0.0, 0.0, 0.0),
            Melange::Normal,
        );
        let titre_propre = titre.trim_matches(|c| c == '[' || c == ']' || c == ' ');
        texte(
            toile,
            img,
            rep,
            titre_propre,
            &theme.police_mono,
            9.4,
            700.0,
            z.x + 28.0,
            z.y + (z.h - 11.0) * 0.5,
            theme.texte,
            densite,
        );
        let z_mas_h = Zone::new(z.droite() - 26.0, by, 21.0, bh);
        let s_mas_h = survol.is_some_and(|[px, py]| z_mas_h.contient(px, py));
        bouton_texte(
            toile, img, rep, theme, z_mas_h, "×", false, s_mas_h, true, 11.0, densite,
        );
        return z_mas_h;
    }

    rect(img, rep, z, theme.surface_haute);
    let biseau_haut = if theme.mode == ModeTheme::Clair {
        Couleur([255, 255, 255, 166])
    } else {
        Couleur([255, 255, 255, 15])
    };
    rect(img, rep, Zone::new(z.x, z.y, z.l, 1.0), biseau_haut);
    ligne(img, rep, z.x, z.bas(), z.droite(), z.bas(), theme.bord, 1.0);

    let gh = (z.h - 10.0).clamp(8.0, 11.0).min((z.h - 2.0).max(4.0));
    let z_grip = Zone::new(z.x + 8.0, z.y + (z.h - gh) * 0.5, 42.0, gh);
    grip_perfore(img, rep, theme, z_grip, 10, 2, false);

    let z_rep = Zone::new(z_grip.droite() + 6.0, z.y + (z.h - 8.0) * 0.5, 3.0, 8.0);
    lueur_rect(img, rep, theme, z_rep, theme.accent, 0.8);
    rect(img, rep, z_rep, theme.accent);

    let mut cx = z_grip.droite() + 15.0;
    if !code.is_empty() {
        let w = texte(
            toile,
            img,
            rep,
            code,
            &theme.police_mono,
            10.5,
            600.0,
            cx,
            z.y + (z.h - 13.0) * 0.5,
            theme.accent,
            densite,
        );
        cx += w + 8.0;
    }
    texte(
        toile,
        img,
        rep,
        titre,
        &theme.police_mono,
        11.0,
        700.0,
        cx,
        z.y + (z.h - 13.5) * 0.5,
        theme.texte,
        densite,
    );

    bouton_texte(
        toile, img, rep, theme, z_fermer, "×", false, s_fer, true, 12.0, densite,
    );
    z_fermer
}

/// Tronque une chaîne proprement avec une ellipse si elle dépasse `max_chars`.
pub fn tronquer(s: &str, max_chars: usize) -> String {
    if max_chars <= 1 {
        return String::new();
    }
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars - 1).collect();
        out.push('…');
        out
    }
}
