//! Menus contextuels légers et ombrés de Binamp :
//! - Clic droit Disque (glow en rotation + choix du style / pochette album)
//! - Clic droit Forme d'onde de navigation (5 modes dont 4 dynamiques avec curseur par-dessus)
//! - Clic droit Minutage (temps écoulé / restant + affichage millisecondes)
//! - Bouton Presets de l'Égaliseur (préréglages intégrés + presets utilisateur sauvegardés)

use crate::reglages::{PanneauContenu, PresetEqPerso, ZoneAncrage};
use binamp_audio::PrereglageEq;
use binamp_visuel::{
    bouton_texte, cadre, cadre_theme, ligne, ombre_portee_theme, rect, texte, texte_centre,
    texte_droite, tronquer, FichierDeco, ModeFormeOnde, ModeTheme, StyleCartePerforee,
    StyleCassette, StyleDisque, StyleLecteurVertical, StyleTheme, ThemeBinamp, TypeDecoration,
    Zone,
};
use std::path::PathBuf;
use toile::{Image, Toile};

/// Quel menu contextuel léger est actuellement ouvert (mutuellement exclusifs).
#[derive(Clone, Debug, PartialEq)]
pub enum MenuContextuel {
    Aucun,
    Disque {
        ancre: [f32; 2],
    },
    #[allow(dead_code)]
    Cassette {
        ancre: [f32; 2],
    },
    FormeOnde {
        ancre: [f32; 2],
    },
    Minutage {
        ancre: [f32; 2],
    },
    PresetsEq {
        ancre: [f32; 2],
        defilement: f32,
        saisie_nom: String,
        champ_actif: bool,
    },
    PanneauDock {
        ancre: [f32; 2],
        panneau: PanneauContenu,
        est_detache: bool,
    },
    /// Menu système d'application au clic sur le logo BINAMP dans la barre supérieure.
    MenuApp {
        ancre: [f32; 2],
    },
}

impl Default for MenuContextuel {
    fn default() -> Self {
        Self::Aucun
    }
}

impl MenuContextuel {
    pub fn est_ouvert(&self) -> bool {
        !matches!(self, Self::Aucun)
    }

    pub fn fermer(&mut self) {
        *self = Self::Aucun;
    }

    pub fn est_presets_eq(&self) -> bool {
        matches!(self, Self::PresetsEq { .. })
    }
}

#[derive(Clone, Debug, Default)]
pub struct GeometrieMenuContextuel {
    pub boite: Zone,
    pub fermer: Zone,
    pub zone_liste: Zone,
    // Disque / Cassette / Lecteur vertical / .binampdeco
    pub deco_types: Vec<(Zone, TypeDecoration)>,
    pub disque_glow: Zone,
    pub disque_styles: Vec<(Zone, StyleDisque)>,
    pub cassette_styles: Vec<(Zone, StyleCassette)>,
    pub lecteur_styles: Vec<(Zone, StyleLecteurVertical)>,
    pub carte_styles: Vec<(Zone, StyleCartePerforee)>,
    pub deco_persos: Vec<(Zone, usize)>,
    pub bouton_importer_deco: Zone,
    pub bouton_exporter_deco: Zone,
    // Forme d'onde
    pub modes_onde: Vec<(Zone, ModeFormeOnde)>,
    // Minutage
    pub minutage_ecoule: Zone,
    pub minutage_restant: Zone,
    pub minutage_ms: Zone,
    // Presets EQ
    pub presets_integres: Vec<(Zone, PrereglageEq)>,
    pub presets_perso: Vec<(Zone, Zone, usize)>, // (zone_ligne, zone_suppr, index)
    pub champ_nom_preset: Zone,
    pub bouton_sauver_preset: Zone,
    // Menu placement panneau (dock)
    pub dock_actions: Vec<(Zone, ActionMenuContextuel)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ActionMenuContextuel {
    Aucune,
    Fermer,
    BasculerGlowDisque,
    ChoisirDecoration(TypeDecoration),
    ChoisirStyleDisque(StyleDisque),
    ChoisirStyleCassette(StyleCassette),
    ChoisirStyleLecteur(StyleLecteurVertical),
    ChoisirStyleCarte(StyleCartePerforee),
    AppliquerDecoPerso(usize),
    ImporterDeco,
    ExporterDeco,
    ChoisirModeOnde(ModeFormeOnde),
    DefinirMinutageRestant(bool),
    BasculerMinutageMs,
    ChargerPresetEqIntegre(PrereglageEq),
    ChargerPresetEqPerso(usize),
    SupprimerPresetEqPerso(usize),
    ActiverChampPresetEq,
    SauverPresetEqPerso,
    DockDeplacer { panneau: PanneauContenu, monter: bool },
    DockPlacer { panneau: PanneauContenu, zone: ZoneAncrage, en_haut: bool },
    DockDetacher(PanneauContenu),
    DockMasquer(PanneauContenu),
    // Menu système d'application (logo BINAMP)
    AppOuvrirFichiers,
    AppEnregistrerSous,
    AppExporterPlaylist,
    AppParametres,
    AppAPropos,
    AppQuitter,
}

#[allow(clippy::too_many_arguments)]
pub fn peindre_menu_contextuel(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    menu: &mut MenuContextuel,
    glow_disque: bool,
    decoration_active: TypeDecoration,
    style_disque: StyleDisque,
    style_cassette: StyleCassette,
    style_lecteur: StyleLecteurVertical,
    style_carte: StyleCartePerforee,
    decos_utilisateur: &[(PathBuf, FichierDeco)],
    nom_deco_perso_actif: Option<&str>,
    a_pochette_album: bool,
    mode_onde: ModeFormeOnde,
    minutage_restant: bool,
    minutage_ms: bool,
    presets_perso: &[PresetEqPerso],
    nom_preset_actif: Option<&str>,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuContextuel {
    match menu {
        MenuContextuel::Aucun => GeometrieMenuContextuel::default(),
        MenuContextuel::Disque { ancre } | MenuContextuel::Cassette { ancre } => {
            peindre_menu_decoration(
                toile,
                img,
                rep,
                theme,
                ecran,
                *ancre,
                decoration_active,
                glow_disque,
                style_disque,
                style_cassette,
                style_lecteur,
                style_carte,
                decos_utilisateur,
                nom_deco_perso_actif,
                a_pochette_album,
                survol,
                densite,
            )
        }
        MenuContextuel::FormeOnde { ancre } => peindre_menu_forme_onde(
            toile,
            img,
            rep,
            theme,
            ecran,
            *ancre,
            mode_onde,
            survol,
            densite,
        ),
        MenuContextuel::Minutage { ancre } => peindre_menu_minutage(
            toile,
            img,
            rep,
            theme,
            ecran,
            *ancre,
            minutage_restant,
            minutage_ms,
            survol,
            densite,
        ),
        MenuContextuel::PresetsEq {
            ancre,
            defilement,
            saisie_nom,
            champ_actif,
        } => peindre_menu_presets_eq(
            toile,
            img,
            rep,
            theme,
            ecran,
            *ancre,
            defilement,
            saisie_nom,
            *champ_actif,
            presets_perso,
            nom_preset_actif,
            survol,
            densite,
        ),
        MenuContextuel::PanneauDock {
            ancre,
            panneau,
            est_detache,
        } => peindre_menu_panneau_dock(
            toile,
            img,
            rep,
            theme,
            ecran,
            *ancre,
            *panneau,
            *est_detache,
            survol,
            densite,
        ),
        MenuContextuel::MenuApp { ancre } => {
            peindre_menu_app(toile, img, rep, theme, ecran, *ancre, survol, densite)
        }
    }
}

/// Peint le menu système d'application ouvert par clic sur le logo BINAMP en haut de la fenêtre.
#[allow(clippy::too_many_arguments)]
fn peindre_menu_app(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre: [f32; 2],
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuContextuel {
    enum EntreeMenuApp {
        Action(&'static str, &'static str, ActionMenuContextuel),
        Separateur,
    }
    let entrees = [
        EntreeMenuApp::Action(
            "Ouvrir des fichiers…",
            "Ctrl+O",
            ActionMenuContextuel::AppOuvrirFichiers,
        ),
        EntreeMenuApp::Action(
            "Enregistrer sous / Convertir…",
            "Ctrl+Maj+S",
            ActionMenuContextuel::AppEnregistrerSous,
        ),
        EntreeMenuApp::Action(
            "Exporter la playlist…",
            "",
            ActionMenuContextuel::AppExporterPlaylist,
        ),
        EntreeMenuApp::Separateur,
        EntreeMenuApp::Action("Paramètres", "4", ActionMenuContextuel::AppParametres),
        EntreeMenuApp::Action("À propos de Binamp", "?", ActionMenuContextuel::AppAPropos),
        EntreeMenuApp::Separateur,
        EntreeMenuApp::Action("Quitter Binamp", "Ctrl+Q", ActionMenuContextuel::AppQuitter),
    ];

    let nb_actions = 6_f32;
    let nb_sep = 2_f32;
    let mw = 278.0_f32;
    let mh = 34.0 + nb_actions * 26.0 + nb_sep * 9.0 + 12.0;
    let titre = if theme.style == StyleTheme::Papier {
        format!("Binamp · v{}", env!("CARGO_PKG_VERSION"))
    } else {
        format!("[ BINAMP · v{} ]", env!("CARGO_PKG_VERSION"))
    };
    let (boite, fermer, mut cy) = cadre_menu(
        toile, img, rep, theme, ecran, ancre, mw, mh, &titre, survol, densite,
    );
    let mut geo = GeometrieMenuContextuel {
        boite,
        fermer,
        ..Default::default()
    };
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let x0 = boite.x + 8.0;
    let w_btn = (boite.l - 16.0).max(60.0);

    for e in entrees {
        match e {
            EntreeMenuApp::Separateur => {
                ligne(img, rep, x0 + 2.0, cy + 3.0, x0 + w_btn - 2.0, cy + 3.0, theme.bord, 1.0);
                cy += 9.0;
            }
            EntreeMenuApp::Action(libelle, racc, act) => {
                let zr = Zone::new(x0, cy, w_btn, 23.0);
                let s = sur(zr);
                let fond = if s {
                    theme.bouton_survol
                } else {
                    theme.bouton_fond
                };
                let encre = if s {
                    theme.bouton_texte_survol
                } else {
                    theme.texte
                };
                let encre_racc = if s {
                    theme.bouton_texte_survol.alpha(0.82)
                } else {
                    theme.texte_discret
                };
                cadre_theme(
                    img,
                    rep,
                    theme,
                    zr,
                    fond,
                    if s { theme.accent } else { theme.bord },
                    1.0,
                    theme.rayon_bouton.min(6.0),
                );
                texte(
                    toile,
                    img,
                    rep,
                    libelle,
                    &theme.police_sans,
                    9.8,
                    if s { 600.0 } else { 500.0 },
                    zr.x + 8.0,
                    zr.y + 5.0,
                    encre,
                    densite,
                );
                if !racc.is_empty() {
                    texte_droite(
                        toile,
                        img,
                        rep,
                        racc,
                        &theme.police_mono,
                        8.0,
                        600.0,
                        Zone::new(zr.x, zr.y + 6.0, zr.l, 12.0),
                        8.0,
                        encre_racc,
                        densite,
                    );
                }
                geo.dock_actions.push((zr, act));
                cy += 26.0;
            }
        }
    }

    geo
}

#[allow(clippy::too_many_arguments)]
fn peindre_menu_panneau_dock(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre: [f32; 2],
    panneau: PanneauContenu,
    est_detache: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuContextuel {
    let mut items: Vec<(&str, ActionMenuContextuel)> = Vec::new();
    if !est_detache {
        items.push((
            "↑  Monter le panneau",
            ActionMenuContextuel::DockDeplacer {
                panneau,
                monter: true,
            },
        ));
        items.push((
            "↓  Descendre le panneau",
            ActionMenuContextuel::DockDeplacer {
                panneau,
                monter: false,
            },
        ));
    }
    items.push((
        "↙  Ancrer sous les contrôles (haut)",
        ActionMenuContextuel::DockPlacer {
            panneau,
            zone: ZoneAncrage::Principal,
            en_haut: true,
        },
    ));
    items.push((
        "↙  Ancrer sous les contrôles (bas)",
        ActionMenuContextuel::DockPlacer {
            panneau,
            zone: ZoneAncrage::Principal,
            en_haut: false,
        },
    ));
    items.push((
        "→  Ancrer dans la colonne de droite",
        ActionMenuContextuel::DockPlacer {
            panneau,
            zone: ZoneAncrage::Droite,
            en_haut: false,
        },
    ));
    if !est_detache {
        items.push((
            "↗  Détacher en fenêtre séparée",
            ActionMenuContextuel::DockDetacher(panneau),
        ));
    }
    items.push(("×  Masquer", ActionMenuContextuel::DockMasquer(panneau)));

    let mw = 252.0_f32;
    let mh = 34.0 + items.len() as f32 * 26.0 + 10.0;
    let titre = if theme.style == StyleTheme::Papier {
        format!("Placer · {}", panneau.nom())
    } else {
        format!("[ PLACER · {} ]", panneau.nom().to_ascii_uppercase())
    };
    let (boite, fermer, mut cy) = cadre_menu(
        toile, img, rep, theme, ecran, ancre, mw, mh, &titre, survol, densite,
    );
    let mut geo = GeometrieMenuContextuel {
        boite,
        fermer,
        ..Default::default()
    };
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let x0 = boite.x + 8.0;
    let w_btn = (boite.l - 16.0).max(40.0);
    for (lbl, act) in items {
        let zr = Zone::new(x0, cy, w_btn, 22.0);
        bouton_texte(toile, img, rep, theme, zr, lbl, false, sur(zr), false, 9.2, densite);
        geo.dock_actions.push((zr, act));
        cy += 26.0;
    }
    geo
}

#[allow(clippy::too_many_arguments)]
fn peindre_menu_decoration(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre: [f32; 2],
    decoration_active: TypeDecoration,
    glow_disque: bool,
    style_disque: StyleDisque,
    style_cassette: StyleCassette,
    style_lecteur: StyleLecteurVertical,
    style_carte: StyleCartePerforee,
    decos_utilisateur: &[(PathBuf, FichierDeco)],
    nom_deco_perso_actif: Option<&str>,
    a_pochette_album: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuContextuel {
    let nb_styles = match decoration_active {
        TypeDecoration::Disque => StyleDisque::TOUS.len() + 1, // + glow
        TypeDecoration::Cassette => StyleCassette::TOUS.len(),
        TypeDecoration::LecteurVertical => StyleLecteurVertical::TOUS.len(),
        TypeDecoration::CartePerforee => StyleCartePerforee::TOUS.len(),
        TypeDecoration::ImageFixe | TypeDecoration::FullTheme | TypeDecoration::Aucune => 1,
    };
    let nb_persos = decos_utilisateur.len().min(4);
    let h_persos = if nb_persos > 0 {
        16.0 + nb_persos as f32 * 24.0
    } else {
        0.0
    };
    let mw = 296.0_f32;
    let mh = 34.0 + 62.0 + 16.0 + nb_styles as f32 * 26.0 + h_persos + 34.0 + 10.0;
    let titre = if theme.style == StyleTheme::Papier {
        "Décoration · Platine"
    } else {
        "[ DÉCORATION · PLATINE ]"
    };
    let (boite, fermer, mut cy) = cadre_menu(
        toile, img, rep, theme, ecran, ancre, mw, mh, titre, survol, densite,
    );
    let mut geo = GeometrieMenuContextuel {
        boite,
        fermer,
        ..Default::default()
    };
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let x0 = boite.x + 8.0;
    let w_btn = (boite.l - 16.0).max(40.0);

    // 1. Switch direct entre les 6 décorations sur 2 lignes × 3 colonnes (indépendant du thème)
    let w_tab = ((w_btn - 8.0) / 3.0).floor();
    for (i, td) in TypeDecoration::TOUS.into_iter().enumerate() {
        let col = i % 3;
        let lig = i / 3;
        let w_c = if col == 2 {
            (w_btn - 8.0 - 2.0 * w_tab).max(40.0)
        } else {
            w_tab
        };
        let zt = Zone::new(
            x0 + col as f32 * (w_tab + 4.0),
            cy + lig as f32 * 26.0,
            w_c,
            22.0,
        );
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zt,
            td.etiquette_courte(),
            td == decoration_active && nom_deco_perso_actif.is_none(),
            sur(zt),
            true,
            7.6,
            densite,
        );
        geo.deco_types.push((zt, td));
    }
    cy += 58.0;

    // 2. Finitions propres à la décoration active
    let lbl_sec = match decoration_active {
        TypeDecoration::Disque => "FINITION DU DISQUE",
        TypeDecoration::Cassette => "FINITION DE LA CASSETTE",
        TypeDecoration::LecteurVertical => "FINITION DU LECTEUR VERTICAL",
        TypeDecoration::CartePerforee => "FINITION DE LA CARTE PERFORÉE",
        TypeDecoration::ImageFixe => "MINIATURE FIXE INTÉGRÉE",
        TypeDecoration::FullTheme => "HABILLAGE FULL THÈME",
        TypeDecoration::Aucune => "DÉCORATION MASQUÉE",
    };
    texte(
        toile,
        img,
        rep,
        lbl_sec,
        &theme.police_mono,
        8.0,
        700.0,
        x0,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;

    match decoration_active {
        TypeDecoration::Disque => {
            let z_g = Zone::new(x0, cy, w_btn, 22.0);
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                z_g,
                if glow_disque {
                    "LUEUR EN ROTATION : ON"
                } else {
                    "LUEUR EN ROTATION : OFF"
                },
                glow_disque,
                sur(z_g),
                true,
                8.5,
                densite,
            );
            geo.disque_glow = z_g;
            cy += 26.0;
            for st in StyleDisque::TOUS {
                let zr = Zone::new(x0, cy, w_btn, 22.0);
                let lib = if st == StyleDisque::AlbumAuto && !a_pochette_album {
                    "POCHETTE ALBUM (AUTO)"
                } else {
                    st.etiquette()
                };
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zr,
                    lib,
                    st == style_disque,
                    sur(zr),
                    true,
                    8.5,
                    densite,
                );
                geo.disque_styles.push((zr, st));
                cy += 26.0;
            }
        }
        TypeDecoration::Cassette => {
            for st in StyleCassette::TOUS {
                let zr = Zone::new(x0, cy, w_btn, 22.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zr,
                    st.etiquette(),
                    st == style_cassette,
                    sur(zr),
                    false,
                    9.0,
                    densite,
                );
                geo.cassette_styles.push((zr, st));
                cy += 26.0;
            }
        }
        TypeDecoration::LecteurVertical => {
            for st in StyleLecteurVertical::TOUS {
                let zr = Zone::new(x0, cy, w_btn, 22.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zr,
                    st.etiquette(),
                    st == style_lecteur,
                    sur(zr),
                    true,
                    8.6,
                    densite,
                );
                geo.lecteur_styles.push((zr, st));
                cy += 26.0;
            }
        }
        TypeDecoration::CartePerforee => {
            for st in StyleCartePerforee::TOUS {
                let zr = Zone::new(x0, cy, w_btn, 22.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zr,
                    st.etiquette(),
                    st == style_carte,
                    sur(zr),
                    true,
                    8.6,
                    densite,
                );
                geo.carte_styles.push((zr, st));
                cy += 26.0;
            }
        }
        TypeDecoration::ImageFixe => {
            texte(
                toile,
                img,
                rep,
                "Pochette carrée fixe intégrée au thème.",
                &theme.police_sans,
                9.0,
                400.0,
                x0,
                cy + 4.0,
                theme.texte_secondaire,
                densite,
            );
            cy += 26.0;
        }
        TypeDecoration::FullTheme => {
            texte(
                toile,
                img,
                rep,
                "Jaquette en fond & palette assortie à la piste.",
                &theme.police_sans,
                8.8,
                400.0,
                x0,
                cy + 4.0,
                theme.texte_secondaire,
                densite,
            );
            cy += 26.0;
        }
        TypeDecoration::Aucune => {
            texte(
                toile,
                img,
                rep,
                "Espace réalloué au corps / écran OLED.",
                &theme.police_sans,
                9.0,
                400.0,
                x0,
                cy + 4.0,
                theme.texte_secondaire,
                densite,
            );
            cy += 26.0;
        }
    }

    // 3. Décorations .binampdeco importées
    if nb_persos > 0 {
        cy += 2.0;
        texte(
            toile,
            img,
            rep,
            "MES DÉCORATIONS (.binampdeco)",
            &theme.police_mono,
            7.8,
            700.0,
            x0,
            cy,
            theme.texte_secondaire,
            densite,
        );
        cy += 14.0;
        for (idx, (_, fd)) in decos_utilisateur.iter().take(4).enumerate() {
            let zr = Zone::new(x0, cy, w_btn, 20.0);
            let actif = nom_deco_perso_actif == Some(fd.nom.as_str());
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                zr,
                &tronquer(&fd.nom, 26),
                actif,
                sur(zr),
                false,
                8.8,
                densite,
            );
            geo.deco_persos.push((zr, idx));
            cy += 24.0;
        }
    }

    // 4. Importer / Exporter .binampdeco
    cy += 4.0;
    let w_io = (w_btn - 6.0) * 0.5;
    geo.bouton_importer_deco = Zone::new(x0, cy, w_io, 24.0);
    geo.bouton_exporter_deco = Zone::new(x0 + w_io + 6.0, cy, w_io, 24.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer_deco,
        "IMPORTER .deco",
        false,
        sur(geo.bouton_importer_deco),
        true,
        8.2,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_exporter_deco,
        "EXPORTER .deco",
        false,
        sur(geo.bouton_exporter_deco),
        true,
        8.2,
        densite,
    );

    geo
}

fn cadre_menu(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre: [f32; 2],
    mw: f32,
    mh: f32,
    titre: &str,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> (Zone, Zone, f32) {
    let clair = theme.mode == ModeTheme::Clair;
    let w = mw.min((ecran.l - 20.0).max(180.0));
    let h = mh.min((ecran.h - 20.0).max(120.0));
    let bx = ancre[0].clamp(ecran.x + 10.0, (ecran.droite() - w - 10.0).max(ecran.x + 10.0));
    let by = ancre[1].clamp(ecran.y + 10.0, (ecran.bas() - h - 10.0).max(ecran.y + 10.0));
    let boite = Zone::new(bx, by, w, h);

    let _ = clair;
    ombre_portee_theme(img, rep, theme, boite);
    cadre_theme(img, rep, theme, boite, theme.surface, theme.bord_fort, 1.2, theme.rayon_panneau);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, Zone::new(boite.x, boite.y, boite.l, 2.0), theme.accent);
    }

    let ent = Zone::new(boite.x, boite.y + 2.0, boite.l, 26.0);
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
        titre,
        &theme.police_mono,
        9.0,
        700.0,
        ent.x + 10.0,
        ent.y + 7.5,
        theme.texte,
        densite,
    );
    let fermer = Zone::new(ent.droite() - 24.0, ent.y + 3.0, 20.0, 20.0);
    let s_fer = survol.is_some_and(|[px, py]| fermer.contient(px, py));
    bouton_texte(
        toile, img, rep, theme, fermer, "×", false, s_fer, true, 11.0, densite,
    );
    (boite, fermer, ent.bas() + 8.0)
}

#[allow(clippy::too_many_arguments)]
fn peindre_menu_forme_onde(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre: [f32; 2],
    mode_onde: ModeFormeOnde,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuContextuel {
    let mut geo = GeometrieMenuContextuel::default();
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let (boite, fermer, mut cy) = cadre_menu(
        toile,
        img,
        rep,
        theme,
        ecran,
        ancre,
        242.0,
        186.0,
        "[ BARRE DE NAVIGATION ]",
        survol,
        densite,
    );
    geo.boite = boite;
    geo.fermer = fermer;

    let ix = boite.x + 10.0;
    let il = boite.l - 20.0;
    let clair = theme.mode == ModeTheme::Clair;

    for &m in &ModeFormeOnde::TOUS {
        let zr = Zone::new(ix, cy, il, 25.0);
        let actif = m == mode_onde;
        if actif {
            rect(img, rep, zr, theme.accent.alpha(if clair { 0.16 } else { 0.24 }));
            rect(img, rep, Zone::new(zr.x, zr.y, 2.5, zr.h), theme.accent);
        } else if sur(zr) {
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
            zr.y + 6.5,
            if actif { theme.texte } else { theme.texte_secondaire },
            densite,
        );
        geo.modes_onde.push((zr, m));
        cy += 27.0;
    }

    geo
}

#[allow(clippy::too_many_arguments)]
fn peindre_menu_minutage(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre: [f32; 2],
    minutage_restant: bool,
    minutage_ms: bool,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuContextuel {
    let mut geo = GeometrieMenuContextuel::default();
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let (boite, fermer, mut cy) = cadre_menu(
        toile,
        img,
        rep,
        theme,
        ecran,
        ancre,
        228.0,
        134.0,
        "[ MINUTAGE · OPTIONS ]",
        survol,
        densite,
    );
    geo.boite = boite;
    geo.fermer = fermer;

    let ix = boite.x + 10.0;
    let il = boite.l - 20.0;

    let bw = (il - 6.0) * 0.5;
    geo.minutage_ecoule = Zone::new(ix, cy, bw, 24.0);
    geo.minutage_restant = Zone::new(ix + bw + 6.0, cy, bw, 24.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.minutage_ecoule,
        "ÉCOULÉ",
        !minutage_restant,
        sur(geo.minutage_ecoule),
        true,
        9.0,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.minutage_restant,
        "RESTANT",
        minutage_restant,
        sur(geo.minutage_restant),
        true,
        9.0,
        densite,
    );
    cy += 34.0;

    geo.minutage_ms = Zone::new(ix, cy, il, 26.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.minutage_ms,
        if minutage_ms {
            "MILLISECONDES : ON"
        } else {
            "MILLISECONDES : OFF"
        },
        minutage_ms,
        sur(geo.minutage_ms),
        true,
        9.0,
        densite,
    );

    geo
}

#[allow(clippy::too_many_arguments)]
fn peindre_menu_presets_eq(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    ancre: [f32; 2],
    defilement: &mut f32,
    saisie_nom: &str,
    champ_actif: bool,
    presets_perso: &[PresetEqPerso],
    nom_preset_actif: Option<&str>,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieMenuContextuel {
    let mut geo = GeometrieMenuContextuel::default();
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let clair = theme.mode == ModeTheme::Clair;
    let (boite, fermer, mut cy) = cadre_menu(
        toile,
        img,
        rep,
        theme,
        ecran,
        ancre,
        296.0,
        366.0,
        "[ PRÉRÉGLAGES ÉGALISEUR ]",
        survol,
        densite,
    );
    geo.boite = boite;
    geo.fermer = fermer;

    let ix = boite.x + 10.0;
    let il = boite.l - 20.0;

    // Zone scrollable : préréglages intégrés + préréglages utilisateur
    let h_sauv = 60.0;
    let h_liste = (boite.bas() - h_sauv - cy - 10.0).max(96.0);
    let z_liste = Zone::new(ix, cy, il, h_liste);
    geo.zone_liste = z_liste;
    cadre(img, rep, z_liste, theme.surface_ecran, theme.bord, 1.0);

    enum EntreeEq {
        Entete(&'static str),
        Integre(PrereglageEq),
        Perso(usize),
    }
    let mut items = Vec::with_capacity(PrereglageEq::TOUS.len() + presets_perso.len() + 2);
    items.push(EntreeEq::Entete("PRÉRÉGLAGES INTÉGRÉS"));
    for p in PrereglageEq::TOUS {
        items.push(EntreeEq::Integre(p));
    }
    items.push(EntreeEq::Entete("MES PRÉRÉGLAGES"));
    for i in 0..presets_perso.len() {
        items.push(EntreeEq::Perso(i));
    }

    let h_cat = 19.0_f32;
    let h_row = 24.0_f32;
    let hauteur_totale: f32 = items
        .iter()
        .map(|it| match it {
            EntreeEq::Entete(_) => h_cat,
            _ => h_row,
        })
        .sum::<f32>()
        + if presets_perso.is_empty() { 22.0 } else { 0.0 };

    let inner = z_liste.retrait(2.0);
    let max_scroll = (hauteur_totale - inner.h).max(0.0);
    *defilement = defilement.clamp(0.0, max_scroll);

    img.decouper(Some([
        (inner.x * densite).floor(),
        (inner.y * densite).floor(),
        (inner.l.max(0.0) * densite).ceil(),
        (inner.h.max(0.0) * densite).ceil(),
    ]));

    let w_contenu = if max_scroll > 1.0 { inner.l - 7.0 } else { inner.l };
    let mut y_cur = inner.y - *defilement;

    for it in &items {
        let h_it = match it {
            EntreeEq::Entete(_) => h_cat,
            _ => h_row,
        };
        let ry = y_cur;
        y_cur += h_it;
        if ry + h_it <= inner.y || ry >= inner.bas() {
            continue;
        }
        match *it {
            EntreeEq::Entete(titre) => {
                let zc = Zone::new(inner.x, ry, w_contenu, h_cat);
                rect(img, rep, zc, theme.surface_haute.alpha(0.75));
                texte(
                    toile,
                    img,
                    rep,
                    titre,
                    &theme.police_mono,
                    8.0,
                    700.0,
                    zc.x + 6.0,
                    zc.y + 4.5,
                    theme.texte_discret,
                    densite,
                );
            }
            EntreeEq::Integre(p) => {
                let zr = Zone::new(inner.x, ry, w_contenu, h_row);
                let actif = nom_preset_actif
                    .is_some_and(|n| n.eq_ignore_ascii_case(p.nom()));
                if actif {
                    rect(img, rep, zr, theme.accent.alpha(if clair { 0.16 } else { 0.24 }));
                    rect(img, rep, Zone::new(zr.x, zr.y, 2.5, zr.h), theme.accent);
                } else if sur(zr) && sur(z_liste) {
                    rect(img, rep, zr, theme.surface_haute);
                }
                texte(
                    toile,
                    img,
                    rep,
                    &p.nom().to_ascii_uppercase(),
                    &theme.police_mono,
                    9.5,
                    if actif { 700.0 } else { 500.0 },
                    zr.x + 8.0,
                    zr.y + 6.0,
                    if actif { theme.texte } else { theme.texte_secondaire },
                    densite,
                );
                geo.presets_integres.push((zr, p));
            }
            EntreeEq::Perso(idx) => {
                let zr = Zone::new(inner.x, ry, w_contenu, h_row);
                let z_sup = Zone::new(zr.droite() - 22.0, zr.y + 2.0, 20.0, zr.h - 4.0);
                let nom = &presets_perso[idx].nom;
                let actif = nom_preset_actif.is_some_and(|n| n == nom);
                if actif {
                    rect(img, rep, zr, theme.accent.alpha(if clair { 0.16 } else { 0.24 }));
                    rect(img, rep, Zone::new(zr.x, zr.y, 2.5, zr.h), theme.accent);
                } else if sur(zr) && sur(z_liste) {
                    rect(img, rep, zr, theme.surface_haute);
                }
                texte(
                    toile,
                    img,
                    rep,
                    &tronquer(nom, 26),
                    &theme.police_mono,
                    9.5,
                    if actif { 700.0 } else { 500.0 },
                    zr.x + 8.0,
                    zr.y + 6.0,
                    if actif { theme.texte } else { theme.texte_secondaire },
                    densite,
                );
                texte_centre(
                    toile,
                    img,
                    rep,
                    "×",
                    &theme.police_mono,
                    11.0,
                    700.0,
                    z_sup,
                    if sur(z_sup) && sur(z_liste) {
                        theme.accent
                    } else {
                        theme.texte_discret
                    },
                    densite,
                );
                geo.presets_perso.push((zr, z_sup, idx));
            }
        }
    }

    if presets_perso.is_empty() && y_cur < inner.bas() {
        texte(
            toile,
            img,
            rep,
            "Aucun préréglage enregistré",
            &theme.police_sans,
            10.5,
            500.0,
            inner.x + 8.0,
            y_cur + 4.0,
            theme.texte_discret,
            densite,
        );
    }

    if max_scroll > 1.0 {
        let sx = inner.droite() - 4.0;
        rect(img, rep, Zone::new(sx, inner.y, 3.0, inner.h), theme.grille);
        let ratio = (inner.h / hauteur_totale).clamp(0.18, 1.0);
        let ph = inner.h * ratio;
        let py = inner.y + (*defilement / max_scroll) * (inner.h - ph);
        rect(img, rep, Zone::new(sx, py, 3.0, ph), theme.accent);
    }

    img.decouper(None);

    // Zone d'enregistrement d'un préréglage utilisateur
    cy = z_liste.bas() + 10.0;
    texte(
        toile,
        img,
        rep,
        "[ ENREGISTRER LE RÉGLAGE ACTUEL ]",
        &theme.police_mono,
        8.5,
        700.0,
        ix,
        cy,
        theme.accent,
        densite,
    );
    cy += 15.0;

    let w_btn = 72.0;
    geo.champ_nom_preset = Zone::new(ix, cy, il - w_btn - 6.0, 26.0);
    geo.bouton_sauver_preset = Zone::new(geo.champ_nom_preset.droite() + 6.0, cy, w_btn, 26.0);

    cadre(
        img,
        rep,
        geo.champ_nom_preset,
        theme.surface_ecran,
        if champ_actif { theme.accent } else { theme.bord },
        1.0,
    );
    let txt_affiche = if saisie_nom.is_empty() && !champ_actif {
        "Nom du preset…"
    } else {
        saisie_nom
    };
    let w_t = texte(
        toile,
        img,
        rep,
        &tronquer(txt_affiche, 24),
        &theme.police_sans,
        11.5,
        500.0,
        geo.champ_nom_preset.x + 7.0,
        geo.champ_nom_preset.y + 5.5,
        if saisie_nom.is_empty() && !champ_actif {
            theme.texte_discret
        } else {
            theme.texte
        },
        densite,
    );
    if champ_actif {
        rect(
            img,
            rep,
            Zone::new(
                (geo.champ_nom_preset.x + 8.0 + w_t).min(geo.champ_nom_preset.droite() - 5.0),
                geo.champ_nom_preset.y + 5.0,
                2.0,
                16.0,
            ),
            theme.accent_vif,
        );
    }

    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_sauver_preset,
        "SAUVER",
        !saisie_nom.trim().is_empty(),
        sur(geo.bouton_sauver_preset),
        true,
        9.0,
        densite,
    );

    geo
}

pub fn clic_menu_contextuel(
    geo: &GeometrieMenuContextuel,
    menu: &MenuContextuel,
    x: f32,
    y: f32,
) -> ActionMenuContextuel {
    if geo.fermer.contient(x, y) || !geo.boite.contient(x, y) {
        return ActionMenuContextuel::Fermer;
    }
    match menu {
        MenuContextuel::Aucun => ActionMenuContextuel::Aucune,
        MenuContextuel::Disque { .. } | MenuContextuel::Cassette { .. } => {
            for &(zt, td) in &geo.deco_types {
                if zt.contient(x, y) {
                    return ActionMenuContextuel::ChoisirDecoration(td);
                }
            }
            if geo.disque_glow.contient(x, y) {
                return ActionMenuContextuel::BasculerGlowDisque;
            }
            for &(zr, st) in &geo.disque_styles {
                if zr.contient(x, y) {
                    return ActionMenuContextuel::ChoisirStyleDisque(st);
                }
            }
            for &(zr, st) in &geo.cassette_styles {
                if zr.contient(x, y) {
                    return ActionMenuContextuel::ChoisirStyleCassette(st);
                }
            }
            for &(zr, st) in &geo.lecteur_styles {
                if zr.contient(x, y) {
                    return ActionMenuContextuel::ChoisirStyleLecteur(st);
                }
            }
            for &(zr, st) in &geo.carte_styles {
                if zr.contient(x, y) {
                    return ActionMenuContextuel::ChoisirStyleCarte(st);
                }
            }
            for &(zr, idx) in &geo.deco_persos {
                if zr.contient(x, y) {
                    return ActionMenuContextuel::AppliquerDecoPerso(idx);
                }
            }
            if geo.bouton_importer_deco.contient(x, y) {
                return ActionMenuContextuel::ImporterDeco;
            }
            if geo.bouton_exporter_deco.contient(x, y) {
                return ActionMenuContextuel::ExporterDeco;
            }
            ActionMenuContextuel::Aucune
        }
        MenuContextuel::FormeOnde { .. } => {
            for &(zr, m) in &geo.modes_onde {
                if zr.contient(x, y) {
                    return ActionMenuContextuel::ChoisirModeOnde(m);
                }
            }
            ActionMenuContextuel::Aucune
        }
        MenuContextuel::Minutage { .. } => {
            if geo.minutage_ecoule.contient(x, y) {
                return ActionMenuContextuel::DefinirMinutageRestant(false);
            }
            if geo.minutage_restant.contient(x, y) {
                return ActionMenuContextuel::DefinirMinutageRestant(true);
            }
            if geo.minutage_ms.contient(x, y) {
                return ActionMenuContextuel::BasculerMinutageMs;
            }
            ActionMenuContextuel::Aucune
        }
        MenuContextuel::PresetsEq { .. } => {
            if geo.champ_nom_preset.contient(x, y) {
                return ActionMenuContextuel::ActiverChampPresetEq;
            }
            if geo.bouton_sauver_preset.contient(x, y) {
                return ActionMenuContextuel::SauverPresetEqPerso;
            }
            if geo.zone_liste.contient(x, y) {
                for &(zr, z_sup, idx) in &geo.presets_perso {
                    if z_sup.contient(x, y) {
                        return ActionMenuContextuel::SupprimerPresetEqPerso(idx);
                    }
                    if zr.contient(x, y) {
                        return ActionMenuContextuel::ChargerPresetEqPerso(idx);
                    }
                }
                for &(zr, p) in &geo.presets_integres {
                    if zr.contient(x, y) {
                        return ActionMenuContextuel::ChargerPresetEqIntegre(p);
                    }
                }
            }
            ActionMenuContextuel::Aucune
        }
        MenuContextuel::PanneauDock { .. } | MenuContextuel::MenuApp { .. } => {
            for (zr, act) in &geo.dock_actions {
                if zr.contient(x, y) {
                    return act.clone();
                }
            }
            ActionMenuContextuel::Aucune
        }
    }
}
