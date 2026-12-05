//! Menu contextuel clic droit de la visualisation (modèle ESV) :
//! modes Lecture (Showcase / Aléatoire / Fixe), durée, shuffle, liste scrollable catégorisée
//! avec étoiles favoris `★` pour le Showcase, palettes, HUD et plein écran.

use binamp_visuel::{
    bouton_texte, cadre, cadre_theme, ligne, ombre_portee_theme, onglet_minimal, rect, texte,
    texte_centre, tronquer, CategorieVisu, ConfigShowcase, FichierVisu, ModeRotationVisu,
    ModeTheme, ModeVisualiseur, PaletteVisu, StyleTheme, ThemeBinamp, Zone,
};
use std::path::PathBuf;
use toile::{Image, Toile};

/// État d'ouverture et de défilement du menu contextuel Visualisation.
#[derive(Clone, Debug, Default)]
pub struct EtatMenuVisu {
    pub ouvert: bool,
    pub ancre: [f32; 2],
    pub defilement: f32,
}

impl EtatMenuVisu {
    pub fn ouvrir(&mut self, x: f32, y: f32) {
        self.ouvert = true;
        self.ancre = [x, y];
    }

    pub fn fermer(&mut self) {
        self.ouvert = false;
    }
}

/// Ligne interactive dans la liste scrollable des visualisations.
#[derive(Clone, Copy, Debug)]
pub struct LigneMenuVisu {
    pub mode: ModeVisualiseur,
    pub zone_ligne: Zone,
    pub zone_favori: Zone,
}

/// Géométrie complète du menu contextuel Visualisation.
#[derive(Clone, Debug, Default)]
pub struct GeometrieMenuVisu {
    pub boite: Zone,
    pub fermer: Zone,
    pub modes_rotation: Vec<(Zone, ModeRotationVisu)>,
    pub durees: Vec<(Zone, f32)>,
    pub bouton_shuffle: Zone,
    pub zone_liste: Zone,
    pub lignes: Vec<LigneMenuVisu>,
    pub palettes: Vec<(Zone, PaletteVisu)>,
    pub bouton_hud: Zone,
    pub bouton_plein_ecran: Zone,
    pub visus_perso: Vec<(Zone, usize)>,
    pub bouton_importer_visu: Zone,
    pub bouton_exporter_visu: Zone,
}

/// Action produite par un clic gauche dans le menu contextuel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActionMenuVisu {
    Aucune,
    Fermer,
    ChangerRotation(ModeRotationVisu),
    ChangerDuree(f32),
    BasculerShuffle,
    ChoisirVisu(ModeVisualiseur),
    BasculerFavori(ModeVisualiseur),
    ChangerPalette(PaletteVisu),
    BasculerHud,
    BasculerPleinEcran,
    AppliquerVisuPerso(usize),
    ImporterVisu,
    ExporterVisu,
}

/// Peint le menu contextuel clic droit (avec légère ombre portée et liste scrollable catégorisée).
#[allow(clippy::too_many_arguments)]
pub fn peindre_menu_visu(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    etat: &mut EtatMenuVisu,
    mode_courant: ModeVisualiseur,
    palette_courante: PaletteVisu,
    cfg: &ConfigShowcase,
    visus_utilisateur: &[(PathBuf, FichierVisu)],
    nom_visu_perso_actif: Option<&str>,
    plein_ecran: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuVisu {
    let mut geo = GeometrieMenuVisu::default();
    let clair = theme.mode == ModeTheme::Clair;
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));

    let nb_persos = visus_utilisateur.len().min(3);
    let h_extra_perso = if nb_persos > 0 { 28.0 } else { 0.0 };
    let mw = 316.0_f32.min((ecran.l - 24.0).max(220.0));
    let mh = (468.0_f32 + h_extra_perso).min((ecran.h - 24.0).max(280.0));

    // Positionner près du clic droit sans jamais sortir de la fenêtre
    let bx = etat.ancre[0].clamp(ecran.x + 12.0, (ecran.droite() - mw - 12.0).max(ecran.x + 12.0));
    let by = etat.ancre[1].clamp(ecran.y + 12.0, (ecran.bas() - mh - 12.0).max(ecran.y + 12.0));
    let boite = Zone::new(bx, by, mw, mh);
    geo.boite = boite;

    let _ = clair;
    ombre_portee_theme(img, rep, theme, boite);
    cadre_theme(img, rep, theme, boite, theme.surface, theme.bord_fort, 1.2, theme.rayon_panneau);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, Zone::new(boite.x, boite.y, boite.l, 2.0), theme.accent);
    }

    // En-tête
    let ent = Zone::new(boite.x, boite.y + 2.0, boite.l, 28.0);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, ent, theme.surface_haute);
    }
    ligne(
        img,
        rep,
        ent.x + if theme.style == StyleTheme::Papier { 10.0 } else { 0.0 },
        ent.bas(),
        ent.droite() - if theme.style == StyleTheme::Papier { 10.0 } else { 0.0 },
        ent.bas(),
        theme.bord,
        1.0,
    );
    texte(
        toile,
        img,
        rep,
        "[ VISUALISATION · OPTIONS ]",
        &theme.police_mono,
        9.5,
        700.0,
        ent.x + 10.0,
        ent.y + 8.0,
        theme.texte,
        densite,
    );
    geo.fermer = Zone::new(ent.droite() - 26.0, ent.y + 4.0, 20.0, 20.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.fermer,
        "×",
        false,
        sur(geo.fermer),
        true,
        11.0,
        densite,
    );

    let pad = 10.0;
    let inner_x = boite.x + pad;
    let inner_l = boite.l - 2.0 * pad;
    let mut cy = ent.bas() + 8.0;

    // 1. Section LECTURE (Showcase / Aléatoire / Fixe + Durée + Shuffle)
    texte(
        toile,
        img,
        rep,
        "[ LECTURE ]",
        &theme.police_mono,
        8.5,
        700.0,
        inner_x,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;

    let bw_rot = (inner_l - 8.0) / 3.0;
    for (i, &mr) in ModeRotationVisu::TOUS.iter().enumerate() {
        let zb = Zone::new(inner_x + i as f32 * (bw_rot + 4.0), cy, bw_rot, 22.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zb,
            mr.etiquette(),
            cfg.mode_rotation == mr,
            sur(zb),
            true,
            8.5,
            densite,
        );
        geo.modes_rotation.push((zb, mr));
    }
    cy += 27.0;

    // Durées + bascule Shuffle/Ordre
    let durees = [8.0_f32, 15.0, 30.0, 60.0];
    let bw_d = 38.0;
    for (i, &dur) in durees.iter().enumerate() {
        let zb = Zone::new(inner_x + i as f32 * (bw_d + 4.0), cy, bw_d, 20.0);
        let actif = (cfg.duree_sec - dur).abs() < 1.0;
        let lbl = format!("{}s", dur as u32);
        onglet_minimal(toile, img, rep, theme, zb, &lbl, actif, sur(zb), densite);
        geo.durees.push((zb, dur));
    }
    let x_shuf = inner_x + 4.0 * (bw_d + 4.0) + 4.0;
    let w_shuf = (inner_x + inner_l - x_shuf).max(56.0);
    geo.bouton_shuffle = Zone::new(x_shuf, cy, w_shuf, 20.0);
    onglet_minimal(
        toile,
        img,
        rep,
        theme,
        geo.bouton_shuffle,
        if cfg.shuffle { "SHUFFLE" } else { "ORDRE" },
        cfg.shuffle && cfg.mode_rotation == ModeRotationVisu::Showcase,
        sur(geo.bouton_shuffle),
        densite,
    );
    cy += 28.0;

    // 2. Section BIBLIOTHÈQUE scrollable catégorisée + favoris ★ pour le Showcase
    texte(
        toile,
        img,
        rep,
        &format!("[ BIBLIOTHÈQUE · {} FAVORIS ★ ]", cfg.favoris.len()),
        &theme.police_mono,
        8.5,
        700.0,
        inner_x,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;

    // Réserver la hauteur nécessaire en bas pour [ AFFICHAGE ] (palettes + HUD/Plein écran)
    let h_bas = 92.0;
    let h_liste = (boite.bas() - h_bas - cy - 8.0).max(96.0);
    let z_liste = Zone::new(inner_x, cy, inner_l, h_liste);
    geo.zone_liste = z_liste;
    let fond_liste = theme.surface_ecran;
    cadre(img, rep, z_liste, fond_liste, theme.bord, 1.0);

    // Construire la liste plate (entêtes de catégorie + entrées)
    enum ItemListe {
        Cat(CategorieVisu),
        Visu(ModeVisualiseur),
    }
    let mut items = Vec::with_capacity(13);
    for &cat in &CategorieVisu::TOUTES {
        items.push(ItemListe::Cat(cat));
        for &m in &ModeVisualiseur::TOUS {
            if m.categorie() == cat {
                items.push(ItemListe::Visu(m));
            }
        }
    }

    let h_cat = 19.0_f32;
    let h_item = 23.0_f32;
    let hauteur_totale: f32 = items
        .iter()
        .map(|it| match it {
            ItemListe::Cat(_) => h_cat,
            ItemListe::Visu(_) => h_item,
        })
        .sum();

    let inner_l_zone = z_liste.retrait(2.0);
    let max_scroll = (hauteur_totale - inner_l_zone.h).max(0.0);
    etat.defilement = etat.defilement.clamp(0.0, max_scroll);

    let mut y_cur = inner_l_zone.y - etat.defilement;
    let w_contenu = if max_scroll > 1.0 {
        inner_l_zone.l - 7.0
    } else {
        inner_l_zone.l
    };

    for it in &items {
        let h_row = match it {
            ItemListe::Cat(_) => h_cat,
            ItemListe::Visu(_) => h_item,
        };
        let row_y = y_cur;
        y_cur += h_row;

        if row_y + h_row < inner_l_zone.y + 1.0 || row_y > inner_l_zone.bas() - 1.0 {
            continue;
        }
        // Éviter tout débordement de texte hors du cadre scrollable
        if row_y < inner_l_zone.y - 2.0 || row_y + h_row > inner_l_zone.bas() + 2.0 {
            continue;
        }

        match *it {
            ItemListe::Cat(cat) => {
                let zc = Zone::new(inner_l_zone.x, row_y, w_contenu, h_cat);
                rect(img, rep, zc, theme.surface_haute.alpha(0.65));
                texte(
                    toile,
                    img,
                    rep,
                    cat.etiquette(),
                    &theme.police_mono,
                    8.0,
                    700.0,
                    zc.x + 6.0,
                    zc.y + 4.5,
                    theme.texte_discret,
                    densite,
                );
            }
            ItemListe::Visu(m) => {
                let zr = Zone::new(inner_l_zone.x, row_y, w_contenu, h_item);
                let z_fav = Zone::new(zr.droite() - 26.0, zr.y + 2.0, 24.0, zr.h - 4.0);
                let actif = m == mode_courant;
                let fav = cfg.est_favori(m);
                let surv_r = sur(zr);
                let surv_f = sur(z_fav);

                if actif {
                    rect(img, rep, zr, theme.accent.alpha(if clair { 0.16 } else { 0.24 }));
                    rect(img, rep, Zone::new(zr.x, zr.y, 2.5, zr.h), theme.accent);
                } else if surv_r {
                    rect(img, rep, zr, theme.surface_haute);
                }

                texte(
                    toile,
                    img,
                    rep,
                    m.etiquette(),
                    &theme.police_mono,
                    9.5,
                    if actif { 700.0 } else { 500.0 },
                    zr.x + 8.0,
                    zr.y + 5.5,
                    if actif { theme.texte } else { theme.texte_secondaire },
                    densite,
                );

                let c_etoile = if fav {
                    theme.accent
                } else if surv_f {
                    theme.texte
                } else {
                    theme.texte_discret
                };
                texte_centre(
                    toile,
                    img,
                    rep,
                    if fav { "★" } else { "☆" },
                    &theme.police_sans,
                    12.5,
                    600.0,
                    z_fav,
                    c_etoile,
                    densite,
                );

                geo.lignes.push(LigneMenuVisu {
                    mode: m,
                    zone_ligne: zr,
                    zone_favori: z_fav,
                });
            }
        }
    }

    // Barre de défilement fine si la liste dépasse
    if max_scroll > 1.0 {
        let sx = inner_l_zone.droite() - 4.0;
        rect(
            img,
            rep,
            Zone::new(sx, inner_l_zone.y, 3.0, inner_l_zone.h),
            theme.grille,
        );
        let ratio = (inner_l_zone.h / hauteur_totale).clamp(0.18, 1.0);
        let ph = inner_l_zone.h * ratio;
        let py = inner_l_zone.y + (etat.defilement / max_scroll) * (inner_l_zone.h - ph);
        rect(img, rep, Zone::new(sx, py, 3.0, ph), theme.accent);
    }

    cy = z_liste.bas() + 10.0;

    // 3. Section AFFICHAGE (Palettes + HUD + Plein écran)
    texte(
        toile,
        img,
        rep,
        "[ AFFICHAGE & PALETTE ]",
        &theme.police_mono,
        8.5,
        700.0,
        inner_x,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;

    let bw_p = (inner_l - 10.0) / 6.0;
    let lib_pal = [
        (PaletteVisu::Accent, "ACC."),
        (PaletteVisu::Monochrome, "MONO"),
        (PaletteVisu::NoirEtBlanc, "N&B"),
        (PaletteVisu::Duo, "DUO"),
        (PaletteVisu::Gradient, "GRAD"),
        (PaletteVisu::HaloRealiste, "HALO"),
    ];
    for (i, (p, lbl)) in lib_pal.into_iter().enumerate() {
        let zb = Zone::new(inner_x + i as f32 * (bw_p + 2.0), cy, bw_p, 21.0);
        onglet_minimal(toile, img, rep, theme, zb, lbl, p == palette_courante, sur(zb), densite);
        let cp = p.couleurs(theme);
        rect(img, rep, Zone::new(zb.x + 2.0, zb.y + 3.0, 3.0, 3.0), cp.primaire);
        geo.palettes.push((zb, p));
    }
    cy += 27.0;

    let w_hud = 96.0;
    geo.bouton_hud = Zone::new(inner_x, cy, w_hud, 24.0);
    geo.bouton_plein_ecran = Zone::new(inner_x + w_hud + 6.0, cy, inner_l - w_hud - 6.0, 24.0);

    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_hud,
        if cfg.afficher_hud { "HUD : ON" } else { "HUD : OFF" },
        cfg.afficher_hud,
        sur(geo.bouton_hud),
        true,
        8.5,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_plein_ecran,
        if plein_ecran { "QUITTER PLEIN ÉCRAN" } else { "PLEIN ÉCRAN" },
        plein_ecran,
        sur(geo.bouton_plein_ecran),
        true,
        8.5,
        densite,
    );
    cy += 30.0;

    // 4. Visualisations partageables (.binampvisu)
    if nb_persos > 0 {
        let w_p = (inner_l - (nb_persos as f32 - 1.0) * 4.0) / nb_persos as f32;
        for (idx, (_, fv)) in visus_utilisateur.iter().take(3).enumerate() {
            let zp = Zone::new(inner_x + idx as f32 * (w_p + 4.0), cy, w_p, 21.0);
            let act = nom_visu_perso_actif == Some(fv.nom.as_str());
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                zp,
                &tronquer(&fv.nom, 13),
                act,
                sur(zp),
                false,
                8.2,
                densite,
            );
            geo.visus_perso.push((zp, idx));
        }
        cy += 26.0;
    }

    let w_io = (inner_l - 6.0) * 0.5;
    geo.bouton_importer_visu = Zone::new(inner_x, cy, w_io, 22.0);
    geo.bouton_exporter_visu = Zone::new(inner_x + w_io + 6.0, cy, w_io, 22.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer_visu,
        "IMPORTER .binampvisu",
        false,
        sur(geo.bouton_importer_visu),
        true,
        8.0,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_exporter_visu,
        "EXPORTER .binampvisu",
        false,
        sur(geo.bouton_exporter_visu),
        true,
        8.0,
        densite,
    );

    geo
}

/// Interprète un clic gauche sur le menu contextuel Visualisation.
pub fn clic_menu_visu(geo: &GeometrieMenuVisu, x: f32, y: f32) -> ActionMenuVisu {
    if geo.fermer.contient(x, y) || !geo.boite.contient(x, y) {
        return ActionMenuVisu::Fermer;
    }
    for &(zb, mr) in &geo.modes_rotation {
        if zb.contient(x, y) {
            return ActionMenuVisu::ChangerRotation(mr);
        }
    }
    for &(zb, dur) in &geo.durees {
        if zb.contient(x, y) {
            return ActionMenuVisu::ChangerDuree(dur);
        }
    }
    if geo.bouton_shuffle.contient(x, y) {
        return ActionMenuVisu::BasculerShuffle;
    }
    for l in &geo.lignes {
        if l.zone_favori.contient(x, y) {
            return ActionMenuVisu::BasculerFavori(l.mode);
        }
        if l.zone_ligne.contient(x, y) {
            return ActionMenuVisu::ChoisirVisu(l.mode);
        }
    }
    for &(zb, p) in &geo.palettes {
        if zb.contient(x, y) {
            return ActionMenuVisu::ChangerPalette(p);
        }
    }
    if geo.bouton_hud.contient(x, y) {
        return ActionMenuVisu::BasculerHud;
    }
    if geo.bouton_plein_ecran.contient(x, y) {
        return ActionMenuVisu::BasculerPleinEcran;
    }
    for &(zp, idx) in &geo.visus_perso {
        if zp.contient(x, y) {
            return ActionMenuVisu::AppliquerVisuPerso(idx);
        }
    }
    if geo.bouton_importer_visu.contient(x, y) {
        return ActionMenuVisu::ImporterVisu;
    }
    if geo.bouton_exporter_visu.contient(x, y) {
        return ActionMenuVisu::ExporterVisu;
    }
    ActionMenuVisu::Aucune
}
