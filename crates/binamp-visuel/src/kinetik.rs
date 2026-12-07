//! Grammaire graphique et animations cinétiques du thème **Kinétik** (inspiré d'Okazz × collage cubiste Picasso).
//!
//! Principes :
//! - **Noyau concentrique central** : décoration au centre, forme d'onde radiale 360° autour,
//!   sliders circulaires concentriques Volume (arc gauche) et Pan (arc droit) tout autour.
//! - **Logos stylisés sans conteneur** : chaque commande (`Play/Pause`, `Précédent`, `Suivant`, `Stop`,
//!   `Ouvrir`, `Aléatoire`, `Répéter`, `Infos`, onglets, actions) est un gros logo géométrique lisible
//!   intégré directement dans le décor sans boîte générique.
//! - **Interface grouillante de micro-détails vivants Okazz** : conduits coudés avec billes qui circulent,
//!   petits leviers mécaniques oscillants, cubes isométriques 3D animés, roues-croix tournantes,
//!   rails-navettes et VU-mètres isométriques réactifs à l'audio (bornés par `BudgetGraphique`).

use crate::dessin::{cadre_arrondi, ligne, rect_arrondi, texte_centre, Zone};
use crate::theme::{contraste_wcag, melanger, BudgetGraphique, ModeTheme, ThemeBinamp};
use binamp_audio::TrameAnalyse;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use toile::{Couleur, Disque, Image, Lecture, Melange, Toile, Vignette};

/// Descripteur géométrique d'un contrôle circulaire concentrique (Volume, Pan ou Onde 360°).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnneauCirculaire {
    pub centre: [f32; 2],
    pub rayon_int: f32,
    pub rayon_ext: f32,
    /// Angle de départ en radians (repère écran : 0 = droite, +PI/2 = bas, -PI/2 = haut).
    pub angle_debut: f32,
    /// Étendue angulaire signée en radians (+ = sens horaire, - = anti-horaire).
    pub angle_span: f32,
}

impl AnneauCirculaire {
    /// Teste si `(x, y)` tombe dans l'anneau (avec une légère marge tactile) et renvoie la valeur normalisée `[0, 1]`.
    pub fn valeur_depuis_point(&self, x: f32, y: f32, verifier_rayon: bool) -> Option<f32> {
        let dx = x - self.centre[0];
        let dy = y - self.centre[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if verifier_rayon && (dist < self.rayon_int - 4.0 || dist > self.rayon_ext + 6.0) {
            return None;
        }
        if dist < 2.0 {
            return None;
        }
        let a = dy.atan2(dx);
        let span = self.angle_span;
        if span.abs() < 1e-4 {
            return None;
        }
        // Cas anneau complet 360° (ex. forme d'onde)
        if span.abs() >= TAU - 0.05 {
            let mut d = (a - self.angle_debut).rem_euclid(TAU);
            if span < 0.0 {
                d = (TAU - d).rem_euclid(TAU);
            }
            return Some((d / TAU).clamp(0.0, 1.0));
        }
        // Cas arc partiel : projeter sur [0, span] avec une petite tolérance aux extrémités si vérification stricte
        let mut rel = (a - self.angle_debut).rem_euclid(TAU);
        if span < 0.0 {
            rel = (self.angle_debut - a).rem_euclid(TAU);
        }
        let abs_span = span.abs();
        let marge_ext = 0.22; // ~12° de tolérance tactile aux bouts de l'arc
        if rel <= abs_span {
            return Some((rel / abs_span).clamp(0.0, 1.0));
        }
        if !verifier_rayon {
            // Pendant un glisser actif, accrocher à l'extrémité la plus proche (0 ou 1)
            let dist_fin = rel - abs_span;
            let dist_deb = TAU - rel;
            return Some(if dist_fin <= dist_deb { 1.0 } else { 0.0 });
        }
        if rel <= abs_span + marge_ext {
            return Some(1.0);
        }
        if TAU - rel <= marge_ext {
            return Some(0.0);
        }
        None
    }

    #[inline]
    pub fn contient(&self, x: f32, y: f32) -> bool {
        self.valeur_depuis_point(x, y, true).is_some()
    }
}

/// Énergie des basses (moyenne des 4 premières bandes FFT), bornée dans `[0, 1]`.
#[inline]
pub fn energie_basses(trame: &TrameAnalyse) -> f32 {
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

/// Couleur d'encre de contour et de tracé mécanique Kinétik.
#[inline]
pub fn encre_contour_kinetik(theme: &ThemeBinamp) -> Couleur {
    match theme.mode {
        ModeTheme::Clair => Couleur([18, 18, 24, 255]),
        ModeTheme::Sombre => melanger(theme.texte, theme.bord_fort, 0.20),
    }
}

/// Couleur d'ombre portée dure décalée façon sérigraphie.
#[inline]
pub fn ombre_dure_couleur(theme: &ThemeBinamp) -> Couleur {
    match theme.mode {
        ModeTheme::Clair => Couleur([18, 18, 24, 210]),
        ModeTheme::Sombre => Couleur([4, 5, 10, 225]),
    }
}

/// Amplitude globale d'animation selon le budget graphique (`Sobre` calme, `Équilibré` fluide, `Riche` foisonnant).
#[inline]
pub fn facteur_animation_budget(budget: BudgetGraphique) -> f32 {
    match budget {
        BudgetGraphique::Sobre => 0.45,
        BudgetGraphique::Equilibre => 1.0,
        BudgetGraphique::Riche => 1.30,
    }
}

/// Couleur signature d'un volet ou d'un module (`0..3`).
#[inline]
pub fn couleur_volet_kinetik(theme: &ThemeBinamp, idx: usize) -> Couleur {
    let pal = theme.couleurs_kinetik();
    pal[idx % 4]
}

/// Peint une carte Kinétik légère (surface + contour net + ombre franche).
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
    cadre_arrondi(img, rep, z, fond, encre_contour_kinetik(theme), 1.8, r);
}

/// Peint un secteur circulaire par éventail de triangles.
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

/// Peint un arc épais segmenté façon Okazz.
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
    if epaisseur > 0.1 {
        for i in 0..sommets.len() {
            seg(img, rep, sommets[i], sommets[(i + 1) % sommets.len()], epaisseur, contour);
        }
    }
}

// =================================================================================================
// 1. MICRO-MÉCANISMES GROUILLANTS OKAZZ (cubes iso 3D, conduits à billes, leviers, roues, navettes)
// =================================================================================================

/// Peint un vrai **cube / prisme isométrique 3D** à trois faces distinctes (haut, gauche, droite)
/// avec contour d'encre net façon vidéos Okazz.
#[allow(clippy::too_many_arguments)]
pub fn peindre_cube_iso(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    centre: [f32; 2],
    demi_l: f32,
    hauteur: f32,
    c_haut: Couleur,
    c_gauche: Couleur,
    c_droite: Couleur,
) {
    let c_encre = encre_contour_kinetik(theme);
    let dx = demi_l;
    let dy = demi_l * 0.56;
    let hh = hauteur * 0.5;
    let cx = centre[0];
    let cy = centre[1];

    // Sommets de la face supérieure (losange iso)
    let t_n = [cx, cy - hh - dy];
    let t_e = [cx + dx, cy - hh];
    let t_s = [cx, cy - hh + dy];
    let t_w = [cx - dx, cy - hh];
    // Sommets inférieurs visibles
    let b_e = [cx + dx, cy + hh];
    let b_s = [cx, cy + hh + dy];
    let b_w = [cx - dx, cy + hh];

    peindre_polygone_contour(img, rep, &[t_w, t_s, b_s, b_w], c_gauche, c_encre, 1.3);
    peindre_polygone_contour(img, rep, &[t_s, t_e, b_e, b_s], c_droite, c_encre, 1.3);
    peindre_polygone_contour(img, rep, &[t_n, t_e, t_s, t_w], c_haut, c_encre, 1.3);
}

/// Peint un **conduit coudé** (polyligne) parcouru par des **petites billes colorées** en circulation continue.
#[allow(clippy::too_many_arguments)]
pub fn peindre_conduit_a_billes(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    points: &[[f32; 2]],
    nb_billes: usize,
    vitesse: f32,
    temps: f32,
    phase: f32,
    couleur_bille: Couleur,
) {
    if points.len() < 2 {
        return;
    }
    let c_encre = encre_contour_kinetik(theme);
    let c_tube_ext = c_encre.alpha(if theme.mode == ModeTheme::Clair { 0.42 } else { 0.36 });
    let c_tube_int = theme.fond.alpha(0.75);

    // Calcul des longueurs cumulées
    let mut segs = Vec::with_capacity(points.len() - 1);
    let mut total = 0.0_f32;
    for w in points.windows(2) {
        let l = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
        segs.push((w[0], w[1], l));
        total += l;
    }
    if total < 2.0 {
        return;
    }

    // Conduit double trait (gaine + lumière intérieure) + coudes arrondis
    for &(a, b, _) in &segs {
        seg(img, rep, a, b, 4.4, c_tube_ext);
    }
    for &p in points {
        img.disque(Disque::plein(p, 2.3, c_tube_ext, rep), Melange::Normal);
    }
    for &(a, b, _) in &segs {
        seg(img, rep, a, b, 2.0, c_tube_int);
    }

    // Billes qui circulent le long du conduit
    let n = nb_billes.max(1);
    for i in 0..n {
        let u = (temps * vitesse + phase + i as f32 / n as f32).rem_euclid(1.0);
        let mut cible = u * total;
        let mut pos = points[0];
        for &(a, b, l) in &segs {
            if cible <= l || l < 0.01 {
                let t = if l > 0.01 { (cible / l).clamp(0.0, 1.0) } else { 0.0 };
                pos = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                break;
            }
            cible -= l;
        }
        img.disque(Disque::plein(pos, 3.6, c_encre, rep), Melange::Normal);
        img.disque(Disque::plein(pos, 2.4, couleur_bille, rep), Melange::Normal);
    }
}

/// Peint un **petit levier mécanique oscillant** sur pivot avec boule colorée à l'extrémité.
#[allow(clippy::too_many_arguments)]
pub fn peindre_levier_anime(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    pivot: [f32; 2],
    longueur: f32,
    angle_centre: f32,
    amplitude: f32,
    temps: f32,
    phase: f32,
    couleur_boule: Couleur,
) {
    let c_encre = encre_contour_kinetik(theme);
    let k = facteur_animation_budget(theme.budget);
    // Mouvement par paliers souples façon mécanique Okazz
    let s = (temps * 1.9 * k + phase).sin();
    let angle = angle_centre + s * amplitude;
    let bout = [
        pivot[0] + angle.cos() * longueur,
        pivot[1] + angle.sin() * longueur,
    ];
    // Petit arc de débattement gradué derrière le levier
    peindre_arc_epais(
        img,
        rep,
        pivot,
        longueur * 0.72,
        angle_centre - amplitude,
        angle_centre + amplitude,
        1.2,
        c_encre.alpha(0.28),
        10,
    );
    // Tige + pivot + boule
    seg(img, rep, pivot, bout, 2.2, c_encre);
    img.disque(Disque::plein(pivot, 3.8, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(pivot, 2.1, theme.surface, rep), Melange::Normal);
    img.disque(Disque::plein(bout, 5.2, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(bout, 3.7, couleur_boule, rep), Melange::Normal);
}

/// Peint une **micro-roue / engrenage croix** qui tourne sur son axe.
#[allow(clippy::too_many_arguments)]
pub fn peindre_roue_okazz(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    centre: [f32; 2],
    rayon: f32,
    angle: f32,
    couleur: Couleur,
) {
    let c_encre = encre_contour_kinetik(theme);
    peindre_arc_epais(img, rep, centre, rayon, 0.0, TAU, 1.5, c_encre.alpha(0.55), 18);
    for k in 0..4 {
        let a = angle + k as f32 * FRAC_PI_2;
        let p0 = [centre[0] + a.cos() * (rayon * 0.25), centre[1] + a.sin() * (rayon * 0.25)];
        let p1 = [centre[0] + a.cos() * (rayon * 1.12), centre[1] + a.sin() * (rayon * 1.12)];
        seg(img, rep, p0, p1, 2.0, if k % 2 == 0 { couleur } else { c_encre.alpha(0.75) });
    }
    img.disque(Disque::plein(centre, (rayon * 0.34).max(2.2), c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(centre, (rayon * 0.18).max(1.2), couleur, rep), Melange::Normal);
}

/// Peint un **petit rail-navette** (glissière courte avec curseur coloré qui fait des allers-retours élastiques).
#[allow(clippy::too_many_arguments)]
pub fn peindre_navette_okazz(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    a: [f32; 2],
    b: [f32; 2],
    temps: f32,
    phase: f32,
    couleur: Couleur,
) {
    let c_encre = encre_contour_kinetik(theme);
    let k = facteur_animation_budget(theme.budget);
    seg(img, rep, a, b, 3.2, c_encre.alpha(0.32));
    img.disque(Disque::plein(a, 2.2, c_encre.alpha(0.5), rep), Melange::Normal);
    img.disque(Disque::plein(b, 2.2, c_encre.alpha(0.5), rep), Melange::Normal);
    let u = 0.5 + 0.5 * (temps * 1.6 * k + phase).sin();
    let pos = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
    img.disque(Disque::plein(pos, 4.6, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(pos, 3.1, couleur, rep), Melange::Normal);
}

/// Peint un **VU-mètre isométrique Okazz** : empilement de briques isométriques 3D + losange de crête rebondissant.
#[allow(clippy::too_many_arguments)]
pub fn peindre_vumetre_okazz(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    niveau: f32,
    bandes: &[f32],
    temps: f32,
    en_lecture: bool,
    inverse_couleurs: bool,
) {
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let k_anim = facteur_animation_budget(theme.budget);
    let n_etages = 8usize;
    let pas_y = (z.h - 14.0) / n_etages as f32;
    let demi_l = (z.l * 0.42).clamp(6.0, 12.0);
    let cx = z.x + z.l * 0.5;
    let niv = niveau.clamp(0.0, 1.0);

    // Rail fin vertical derrière la pile iso
    seg(
        img,
        rep,
        [cx, z.y + 6.0],
        [cx, z.bas() - 6.0],
        1.4,
        c_encre.alpha(0.24),
    );

    for i in 0..n_etages {
        let frac = (i as f32 + 0.35) / n_etages as f32;
        let b_val = bandes
            .get((i * bandes.len()) / n_etages.max(1))
            .copied()
            .unwrap_or(niv);
        let seuil = (niv * 0.65 + b_val * 0.45).clamp(0.0, 1.0);
        let allume = en_lecture && seuil >= frac * 0.85;
        let cy = z.bas() - 9.0 - i as f32 * pas_y;
        let decal_x = if allume {
            (temps * 4.2 * k_anim + i as f32 * 0.7).sin() * 1.8 * k_anim
        } else {
            0.0
        };
        let col_idx = if inverse_couleurs { 3 - (i % 4) } else { i % 4 };
        let c_base = if allume {
            pal[col_idx]
        } else {
            theme.surface_haute.alpha(0.55)
        };
        let c_g = melanger(c_base, Couleur([12, 14, 20, 255]), 0.24);
        let c_d = melanger(c_base, Couleur([255, 255, 255, 255]), 0.16);
        let h_brique = (pas_y * 0.44).clamp(3.2, 6.5) * if allume { 1.15 } else { 0.80 };
        peindre_cube_iso(
            img,
            rep,
            theme,
            [cx + decal_x, cy],
            demi_l * if allume { 1.0 } else { 0.78 },
            h_brique,
            c_base,
            c_g,
            c_d,
        );
    }
}

/// Peint le fond grouillant Okazz d'une façade Kinétik :
/// trame de points d'atelier, quarts de cercle aux coins et micro-formes géométriques subtiles.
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
    let alpha_geo = if theme.mode == ModeTheme::Clair { 0.11 } else { 0.09 };

    // Quarts de cercle architecturaux dans les coins qui basculent doucement
    let r1 = (z.l.min(z.h) * 0.20).clamp(36.0, 110.0) * (1.0 + basses * 0.07 * k_anim);
    let rot = (temps * 0.18 * k_anim).sin() * 0.15;
    peindre_secteur(img, rep, [z.x + 4.0, z.y + 4.0], r1, rot, FRAC_PI_2 + rot, pal[2].alpha(alpha_geo), 16);
    peindre_secteur(
        img,
        rep,
        [z.droite() - 4.0, z.bas() - 4.0],
        r1 * 0.90,
        PI - rot,
        PI * 1.5 - rot,
        pal[0].alpha(alpha_geo),
        16,
    );

    // Discrète trame de points d'atelier Okazz
    if theme.budget != BudgetGraphique::Sobre && z.l >= 220.0 && z.h >= 120.0 {
        let pas = 32.0;
        let c_pt = encre_contour_kinetik(theme).alpha(if theme.mode == ModeTheme::Clair { 0.08 } else { 0.06 });
        let mut y = z.y + 18.0;
        let mut row = 0usize;
        while y < z.bas() - 14.0 {
            let mut x = z.x + 18.0 + if row % 2 == 1 { pas * 0.5 } else { 0.0 };
            while x < z.droite() - 14.0 {
                img.disque(Disque::plein([x, y], 1.1, c_pt, rep), Melange::Normal);
                x += pas;
            }
            y += pas;
            row += 1;
        }
    }
}

// =================================================================================================
// 2. NOYAU CONCENTRIQUE CENTRAL (Onde 360°, Sliders circulaires Volume & Pan, Collage central)
// =================================================================================================

/// Peint la **forme d'onde concentrique 360°** autour du centre `centre`, entre `r_int` et `r_ext`.
/// Départ à midi (`-PI/2`), progression sens horaire. Retourne l'`AnneauCirculaire` interactif.
#[allow(clippy::too_many_arguments)]
pub fn peindre_onde_concentrique_kinetik(
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    centre: [f32; 2],
    r_int: f32,
    r_ext: f32,
    forme: &[f32],
    trame: &TrameAnalyse,
    progression: f32,
    en_lecture: bool,
    survol: Option<[f32; 2]>,
    temps: f32,
) -> AnneauCirculaire {
    let anneau = AnneauCirculaire {
        centre,
        rayon_int: r_int,
        rayon_ext: r_ext,
        angle_debut: -FRAC_PI_2,
        angle_span: TAU,
    };
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let k_anim = facteur_animation_budget(theme.budget);
    let prog = progression.clamp(0.0, 1.0);
    let surv = survol.is_some_and(|[px, py]| anneau.contient(px, py));

    // Fin rail circulaire de base
    peindre_arc_epais(
        img,
        rep,
        centre,
        r_int + 1.5,
        0.0,
        TAU,
        1.4,
        c_encre.alpha(if surv { 0.45 } else { 0.25 }),
        48,
    );

    let nb_rayons = if theme.budget == BudgetGraphique::Sobre { 54usize } else { 76usize };
    let max_len = (r_ext - r_int - 3.0).max(8.0);
    for i in 0..nb_rayons {
        let frac = i as f32 / nb_rayons as f32;
        let a = -FRAC_PI_2 + frac * TAU;
        let amp = if !forme.is_empty() {
            let idx = ((frac * (forme.len() - 1) as f32).round() as usize).min(forme.len() - 1);
            forme[idx].clamp(0.14, 1.0)
        } else {
            0.30 + 0.52 * (frac * 12.0).sin().abs()
        };
        let spec = if en_lecture && !trame.bandes.is_empty() {
            let bi = (i * trame.bandes.len()) / nb_rayons.max(1);
            trame.bandes.get(bi).copied().unwrap_or(0.0)
        } else {
            0.0
        };
        let danse = if en_lecture {
            (1.0 + spec * 0.42 * k_anim + (temps * 4.4 * k_anim + i as f32 * 0.38).sin() * 0.08 * k_anim)
                .clamp(0.45, 1.25)
        } else {
            1.0
        };
        let len = (max_len * (0.22 + 0.78 * amp) * danse).clamp(3.0, max_len);
        let r0 = r_int + 2.0;
        let r1 = r0 + len;
        let passe = frac <= prog;
        let col = if passe {
            pal[i % 4]
        } else {
            c_encre.alpha(if theme.mode == ModeTheme::Clair { 0.24 } else { 0.26 })
        };
        let p0 = [centre[0] + a.cos() * r0, centre[1] + a.sin() * r0];
        let p1 = [centre[0] + a.cos() * r1, centre[1] + a.sin() * r1];
        seg(img, rep, p0, p1, if passe { 2.7 } else { 1.7 }, col);
        if passe && i % 4 == 0 {
            img.disque(Disque::plein(p1, 1.8, c_encre, rep), Melange::Normal);
        }
    }

    // Tête de lecture : aiguille + bille vive sur l'anneau
    let a_tete = -FRAC_PI_2 + prog * TAU;
    let p_int = [centre[0] + a_tete.cos() * (r_int - 1.0), centre[1] + a_tete.sin() * (r_int - 1.0)];
    let p_ext = [centre[0] + a_tete.cos() * (r_ext + 1.5), centre[1] + a_tete.sin() * (r_ext + 1.5)];
    seg(img, rep, p_int, p_ext, 2.2, c_encre);
    let r_b = if surv { 5.2 } else { 4.2 };
    img.disque(Disque::plein(p_ext, r_b + 1.5, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(p_ext, r_b, pal[1], rep), Melange::Normal);

    anneau
}

/// Peint un **slider circulaire concentrique** (Volume à gauche ou Pan à droite) avec graduations,
/// arc coloré, poignée-bille coulissante et étiquette lisible.
#[allow(clippy::too_many_arguments)]
pub fn peindre_slider_circulaire_kinetik(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    anneau: AnneauCirculaire,
    norm: f32,
    bipolaire: bool,
    etiquette: &str,
    valeur_txt: &str,
    couleur_arc: Couleur,
    actif: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
) {
    let c_encre = encre_contour_kinetik(theme);
    let r_mid = 0.5 * (anneau.rayon_int + anneau.rayon_ext);
    let a0 = anneau.angle_debut;
    let a1 = anneau.angle_debut + anneau.angle_span;
    let surv = survol.is_some_and(|[px, py]| anneau.contient(px, py));
    let n = norm.clamp(0.0, 1.0);

    // Gaine de l'arc (piste creuse Okazz)
    peindre_arc_epais(
        img,
        rep,
        anneau.centre,
        r_mid,
        a0,
        a1,
        7.5,
        c_encre.alpha(if surv { 0.52 } else { 0.30 }),
        24,
    );
    peindre_arc_epais(
        img,
        rep,
        anneau.centre,
        r_mid,
        a0,
        a1,
        4.2,
        theme.surface,
        24,
    );

    // Crans de graduation radiaux discrets
    for k in 0..=8 {
        let f = k as f32 / 8.0;
        let a = a0 + f * anneau.angle_span;
        let long = k == 0 || k == 4 || k == 8;
        let p0 = [
            anneau.centre[0] + a.cos() * (r_mid + 4.8),
            anneau.centre[1] + a.sin() * (r_mid + 4.8),
        ];
        let p1 = [
            anneau.centre[0] + a.cos() * (r_mid + if long { 9.2 } else { 7.0 }),
            anneau.centre[1] + a.sin() * (r_mid + if long { 9.2 } else { 7.0 }),
        ];
        seg(
            img,
            rep,
            p0,
            p1,
            if long { 1.6 } else { 1.0 },
            if bipolaire && k == 4 { couleur_arc } else { c_encre.alpha(0.45) },
        );
    }

    // Arc actif coloré
    let a_val = a0 + n * anneau.angle_span;
    if actif {
        if bipolaire {
            let a_mid = a0 + 0.5 * anneau.angle_span;
            if (n - 0.5).abs() > 0.015 {
                peindre_arc_epais(img, rep, anneau.centre, r_mid, a_mid, a_val, 5.2, couleur_arc, 16);
            }
        } else if n > 0.01 {
            peindre_arc_epais(img, rep, anneau.centre, r_mid, a0, a_val, 5.4, couleur_arc, 18);
        }
    }

    // Poignée-bille coulissante sur l'arc
    let p_cur = [
        anneau.centre[0] + a_val.cos() * r_mid,
        anneau.centre[1] + a_val.sin() * r_mid,
    ];
    let r_cur = if surv { 7.6 } else { 6.2 };
    img.disque(
        Disque::plein([p_cur[0] + 1.4, p_cur[1] + 1.4], r_cur, ombre_dure_couleur(theme), rep),
        Melange::Normal,
    );
    img.disque(Disque::plein(p_cur, r_cur + 1.7, c_encre, rep), Melange::Normal);
    img.disque(
        Disque::plein(p_cur, r_cur, if actif { couleur_arc } else { theme.surface_haute }, rep),
        Melange::Normal,
    );
    img.disque(
        Disque::plein(p_cur, r_cur * 0.34, encre_sur_aplat(couleur_arc), rep),
        Melange::Normal,
    );

    // Étiquette (toujours en haut) et valeur (toujours en bas) placées proprement aux extrémités de l'arc
    let p_a0 = [
        anneau.centre[0] + a0.cos() * (r_mid + 12.0),
        anneau.centre[1] + a0.sin() * (r_mid + 12.0),
    ];
    let p_a1 = [
        anneau.centre[0] + a1.cos() * (r_mid + 12.0),
        anneau.centre[1] + a1.sin() * (r_mid + 12.0),
    ];
    let (p_haut, p_bas) = if p_a0[1] <= p_a1[1] { (p_a0, p_a1) } else { (p_a1, p_a0) };
    let c_lbl_vif = if theme.mode == ModeTheme::Clair {
        melanger(couleur_arc, Couleur([20, 20, 26, 255]), 0.34)
    } else {
        couleur_arc
    };
    texte_centre(
        toile,
        img,
        rep,
        etiquette,
        &theme.police_mono,
        7.8,
        800.0,
        Zone::new(p_haut[0] - 20.0, p_haut[1] - 7.0, 40.0, 11.0),
        if surv { c_lbl_vif } else { theme.texte_secondaire },
        densite,
    );
    texte_centre(
        toile,
        img,
        rep,
        valeur_txt,
        &theme.police_mono,
        8.2,
        800.0,
        Zone::new(p_bas[0] - 22.0, p_bas[1] - 4.0, 44.0, 11.0),
        if surv || !actif { c_lbl_vif } else { theme.texte },
        densite,
    );
}

// =================================================================================================
// 3. GROS LOGOS STYLISÉS SANS CONTENEUR (intégrés directement au décor Okazz)
// =================================================================================================

/// Type de logo de commande sans conteneur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogoCommandeKinetik {
    PlayPause,
    Precedent,
    Suivant,
    Stop,
    Ouvrir,
    Aleatoire,
    Repeter,
    Infos,
    Muet,
}

/// Peint un **gros logo stylisé sans conteneur** qui s'intègre directement au décor Okazz,
/// avec géométrie bicolore, ombre portée franche et animation au survol / à l'état actif.
#[allow(clippy::too_many_arguments)]
pub fn peindre_logo_commande_kinetik(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    logo: LogoCommandeKinetik,
    actif: bool,
    survole: bool,
    survol_curseur: Option<[f32; 2]>,
    temps: f32,
    trame: &TrameAnalyse,
    badge_extra: Option<&str>,
    densite: f32,
) {
    let pal = theme.couleurs_kinetik();
    let c_encre = encre_contour_kinetik(theme);
    let c_ombre = ombre_dure_couleur(theme);
    let k_anim = facteur_animation_budget(theme.budget);
    let basses = if actif { energie_basses(trame) } else { 0.0 };
    let cx = z.x + z.l * 0.5;
    let cy = z.y + z.h * 0.5;
    let s = (z.l.min(z.h) * 0.44).max(8.0);
    let ech = if survole { 1.12 } else { 1.0 } * (1.0 + basses * 0.07 * k_anim);
    let r = s * ech;
    let off = if survole { 1.4 } else { 2.8 };

    match logo {
        LogoCommandeKinetik::PlayPause => {
            // Grand logo sculptural Œil-Play / Pause SANS boîte : amande cubiste + iris + symbole + arcs orbitants
            let a_orb = temps * if actif { 1.35 } else { 0.30 } * k_anim;
            peindre_arc_epais(img, rep, [cx, cy], r * 1.18, a_orb, a_orb + PI * 0.55, 2.6, pal[1], 14);
            peindre_arc_epais(img, rep, [cx, cy], r * 1.18, a_orb + PI, a_orb + PI * 1.55, 2.6, pal[3], 14);
            let orb = [cx + (a_orb + PI * 0.78).cos() * (r * 1.18), cy + (a_orb + PI * 0.78).sin() * (r * 1.18)];
            img.disque(Disque::plein(orb, 3.0, pal[2], rep), Melange::Normal);

            // Amande cubiste (sans cadre carré autour !)
            let rx = r * 1.08;
            let ry = r * 0.68;
            let mut amande_om = Vec::with_capacity(24);
            let mut amande = Vec::with_capacity(24);
            for i in 0..=10 {
                let f = i as f32 / 10.0;
                let x = -rx + 2.0 * rx * f;
                let y = -(f * PI).sin() * ry;
                amande.push([cx + x, cy + y]);
                amande_om.push([cx + x + off, cy + y + off, 0.0]);
            }
            for i in 1..10 {
                let f = 1.0 - i as f32 / 10.0;
                let x = -rx + 2.0 * rx * f;
                let y = (f * PI).sin() * ry;
                amande.push([cx + x, cy + y]);
                amande_om.push([cx + x + off, cy + y + off, 0.0]);
            }
            img.polygone(rep, &amande_om, c_ombre);
            peindre_polygone_contour(img, rep, &amande, pal[0], c_encre, 2.2);

            // Iris qui suit subtilement le curseur ou danse avec la musique
            let (dx, dy) = if let Some([mx, my]) = survol_curseur {
                let vx = mx - cx;
                let vy = my - cy;
                let dist = (vx * vx + vy * vy).sqrt().max(1.0);
                let sc = (dist / 130.0).min(1.0) * (r * 0.16);
                (vx / dist * sc, vy / dist * sc * 0.65)
            } else if actif {
                ((temps * 2.2 * k_anim).sin() * r * 0.09, (temps * 3.1 * k_anim).cos() * r * 0.05)
            } else {
                (0.0, 0.0)
            };
            let ci = [cx + dx, cy + dy];
            let ri = r * 0.56;
            let c_iris = if actif { pal[1] } else if survole { pal[3] } else { pal[2] };
            img.disque(Disque::plein(ci, ri + 1.8, c_encre, rep), Melange::Normal);
            img.disque(Disque::plein(ci, ri, c_iris, rep), Melange::Normal);
            let c_sym = encre_sur_aplat(c_iris);
            let k_s = (ri * 0.56).clamp(4.5, 9.5);
            if actif {
                let wb = (k_s * 0.42).clamp(2.2, 3.6);
                let hb = k_s * 1.55;
                let d_b = k_s * 0.48;
                rect_arrondi(img, rep, Zone::new(ci[0] - d_b - wb * 0.5, ci[1] - hb * 0.5, wb, hb), c_sym, 1.3);
                rect_arrondi(img, rep, Zone::new(ci[0] + d_b - wb * 0.5, ci[1] - hb * 0.5, wb, hb), c_sym, 1.3);
            } else {
                img.polygone(
                    rep,
                    &[
                        [ci[0] - k_s * 0.50, ci[1] - k_s * 0.85, 0.0],
                        [ci[0] + k_s * 0.92, ci[1], 0.0],
                        [ci[0] - k_s * 0.50, ci[1] + k_s * 0.85, 0.0],
                    ],
                    c_sym,
                );
            }
        }
        LogoCommandeKinetik::Precedent => {
            // Double triangle-éclair bicolore sans cadre qui recule élastiquement au survol
            let shift = if survole { -2.5 } else { 0.0 };
            let c1 = pal[2];
            let c2 = pal[0];
            // Barre verticale de butée
            let z_bar = Zone::new(cx - r * 0.92 + shift, cy - r * 0.72, 4.4, r * 1.44);
            rect_arrondi(img, rep, Zone::new(z_bar.x + off, z_bar.y + off, z_bar.l, z_bar.h), c_ombre, 2.0);
            cadre_arrondi(img, rep, z_bar, c2, c_encre, 1.6, 2.0);
            // Deux chevrons triangulaires imbriqués
            for (k, dx) in [(0, -0.05_f32), (1, 0.42_f32)] {
                let ox = cx + dx * r + shift;
                let t_om = [
                    [ox + r * 0.52 + off, cy - r * 0.72 + off, 0.0],
                    [ox + r * 0.52 + off, cy + r * 0.72 + off, 0.0],
                    [ox - r * 0.48 + off, cy + off, 0.0],
                ];
                img.polygone(rep, &t_om, c_ombre);
                let pts = [
                    [ox + r * 0.52, cy - r * 0.72],
                    [ox + r * 0.52, cy + r * 0.72],
                    [ox - r * 0.48, cy],
                ];
                peindre_polygone_contour(img, rep, &pts, if k == 0 { c1 } else { c2 }, c_encre, 1.8);
            }
        }
        LogoCommandeKinetik::Suivant => {
            // Double triangle-éclair bicolore sans cadre qui avance au survol
            let shift = if survole { 2.5 } else { 0.0 };
            let c1 = pal[3];
            let c2 = pal[0];
            let z_bar = Zone::new(cx + r * 0.92 - 4.4 + shift, cy - r * 0.72, 4.4, r * 1.44);
            rect_arrondi(img, rep, Zone::new(z_bar.x + off, z_bar.y + off, z_bar.l, z_bar.h), c_ombre, 2.0);
            cadre_arrondi(img, rep, z_bar, c2, c_encre, 1.6, 2.0);
            for (k, dx) in [(0, 0.05_f32), (1, -0.42_f32)] {
                let ox = cx + dx * r + shift;
                let t_om = [
                    [ox - r * 0.52 + off, cy - r * 0.72 + off, 0.0],
                    [ox - r * 0.52 + off, cy + r * 0.72 + off, 0.0],
                    [ox + r * 0.48 + off, cy + off, 0.0],
                ];
                img.polygone(rep, &t_om, c_ombre);
                let pts = [
                    [ox - r * 0.52, cy - r * 0.72],
                    [ox - r * 0.52, cy + r * 0.72],
                    [ox + r * 0.48, cy],
                ];
                peindre_polygone_contour(img, rep, &pts, if k == 0 { c1 } else { c2 }, c_encre, 1.8);
            }
        }
        LogoCommandeKinetik::Stop => {
            // Cube isométrique 3D sculptural SANS cadre qui s'enfonce quand on le survole
            let dy = if survole { 2.2 } else { (temps * 2.0 * k_anim).sin() * 1.2 };
            let c_top = pal[1];
            let c_left = melanger(pal[1], Couleur([14, 14, 20, 255]), 0.30);
            let c_right = pal[0];
            peindre_cube_iso(img, rep, theme, [cx, cy + dy], r * 0.88, r * 0.82, c_top, c_left, c_right);
        }
        LogoCommandeKinetik::Ouvrir => {
            // Logo éjection / porte-flèche bicolore lévitante SANS conteneur
            let lev = if survole { -2.8 } else { (temps * 2.6 * k_anim).sin() * 1.4 };
            let c_tri = if survole { pal[0] } else { pal[1] };
            let tri_om = [
                [cx + off, cy - r * 0.92 + lev + off, 0.0],
                [cx - r * 0.88 + off, cy + r * 0.16 + lev + off, 0.0],
                [cx + r * 0.88 + off, cy + r * 0.16 + lev + off, 0.0],
            ];
            img.polygone(rep, &tri_om, c_ombre);
            peindre_polygone_contour(
                img,
                rep,
                &[
                    [cx, cy - r * 0.92 + lev],
                    [cx - r * 0.88, cy + r * 0.16 + lev],
                    [cx + r * 0.88, cy + r * 0.16 + lev],
                ],
                c_tri,
                c_encre,
                1.9,
            );
            let z_socle = Zone::new(cx - r * 0.88, cy + r * 0.42, r * 1.76, (r * 0.34).clamp(4.0, 6.0));
            rect_arrondi(img, rep, Zone::new(z_socle.x + off, z_socle.y + off, z_socle.l, z_socle.h), c_ombre, 2.5);
            cadre_arrondi(img, rep, z_socle, pal[2], c_encre, 1.6, 2.5);
        }
        LogoCommandeKinetik::Aleatoire => {
            // Deux conduits croisés avec pointes de flèches et bille animée quand actif — SANS cadre !
            let c_a = if actif || survole { pal[0] } else { c_encre.alpha(0.68) };
            let c_b = if actif || survole { pal[2] } else { c_encre.alpha(0.55) };
            let x0 = cx - r * 0.92;
            let x1 = cx + r * 0.92;
            let y0 = cy - r * 0.48;
            let y1 = cy + r * 0.48;
            seg(img, rep, [x0, y0], [x1, y1], 3.0, c_a);
            seg(img, rep, [x0, y1], [x1, y0], 3.0, c_b);
            // Pointes de flèches à droite
            img.polygone(rep, &[[x1 + 2.0, y1, 0.0], [x1 - 5.5, y1 - 4.0, 0.0], [x1 - 5.5, y1 + 4.0, 0.0]], c_a);
            img.polygone(rep, &[[x1 + 2.0, y0, 0.0], [x1 - 5.5, y0 - 4.0, 0.0], [x1 - 5.5, y0 + 4.0, 0.0]], c_b);
            if actif || survole {
                let u = (temps * 1.4 * k_anim).rem_euclid(1.0);
                let bp = [x0 + (x1 - x0) * u, y0 + (y1 - y0) * u];
                img.disque(Disque::plein(bp, 3.8, c_encre, rep), Melange::Normal);
                img.disque(Disque::plein(bp, 2.5, pal[1], rep), Melange::Normal);
            }
        }
        LogoCommandeKinetik::Repeter => {
            // Boucle double-arc rotative SANS cadre (+ badge "1" au centre si ModeRepetition::Piste)
            let c_r = if actif || survole { pal[3] } else { c_encre.alpha(0.65) };
            let rot = if actif { temps * 1.6 * k_anim } else { 0.0 };
            let rr = r * 0.80;
            peindre_arc_epais(img, rep, [cx, cy], rr, rot, rot + PI * 0.78, 3.0, c_r, 14);
            peindre_arc_epais(img, rep, [cx, cy], rr, rot + PI, rot + PI * 1.78, 3.0, if actif { pal[0] } else { c_r }, 14);
            // Deux pointes directionnelles aux extrémités des arcs
            for (a, col) in [(rot + PI * 0.78, c_r), (rot + PI * 1.78, if actif { pal[0] } else { c_r })] {
                let p = [cx + a.cos() * rr, cy + a.sin() * rr];
                img.disque(Disque::plein(p, 3.2, c_encre, rep), Melange::Normal);
                img.disque(Disque::plein(p, 2.0, col, rep), Melange::Normal);
            }
            if let Some(txt) = badge_extra {
                texte_centre(
                    toile,
                    img,
                    rep,
                    txt,
                    &theme.police_mono,
                    8.5,
                    800.0,
                    Zone::new(cx - 8.0, cy - 6.0, 16.0, 12.0),
                    if actif { pal[0] } else { theme.texte },
                    densite,
                );
            }
        }
        LogoCommandeKinetik::Infos => {
            // Glyphe losange + "i" stylisé sans cadre lourd
            let c_f = if survole { pal[2] } else { pal[0] };
            let rx = r * 0.84;
            let ry = r * 0.84;
            img.polygone(
                rep,
                &[
                    [cx + off, cy - ry + off, 0.0],
                    [cx + rx + off, cy + off, 0.0],
                    [cx + off, cy + ry + off, 0.0],
                    [cx - rx + off, cy + off, 0.0],
                ],
                c_ombre,
            );
            peindre_polygone_contour(
                img,
                rep,
                &[[cx, cy - ry], [cx + rx, cy], [cx, cy + ry], [cx - rx, cy]],
                c_f,
                c_encre,
                1.8,
            );
            texte_centre(
                toile,
                img,
                rep,
                "i",
                &theme.police_sans,
                12.5,
                800.0,
                Zone::new(cx - 8.0, cy - 8.0, 16.0, 16.0),
                encre_sur_aplat(c_f),
                densite,
            );
        }
        LogoCommandeKinetik::Muet => {
            // Petit haut-parleur géométrique sans boîte
            let c_f = if actif { pal[1] } else if survole { pal[0] } else { theme.texte_secondaire };
            peindre_polygone_contour(
                img,
                rep,
                &[
                    [cx - r * 0.75, cy - r * 0.35],
                    [cx - r * 0.25, cy - r * 0.35],
                    [cx + r * 0.35, cy - r * 0.82],
                    [cx + r * 0.35, cy + r * 0.82],
                    [cx - r * 0.25, cy + r * 0.35],
                    [cx - r * 0.75, cy + r * 0.35],
                ],
                c_f,
                c_encre,
                1.5,
            );
            if actif {
                seg(img, rep, [cx + r * 0.48, cy - r * 0.42], [cx + r * 0.95, cy + r * 0.42], 2.2, pal[1]);
                seg(img, rep, [cx + r * 0.95, cy - r * 0.42], [cx + r * 0.48, cy + r * 0.42], 2.2, pal[1]);
            } else {
                peindre_arc_epais(img, rep, [cx + r * 0.25, cy], r * 0.52, -0.7, 0.7, 1.8, c_f, 8);
            }
        }
    }
}

/// Peint le **noyau collage cinétique Okazz** au centre du système concentrique (manipulable comme un disque).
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

    let cx = z.x + z.l * 0.5;
    let cy = z.y + z.h * 0.5;
    let r_max = (z.l.min(z.h) * 0.48).max(16.0);

    // 4 quarts de cercle mobiles à contre-sens qui pulsent avec les basses (sans cadre carré !)
    let a1 = angle * 0.75 + temps * 0.12 * k_anim;
    let a2 = -angle * 0.50 + PI * 0.35 - temps * 0.09 * k_anim;
    let r_q1 = r_max * (0.96 + basses * 0.07 * k_anim);
    let r_q2 = r_max * (0.86 + (temps * 2.4 * k_anim).sin() * 0.035);

    img.disque(
        Disque::plein([cx + 2.2, cy + 2.2], r_q1, ombre_dure_couleur(theme), rep),
        Melange::Normal,
    );
    peindre_secteur(img, rep, [cx, cy], r_q1, a1, a1 + PI * 0.58, pal[2], 16);
    peindre_secteur(img, rep, [cx, cy], r_q1, a1 + PI, a1 + PI * 1.58, pal[0], 16);
    peindre_secteur(img, rep, [cx, cy], r_q2, a2, a2 + PI * 0.44, pal[3], 14);
    peindre_secteur(img, rep, [cx, cy], r_q2, a2 + PI, a2 + PI * 1.44, pal[1], 14);
    peindre_arc_epais(img, rep, [cx, cy], r_q1, 0.0, TAU, 2.0, c_encre, 36);

    // Médaillon central (pochette découpée ou cible cubiste)
    let r_med = r_max * 0.60;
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
            Disque::plein([cx, cy], r_med * 0.50, Couleur([252, 250, 244, 255]), rep),
            Melange::Normal,
        );
    }
    // Axe central
    img.disque(Disque::plein([cx, cy], (r_med * 0.22).max(3.4), c_encre, rep), Melange::Normal);
    img.disque(
        Disque::plein([cx, cy], (r_med * 0.11).max(1.8), if survole { pal[0] } else { theme.surface }, rep),
        Melange::Normal,
    );

    // Bille satellite orbitant sur le bord du disque
    let b_pos = [cx + (a1 * 1.5).cos() * r_q1, cy + (a1 * 1.5).sin() * r_q1];
    img.disque(Disque::plein(b_pos, 4.2, c_encre, rep), Melange::Normal);
    img.disque(Disque::plein(b_pos, 2.8, pal[1], rep), Melange::Normal);
}

/// Peint la barre d'onde linéaire en pilules polychromes (utilisée en mode Léger compact).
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
    let inner = z.retrait(2.0);
    if inner.l < 16.0 || inner.h < 6.0 {
        return;
    }
    let pas = 7.5;
    let n = ((inner.l / pas).floor() as usize).clamp(8, 72);
    let pas_eff = inner.l / n as f32;
    let w_pil = (pas_eff * 0.62).clamp(2.8, 5.8);
    let cy = inner.y + inner.h * 0.5;
    let prog = progression.clamp(0.0, 1.0);

    for i in 0..n {
        let frac = (i as f32 + 0.5) / n as f32;
        let amp_base = if !forme.is_empty() {
            let idx = ((frac * (forme.len() - 1) as f32).round() as usize).min(forme.len() - 1);
            forme[idx].clamp(0.14, 1.0)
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
        let h_pil = (inner.h * 0.88 * amp_base * danse).clamp(4.0, inner.h);
        let px = inner.x + i as f32 * pas_eff + (pas_eff - w_pil) * 0.5;
        let py = cy - h_pil * 0.5;
        let z_pil = Zone::new(px, py, w_pil, h_pil);
        let passe = frac <= prog;
        let fond_p = if passe { pal[i % 4] } else { c_encre.alpha(0.16) };
        rect_arrondi(img, rep, z_pil, fond_p, w_pil * 0.5);
    }

    let x_tete = inner.x + prog * inner.l;
    let r_t = if survole { 4.8 } else { 3.8 };
    let pts = [[x_tete, cy - r_t], [x_tete + r_t, cy], [x_tete, cy + r_t], [x_tete - r_t, cy]];
    peindre_polygone_contour(img, rep, &pts, pal[1], c_encre, 1.4);
}

/// Peint un potard rotatif cubiste (sans cadre carré, pour les racks Compresseur & Imagerie Stéréo).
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

    let a_dep = 135.0_f32.to_radians();
    let a_fin = a_dep + norm.clamp(0.0, 1.0) * 270.0_f32.to_radians();
    peindre_arc_epais(img, rep, [cx, cy], r + 3.4, a_dep, a_dep + 270.0_f32.to_radians(), 1.8, c_encre.alpha(0.25), 18);
    if norm > 0.01 {
        peindre_arc_epais(img, rep, [cx, cy], r + 3.4, a_dep, a_fin, 2.4, couleur_disque, 18);
    }

    let off = if survole { 1.2 } else { 2.0 };
    img.disque(Disque::plein([cx + off, cy + off], r, c_ombre, rep), Melange::Normal);
    img.disque(Disque::plein([cx, cy], r + 1.6, c_encre, rep), Melange::Normal);
    let fond = if actif { couleur_disque } else { theme.surface_haute };
    img.disque(Disque::plein([cx, cy], r, fond, rep), Melange::Normal);
    peindre_secteur(img, rep, [cx, cy], r * 0.72, a_fin - PI * 0.45, a_fin + PI * 0.45, encre_sur_aplat(fond).alpha(0.18), 12);
    let c_aig = encre_sur_aplat(fond);
    seg(img, rep, [cx, cy], [cx + a_fin.cos() * (r * 0.84), cy + a_fin.sin() * (r * 0.84)], 2.4, c_aig);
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
