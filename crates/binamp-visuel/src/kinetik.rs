//! Grammaire graphique et animations cinétiques du thème **Kinétik** (inspiré d'Okazz × collage cubiste Picasso).
//!
//! Principes :
//! - Couleurs franches issues de la palette choisie (`Pop Galerie`, `Néon Shibuya`, `Cubiste Gouache`),
//!   automatiquement harmonisées avec la jaquette quand la décoration `Full Thème` est active.
//! - Contours d'encre nets (`2 px`), ombres portées dures décalées (sérigraphie) et formes géométriques
//!   distinctes par rôle (œil-Play solaire, triangles Précédent/Suivant, carré Stop, colonne volume en pastilles).
//! - Animations élastiques et cinétiques synchronisées à l'audio et bornées par le `BudgetGraphique`.

use crate::dessin::{cadre_arrondi, ligne, rect_arrondi, texte, texte_centre, Zone};
use crate::theme::{contraste_wcag, melanger, BudgetGraphique, ModeTheme, ThemeBinamp};
use binamp_audio::TrameAnalyse;
use std::f32::consts::{PI, TAU};
use toile::{Couleur, Disque, Image, Lecture, Melange, Toile, Vignette};

/// Énergie des basses (moyenne des 4 premières bandes FFT), bornée dans `[0, 1]`.
#[inline]
fn energie_basses(trame: &TrameAnalyse) -> f32 {
    if trame.bandes.is_empty() {
        return 0.5 * (trame.rms_g + trame.rms_d);
    }
    let n = trame.bandes.len().min(4);
    let s: f32 = trame.bandes[..n].iter().copied().sum();
    (s / n as f32).clamp(0.0, 1.0)
}

#[inline]
fn seg(img: &mut Image, rep: u32, a: [f32; 2], b: [f32; 2], ep: f32, c: Couleur) {
    ligne(img, rep, a[0], a[1], b[0], b[1], c, ep);
}

/// Rebond élastique type Okazz (`easeOutBack`) pour un paramètre `t` dans `[0, 1]`.
#[inline]
pub fn ease_out_back(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0) - 1.0;
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    (1.0 + c3 * u * u * u + c1 * u * u).clamp(0.0, 1.25)
}

/// Choisit une encre sombre ou claire maximisant le contraste WCAG sur un aplat `fond`.
#[inline]
pub fn encre_sur_aplat(fond: Couleur) -> Couleur {
    let sombre = Couleur([16, 17, 22, 255]);
    let clair = Couleur([250, 249, 244, 255]);
    if contraste_wcag(sombre, fond) >= contraste_wcag(clair, fond) {
        sombre
    } else {
        clair
    }
}

/// Retourne la couleur d'encre de contour et d'ombre dure de la façade Kinétik.
#[inline]
pub fn encre_contour_kinetik(theme: &ThemeBinamp) -> Couleur {
    match theme.mode {
        ModeTheme::Clair => Couleur([18, 18, 24, 255]),
        ModeTheme::Sombre => melanger(theme.texte, theme.bord_fort, 0.22),
    }
}

/// Retourne la couleur d'ombre portée dure décalée façon sérigraphie.
#[inline]
pub fn ombre_dure_couleur(theme: &ThemeBinamp) -> Couleur {
    match theme.mode {
        ModeTheme::Clair => Couleur([18, 18, 24, 225]),
        ModeTheme::Sombre => Couleur([4, 5, 10, 235]),
    }
}

/// Amplitude globale d'animation selon le budget graphique (`Sobre` calme, `Équilibré` fluide, `Riche` expressif).
#[inline]
pub fn facteur_animation_budget(budget: BudgetGraphique) -> f32 {
    match budget {
        BudgetGraphique::Sobre => 0.45,
        BudgetGraphique::Equilibre => 1.0,
        BudgetGraphique::Riche => 1.25,
    }
}

/// Couleur signature d'un volet ou d'un module (`0 = EQ/Play`, `1 = Comp/Stop`, `2 = Playlist/Précédent`, `3 = Stéréo/Suivant`).
#[inline]
pub fn couleur_volet_kinetik(theme: &ThemeBinamp, idx: usize) -> Couleur {
    let pal = theme.couleurs_kinetik();
    pal[idx % 4]
}

/// Peint une carte Kinétik : ombre portée dure décalée + aplat + contour d'encre net.
pub fn peindre_carte_kinetik(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    fond: Couleur,
    rayon: f32,
    decalage_ombre: f32,
) {
    let r = rayon.min(z.l.min(z.h) * 0.48);
    if decalage_ombre > 0.2 {
        let z_om = Zone::new(z.x + decalage_ombre, z.y + decalage_ombre, z.l, z.h);
        rect_arrondi(img, rep, z_om, ombre_dure_couleur(theme), r);
    }
    cadre_arrondi(img, rep, z, fond, encre_contour_kinetik(theme), 2.0, r);
}

/// Peint un secteur circulaire (quart de cercle, demi-lune, camembert) par éventail de triangles.
#[allow(clippy::too_many_arguments)]
pub fn peindre_secteur(
    img: &mut Image,
    rep: u32,
    centre: [f32; 2],
    rayon: f32,
    angle_debut: f32,
    angle_fin: f32,
    couleur: Couleur,
    segments: usize,
) {
    if rayon <= 0.5 || segments == 0 {
        return;
    }
    let n = segments.max(3);
    let mut pts = Vec::with_capacity(n + 2);
    pts.push([centre[0], centre[1], 0.0]);
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let a = angle_debut + (angle_fin - angle_debut) * f;
        pts.push([centre[0] + a.cos() * rayon, centre[1] + a.sin() * rayon, 0.0]);
    }
    img.polygone(rep, &pts, couleur);
}

/// Peint un arc épais segmenté façon Okazz (anneau partiel autour d'un centre).
#[allow(clippy::too_many_arguments)]
pub fn peindre_arc_epais(
    img: &mut Image,
    rep: u32,
    centre: [f32; 2],
    rayon: f32,
    angle_debut: f32,
    angle_fin: f32,
    epaisseur: f32,
    couleur: Couleur,
    segments: usize,
) {
    if rayon <= 1.0 || segments == 0 {
        return;
    }
    let n = segments.max(4);
    let mut prev = [
        centre[0] + angle_debut.cos() * rayon,
        centre[1] + angle_debut.sin() * rayon,
    ];
    for i in 1..=n {
        let f = i as f32 / n as f32;
        let a = angle_debut + (angle_fin - angle_debut) * f;
        let cur = [centre[0] + a.cos() * rayon, centre[1] + a.sin() * rayon];
        seg(img, rep, prev, cur, epaisseur, couleur);
        prev = cur;
    }
}

/// Peint un polygone avec contour d'encre fermé.
pub fn peindre_polygone_contour(
    img: &mut Image,
    rep: u32,
    sommets: &[[f32; 2]],
    fond: Couleur,
    contour: Couleur,
    epaisseur: f32,
) {
    if sommets.len() < 3 {
        return;
    }
    let pts3: Vec<[f32; 3]> = sommets.iter().map(|&[x, y]| [x, y, 0.0]).collect();
    img.polygone(rep, &pts3, fond);
    for i in 0..sommets.len() {
        let a = sommets[i];
        let b = sommets[(i + 1) % sommets.len()];
        seg(img, rep, a, b, epaisseur, contour);
    }
}

/// Peint un fond cinétique subtil façon Okazz sur la fenêtre ou un panneau :
/// grille de micro-points discrets et grands quarts de cercle géométriques en coin qui respirent doucement.
pub fn peindre_fond_kinetik(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    temps: f32,
    trame: &TrameAnalyse,
    en_lecture: bool,
) {
    let pal = theme.couleurs_kinetik();
    let k_anim = facteur_animation_budget(theme.budget);
    let basses = if en_lecture { energie_basses(trame) } else { 0.0 };
    let alpha_geo = if theme.mode == ModeTheme::Clair { 0.10 } else { 0.09 };

    // Quarts de cercle architecturaux très doux dans deux coins opposés
    let r1 = (z.l.min(z.h) * 0.24).clamp(48.0, 150.0) * (1.0 + basses * 0.08 * k_anim);
    let rot = (temps * 0.16 * k_anim).sin() * 0.14;
    peindre_secteur(
        img,
        rep,
        [z.x + 8.0, z.y + 8.0],
        r1,
        0.0 + rot,
        PI * 0.5 + rot,
        pal[2].alpha(alpha_geo),
        18,
    );
    peindre_secteur(
        img,
        rep,
        [z.droite() - 8.0, z.bas() - 8.0],
        r1 * 0.92,
        PI - rot,
        PI * 1.5 - rot,
        pal[0].alpha(alpha_geo),
        18,
    );

    // Discrète trame de points d'atelier Okazz (seulement si budget >= Équilibré)
    if theme.budget != BudgetGraphique::Sobre && z.l >= 220.0 && z.h >= 120.0 {
        let pas = 36.0;
        let c_pt = encre_contour_kinetik(theme).alpha(if theme.mode == ModeTheme::Clair {
            0.07
        } else {
            0.06
        });
        let mut y = z.y + 22.0;
        let mut row = 0usize;
        while y < z.bas() - 16.0 {
            let mut x = z.x + 22.0 + if row % 2 == 1 { pas * 0.5 } else { 0.0 };
            while x < z.droite() - 16.0 {
                img.disque(Disque::plein([x, y], 1.15, c_pt, rep), Melange::Normal);
                x += pas;
            }
            y += pas;
            row += 1;
        }
    }
}

/// Peint le **grand œil-Play central** façon Picasso × Okazz :
/// - anneaux segmentés polychromes qui tournent autour et pulsent avec les basses,
/// - sclère en amande cubiste + iris coloré qui suit subtilement le curseur (ou danse avec le rythme),
/// - symbole Play / Pause net au cœur pour rester immédiatement utilitaire.
#[allow(clippy::too_many_arguments)]
pub fn peindre_oeil_play_picasso(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    centre: [f32; 2],
    rayon_base: f32,
    en_lecture: bool,
    survole: bool,
    survol_curseur: Option<[f32; 2]>,
    temps: f32,
    trame: &TrameAnalyse,
) {
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let c_ombre = ombre_dure_couleur(theme);
    let k_anim = facteur_animation_budget(theme.budget);
    let basses = if en_lecture { energie_basses(trame) } else { 0.0 };
    let pulse = if en_lecture {
        1.0 + basses * 0.075 * k_anim + (temps * 3.2 * k_anim).sin() * 0.015
    } else if survole {
        1.055
    } else {
        1.0 + (temps * 1.4 * k_anim).sin() * 0.008
    };
    let r = rayon_base * pulse;

    // 1. Anneaux cinétiques segmentés Okazz autour de l'œil-Play
    let r_anneau = r + 5.8 + basses * 2.4 * k_anim;
    let vit = if en_lecture { 1.15 } else { 0.28 } * k_anim;
    let a0 = temps * vit;
    peindre_arc_epais(
        img,
        rep,
        centre,
        r_anneau,
        a0,
        a0 + PI * 0.62,
        2.8,
        pal[1],
        18,
    );
    peindre_arc_epais(
        img,
        rep,
        centre,
        r_anneau,
        a0 + PI,
        a0 + PI * 1.62,
        2.8,
        pal[3],
        18,
    );
    // Deux petites billes satellites qui orbitent sur l'anneau
    let orb1 = [
        centre[0] + (a0 + PI * 0.80).cos() * r_anneau,
        centre[1] + (a0 + PI * 0.80).sin() * r_anneau,
    ];
    let orb2 = [
        centre[0] + (a0 + PI * 1.80).cos() * r_anneau,
        centre[1] + (a0 + PI * 1.80).sin() * r_anneau,
    ];
    img.disque(Disque::plein(orb1, 3.0, pal[2], rep), Melange::Normal);
    img.disque(Disque::plein(orb2, 2.6, pal[0], rep), Melange::Normal);

    // 2. Ombre portée dure décalée + disque solaire principal
    let off = if survole { 2.0 } else { 3.8 };
    img.disque(
        Disque::plein([centre[0] + off, centre[1] + off], r, c_ombre, rep),
        Melange::Normal,
    );
    let fond_soleil = if en_lecture { pal[0] } else if survole { melanger(pal[0], pal[1], 0.25) } else { pal[0] };
    img.disque(Disque::plein(centre, r + 2.1, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(centre, r, fond_soleil, rep), Melange::Normal);

    // 3. Amande / sclère cubiste stylisée évoquant un œil Picasso
    let rx_oeil = r * 0.78;
    let ry_oeil = r * 0.46;
    let mut amande = Vec::with_capacity(28);
    for i in 0..=12 {
        let f = i as f32 / 12.0;
        let x = -rx_oeil + 2.0 * rx_oeil * f;
        let y = -(f * PI).sin() * ry_oeil;
        amande.push([centre[0] + x, centre[1] + y]);
    }
    for i in 1..12 {
        let f = 1.0 - i as f32 / 12.0;
        let x = -rx_oeil + 2.0 * rx_oeil * f;
        let y = (f * PI).sin() * ry_oeil;
        amande.push([centre[0] + x, centre[1] + y]);
    }
    let c_sclere = Couleur([252, 250, 244, 255]);
    peindre_polygone_contour(img, rep, &amande, c_sclere, c_encre, 1.8);

    // 4. Iris coloré qui suit subtilement le curseur (ou oscille doucement au rythme)
    let (dx_reg, dy_reg) = if let Some([mx, my]) = survol_curseur {
        let vx = mx - centre[0];
        let vy = my - centre[1];
        let dist = (vx * vx + vy * vy).sqrt().max(1.0);
        let max_d = r * 0.14;
        let scale = (dist / 120.0).min(1.0) * max_d;
        (vx / dist * scale, vy / dist * scale * 0.65)
    } else if en_lecture {
        (
            (temps * 2.1 * k_anim).sin() * r * 0.08,
            (temps * 3.4 * k_anim).cos() * r * 0.05,
        )
    } else {
        (0.0, 0.0)
    };
    let c_iris_pos = [centre[0] + dx_reg, centre[1] + dy_reg];
    let r_iris = r * 0.42;
    let c_iris = if en_lecture { pal[1] } else { pal[2] };
    img.disque(Disque::plein(c_iris_pos, r_iris + 1.6, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(c_iris_pos, r_iris, c_iris, rep), Melange::Normal);

    // 5. Symbole Play / Pause ultra-lisible au centre de la pupille
    let c_sym = encre_sur_aplat(c_iris);
    let s = (r_iris * 0.56).clamp(4.5, 9.5);
    if en_lecture {
        let wb = (s * 0.42).clamp(2.2, 3.6);
        let hb = s * 1.55;
        let dx = s * 0.50;
        rect_arrondi(
            img,
            rep,
            Zone::new(c_iris_pos[0] - dx - wb * 0.5, c_iris_pos[1] - hb * 0.5, wb, hb),
            c_sym,
            1.4,
        );
        rect_arrondi(
            img,
            rep,
            Zone::new(c_iris_pos[0] + dx - wb * 0.5, c_iris_pos[1] - hb * 0.5, wb, hb),
            c_sym,
            1.4,
        );
    } else {
        img.polygone(
            rep,
            &[
                [c_iris_pos[0] - s * 0.55, c_iris_pos[1] - s * 0.85, 0.0],
                [c_iris_pos[0] + s * 0.92, c_iris_pos[1], 0.0],
                [c_iris_pos[0] - s * 0.55, c_iris_pos[1] + s * 0.85, 0.0],
            ],
            c_sym,
        );
    }
}

/// Peint un bouton géométrique typé Kinétik (triangle, carré franc, losange, pastille ou arche).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormeBoutonKinetik {
    TriangleGauche,
    TriangleDroite,
    CarreFranc,
    Losange,
    Pastille,
    Arche,
}

#[allow(clippy::too_many_arguments)]
pub fn peindre_bouton_forme_kinetik(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    forme: FormeBoutonKinetik,
    couleur_fond: Couleur,
    etiquette_ou_symbole: &str,
    actif: bool,
    survole: bool,
    temps: f32,
    densite: f32,
) {
    let c_encre = encre_contour_kinetik(theme);
    let c_ombre = ombre_dure_couleur(theme);
    let off = if survole { 1.2 } else { 2.8 };
    let boost = if survole { 1.4 } else { 0.0 };
    let z_eff = Zone::new(
        z.x - boost * 0.5,
        z.y - boost * 0.5 + if survole { -0.8 } else { 0.0 },
        z.l + boost,
        z.h + boost,
    );
    let fond = if actif {
        couleur_fond
    } else if survole {
        melanger(couleur_fond, theme.surface_haute, 0.12)
    } else {
        couleur_fond
    };
    let c_sym = encre_sur_aplat(fond);
    let cx = z_eff.x + z_eff.l * 0.5;
    let cy = z_eff.y + z_eff.h * 0.5;

    match forme {
        FormeBoutonKinetik::TriangleGauche => {
            let pts_om = [
                [z_eff.droite() - 2.0 + off, z_eff.y + 2.0 + off, 0.0],
                [z_eff.droite() - 2.0 + off, z_eff.bas() - 2.0 + off, 0.0],
                [z_eff.x + 2.0 + off, cy + off, 0.0],
            ];
            img.polygone(rep, &pts_om, c_ombre);
            let pts = [
                [z_eff.droite() - 2.0, z_eff.y + 2.0],
                [z_eff.droite() - 2.0, z_eff.bas() - 2.0],
                [z_eff.x + 2.0, cy],
            ];
            peindre_polygone_contour(img, rep, &pts, fond, c_encre, 2.0);
            // Barre verticale de "Précédent" à gauche du triangle
            seg(
                img,
                rep,
                [z_eff.x + 4.5, cy - 5.0],
                [z_eff.x + 4.5, cy + 5.0],
                2.2,
                c_sym,
            );
            // Petit triangle intérieur
            img.polygone(
                rep,
                &[
                    [cx + 5.0, cy - 4.5, 0.0],
                    [cx + 5.0, cy + 4.5, 0.0],
                    [cx - 2.0, cy, 0.0],
                ],
                c_sym,
            );
        }
        FormeBoutonKinetik::TriangleDroite => {
            let pts_om = [
                [z_eff.x + 2.0 + off, z_eff.y + 2.0 + off, 0.0],
                [z_eff.x + 2.0 + off, z_eff.bas() - 2.0 + off, 0.0],
                [z_eff.droite() - 2.0 + off, cy + off, 0.0],
            ];
            img.polygone(rep, &pts_om, c_ombre);
            let pts = [
                [z_eff.x + 2.0, z_eff.y + 2.0],
                [z_eff.x + 2.0, z_eff.bas() - 2.0],
                [z_eff.droite() - 2.0, cy],
            ];
            peindre_polygone_contour(img, rep, &pts, fond, c_encre, 2.0);
            seg(
                img,
                rep,
                [z_eff.droite() - 4.5, cy - 5.0],
                [z_eff.droite() - 4.5, cy + 5.0],
                2.2,
                c_sym,
            );
            img.polygone(
                rep,
                &[
                    [cx - 5.0, cy - 4.5, 0.0],
                    [cx - 5.0, cy + 4.5, 0.0],
                    [cx + 2.0, cy, 0.0],
                ],
                c_sym,
            );
        }
        FormeBoutonKinetik::CarreFranc => {
            peindre_carte_kinetik(img, rep, theme, z_eff, fond, 6.0, off);
            let s = (z_eff.l.min(z_eff.h) * 0.34).clamp(6.0, 11.0);
            rect_arrondi(
                img,
                rep,
                Zone::new(cx - s * 0.5, cy - s * 0.5, s, s),
                c_sym,
                1.5,
            );
        }
        FormeBoutonKinetik::Losange => {
            let rx = z_eff.l * 0.48;
            let ry = z_eff.h * 0.48;
            let pts_om = [
                [cx + off, cy - ry + off, 0.0],
                [cx + rx + off, cy + off, 0.0],
                [cx + off, cy + ry + off, 0.0],
                [cx - rx + off, cy + off, 0.0],
            ];
            img.polygone(rep, &pts_om, c_ombre);
            let pts = [
                [cx, cy - ry],
                [cx + rx, cy],
                [cx, cy + ry],
                [cx - rx, cy],
            ];
            peindre_polygone_contour(img, rep, &pts, fond, c_encre, 1.9);
            texte_centre(
                toile,
                img,
                rep,
                etiquette_ou_symbole,
                &theme.police_mono,
                9.0,
                800.0,
                z_eff,
                c_sym,
                densite,
            );
        }
        FormeBoutonKinetik::Pastille => {
            let r = z_eff.l.min(z_eff.h) * 0.48;
            img.disque(
                Disque::plein([cx + off, cy + off], r, c_ombre, rep),
                Melange::Normal,
            );
            img.disque(Disque::plein([cx, cy], r + 1.8, c_encre, rep), Melange::Normal);
            img.disque(Disque::plein([cx, cy], r, fond, rep), Melange::Normal);
            if actif {
                let a = temps * 2.2 * facteur_animation_budget(theme.budget);
                peindre_arc_epais(img, rep, [cx, cy], r + 3.4, a, a + PI, 2.0, fond, 12);
            }
            texte_centre(
                toile,
                img,
                rep,
                etiquette_ou_symbole,
                &theme.police_mono,
                8.8,
                800.0,
                z_eff,
                c_sym,
                densite,
            );
        }
        FormeBoutonKinetik::Arche => {
            peindre_carte_kinetik(img, rep, theme, z_eff, fond, z_eff.l.min(z_eff.h) * 0.46, off);
            if etiquette_ou_symbole == "OUVRIR" {
                let s = (z_eff.l.min(z_eff.h) * 0.22).clamp(4.0, 6.5);
                img.polygone(
                    rep,
                    &[
                        [cx, cy - s * 1.05, 0.0],
                        [cx - s * 1.05, cy + s * 0.25, 0.0],
                        [cx + s * 1.05, cy + s * 0.25, 0.0],
                    ],
                    c_sym,
                );
                rect_arrondi(
                    img,
                    rep,
                    Zone::new(cx - s * 1.05, cy + s * 0.55, s * 2.1, 2.4),
                    c_sym,
                    1.0,
                );
            } else {
                texte_centre(
                    toile,
                    img,
                    rep,
                    etiquette_ou_symbole,
                    &theme.police_mono,
                    8.5,
                    800.0,
                    z_eff,
                    c_sym,
                    densite,
                );
            }
        }
    }
}

/// Peint le **volume vertical sculptural en marge droite** :
/// colonne de pastilles géométriques en quinconce qui grossissent de bas en haut,
/// curseur œil/anneau et bouton Muet en pied.
/// Retourne `(zone_barre_volume_verticale, zone_muet)`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_volume_vertical_kinetik(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    volume: f32,
    muet: bool,
    survol: Option<[f32; 2]>,
    temps: f32,
    trame: &TrameAnalyse,
    en_lecture: bool,
    densite: f32,
) -> (Zone, Zone) {
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let sur = |r: Zone| survol.is_some_and(|[px, py]| r.contient(px, py));

    // Enveloppe colonne verticale façon totems Okazz
    peindre_carte_kinetik(img, rep, theme, z, theme.surface, 14.0, 3.0);

    // Pourcentage en haut
    let vol_eff = if muet { 0.0 } else { volume.clamp(0.0, 1.0) };
    let pct = format!("{}%", (vol_eff * 100.0).round() as u32);
    texte_centre(
        toile,
        img,
        rep,
        if muet { "OFF" } else { &pct },
        &theme.police_mono,
        8.2,
        800.0,
        Zone::new(z.x + 2.0, z.y + 4.0, z.l - 4.0, 14.0),
        if muet { pal[1] } else { theme.texte },
        densite,
    );

    // Bouton Muet en bas
    let h_muet = 20.0;
    let z_muet = Zone::new(z.x + 5.0, z.bas() - h_muet - 5.0, (z.l - 10.0).max(16.0), h_muet);
    let fond_muet = if muet {
        pal[1]
    } else if sur(z_muet) {
        pal[0]
    } else {
        theme.surface_haute
    };
    cadre_arrondi(img, rep, z_muet, fond_muet, c_encre, 1.6, 8.0);
    texte_centre(
        toile,
        img,
        rep,
        if muet { "M" } else { "VOL" },
        &theme.police_mono,
        7.4,
        800.0,
        z_muet,
        encre_sur_aplat(fond_muet),
        densite,
    );

    // Zone interactive de la colonne verticale
    let z_col = Zone::new(
        z.x + 4.0,
        z.y + 20.0,
        (z.l - 8.0).max(18.0),
        (z_muet.y - (z.y + 20.0) - 6.0).max(32.0),
    );
    let cx_base = z_col.x + z_col.l * 0.5;
    let n_pastilles = 7usize;
    let pas_y = z_col.h / n_pastilles as f32;
    let k_anim = facteur_animation_budget(theme.budget);
    let basses = if en_lecture && !muet { energie_basses(trame) } else { 0.0 };

    // Rail central fin
    seg(
        img,
        rep,
        [cx_base, z_col.y + 5.0],
        [cx_base, z_col.bas() - 5.0],
        2.0,
        c_encre.alpha(0.35),
    );

    for i in 0..n_pastilles {
        // i = 0 en bas, n-1 en haut
        let frac = (i as f32 + 0.5) / n_pastilles as f32;
        let cy = z_col.bas() - (i as f32 + 0.5) * pas_y;
        // Quinconce Picasso léger
        let dx = if i % 2 == 0 { -2.4 } else { 2.4 };
        let actif_p = vol_eff >= (i as f32 + 0.15) / n_pastilles as f32;
        let r_base = (3.4 + frac * 3.2).min(z_col.l * 0.28).min(pas_y * 0.42);
        let r = if actif_p {
            r_base * (1.0 + basses * 0.12 * k_anim + ((temps * 3.0 + i as f32).sin() * 0.04 * k_anim))
        } else {
            r_base * 0.82
        };
        let col_p = if actif_p {
            pal[i % 4]
        } else {
            theme.surface_haute
        };
        img.disque(
            Disque::plein([cx_base + dx, cy], r + 1.4, c_encre, rep),
            Melange::Normal,
        );
        img.disque(
            Disque::plein([cx_base + dx, cy], r, col_p, rep),
            Melange::Normal,
        );
    }

    // Curseur œil/disque sur la hauteur exacte du volume
    let y_cur = z_col.bas() - vol_eff * z_col.h;
    let r_cur = if sur(z_col) { 6.2 } else { 5.0 };
    img.disque(
        Disque::plein([cx_base, y_cur], r_cur + 1.8, c_encre, rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx_base, y_cur], r_cur, pal[0], rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx_base, y_cur], r_cur * 0.38, c_encre, rep),
        Melange::Normal,
    );

    (z_col, z_muet)
}

/// Peint la barre de forme d'onde Kinétik en **pilules polychromes dansantes**.
#[allow(clippy::too_many_arguments)]
pub fn peindre_onde_kinetik(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    forme: &[f32],
    trame: &TrameAnalyse,
    progression: f32,
    en_lecture: bool,
    survole: bool,
    temps: f32,
) {
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let k_anim = facteur_animation_budget(theme.budget);

    cadre_arrondi(
        img,
        rep,
        z,
        if theme.mode == ModeTheme::Clair {
            theme.surface_haute
        } else {
            theme.surface_ecran
        },
        c_encre,
        1.8,
        10.0,
    );

    let inner = z.retrait(6.0);
    if inner.l < 16.0 || inner.h < 8.0 {
        return;
    }
    let pas = 8.5;
    let n = ((inner.l / pas).floor() as usize).clamp(8, 84);
    let pas_eff = inner.l / n as f32;
    let w_pil = (pas_eff * 0.62).clamp(3.0, 6.4);
    let cy = inner.y + inner.h * 0.5;
    let prog = progression.clamp(0.0, 1.0);

    for i in 0..n {
        let frac = (i as f32 + 0.5) / n as f32;
        let amp_base = if !forme.is_empty() {
            let idx = ((frac * (forme.len() - 1) as f32).round() as usize).min(forme.len() - 1);
            forme[idx].clamp(0.12, 1.0)
        } else {
            0.28 + 0.55 * (frac * 9.0).sin().abs()
        };
        let danse = if en_lecture {
            let b_idx = (i * trame.bandes.len() / n.max(1)).min(trame.bandes.len().saturating_sub(1));
            let spec = trame.bandes.get(b_idx).copied().unwrap_or(0.0);
            (1.0 + spec * 0.35 * k_anim + (temps * 4.5 * k_anim + i as f32 * 0.45).sin() * 0.08 * k_anim)
                .clamp(0.4, 1.25)
        } else {
            1.0
        };
        let h_pil = (inner.h * 0.86 * amp_base * danse).clamp(4.0, inner.h * 0.94);
        let px = inner.x + i as f32 * pas_eff + (pas_eff - w_pil) * 0.5;
        let py = cy - h_pil * 0.5;
        let z_pil = Zone::new(px, py, w_pil, h_pil);
        let passe = frac <= prog;
        let fond_p = if passe {
            pal[i % 4]
        } else {
            theme.surface
        };
        cadre_arrondi(
            img,
            rep,
            z_pil,
            fond_p,
            c_encre.alpha(if passe { 0.95 } else { 0.45 }),
            1.1,
            w_pil * 0.5,
        );
    }

    // Repère losange de tête de lecture
    let x_tete = inner.x + prog * inner.l;
    let r_t = if survole { 5.4 } else { 4.2 };
    seg(img, rep, [x_tete, inner.y], [x_tete, inner.bas()], 2.0, c_encre);
    let pts = [
        [x_tete, cy - r_t],
        [x_tete + r_t, cy],
        [x_tete, cy + r_t],
        [x_tete - r_t, cy],
    ];
    peindre_polygone_contour(img, rep, &pts, pal[1], c_encre, 1.5);
}

/// Peint la décoration générative **Collage Cinétique Okazz × Picasso** (manipulable comme un disque).
/// Intègre la pochette en médaillon central entouré de quarts de cercle, arcs et pastilles animés par `angle` et l'audio.
#[allow(clippy::too_many_arguments)]
pub fn peindre_collage_deco_kinetik(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    angle: f32,
    pochette: Option<toile::Texture>,
    trame: &TrameAnalyse,
    en_lecture: bool,
    survole: bool,
    temps: f32,
) {
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let k_anim = facteur_animation_budget(theme.budget);
    let basses = if en_lecture { energie_basses(trame) } else { 0.0 };

    peindre_carte_kinetik(img, rep, theme, z, theme.surface, 14.0, 3.5);
    let cx = z.x + z.l * 0.5;
    let cy = z.y + z.h * 0.5;
    let r_max = (z.l.min(z.h) * 0.43).max(16.0);

    // 4 quarts de cercle mobiles à la Okazz qui tournent à contre-sens et respirent avec les basses
    let a1 = angle * 0.65;
    let a2 = -angle * 0.45 + PI * 0.35;
    let r_q1 = r_max * (0.94 + basses * 0.08 * k_anim);
    let r_q2 = r_max * (0.86 + (temps * 2.4 * k_anim).sin() * 0.04);

    peindre_secteur(img, rep, [cx, cy], r_q1, a1, a1 + PI * 0.55, pal[2], 14);
    peindre_secteur(img, rep, [cx, cy], r_q1, a1 + PI, a1 + PI * 1.55, pal[0], 14);
    peindre_secteur(img, rep, [cx, cy], r_q2, a2, a2 + PI * 0.42, pal[3], 12);
    peindre_secteur(img, rep, [cx, cy], r_q2, a2 + PI, a2 + PI * 1.42, pal[1], 12);

    // Contours d'encre circulaires
    peindre_arc_epais(img, rep, [cx, cy], r_q1, 0.0, TAU, 1.8, c_encre, 32);

    // Médaillon central (pochette découpée ou œil abstrait cubiste)
    let r_med = r_max * 0.56;
    img.disque(Disque::plein([cx, cy], r_med + 2.0, c_encre, rep), Melange::Normal);
    if let Some(tex) = pochette {
        img.vignette(
            tex,
            Vignette {
                rect: [cx - r_med, cy - r_med, r_med * 2.0, r_med * 2.0],
                uv: [0.0, 0.0, 1.0, 1.0],
                teinte: Couleur([255, 255, 255, 255]),
                repere: rep,
                lecture: Lecture::Image as u32,
            },
        );
    } else {
        img.disque(Disque::plein([cx, cy], r_med, pal[1], rep), Melange::Normal);
        img.disque(
            Disque::plein([cx, cy], r_med * 0.52, Couleur([252, 250, 244, 255]), rep),
            Melange::Normal,
        );
    }
    // Axe central pop
    img.disque(
        Disque::plein([cx, cy], (r_med * 0.22).max(3.5), c_encre, rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein([cx, cy], (r_med * 0.11).max(2.0), if survole { pal[0] } else { theme.surface }, rep),
        Melange::Normal,
    );

    // Petite pastille satellite en coin
    let b_pos = [
        cx + (angle * 1.2).cos() * (r_max * 0.92),
        cy + (angle * 1.2).sin() * (r_max * 0.92),
    ];
    img.disque(Disque::plein(b_pos, 4.4, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(b_pos, 3.0, pal[1], rep), Melange::Normal);
}

/// Peint un potard rotatif cubiste (pour les racks Compresseur et Imagerie Stéréo en mode Kinétik).
#[allow(clippy::too_many_arguments)]
pub fn peindre_potard_kinetik(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    norm: f32,
    etiquette: &str,
    valeur: &str,
    couleur_disque: Couleur,
    actif: bool,
    survole: bool,
    densite: f32,
) {
    let c_encre = encre_contour_kinetik(theme);
    let c_ombre = ombre_dure_couleur(theme);
    let cx = z.x + z.l * 0.5;
    let r = ((z.l - 6.0).min(z.h - 32.0) * 0.36).clamp(9.0, 20.0);
    let cy = z.y + z.h * 0.5 + 0.5;
    let y_lbl = (cy - r - 16.5).max(z.y - 1.0);
    let y_val = (cy + r + 5.0).min(z.bas() - 10.5);

    texte_centre(
        toile,
        img,
        rep,
        etiquette,
        &theme.police_mono,
        if z.l < 48.0 { 6.8 } else { 7.6 },
        800.0,
        Zone::new(z.x - 4.0, y_lbl, z.l + 8.0, 11.0),
        if survole { couleur_disque } else { theme.texte_secondaire },
        densite,
    );

    // Arc de course externe (de 135° à 405°)
    let a_dep = 135.0_f32.to_radians();
    let a_fin = a_dep + norm.clamp(0.0, 1.0) * 270.0_f32.to_radians();
    peindre_arc_epais(
        img,
        rep,
        [cx, cy],
        r + 3.4,
        a_dep,
        a_dep + 270.0_f32.to_radians(),
        1.8,
        c_encre.alpha(0.25),
        18,
    );
    if norm > 0.01 {
        peindre_arc_epais(
            img,
            rep,
            [cx, cy],
            r + 3.4,
            a_dep,
            a_fin,
            2.4,
            couleur_disque,
            18,
        );
    }

    // Disque cubiste à ombre dure + demi-secteur contrasté + aiguille d'encre
    let off = if survole { 1.2 } else { 2.0 };
    img.disque(Disque::plein([cx + off, cy + off], r, c_ombre, rep), Melange::Normal);
    img.disque(Disque::plein([cx, cy], r + 1.6, c_encre, rep), Melange::Normal);
    let fond = if actif { couleur_disque } else { theme.surface_haute };
    img.disque(Disque::plein([cx, cy], r, fond, rep), Melange::Normal);
    // Demi-lune contrastée qui pivote avec la valeur (clin d'œil cubiste)
    peindre_secteur(
        img,
        rep,
        [cx, cy],
        r * 0.72,
        a_fin - PI * 0.45,
        a_fin + PI * 0.45,
        encre_sur_aplat(fond).alpha(0.18),
        12,
    );
    let c_aig = encre_sur_aplat(fond);
    seg(
        img,
        rep,
        [cx, cy],
        [cx + a_fin.cos() * (r * 0.84), cy + a_fin.sin() * (r * 0.84)],
        2.4,
        c_aig,
    );
    img.disque(Disque::plein([cx, cy], 2.6, c_aig, rep), Melange::Normal);

    texte_centre(
        toile,
        img,
        rep,
        valeur,
        &theme.police_mono,
        if z.l < 48.0 { 7.2 } else { 8.0 },
        700.0,
        Zone::new(z.x - 6.0, y_val, z.l + 12.0, 12.0),
        if survole { theme.texte } else { theme.texte_secondaire },
        densite,
    );
}

/// Peint un en-tête de panneau ou de rack Kinétik : bandeau coloré franc avec pastille géométrique.
#[allow(clippy::too_many_arguments)]
pub fn peindre_bandeau_kinetik(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    titre: &str,
    couleur_bandeau: Couleur,
    densite: f32,
) {
    let c_encre = encre_contour_kinetik(theme);
    let r = (z.h * 0.36).clamp(4.0, 9.0);
    cadre_arrondi(img, rep, z, couleur_bandeau, c_encre, 1.8, r);
    let c_txt = encre_sur_aplat(couleur_bandeau);
    // Pastille géométrique à gauche du titre
    let px = z.x + 11.0;
    let py = z.y + z.h * 0.5;
    img.disque(Disque::plein([px, py], 3.4, c_txt, rep), Melange::Normal);
    texte(
        toile,
        img,
        rep,
        titre,
        &theme.police_mono,
        9.4,
        800.0,
        z.x + 20.0,
        z.y + (z.h - 11.0) * 0.5,
        c_txt,
        densite,
    );
}
