//! Panneau Paramètres organisé en quatre onglets épurés avec icônes vectorielles :
//! 1. **Thèmes** : Catalogue unifié sans doublon (intégrés, packs installés, paquets ZIP v3),
//!    import et sous-modale dédiée de gestion des thèmes installés.
//! 2. **Apparence** : Climat sombre/clair, Lueur/Texture papier, Couleur d'accent, Budget graphique,
//!    Décoration de platine et Visualisation.
//! 3. **Contrôles & MIDI** : Raccourcis éditables (Clavier, Souris + boutons spéciaux, MIDI)
//!    et assignations continues MIDI (Volume, Balance/Pan, Vitesse, Rack FX) avec mode Apprentissage.
//! 4. **Système** : Playlist au démarrage, Décorations de fenêtre, Réseau & Mises à jour.

use crate::assignations::{ActionRaccourci, CibleApprentissage, CibleContinueMidi};
use crate::maj::{EtatMiseAJour, VERSION_COURANTE};
use crate::midi::EtatMidi;
use crate::reglages::{
    tsl_vers_rvb, DeclencheurDeco, EntreeThemeInstalle, ReglagesBinamp, SourceTheme,
};
use binamp_visuel::{
    bouton_texte, cadre, cadre_theme, entete_modale, ligne, lueur_rect, ombre_portee_theme,
    peindre_corps_bouton_hifi, rect, rect_theme, texte, texte_centre, tronquer, BudgetGraphique,
    FichierDeco, FichierVisu, ModeTheme, StyleCassette, StyleDisque, StyleLecteurVertical,
    StyleTheme, ThemeBinamp, TypeDecoration, Zone,
};
use std::path::PathBuf;
use toile::{Couleur, Disque, Image, Melange, Toile};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OngletParametres {
    #[default]
    Themes,
    Apparence,
    ControlesMidi,
    Systeme,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SousVueControles {
    #[default]
    Raccourcis,
    MidiContinu,
}

/// État visuel persistant du panneau Paramètres (onglet, défilements, catalogue unifié des thèmes).
#[derive(Clone, Debug, Default)]
pub struct EtatUiParametres {
    pub onglet: OngletParametres,
    pub sous_vue: SousVueControles,
    pub defilement_themes: f32,
    pub defilement_modale_themes: f32,
    pub modale_themes_ouverte: bool,
    pub defilement_controles: f32,
    pub apprentissage: Option<CibleApprentissage>,
    pub catalogue_themes: Vec<EntreeThemeInstalle>,
    pub decos_utilisateur: Vec<(PathBuf, FichierDeco)>,
    pub visus_utilisateur: Vec<(PathBuf, FichierVisu)>,
}

/// Géométrie interactive de la sous-modale dédiée « Gestion des thèmes installés ».
#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleThemes {
    pub boite: Zone,
    pub bouton_fermer: Zone,
    pub bouton_fermer_bas: Zone,
    pub bouton_importer: Zone,
    pub bouton_actualiser: Zone,
    pub zone_liste: Zone,
    pub hauteur_totale: f32,
    pub lignes_appliquer: Vec<(Zone, usize)>,
    pub lignes_retirer: Vec<(Zone, usize)>,
}

#[derive(Clone, Debug, Default)]
pub struct GeometrieParametres {
    pub onglets: [(Zone, OngletParametres); 4],
    // Onglet Thèmes (dédié, sans doublon)
    pub zone_liste_themes: Zone,
    pub hauteur_totale_themes: f32,
    pub cartes_themes: Vec<(Zone, usize)>,
    pub bouton_importer_theme: Zone,
    pub bouton_gerer_themes: Zone,
    // Onglet Apparence
    pub bouton_aller_themes: Zone,
    pub boutons_mode: [(Zone, ModeTheme); 2],
    pub barre_budget: Zone,
    pub pastilles_accent: Vec<(Zone, usize)>,
    pub barre_teinte: Zone,
    pub bouton_glow_off: Zone,
    pub barre_glow: Zone,
    // Réglages spécifiques au thème Papier
    pub barre_grain_papier: Zone,
    // Décoration indépendante (.binampdeco) + finitions
    pub boutons_deco: [(Zone, TypeDecoration); 3],
    pub bouton_importer_deco: Zone,
    pub bouton_exporter_deco: Zone,
    pub boutons_style_cassette: [(Zone, StyleCassette); 3],
    pub boutons_style_lecteur: [(Zone, StyleLecteurVertical); 3],
    pub boutons_style_disque: Vec<(Zone, StyleDisque)>,
    pub bouton_glow_disque: Zone,
    // Visualisations (.binampvisu)
    pub bouton_importer_visu: Zone,
    pub bouton_exporter_visu: Zone,
    // Onglet Contrôles & MIDI
    pub bouton_scanner_midi: Zone,
    pub boutons_sous_vue: [(Zone, SousVueControles); 2],
    pub zone_liste_controles: Zone,
    pub hauteur_totale_controles: f32,
    pub boutons_apprendre_action: Vec<(Zone, ActionRaccourci)>,
    pub boutons_effacer_action: Vec<(Zone, ActionRaccourci)>,
    pub boutons_apprendre_continu: Vec<(Zone, CibleContinueMidi)>,
    pub boutons_effacer_continu: Vec<(Zone, CibleContinueMidi)>,
    pub bouton_raz_controles: Zone,
    // Onglet Système
    pub boutons_playlist_demarrage: [(Zone, bool); 2],
    pub boutons_masquer_deco: [(Zone, bool); 2],
    pub boutons_declencheur_deco: [(Zone, DeclencheurDeco); 3],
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
#[allow(dead_code)]
enum IconeParam {
    Classique,
    Papier,
    Hifi,
    ClavierMidi,
    Systeme,
    Importer,
    Exporter,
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
        IconeParam::Hifi => {
            cadre(
                img,
                rep,
                Zone::new(cx - 5.8, cy - 4.2, 11.6, 8.4),
                Couleur::TRANSPARENT,
                encre,
                1.1,
            );
            img.disque(
                Disque::plein([cx - 2.4, cy + 0.3], 2.0, Couleur::TRANSPARENT, rep)
                    .lisere(encre, 1.0, 0.0, 0.0, 0.0),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([cx + 2.4, cy + 0.3], 2.0, Couleur::TRANSPARENT, rep)
                    .lisere(encre, 1.0, 0.0, 0.0, 0.0),
                Melange::Normal,
            );
        }
        IconeParam::Papier => {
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
        IconeParam::ClavierMidi => {
            // Petit clavier / potard MIDI
            cadre(
                img,
                rep,
                Zone::new(cx - 5.2, cy - 3.6, 10.4, 7.2),
                Couleur::TRANSPARENT,
                encre,
                1.1,
            );
            for dx in [-2.2_f32, 0.4, 3.0] {
                ligne(img, rep, cx + dx, cy - 3.6, cx + dx, cy + 0.5, encre, 1.4);
            }
        }
        IconeParam::Systeme => {
            for k in 0..6 {
                let a = (k as f32) * (std::f32::consts::TAU / 6.0);
                ligne(
                    img,
                    rep,
                    cx + 2.2 * a.cos(),
                    cy + 2.2 * a.sin(),
                    cx + 4.7 * a.cos(),
                    cy + 4.7 * a.sin(),
                    encre,
                    1.2,
                );
            }
            img.disque(Disque::plein([cx, cy], 2.9, encre, rep), Melange::Normal);
            img.disque(Disque::plein([cx, cy], 1.3, fond_bouton, rep), Melange::Normal);
        }
        IconeParam::Importer => {
            // Flèche vers le bas dans un plateau
            ligne(img, rep, cx, cy - 4.4, cx, cy + 1.6, encre, 1.3);
            ligne(img, rep, cx - 2.8, cy - 0.8, cx, cy + 2.0, encre, 1.2);
            ligne(img, rep, cx + 2.8, cy - 0.8, cx, cy + 2.0, encre, 1.2);
            ligne(img, rep, cx - 4.2, cy + 4.2, cx + 4.2, cy + 4.2, encre, 1.3);
        }
        IconeParam::Exporter => {
            // Flèche sortante vers le haut + plateau
            ligne(img, rep, cx, cy + 1.6, cx, cy - 4.2, encre, 1.3);
            ligne(img, rep, cx - 2.8, cy - 1.6, cx, cy - 4.4, encre, 1.2);
            ligne(img, rep, cx + 2.8, cy - 1.6, cx, cy - 4.4, encre, 1.2);
            ligne(img, rep, cx - 4.2, cy + 4.2, cx + 4.2, cy + 4.2, encre, 1.3);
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
            let d = 1.2;
            let c = 3.6;
            rect(img, rep, Zone::new(cx - c - d * 0.5, cy - c - d * 0.5, c, c), encre);
            rect(img, rep, Zone::new(cx + d * 0.5, cy - c - d * 0.5, c, c), encre);
            rect(img, rep, Zone::new(cx - c - d * 0.5, cy + d * 0.5, c, c), encre);
            rect(img, rep, Zone::new(cx + d * 0.5, cy + d * 0.5, c, c), encre);
        }
        IconeParam::HorsLigne => {
            peindre_cercle_contour(img, rep, cx, cy, 4.6, encre, 1.2);
            ligne(img, rep, cx - 3.6, cy + 3.6, cx + 3.6, cy - 3.6, encre, 1.4);
        }
        IconeParam::Reseau => {
            peindre_cercle_contour(img, rep, cx, cy, 4.8, encre, 1.1);
            ligne(img, rep, cx - 4.6, cy, cx + 4.6, cy, encre, 1.0);
            ligne(img, rep, cx, cy - 4.6, cx, cy + 4.6, encre, 1.0);
        }
        IconeParam::AutoMaj => {
            peindre_arc(img, rep, cx, cy, 4.3, -2.3, 2.1, encre, 1.2);
            ligne(img, rep, cx + 1.6, cy - 4.2, cx + 4.4, cy - 2.6, encre, 1.2);
            ligne(img, rep, cx + 4.4, cy - 2.6, cx + 1.9, cy - 1.0, encre, 1.2);
        }
        IconeParam::Ignorer => {
            ligne(img, rep, cx - 3.4, cy - 3.4, cx + 3.4, cy + 3.4, encre, 1.3);
            ligne(img, rep, cx + 3.4, cy - 3.4, cx - 3.4, cy + 3.4, encre, 1.3);
        }
        IconeParam::Verifier => {
            peindre_cercle_contour(img, rep, cx - 1.0, cy - 1.0, 3.3, encre, 1.2);
            ligne(img, rep, cx + 1.5, cy + 1.5, cx + 4.6, cy + 4.6, encre, 1.4);
        }
        IconeParam::Telecharger => {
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

/// Bouton sobre à icône vectorielle.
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
    let (fond, encre, c_icone) = if theme.style == StyleTheme::Hifi {
        peindre_corps_bouton_hifi(img, rep, theme, z, actif && active_inter, survol && active_inter, false);
        let encre_h = if !active_inter {
            theme.texte_discret
        } else if actif {
            theme.accent
        } else {
            theme.texte
        };
        let c_ic_h = if !active_inter {
            theme.texte_discret
        } else if actif || survol {
            theme.accent
        } else {
            theme.texte_secondaire
        };
        (theme.bouton_fond, encre_h, c_ic_h)
    } else {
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
        (fond, encre, c_icone)
    };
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
        if theme.style == StyleTheme::Papier {
            taille_txt + 0.5
        } else {
            taille_txt
        },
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
    ui: &mut EtatUiParametres,
    etat_maj: &EtatMiseAJour,
    etat_midi: &EtatMidi,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieParametres {
    let mut geo = GeometrieParametres::default();
    let inner = z.retrait(14.0);
    if inner.l < 180.0 || inner.h < 160.0 {
        return geo;
    }

    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let mut cy = inner.y;

    /* ——— BARRE DE 4 ONGLETS EN TÊTE ——— */
    let gap_ong = 5.0;
    let w_ong = ((inner.l - 3.0 * gap_ong) / 4.0).floor();
    let w_ong_der = (inner.l - 3.0 * gap_ong - 3.0 * w_ong).max(64.0);
    let onglets = [
        (OngletParametres::Themes, IconeParam::Hifi, "THÈMES"),
        (OngletParametres::Apparence, IconeParam::Papier, "APPARENCE"),
        (
            OngletParametres::ControlesMidi,
            IconeParam::ClavierMidi,
            "CONTRÔLES",
        ),
        (OngletParametres::Systeme, IconeParam::Systeme, "SYSTÈME"),
    ];
    for (i, (ong, ic, lbl)) in onglets.into_iter().enumerate() {
        let w_cur = if i == 3 { w_ong_der } else { w_ong };
        let zo = Zone::new(inner.x + i as f32 * (w_ong + gap_ong), cy, w_cur, 26.0);
        bouton_icone_sobre(
            toile,
            img,
            rep,
            theme,
            zo,
            ic,
            lbl,
            ui.onglet == ong,
            sur(zo),
            true,
            8.1,
            densite,
        );
        geo.onglets[i] = (zo, ong);
    }
    cy += 34.0;
    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 12.0;

    let zone_contenu = Zone::new(inner.x, cy, inner.l, (inner.bas() - cy).max(40.0));
    match ui.onglet {
        OngletParametres::Themes => {
            peindre_onglet_themes(
                toile,
                img,
                rep,
                theme,
                zone_contenu,
                reglages,
                ui,
                survol,
                densite,
                &mut geo,
            );
        }
        OngletParametres::Apparence => {
            peindre_onglet_apparence(
                toile,
                img,
                rep,
                theme,
                zone_contenu,
                reglages,
                ui,
                survol,
                densite,
                &mut geo,
            );
        }
        OngletParametres::ControlesMidi => {
            peindre_onglet_controles(
                toile,
                img,
                rep,
                theme,
                zone_contenu,
                reglages,
                ui,
                etat_midi,
                survol,
                densite,
                &mut geo,
            );
        }
        OngletParametres::Systeme => {
            peindre_onglet_systeme(
                toile,
                img,
                rep,
                theme,
                zone_contenu,
                reglages,
                etat_maj,
                survol,
                densite,
                &mut geo,
            );
        }
    }

    geo
}

/// Peint un aperçu miniature à 4 pastilles chromatiques représentatives d'un thème.
fn peindre_apercu_palette_theme(
    img: &mut Image,
    rep: u32,
    theme_ui: &ThemeBinamp,
    z: Zone,
    entree: &EntreeThemeInstalle,
) {
    let pal = match entree.fichier.mode_defaut {
        ModeTheme::Sombre => &entree.fichier.sombre,
        ModeTheme::Clair => &entree.fichier.clair,
    };
    let (acc_s, acc_c) = entree.fichier.accent_defaut_rvb();
    let acc = match entree.fichier.mode_defaut {
        ModeTheme::Sombre => Couleur([acc_s[0], acc_s[1], acc_s[2], 255]),
        ModeTheme::Clair => Couleur([acc_c[0], acc_c[1], acc_c[2], 255]),
    };
    let c_fond = Couleur::hex(&pal.fond);
    let c_surf = Couleur::hex(&pal.surface_haute);
    let c_txt = Couleur::hex(&pal.texte);

    cadre_theme(
        img,
        rep,
        theme_ui,
        z,
        c_fond,
        theme_ui.bord_fort,
        1.0,
        theme_ui.rayon_bouton.min(4.0),
    );
    let iz = z.retrait(3.0);
    let h_haut = (iz.h * 0.56).floor();
    rect(img, rep, Zone::new(iz.x, iz.y, iz.l, h_haut), c_surf);
    let y_bas = iz.y + h_haut + 2.0;
    let h_bas = (iz.bas() - y_bas).max(3.0);
    let w_acc = (iz.l * 0.62).floor();
    rect(img, rep, Zone::new(iz.x, y_bas, w_acc, h_bas), acc);
    rect(
        img,
        rep,
        Zone::new(iz.x + w_acc + 2.0, y_bas, (iz.l - w_acc - 2.0).max(2.0), h_bas),
        c_txt,
    );
}

/* ——— ONGLET 1 : THÈMES (CATALOGUE UNIFIÉ SANS DOUBLON + GESTION) ——— */

#[allow(clippy::too_many_arguments)]
fn peindre_onglet_themes(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    inner: Zone,
    reglages: &ReglagesBinamp,
    ui: &mut EtatUiParametres,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometrieParametres,
) {
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let mut cy = inner.y;

    // En-tête : titre + nombre de thèmes installés
    let nb = ui.catalogue_themes.len();
    texte(
        toile,
        img,
        rep,
        &format!("THÈMES INSTALLÉS · {nb}"),
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    let nom_actif = reglages
        .theme_perso
        .as_ref()
        .map(|p| p.nom.as_str())
        .unwrap_or_else(|| reglages.style_theme.nom());
    texte(
        toile,
        img,
        rep,
        &format!("Actif : {}", tronquer(nom_actif, 24)),
        &theme.police_sans,
        9.0,
        600.0,
        inner.x + 160.0,
        cy,
        theme.texte_secondaire,
        densite,
    );
    cy += 18.0;

    // Barre d'actions dédiée : Importer + Gérer les thèmes installés (sous-modale)
    let gap = 8.0;
    let w_g = ((inner.l - gap) * 0.50).floor();
    let w_d = (inner.l - gap - w_g).max(90.0);
    geo.bouton_importer_theme = Zone::new(inner.x, cy, w_g, 26.0);
    geo.bouton_gerer_themes = Zone::new(inner.x + w_g + gap, cy, w_d, 26.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer_theme,
        IconeParam::Importer,
        "IMPORTER .BINAMPTHEME",
        false,
        sur(geo.bouton_importer_theme),
        true,
        8.2,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_gerer_themes,
        IconeParam::Liste,
        "GÉRER LES THÈMES…",
        ui.modale_themes_ouverte,
        sur(geo.bouton_gerer_themes),
        true,
        8.2,
        densite,
    );
    cy += 34.0;

    // Pied réservé pour la mention Binamp Ardoise
    let h_pied = 26.0;
    let z_liste = Zone::new(
        inner.x,
        cy,
        inner.l,
        (inner.bas() - cy - h_pied - 6.0).max(80.0),
    );
    geo.zone_liste_themes = z_liste;

    let h_carte = 54.0;
    let ecart = 6.0;
    let total_h = if ui.catalogue_themes.is_empty() {
        0.0
    } else {
        ui.catalogue_themes.len() as f32 * (h_carte + ecart) - ecart
    };
    geo.hauteur_totale_themes = total_h;
    let max_defil = (total_h - z_liste.h).max(0.0);
    ui.defilement_themes = ui.defilement_themes.clamp(0.0, max_defil);

    img.decouper(Some([z_liste.x, z_liste.y, z_liste.l, z_liste.h]));
    for (idx, entree) in ui.catalogue_themes.iter().enumerate() {
        let y_c = z_liste.y + idx as f32 * (h_carte + ecart) - ui.defilement_themes;
        if y_c + h_carte < z_liste.y - 2.0 || y_c > z_liste.bas() + 2.0 {
            continue;
        }
        let zc = Zone::new(z_liste.x, y_c, z_liste.l, h_carte);
        let actif = entree.est_actif(reglages);
        let surv_c = survol.is_some_and(|[px, py]| z_liste.contient(px, py) && zc.contient(px, py));
        let fond_c = if actif {
            theme.accent_sombre_fond
        } else if surv_c {
            theme.surface_haute
        } else {
            theme.surface_ecran
        };
        let bord_c = if actif || surv_c {
            theme.accent
        } else {
            theme.bord
        };
        cadre_theme(
            img,
            rep,
            theme,
            zc,
            fond_c,
            bord_c,
            if actif { 1.4 } else { 1.0 },
            theme.rayon_bouton,
        );

        // Aperçu miniature 4 pastilles à gauche
        let z_ap = Zone::new(zc.x + 8.0, zc.y + 9.0, 38.0, 36.0);
        peindre_apercu_palette_theme(img, rep, theme, z_ap, entree);

        // Texte central : nom + badge + description courte
        let x_txt = z_ap.droite() + 10.0;
        let w_etat = 74.0;
        let max_txt = (zc.droite() - x_txt - w_etat - 14.0).max(80.0);
        let nom_aff = tronquer(&entree.fichier.nom, (max_txt / 6.8).max(12.0) as usize);
        texte(
            toile,
            img,
            rep,
            &nom_aff,
            &theme.police_sans,
            11.0,
            700.0,
            x_txt,
            zc.y + 8.0,
            if actif { theme.accent } else { theme.texte },
            densite,
        );

        // Badge d'origine discret sur la même ligne
        let badge = entree.badge();
        let x_badge = (x_txt + nom_aff.chars().count() as f32 * 6.4 + 10.0)
            .min(zc.droite() - w_etat - 96.0)
            .max(x_txt + 60.0);
        let z_badge = Zone::new(x_badge, zc.y + 8.0, (badge.chars().count() as f32 * 5.6 + 10.0).min(88.0), 15.0);
        cadre_theme(
            img,
            rep,
            theme,
            z_badge,
            theme.surface,
            theme.bord,
            1.0,
            theme.rayon_bouton.min(3.0),
        );
        texte_centre(
            toile,
            img,
            rep,
            badge,
            &theme.police_mono,
            7.4,
            700.0,
            z_badge,
            theme.texte_secondaire,
            densite,
        );

        let desc_brut = if entree.fichier.description.is_empty() {
            "Thème personnalisé .binamptheme"
        } else {
            entree.fichier.description.as_str()
        };
        let desc = tronquer(desc_brut, (max_txt / 5.4).max(18.0) as usize);
        texte(
            toile,
            img,
            rep,
            &desc,
            &theme.police_sans,
            9.2,
            400.0,
            x_txt,
            zc.y + 28.0,
            theme.texte_secondaire,
            densite,
        );

        // Pastille état à droite
        let z_btn = Zone::new(zc.droite() - w_etat - 8.0, zc.y + 15.0, w_etat, 24.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            z_btn,
            if actif { "ACTIF" } else { "APPLIQUER" },
            actif,
            surv_c,
            true,
            8.0,
            densite,
        );

        geo.cartes_themes.push((zc, idx));
    }
    img.decouper(None);

    // Note discrète sur le futur module créateur Binamp Ardoise
    let y_pied = inner.bas() - h_pied + 4.0;
    ligne(img, rep, inner.x, y_pied - 4.0, inner.droite(), y_pied - 4.0, theme.bord, 1.0);
    texte(
        toile,
        img,
        rep,
        "Binamp Ardoise (éditeur et exporteur visuel de thèmes) — futur module optionnel à l'installation.",
        &theme.police_sans,
        8.8,
        500.0,
        inner.x,
        y_pied + 2.0,
        theme.texte_discret,
        densite,
    );
}

/// Peint la sous-modale dédiée de gestion des thèmes installés (liste stylisée, import, retrait).
#[allow(clippy::too_many_arguments)]
pub fn peindre_modale_gestion_themes(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    reglages: &ReglagesBinamp,
    ui: &mut EtatUiParametres,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleThemes {
    let mut geo = GeometrieModaleThemes::default();
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    // Voile de fond pour détacher la sous-modale
    let clair = theme.mode == ModeTheme::Clair;
    rect(
        img,
        rep,
        ecran,
        Couleur([0, 0, 0, if clair { 96 } else { 156 }]),
    );

    let mw = (ecran.l - 48.0).clamp(360.0, 560.0);
    let mh = (ecran.h - 48.0).clamp(300.0, 470.0);
    let boite = Zone::new(
        ecran.x + (ecran.l - mw) * 0.5,
        ecran.y + (ecran.h - mh) * 0.5,
        mw,
        mh,
    );
    geo.boite = boite;

    ombre_portee_theme(img, rep, theme, boite);
    cadre_theme(
        img,
        rep,
        theme,
        boite,
        theme.surface,
        theme.accent,
        1.4,
        theme.rayon_panneau,
    );

    let z_ent = Zone::new(boite.x, boite.y, boite.l, 32.0);
    geo.bouton_fermer = entete_modale(
        toile,
        img,
        rep,
        theme,
        z_ent,
        "05T",
        "[ GESTION DES THÈMES INSTALLÉS ]",
        survol,
        densite,
    );

    let inner = Zone::new(
        boite.x + 14.0,
        z_ent.bas() + 10.0,
        boite.l - 28.0,
        boite.bas() - z_ent.bas() - 22.0,
    );
    let mut cy = inner.y;

    // Barre supérieure : Importer + Actualiser + compteur
    let w_imp = 196.0_f32.min(inner.l * 0.52);
    let w_act = 104.0;
    geo.bouton_importer = Zone::new(inner.x, cy, w_imp, 26.0);
    geo.bouton_actualiser = Zone::new(inner.x + w_imp + 8.0, cy, w_act, 26.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer,
        IconeParam::Importer,
        "IMPORTER UN THÈME",
        false,
        sur(geo.bouton_importer),
        true,
        8.2,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_actualiser,
        "ACTUALISER",
        false,
        sur(geo.bouton_actualiser),
        true,
        8.2,
        densite,
    );
    let nb_tot = ui.catalogue_themes.len();
    let nb_user = ui
        .catalogue_themes
        .iter()
        .filter(|e| e.source == SourceTheme::Utilisateur)
        .count();
    texte(
        toile,
        img,
        rep,
        &format!("{nb_tot} installés · {nb_user} importé(s)"),
        &theme.police_mono,
        8.2,
        600.0,
        geo.bouton_actualiser.droite() + 12.0,
        cy + 7.0,
        theme.texte_secondaire,
        densite,
    );
    cy += 34.0;

    // Zone liste scrollable
    let h_pied = 36.0;
    let z_liste = Zone::new(
        inner.x,
        cy,
        inner.l,
        (inner.bas() - cy - h_pied - 6.0).max(100.0),
    );
    geo.zone_liste = z_liste;
    cadre_theme(
        img,
        rep,
        theme,
        z_liste,
        theme.surface_ecran,
        theme.bord,
        1.0,
        theme.rayon_bouton,
    );

    let pad = 6.0;
    let z_int = z_liste.retrait(pad);
    let h_ligne = 58.0;
    let ecart = 6.0;
    let total_h = if ui.catalogue_themes.is_empty() {
        0.0
    } else {
        ui.catalogue_themes.len() as f32 * (h_ligne + ecart) - ecart
    };
    geo.hauteur_totale = total_h;
    let max_defil = (total_h - z_int.h).max(0.0);
    ui.defilement_modale_themes = ui.defilement_modale_themes.clamp(0.0, max_defil);

    img.decouper(Some([z_int.x, z_int.y, z_int.l, z_int.h]));
    for (idx, entree) in ui.catalogue_themes.iter().enumerate() {
        let yl = z_int.y + idx as f32 * (h_ligne + ecart) - ui.defilement_modale_themes;
        if yl + h_ligne < z_int.y - 2.0 || yl > z_int.bas() + 2.0 {
            continue;
        }
        let zl = Zone::new(z_int.x, yl, z_int.l, h_ligne);
        let actif = entree.est_actif(reglages);
        let surv_l = survol.is_some_and(|[px, py]| z_int.contient(px, py) && zl.contient(px, py));
        cadre_theme(
            img,
            rep,
            theme,
            zl,
            if actif {
                theme.accent_sombre_fond
            } else if surv_l {
                theme.surface_haute
            } else {
                theme.surface
            },
            if actif { theme.accent } else { theme.bord },
            if actif { 1.3 } else { 1.0 },
            theme.rayon_bouton,
        );

        let z_ap = Zone::new(zl.x + 8.0, zl.y + 10.0, 40.0, 38.0);
        peindre_apercu_palette_theme(img, rep, theme, z_ap, entree);

        let peut_ret = entree.peut_retirer();
        let w_app = 74.0;
        let w_ret = if peut_ret { 64.0 } else { 0.0 };
        let w_actions = w_app + if peut_ret { w_ret + 6.0 } else { 0.0 };

        let x_txt = z_ap.droite() + 10.0;
        let max_txt = (zl.droite() - x_txt - w_actions - 16.0).max(80.0);
        let titre = format!(
            "{}  [{}]",
            tronquer(&entree.fichier.nom, 22),
            entree.badge()
        );
        texte(
            toile,
            img,
            rep,
            &tronquer(&titre, (max_txt / 5.8).max(16.0) as usize),
            &theme.police_sans,
            10.5,
            700.0,
            x_txt,
            zl.y + 8.0,
            if actif { theme.accent } else { theme.texte },
            densite,
        );
        let auteur = if entree.fichier.auteur.is_empty() {
            "Auteur inconnu"
        } else {
            entree.fichier.auteur.as_str()
        };
        let sous_titre = format!(
            "{} · {}",
            auteur,
            if entree.fichier.description.is_empty() {
                "Thème .binamptheme"
            } else {
                entree.fichier.description.as_str()
            }
        );
        texte(
            toile,
            img,
            rep,
            &tronquer(&sous_titre, (max_txt / 5.2).max(20.0) as usize),
            &theme.police_sans,
            9.0,
            400.0,
            x_txt,
            zl.y + 27.0,
            theme.texte_secondaire,
            densite,
        );

        let x_app = zl.droite() - w_actions - 8.0;
        let z_app = Zone::new(x_app, zl.y + 17.0, w_app, 24.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            z_app,
            if actif { "ACTIF" } else { "APPLIQUER" },
            actif,
            survol.is_some_and(|[px, py]| z_int.contient(px, py) && z_app.contient(px, py)),
            true,
            8.0,
            densite,
        );
        geo.lignes_appliquer.push((z_app, idx));

        if peut_ret {
            let z_ret = Zone::new(z_app.droite() + 6.0, zl.y + 17.0, w_ret, 24.0);
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                z_ret,
                "RETIRER",
                false,
                survol.is_some_and(|[px, py]| z_int.contient(px, py) && z_ret.contient(px, py)),
                true,
                7.8,
                densite,
            );
            geo.lignes_retirer.push((z_ret, idx));
        }
    }
    img.decouper(None);

    // Pied de modale : Binamp Ardoise + bouton Fermer
    let y_pied = inner.bas() - 28.0;
    texte(
        toile,
        img,
        rep,
        "Binamp Ardoise (éditeur & export de thèmes) — futur module optionnel.",
        &theme.police_sans,
        8.8,
        500.0,
        inner.x,
        y_pied + 7.0,
        theme.texte_discret,
        densite,
    );
    geo.bouton_fermer_bas = Zone::new(inner.droite() - 88.0, y_pied, 88.0, 26.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_fermer_bas,
        "FERMER",
        false,
        sur(geo.bouton_fermer_bas),
        true,
        8.4,
        densite,
    );

    geo
}

/* ——— ONGLET 2 : APPARENCE (RÉGLAGES DU THÈME ACTIF, DÉCORATION, VISU) ——— */

#[allow(clippy::too_many_arguments)]
fn peindre_onglet_apparence(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    inner: Zone,
    reglages: &ReglagesBinamp,
    _ui: &EtatUiParametres,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometrieParametres,
) {
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let mut cy = inner.y;
    let gap = 8.0;
    let w_g = ((inner.l - gap) * 0.50).floor();
    let w_d = (inner.l - gap - w_g).max(80.0);
    let x_d = inner.x + w_g + gap;

    // 1. Rappel discret du thème actif + accès direct à l'onglet dédié Thèmes (zéro doublon)
    let nom_actif = reglages
        .theme_perso
        .as_ref()
        .map(|p| p.nom.as_str())
        .unwrap_or_else(|| reglages.style_theme.nom());
    let z_rappel = Zone::new(inner.x, cy, inner.l, 26.0);
    cadre_theme(
        img,
        rep,
        theme,
        z_rappel,
        theme.surface_ecran,
        theme.bord,
        1.0,
        theme.rayon_bouton,
    );
    texte(
        toile,
        img,
        rep,
        &format!("THÈME ACTIF : {}", tronquer(&nom_actif.to_ascii_uppercase(), 24)),
        &theme.police_mono,
        8.6,
        700.0,
        z_rappel.x + 8.0,
        z_rappel.y + 7.0,
        theme.texte,
        densite,
    );
    geo.bouton_aller_themes = Zone::new(z_rappel.droite() - 126.0, z_rappel.y + 3.0, 122.0, 20.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_aller_themes,
        "CHANGER DE THÈME →",
        false,
        sur(geo.bouton_aller_themes),
        true,
        7.6,
        densite,
    );
    cy += 34.0;

    // 2. Réglages d'apparence propres au thème actif
    let est_papier = reglages.style_theme == StyleTheme::Papier;
    let nom_theme_court = reglages
        .theme_perso
        .as_ref()
        .map(|p| p.nom.to_ascii_uppercase())
        .unwrap_or_else(|| reglages.style_theme.etiquette().to_string());
    let pct_grain = (reglages.grain_papier.clamp(0.0, 1.0) * 100.0).round() as u32;
    let pct_glow = (reglages.glow_accent.clamp(0.0, 1.0) * 100.0).round() as u32;

    texte(
        toile,
        img,
        rep,
        &format!("CLIMAT · {}", tronquer(&nom_theme_court, 18)),
        &theme.police_mono,
        8.6,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    let lbl_droite = if est_papier {
        format!("TEXTURE PAPIER · {pct_grain}%")
    } else {
        format!("LUEUR · {pct_glow}%")
    };
    texte(
        toile,
        img,
        rep,
        &lbl_droite,
        &theme.police_mono,
        8.6,
        700.0,
        x_d,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;

    let bw_m = ((w_g - 6.0) * 0.5).floor();
    let modes = if est_papier {
        [
            (ModeTheme::Sombre, IconeParam::Lune, "NUIT"),
            (ModeTheme::Clair, IconeParam::Soleil, "JOUR"),
        ]
    } else {
        [
            (ModeTheme::Sombre, IconeParam::Lune, "SOMBRE"),
            (ModeTheme::Clair, IconeParam::Soleil, "CLAIR"),
        ]
    };
    for (i, (m, ic, lbl)) in modes.into_iter().enumerate() {
        let zb = Zone::new(inner.x + i as f32 * (bw_m + 6.0), cy, bw_m, 23.0);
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
            8.4,
            densite,
        );
        geo.boutons_mode[i] = (zb, m);
    }

    if est_papier {
        geo.barre_grain_papier = Zone::new(x_d, cy, w_d, 23.0);
        cadre_theme(
            img,
            rep,
            theme,
            geo.barre_grain_papier,
            theme.surface_ecran,
            if sur(geo.barre_grain_papier) {
                theme.accent
            } else {
                theme.bord
            },
            1.0,
            theme.rayon_bouton,
        );
        let ig = geo.barre_grain_papier.retrait(3.0);
        let norm_gp = reglages.grain_papier.clamp(0.0, 1.0);
        if norm_gp > 0.01 {
            rect_theme(
                img,
                rep,
                theme,
                Zone::new(ig.x, ig.y, ig.l * norm_gp, ig.h),
                theme.accent.alpha(0.75),
                4.0,
            );
        }
        texte_centre(
            toile,
            img,
            rep,
            if norm_gp < 0.05 {
                "Lisse"
            } else if norm_gp < 0.5 {
                "Grain léger"
            } else if norm_gp < 0.85 {
                "Papier coton"
            } else {
                "Vergé prononcé"
            },
            &theme.police_sans,
            8.8,
            600.0,
            geo.barre_grain_papier,
            if norm_gp > 0.52 {
                theme.bouton_texte_survol
            } else {
                theme.texte
            },
            densite,
        );
    } else {
        geo.bouton_glow_off = Zone::new(x_d, cy, 38.0, 23.0);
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
            8.4,
            densite,
        );
        let x_bg = geo.bouton_glow_off.droite() + 6.0;
        geo.barre_glow = Zone::new(x_bg, cy, (inner.droite() - x_bg).max(50.0), 23.0);
        cadre_theme(
            img,
            rep,
            theme,
            geo.barre_glow,
            theme.surface_ecran,
            if sur(geo.barre_glow) { theme.accent } else { theme.bord },
            1.0,
            theme.rayon_bouton,
        );
        let ig = geo.barre_glow.retrait(3.0);
        let norm_g = reglages.glow_accent.clamp(0.0, 1.0);
        if norm_g > 0.01 {
            rect_theme(
                img,
                rep,
                theme,
                Zone::new(ig.x, ig.y, ig.l * norm_g, ig.h),
                theme.accent.alpha(0.85),
                4.0,
            );
        }
    }
    cy += 30.0;

    // 3. Décoration indépendante (.binampdeco) : Disque / Cassette / Lecteur vertical + finitions
    let deco_act = reglages.decoration_effective();
    texte(
        toile,
        img,
        rep,
        "DÉCORATION PLATINE (.BINAMPDECO)",
        &theme.police_mono,
        8.6,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;
    let gap_dc = 5.0;
    let w_io_d = 46.0;
    let l_tabs_dc = (inner.l - 2.0 * w_io_d - 2.0 * gap_dc).max(150.0);
    let w_dc = ((l_tabs_dc - 2.0 * gap_dc) / 3.0).floor();
    for (i, td) in TypeDecoration::TOUS.into_iter().enumerate() {
        let lbl = match td {
            TypeDecoration::Disque => "DISQUE",
            TypeDecoration::Cassette => "CASSETTE",
            TypeDecoration::LecteurVertical => "VERTICAL",
        };
        let zd = Zone::new(inner.x + i as f32 * (w_dc + gap_dc), cy, w_dc, 22.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zd,
            lbl,
            deco_act == td,
            sur(zd),
            true,
            8.0,
            densite,
        );
        geo.boutons_deco[i] = (zd, td);
    }
    geo.bouton_importer_deco = Zone::new(inner.droite() - 2.0 * w_io_d - gap_dc, cy, w_io_d, 22.0);
    geo.bouton_exporter_deco = Zone::new(inner.droite() - w_io_d, cy, w_io_d, 22.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer_deco,
        "IMP.",
        false,
        sur(geo.bouton_importer_deco),
        true,
        7.8,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_exporter_deco,
        "EXP.",
        false,
        sur(geo.bouton_exporter_deco),
        true,
        7.8,
        densite,
    );
    cy += 26.0;

    match deco_act {
        TypeDecoration::Cassette => {
            let gap_c = 6.0;
            let w_c = ((inner.l - 2.0 * gap_c) / 3.0).floor();
            for (i, st) in StyleCassette::TOUS.into_iter().enumerate() {
                let wc = if i == 2 {
                    (inner.l - 2.0 * gap_c - 2.0 * w_c).max(60.0)
                } else {
                    w_c
                };
                let zc = Zone::new(inner.x + i as f32 * (w_c + gap_c), cy, wc, 22.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zc,
                    st.etiquette(),
                    reglages.style_cassette == st,
                    sur(zc),
                    false,
                    8.2,
                    densite,
                );
                geo.boutons_style_cassette[i] = (zc, st);
            }
        }
        TypeDecoration::LecteurVertical => {
            let gap_c = 6.0;
            let w_c = ((inner.l - 2.0 * gap_c) / 3.0).floor();
            for (i, st) in StyleLecteurVertical::TOUS.into_iter().enumerate() {
                let wc = if i == 2 {
                    (inner.l - 2.0 * gap_c - 2.0 * w_c).max(60.0)
                } else {
                    w_c
                };
                let zc = Zone::new(inner.x + i as f32 * (w_c + gap_c), cy, wc, 22.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zc,
                    st.etiquette(),
                    reglages.style_lecteur_vertical == st,
                    sur(zc),
                    true,
                    8.2,
                    densite,
                );
                geo.boutons_style_lecteur[i] = (zc, st);
            }
        }
        TypeDecoration::Disque => {
            let w_halo = 64.0;
            let zone_styles_l = (inner.l - w_halo - 6.0).max(160.0);
            let styles_d = [
                (StyleDisque::AlbumAuto, "POCHETTE"),
                (StyleDisque::Aluminium, "ALU"),
                (StyleDisque::VinyleNoir, "VINYLE"),
                (StyleDisque::TitaneFume, "TITANE"),
                (StyleDisque::Minimal, "MINIMAL"),
            ];
            let gap_d = 4.0;
            let w_d_btn = ((zone_styles_l - gap_d * (styles_d.len() as f32 - 1.0)) / styles_d.len() as f32).floor();
            for (i, (st, lbl)) in styles_d.into_iter().enumerate() {
                let zd = Zone::new(inner.x + i as f32 * (w_d_btn + gap_d), cy, w_d_btn, 22.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zd,
                    lbl,
                    reglages.style_disque == st,
                    sur(zd),
                    false,
                    7.8,
                    densite,
                );
                geo.boutons_style_disque.push((zd, st));
            }
            geo.bouton_glow_disque = Zone::new(inner.droite() - w_halo, cy, w_halo, 22.0);
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                geo.bouton_glow_disque,
                if reglages.glow_disque { "HALO ON" } else { "HALO OFF" },
                reglages.glow_disque,
                sur(geo.bouton_glow_disque),
                true,
                7.8,
                densite,
            );
        }
    }
    cy += 27.0;

    // 3 bis. Import / Export Visualisations (.binampvisu)
    geo.bouton_importer_visu = Zone::new(inner.x, cy, w_g, 21.0);
    geo.bouton_exporter_visu = Zone::new(x_d, cy, w_d, 21.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer_visu,
        IconeParam::Importer,
        "IMPORTER .BINAMPVISU",
        false,
        sur(geo.bouton_importer_visu),
        true,
        7.8,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_exporter_visu,
        IconeParam::Exporter,
        "EXPORTER .BINAMPVISU",
        false,
        sur(geo.bouton_exporter_visu),
        true,
        7.8,
        densite,
    );
    cy += 26.0;

    // 3. Couleur d'accent (6 pastilles du thème actif + spectre continu)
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
    let accents_theme = reglages.accents_actifs();
    let nb_p = accents_theme.len().max(1);
    let pw = ((inner.l - (nb_p as f32 - 1.0) * 6.0) / nb_p as f32).clamp(26.0, 76.0);
    for (i, (_, sombre, clair)) in accents_theme.iter().enumerate() {
        let zp = Zone::new(inner.x + i as f32 * (pw + 6.0), cy, pw, 22.0);
        let [r, g, b] = match reglages.mode_theme {
            ModeTheme::Sombre => *sombre,
            ModeTheme::Clair => *clair,
        };
        let actif = reglages.teinte_libre.is_none() && reglages.accent_sombre == *sombre;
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

    // 4. Budget graphique — curseur 3 crans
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
}

/* ——— ONGLET 2 : CONTRÔLES ÉDITABLES (CLAVIER, SOURIS, BOUTONS SPÉCIAUX, MIDI) ——— */

#[allow(clippy::too_many_arguments)]
fn peindre_onglet_controles(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    inner: Zone,
    reglages: &ReglagesBinamp,
    ui: &mut EtatUiParametres,
    etat_midi: &EtatMidi,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometrieParametres,
) {
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let mut cy = inner.y;

    // 1. Bandeau MIDI (statut ports + dernier signal reçu + bouton SCANNER)
    let z_midi = Zone::new(inner.x, cy, inner.l, 26.0);
    cadre_theme(img, rep, theme, z_midi, theme.surface_ecran, theme.bord, 1.0, 6.0);
    let connecte = !etat_midi.ports_connectes.is_empty();
    let c_led = if connecte {
        if theme.mode == ModeTheme::Clair {
            Couleur([24, 152, 92, 255])
        } else {
            Couleur([52, 224, 148, 255])
        }
    } else {
        theme.texte_discret
    };
    img.disque(
        Disque::plein([z_midi.x + 11.0, z_midi.y + z_midi.h * 0.5], 3.5, c_led, rep),
        Melange::Normal,
    );
    let txt_midi = if connecte {
        let noms = etat_midi.ports_connectes.join(", ");
        if let Some(ref msg) = etat_midi.dernier_message {
            tronquer(&format!("MIDI : {noms} · {msg}"), 54)
        } else {
            tronquer(&format!("MIDI connecté : {noms}"), 54)
        }
    } else {
        "MIDI : aucun contrôleur détecté (branchement à chaud actif)".into()
    };
    texte(
        toile,
        img,
        rep,
        &txt_midi,
        &theme.police_sans,
        9.2,
        500.0,
        z_midi.x + 21.0,
        z_midi.y + 6.5,
        if connecte { theme.texte } else { theme.texte_secondaire },
        densite,
    );
    geo.bouton_scanner_midi = Zone::new(z_midi.droite() - 72.0, z_midi.y + 3.0, 68.0, 20.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_scanner_midi,
        "SCANNER",
        false,
        sur(geo.bouton_scanner_midi),
        true,
        8.0,
        densite,
    );
    cy += 32.0;

    // 2. Sous-bascule : Raccourcis discrets | Potards & faders MIDI continus
    let gap = 6.0;
    let w_demi = ((inner.l - gap) * 0.5).floor();
    let sous = [
        (
            SousVueControles::Raccourcis,
            "RACCOURCIS (CLAVIER · SOURIS · MIDI)",
        ),
        (
            SousVueControles::MidiContinu,
            "CONTRÔLES CONTINUS MIDI (VOL · PAN · FX)",
        ),
    ];
    for (i, (sv, lbl)) in sous.into_iter().enumerate() {
        let zs = Zone::new(
            inner.x + i as f32 * (w_demi + gap),
            cy,
            if i == 0 { w_demi } else { inner.l - gap - w_demi },
            22.0,
        );
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zs,
            lbl,
            ui.sous_vue == sv,
            sur(zs),
            true,
            7.8,
            densite,
        );
        geo.boutons_sous_vue[i] = (zs, sv);
    }
    cy += 28.0;

    // Bandeau d'attente quand le mode Apprentissage (Learn) est actif
    if let Some(cible) = ui.apprentissage {
        let z_learn = Zone::new(inner.x, cy, inner.l, 22.0);
        cadre_theme(
            img,
            rep,
            theme,
            z_learn,
            theme.accent,
            theme.accent,
            1.0,
            6.0,
        );
        let msg = match cible {
            CibleApprentissage::Action(a) => format!(
                "APPRENTISSAGE ({}) — touche, bouton souris, molette ou MIDI… (Échap annule)",
                a.libelle()
            ),
            CibleApprentissage::ContinuMidi(c) => format!(
                "MIDI LEARN ({}) — bougez un potard ou fader MIDI… (Échap annule)",
                c.libelle()
            ),
        };
        texte_centre(
            toile,
            img,
            rep,
            &tronquer(&msg, 74),
            &theme.police_sans,
            8.8,
            700.0,
            z_learn,
            theme.bouton_texte_survol,
            densite,
        );
        cy += 26.0;
    }

    // 3. Liste scrollable des assignations
    let h_pied = 28.0;
    let h_liste = (inner.bas() - cy - h_pied).max(64.0);
    geo.zone_liste_controles = Zone::new(inner.x, cy, inner.l, h_liste);
    cadre_theme(
        img,
        rep,
        theme,
        geo.zone_liste_controles,
        theme.surface_ecran,
        theme.bord,
        1.0,
        8.0,
    );

    let h_ligne = 26.0;
    let nb_items = match ui.sous_vue {
        SousVueControles::Raccourcis => ActionRaccourci::TOUTES.len(),
        SousVueControles::MidiContinu => CibleContinueMidi::TOUTES.len(),
    };
    let hauteur_totale = nb_items as f32 * h_ligne;
    geo.hauteur_totale_controles = hauteur_totale;
    let max_scroll = (hauteur_totale - (h_liste - 2.0)).max(0.0);
    ui.defilement_controles = ui.defilement_controles.clamp(0.0, max_scroll);

    // Découpage en pixels physiques (CSS * densite)
    img.decouper(Some([
        ((geo.zone_liste_controles.x + 1.0) * densite).floor(),
        ((geo.zone_liste_controles.y + 1.0) * densite).floor(),
        ((geo.zone_liste_controles.l - 2.0).max(0.0) * densite).ceil(),
        ((geo.zone_liste_controles.h - 2.0).max(0.0) * densite).ceil(),
    ]));

    let y_deb = geo.zone_liste_controles.y + 1.0;
    let y_fin = geo.zone_liste_controles.bas() - 1.0;
    let dans_liste = sur(geo.zone_liste_controles);

    match ui.sous_vue {
        SousVueControles::Raccourcis => {
            for (idx, &action) in ActionRaccourci::TOUTES.iter().enumerate() {
                let ly = y_deb + idx as f32 * h_ligne - ui.defilement_controles;
                if ly + h_ligne <= y_deb || ly >= y_fin {
                    continue;
                }
                let zl = Zone::new(
                    geo.zone_liste_controles.x + 1.0,
                    ly,
                    geo.zone_liste_controles.l - 2.0,
                    h_ligne,
                );
                let en_ecoute = ui.apprentissage == Some(CibleApprentissage::Action(action));
                if en_ecoute {
                    rect(img, rep, zl, theme.accent_sombre_fond);
                } else if idx % 2 == 1 {
                    rect(img, rep, zl, theme.surface.alpha(0.55));
                }

                texte(
                    toile,
                    img,
                    rep,
                    action.libelle(),
                    &theme.police_sans,
                    9.8,
                    600.0,
                    zl.x + 8.0,
                    zl.y + 6.5,
                    theme.texte,
                    densite,
                );

                let z_eff = Zone::new(zl.droite() - 24.0, zl.y + 3.0, 20.0, 20.0);
                let z_app = Zone::new(z_eff.x - 74.0, zl.y + 3.0, 70.0, 20.0);
                let z_badge = Zone::new(
                    zl.x + (zl.l * 0.42).max(150.0),
                    zl.y + 3.0,
                    (z_app.x - (zl.x + (zl.l * 0.42).max(150.0)) - 6.0).max(60.0),
                    20.0,
                );

                let resume = reglages.assignations.resume_action(action);
                cadre_theme(
                    img,
                    rep,
                    theme,
                    z_badge,
                    theme.surface,
                    if en_ecoute { theme.accent } else { theme.bord },
                    1.0,
                    4.0,
                );
                texte_centre(
                    toile,
                    img,
                    rep,
                    &tronquer(&resume, 22),
                    &theme.police_mono,
                    8.0,
                    600.0,
                    z_badge,
                    if resume == "—" {
                        theme.texte_discret
                    } else {
                        theme.texte_secondaire
                    },
                    densite,
                );

                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    z_app,
                    if en_ecoute { "ÉCOUTE…" } else { "APPRENDRE" },
                    en_ecoute,
                    dans_liste && sur(z_app),
                    true,
                    7.6,
                    densite,
                );
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    z_eff,
                    "×",
                    false,
                    dans_liste && sur(z_eff),
                    true,
                    9.5,
                    densite,
                );

                geo.boutons_apprendre_action.push((z_app, action));
                geo.boutons_effacer_action.push((z_eff, action));
            }
        }
        SousVueControles::MidiContinu => {
            for (idx, &cible) in CibleContinueMidi::TOUTES.iter().enumerate() {
                let ly = y_deb + idx as f32 * h_ligne - ui.defilement_controles;
                if ly + h_ligne <= y_deb || ly >= y_fin {
                    continue;
                }
                let zl = Zone::new(
                    geo.zone_liste_controles.x + 1.0,
                    ly,
                    geo.zone_liste_controles.l - 2.0,
                    h_ligne,
                );
                let en_ecoute = ui.apprentissage == Some(CibleApprentissage::ContinuMidi(cible));
                if en_ecoute {
                    rect(img, rep, zl, theme.accent_sombre_fond);
                } else if idx % 2 == 1 {
                    rect(img, rep, zl, theme.surface.alpha(0.55));
                }

                texte(
                    toile,
                    img,
                    rep,
                    cible.libelle(),
                    &theme.police_sans,
                    9.8,
                    600.0,
                    zl.x + 8.0,
                    zl.y + 6.5,
                    theme.texte,
                    densite,
                );

                let z_eff = Zone::new(zl.droite() - 24.0, zl.y + 3.0, 20.0, 20.0);
                let z_app = Zone::new(z_eff.x - 82.0, zl.y + 3.0, 78.0, 20.0);
                let z_badge = Zone::new(
                    zl.x + (zl.l * 0.44).max(160.0),
                    zl.y + 3.0,
                    (z_app.x - (zl.x + (zl.l * 0.44).max(160.0)) - 6.0).max(60.0),
                    20.0,
                );

                let lbl_src = reglages
                    .assignations
                    .source_continue_pour(cible)
                    .map(|s| s.etiquette())
                    .unwrap_or_else(|| "Non assigné".into());
                cadre_theme(
                    img,
                    rep,
                    theme,
                    z_badge,
                    theme.surface,
                    if en_ecoute { theme.accent } else { theme.bord },
                    1.0,
                    4.0,
                );
                texte_centre(
                    toile,
                    img,
                    rep,
                    &tronquer(&lbl_src, 18),
                    &theme.police_mono,
                    8.0,
                    600.0,
                    z_badge,
                    if lbl_src == "Non assigné" {
                        theme.texte_discret
                    } else {
                        theme.accent
                    },
                    densite,
                );

                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    z_app,
                    if en_ecoute { "BOUGEZ…" } else { "MIDI LEARN" },
                    en_ecoute,
                    dans_liste && sur(z_app),
                    true,
                    7.6,
                    densite,
                );
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    z_eff,
                    "×",
                    false,
                    dans_liste && sur(z_eff),
                    true,
                    9.5,
                    densite,
                );

                geo.boutons_apprendre_continu.push((z_app, cible));
                geo.boutons_effacer_continu.push((z_eff, cible));
            }
        }
    }

    img.decouper(None);

    // 4. Pied : aide molette + bouton Réinitialiser
    let y_pied = geo.zone_liste_controles.bas() + 6.0;
    texte(
        toile,
        img,
        rep,
        "Molette pour défiler · Boutons spéciaux de souris & MIDI pris en charge",
        &theme.police_sans,
        8.6,
        500.0,
        inner.x,
        y_pied + 5.0,
        theme.texte_discret,
        densite,
    );
    geo.bouton_raz_controles = Zone::new(inner.droite() - 110.0, y_pied, 110.0, 22.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_raz_controles,
        "RÉINITIALISER",
        false,
        sur(geo.bouton_raz_controles),
        true,
        8.0,
        densite,
    );
}

/* ——— ONGLET 3 : SYSTÈME (LECTEUR, FENÊTRES, RÉSEAU & MISES À JOUR) ——— */

#[allow(clippy::too_many_arguments)]
fn peindre_onglet_systeme(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    inner: Zone,
    reglages: &ReglagesBinamp,
    etat_maj: &EtatMiseAJour,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometrieParametres,
) {
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));
    let mut cy = inner.y;
    let gap = 8.0;
    let w_g = ((inner.l - gap) * 0.50).floor();
    let w_d = (inner.l - gap - w_g).max(80.0);

    // 1. Lecteur & Fenêtres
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

    let gap3 = 6.0;
    let w3 = ((inner.l - 2.0 * gap3) / 3.0).floor();
    let w3_der = (inner.l - 2.0 * gap3 - 2.0 * w3).max(80.0);
    let zb_vide = Zone::new(inner.x, cy, w3, 26.0);
    let zb_cons = Zone::new(inner.x + w3 + gap3, cy, w3, 26.0);
    let zb_raz = Zone::new(inner.x + 2.0 * (w3 + gap3), cy, w3_der, 26.0);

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
    cy += 36.0;

    // 1 bis. Décorations de fenêtre (affichées par défaut ; masquage optionnel avec déclencheurs)
    texte(
        toile,
        img,
        rep,
        "BARRE & DÉCORATIONS DE FENÊTRE (PRINCIPALE ET DÉTACHÉES)",
        &theme.police_mono,
        8.6,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 15.0;
    let w_md = ((inner.l - 6.0) * 0.5).floor().max(110.0);
    let zm_aff = Zone::new(inner.x, cy, w_md, 24.0);
    let zm_masq = Zone::new(zm_aff.droite() + 6.0, cy, inner.droite() - zm_aff.droite() - 6.0, 24.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        zm_aff,
        "TOUJOURS AFFICHÉES",
        !reglages.decorations.masquer_par_defaut,
        sur(zm_aff),
        true,
        8.2,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        zm_masq,
        "MASQUÉES (AUTO)",
        reglages.decorations.masquer_par_defaut,
        sur(zm_masq),
        true,
        8.2,
        densite,
    );
    geo.boutons_masquer_deco = [(zm_aff, false), (zm_masq, true)];
    cy += 30.0;

    texte(
        toile,
        img,
        rep,
        if reglages.decorations.masquer_par_defaut {
            "RÉVÉLER LES BARRES PAR (AU MOINS 1 ACTIF OBLIGATOIRE · CHOIX MULTIPLES)"
        } else {
            "DÉCLENCHEURS SI MASQUÉES (CHOIX MULTIPLES)"
        },
        &theme.police_mono,
        7.8,
        600.0,
        inner.x,
        cy,
        theme.texte_secondaire,
        densite,
    );
    cy += 14.0;
    let w_td = ((inner.l - 12.0) / 3.0).floor().max(76.0);
    for (idx, decl) in DeclencheurDeco::TOUS.into_iter().enumerate() {
        let zt = Zone::new(inner.x + idx as f32 * (w_td + 6.0), cy, w_td, 24.0);
        let actif = reglages.decorations.est_actif(decl);
        let lbl = format!(
            "{} {}",
            if actif { "●" } else { "○" },
            decl.etiquette()
        );
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zt,
            &lbl,
            actif,
            sur(zt),
            true,
            8.0,
            densite,
        );
        geo.boutons_declencheur_deco[idx] = (zt, decl);
    }
    cy += 32.0;

    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 12.0;

    // 2. Réseau & Mises à jour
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
            reglages.reseau_autorise == val,
            sur(zb),
            !etat_maj.est_occupe(),
            8.4,
            densite,
        );
        geo.boutons_reseau[i] = (zb, val);
    }
    cy += 34.0;

    if !reglages.reseau_autorise {
        texte(
            toile,
            img,
            rep,
            "Mode hors-ligne actif : Binamp n'établit aucune connexion réseau.",
            &theme.police_sans,
            9.5,
            500.0,
            inner.x,
            cy + 2.0,
            theme.texte_discret,
            densite,
        );
    } else {
        let w_verif = 104.0;
        let w_tog = ((inner.l - w_verif - 2.0 * gap3) * 0.5).max(88.0);
        geo.bouton_maj_auto = Zone::new(inner.x, cy, w_tog, 25.0);
        geo.bouton_ignorer_maj = Zone::new(geo.bouton_maj_auto.droite() + gap3, cy, w_tog, 25.0);
        geo.bouton_verifier_maj =
            Zone::new(geo.bouton_ignorer_maj.droite() + gap3, cy, w_verif, 25.0);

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
        cy += 34.0;

        match etat_maj {
            EtatMiseAJour::Telechargement { version, progression } => {
                let z_bar = Zone::new(inner.x, cy + 2.0, inner.l, 20.0);
                cadre_theme(img, rep, theme, z_bar, theme.surface_ecran, theme.bord, 1.0, 6.0);
                let ip = z_bar.retrait(2.0);
                rect_theme(
                    img,
                    rep,
                    theme,
                    Zone::new(ip.x, ip.y, ip.l * progression.clamp(0.0, 1.0), ip.h),
                    theme.accent,
                    4.0,
                );
                texte_centre(
                    toile,
                    img,
                    rep,
                    &format!("TÉLÉCHARGEMENT v{version} · {:.0}%", progression * 100.0),
                    &theme.police_mono,
                    8.2,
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
                let z_led = Zone::new(inner.x, cy + 9.0, 6.0, 6.0);
                lueur_rect(img, rep, theme, z_led, c_led, 0.8);
                rect_theme(img, rep, theme, z_led, c_led, 3.0);

                let w_inst = 152.0;
                geo.bouton_installer_maj = Zone::new(inner.droite() - w_inst, cy, w_inst, 26.0);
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
                    10.0,
                    600.0,
                    inner.x + 14.0,
                    cy + 6.0,
                    theme.texte,
                    densite,
                );
                let surv_i = sur(geo.bouton_installer_maj);
                let fond_i = if surv_i { theme.accent_vif } else { theme.accent };
                let encre_i = theme.bouton_texte_survol;
                if surv_i {
                    lueur_rect(img, rep, theme, geo.bouton_installer_maj, theme.accent, 0.8);
                }
                rect_theme(
                    img,
                    rep,
                    theme,
                    geo.bouton_installer_maj,
                    fond_i,
                    theme.rayon_bouton,
                );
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
                    9.5,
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
                    9.5,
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
                    9.5,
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
                    9.5,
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
                    9.5,
                    500.0,
                    inner.x,
                    cy + 3.0,
                    theme.texte_discret,
                    densite,
                );
            }
        }
    }
}
