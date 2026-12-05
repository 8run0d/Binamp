//! Panneau de gestion de la playlist (liste, recherche, ajout fichiers/dossiers, export, file d'attente).

use binamp_biblio::{formater_duree, Playlist};
use binamp_visuel::{
    bouton_texte, cadre_theme, ligne, peindre_ecran_verre_hifi, rect, rect_theme, texte,
    texte_droite, tronquer, ModeTheme, StyleTheme, ThemeBinamp, Zone,
};
use toile::{Couleur, Image, Toile};

#[derive(Clone, Debug)]
pub struct ActionLignePlaylist {
    pub index: usize,
    pub zone_ligne: Zone,
    pub bouton_file: Zone,
    pub bouton_monter: Zone,
    pub bouton_descendre: Zone,
    pub bouton_retirer: Zone,
}

#[derive(Clone, Debug, Default)]
pub struct GeometriePlaylist {
    pub bouton_ajouter_fichiers: Zone,
    pub bouton_ajouter_dossier: Zone,
    pub bouton_ouvrir_playlist: Zone,
    pub bouton_exporter: Zone,
    pub bouton_vider: Zone,
    pub bouton_convertir: Zone,
    pub champ_filtre: Zone,
    pub zone_liste: Zone,
    pub lignes: Vec<ActionLignePlaylist>,
}

pub struct EtatPlaylistUi {
    pub filtre: String,
    pub filtre_actif: bool,
    pub defilement: f32,
    pub selection: Option<usize>,
}

impl Default for EtatPlaylistUi {
    fn default() -> Self {
        Self {
            filtre: String::new(),
            filtre_actif: false,
            defilement: 0.0,
            selection: None,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn peindre_playlist(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    playlist: &Playlist,
    ui: &mut EtatPlaylistUi,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometriePlaylist {
    let mut geo = GeometriePlaylist::default();
    let est_hifi = theme.style == StyleTheme::Hifi;
    let theme_marantz_stock;
    let theme_ui: &ThemeBinamp = if est_hifi {
        // Playlist façon écran tactile d'amplificateur Marantz : dalle verre noir profond encastrée dans la plaque alu
        let z_verre = z.retrait(7.0);
        if z_verre.l >= 120.0 && z_verre.h >= 80.0 {
            peindre_ecran_verre_hifi(img, rep, theme, z_verre, 5.0);
        }
        let mut tm = if theme.mode == ModeTheme::Clair {
            theme.avec_mode(ModeTheme::Sombre)
        } else {
            theme.clone()
        };
        tm.surface = Couleur([10, 12, 16, 255]);
        tm.surface_haute = Couleur([18, 21, 28, 255]);
        tm.surface_ecran = Couleur([8, 10, 14, 255]);
        tm.bouton_fond = Couleur([20, 24, 32, 255]);
        tm.bord = Couleur([46, 52, 64, 255]);
        tm.bord_fort = Couleur([74, 82, 98, 255]);
        tm.texte = Couleur([242, 238, 228, 255]);
        tm.texte_secondaire = Couleur([174, 170, 160, 255]);
        tm.texte_discret = Couleur([114, 114, 118, 255]);
        theme_marantz_stock = tm;
        &theme_marantz_stock
    } else {
        theme
    };
    let theme = theme_ui;
    let inner = z.retrait(if est_hifi { 13.0 } else { 10.0 });
    if inner.l < 120.0 || inner.h < 80.0 {
        return geo;
    }

    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    // Barre d'outils en haut (+ FICHIER, + DOSSIER, OUVRIR, SAUVER .playlist, VIDER)
    let bh = 22.0;
    let gap = 4.0;
    let compact = inner.l < 356.0;
    let (lbl_f, lbl_d, lbl_o, lbl_s, lbl_v) = if compact {
        ("+ FICH.", "+ DOSS.", "OUVRIR", "SAUVER", "VIDER")
    } else {
        ("+ FICHIER", "+ DOSSIER", "OUVRIR", "SAUVER", "VIDER")
    };
    let poids = [1.28_f32, 1.28, 1.0, 1.0, 0.88];
    let somme_poids: f32 = poids.iter().sum();
    let l_dispo = (inner.l - 4.0 * gap).max(160.0);
    let mut bx = inner.x;
    let w0 = (l_dispo * poids[0] / somme_poids).floor();
    let w1 = (l_dispo * poids[1] / somme_poids).floor();
    let w2 = (l_dispo * poids[2] / somme_poids).floor();
    let w3 = (l_dispo * poids[3] / somme_poids).floor();
    let w4 = (inner.droite() - (bx + w0 + w1 + w2 + w3 + 4.0 * gap)).max(36.0);

    geo.bouton_ajouter_fichiers = Zone::new(bx, inner.y, w0, bh);
    bx += w0 + gap;
    geo.bouton_ajouter_dossier = Zone::new(bx, inner.y, w1, bh);
    bx += w1 + gap;
    geo.bouton_ouvrir_playlist = Zone::new(bx, inner.y, w2, bh);
    bx += w2 + gap;
    geo.bouton_exporter = Zone::new(bx, inner.y, w3, bh);
    bx += w3 + gap;
    geo.bouton_vider = Zone::new(bx, inner.y, w4, bh);

    let taille_btn = if compact { 8.5 } else { 9.0 };
    for (zb, lbl) in [
        (geo.bouton_ajouter_fichiers, lbl_f),
        (geo.bouton_ajouter_dossier, lbl_d),
        (geo.bouton_ouvrir_playlist, lbl_o),
        (geo.bouton_exporter, lbl_s),
        (geo.bouton_vider, lbl_v),
    ] {
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zb,
            lbl,
            false,
            sur(zb),
            true,
            taille_btn,
            densite,
        );
    }

    // Fond de liste adapté au style de thème et au climat (sombre ou clair)
    let (fond_liste, fond_pair, fond_sel, texte_courant) = match (theme.style, theme.mode) {
        (StyleTheme::Papier, ModeTheme::Clair) => (
            Couleur([252, 249, 242, 255]),
            Couleur([244, 238, 224, 255]),
            Couleur([232, 223, 202, 255]),
            theme.texte,
        ),
        (StyleTheme::Papier, ModeTheme::Sombre) => (
            Couleur([30, 32, 38, 255]),
            Couleur([38, 41, 48, 255]),
            Couleur([56, 60, 70, 255]),
            theme.texte,
        ),
        (StyleTheme::Classique, ModeTheme::Sombre) => (
            theme.surface_ecran,
            Couleur([11, 13, 17, 255]),
            Couleur([28, 32, 40, 255]),
            Couleur([255, 255, 255, 255]),
        ),
        (StyleTheme::Classique, ModeTheme::Clair) => (
            theme.surface_ecran,
            Couleur([210, 206, 198, 255]),
            Couleur([190, 186, 178, 255]),
            theme.texte,
        ),
        (StyleTheme::Hifi, _) => (
            Couleur([9, 11, 15, 255]),
            Couleur([14, 17, 23, 255]),
            Couleur([30, 34, 44, 255]),
            Couleur([250, 244, 230, 255]),
        ),
    };

    // Champ de filtre
    let y_filtre = inner.y + bh + 6.0;
    geo.champ_filtre = Zone::new(inner.x, y_filtre, inner.l, 24.0);
    cadre_theme(
        img,
        rep,
        theme,
        geo.champ_filtre,
        fond_liste,
        if ui.filtre_actif {
            theme.accent
        } else {
            theme.bord
        },
        1.1,
        theme.rayon_bouton,
    );
    let txt_filtre = if ui.filtre.is_empty() && !ui.filtre_actif {
        "Filtrer la playlist (Ctrl+F)…"
    } else if ui.filtre_actif {
        // Le curseur est dessiné juste après
        ui.filtre.as_str()
    } else {
        ui.filtre.as_str()
    };
    let w_txt = texte(
        toile,
        img,
        rep,
        txt_filtre,
        &theme.police_mono,
        10.5,
        500.0,
        geo.champ_filtre.x + 8.0,
        geo.champ_filtre.y + 5.0,
        if ui.filtre.is_empty() && !ui.filtre_actif {
            theme.texte_discret
        } else {
            theme.texte
        },
        densite,
    );
    if ui.filtre_actif {
        rect(
            img,
            rep,
            Zone::new(
                geo.champ_filtre.x + 9.0 + w_txt,
                geo.champ_filtre.y + 5.0,
                2.0,
                14.0,
            ),
            theme.accent_vif,
        );
    }

    // Zone de liste défilable
    let y_liste = geo.champ_filtre.bas() + 6.0;
    let h_pied = 20.0;
    let h_liste = (inner.bas() - y_liste - h_pied - 4.0).max(32.0);
    geo.zone_liste = Zone::new(inner.x, y_liste, inner.l, h_liste);
    cadre_theme(img, rep, theme, geo.zone_liste, fond_liste, theme.bord, 1.1, 8.0);

    let indices = playlist.filtrer(&ui.filtre);
    let h_ligne = 28.0;
    let hauteur_totale = indices.len() as f32 * h_ligne;
    let hauteur_interne = (geo.zone_liste.h - 2.0).max(0.0);
    let max_scroll = (hauteur_totale - hauteur_interne).max(0.0);
    ui.defilement = ui.defilement.clamp(0.0, max_scroll);

    // `toile::Image::decouper` travaille en pixels physiques de la cible (CSS * densite) :
    // sans multiplication par `densite`, le scissor coupe trop tôt en bas et laisse déborder en haut sur HiDPI.
    img.decouper(Some([
        ((geo.zone_liste.x + 1.0) * densite).floor(),
        ((geo.zone_liste.y + 1.0) * densite).floor(),
        ((geo.zone_liste.l - 2.0).max(0.0) * densite).ceil(),
        (hauteur_interne * densite).ceil(),
    ]));

    if indices.is_empty() {
        texte(
            toile,
            img,
            rep,
            if playlist.est_vide() {
                "Playlist vide — utilisez + FICHIER, + DOSSIER ou OUVRIR (.playlist)"
            } else {
                "Aucune piste ne correspond au filtre"
            },
            &theme.police_sans,
            12.0,
            500.0,
            geo.zone_liste.x + 12.0,
            geo.zone_liste.y + 14.0,
            theme.texte_discret,
            densite,
        );
    } else {
        let y_debut_liste = geo.zone_liste.y + 1.0;
        let y_fin_liste = geo.zone_liste.bas() - 1.0;
        for (rang_vis, &idx) in indices.iter().enumerate() {
            let ly = y_debut_liste + rang_vis as f32 * h_ligne - ui.defilement;
            if ly + h_ligne <= y_debut_liste || ly >= y_fin_liste {
                continue;
            }
            let zl = Zone::new(geo.zone_liste.x + 1.0, ly, geo.zone_liste.l - 2.0, h_ligne);
            let piste = &playlist.pistes[idx];
            let est_courante = playlist.index_courant == Some(idx);
            let est_sel = ui.selection == Some(idx);
            let est_survol = sur(zl) && sur(geo.zone_liste);
            let en_file = playlist.file_attente.iter().position(|&q| q == idx);

            let fond = if est_courante {
                theme.accent_sombre_fond
            } else if est_survol {
                theme.surface_haute
            } else if est_sel {
                fond_sel
            } else if rang_vis % 2 == 1 {
                fond_pair
            } else {
                fond_liste
            };
            if theme.style == StyleTheme::Papier && (est_courante || est_survol || est_sel) {
                let z_pil = Zone::new(zl.x + 4.0, zl.y + 1.5, (zl.l - 8.0).max(8.0), (zl.h - 3.0).max(8.0));
                rect_theme(img, rep, theme, z_pil, fond, 12.0);
            } else {
                rect(img, rep, zl, fond);
            }

            if est_courante && theme.style != StyleTheme::Papier {
                rect(img, rep, Zone::new(zl.x, zl.y, 3.5, zl.h), theme.accent);
            }

            // Numéro ou symbole lecture
            let num_str = if est_courante {
                "▶".to_string()
            } else {
                format!("{:02}", idx + 1)
            };
            texte(
                toile,
                img,
                rep,
                &num_str,
                &theme.police_mono,
                10.0,
                700.0,
                zl.x + 8.0,
                zl.y + 7.5,
                if est_courante {
                    theme.accent_vif
                } else {
                    theme.texte_discret
                },
                densite,
            );

            let mut z_file = Zone::default();
            let mut z_monter = Zone::default();
            let mut z_desc = Zone::default();
            let mut z_ret = Zone::default();

            // Actions rapides discrètes au survol de la piste (UX immédiate sans deviner les raccourcis)
            let w_droite = if est_survol && zl.l >= 260.0 {
                let abh = 20.0;
                let aby = zl.y + (zl.h - abh) * 0.5;
                z_ret = Zone::new(zl.droite() - 24.0, aby, 20.0, abh);
                z_desc = Zone::new(z_ret.x - 22.0, aby, 20.0, abh);
                z_monter = Zone::new(z_desc.x - 22.0, aby, 20.0, abh);
                z_file = Zone::new(z_monter.x - 28.0, aby, 26.0, abh);

                bouton_texte(toile, img, rep, theme, z_file, "+Q", false, sur(z_file), true, 8.5, densite);
                bouton_texte(toile, img, rep, theme, z_monter, "↑", false, sur(z_monter), true, 9.5, densite);
                bouton_texte(toile, img, rep, theme, z_desc, "↓", false, sur(z_desc), true, 9.5, densite);
                bouton_texte(toile, img, rep, theme, z_ret, "×", false, sur(z_ret), true, 10.5, densite);
                106.0
            } else {
                // Durée + format à droite au repos
                let duree = if piste.duree_sec > 0.0 {
                    formater_duree(piste.duree_sec)
                } else {
                    "--:--".into()
                };
                texte_droite(
                    toile,
                    img,
                    rep,
                    &duree,
                    &theme.police_mono,
                    10.0,
                    600.0,
                    zl,
                    8.0,
                    if est_courante {
                        theme.texte
                    } else {
                        theme.texte_secondaire
                    },
                    densite,
                );
                texte_droite(
                    toile,
                    img,
                    rep,
                    &piste.format,
                    &theme.police_mono,
                    8.5,
                    600.0,
                    Zone::new(zl.x, zl.y, (zl.l - 50.0).max(20.0), zl.h),
                    6.0,
                    theme.texte_discret,
                    densite,
                );
                88.0
            };

            // Libellé piste + badge file d'attente
            let x_titre = zl.x + 30.0;
            let w_titre = (zl.l - 30.0 - w_droite).max(40.0);
            let mut lib = piste.libelle();
            if let Some(pos_file) = en_file {
                lib = format!("[Q{}] {}", pos_file + 1, lib);
            }
            let max_c = (w_titre / 7.2) as usize;
            texte(
                toile,
                img,
                rep,
                &tronquer(&lib, max_c.max(10)),
                &theme.police_sans,
                12.0,
                if est_courante { 700.0 } else { 500.0 },
                x_titre,
                zl.y + 6.0,
                if est_courante {
                    texte_courant
                } else {
                    theme.texte
                },
                densite,
            );

            ligne(
                img,
                rep,
                zl.x,
                zl.bas(),
                zl.droite(),
                zl.bas(),
                theme.grille,
                1.0,
            );
            geo.lignes.push(ActionLignePlaylist {
                index: idx,
                zone_ligne: zl,
                bouton_file: z_file,
                bouton_monter: z_monter,
                bouton_descendre: z_desc,
                bouton_retirer: z_ret,
            });
        }

        // Ascenseur fin à droite si la liste dépasse
        if max_scroll > 0.0 {
            let ratio_vis = (hauteur_interne / hauteur_totale).clamp(0.08, 1.0);
            let h_barre = (hauteur_interne * ratio_vis).max(18.0);
            let part = ui.defilement / max_scroll;
            let y_barre = y_debut_liste + part * (hauteur_interne - h_barre);
            rect(
                img,
                rep,
                Zone::new(geo.zone_liste.droite() - 4.0, y_barre, 3.0, h_barre),
                theme.accent.alpha(0.75),
            );
        }
    }

    img.decouper(None);

    // Pied de panneau : compte de pistes + durée totale + bouton Convertir / Enregistrer sous
    let y_pied = geo.zone_liste.bas() + 5.0;
    let resume = format!(
        "{} PISTE{}  ·  {}",
        indices.len(),
        if indices.len() > 1 { "S" } else { "" },
        formater_duree(playlist.duree_totale_sec())
    );
    texte(
        toile,
        img,
        rep,
        &resume,
        &theme.police_mono,
        9.0,
        600.0,
        inner.x,
        y_pied + 1.0,
        theme.texte_discret,
        densite,
    );
    if !playlist.pistes.is_empty() && inner.l >= 220.0 {
        let w_conv = if inner.l >= 330.0 { 132.0 } else { 88.0 };
        let lbl_conv = if inner.l >= 330.0 {
            "ENREG. SOUS / CONV."
        } else {
            "CONVERTIR"
        };
        geo.bouton_convertir = Zone::new(inner.droite() - w_conv, y_pied - 2.0, w_conv, 18.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_convertir,
            lbl_conv,
            false,
            sur(geo.bouton_convertir),
            true,
            8.0,
            densite,
        );
    }

    geo
}
