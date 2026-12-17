//! Panneau de gestion de la playlist (liste, recherche, ajout fichiers/dossiers, export, file d'attente).

use binamp_biblio::{formater_duree, Playlist};
use binamp_visuel::{
    bouton_texte, cadre, cadre_arrondi, cadre_theme, ligne, peindre_reglure_calepin,
    peindre_sprite, rect, rect_arrondi, texte, texte_droite, tronquer, DispositionPlaylist,
    JeuSpritesHifi, ModeTheme, ModuleSkin, StyleTheme, ThemeBinamp, Zone,
};
use toile::{Couleur, Disque, Image, Melange, Toile};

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
    sprites_hifi: Option<&JeuSpritesHifi>,
) -> GeometriePlaylist {
    let mut geo = GeometriePlaylist::default();
    let theme_eff = theme.pour_module(ModuleSkin::Playlist);
    let est_crt = theme_eff.disposition_playlist() == DispositionPlaylist::MoniteurCrt;
    let est_golden = theme_eff.disposition_playlist() == DispositionPlaylist::GoldenHifi;
    let mode_initial = theme_eff.mode;
    let theme_crt_stock;
    let (theme_ui, z_tube_crt, inner): (&ThemeBinamp, Option<Zone>, Zone) = if est_golden {
        let z_int = binamp_visuel::peindre_cadre_playlist_golden_hifi(
            toile,
            img,
            rep,
            &theme_eff,
            z,
            sprites_hifi.and_then(|s| s.golden.as_ref()),
            densite,
        );
        let mut tm = if mode_initial == ModeTheme::Clair {
            theme_eff.avec_mode(ModeTheme::Sombre)
        } else {
            theme_eff.clone()
        };
        if !theme_eff.full_theme_actif() {
            tm.surface = Couleur([12, 14, 18, 255]);
            tm.surface_haute = Couleur([24, 26, 34, 255]);
            tm.surface_ecran = Couleur([7, 9, 13, 255]);
            tm.bouton_fond = Couleur([28, 30, 38, 255]);
            tm.bord = Couleur([132, 110, 68, 255]);
            tm.bord_fort = Couleur([216, 186, 122, 255]);
            tm.texte = Couleur([248, 242, 226, 255]);
            tm.texte_secondaire = Couleur([204, 192, 166, 255]);
            tm.texte_discret = Couleur([146, 136, 114, 255]);
        }
        theme_crt_stock = tm;
        (&theme_crt_stock, None, z_int)
    } else if est_crt {
        let z_boitier = z.retrait(5.0);
        let z_ecran_int = if z_boitier.l >= 140.0 && z_boitier.h >= 120.0 {
            if mode_initial == ModeTheme::Clair {
                peindre_boitier_moniteur_blanc(toile, img, rep, &theme_eff, z_boitier, densite)
            } else {
                peindre_boitier_crt_noir(img, rep, &theme_eff, z_boitier)
            }
        } else {
            z_boitier
        };
        // Palette CRT phosphor haute lisibilité à l'intérieur du tube bombé
        let mut tm = if mode_initial == ModeTheme::Clair {
            theme_eff.avec_mode(ModeTheme::Sombre)
        } else {
            theme_eff.clone()
        };
        if !theme_eff.full_theme_actif() {
            tm.surface = Couleur([18, 24, 23, 255]);
            tm.surface_haute = Couleur([26, 34, 33, 255]);
            tm.surface_ecran = Couleur([15, 21, 20, 255]);
            tm.bouton_fond = Couleur([26, 33, 32, 255]);
            tm.bord = Couleur([52, 64, 62, 255]);
            tm.bord_fort = Couleur([82, 98, 94, 255]);
            tm.texte = Couleur([232, 242, 234, 255]);
            tm.texte_secondaire = Couleur([164, 180, 172, 255]);
            tm.texte_discret = Couleur([114, 130, 124, 255]);
        }
        theme_crt_stock = tm;
        (&theme_crt_stock, Some(z_ecran_int), z_ecran_int.retrait(9.0))
    } else {
        (&theme_eff, None, z.retrait(10.0))
    };
    let theme = theme_ui;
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

    // Fond de liste adapté au style de thème et au climat (sombre ou clair) ;
    // en FullTheme, la liste reste translucide pour laisser apparaître la jaquette en fond.
    let (fond_liste, fond_pair, fond_sel, texte_courant) = if theme.full_theme_actif() {
        (
            theme.surface_ecran.alpha(0.46),
            theme.surface.alpha(0.32),
            theme.surface_haute.alpha(0.72),
            theme.texte,
        )
    } else {
        match (theme.style, theme.mode) {
            (StyleTheme::Papier, ModeTheme::Clair) => (
                // Feuille de calepin ivoire naturelle (réglure lignée sans zébrures de tableur)
                Couleur([249, 245, 234, 255]),
                Couleur([249, 245, 234, 255]),
                Couleur([236, 228, 208, 255]),
                theme.texte,
            ),
            (StyleTheme::Papier, ModeTheme::Sombre) => (
                // Feuille noire Canson mate (réglure fine au lieu de zébrures)
                Couleur([34, 32, 29, 255]),
                Couleur([34, 32, 29, 255]),
                Couleur([48, 45, 40, 255]),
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
            (StyleTheme::Hifi | StyleTheme::GoldenHifi, _) => (
                Couleur([9, 11, 15, 255]),
                Couleur([14, 17, 23, 255]),
                Couleur([30, 34, 44, 255]),
                Couleur([250, 244, 230, 255]),
            ),
            (StyleTheme::Kinetik, ModeTheme::Sombre) => (
                theme.surface_ecran,
                theme.surface,
                theme.surface_haute,
                theme.texte,
            ),
            (StyleTheme::Kinetik, ModeTheme::Clair) => (
                theme.surface_ecran,
                theme.surface,
                theme.surface_haute,
                theme.texte,
            ),
            (StyleTheme::Nothing, _) => (
                theme.surface_ecran,
                theme.surface,
                theme.surface_haute,
                theme.texte,
            ),
        }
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

    if theme.style == StyleTheme::Papier {
        peindre_reglure_calepin(img, rep, geo.zone_liste, h_ligne, ui.defilement, theme);
    }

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
            if theme.style == StyleTheme::Papier {
                if est_courante {
                    // Trait de surligneur net à bords droits (angles francs, zéro pilule) + repère d'encre en marge
                    let c_surl = if theme.mode == ModeTheme::Clair {
                        Couleur([248, 224, 118, 128])
                    } else {
                        theme.accent.alpha(0.24)
                    };
                    rect(
                        img,
                        rep,
                        Zone::new(zl.x + 35.0, zl.y + 2.0, (zl.l - 39.0).max(8.0), (zl.h - 4.0).max(8.0)),
                        c_surl,
                    );
                    rect(img, rep, Zone::new(zl.x + 1.0, zl.y + 3.0, 2.5, zl.h - 6.0), theme.accent);
                } else if est_survol || est_sel {
                    let c_h = if theme.mode == ModeTheme::Clair {
                        Couleur([192, 180, 156, 56])
                    } else {
                        Couleur([220, 212, 194, 24])
                    };
                    rect(
                        img,
                        rep,
                        Zone::new(zl.x + 35.0, zl.y + 1.0, (zl.l - 37.0).max(8.0), (zl.h - 2.0).max(8.0)),
                        c_h,
                    );
                }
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

            // Libellé piste + badge file d'attente (décalé après la double marge carmin en Papier)
            let dx_titre = if theme.style == StyleTheme::Papier { 40.0 } else { 30.0 };
            let x_titre = zl.x + dx_titre;
            let w_titre = (zl.l - dx_titre - w_droite).max(40.0);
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

    // Voile de verre bombé CRT (reflet vitreux haut-droit + vignettage courbé + scanlines douces)
    if let (Some(z_tube), Some(sprites)) = (z_tube_crt, sprites_hifi) {
        peindre_sprite(img, rep, sprites.crt_verre, z_tube, 0.85);
    }

    geo
}

/// Peint le boîtier téléviseur rétro noir à double filet laiton/champagne et grille de haut-parleur
/// latérale, puis retourne la zone du tube CRT bombé intérieur.
fn peindre_boitier_crt_noir(img: &mut Image, rep: u32, theme: &ThemeBinamp, z: Zone) -> Zone {
    let ft = theme.full_theme_actif();
    let c_boitier = if ft {
        theme.surface.alpha(0.54)
    } else {
        Couleur([20, 21, 24, 255])
    };
    let c_laiton = if ft {
        theme.accent.alpha(0.86)
    } else {
        Couleur([172, 152, 112, 225])
    };
    let c_laiton_sombre = if ft {
        theme.bord_fort.alpha(0.82)
    } else {
        Couleur([110, 96, 68, 210])
    };
    let c_lunette = if ft {
        theme.fond.alpha(0.58)
    } else {
        Couleur([8, 9, 11, 255])
    };
    let c_tube = if ft {
        theme.surface_ecran.alpha(0.46)
    } else {
        Couleur([22, 29, 28, 255])
    };

    // Boîtier extérieur noir arrondi + fin reflet haut
    cadre_arrondi(img, rep, z, c_boitier, Couleur([58, 60, 66, 230]), 1.3, 10.0);
    ligne(
        img,
        rep,
        z.x + 12.0,
        z.y + 1.5,
        z.droite() - 12.0,
        z.y + 1.5,
        Couleur([255, 255, 255, 36]),
        1.2,
    );

    // Double cadre laiton/champagne caractéristique du téléviseur rétro
    let z_cadre = z.retrait(5.0);
    cadre_arrondi(img, rep, z_cadre, Couleur::TRANSPARENT, c_laiton, 1.8, 7.0);
    cadre_arrondi(img, rep, z_cadre.retrait(2.4), Couleur::TRANSPARENT, c_laiton_sombre, 1.0, 5.5);

    // Bandeau latéral droit à grille horizontale laiton/noir (si assez large)
    let w_grille = if z_cadre.l >= 300.0 {
        (z_cadre.l * 0.135).clamp(38.0, 56.0)
    } else {
        0.0
    };
    let z_bloc_ecran = if w_grille > 1.0 {
        let z_g = Zone::new(
            z_cadre.droite() - w_grille - 3.0,
            z_cadre.y + 3.0,
            w_grille,
            z_cadre.h - 6.0,
        );
        cadre(img, rep, z_g, Couleur([15, 16, 19, 255]), c_laiton, 1.2);
        // Petit bandeau capteur IR + voyant en haut de la grille
        let h_haut = (z_g.h * 0.11).clamp(24.0, 38.0);
        rect(
            img,
            rep,
            Zone::new(z_g.x + 2.0, z_g.y + 2.0, z_g.l - 4.0, h_haut),
            Couleur([26, 18, 18, 255]),
        );
        // Voyant chromé / ambre discret
        rect_arrondi(
            img,
            rep,
            Zone::new(z_g.droite() - 16.0, z_g.y + h_haut * 0.45, 10.0, 5.0),
            Couleur([178, 166, 146, 220]),
            2.0,
        );
        // Fines lamelles horizontales de haut-parleur
        let mut yy = z_g.y + h_haut + 6.0;
        while yy < z_g.bas() - 4.0 {
            ligne(
                img,
                rep,
                z_g.x + 3.0,
                yy,
                z_g.droite() - 3.0,
                yy,
                c_laiton.alpha(0.68),
                1.4,
            );
            yy += 4.2;
        }
        Zone::new(
            z_cadre.x + 3.0,
            z_cadre.y + 3.0,
            (z_cadre.l - w_grille - 9.0).max(110.0),
            z_cadre.h - 6.0,
        )
    } else {
        z_cadre.retrait(3.0)
    };

    // Lunette intérieure noire profonde biseautée autour du tube bombé
    rect_arrondi(img, rep, z_bloc_ecran, c_lunette, 6.0);
    let z_tube = z_bloc_ecran.retrait(8.0);
    cadre_arrondi(
        img,
        rep,
        z_tube,
        c_tube,
        Couleur([46, 54, 52, 200]),
        1.2,
        14.0,
    );
    z_tube
}

/// Peint le boîtier moniteur informatique vintage beige/blanc (biseau anthracite profond,
/// bandeau inférieur avec voyant LED vert allumé, bouton POWER et prises RCA jaune & blanc),
/// puis retourne la zone du tube CRT intérieur.
fn peindre_boitier_moniteur_blanc(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    z: Zone,
    densite: f32,
) -> Zone {
    let ft = theme.full_theme_actif();
    let c_beige = if ft { theme.surface.alpha(0.56) } else { Couleur([205, 199, 189, 255]) };
    let c_beige_clair = if ft { theme.surface_haute.alpha(0.85) } else { Couleur([226, 222, 214, 255]) };
    let c_beige_ombre = if ft { theme.bord_fort } else { Couleur([146, 140, 130, 255]) };
    let c_biseau_ext = if ft { theme.bord.alpha(0.75) } else { Couleur([64, 65, 68, 255]) };
    let c_biseau_int = if ft { theme.bord_fort.alpha(0.75) } else { Couleur([42, 43, 46, 255]) };
    let c_tube = if ft { theme.surface_ecran.alpha(0.50) } else { Couleur([20, 26, 27, 255]) };

    let h_bandeau_bas = (z.h * 0.135).clamp(44.0, 62.0);
    let z_haut = Zone::new(z.x, z.y, z.l, (z.h - h_bandeau_bas).max(90.0));
    let z_bas = Zone::new(z.x, z_haut.bas(), z.l, h_bandeau_bas);

    // Coque supérieure beige moulée avec arêtes éclairées
    cadre_arrondi(img, rep, z, c_beige, c_beige_ombre, 1.4, 5.0);
    ligne(img, rep, z.x + 4.0, z.y + 1.5, z.droite() - 4.0, z.y + 1.5, c_beige_clair, 1.6);
    ligne(img, rep, z.x + 1.5, z.y + 4.0, z.x + 1.5, z.bas() - 4.0, c_beige_clair, 1.4);

    // Cadre intérieur gris anthracite profond en double biseau 3D
    let z_b1 = z_haut.retrait(9.0);
    cadre_arrondi(img, rep, z_b1, c_biseau_ext, Couleur([30, 31, 34, 255]), 1.4, 4.0);
    // Reflet bas du biseau anthracite (comme la lumière du plafond sur le plastique sombre)
    ligne(
        img,
        rep,
        z_b1.x + 6.0,
        z_b1.bas() - 2.0,
        z_b1.droite() - 6.0,
        z_b1.bas() - 2.0,
        Couleur([112, 114, 118, 170]),
        1.4,
    );
    let z_b2 = z_b1.retrait(7.0);
    cadre_arrondi(img, rep, z_b2, c_biseau_int, Couleur([20, 21, 24, 255]), 1.2, 6.0);
    let z_tube = z_b2.retrait(5.0);
    cadre_arrondi(img, rep, z_tube, c_tube, Couleur([14, 16, 18, 255]), 1.2, 10.0);

    // Bandeau inférieur beige moulé (rainure horizontale + trappe + LED verte + bouton POWER + prises RCA)
    ligne(img, rep, z_bas.x + 2.0, z_bas.y, z_bas.droite() - 2.0, z_bas.y, c_beige_ombre, 1.6);
    ligne(img, rep, z_bas.x + 2.0, z_bas.y + 1.6, z_bas.droite() - 2.0, z_bas.y + 1.6, c_beige_clair, 1.2);

    // Ligne supérieure du bandeau : cartouche gris sombre central + voyant LED vert allumé + bouton POWER
    let y_mid = z_bas.y + h_bandeau_bas * 0.44;
    ligne(img, rep, z_bas.x + 4.0, y_mid, z_bas.droite() - 4.0, y_mid, c_beige_ombre, 1.2);

    let w_cart = (z_bas.l * 0.28).clamp(64.0, 128.0);
    let z_cart = Zone::new(
        z_bas.x + (z_bas.l - w_cart) * 0.46,
        z_bas.y + 4.0,
        w_cart,
        (y_mid - z_bas.y - 6.0).max(12.0),
    );
    cadre(img, rep, z_cart, Couleur([128, 124, 116, 255]), c_beige_ombre, 1.0);
    // Encoche noire + LED verte allumée
    let z_led_box = Zone::new(z_cart.droite() - 18.0, z_cart.y + 1.0, 12.0, z_cart.h - 2.0);
    rect(img, rep, z_led_box, Couleur([22, 24, 24, 255]));
    rect(
        img,
        rep,
        Zone::new(z_led_box.x + 3.0, z_led_box.y + z_led_box.h * 0.42, 6.0, 2.4),
        Couleur([78, 232, 134, 255]),
    );

    // Bouton POWER rectangulaire à droite
    let z_pwr = Zone::new(z_bas.droite() - 28.0, z_bas.y + 4.0, 18.0, (y_mid - z_bas.y - 8.0).max(10.0));
    cadre(img, rep, z_pwr, Couleur([148, 144, 136, 255]), Couleur([84, 80, 74, 255]), 1.0);
    texte(
        toile,
        img,
        rep,
        "POWER",
        &theme.police_sans,
        6.0,
        600.0,
        z_pwr.x - 4.0,
        z_pwr.bas() + 1.0,
        Couleur([82, 78, 72, 220]),
        densite,
    );

    // Deux prises RCA (jaune vidéo + blanc audio) en bas à droite, fidèles à la photo
    let cy_rca = y_mid + (z_bas.bas() - y_mid) * 0.52;
    let cx_rca1 = z_bas.droite() - 48.0;
    let cx_rca2 = z_bas.droite() - 26.0;
    for &(cx, col_bague) in &[
        (cx_rca1, Couleur([224, 188, 42, 255])),
        (cx_rca2, Couleur([238, 238, 234, 255])),
    ] {
        img.disque(Disque::plein([cx, cy_rca], 6.4, Couleur([74, 72, 68, 255]), rep), Melange::Normal);
        img.disque(Disque::plein([cx, cy_rca], 5.0, col_bague, rep), Melange::Normal);
        img.disque(Disque::plein([cx, cy_rca], 2.3, Couleur([18, 18, 20, 255]), rep), Melange::Normal);
    }

    z_tube
}
