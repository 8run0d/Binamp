//! Panneau Paramètres : thème (sombre/clair), budget graphique, couleur d'accent en pastilles
//! visibles (jamais en hexadécimal) + spectre continu de teinte, et réancrage des panneaux.

use crate::maj::{EtatMiseAJour, VERSION_COURANTE};
use crate::reglages::{tsl_vers_rvb, ReglagesBinamp};
use binamp_visuel::{
    bouton_texte, cadre, ligne, rect, texte, texte_centre, BudgetGraphique, ModeTheme, ThemeBinamp,
    Zone, ACCENTS_PROPOSES,
};
use toile::{Couleur, Image, Toile};

#[derive(Clone, Debug, Default)]
pub struct GeometrieParametres {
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
    let inner = z.retrait(12.0);
    if inner.l < 160.0 || inner.h < 140.0 {
        return geo;
    }

    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let mut cy = inner.y;

    // 1. Climat (Sombre / Clair)
    texte(
        toile,
        img,
        rep,
        "[ CLIMAT ]",
        &theme.police_mono,
        10.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 18.0;
    let modes = [ModeTheme::Sombre, ModeTheme::Clair];
    let bw_mode = ((inner.l - 8.0) * 0.5).min(120.0);
    for (i, &m) in modes.iter().enumerate() {
        let zb = Zone::new(inner.x + i as f32 * (bw_mode + 8.0), cy, bw_mode, 24.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zb,
            m.etiquette(),
            reglages.mode_theme == m,
            sur(zb),
            true,
            10.0,
            densite,
        );
        geo.boutons_mode[i] = (zb, m);
    }
    cy += 36.0;

    // 2. Budget graphique — curseur à 3 crans (Sobre 30 ips · Équilibré 60 ips · Riche 120 ips)
    let bud_ips = reglages.budget.ips_cible() as u32;
    texte(
        toile,
        img,
        rep,
        &format!(
            "[ BUDGET GRAPHIQUE · {} · {} IPS ]",
            reglages.budget.etiquette(),
            bud_ips
        ),
        &theme.police_mono,
        10.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 17.0;
    geo.barre_budget = Zone::new(inner.x, cy, inner.l, 20.0);
    cadre(
        img,
        rep,
        geo.barre_budget,
        theme.surface_ecran,
        if sur(geo.barre_budget) {
            theme.accent
        } else {
            theme.bord
        },
        1.0,
    );
    let ib = geo.barre_budget.retrait(6.0);
    let norm_b = match reglages.budget {
        BudgetGraphique::Sobre => 0.0_f32,
        BudgetGraphique::Equilibre => 0.5_f32,
        BudgetGraphique::Riche => 1.0_f32,
    };
    let y_rail = ib.y + ib.h * 0.5;
    // Rail horizontal + segment actif + 3 crans verticaux + poignée coulissante
    ligne(img, rep, ib.x, y_rail, ib.droite(), y_rail, theme.bord_fort, 2.0);
    if norm_b > 0.01 {
        ligne(
            img,
            rep,
            ib.x,
            y_rail,
            ib.x + ib.l * norm_b,
            y_rail,
            theme.accent,
            2.5,
        );
    }
    for &f in &[0.0_f32, 0.5, 1.0] {
        let tx = ib.x + ib.l * f;
        ligne(img, rep, tx, ib.y, tx, ib.bas(), theme.bord_fort, 1.5);
    }
    let hx = ib.x + ib.l * norm_b;
    let poignée = Zone::new((hx - 5.0).clamp(geo.barre_budget.x + 2.0, geo.barre_budget.droite() - 12.0), geo.barre_budget.y + 3.0, 10.0, geo.barre_budget.h - 6.0);
    rect(img, rep, poignée, theme.accent);
    cy += 22.0;
    // Légendes sous les 3 crans
    let lbls_b = [("SOBRE (30)", 0.0_f32), ("ÉQUILIBRÉ (60)", 0.5), ("RICHE (120)", 1.0)];
    for (i, (lbl, _)) in lbls_b.into_iter().enumerate() {
        let w_seg = inner.l / 3.0;
        let zs = Zone::new(inner.x + i as f32 * w_seg, cy, w_seg, 12.0);
        let actif_b = (i == 0 && reglages.budget == BudgetGraphique::Sobre)
            || (i == 1 && reglages.budget == BudgetGraphique::Equilibre)
            || (i == 2 && reglages.budget == BudgetGraphique::Riche);
        texte_centre(
            toile,
            img,
            rep,
            lbl,
            &theme.police_mono,
            7.8,
            if actif_b { 700.0 } else { 500.0 },
            zs,
            if actif_b { theme.texte } else { theme.texte_discret },
            densite,
        );
    }
    cy += 20.0;

    // 3. Couleur d'accent (pastilles visuelles directes sur le fond réel)
    texte(
        toile,
        img,
        rep,
        "[ COULEUR D'ACCENT ]",
        &theme.police_mono,
        10.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 18.0;

    let nb_p = ACCENTS_PROPOSES.len();
    let pw = ((inner.l - (nb_p as f32 - 1.0) * 6.0) / nb_p as f32).clamp(26.0, 56.0);
    for (i, preset) in ACCENTS_PROPOSES.iter().enumerate() {
        let zp = Zone::new(inner.x + i as f32 * (pw + 6.0), cy, pw, 26.0);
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
        let bord = if actif || sur(zp) {
            bord_actif
        } else {
            theme.bord
        };
        cadre(img, rep, zp, Couleur([r, g, b, 255]), bord, if actif { 2.0 } else { 1.0 });
        geo.pastilles_accent.push((zp, i));
    }
    cy += 34.0;

    // Bande de teinte libre continue (cliquer/glisser pour choisir visuellement)
    geo.barre_teinte = Zone::new(inner.x, cy, inner.l, 18.0);
    cadre(img, rep, geo.barre_teinte, theme.surface_ecran, theme.bord, 1.0);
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
    cy += 28.0;

    // 4. Effet lueur (glow) global sur les accents (boutons, graphes, indicateurs)
    let pct_glow = (reglages.glow_accent.clamp(0.0, 1.0) * 100.0).round() as u32;
    texte(
        toile,
        img,
        rep,
        &format!("[ LUEUR D'ACCENT · {}% ]", pct_glow),
        &theme.police_mono,
        10.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 18.0;
    geo.bouton_glow_off = Zone::new(inner.x, cy, 46.0, 22.0);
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
        9.0,
        densite,
    );
    let x_bg = geo.bouton_glow_off.droite() + 8.0;
    geo.barre_glow = Zone::new(x_bg, cy, (inner.droite() - x_bg).max(60.0), 22.0);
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
    cy += 32.0;

    // 5. Playlist au démarrage (vide par défaut ou conservée entre les sessions)
    texte(
        toile,
        img,
        rep,
        "[ PLAYLIST AU DÉMARRAGE ]",
        &theme.police_mono,
        10.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 18.0;
    let choix_pl = [(false, "VIDE PAR DÉFAUT"), (true, "CONSERVER LA PLAYLIST")];
    let bw_pl = ((inner.l - 8.0) * 0.5).min(196.0);
    for (i, (val, lbl)) in choix_pl.into_iter().enumerate() {
        let zb = Zone::new(inner.x + i as f32 * (bw_pl + 8.0), cy, bw_pl, 24.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zb,
            lbl,
            reglages.conserver_playlist == val,
            sur(zb),
            true,
            9.0,
            densite,
        );
        geo.boutons_playlist_demarrage[i] = (zb, val);
    }
    cy += 36.0;

    // 6. Réseau & mises à jour (GitHub 8run0d/Binamp — 100 % optionnel)
    let titre_res = format!("[ RÉSEAU & MISES À JOUR · v{VERSION_COURANTE} ]");
    texte(
        toile,
        img,
        rep,
        &titre_res,
        &theme.police_mono,
        10.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 18.0;
    let choix_res = [(false, "HORS-LIGNE (0 RÉSEAU)"), (true, "RÉSEAU AUTORISÉ")];
    let bw_res = ((inner.l - 8.0) * 0.5).min(196.0);
    for (i, (val, lbl)) in choix_res.into_iter().enumerate() {
        let zb = Zone::new(inner.x + i as f32 * (bw_res + 8.0), cy, bw_res, 23.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zb,
            lbl,
            reglages.reseau_autorise == val,
            sur(zb),
            !etat_maj.est_occupe(),
            8.8,
            densite,
        );
        geo.boutons_reseau[i] = (zb, val);
    }
    cy += 29.0;

    if !reglages.reseau_autorise {
        texte(
            toile,
            img,
            rep,
            "Aucun contact réseau : Binamp reste 100 % hors-ligne.",
            &theme.police_sans,
            9.0,
            500.0,
            inner.x,
            cy + 2.0,
            theme.texte_discret,
            densite,
        );
        cy += 22.0;
    } else {
        // Ligne des options MAJ : [x] MAJ auto · [x] Ignorer les MAJ · [VÉRIFIER / ANNULER]
        let gap_m = 6.0;
        let w_verif = 82.0;
        let w_tog = ((inner.l - w_verif - 2.0 * gap_m) * 0.5).max(88.0);
        geo.bouton_maj_auto = Zone::new(inner.x, cy, w_tog, 22.0);
        geo.bouton_ignorer_maj = Zone::new(geo.bouton_maj_auto.droite() + gap_m, cy, w_tog, 22.0);
        geo.bouton_verifier_maj =
            Zone::new(geo.bouton_ignorer_maj.droite() + gap_m, cy, w_verif, 22.0);

        let lbl_auto = if reglages.maj_auto {
            "MAJ AUTO : ON"
        } else {
            "MAJ AUTO : OFF"
        };
        let lbl_ign = if reglages.ignorer_toutes_maj {
            "MAJ IGNORÉES"
        } else {
            "IGNORER MAJ"
        };
        let lbl_verif = if matches!(etat_maj, EtatMiseAJour::Telechargement { .. }) {
            "ANNULER"
        } else if matches!(etat_maj, EtatMiseAJour::VerificationEnCours) {
            "…"
        } else {
            "VÉRIFIER"
        };

        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_maj_auto,
            lbl_auto,
            reglages.maj_auto && !reglages.ignorer_toutes_maj,
            sur(geo.bouton_maj_auto),
            !reglages.ignorer_toutes_maj && !etat_maj.est_occupe(),
            8.5,
            densite,
        );
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_ignorer_maj,
            lbl_ign,
            reglages.ignorer_toutes_maj,
            sur(geo.bouton_ignorer_maj),
            !etat_maj.est_occupe(),
            8.5,
            densite,
        );
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_verifier_maj,
            lbl_verif,
            false,
            sur(geo.bouton_verifier_maj),
            !matches!(
                etat_maj,
                EtatMiseAJour::VerificationEnCours | EtatMiseAJour::RelanceEnCours(_)
            ),
            8.5,
            densite,
        );
        cy += 27.0;

        // Ligne d'état + bouton d'installation éventuel
        match etat_maj {
            EtatMiseAJour::Telechargement { version, progression } => {
                let z_bar = Zone::new(inner.x, cy + 2.0, inner.l, 16.0);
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
                cy += 24.0;
            }
            EtatMiseAJour::Disponible(info) if !reglages.ignorer_toutes_maj => {
                let c_led = if theme.mode == ModeTheme::Clair {
                    Couleur([20, 146, 94, 255])
                } else {
                    Couleur([52, 224, 148, 255])
                };
                rect(img, rep, Zone::new(inner.x, cy + 6.0, 6.0, 6.0), c_led);
                let w_inst = 132.0;
                geo.bouton_installer_maj = Zone::new(inner.droite() - w_inst, cy, w_inst, 21.0);
                let lbl_inst = if cfg!(windows) && info.url_installeur_win.is_some() {
                    format!("INSTALLER v{}", info.version)
                } else {
                    format!("RELEASE v{}", info.version)
                };
                texte(
                    toile,
                    img,
                    rep,
                    &format!("Mise à jour v{} disponible sur GitHub", info.version),
                    &theme.police_sans,
                    9.0,
                    600.0,
                    inner.x + 12.0,
                    cy + 3.0,
                    theme.texte,
                    densite,
                );
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    geo.bouton_installer_maj,
                    &lbl_inst,
                    true,
                    sur(geo.bouton_installer_maj),
                    true,
                    8.5,
                    densite,
                );
                cy += 26.0;
            }
            EtatMiseAJour::VerificationEnCours => {
                texte(
                    toile,
                    img,
                    rep,
                    "Vérification sur GitHub (8run0d/Binamp)…",
                    &theme.police_sans,
                    9.0,
                    500.0,
                    inner.x,
                    cy + 2.0,
                    theme.texte_secondaire,
                    densite,
                );
                cy += 22.0;
            }
            EtatMiseAJour::AJour => {
                texte(
                    toile,
                    img,
                    rep,
                    &format!("À jour (v{VERSION_COURANTE}) · source : github.com/8run0d/Binamp"),
                    &theme.police_sans,
                    9.0,
                    500.0,
                    inner.x,
                    cy + 2.0,
                    theme.texte_discret,
                    densite,
                );
                cy += 22.0;
            }
            EtatMiseAJour::RelanceEnCours(v) => {
                texte(
                    toile,
                    img,
                    rep,
                    &format!("Installation de v{v} en cours, fermeture…"),
                    &theme.police_sans,
                    9.0,
                    600.0,
                    inner.x,
                    cy + 2.0,
                    theme.accent,
                    densite,
                );
                cy += 22.0;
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
                    cy + 2.0,
                    Couleur([232, 92, 92, 255]),
                    densite,
                );
                cy += 22.0;
            }
            _ => {
                let txt = if reglages.ignorer_toutes_maj {
                    "Mises à jour ignorées (aucune alerte affichée)."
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
                    cy + 2.0,
                    theme.texte_discret,
                    densite,
                );
                cy += 22.0;
            }
        }
    }

    // 7. Disposition : réancrer tous les panneaux
    cy += 4.0;
    geo.bouton_raz_panneaux = Zone::new(inner.x, cy, 198.0_f32.min(inner.l), 25.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_raz_panneaux,
        "RÉANCRER TOUS LES PANNEAUX",
        false,
        sur(geo.bouton_raz_panneaux),
        true,
        9.5,
        densite,
    );

    geo
}
