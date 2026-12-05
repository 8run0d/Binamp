//! Panneau Paramètres épuré avec icônes vectorielles :
//! 1. Apparence (Thème Binamp Classique / Papier, Climat sombre/clair + Lueur, Couleur d'accent, Budget graphique)
//! 2. Lecteur & Fenêtres (Playlist au démarrage + Réancrer les panneaux)
//! 3. Réseau & Mises à jour (Hors-ligne total / Réseau autorisé, MAJ auto, Ignorer, Vérifier/Installer)

use crate::maj::{EtatMiseAJour, VERSION_COURANTE};
use crate::reglages::{tsl_vers_rvb, ReglagesBinamp};
use binamp_visuel::{
    bouton_texte, cadre, cadre_theme, ligne, lueur_rect, rect, rect_theme, texte, texte_centre,
    BudgetGraphique, ModeTheme, StyleTheme, ThemeBinamp, Zone,
};
use toile::{Couleur, Disque, Image, Melange, Toile};

#[derive(Clone, Debug, Default)]
pub struct GeometrieParametres {
    pub boutons_style: [(Zone, StyleTheme); 2],
    pub boutons_mode: [(Zone, ModeTheme); 2],
    pub barre_budget: Zone,
    pub pastilles_accent: Vec<(Zone, usize)>,
    pub barre_teinte: Zone,
    pub bouton_glow_off: Zone,
    pub barre_glow: Zone,
    pub boutons_playlist_demarrage: [(Zone, bool); 2],
    pub boutons_reseau: [(Zone, bool); 2],
    pub bouton_maj_auto: Zone,
    pub bouton_ignorer_maj: Zone,
    pub bouton_verifier_maj: Zone,
    pub bouton_installer_maj: Zone,
    pub bouton_raz_panneaux: Zone,
}

/// Convertit une abscisse horizontale sur `barre_budget` en cran de budget graphique (3 crans).
pub fn budget_depuis_x(barre: Zone, x: f32) -> BudgetGraphique {
    if barre.l <= 1.0 {
        return BudgetGraphique::Equilibre;
    }
    let t = ((x - barre.x) / barre.l).clamp(0.0, 1.0);
    if t < 0.25 {
        BudgetGraphique::Sobre
    } else if t < 0.75 {
        BudgetGraphique::Equilibre
    } else {
        BudgetGraphique::Riche
    }
}

/* ——— Petites icônes vectorielles 100 % portables (Linux & Windows) ——— */

#[derive(Clone, Copy)]
enum IconeParam {
    Classique,
    Papier,
    Lune,
    Soleil,
    Liste,
    Conserver,
    Reancrer,
    HorsLigne,
    Reseau,
    AutoMaj,
    Ignorer,
    Verifier,
    Telecharger,
}

fn peindre_icone_param(
    img: &mut Image,
    rep: u32,
    icone: IconeParam,
    cx: f32,
    cy: f32,
    encre: Couleur,
    fond_bouton: Couleur,
) {
    match icone {
        IconeParam::Classique => {
            // Petit châssis technique + forme d'onde Binamp stylisée
            cadre(
                img,
                rep,
                Zone::new(cx - 5.2, cy - 4.0, 10.4, 8.0),
                Couleur::TRANSPARENT,
                encre,
                1.1,
            );
            ligne(img, rep, cx - 3.6, cy + 0.5, cx - 1.5, cy + 0.5, encre, 1.2);
            ligne(img, rep, cx - 1.5, cy + 0.5, cx, cy - 2.3, encre, 1.25);
            ligne(img, rep, cx, cy - 2.3, cx + 1.5, cy + 2.1, encre, 1.25);
            ligne(img, rep, cx + 1.5, cy + 2.1, cx + 3.6, cy + 0.5, encre, 1.2);
        }
        IconeParam::Papier => {
            // Feuille de papier au coin supérieur droit plié
            let x0 = cx - 4.0;
            let x1 = cx + 4.0;
            let y0 = cy - 4.8;
            let y1 = cy + 4.8;
            let pli = 2.8;
            ligne(img, rep, x0, y0, x1 - pli, y0, encre, 1.15);
            ligne(img, rep, x1 - pli, y0, x1, y0 + pli, encre, 1.15);
            ligne(img, rep, x1, y0 + pli, x1, y1, encre, 1.15);
            ligne(img, rep, x1, y1, x0, y1, encre, 1.15);
            ligne(img, rep, x0, y1, x0, y0, encre, 1.15);
            ligne(img, rep, x1 - pli, y0, x1 - pli, y0 + pli, encre, 1.0);
            ligne(img, rep, x1 - pli, y0 + pli, x1, y0 + pli, encre, 1.0);
            ligne(img, rep, x0 + 1.8, cy + 0.6, x1 - 1.8, cy + 0.6, encre, 0.95);
            ligne(img, rep, x0 + 1.8, cy + 2.6, x1 - 2.6, cy + 2.6, encre, 0.95);
        }
        IconeParam::Lune => {
            img.disque(Disque::plein([cx, cy], 4.6, encre, rep), Melange::Normal);
            img.disque(
                Disque::plein([cx + 2.4, cy - 1.4], 3.8, fond_bouton, rep),
                Melange::Normal,
            );
        }
        IconeParam::Soleil => {
            img.disque(Disque::plein([cx, cy], 2.7, encre, rep), Melange::Normal);
            for k in 0..8 {
                let a = (k as f32) * std::f32::consts::FRAC_PI_4;
                ligne(
                    img,
                    rep,
                    cx + 4.0 * a.cos(),
                    cy + 4.0 * a.sin(),
                    cx + 5.7 * a.cos(),
                    cy + 5.7 * a.sin(),
                    encre,
                    1.1,
                );
            }
        }
        IconeParam::Liste => {
            for dy in [-3.0_f32, 0.0, 3.0] {
                ligne(img, rep, cx - 4.5, cy + dy, cx + 4.5, cy + dy, encre, 1.2);
            }
        }
        IconeParam::Conserver => {
            // Petit dossier / signet de conservation
            cadre(
                img,
                rep,
                Zone::new(cx - 4.8, cy - 3.2, 9.6, 7.2),
                Couleur([0, 0, 0, 0]),
                encre,
                1.1,
            );
            ligne(img, rep, cx - 4.8, cy - 3.2, cx - 1.0, cy - 5.0, encre, 1.1);
            ligne(img, rep, cx - 1.0, cy - 5.0, cx + 1.5, cy - 3.2, encre, 1.1);
        }
        IconeParam::Reancrer => {
            // Grille 2×2 de panneaux rassemblés
            let d = 1.2;
            let c = 3.6;
            rect(img, rep, Zone::new(cx - c - d * 0.5, cy - c - d * 0.5, c, c), encre);
            rect(img, rep, Zone::new(cx + d * 0.5, cy - c - d * 0.5, c, c), encre);
            rect(img, rep, Zone::new(cx - c - d * 0.5, cy + d * 0.5, c, c), encre);
            rect(img, rep, Zone::new(cx + d * 0.5, cy + d * 0.5, c, c), encre);
        }
        IconeParam::HorsLigne => {
            // Cercle barré net
            peindre_cercle_contour(img, rep, cx, cy, 4.6, encre, 1.2);
            ligne(img, rep, cx - 3.6, cy + 3.6, cx + 3.6, cy - 3.6, encre, 1.4);
        }
        IconeParam::Reseau => {
            // Globe minimal : cercle + équateur + méridien
            peindre_cercle_contour(img, rep, cx, cy, 4.8, encre, 1.1);
            ligne(img, rep, cx - 4.6, cy, cx + 4.6, cy, encre, 1.0);
            ligne(img, rep, cx, cy - 4.6, cx, cy + 4.6, encre, 1.0);
        }
        IconeParam::AutoMaj => {
            // Cercle ouvert + flèche horaire
            peindre_arc(img, rep, cx, cy, 4.3, -2.3, 2.1, encre, 1.2);
            ligne(img, rep, cx + 1.6, cy - 4.2, cx + 4.4, cy - 2.6, encre, 1.2);
            ligne(img, rep, cx + 4.4, cy - 2.6, cx + 1.9, cy - 1.0, encre, 1.2);
        }
        IconeParam::Ignorer => {
            // Croix nette dans un petit carré
            ligne(img, rep, cx - 3.4, cy - 3.4, cx + 3.4, cy + 3.4, encre, 1.3);
            ligne(img, rep, cx + 3.4, cy - 3.4, cx - 3.4, cy + 3.4, encre, 1.3);
        }
        IconeParam::Verifier => {
            // Loupe / vérif rapide
            peindre_cercle_contour(img, rep, cx - 1.0, cy - 1.0, 3.3, encre, 1.2);
            ligne(img, rep, cx + 1.5, cy + 1.5, cx + 4.6, cy + 4.6, encre, 1.4);
        }
        IconeParam::Telecharger => {
            // Flèche vers le bas + plateau
            ligne(img, rep, cx, cy - 4.4, cx, cy + 1.8, encre, 1.4);
            ligne(img, rep, cx - 3.0, cy - 0.8, cx, cy + 2.2, encre, 1.3);
            ligne(img, rep, cx + 3.0, cy - 0.8, cx, cy + 2.2, encre, 1.3);
            ligne(img, rep, cx - 4.5, cy + 4.4, cx + 4.5, cy + 4.4, encre, 1.4);
        }
    }
}

fn peindre_cercle_contour(
    img: &mut Image,
    rep: u32,
    cx: f32,
    cy: f32,
    r: f32,
    c: Couleur,
    ep: f32,
) {
    peindre_arc(img, rep, cx, cy, r, 0.0, std::f32::consts::TAU, c, ep);
}

fn peindre_arc(
    img: &mut Image,
    rep: u32,
    cx: f32,
    cy: f32,
    r: f32,
    a0: f32,
    a1: f32,
    c: Couleur,
    ep: f32,
) {
    const N: usize = 16;
    for i in 0..N {
        let t0 = a0 + (a1 - a0) * (i as f32 / N as f32);
        let t1 = a0 + (a1 - a0) * ((i + 1) as f32 / N as f32);
        ligne(
            img,
            rep,
            cx + r * t0.cos(),
            cy + r * t0.sin(),
            cx + r * t1.cos(),
            cy + r * t1.sin(),
            c,
            ep,
        );
    }
}

/// Bouton sobre à icône vectorielle : fond discret, liseré accent quand actif (moins criard
/// qu'un empilement de gros pavés pleins, avec une lecture immédiate grâce à l'icône).
#[allow(clippy::too_many_arguments)]
fn bouton_icone_sobre(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    icone: IconeParam,
    libelle: &str,
    actif: bool,
    survol: bool,
    active_inter: bool,
    taille_txt: f32,
    densite: f32,
) {
    let fond = if !active_inter {
        theme.surface
    } else if actif {
        theme.accent_sombre_fond
    } else if survol {
        theme.bouton_survol
    } else {
        theme.surface_ecran
    };
    let bord = if !active_inter {
        theme.bord.alpha(0.5)
    } else if actif {
        theme.accent
    } else if survol {
        theme.bord_fort
    } else {
        theme.bord
    };
    let encre = if !active_inter {
        theme.texte_discret
    } else if actif {
        theme.texte
    } else if survol {
        theme.bouton_texte_survol
    } else {
        theme.texte_secondaire
    };
    let c_icone = if !active_inter {
        theme.texte_discret
    } else if actif {
        theme.accent
    } else {
        encre
    };

    cadre_theme(
        img,
        rep,
        theme,
        z,
        fond,
        bord,
        if actif { 1.4 } else { 1.05 },
        theme.rayon_bouton,
    );
    if actif && active_inter && theme.style != StyleTheme::Papier {
        rect(
            img,
            rep,
            Zone::new(z.x + 1.0, z.bas() - 2.0, (z.l - 2.0).max(0.0), 2.0),
            theme.accent,
        );
    }

    let icx = z.x + 13.0;
    let icy = z.y + z.h * 0.5;
    peindre_icone_param(img, rep, icone, icx, icy, c_icone, fond);

    let z_txt = Zone::new(z.x + 22.0, z.y, (z.l - 25.0).max(12.0), z.h);
    let fam = if theme.style == StyleTheme::Papier {
        &theme.police_sans
    } else {
        &theme.police_mono
    };
    texte_centre(
        toile,
        img,
        rep,
        libelle,
        fam,
        if theme.style == StyleTheme::Papier { taille_txt + 0.5 } else { taille_txt },
        if actif { 700.0 } else { 600.0 },
        z_txt,
        encre,
        densite,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn peindre_parametres(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    reglages: &ReglagesBinamp,
    etat_maj: &EtatMiseAJour,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieParametres {
    let mut geo = GeometrieParametres::default();
    let inner = z.retrait(14.0);
    if inner.l < 160.0 || inner.h < 140.0 {
        return geo;
    }

    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let mut cy = inner.y;

    /* ——— SECTION 1 : APPARENCE ——— */
    let gap = 8.0;
    let w_g = ((inner.l - gap) * 0.50).floor();
    let w_d = (inner.l - gap - w_g).max(80.0);
    let x_d = inner.x + w_g + gap;

    // Rangée 0 : Sélecteur de Thème (Binamp Classique / Papier)
    texte(
        toile,
        img,
        rep,
        "THÈME",
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 15.0;

    let styles = [
        (StyleTheme::Classique, IconeParam::Classique, "BINAMP CLASSIQUE"),
        (StyleTheme::Papier, IconeParam::Papier, "PAPIER"),
    ];
    for (i, (st, ic, lbl)) in styles.into_iter().enumerate() {
        let zb = Zone::new(
            inner.x + i as f32 * (w_g + gap),
            cy,
            if i == 0 { w_g } else { w_d },
            26.0,
        );
        bouton_icone_sobre(
            toile,
            img,
            rep,
            theme,
            zb,
            ic,
            lbl,
            reglages.style_theme == st,
            sur(zb),
            true,
            8.8,
            densite,
        );
        geo.boutons_style[i] = (zb, st);
    }
    cy += 34.0;

    // Rangée 1 : Climat (gauche) + Lueur d'accent (droite) côte à côte
    texte(
        toile,
        img,
        rep,
        "CLIMAT",
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    let pct_glow = (reglages.glow_accent.clamp(0.0, 1.0) * 100.0).round() as u32;
    let lbl_droite = if reglages.style_theme == StyleTheme::Papier {
        "FINITION".to_string()
    } else {
        format!("LUEUR · {pct_glow}%")
    };
    texte(
        toile,
        img,
        rep,
        &lbl_droite,
        &theme.police_mono,
        9.0,
        700.0,
        x_d,
        cy,
        theme.accent,
        densite,
    );
    cy += 15.0;

    let bw_m = ((w_g - 6.0) * 0.5).floor();
    let modes = [
        (ModeTheme::Sombre, IconeParam::Lune, "SOMBRE"),
        (ModeTheme::Clair, IconeParam::Soleil, "CLAIR"),
    ];
    for (i, (m, ic, lbl)) in modes.into_iter().enumerate() {
        let zb = Zone::new(inner.x + i as f32 * (bw_m + 6.0), cy, bw_m, 24.0);
        bouton_icone_sobre(
            toile,
            img,
            rep,
            theme,
            zb,
            ic,
            lbl,
            reglages.mode_theme == m,
            sur(zb),
            true,
            8.8,
            densite,
        );
        geo.boutons_mode[i] = (zb, m);
    }

    if reglages.style_theme == StyleTheme::Papier {
        let z_fin = Zone::new(x_d, cy, w_d, 24.0);
        cadre_theme(
            img,
            rep,
            theme,
            z_fin,
            theme.surface_ecran,
            theme.bord,
            1.0,
            theme.rayon_bouton,
        );
        texte_centre(
            toile,
            img,
            rep,
            "Encre mate · sans lueur",
            &theme.police_sans,
            9.2,
            500.0,
            z_fin,
            theme.texte_discret,
            densite,
        );
    } else {
        geo.bouton_glow_off = Zone::new(x_d, cy, 38.0, 24.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_glow_off,
            "OFF",
            reglages.glow_accent <= 0.01,
            sur(geo.bouton_glow_off),
            true,
            8.5,
            densite,
        );
        let x_bg = geo.bouton_glow_off.droite() + 6.0;
        geo.barre_glow = Zone::new(x_bg, cy, (inner.droite() - x_bg).max(50.0), 24.0);
        cadre(
            img,
            rep,
            geo.barre_glow,
            theme.surface_ecran,
            if sur(geo.barre_glow) { theme.accent } else { theme.bord },
            1.0,
        );
        let ig = geo.barre_glow.retrait(3.0);
        let norm_g = reglages.glow_accent.clamp(0.0, 1.0);
        if norm_g > 0.01 {
            rect(
                img,
                rep,
                Zone::new(ig.x, ig.y, ig.l * norm_g, ig.h),
                theme.accent.alpha(0.85),
            );
        }
    }
    cy += 34.0;

    // Couleur d'accent (pastilles propres au thème actif + spectre continu)
    texte(
        toile,
        img,
        rep,
        "COULEUR D'ACCENT",
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 15.0;
    let accents_theme = reglages.style_theme.accents();
    let nb_p = accents_theme.len();
    let pw = ((inner.l - (nb_p as f32 - 1.0) * 6.0) / nb_p as f32).clamp(26.0, 66.0);
    for (i, preset) in accents_theme.iter().enumerate() {
        let zp = Zone::new(inner.x + i as f32 * (pw + 6.0), cy, pw, 22.0);
        let [r, g, b] = match reglages.mode_theme {
            ModeTheme::Sombre => preset.sombre,
            ModeTheme::Clair => preset.clair,
        };
        let actif = reglages.teinte_libre.is_none() && reglages.accent_sombre == preset.sombre;
        let bord_actif = if theme.mode == ModeTheme::Clair {
            theme.texte
        } else {
            Couleur([255, 255, 255, 255])
        };
        let bord = if actif || sur(zp) { bord_actif } else { theme.bord };
        cadre_theme(
            img,
            rep,
            theme,
            zp,
            Couleur([r, g, b, 255]),
            bord,
            if actif { 2.0 } else { 1.0 },
            theme.rayon_bouton,
        );
        geo.pastilles_accent.push((zp, i));
    }
    cy += 27.0;

    geo.barre_teinte = Zone::new(inner.x, cy, inner.l, 14.0);
    cadre_theme(img, rep, theme, geo.barre_teinte, theme.surface_ecran, theme.bord, 1.0, 5.0);
    let inner_t = geo.barre_teinte.retrait(2.0);
    let segs = 72usize;
    let sw = inner_t.l / segs as f32;
    for s in 0..segs {
        let deg = s as f32 / segs as f32 * 360.0;
        let [r, g, b] = tsl_vers_rvb(deg, 0.92, 0.54);
        rect(
            img,
            rep,
            Zone::new(inner_t.x + s as f32 * sw, inner_t.y, sw + 0.6, inner_t.h),
            Couleur([r, g, b, 255]),
        );
    }
    if let Some(h) = reglages.teinte_libre {
        let cx = inner_t.x + (h.rem_euclid(360.0) / 360.0) * inner_t.l;
        let c_cur = if theme.mode == ModeTheme::Clair {
            theme.texte
        } else {
            Couleur([255, 255, 255, 255])
        };
        rect(
            img,
            rep,
            Zone::new(cx - 2.0, geo.barre_teinte.y, 4.0, geo.barre_teinte.h),
            c_cur,
        );
    }
    cy += 23.0;

    // Budget graphique — curseur à 3 crans
    let bud_ips = reglages.budget.ips_cible() as u32;
    texte(
        toile,
        img,
        rep,
        &format!("BUDGET GRAPHIQUE · {} ({bud_ips} IPS)", reglages.budget.etiquette()),
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 15.0;
    geo.barre_budget = Zone::new(inner.x, cy, inner.l, 18.0);
    cadre_theme(
        img,
        rep,
        theme,
        geo.barre_budget,
        theme.surface_ecran,
        if sur(geo.barre_budget) { theme.accent } else { theme.bord },
        1.0,
        6.0,
    );
    let ib = geo.barre_budget.retrait(6.0);
    let norm_b = match reglages.budget {
        BudgetGraphique::Sobre => 0.0_f32,
        BudgetGraphique::Equilibre => 0.5_f32,
        BudgetGraphique::Riche => 1.0_f32,
    };
    let y_rail = ib.y + ib.h * 0.5;
    ligne(img, rep, ib.x, y_rail, ib.droite(), y_rail, theme.bord_fort, 2.0);
    if norm_b > 0.01 {
        ligne(img, rep, ib.x, y_rail, ib.x + ib.l * norm_b, y_rail, theme.accent, 2.5);
    }
    for &f in &[0.0_f32, 0.5, 1.0] {
        let tx = ib.x + ib.l * f;
        ligne(img, rep, tx, ib.y, tx, ib.bas(), theme.bord_fort, 1.5);
    }
    let hx = ib.x + ib.l * norm_b;
    let poignee = Zone::new(
        (hx - 5.0).clamp(geo.barre_budget.x + 2.0, geo.barre_budget.droite() - 12.0),
        geo.barre_budget.y + 3.0,
        10.0,
        geo.barre_budget.h - 6.0,
    );
    rect_theme(img, rep, theme, poignee, theme.accent, 4.0);
    cy += 20.0;
    let lbls_b = ["SOBRE (30)", "ÉQUILIBRÉ (60)", "RICHE (120)"];
    for (i, lbl) in lbls_b.into_iter().enumerate() {
        let w_seg = inner.l / 3.0;
        let zs = Zone::new(inner.x + i as f32 * w_seg, cy, w_seg, 11.0);
        let actif_b = (i == 0 && reglages.budget == BudgetGraphique::Sobre)
            || (i == 1 && reglages.budget == BudgetGraphique::Equilibre)
            || (i == 2 && reglages.budget == BudgetGraphique::Riche);
        texte_centre(
            toile,
            img,
            rep,
            lbl,
            &theme.police_mono,
            7.6,
            if actif_b { 700.0 } else { 500.0 },
            zs,
            if actif_b { theme.texte } else { theme.texte_discret },
            densite,
        );
    }
    cy += 18.0;

    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 10.0;

    /* ——— SECTION 2 : LECTEUR & FENÊTRES ——— */
    texte(
        toile,
        img,
        rep,
        "LECTEUR & FENÊTRES",
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 16.0;

    // 3 boutons alignés : Playlist vide · Conserver playlist · Réancrer panneaux
    let gap3 = 6.0;
    let w3 = ((inner.l - 2.0 * gap3) / 3.0).floor();
    let w3_der = (inner.l - 2.0 * gap3 - 2.0 * w3).max(80.0);
    let zb_vide = Zone::new(inner.x, cy, w3, 24.0);
    let zb_cons = Zone::new(inner.x + w3 + gap3, cy, w3, 24.0);
    let zb_raz = Zone::new(inner.x + 2.0 * (w3 + gap3), cy, w3_der, 24.0);

    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        zb_vide,
        IconeParam::Liste,
        "PLAYLIST VIDE",
        !reglages.conserver_playlist,
        sur(zb_vide),
        true,
        8.2,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        zb_cons,
        IconeParam::Conserver,
        "CONSERVER",
        reglages.conserver_playlist,
        sur(zb_cons),
        true,
        8.2,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        zb_raz,
        IconeParam::Reancrer,
        "RÉANCRER",
        false,
        sur(zb_raz),
        true,
        8.2,
        densite,
    );
    geo.boutons_playlist_demarrage = [(zb_vide, false), (zb_cons, true)];
    geo.bouton_raz_panneaux = zb_raz;
    cy += 34.0;

    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 10.0;

    /* ——— SECTION 3 : RÉSEAU & MISES À JOUR ——— */
    texte(
        toile,
        img,
        rep,
        &format!("RÉSEAU & MISES À JOUR · v{VERSION_COURANTE}"),
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 16.0;

    let choix_res = [
        (false, IconeParam::HorsLigne, "HORS-LIGNE (0 RÉSEAU)"),
        (true, IconeParam::Reseau, "RÉSEAU AUTORISÉ"),
    ];
    for (i, (val, ic, lbl)) in choix_res.into_iter().enumerate() {
        let zb = Zone::new(inner.x + i as f32 * (w_g + gap), cy, if i == 0 { w_g } else { w_d }, 24.0);
        bouton_icone_sobre(
            toile,
            img,
            rep,
            theme,
            zb,
            ic,
            lbl,
            reglages.reseau_autorise == val,
            sur(zb),
            !etat_maj.est_occupe(),
            8.4,
            densite,
        );
        geo.boutons_reseau[i] = (zb, val);
    }
    cy += 30.0;

    if !reglages.reseau_autorise {
        texte(
            toile,
            img,
            rep,
            "Mode hors-ligne actif : aucune connexion réseau.",
            &theme.police_sans,
            9.0,
            500.0,
            inner.x,
            cy + 2.0,
            theme.texte_discret,
            densite,
        );
    } else {
        let w_verif = 98.0;
        let w_tog = ((inner.l - w_verif - 2.0 * gap3) * 0.5).max(88.0);
        geo.bouton_maj_auto = Zone::new(inner.x, cy, w_tog, 23.0);
        geo.bouton_ignorer_maj = Zone::new(geo.bouton_maj_auto.droite() + gap3, cy, w_tog, 23.0);
        geo.bouton_verifier_maj =
            Zone::new(geo.bouton_ignorer_maj.droite() + gap3, cy, w_verif, 23.0);

        bouton_icone_sobre(
            toile,
            img,
            rep,
            theme,
            geo.bouton_maj_auto,
            IconeParam::AutoMaj,
            if reglages.maj_auto { "MAJ AUTO" } else { "MANUEL" },
            reglages.maj_auto && !reglages.ignorer_toutes_maj,
            sur(geo.bouton_maj_auto),
            !reglages.ignorer_toutes_maj && !etat_maj.est_occupe(),
            8.4,
            densite,
        );
        bouton_icone_sobre(
            toile,
            img,
            rep,
            theme,
            geo.bouton_ignorer_maj,
            IconeParam::Ignorer,
            if reglages.ignorer_toutes_maj {
                "MAJ IGNORÉES"
            } else {
                "IGNORER MAJ"
            },
            reglages.ignorer_toutes_maj,
            sur(geo.bouton_ignorer_maj),
            !etat_maj.est_occupe(),
            8.4,
            densite,
        );
        let lbl_verif = if matches!(etat_maj, EtatMiseAJour::Telechargement { .. }) {
            "ANNULER"
        } else if matches!(etat_maj, EtatMiseAJour::VerificationEnCours) {
            "…"
        } else {
            "VÉRIFIER"
        };
        bouton_icone_sobre(
            toile,
            img,
            rep,
            theme,
            geo.bouton_verifier_maj,
            IconeParam::Verifier,
            lbl_verif,
            false,
            sur(geo.bouton_verifier_maj),
            !matches!(
                etat_maj,
                EtatMiseAJour::VerificationEnCours | EtatMiseAJour::RelanceEnCours(_)
            ),
            8.4,
            densite,
        );
        cy += 29.0;

        // Ligne d'état / action MAJ
        match etat_maj {
            EtatMiseAJour::Telechargement { version, progression } => {
                let z_bar = Zone::new(inner.x, cy + 2.0, inner.l, 18.0);
                cadre(img, rep, z_bar, theme.surface_ecran, theme.bord, 1.0);
                let ip = z_bar.retrait(2.0);
                rect(
                    img,
                    rep,
                    Zone::new(ip.x, ip.y, ip.l * progression.clamp(0.0, 1.0), ip.h),
                    theme.accent,
                );
                texte_centre(
                    toile,
                    img,
                    rep,
                    &format!("TÉLÉCHARGEMENT v{version} · {:.0}%", progression * 100.0),
                    &theme.police_mono,
                    8.0,
                    700.0,
                    z_bar,
                    theme.texte,
                    densite,
                );
            }
            EtatMiseAJour::Disponible(info) if !reglages.ignorer_toutes_maj => {
                let c_led = if theme.mode == ModeTheme::Clair {
                    Couleur([20, 146, 94, 255])
                } else {
                    Couleur([52, 224, 148, 255])
                };
                let z_led = Zone::new(inner.x, cy + 8.0, 6.0, 6.0);
                lueur_rect(img, rep, theme, z_led, c_led, 0.8);
                rect(img, rep, z_led, c_led);

                let w_inst = 144.0;
                geo.bouton_installer_maj = Zone::new(inner.droite() - w_inst, cy, w_inst, 24.0);
                let lbl_inst = if cfg!(windows) && info.url_installeur_win.is_some() {
                    format!("INSTALLER v{}", info.version)
                } else {
                    format!("RELEASE v{}", info.version)
                };
                texte(
                    toile,
                    img,
                    rep,
                    &format!("Mise à jour v{} disponible", info.version),
                    &theme.police_sans,
                    9.5,
                    600.0,
                    inner.x + 13.0,
                    cy + 5.0,
                    theme.texte,
                    densite,
                );
                // Seul bouton plein accent de la section : l'action de mise à jour !
                let surv_i = sur(geo.bouton_installer_maj);
                let fond_i = if surv_i { theme.accent_vif } else { theme.accent };
                let encre_i = theme.bouton_texte_survol;
                if surv_i {
                    lueur_rect(img, rep, theme, geo.bouton_installer_maj, theme.accent, 0.8);
                }
                rect_theme(img, rep, theme, geo.bouton_installer_maj, fond_i, theme.rayon_bouton);
                peindre_icone_param(
                    img,
                    rep,
                    IconeParam::Telecharger,
                    geo.bouton_installer_maj.x + 13.0,
                    geo.bouton_installer_maj.y + geo.bouton_installer_maj.h * 0.5,
                    encre_i,
                    fond_i,
                );
                texte_centre(
                    toile,
                    img,
                    rep,
                    &lbl_inst,
                    &theme.police_mono,
                    8.5,
                    700.0,
                    Zone::new(
                        geo.bouton_installer_maj.x + 22.0,
                        geo.bouton_installer_maj.y,
                        geo.bouton_installer_maj.l - 26.0,
                        geo.bouton_installer_maj.h,
                    ),
                    encre_i,
                    densite,
                );
            }
            EtatMiseAJour::VerificationEnCours => {
                texte(
                    toile,
                    img,
                    rep,
                    "Vérification sur GitHub…",
                    &theme.police_sans,
                    9.0,
                    500.0,
                    inner.x,
                    cy + 3.0,
                    theme.texte_secondaire,
                    densite,
                );
            }
            EtatMiseAJour::AJour => {
                texte(
                    toile,
                    img,
                    rep,
                    &format!("À jour (v{VERSION_COURANTE})"),
                    &theme.police_sans,
                    9.0,
                    500.0,
                    inner.x,
                    cy + 3.0,
                    theme.texte_discret,
                    densite,
                );
            }
            EtatMiseAJour::RelanceEnCours(v) => {
                texte(
                    toile,
                    img,
                    rep,
                    &format!("Installation de v{v} en cours…"),
                    &theme.police_sans,
                    9.0,
                    600.0,
                    inner.x,
                    cy + 3.0,
                    theme.accent,
                    densite,
                );
            }
            EtatMiseAJour::Erreur(err) => {
                texte(
                    toile,
                    img,
                    rep,
                    err,
                    &theme.police_sans,
                    9.0,
                    500.0,
                    inner.x,
                    cy + 3.0,
                    Couleur([232, 92, 92, 255]),
                    densite,
                );
            }
            _ => {
                let txt = if reglages.ignorer_toutes_maj {
                    "Mises à jour ignorées."
                } else {
                    "Vérification différée en arrière-plan (jamais au démarrage)."
                };
                texte(
                    toile,
                    img,
                    rep,
                    txt,
                    &theme.police_sans,
                    9.0,
                    500.0,
                    inner.x,
                    cy + 3.0,
                    theme.texte_discret,
                    densite,
                );
            }
        }
    }

    geo
}
