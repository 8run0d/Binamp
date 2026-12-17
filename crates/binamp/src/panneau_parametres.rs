//! Panneau Paramètres organisé en trois volets épurés avec icônes vectorielles :
//! 1. **Apparence** : Carrousel de thèmes (aperçu centré + import + sous-modale de gestion),
//!    suivi des commandes propres au thème actif (Climat, Lueur/Texture papier, Décoration,
//!    Visualisation, Couleur d'accent, Budget graphique).
//! 2. **Contrôles & MIDI** : Raccourcis éditables (Clavier, Souris + boutons spéciaux, MIDI)
//!    et assignations continues MIDI (Volume, Balance/Pan, Vitesse, Rack FX) avec mode Apprentissage.
//! 3. **Système** : Playlist au démarrage, Décorations de fenêtre, sous-menu déployable Codecs
//!    & Décodage, Réseau & Mises à jour.

use crate::assignations::{ActionRaccourci, CibleApprentissage, CibleContinueMidi};
use crate::catalogue_en_ligne::{
    CategorieModule, EtatCatalogueEnLigne, FiltreCatalogueEnLigne, ModuleInstalle,
    DEPOT_MODULES_OFFICIEL,
};
use crate::maj::{EtatMiseAJour, VERSION_COURANTE};
use crate::midi::EtatMidi;
use crate::reglages::{
    tsl_vers_rvb, DeclencheurDeco, EntreeDecoInstalle, EntreeThemeInstalle, ReglagesBinamp,
    SourceDeco, SourceTheme,
};
use binamp_audio::{trouver_ffmpeg, PreferenceDecodeur};
use binamp_visuel::{
    bouton_texte, cadre, cadre_arrondi, cadre_theme, entete_modale, ligne, lueur_rect,
    ombre_portee_theme, peindre_corps_bouton_hifi, peindre_miniature_carte_perforee, rect,
    rect_theme, texte, texte_centre, tronquer, BudgetGraphique, FichierDeco, FichierFx,
    FichierVisu, ModeTheme, PaletteKinetik, StyleCartePerforee, StyleCassette, StyleDisque,
    StyleLecteurVertical, StyleTheme, ThemeBinamp, TypeDecoration, Zone,
};
use std::collections::HashMap;
use std::path::PathBuf;
use toile::{Couleur, Disque, Image, Melange, Toile};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OngletParametres {
    #[default]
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

/// État visuel persistant du panneau Paramètres (3 onglets, carrousels thèmes & décos, fiche info, codecs).
#[derive(Clone, Debug, Default)]
pub struct EtatUiParametres {
    pub onglet: OngletParametres,
    pub sous_vue: SousVueControles,
    pub defilement_apparence: f32,
    pub defilement_modale_themes: f32,
    /// Indique si la fenêtre dédiée « Catalogue des thèmes » est ouverte.
    pub modale_themes_ouverte: bool,
    /// Indice dans `catalogue_themes` du thème dont la fiche locale « Info & Métadonnées » est ouverte.
    pub info_theme_ouvert: Option<usize>,
    pub defilement_modale_decos: f32,
    /// Indique si la fenêtre dédiée « Catalogue des décorations » est ouverte.
    pub modale_decos_ouverte: bool,
    /// Indique si la fenêtre dédiée « Catalogue en ligne (GitHub) » est ouverte.
    pub modale_en_ligne_ouverte: bool,
    pub defilement_modale_en_ligne: f32,
    pub filtre_en_ligne: FiltreCatalogueEnLigne,
    pub champ_depot_texte: String,
    pub champ_depot_actif_systeme: bool,
    pub champ_depot_actif_fenetre: bool,
    pub etat_catalogue_en_ligne: EtatCatalogueEnLigne,
    pub install_en_cours_chemin: Option<String>,
    pub modules_installes_session: HashMap<String, ModuleInstalle>,
    pub message_en_ligne: Option<(String, bool)>,
    pub defilement_controles: f32,
    pub defilement_systeme: f32,
    pub codecs_deplies: bool,
    pub apprentissage: Option<CibleApprentissage>,
    pub catalogue_themes: Vec<EntreeThemeInstalle>,
    pub catalogue_decos: Vec<EntreeDecoInstalle>,
    pub decos_utilisateur: Vec<(PathBuf, FichierDeco)>,
    pub visus_utilisateur: Vec<(PathBuf, FichierVisu)>,
    pub fx_utilisateur: Vec<(PathBuf, FichierFx)>,
}

/// Géométrie interactive de la fenêtre dédiée « Catalogue en ligne (GitHub) ».
#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleEnLigne {
    pub bouton_fermer: Zone,
    pub bouton_fermer_bas: Zone,
    pub champ_depot: Zone,
    pub bouton_scanner: Zone,
    pub bouton_officiel: Zone,
    pub boutons_filtre: [(Zone, FiltreCatalogueEnLigne); 5],
    pub zone_liste: Zone,
    pub hauteur_totale: f32,
    pub lignes_installer: Vec<(Zone, usize)>,
    pub lignes_appliquer: Vec<(Zone, usize)>,
}

/// Géométrie interactive de la fenêtre dédiée « Catalogue des décorations ».
#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleDecos {
    pub bouton_fermer: Zone,
    pub bouton_fermer_bas: Zone,
    pub bouton_importer: Zone,
    pub bouton_exporter: Zone,
    pub bouton_en_ligne: Zone,
    pub bouton_actualiser: Zone,
    pub boutons_style_cassette: [(Zone, StyleCassette); 3],
    pub boutons_style_lecteur: [(Zone, StyleLecteurVertical); 3],
    pub boutons_style_carte: [(Zone, StyleCartePerforee); 3],
    pub boutons_style_disque: Vec<(Zone, StyleDisque)>,
    pub bouton_glow_disque: Zone,
    pub zone_liste: Zone,
    pub hauteur_totale: f32,
    pub lignes_carte: Vec<(Zone, usize)>,
    pub lignes_appliquer: Vec<(Zone, usize)>,
    pub lignes_retirer: Vec<(Zone, usize)>,
}

/// Géométrie interactive de la fenêtre dédiée « Catalogue des thèmes ».
#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleThemes {
    pub boite: Zone,
    pub bouton_fermer: Zone,
    pub bouton_fermer_bas: Zone,
    pub bouton_importer: Zone,
    pub bouton_en_ligne: Zone,
    pub bouton_actualiser: Zone,
    pub zone_liste: Zone,
    pub hauteur_totale: f32,
    pub lignes_carte: Vec<(Zone, usize)>,
    pub lignes_info: Vec<(Zone, usize)>,
    pub lignes_appliquer: Vec<(Zone, usize)>,
    pub lignes_retirer: Vec<(Zone, usize)>,
}

/// Géométrie interactive de la fiche locale « Info auteur & métadonnées » d'un thème.
#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleInfoTheme {
    pub boite: Zone,
    pub bouton_fermer: Zone,
    pub bouton_fermer_bas: Zone,
    pub bouton_appliquer: Zone,
    pub index_theme: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct GeometrieParametres {
    pub onglets: [(Zone, OngletParametres); 3],
    // Onglet Apparence : carrousel de thèmes (aperçu centré) + commandes propres au thème
    pub zone_liste_apparence: Zone,
    pub hauteur_totale_apparence: f32,
    pub carrousel_precedent: Zone,
    pub carrousel_suivant: Zone,
    pub carrousel_carte_gauche: Option<(Zone, usize)>,
    pub carrousel_carte_droite: Option<(Zone, usize)>,
    pub carrousel_points: Vec<(Zone, usize)>,
    pub bouton_info_theme_centre: Option<(Zone, usize)>,
    pub bouton_importer_theme: Zone,
    pub bouton_en_ligne_themes: Zone,
    pub bouton_gerer_themes: Zone,
    pub boutons_mode: [(Zone, ModeTheme); 2],
    pub barre_budget: Zone,
    pub pastilles_accent: Vec<(Zone, usize)>,
    pub barre_teinte: Zone,
    pub bouton_glow_off: Zone,
    pub barre_glow: Zone,
    // Réglages spécifiques au thème Papier et Kinétik
    pub barre_grain_papier: Zone,
    pub boutons_palette_kinetik: [(Zone, PaletteKinetik); 3],
    // Carrousel Décorations (.binampdeco) + accès au catalogue dédié
    pub deco_precedent: Zone,
    pub deco_suivant: Zone,
    pub deco_carte_gauche: Option<(Zone, usize)>,
    pub deco_carte_droite: Option<(Zone, usize)>,
    pub deco_carte_centre: Zone,
    pub deco_points: Vec<(Zone, usize)>,
    pub bouton_importer_deco: Zone,
    pub bouton_gerer_decos: Zone,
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
    // Onglet Système (avec sous-menu déployable Codecs)
    pub zone_liste_systeme: Zone,
    pub hauteur_totale_systeme: f32,
    pub boutons_playlist_demarrage: [(Zone, bool); 2],
    pub boutons_mode_reduit: [(Zone, bool); 2],
    pub boutons_masquer_deco: [(Zone, bool); 2],
    pub boutons_declencheur_deco: [(Zone, DeclencheurDeco); 3],
    pub bouton_entete_codecs: Zone,
    pub boutons_pref_decodeur: [(Zone, PreferenceDecodeur); 3],
    pub bouton_codecs_video: Zone,
    pub bouton_codecs_gapless: Zone,
    pub boutons_reseau: [(Zone, bool); 2],
    pub bouton_maj_auto: Zone,
    pub bouton_ignorer_maj: Zone,
    pub bouton_verifier_maj: Zone,
    pub bouton_installer_maj: Zone,
    pub champ_depot_modules: Zone,
    pub bouton_depot_officiel: Zone,
    pub bouton_catalogue_en_ligne: Zone,
    pub bouton_raz_panneaux: Zone,
}

/// Applique un découpage GPU (`scissor`) en convertissant systématiquement la zone logique
/// en pixels physiques (`* densite`) pour éviter tout rognage sur écrans HiDPI (125 % / 150 % / 200 %).
fn decouper_zone(img: &mut Image, z: Zone, densite: f32) {
    let d = densite.max(1.0);
    img.decouper(Some([
        (z.x * d).floor().max(0.0),
        (z.y * d).floor().max(0.0),
        (z.l.max(0.0) * d).ceil(),
        (z.h.max(0.0) * d).ceil(),
    ]));
}

/// Coupe un paragraphe en lignes d'au plus `max_chars` caractères (au plus `max_lignes`).
fn decouper_lignes_texte(texte_src: &str, max_chars: usize, max_lignes: usize) -> Vec<String> {
    if max_chars == 0 || max_lignes == 0 {
        return Vec::new();
    }
    let mut lignes = Vec::new();
    let mut courante = String::new();
    for mot in texte_src.split_whitespace() {
        let len_c = courante.chars().count();
        let len_m = mot.chars().count();
        if len_c == 0 {
            if len_m > max_chars {
                courante.push_str(&tronquer(mot, max_chars));
            } else {
                courante.push_str(mot);
            }
        } else if len_c + 1 + len_m <= max_chars {
            courante.push(' ');
            courante.push_str(mot);
        } else {
            lignes.push(courante);
            if lignes.len() >= max_lignes {
                if let Some(der) = lignes.last_mut() {
                    *der = tronquer(&format!("{der} …"), max_chars);
                }
                return lignes;
            }
            courante = if len_m > max_chars {
                tronquer(mot, max_chars)
            } else {
                mot.to_string()
            };
        }
    }
    if !courante.is_empty() && lignes.len() < max_lignes {
        lignes.push(courante);
    }
    lignes
}

/// Formate la ligne sociale locale `@Auteur · Date` depuis les champs du fichier `.binamptheme`.
fn ligne_sociale_theme(entree: &EntreeThemeInstalle) -> String {
    let auteur = if entree.fichier.auteur.trim().is_empty() {
        "Anonyme"
    } else {
        entree.fichier.auteur.trim()
    };
    if entree.fichier.date.trim().is_empty() {
        format!("@{auteur}")
    } else {
        format!("@{auteur} · {}", entree.fichier.date.trim())
    }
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

    /* ——— BARRE DE 3 ONGLETS EN TÊTE (APPARENCE · CONTRÔLES · SYSTÈME) ——— */
    let gap_ong = 6.0;
    let w_ong = ((inner.l - 2.0 * gap_ong) / 3.0).floor();
    let w_ong_der = (inner.l - 2.0 * gap_ong - 2.0 * w_ong).max(80.0);
    let onglets = [
        (OngletParametres::Apparence, IconeParam::Papier, "APPARENCE"),
        (
            OngletParametres::ControlesMidi,
            IconeParam::ClavierMidi,
            "CONTRÔLES",
        ),
        (OngletParametres::Systeme, IconeParam::Systeme, "SYSTÈME"),
    ];
    for (i, (ong, ic, lbl)) in onglets.into_iter().enumerate() {
        let w_cur = if i == 2 { w_ong_der } else { w_ong };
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
            8.4,
            densite,
        );
        geo.onglets[i] = (zo, ong);
    }
    cy += 34.0;
    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 10.0;

    let zone_contenu = Zone::new(inner.x, cy, inner.l, (inner.bas() - cy).max(40.0));
    match ui.onglet {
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
                ui,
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
#[allow(dead_code)]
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

/// Peint un mini-lecteur Binamp fidèle aux couleurs, coins et style d'un thème pour le carrousel.
fn peindre_mini_lecteur_theme(
    img: &mut Image,
    rep: u32,
    theme_ui: &ThemeBinamp,
    z: Zone,
    entree: &EntreeThemeInstalle,
    est_centre: bool,
    mode_actif: Option<ModeTheme>,
    accent_actif: Option<[u8; 3]>,
) {
    let mode = mode_actif.unwrap_or(entree.fichier.mode_defaut);
    let pal = match mode {
        ModeTheme::Sombre => &entree.fichier.sombre,
        ModeTheme::Clair => &entree.fichier.clair,
    };
    let acc_rvb = accent_actif.unwrap_or_else(|| {
        let (acc_s, acc_c) = entree.fichier.accent_defaut_rvb();
        match mode {
            ModeTheme::Sombre => acc_s,
            ModeTheme::Clair => acc_c,
        }
    });
    let alpha = if est_centre { 1.0 } else { 0.72 };
    let acc = Couleur([acc_rvb[0], acc_rvb[1], acc_rvb[2], 255]).alpha(alpha);
    let c_fond = Couleur::hex(&pal.fond).alpha(alpha);
    let c_surf = Couleur::hex(&pal.surface_haute).alpha(alpha);
    let c_ecran = Couleur::hex(&pal.surface_ecran).alpha(alpha);
    let c_bord = if est_centre {
        theme_ui.accent
    } else {
        Couleur::hex(&pal.bord_fort).alpha(alpha)
    };
    let c_txt = Couleur::hex(&pal.texte).alpha(alpha * 0.75);
    let _rayon = entree.fichier.rayon_panneau.min(5.0);

    cadre(
        img,
        rep,
        z,
        c_fond,
        c_bord,
        if est_centre { 1.3 } else { 1.0 },
    );

    let iz = z.retrait(3.0);
    if iz.l < 18.0 || iz.h < 14.0 {
        return;
    }

    // Mini barre haute + pastille accent
    let h_top = (iz.h * 0.16).clamp(3.0, 6.0);
    rect(img, rep, Zone::new(iz.x, iz.y, iz.l, h_top), c_surf);
    rect(
        img,
        rep,
        Zone::new(iz.x + 2.0, iz.y + 1.0, (iz.l * 0.22).max(5.0), (h_top - 2.0).max(1.5)),
        acc,
    );

    let y_corps = iz.y + h_top + 2.0;
    let h_corps = (iz.bas() - y_corps).max(8.0);
    let w_gauche = (iz.l * 0.64).floor();
    let w_droite = (iz.l - w_gauche - 2.0).max(6.0);

    // Panneau principal gauche (platine + mini forme d'onde)
    let z_g = Zone::new(iz.x, y_corps, w_gauche, h_corps);
    rect(img, rep, z_g, c_ecran);

    // Platine miniature fidèle au style du thème (Disque / Cassette / Lecteur vertical)
    let r_plat = (h_corps * 0.34).clamp(4.0, 11.0);
    let cx_p = z_g.x + r_plat + 4.0;
    let cy_p = z_g.y + h_corps * 0.50;
    match entree.fichier.style {
        StyleTheme::Papier => {
            let cw = (r_plat * 2.1).min(z_g.l * 0.36);
            let ch = (r_plat * 1.4).min(h_corps - 4.0);
            let zc = Zone::new(z_g.x + 3.0, cy_p - ch * 0.5, cw, ch);
            cadre(img, rep, zc, c_surf, c_txt.alpha(0.55), 0.9);
            img.disque(
                Disque::plein([zc.x + cw * 0.32, cy_p], (ch * 0.22).max(1.5), acc, rep),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([zc.x + cw * 0.68, cy_p], (ch * 0.22).max(1.5), c_fond, rep),
                Melange::Normal,
            );
        }
        StyleTheme::Hifi => {
            let vw = (r_plat * 1.5).min(z_g.l * 0.30);
            let vh = (h_corps - 6.0).max(6.0);
            let zv = Zone::new(z_g.x + 3.0, z_g.y + 3.0, vw, vh);
            cadre(img, rep, zv, c_surf, c_txt.alpha(0.65), 1.0);
            rect(
                img,
                rep,
                Zone::new(zv.x + 2.0, zv.y + 2.0, (vw - 4.0).max(2.0), (vh * 0.36).max(2.0)),
                acc,
            );
        }
        StyleTheme::GoldenHifi => {
            // Silhouette horizontale or champagne cannelé + grand knob lumineux + écran spectre
            let gw = (z_g.l - 4.0).max(16.0);
            let gh = (h_corps - 4.0).max(12.0);
            let zg = Zone::new(z_g.x + 2.0, z_g.y + 2.0, gw, gh);
            let col_or = if entree.fichier.mode_defaut == ModeTheme::Clair {
                Couleur([198, 212, 232, 255])
            } else {
                Couleur([204, 184, 146, 255])
            };
            cadre_arrondi(img, rep, zg, col_or, acc, 1.1, 3.0);
            // Grand knob radial à gauche
            let rk = (gh * 0.30).clamp(3.0, 7.5);
            let kcx = zg.x + gw * 0.24;
            let kcy = zg.y + gh * 0.50;
            img.disque(Disque::plein([kcx, kcy], rk + 1.4, acc, rep), Melange::Normal);
            img.disque(Disque::plein([kcx, kcy], rk, Couleur([220, 196, 148, 255]), rep), Melange::Normal);
            // Mini écran sombre à droite avec 4 barres spectre ambre/menthe
            let ze = Zone::new(zg.x + gw * 0.48, zg.y + 3.0, (gw * 0.46).max(6.0), (gh - 6.0).max(6.0));
            rect(img, rep, ze, Couleur([8, 10, 14, 255]));
            let cols = [
                Couleur([255, 118, 52, 255]),
                Couleur([255, 198, 78, 255]),
                Couleur([178, 232, 134, 255]),
                Couleur([92, 218, 224, 255]),
            ];
            let bw = (ze.l - 4.0) / 4.0;
            for (k, &col) in cols.iter().enumerate() {
                let bh = ze.h * [0.75, 0.55, 0.85, 0.42][k];
                rect(img, rep, Zone::new(ze.x + 2.0 + k as f32 * bw, ze.bas() - bh - 1.0, (bw - 1.2).max(1.0), bh), col);
            }
        }
        StyleTheme::Kinetik => {
            let pal = PaletteKinetik::PopGalerie.quatuor(entree.fichier.mode_defaut);
            img.disque(
                Disque::plein([cx_p + 1.0, cy_p + 1.0], r_plat, c_txt.alpha(0.65), rep),
                Melange::Normal,
            );
            img.disque(Disque::plein([cx_p, cy_p], r_plat, pal[0], rep), Melange::Normal);
            img.disque(
                Disque::plein([cx_p, cy_p], (r_plat * 0.55).max(2.0), pal[1], rep),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([cx_p + r_plat * 1.15, cy_p - r_plat * 0.45], (r_plat * 0.34).max(1.5), pal[2], rep),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([cx_p + r_plat * 1.15, cy_p + r_plat * 0.45], (r_plat * 0.34).max(1.5), pal[3], rep),
                Melange::Normal,
            );
        }
        StyleTheme::Nothing => {
            // Silhouette verticale Nothing OS + grand disque rouge signature + points LED
            let pw = (h_corps * 0.72).clamp(12.0, z_g.l * 0.36);
            let ph = (h_corps - 3.0).max(12.0);
            let zp = Zone::new(z_g.x + 3.0, z_g.y + 1.5, pw, ph);
            cadre_arrondi(img, rep, zp, c_surf, c_txt.alpha(0.55), 0.9, 4.0);
            let r_nd = (pw * 0.34).clamp(3.0, 8.5);
            let ncx = zp.x + zp.l * 0.5;
            let ncy = zp.y + ph * 0.42;
            img.disque(Disque::plein([ncx, ncy], r_nd, acc, rep), Melange::Normal);
            img.disque(
                Disque::plein([ncx, ncy], (r_nd * 0.42).max(1.4), c_ecran, rep),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([ncx, ncy], (r_nd * 0.18).max(0.8), c_txt, rep),
                Melange::Normal,
            );
            // 3 micro-points LED de commandes en pied du boîtier portrait
            for k in -1..=1 {
                img.disque(
                    Disque::plein(
                        [ncx + k as f32 * (pw * 0.24), zp.bas() - 3.5],
                        if k == 0 { 1.4 } else { 1.0 },
                        if k == 0 { acc } else { c_txt.alpha(0.75) },
                        rep,
                    ),
                    Melange::Normal,
                );
            }
        }
        StyleTheme::Classique => {
            img.disque(
                Disque::plein([cx_p, cy_p], r_plat, acc.alpha(0.35), rep),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([cx_p, cy_p], (r_plat * 0.72).max(2.0), c_surf, rep),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([cx_p, cy_p], (r_plat * 0.26).max(1.2), acc, rep),
                Melange::Normal,
            );
        }
    }

    // Mini forme d'onde à côté de la platine
    let x_onde = z_g.x + (r_plat * 2.2).min(z_g.l * 0.42) + 6.0;
    let w_onde = (z_g.droite() - x_onde - 3.0).max(4.0);
    let hauteurs = [0.35_f32, 0.72, 0.54, 0.92, 0.66, 0.80, 0.44, 0.60];
    let nb_b = if est_centre { 8 } else { 5 };
    let pas = (w_onde / nb_b as f32).max(2.0);
    for i in 0..nb_b {
        let bh = (h_corps * 0.60 * hauteurs[i]).max(2.0);
        let col = if i < nb_b / 2 + 1 { acc } else { c_txt.alpha(0.45) };
        rect(
            img,
            rep,
            Zone::new(x_onde + i as f32 * pas, cy_p - bh * 0.5, (pas - 1.2).max(1.2), bh),
            col,
        );
    }

    // Mini playlist à droite
    let z_d = Zone::new(z_g.droite() + 2.0, y_corps, w_droite, h_corps);
    rect(img, rep, z_d, c_surf);
    let nb_l = if est_centre { 4 } else { 3 };
    let pas_l = ((h_corps - 6.0) / nb_l as f32).max(3.0);
    for l in 0..nb_l {
        let yl = z_d.y + 3.0 + l as f32 * pas_l;
        let col = if l == 1 { acc } else { c_txt.alpha(0.42) };
        rect(
            img,
            rep,
            Zone::new(z_d.x + 2.0, yl, (w_droite - 4.0).max(2.0), (pas_l * 0.45).clamp(1.5, 3.0)),
            col,
        );
    }
}

/// Peint le contenu pleine fenêtre du « Catalogue des thèmes » (nouvelle fenêtre native dédiée,
/// spacieuse et redimensionnable, organisée en liste sociale 100 % locale).
#[allow(clippy::too_many_arguments)]
pub fn peindre_fenetre_catalogue_themes(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    reglages: &ReglagesBinamp,
    ui: &mut EtatUiParametres,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleThemes {
    let mut geo = GeometrieModaleThemes {
        boite: zone,
        ..Default::default()
    };
    let inner = zone.retrait(14.0);
    if inner.l < 220.0 || inner.h < 180.0 {
        return geo;
    }
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let mut cy = inner.y;

    // 1. Barre d'en-tête spacieuse : compteur + Importer + Actualiser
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
        &format!("CATALOGUE DES THÈMES · {nb_tot} INSTALLÉS"),
        &theme.police_mono,
        9.4,
        700.0,
        inner.x,
        cy + 2.0,
        theme.accent,
        densite,
    );
    texte(
        toile,
        img,
        rep,
        &format!("{nb_user} importé(s) · Glissez un .binamptheme ici pour l'installer"),
        &theme.police_sans,
        9.0,
        400.0,
        inner.x,
        cy + 17.0,
        theme.texte_secondaire,
        densite,
    );

    let w_act = 88.0;
    let w_enl = 92.0;
    let w_imp = 114.0;
    geo.bouton_actualiser = Zone::new(inner.droite() - w_act, cy + 2.0, w_act, 28.0);
    geo.bouton_en_ligne = Zone::new(geo.bouton_actualiser.x - 6.0 - w_enl, cy + 2.0, w_enl, 28.0);
    geo.bouton_importer = Zone::new(geo.bouton_en_ligne.x - 6.0 - w_imp, cy + 2.0, w_imp, 28.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer,
        IconeParam::Importer,
        "IMPORTER",
        false,
        sur(geo.bouton_importer),
        true,
        7.8,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_en_ligne,
        IconeParam::Reseau,
        "EN LIGNE",
        ui.modale_en_ligne_ouverte,
        sur(geo.bouton_en_ligne),
        reglages.reseau_autorise,
        7.8,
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
        7.8,
        densite,
    );
    cy += 38.0;

    // 2. Grande liste sociale scrollable occupant toute la fenêtre
    let h_pied = 30.0;
    let z_liste = Zone::new(
        inner.x,
        cy,
        inner.l,
        (inner.bas() - cy - h_pied - 8.0).max(120.0),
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

    let z_int = z_liste.retrait(8.0);
    let h_carte = 78.0;
    let ecart = 8.0;
    let total_h = if ui.catalogue_themes.is_empty() {
        0.0
    } else {
        ui.catalogue_themes.len() as f32 * (h_carte + ecart) - ecart
    };
    geo.hauteur_totale = total_h;
    let max_defil = (total_h - z_int.h).max(0.0);
    ui.defilement_modale_themes = ui.defilement_modale_themes.clamp(0.0, max_defil);

    let w_sb = if max_defil > 1.0 { 9.0 } else { 0.0 };
    let w_carte = (z_int.l - w_sb).max(200.0);

    decouper_zone(img, z_int, densite);
    for (idx, entree) in ui.catalogue_themes.iter().enumerate() {
        let yl = z_int.y + idx as f32 * (h_carte + ecart) - ui.defilement_modale_themes;
        if yl + h_carte < z_int.y - 2.0 || yl > z_int.bas() + 2.0 {
            continue;
        }
        let zl = Zone::new(z_int.x, yl, w_carte, h_carte);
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
            if actif || surv_l {
                theme.accent
            } else {
                theme.bord
            },
            if actif { 1.4 } else { 1.0 },
            theme.rayon_bouton,
        );

        // Grand mini-lecteur fidèle à gauche
        let z_ap = Zone::new(zl.x + 9.0, zl.y + 9.0, 92.0, h_carte - 18.0);
        peindre_mini_lecteur_theme(img, rep, theme, z_ap, entree, actif, None, None);

        // Boutons à droite : INFO + APPLIQUER/ACTIF (+ RETIRER si importé)
        let peut_ret = entree.peut_retirer();
        let w_info = 56.0;
        let w_app = 82.0;
        let w_ret = if peut_ret { 68.0 } else { 0.0 };
        let w_actions = w_info + 6.0 + w_app + if peut_ret { w_ret + 6.0 } else { 0.0 };

        let x_txt = z_ap.droite() + 12.0;
        let max_txt = (zl.droite() - x_txt - w_actions - 16.0).max(100.0);

        // Ligne 1 : Nom + Badge d'origine
        let nom_aff = tronquer(&entree.fichier.nom, (max_txt / 6.8).max(14.0) as usize);
        texte(
            toile,
            img,
            rep,
            &nom_aff,
            &theme.police_sans,
            11.8,
            700.0,
            x_txt,
            zl.y + 7.0,
            if actif { theme.accent } else { theme.texte },
            densite,
        );
        let badge = entree.badge();
        let w_badge = (badge.chars().count() as f32 * 5.6 + 12.0).min(110.0);
        let x_badge = (x_txt + nom_aff.chars().count() as f32 * 6.8 + 10.0)
            .min(x_txt + max_txt - w_badge)
            .max(x_txt + 72.0);
        let z_badge = Zone::new(x_badge, zl.y + 7.0, w_badge, 16.0);
        cadre_theme(
            img,
            rep,
            theme,
            z_badge,
            theme.surface_ecran,
            theme.bord_fort,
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

        // Ligne 2 (sociale) : @Auteur · Date + pastilles #étiquettes
        let soc = ligne_sociale_theme(entree);
        texte(
            toile,
            img,
            rep,
            &tronquer(&soc, (max_txt / 5.4).max(16.0) as usize),
            &theme.police_mono,
            8.2,
            600.0,
            x_txt,
            zl.y + 27.0,
            theme.texte_secondaire,
            densite,
        );
        if !entree.fichier.etiquettes.is_empty() {
            let mut x_tag = x_txt + (soc.chars().count() as f32 * 5.2 + 10.0).min(max_txt * 0.52);
            let x_lim = x_txt + max_txt;
            for tag in entree.fichier.etiquettes.iter().take(3) {
                let lbl = format!("#{tag}");
                let wt = (lbl.chars().count() as f32 * 5.0 + 10.0).min(88.0);
                if x_tag + wt > x_lim {
                    break;
                }
                let zt = Zone::new(x_tag, zl.y + 25.0, wt, 15.0);
                cadre_theme(
                    img,
                    rep,
                    theme,
                    zt,
                    theme.surface_ecran,
                    theme.bord,
                    1.0,
                    theme.rayon_bouton.min(3.0),
                );
                texte_centre(
                    toile,
                    img,
                    rep,
                    &lbl,
                    &theme.police_mono,
                    7.0,
                    600.0,
                    zt,
                    theme.texte_discret,
                    densite,
                );
                x_tag += wt + 4.0;
            }
        }

        // Ligne 3 : Description (2 lignes propres)
        let desc = if entree.fichier.description.is_empty() {
            "Thème personnalisé .binamptheme"
        } else {
            entree.fichier.description.as_str()
        };
        let lignes_d = decouper_lignes_texte(desc, (max_txt / 5.1).max(20.0) as usize, 2);
        for (li, ld) in lignes_d.iter().enumerate() {
            texte(
                toile,
                img,
                rep,
                ld,
                &theme.police_sans,
                8.8,
                400.0,
                x_txt,
                zl.y + 45.0 + li as f32 * 13.0,
                theme.texte_secondaire,
                densite,
            );
        }

        // Actions à droite
        let x_info = zl.droite() - w_actions - 10.0;
        let z_info = Zone::new(x_info, zl.y + 26.0, w_info, 26.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            z_info,
            "i  INFO",
            ui.info_theme_ouvert == Some(idx),
            survol.is_some_and(|[px, py]| z_int.contient(px, py) && z_info.contient(px, py)),
            true,
            7.8,
            densite,
        );
        geo.lignes_info.push((z_info, idx));

        let z_app = Zone::new(z_info.droite() + 6.0, zl.y + 26.0, w_app, 26.0);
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
            let z_ret = Zone::new(z_app.droite() + 6.0, zl.y + 26.0, w_ret, 26.0);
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

        geo.lignes_carte.push((zl, idx));
    }

    // Barre de défilement si nécessaire
    if max_defil > 1.0 {
        let x_sb = z_int.droite() - 4.0;
        let ratio_h = (z_int.h / total_h).clamp(0.16, 1.0);
        let h_sb = (z_int.h * ratio_h).max(24.0);
        let t_sb = ui.defilement_modale_themes / max_defil;
        let y_sb = z_int.y + t_sb * (z_int.h - h_sb);
        rect_theme(img, rep, theme, Zone::new(x_sb, z_int.y, 4.0, z_int.h), theme.bord, 2.0);
        rect_theme(img, rep, theme, Zone::new(x_sb, y_sb, 4.0, h_sb), theme.accent, 2.0);
    }
    img.decouper(None);

    // 3. Pied : mention Binamp Ardoise + bouton Fermer
    let y_pied = inner.bas() - 26.0;
    texte(
        toile,
        img,
        rep,
        "Binamp Ardoise (éditeur & exporteur visuel de thèmes) — futur module optionnel à l'installation.",
        &theme.police_sans,
        8.8,
        500.0,
        inner.x,
        y_pied + 6.0,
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
        8.2,
        densite,
    );

    geo
}

/// Résume en une courte ligne la finition active d'une décoration (pour la carte centrale du carrousel).
fn resume_finition_deco(entree: &EntreeDecoInstalle, reglages: &ReglagesBinamp) -> String {
    match entree.source {
        SourceDeco::Integre(td) => match td {
            TypeDecoration::Disque => {
                let halo = if reglages.glow_disque { "Halo ON" } else { "Halo OFF" };
                format!("{} · {halo}", reglages.style_disque.etiquette())
            }
            TypeDecoration::Cassette => format!("Finition : {}", reglages.style_cassette.etiquette()),
            TypeDecoration::LecteurVertical => {
                format!("Finition : {}", reglages.style_lecteur_vertical.etiquette())
            }
            TypeDecoration::CartePerforee => {
                format!("Finition : {}", reglages.style_carte.etiquette())
            }
            TypeDecoration::ImageFixe => "Pochette fixe intégrée".into(),
            TypeDecoration::FullTheme => "Jaquette en fond + palette piste".into(),
            TypeDecoration::Aucune => "Corps étendu sans platine".into(),
        },
        SourceDeco::PackInstalle | SourceDeco::Utilisateur => {
            if !entree.fichier.description.trim().is_empty() {
                entree.fichier.description.trim().to_string()
            } else {
                format!("Socle : {}", entree.fichier.socle.nom())
            }
        }
    }
}

/// Peint un aperçu vectoriel miniature fidèle à une décoration (Disque, Cassette, Lecteur vertical,
/// Image fixe, Full Thème ou Aucune), en tenant compte du thème actif ou de la palette du pack.
#[allow(clippy::too_many_arguments)]
fn peindre_apercu_deco(
    img: &mut Image,
    rep: u32,
    theme_ui: &ThemeBinamp,
    z: Zone,
    entree: &EntreeDecoInstalle,
    reglages: &ReglagesBinamp,
    est_centre: bool,
    densite: f32,
) {
    let alpha = if est_centre { 1.0 } else { 0.72 };
    let pal = entree.fichier.couleurs.as_ref();
    let acc = pal
        .and_then(|p| p.accent_couleur())
        .unwrap_or(theme_ui.accent)
        .alpha(alpha);
    let c_fond = theme_ui.surface_ecran.alpha(alpha);
    let c_surf = pal
        .and_then(|p| p.coque_couleur())
        .unwrap_or(theme_ui.surface_haute)
        .alpha(alpha);
    let c_txt = theme_ui.texte.alpha(alpha * 0.78);
    let c_bord = if est_centre {
        theme_ui.accent
    } else {
        theme_ui.bord_fort.alpha(alpha)
    };

    cadre(img, rep, z, c_fond, c_bord, if est_centre { 1.3 } else { 1.0 });
    let iz = z.retrait(3.5);
    if iz.l < 16.0 || iz.h < 12.0 {
        return;
    }
    let cx = iz.x + iz.l * 0.5;
    let cy = iz.y + iz.h * 0.5;
    let socle = match entree.source {
        SourceDeco::Integre(td) => td,
        SourceDeco::PackInstalle | SourceDeco::Utilisateur => entree.fichier.socle,
    };

    match socle {
        TypeDecoration::Disque => {
            let r = (iz.l.min(iz.h) * 0.44).max(5.0);
            let halo = entree.fichier.glow_disque.unwrap_or(reglages.glow_disque);
            if halo {
                img.disque(
                    Disque::plein([cx, cy], r * 1.14, acc.alpha(0.24 * alpha), rep),
                    Melange::Normal,
                );
            }
            let style = entree.fichier.style_disque.unwrap_or(reglages.style_disque);
            let c_disque = match style {
                StyleDisque::Aluminium => Couleur([178, 184, 194, 255]).alpha(alpha),
                StyleDisque::VinyleNoir => Couleur([22, 24, 28, 255]).alpha(alpha),
                StyleDisque::TitaneFume => Couleur([74, 80, 92, 255]).alpha(alpha),
                StyleDisque::Minimal => c_surf,
                StyleDisque::AlbumAuto => Couleur([46, 54, 68, 255]).alpha(alpha),
            };
            img.disque(
                Disque::plein([cx, cy], r, c_disque, rep).lisere(c_txt.alpha(0.45), 1.0, 0.0, 0.0, 0.0),
                Melange::Normal,
            );
            // Sillon subtil + macaron central + trou
            img.disque(
                Disque::plein([cx, cy], r * 0.68, Couleur::TRANSPARENT, rep)
                    .lisere(c_txt.alpha(0.25), 0.8, 0.0, 0.0, 0.0),
                Melange::Normal,
            );
            img.disque(Disque::plein([cx, cy], (r * 0.36).max(2.5), acc, rep), Melange::Normal);
            img.disque(Disque::plein([cx, cy], (r * 0.14).max(1.2), c_fond, rep), Melange::Normal);
        }
        TypeDecoration::Cassette => {
            let cw = (iz.l * 0.84).min(iz.h * 1.48).max(18.0);
            let ch = (cw / 1.48).min(iz.h * 0.86).max(12.0);
            let zc = Zone::new(cx - cw * 0.5, cy - ch * 0.5, cw, ch);
            let style = entree
                .fichier
                .style_cassette
                .unwrap_or(reglages.style_cassette);
            let c_coque = pal.and_then(|p| p.coque_couleur()).unwrap_or(match style {
                StyleCassette::CremeVintage => Couleur([228, 220, 200, 255]),
                StyleCassette::ChromeStudio => Couleur([46, 50, 58, 255]),
                StyleCassette::FumeeTransparente => Couleur([64, 70, 82, 210]),
            });
            cadre(img, rep, zc, c_coque.alpha(alpha), c_txt.alpha(0.55), 1.0);
            // Bandeau d'étiquette en haut
            let h_etiq = (ch * 0.24).clamp(3.0, 8.0);
            rect(
                img,
                rep,
                Zone::new(zc.x + 2.5, zc.y + 2.5, (zc.l - 5.0).max(4.0), h_etiq),
                acc,
            );
            // Fenêtre centrale + deux bobines
            let z_fen = Zone::new(
                zc.x + cw * 0.18,
                zc.y + ch * 0.42,
                cw * 0.64,
                (ch * 0.34).max(4.0),
            );
            rect(img, rep, z_fen, c_fond);
            let r_bob = (z_fen.h * 0.38).clamp(2.0, 5.5);
            let cy_b = z_fen.y + z_fen.h * 0.5;
            img.disque(
                Disque::plein([z_fen.x + z_fen.l * 0.27, cy_b], r_bob, c_txt.alpha(0.85), rep),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([z_fen.x + z_fen.l * 0.73, cy_b], r_bob, c_txt.alpha(0.85), rep),
                Melange::Normal,
            );
        }
        TypeDecoration::LecteurVertical => {
            let vh = (iz.h * 0.88).max(14.0);
            let vw = (vh * 0.78).min(iz.l * 0.72).max(12.0);
            let zv = Zone::new(cx - vw * 0.5, cy - vh * 0.5, vw, vh);
            let style = entree
                .fichier
                .style_lecteur
                .unwrap_or(reglages.style_lecteur_vertical);
            let c_alu = pal.and_then(|p| p.coque_couleur()).unwrap_or(match style {
                StyleLecteurVertical::AluminiumSatin => Couleur([194, 198, 204, 255]),
                StyleLecteurVertical::TitaneNoir => Couleur([44, 48, 56, 255]),
                StyleLecteurVertical::ChampagneHifi => Couleur([210, 196, 166, 255]),
            });
            cadre(img, rep, zv, c_alu.alpha(alpha), c_txt.alpha(0.55), 1.0);
            let r_cd = (vw * 0.36).max(3.5);
            img.disque(
                Disque::plein([cx, zv.y + vh * 0.44], r_cd, c_fond, rep)
                    .lisere(acc, 1.0, 0.0, 0.0, 0.0),
                Melange::Normal,
            );
            img.disque(
                Disque::plein([cx, zv.y + vh * 0.44], (r_cd * 0.28).max(1.4), acc, rep),
                Melange::Normal,
            );
            // Petite LED + pied
            rect(
                img,
                rep,
                Zone::new(zv.x + 3.0, zv.bas() - 4.0, (vw * 0.25).max(3.0), 2.0),
                acc,
            );
        }
        TypeDecoration::CartePerforee => {
            let style = entree
                .fichier
                .style_carte
                .unwrap_or(reglages.style_carte);
            peindre_miniature_carte_perforee(img, rep, iz, style, theme_ui, densite);
        }
        TypeDecoration::ImageFixe => {
            let cote = (iz.l.min(iz.h) * 0.82).max(12.0);
            let zq = Zone::new(cx - cote * 0.5, cy - cote * 0.5, cote, cote);
            cadre(img, rep, zq, c_surf, acc, 1.1);
            // Composition pochette stylisée (bandeau + disque soleil + montagne)
            rect(
                img,
                rep,
                Zone::new(zq.x + 2.0, zq.y + 2.0, (zq.l - 4.0).max(2.0), (zq.h * 0.52).max(2.0)),
                acc.alpha(0.32 * alpha),
            );
            img.disque(
                Disque::plein(
                    [zq.x + zq.l * 0.68, zq.y + zq.h * 0.34],
                    (cote * 0.14).max(2.0),
                    acc,
                    rep,
                ),
                Melange::Normal,
            );
            rect(
                img,
                rep,
                Zone::new(zq.x + 2.0, zq.y + zq.h * 0.62, (zq.l - 4.0).max(2.0), (zq.h * 0.32).max(2.0)),
                c_txt.alpha(0.32),
            );
        }
        TypeDecoration::FullTheme => {
            // Mini lecteur entier baigné dans les couleurs de la jaquette
            rect(img, rep, iz, acc.alpha(0.28 * alpha));
            let h_top = (iz.h * 0.22).clamp(3.0, 7.0);
            rect(img, rep, Zone::new(iz.x, iz.y, iz.l, h_top), acc.alpha(0.65 * alpha));
            // Halo pochette en fond
            img.disque(
                Disque::plein([iz.x + iz.l * 0.28, cy + 2.0], (iz.h * 0.34).max(4.0), acc.alpha(0.45 * alpha), rep),
                Melange::Normal,
            );
            // Mini forme d'onde pleine largeur
            let nb_b = 7usize;
            let hauts = [0.35_f32, 0.72, 0.90, 0.56, 0.80, 0.48, 0.62];
            let pas = (iz.l - 6.0) / nb_b as f32;
            for i in 0..nb_b {
                let bh = (iz.h * 0.42 * hauts[i]).max(2.0);
                rect(
                    img,
                    rep,
                    Zone::new(iz.x + 3.0 + i as f32 * pas, cy + 3.0 - bh * 0.5, (pas - 1.5).max(1.2), bh),
                    if i < 4 { acc } else { c_txt.alpha(0.55) },
                );
            }
        }
        TypeDecoration::Aucune => {
            // Corps épuré 100 % largeur : titre + onde étendue d'un bord à l'autre
            rect(
                img,
                rep,
                Zone::new(iz.x + 3.0, iz.y + 3.0, (iz.l * 0.48).max(8.0), 3.0),
                c_txt.alpha(0.65),
            );
            let nb_b = 9usize;
            let hauts = [0.28_f32, 0.62, 0.88, 0.52, 0.94, 0.68, 0.45, 0.74, 0.34];
            let pas = (iz.l - 6.0) / nb_b as f32;
            for i in 0..nb_b {
                let bh = (iz.h * 0.44 * hauts[i]).max(2.0);
                rect(
                    img,
                    rep,
                    Zone::new(iz.x + 3.0 + i as f32 * pas, cy + 3.0 - bh * 0.5, (pas - 1.4).max(1.2), bh),
                    if i < 5 { acc } else { c_txt.alpha(0.42) },
                );
            }
        }
    }
}

/// Peint le contenu pleine fenêtre du « Catalogue des décorations » (fenêtre native dédiée :
/// finitions de la décoration active + liste scrollable d'aperçus, import/export `.binampdeco`).
#[allow(clippy::too_many_arguments)]
pub fn peindre_fenetre_catalogue_decos(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    reglages: &ReglagesBinamp,
    ui: &mut EtatUiParametres,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleDecos {
    let mut geo = GeometrieModaleDecos::default();
    let inner = zone.retrait(14.0);
    if inner.l < 220.0 || inner.h < 180.0 {
        return geo;
    }
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let mut cy = inner.y;

    // 1. Barre d'en-tête : compteur + Importer + Exporter + Actualiser
    let nb_tot = ui.catalogue_decos.len();
    let nb_user = ui
        .catalogue_decos
        .iter()
        .filter(|e| e.source == SourceDeco::Utilisateur)
        .count();
    texte(
        toile,
        img,
        rep,
        &format!("CATALOGUE DES DÉCORATIONS · {nb_tot} DISPONIBLES"),
        &theme.police_mono,
        9.4,
        700.0,
        inner.x,
        cy + 2.0,
        theme.accent,
        densite,
    );
    texte(
        toile,
        img,
        rep,
        &format!("{nb_user} importée(s) · Glissez un .binampdeco ici pour l'installer"),
        &theme.police_sans,
        9.0,
        400.0,
        inner.x,
        cy + 17.0,
        theme.texte_secondaire,
        densite,
    );

    let w_act = 82.0;
    let w_exp = 78.0;
    let w_enl = 86.0;
    let w_imp = 92.0;
    geo.bouton_actualiser = Zone::new(inner.droite() - w_act, cy + 2.0, w_act, 28.0);
    geo.bouton_exporter = Zone::new(geo.bouton_actualiser.x - 5.0 - w_exp, cy + 2.0, w_exp, 28.0);
    geo.bouton_en_ligne = Zone::new(geo.bouton_exporter.x - 5.0 - w_enl, cy + 2.0, w_enl, 28.0);
    geo.bouton_importer = Zone::new(geo.bouton_en_ligne.x - 5.0 - w_imp, cy + 2.0, w_imp, 28.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer,
        IconeParam::Importer,
        "IMPORTER",
        false,
        sur(geo.bouton_importer),
        true,
        7.6,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_en_ligne,
        IconeParam::Reseau,
        "EN LIGNE",
        ui.modale_en_ligne_ouverte,
        sur(geo.bouton_en_ligne),
        reglages.reseau_autorise,
        7.6,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_exporter,
        IconeParam::Exporter,
        "EXPORTER",
        false,
        sur(geo.bouton_exporter),
        true,
        7.8,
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
        7.8,
        densite,
    );
    cy += 38.0;

    // 2. Encadré Finitions propres à la décoration active (jamais encombrant dans Paramètres)
    let deco_act = reglages.decoration_effective();
    let a_finitions = matches!(
        deco_act,
        TypeDecoration::Disque
            | TypeDecoration::Cassette
            | TypeDecoration::LecteurVertical
            | TypeDecoration::CartePerforee
    );
    let h_fin = if a_finitions { 56.0 } else { 36.0 };
    let z_fin = Zone::new(inner.x, cy, inner.l, h_fin);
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
    let fin_in = z_fin.retrait(8.0);
    texte(
        toile,
        img,
        rep,
        &format!("FINITION ACTIVE · {}", deco_act.etiquette()),
        &theme.police_mono,
        8.2,
        700.0,
        fin_in.x,
        fin_in.y,
        theme.accent,
        densite,
    );
    let y_ctl = fin_in.y + 16.0;
    match deco_act {
        TypeDecoration::Disque => {
            let w_halo = 76.0;
            let zone_styles_l = (fin_in.l - w_halo - 6.0).max(160.0);
            let styles_d = [
                (StyleDisque::AlbumAuto, "POCHETTE"),
                (StyleDisque::Aluminium, "ALU"),
                (StyleDisque::VinyleNoir, "VINYLE"),
                (StyleDisque::TitaneFume, "TITANE"),
                (StyleDisque::Minimal, "MINIMAL"),
            ];
            let gap_d = 5.0;
            let w_d_btn = ((zone_styles_l - gap_d * (styles_d.len() as f32 - 1.0))
                / styles_d.len() as f32)
                .floor();
            for (i, (st, lbl)) in styles_d.into_iter().enumerate() {
                let zd = Zone::new(fin_in.x + i as f32 * (w_d_btn + gap_d), y_ctl, w_d_btn, 24.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zd,
                    lbl,
                    reglages.style_disque == st,
                    sur(zd),
                    true,
                    7.8,
                    densite,
                );
                geo.boutons_style_disque.push((zd, st));
            }
            geo.bouton_glow_disque = Zone::new(fin_in.droite() - w_halo, y_ctl, w_halo, 24.0);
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
        TypeDecoration::Cassette => {
            let gap_c = 6.0;
            let w_c = ((fin_in.l - 2.0 * gap_c) / 3.0).floor();
            for (i, st) in StyleCassette::TOUS.into_iter().enumerate() {
                let wc = if i == 2 {
                    (fin_in.l - 2.0 * gap_c - 2.0 * w_c).max(60.0)
                } else {
                    w_c
                };
                let zc = Zone::new(fin_in.x + i as f32 * (w_c + gap_c), y_ctl, wc, 24.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zc,
                    st.etiquette(),
                    reglages.style_cassette == st,
                    sur(zc),
                    true,
                    8.0,
                    densite,
                );
                geo.boutons_style_cassette[i] = (zc, st);
            }
        }
        TypeDecoration::LecteurVertical => {
            let gap_c = 6.0;
            let w_c = ((fin_in.l - 2.0 * gap_c) / 3.0).floor();
            for (i, st) in StyleLecteurVertical::TOUS.into_iter().enumerate() {
                let wc = if i == 2 {
                    (fin_in.l - 2.0 * gap_c - 2.0 * w_c).max(60.0)
                } else {
                    w_c
                };
                let zc = Zone::new(fin_in.x + i as f32 * (w_c + gap_c), y_ctl, wc, 24.0);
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
                    8.0,
                    densite,
                );
                geo.boutons_style_lecteur[i] = (zc, st);
            }
        }
        TypeDecoration::CartePerforee => {
            let gap_c = 6.0;
            let w_c = ((fin_in.l - 2.0 * gap_c) / 3.0).floor();
            for (i, st) in StyleCartePerforee::TOUS.into_iter().enumerate() {
                let wc = if i == 2 {
                    (fin_in.l - 2.0 * gap_c - 2.0 * w_c).max(60.0)
                } else {
                    w_c
                };
                let zc = Zone::new(fin_in.x + i as f32 * (w_c + gap_c), y_ctl, wc, 24.0);
                bouton_texte(
                    toile,
                    img,
                    rep,
                    theme,
                    zc,
                    st.etiquette(),
                    reglages.style_carte == st,
                    sur(zc),
                    true,
                    8.0,
                    densite,
                );
                geo.boutons_style_carte[i] = (zc, st);
            }
        }
        TypeDecoration::ImageFixe => {
            texte(
                toile,
                img,
                rep,
                "Miniature fixe de la pochette intégrée au thème (sans rotation).",
                &theme.police_sans,
                8.8,
                400.0,
                fin_in.x + 178.0,
                fin_in.y - 1.0,
                theme.texte_secondaire,
                densite,
            );
        }
        TypeDecoration::FullTheme => {
            texte(
                toile,
                img,
                rep,
                "Jaquette en fond et palette adaptée à la piste courante.",
                &theme.police_sans,
                8.8,
                400.0,
                fin_in.x + 178.0,
                fin_in.y - 1.0,
                theme.texte_secondaire,
                densite,
            );
        }
        TypeDecoration::Aucune => {
            texte(
                toile,
                img,
                rep,
                "Aucune décoration — l'espace libéré profite entièrement au corps.",
                &theme.police_sans,
                8.8,
                400.0,
                fin_in.x + 178.0,
                fin_in.y - 1.0,
                theme.texte_secondaire,
                densite,
            );
        }
    }
    cy += h_fin + 8.0;

    // 3. Liste scrollable de cartes avec aperçus
    let h_pied = 30.0;
    let z_liste = Zone::new(
        inner.x,
        cy,
        inner.l,
        (inner.bas() - cy - h_pied - 8.0).max(120.0),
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

    let z_int = z_liste.retrait(8.0);
    let h_carte = 68.0;
    let ecart = 7.0;
    let total_h = if ui.catalogue_decos.is_empty() {
        0.0
    } else {
        ui.catalogue_decos.len() as f32 * (h_carte + ecart) - ecart
    };
    geo.hauteur_totale = total_h;
    let max_defil = (total_h - z_int.h).max(0.0);
    ui.defilement_modale_decos = ui.defilement_modale_decos.clamp(0.0, max_defil);

    let w_sb = if max_defil > 1.0 { 9.0 } else { 0.0 };
    let w_carte = (z_int.l - w_sb).max(200.0);

    decouper_zone(img, z_int, densite);
    for (idx, entree) in ui.catalogue_decos.iter().enumerate() {
        let yl = z_int.y + idx as f32 * (h_carte + ecart) - ui.defilement_modale_decos;
        if yl + h_carte < z_int.y - 2.0 || yl > z_int.bas() + 2.0 {
            continue;
        }
        let zl = Zone::new(z_int.x, yl, w_carte, h_carte);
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
            if actif || surv_l {
                theme.accent
            } else {
                theme.bord
            },
            if actif { 1.4 } else { 1.0 },
            theme.rayon_bouton,
        );

        let z_ap = Zone::new(zl.x + 8.0, zl.y + 8.0, 74.0, h_carte - 16.0);
        peindre_apercu_deco(img, rep, theme, z_ap, entree, reglages, actif, densite);

        let peut_ret = entree.peut_retirer();
        let w_app = 84.0;
        let w_ret = if peut_ret { 68.0 } else { 0.0 };
        let w_actions = w_app + if peut_ret { w_ret + 6.0 } else { 0.0 };

        let x_txt = z_ap.droite() + 12.0;
        let max_txt = (zl.droite() - x_txt - w_actions - 16.0).max(100.0);

        let nom_aff = tronquer(&entree.fichier.nom, (max_txt / 6.8).max(14.0) as usize);
        texte(
            toile,
            img,
            rep,
            &nom_aff,
            &theme.police_sans,
            11.4,
            700.0,
            x_txt,
            zl.y + 8.0,
            if actif { theme.accent } else { theme.texte },
            densite,
        );
        let badge = entree.badge();
        let w_badge = (badge.chars().count() as f32 * 5.4 + 12.0).min(110.0);
        let x_badge = (x_txt + nom_aff.chars().count() as f32 * 6.8 + 10.0)
            .min(x_txt + max_txt - w_badge)
            .max(x_txt + 78.0);
        let z_badge = Zone::new(x_badge, zl.y + 8.0, w_badge, 15.0);
        cadre_theme(
            img,
            rep,
            theme,
            z_badge,
            theme.surface_ecran,
            theme.bord_fort,
            1.0,
            theme.rayon_bouton.min(3.0),
        );
        texte_centre(
            toile,
            img,
            rep,
            badge,
            &theme.police_mono,
            7.2,
            700.0,
            z_badge,
            theme.texte_secondaire,
            densite,
        );

        let desc = if !entree.fichier.description.trim().is_empty() {
            entree.fichier.description.trim()
        } else {
            "Décoration .binampdeco"
        };
        let lignes_d = decouper_lignes_texte(desc, (max_txt / 5.1).max(20.0) as usize, 2);
        for (li, ld) in lignes_d.iter().enumerate() {
            texte(
                toile,
                img,
                rep,
                ld,
                &theme.police_sans,
                8.8,
                400.0,
                x_txt,
                zl.y + 29.0 + li as f32 * 13.0,
                theme.texte_secondaire,
                densite,
            );
        }

        let x_app = zl.droite() - w_actions - 10.0;
        let z_app = Zone::new(x_app, zl.y + (h_carte - 26.0) * 0.5, w_app, 26.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            z_app,
            if actif { "ACTIVE" } else { "APPLIQUER" },
            actif,
            survol.is_some_and(|[px, py]| z_int.contient(px, py) && z_app.contient(px, py)),
            true,
            8.0,
            densite,
        );
        geo.lignes_appliquer.push((z_app, idx));

        if peut_ret {
            let z_ret = Zone::new(z_app.droite() + 6.0, z_app.y, w_ret, 26.0);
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

        geo.lignes_carte.push((zl, idx));
    }

    if max_defil > 1.0 {
        let x_sb = z_int.droite() - 4.0;
        let ratio_h = (z_int.h / total_h).clamp(0.16, 1.0);
        let h_sb = (z_int.h * ratio_h).max(24.0);
        let t_sb = ui.defilement_modale_decos / max_defil;
        let y_sb = z_int.y + t_sb * (z_int.h - h_sb);
        rect_theme(img, rep, theme, Zone::new(x_sb, z_int.y, 4.0, z_int.h), theme.bord, 2.0);
        rect_theme(img, rep, theme, Zone::new(x_sb, y_sb, 4.0, h_sb), theme.accent, 2.0);
    }
    img.decouper(None);

    // 4. Pied : astuce clic droit + Fermer
    let y_pied = inner.bas() - 26.0;
    texte(
        toile,
        img,
        rep,
        "Astuce : clic droit sur la platine dans le lecteur pour changer de décoration à la volée.",
        &theme.police_sans,
        8.8,
        500.0,
        inner.x,
        y_pied + 6.0,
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
        8.2,
        densite,
    );

    geo
}

fn formater_taille_pack(octets: u64) -> String {
    if octets == 0 {
        return String::new();
    }
    if octets < 1024 {
        format!("{octets} o")
    } else if octets < 1024 * 1024 {
        format!("{:.1} Ko", octets as f64 / 1024.0)
    } else {
        format!("{:.2} Mo", octets as f64 / (1024.0 * 1024.0))
    }
}

fn module_deja_installe(
    ui: &EtatUiParametres,
    cat: CategorieModule,
    nom: &str,
    fichier: &str,
) -> bool {
    let nom_min = nom.trim().to_lowercase();
    let fic_min = fichier.trim().to_lowercase();
    match cat {
        CategorieModule::Theme => ui.catalogue_themes.iter().any(|e| {
            e.fichier.nom.trim().to_lowercase() == nom_min
                || e.chemin
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.to_lowercase() == fic_min)
        }),
        CategorieModule::Deco => ui.catalogue_decos.iter().any(|e| {
            e.fichier.nom.trim().to_lowercase() == nom_min
                || e.chemin
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.to_lowercase() == fic_min)
        }),
        CategorieModule::Visu => ui.visus_utilisateur.iter().any(|(p, v)| {
            v.nom.trim().to_lowercase() == nom_min
                || p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.to_lowercase() == fic_min)
        }),
        CategorieModule::Fx => ui.fx_utilisateur.iter().any(|(p, f)| {
            f.nom.trim().to_lowercase() == nom_min
                || p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.to_lowercase() == fic_min)
        }),
    }
}

/// Peint la fenêtre dédiée « Catalogue en ligne (GitHub) » pour parcourir et installer
/// thèmes, décorations, visualisations et packs FX depuis le dépôt officiel ou un dépôt tiers.
#[allow(clippy::too_many_arguments)]
pub fn peindre_fenetre_catalogue_en_ligne(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    reglages: &ReglagesBinamp,
    ui: &mut EtatUiParametres,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleEnLigne {
    let mut geo = GeometrieModaleEnLigne::default();
    let inner = zone.retrait(14.0);
    if inner.l < 240.0 || inner.h < 200.0 {
        return geo;
    }
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let mut cy = inner.y;

    // 1. Titre & source GitHub éditable
    texte(
        toile,
        img,
        rep,
        "CATALOGUE EN LIGNE · MODULES GITHUB",
        &theme.police_mono,
        9.4,
        700.0,
        inner.x,
        cy + 2.0,
        theme.accent,
        densite,
    );
    texte(
        toile,
        img,
        rep,
        "Saisissez « utilisateur/depot » ou une URL GitHub (catalogue.json ou scan auto des packs).",
        &theme.police_sans,
        8.8,
        400.0,
        inner.x,
        cy + 17.0,
        theme.texte_secondaire,
        densite,
    );
    cy += 34.0;

    let en_cours = ui.etat_catalogue_en_ligne.est_en_cours();
    let est_officiel = ui.champ_depot_texte.trim().is_empty()
        || ui
            .champ_depot_texte
            .trim()
            .eq_ignore_ascii_case(DEPOT_MODULES_OFFICIEL);
    let w_scan = 96.0;
    let w_off = if est_officiel { 0.0 } else { 82.0 };
    let gap_src = 6.0;
    let w_champ = (inner.l - w_scan - if w_off > 0.0 { w_off + gap_src } else { 0.0 } - gap_src)
        .max(120.0);

    geo.champ_depot = Zone::new(inner.x, cy, w_champ, 28.0);
    let bord_champ = if ui.champ_depot_actif_fenetre {
        theme.accent
    } else if sur(geo.champ_depot) {
        theme.bord_fort
    } else {
        theme.bord
    };
    cadre_theme(
        img,
        rep,
        theme,
        geo.champ_depot,
        theme.surface_ecran,
        bord_champ,
        if ui.champ_depot_actif_fenetre { 1.4 } else { 1.0 },
        theme.rayon_bouton,
    );
    let max_chars = ((w_champ - 18.0) / 6.4).floor().max(12.0) as usize;
    let aff_depot = if ui.champ_depot_texte.is_empty() {
        if ui.champ_depot_actif_fenetre {
            "|".to_string()
        } else {
            DEPOT_MODULES_OFFICIEL.to_string()
        }
    } else if ui.champ_depot_actif_fenetre {
        format!("{}|", tronquer(&ui.champ_depot_texte, max_chars.saturating_sub(1)))
    } else {
        tronquer(&ui.champ_depot_texte, max_chars)
    };
    texte(
        toile,
        img,
        rep,
        &aff_depot,
        &theme.police_mono,
        9.2,
        500.0,
        geo.champ_depot.x + 8.0,
        geo.champ_depot.y + 8.0,
        if ui.champ_depot_texte.is_empty() && !ui.champ_depot_actif_fenetre {
            theme.texte_discret
        } else {
            theme.texte
        },
        densite,
    );

    let mut rx = geo.champ_depot.droite() + gap_src;
    if w_off > 0.0 {
        geo.bouton_officiel = Zone::new(rx, cy, w_off, 28.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_officiel,
            "OFFICIEL",
            false,
            sur(geo.bouton_officiel),
            !en_cours,
            7.8,
            densite,
        );
        rx = geo.bouton_officiel.droite() + gap_src;
    }

    geo.bouton_scanner = Zone::new(rx, cy, w_scan, 28.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_scanner,
        IconeParam::Verifier,
        if en_cours { "SCAN…" } else { "SCANNER" },
        false,
        sur(geo.bouton_scanner),
        reglages.reseau_autorise && !en_cours,
        8.0,
        densite,
    );
    cy += 36.0;

    // 2. Barre de filtres par catégorie avec compteurs
    let modules_ref = ui
        .etat_catalogue_en_ligne
        .resultat()
        .map(|r| r.modules.as_slice())
        .unwrap_or(&[]);
    let gap_f = 5.0;
    let w_f = (inner.l - 4.0 * gap_f) / 5.0;
    for (i, filtre) in FiltreCatalogueEnLigne::TOUS.into_iter().enumerate() {
        let zf = Zone::new(inner.x + i as f32 * (w_f + gap_f), cy, w_f, 24.0);
        let nb = modules_ref.iter().filter(|m| filtre.correspond(m.categorie)).count();
        let lbl = if modules_ref.is_empty() {
            filtre.libelle().to_string()
        } else {
            format!("{} ({nb})", filtre.libelle())
        };
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            zf,
            &lbl,
            ui.filtre_en_ligne == filtre,
            sur(zf),
            true,
            7.6,
            densite,
        );
        geo.boutons_filtre[i] = (zf, filtre);
    }
    cy += 32.0;

    // 3. Liste scrollable des modules
    let h_pied = 30.0;
    let z_liste = Zone::new(
        inner.x,
        cy,
        inner.l,
        (inner.bas() - cy - h_pied - 8.0).max(120.0),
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

    let z_int = z_liste.retrait(8.0);
    if !reglages.reseau_autorise {
        texte_centre(
            toile,
            img,
            rep,
            "Mode Hors-ligne actif : autorisez le réseau dans Paramètres › Système pour scanner GitHub.",
            &theme.police_sans,
            9.5,
            500.0,
            z_int,
            theme.texte_secondaire,
            densite,
        );
    } else {
        match &ui.etat_catalogue_en_ligne {
            EtatCatalogueEnLigne::Inactif => {
                texte_centre(
                    toile,
                    img,
                    rep,
                    "Cliquez sur SCANNER pour charger les modules du dépôt GitHub.",
                    &theme.police_sans,
                    9.5,
                    500.0,
                    z_int,
                    theme.texte_secondaire,
                    densite,
                );
            }
            EtatCatalogueEnLigne::ScanEnCours(src) => {
                texte_centre(
                    toile,
                    img,
                    rep,
                    &format!("Scan de github.com/{src} en cours…"),
                    &theme.police_sans,
                    9.6,
                    500.0,
                    z_int,
                    theme.accent,
                    densite,
                );
            }
            EtatCatalogueEnLigne::Erreur(err) => {
                texte_centre(
                    toile,
                    img,
                    rep,
                    &tronquer(err, 90),
                    &theme.police_sans,
                    9.5,
                    600.0,
                    z_int,
                    Couleur([232, 92, 92, 255]),
                    densite,
                );
            }
            EtatCatalogueEnLigne::Pret(res) => {
                let visibles: Vec<usize> = res
                    .modules
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| ui.filtre_en_ligne.correspond(m.categorie))
                    .map(|(idx, _)| idx)
                    .collect();

                if visibles.is_empty() {
                    texte_centre(
                        toile,
                        img,
                        rep,
                        "Aucun module trouvé dans cette catégorie sur ce dépôt.",
                        &theme.police_sans,
                        9.5,
                        500.0,
                        z_int,
                        theme.texte_secondaire,
                        densite,
                    );
                } else {
                    let h_carte = 68.0;
                    let ecart = 7.0;
                    let total_h = visibles.len() as f32 * (h_carte + ecart) - ecart;
                    geo.hauteur_totale = total_h;
                    let max_defil = (total_h - z_int.h).max(0.0);
                    ui.defilement_modale_en_ligne =
                        ui.defilement_modale_en_ligne.clamp(0.0, max_defil);

                    decouper_zone(img, z_int, densite);
                    let w_carte = z_int.l - if max_defil > 1.0 { 10.0 } else { 0.0 };
                    for (rang, &idx_mod) in visibles.iter().enumerate() {
                        let m = &res.modules[idx_mod];
                        let yl = z_int.y + rang as f32 * (h_carte + ecart)
                            - ui.defilement_modale_en_ligne;
                        if yl + h_carte < z_int.y - 4.0 || yl > z_int.bas() + 4.0 {
                            continue;
                        }
                        let zc = Zone::new(z_int.x, yl, w_carte, h_carte);
                        let installe = module_deja_installe(ui, m.categorie, &m.nom, &m.fichier);
                        let installe_session = ui.modules_installes_session.contains_key(&m.chemin);
                        let en_dl = ui
                            .install_en_cours_chemin
                            .as_deref()
                            .is_some_and(|c| c == m.chemin);
                        let surv_c = survol
                            .is_some_and(|[px, py]| z_int.contient(px, py) && zc.contient(px, py));

                        cadre_theme(
                            img,
                            rep,
                            theme,
                            zc,
                            if surv_c {
                                theme.surface_haute
                            } else {
                                theme.surface
                            },
                            if installe_session {
                                theme.accent
                            } else if surv_c {
                                theme.bord_fort
                            } else {
                                theme.bord
                            },
                            1.0,
                            theme.rayon_bouton,
                        );

                        // Badge catégorie + nom + format/statut
                        let z_cat = Zone::new(zc.x + 10.0, zc.y + 9.0, 50.0, 16.0);
                        cadre_theme(
                            img,
                            rep,
                            theme,
                            z_cat,
                            theme.surface_ecran,
                            theme.accent,
                            1.0,
                            4.0,
                        );
                        texte_centre(
                            toile,
                            img,
                            rep,
                            m.categorie.badge(),
                            &theme.police_mono,
                            7.0,
                            700.0,
                            z_cat,
                            theme.accent,
                            densite,
                        );

                        let w_actions = if installe_session { 184.0 } else { 104.0 };
                        let max_titre_chars =
                            ((w_carte - 76.0 - w_actions) / 7.2).floor().max(14.0) as usize;
                        texte(
                            toile,
                            img,
                            rep,
                            &tronquer(&m.nom, max_titre_chars),
                            &theme.police_sans,
                            11.0,
                            700.0,
                            z_cat.droite() + 8.0,
                            zc.y + 8.0,
                            theme.texte,
                            densite,
                        );

                        let mut meta = format!("@{} · v{}", m.auteur, m.version);
                        let taille_txt = formater_taille_pack(m.taille_octets);
                        if !taille_txt.is_empty() {
                            meta.push_str(&format!(" · {taille_txt}"));
                        }
                        if m.format_zip {
                            meta.push_str(" · ZIP v3");
                        }
                        if installe {
                            meta.push_str(" · INSTALLÉ");
                        }
                        let max_meta_chars =
                            ((w_carte - 24.0 - w_actions) / 5.7).floor().max(20.0) as usize;
                        texte(
                            toile,
                            img,
                            rep,
                            &tronquer(&meta, max_meta_chars),
                            &theme.police_mono,
                            7.6,
                            500.0,
                            zc.x + 10.0,
                            zc.y + 30.0,
                            if installe {
                                theme.accent
                            } else {
                                theme.texte_discret
                            },
                            densite,
                        );

                        if !m.description.is_empty() {
                            let max_desc_chars =
                                ((w_carte - 24.0 - w_actions) / 5.5).floor().max(22.0) as usize;
                            texte(
                                toile,
                                img,
                                rep,
                                &tronquer(&m.description, max_desc_chars),
                                &theme.police_sans,
                                8.6,
                                400.0,
                                zc.x + 10.0,
                                zc.y + 45.0,
                                theme.texte_secondaire,
                                densite,
                            );
                        }

                        // Boutons d'action à droite
                        let w_inst = 90.0;
                        let z_inst =
                            Zone::new(zc.droite() - w_inst - 10.0, zc.y + 20.0, w_inst, 28.0);
                        let lbl_inst = if en_dl {
                            "…"
                        } else if installe {
                            "MÀJ"
                        } else {
                            "INSTALLER"
                        };
                        bouton_icone_sobre(
                            toile,
                            img,
                            rep,
                            theme,
                            z_inst,
                            IconeParam::Telecharger,
                            lbl_inst,
                            false,
                            survol.is_some_and(|[px, py]| {
                                z_int.contient(px, py) && z_inst.contient(px, py)
                            }),
                            ui.install_en_cours_chemin.is_none(),
                            7.6,
                            densite,
                        );
                        geo.lignes_installer.push((z_inst, idx_mod));

                        if installe_session {
                            let w_app = 78.0;
                            let z_app = Zone::new(z_inst.x - 6.0 - w_app, zc.y + 20.0, w_app, 28.0);
                            bouton_texte(
                                toile,
                                img,
                                rep,
                                theme,
                                z_app,
                                "APPLIQUER",
                                true,
                                survol.is_some_and(|[px, py]| {
                                    z_int.contient(px, py) && z_app.contient(px, py)
                                }),
                                true,
                                7.6,
                                densite,
                            );
                            geo.lignes_appliquer.push((z_app, idx_mod));
                        }
                    }

                    if max_defil > 1.0 {
                        let x_sb = z_int.droite() - 4.0;
                        let ratio_h = (z_int.h / total_h).clamp(0.16, 1.0);
                        let h_sb = (z_int.h * ratio_h).max(24.0);
                        let t_sb = ui.defilement_modale_en_ligne / max_defil;
                        let y_sb = z_int.y + t_sb * (z_int.h - h_sb);
                        rect_theme(
                            img,
                            rep,
                            theme,
                            Zone::new(x_sb, z_int.y, 4.0, z_int.h),
                            theme.bord,
                            2.0,
                        );
                        rect_theme(
                            img,
                            rep,
                            theme,
                            Zone::new(x_sb, y_sb, 4.0, h_sb),
                            theme.accent,
                            2.0,
                        );
                    }
                    img.decouper(None);
                }
            }
        }
    }

    // 4. Pied : statut source + Fermer
    let y_pied = inner.bas() - 26.0;
    let (pied_txt, pied_coul) = if let Some((ref msg, est_err)) = ui.message_en_ligne {
        (
            msg.clone(),
            if est_err {
                Couleur([232, 92, 92, 255])
            } else {
                theme.accent
            },
        )
    } else if let Some(res) = ui.etat_catalogue_en_ligne.resultat() {
        (
            format!(
                "Source : github.com/{} ({}) · {} · {} module(s)",
                res.source.identifiant(),
                res.branche_effective,
                res.mode.libelle(),
                res.modules.len()
            ),
            theme.texte_discret,
        )
    } else {
        (
            "Hors-ligne par défaut : aucune requête tant que vous ne cliquez pas sur SCANNER.".into(),
            theme.texte_discret,
        )
    };
    let max_pied = ((inner.l - 102.0) / 5.5).floor().max(24.0) as usize;
    texte(
        toile,
        img,
        rep,
        &tronquer(&pied_txt, max_pied),
        &theme.police_sans,
        8.6,
        500.0,
        inner.x,
        y_pied + 6.0,
        pied_coul,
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
        8.2,
        densite,
    );

    geo
}

/// Peint la sous-modale dédiée de gestion des thèmes installés (repli conservé si besoin).
#[allow(clippy::too_many_arguments, dead_code)]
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

    decouper_zone(img, z_int, densite);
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

        let z_ap = Zone::new(zl.x + 8.0, zl.y + 10.0, 44.0, 38.0);
        peindre_mini_lecteur_theme(img, rep, theme, z_ap, entree, actif, None, None);

        let peut_ret = entree.peut_retirer();
        let w_info = 24.0;
        let w_app = 72.0;
        let w_ret = if peut_ret { 60.0 } else { 0.0 };
        let w_actions = w_info + 6.0 + w_app + if peut_ret { w_ret + 6.0 } else { 0.0 };

        let x_txt = z_ap.droite() + 10.0;
        let max_txt = (zl.droite() - x_txt - w_actions - 14.0).max(80.0);
        let titre = format!(
            "{}  [{}]",
            tronquer(&entree.fichier.nom, 20),
            entree.badge()
        );
        texte(
            toile,
            img,
            rep,
            &tronquer(&titre, (max_txt / 5.8).max(16.0) as usize),
            &theme.police_sans,
            10.2,
            700.0,
            x_txt,
            zl.y + 6.0,
            if actif { theme.accent } else { theme.texte },
            densite,
        );
        let meta_soc = {
            let mut s = ligne_sociale_theme(entree);
            if !entree.fichier.etiquettes.is_empty() {
                let tags: Vec<String> = entree
                    .fichier
                    .etiquettes
                    .iter()
                    .take(2)
                    .map(|t| format!("#{t}"))
                    .collect();
                s.push_str(" · ");
                s.push_str(&tags.join(" "));
            }
            s
        };
        texte(
            toile,
            img,
            rep,
            &tronquer(&meta_soc, (max_txt / 5.0).max(18.0) as usize),
            &theme.police_mono,
            7.8,
            600.0,
            x_txt,
            zl.y + 23.0,
            theme.texte_discret,
            densite,
        );
        let desc = if entree.fichier.description.is_empty() {
            "Thème .binamptheme"
        } else {
            entree.fichier.description.as_str()
        };
        texte(
            toile,
            img,
            rep,
            &tronquer(desc, (max_txt / 5.0).max(18.0) as usize),
            &theme.police_sans,
            8.6,
            400.0,
            x_txt,
            zl.y + 38.0,
            theme.texte_secondaire,
            densite,
        );

        let x_info = zl.droite() - w_actions - 8.0;
        let z_info = Zone::new(x_info, zl.y + 17.0, w_info, 24.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            z_info,
            "i",
            ui.info_theme_ouvert == Some(idx),
            survol.is_some_and(|[px, py]| z_int.contient(px, py) && z_info.contient(px, py)),
            true,
            9.0,
            densite,
        );
        geo.lignes_info.push((z_info, idx));

        let z_app = Zone::new(z_info.droite() + 6.0, zl.y + 17.0, w_app, 24.0);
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
                7.6,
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

/// Peint la fiche locale d'information d'un thème (note de l'auteur + métadonnées du fichier,
/// 100 % hors-ligne, aucune liaison avec un service externe).
#[allow(clippy::too_many_arguments)]
pub fn peindre_modale_info_theme(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    reglages: &ReglagesBinamp,
    entree: &EntreeThemeInstalle,
    index_theme: usize,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleInfoTheme {
    let mut geo = GeometrieModaleInfoTheme {
        index_theme: Some(index_theme),
        ..Default::default()
    };
    let sur = |zone: Zone| survol.is_some_and(|[px, py]| zone.contient(px, py));

    let clair = theme.mode == ModeTheme::Clair;
    rect(
        img,
        rep,
        ecran,
        Couleur([0, 0, 0, if clair { 104 } else { 166 }]),
    );

    let mw = (ecran.l - 48.0).clamp(360.0, 520.0);
    let mh = (ecran.h - 48.0).clamp(320.0, 430.0);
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
        1.5,
        theme.rayon_panneau,
    );

    let z_ent = Zone::new(boite.x, boite.y, boite.l, 32.0);
    geo.bouton_fermer = entete_modale(
        toile,
        img,
        rep,
        theme,
        z_ent,
        "05i",
        "[ FICHE THÈME · MÉTADONNÉES LOCALES ]",
        survol,
        densite,
    );

    let inner = Zone::new(
        boite.x + 14.0,
        z_ent.bas() + 12.0,
        boite.l - 28.0,
        boite.bas() - z_ent.bas() - 24.0,
    );
    let mut cy = inner.y;

    // 1. En-tête identité : mini-aperçu + Nom + badge + @Auteur · Date + étiquettes
    let h_id = 78.0;
    let z_ap = Zone::new(inner.x, cy, 114.0, h_id);
    peindre_mini_lecteur_theme(img, rep, theme, z_ap, entree, true, None, None);

    let x_t = z_ap.droite() + 12.0;
    let w_t = (inner.droite() - x_t).max(120.0);
    let max_ch = (w_t / 6.2).max(14.0) as usize;
    texte(
        toile,
        img,
        rep,
        &tronquer(&entree.fichier.nom, max_ch),
        &theme.police_sans,
        13.5,
        700.0,
        x_t,
        cy + 2.0,
        theme.accent,
        densite,
    );
    let badge = entree.badge();
    let z_b = Zone::new(
        x_t,
        cy + 23.0,
        (badge.chars().count() as f32 * 5.6 + 12.0).min(w_t),
        15.0,
    );
    cadre_theme(
        img,
        rep,
        theme,
        z_b,
        theme.surface_ecran,
        theme.bord_fort,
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
        z_b,
        theme.texte_secondaire,
        densite,
    );
    texte(
        toile,
        img,
        rep,
        &tronquer(&ligne_sociale_theme(entree), (w_t / 5.4).max(16.0) as usize),
        &theme.police_mono,
        8.6,
        600.0,
        x_t,
        cy + 44.0,
        theme.texte,
        densite,
    );
    if !entree.fichier.etiquettes.is_empty() {
        let mut x_tag = x_t;
        for tag in entree.fichier.etiquettes.iter().take(4) {
            let lbl = format!("#{tag}");
            let wt = (lbl.chars().count() as f32 * 5.2 + 10.0).min(96.0);
            if x_tag + wt > inner.droite() {
                break;
            }
            let zt = Zone::new(x_tag, cy + 61.0, wt, 15.0);
            cadre_theme(
                img,
                rep,
                theme,
                zt,
                theme.surface_ecran,
                theme.bord,
                1.0,
                theme.rayon_bouton.min(3.0),
            );
            texte_centre(
                toile,
                img,
                rep,
                &lbl,
                &theme.police_mono,
                7.2,
                600.0,
                zt,
                theme.texte_secondaire,
                densite,
            );
            x_tag += wt + 5.0;
        }
    }
    cy += h_id + 12.0;

    // 2. Note de l'auteur (100 % issue du fichier)
    texte(
        toile,
        img,
        rep,
        "NOTE DE L'AUTEUR",
        &theme.police_mono,
        8.4,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;
    let h_note = 88.0;
    let z_note = Zone::new(inner.x, cy, inner.l, h_note);
    cadre_theme(
        img,
        rep,
        theme,
        z_note,
        theme.surface_ecran,
        theme.bord,
        1.0,
        theme.rayon_bouton,
    );
    let texte_note = if !entree.fichier.note_auteur.trim().is_empty() {
        entree.fichier.note_auteur.trim()
    } else if !entree.fichier.description.trim().is_empty() {
        entree.fichier.description.trim()
    } else {
        "Aucune note d'auteur renseignée dans ce fichier .binamptheme."
    };
    let max_l = ((z_note.l - 20.0) / 5.4).max(24.0) as usize;
    let lignes = decouper_lignes_texte(texte_note, max_l, 5);
    for (i, l) in lignes.iter().enumerate() {
        texte(
            toile,
            img,
            rep,
            l,
            &theme.police_sans,
            9.3,
            400.0,
            z_note.x + 10.0,
            z_note.y + 9.0 + i as f32 * 15.0,
            theme.texte,
            densite,
        );
    }
    cy += h_note + 12.0;

    // 3. Métadonnées embarquées dans le fichier (zéro service en ligne)
    texte(
        toile,
        img,
        rep,
        "MÉTADONNÉES DU FICHIER (100 % LOCAL)",
        &theme.police_mono,
        8.4,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 14.0;
    let h_meta = 94.0;
    let z_meta = Zone::new(inner.x, cy, inner.l, h_meta);
    cadre_theme(
        img,
        rep,
        theme,
        z_meta,
        theme.surface_ecran,
        theme.bord,
        1.0,
        theme.rayon_bouton,
    );
    let f = &entree.fichier;
    let mode_lbl = match f.mode_defaut {
        ModeTheme::Sombre => "Sombre",
        ModeTheme::Clair => "Clair",
    };
    let fmt_lbl = if entree.format_zip {
        format!("Paquet ZIP v{} (médias embarqués)", f.version.max(3))
    } else {
        format!("Manifeste JSON v{}", f.version)
    };
    let ver_lbl = if f.version_theme.is_empty() {
        "—"
    } else {
        f.version_theme.as_str()
    };
    let lic_lbl = if f.licence.is_empty() {
        "Non précisée"
    } else {
        f.licence.as_str()
    };
    let medias_lbl = match &f.medias {
        Some(m) => {
            let mut p = Vec::new();
            if m.fond.is_some() {
                p.push("fond".to_string());
            }
            if m.cadre_9slice.is_some() {
                p.push("cadre 9-slice".to_string());
            }
            if !m.calques.is_empty() {
                p.push(format!("{} calque(s)", m.calques.len()));
            }
            if !m.sprites.is_empty() {
                p.push(format!("{} sprite(s)", m.sprites.len()));
            }
            if p.is_empty() {
                "Aucun média".to_string()
            } else {
                p.join(", ")
            }
        }
        None => "Rendu vectoriel / matières BVue".to_string(),
    };
    let nom_fich = entree
        .chemin
        .as_ref()
        .and_then(|c| c.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Intégré au lecteur".into());

    let lignes_meta = [
        ("SOCLE", format!("{} · Mode {} · Accents {}", f.style.nom(), mode_lbl, f.accents.len())),
        ("FORMAT", format!("{fmt_lbl} · v{ver_lbl}")),
        ("LICENCE", lic_lbl.to_string()),
        ("MÉDIAS", medias_lbl),
        ("SOURCE", nom_fich),
    ];
    for (i, (cle, val)) in lignes_meta.iter().enumerate() {
        let ym = z_meta.y + 8.0 + i as f32 * 16.5;
        texte(
            toile,
            img,
            rep,
            cle,
            &theme.police_mono,
            7.8,
            700.0,
            z_meta.x + 10.0,
            ym,
            theme.texte_discret,
            densite,
        );
        texte(
            toile,
            img,
            rep,
            &tronquer(val, ((z_meta.l - 94.0) / 5.2).max(20.0) as usize),
            &theme.police_sans,
            8.8,
            500.0,
            z_meta.x + 76.0,
            ym,
            theme.texte,
            densite,
        );
    }

    // 4. Pied : Appliquer + Fermer
    let y_pied = inner.bas() - 26.0;
    let actif = entree.est_actif(reglages);
    geo.bouton_fermer_bas = Zone::new(inner.droite() - 88.0, y_pied, 88.0, 26.0);
    geo.bouton_appliquer = Zone::new(geo.bouton_fermer_bas.x - 142.0, y_pied, 134.0, 26.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_appliquer,
        if actif { "THÈME ACTIF" } else { "APPLIQUER CE THÈME" },
        actif,
        !actif && sur(geo.bouton_appliquer),
        !actif,
        8.0,
        densite,
    );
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
        8.2,
        densite,
    );

    geo
}

/* ——— ONGLET 1 : APPARENCE (CARROUSEL THÈMES CENTRÉ + COMMANDES PROPRES AU THÈME) ——— */

#[allow(clippy::too_many_arguments)]
fn peindre_onglet_apparence(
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
    geo.zone_liste_apparence = inner;
    let hauteur_estimee = 520.0_f32;
    let max_defil = (hauteur_estimee - inner.h).max(0.0);
    ui.defilement_apparence = ui.defilement_apparence.clamp(0.0, max_defil);

    let sur = |zone: Zone| {
        survol.is_some_and(|[px, py]| inner.contient(px, py) && zone.contient(px, py))
    };

    decouper_zone(img, inner, densite);

    let mut cy = inner.y - ui.defilement_apparence;
    let y_depart = cy;
    let gap = 8.0;
    let w_g = ((inner.l - gap) * 0.50).floor();
    let w_d = (inner.l - gap - w_g).max(80.0);
    let x_d = inner.x + w_g + gap;

    // 1. En-tête du carrousel de thèmes : titre + Importer + Liste des thèmes (nouvelle fenêtre)
    let nb_themes = ui.catalogue_themes.len();
    let idx_actif = ui
        .catalogue_themes
        .iter()
        .position(|e| e.est_actif(reglages))
        .unwrap_or(0);
    let titre_th = if nb_themes > 0 {
        format!("THÈME · {}/{nb_themes}", idx_actif + 1)
    } else {
        "THÈME".to_string()
    };
    texte(
        toile,
        img,
        rep,
        &titre_th,
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy + 5.0,
        theme.accent,
        densite,
    );

    let w_gerer = 132.0;
    let w_imp = 88.0;
    let w_enl = 86.0;
    geo.bouton_gerer_themes = Zone::new(inner.droite() - w_gerer, cy, w_gerer, 22.0);
    geo.bouton_importer_theme = Zone::new(geo.bouton_gerer_themes.x - 5.0 - w_imp, cy, w_imp, 22.0);
    geo.bouton_en_ligne_themes =
        Zone::new(geo.bouton_importer_theme.x - 5.0 - w_enl, cy, w_enl, 22.0);

    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_en_ligne_themes,
        IconeParam::Reseau,
        "EN LIGNE",
        ui.modale_en_ligne_ouverte,
        sur(geo.bouton_en_ligne_themes),
        reglages.reseau_autorise,
        7.6,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer_theme,
        IconeParam::Importer,
        "IMPORTER",
        false,
        sur(geo.bouton_importer_theme),
        true,
        7.6,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_gerer_themes,
        IconeParam::Liste,
        "LISTE DES THÈMES ↗",
        ui.modale_themes_ouverte,
        sur(geo.bouton_gerer_themes),
        true,
        7.5,
        densite,
    );
    cy += 28.0;

    // 1 bis. Carrousel avec aperçu central pleine largeur + aperçus latéraux cliquables
    let h_car = 96.0;
    let w_nav = 24.0;
    let gap_car = 6.0;
    geo.carrousel_precedent = Zone::new(inner.x, cy + 12.0, w_nav, h_car - 24.0);
    geo.carrousel_suivant = Zone::new(inner.droite() - w_nav, cy + 12.0, w_nav, h_car - 24.0);
    let actif_nav = nb_themes > 1;
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.carrousel_precedent,
        "‹",
        false,
        actif_nav && sur(geo.carrousel_precedent),
        actif_nav,
        14.0,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.carrousel_suivant,
        "›",
        false,
        actif_nav && sur(geo.carrousel_suivant),
        actif_nav,
        14.0,
        densite,
    );

    let x_piste = geo.carrousel_precedent.droite() + gap_car;
    let w_piste = (geo.carrousel_suivant.x - gap_car - x_piste).max(160.0);

    if nb_themes > 0 {
        let w_centre = if nb_themes == 1 {
            w_piste
        } else {
            (w_piste * 0.58).floor().clamp(200.0, 380.0)
        };
        let w_cote = if nb_themes > 1 {
            ((w_piste - w_centre - 2.0 * gap_car) * 0.5).floor().max(52.0)
        } else {
            0.0
        };
        let x_centre = x_piste + if nb_themes > 1 { w_cote + gap_car } else { 0.0 };

        // Carte latérale gauche (thème précédent)
        if nb_themes > 1 {
            let idx_prev = (idx_actif + nb_themes - 1) % nb_themes;
            let z_g = Zone::new(x_piste, cy + 8.0, w_cote, h_car - 16.0);
            let surv_g = sur(z_g);
            cadre_theme(
                img,
                rep,
                theme,
                z_g,
                if surv_g { theme.surface_haute } else { theme.surface_ecran },
                if surv_g { theme.accent } else { theme.bord },
                1.0,
                theme.rayon_bouton,
            );
            let z_ap_g = Zone::new(z_g.x + 5.0, z_g.y + 5.0, (z_g.l - 10.0).max(20.0), 46.0);
            peindre_mini_lecteur_theme(
                img,
                rep,
                theme,
                z_ap_g,
                &ui.catalogue_themes[idx_prev],
                false,
                None,
                None,
            );
            texte_centre(
                toile,
                img,
                rep,
                &tronquer(&ui.catalogue_themes[idx_prev].fichier.nom, 11),
                &theme.police_sans,
                8.0,
                600.0,
                Zone::new(z_g.x + 2.0, z_ap_g.bas() + 4.0, z_g.l - 4.0, 16.0),
                if surv_g { theme.texte } else { theme.texte_discret },
                densite,
            );
            geo.carrousel_carte_gauche = Some((z_g, idx_prev));
        }

        // Carte centrale (thème actif mis en avant)
        let entree_c = &ui.catalogue_themes[idx_actif];
        let z_c = Zone::new(x_centre, cy, w_centre, h_car);
        lueur_rect(img, rep, theme, z_c, theme.accent, 0.35);
        cadre_theme(
            img,
            rep,
            theme,
            z_c,
            theme.accent_sombre_fond,
            theme.accent,
            1.5,
            theme.rayon_bouton,
        );

        let w_ap_c = (z_c.l * 0.42).floor().clamp(88.0, 132.0);
        let z_ap_c = Zone::new(z_c.x + 8.0, z_c.y + 8.0, w_ap_c, z_c.h - 16.0);
        let acc_courant = match reglages.mode_theme {
            ModeTheme::Sombre => reglages.accent_sombre,
            ModeTheme::Clair => reglages.accent_clair,
        };
        peindre_mini_lecteur_theme(
            img,
            rep,
            theme,
            z_ap_c,
            entree_c,
            true,
            Some(reglages.mode_theme),
            Some(acc_courant),
        );

        let z_btn_info = Zone::new(z_c.droite() - 25.0, z_c.y + 6.0, 19.0, 19.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            z_btn_info,
            "i",
            ui.info_theme_ouvert == Some(idx_actif),
            sur(z_btn_info),
            true,
            8.4,
            densite,
        );
        geo.bouton_info_theme_centre = Some((z_btn_info, idx_actif));

        let x_tc = z_ap_c.droite() + 9.0;
        let w_tc = (z_c.droite() - x_tc - 7.0).max(60.0);
        let w_titre = (z_btn_info.x - x_tc - 4.0).max(40.0);
        let max_ch = (w_titre / 6.2).max(9.0) as usize;
        texte(
            toile,
            img,
            rep,
            &tronquer(&entree_c.fichier.nom, max_ch),
            &theme.police_sans,
            11.0,
            700.0,
            x_tc,
            z_c.y + 7.0,
            theme.accent,
            densite,
        );
        texte(
            toile,
            img,
            rep,
            &tronquer(&ligne_sociale_theme(entree_c), (w_tc / 4.8).max(12.0) as usize),
            &theme.police_mono,
            7.4,
            600.0,
            x_tc,
            z_c.y + 23.0,
            theme.texte_discret,
            densite,
        );
        let badge = entree_c.badge();
        let z_badge = Zone::new(
            x_tc,
            z_c.y + 36.0,
            (badge.chars().count() as f32 * 5.2 + 10.0).min(w_tc),
            14.0,
        );
        cadre_theme(
            img,
            rep,
            theme,
            z_badge,
            theme.surface,
            theme.bord_fort,
            1.0,
            theme.rayon_bouton.min(3.0),
        );
        texte_centre(
            toile,
            img,
            rep,
            badge,
            &theme.police_mono,
            7.0,
            700.0,
            z_badge,
            theme.texte_secondaire,
            densite,
        );
        let desc = if entree_c.fichier.description.is_empty() {
            "Thème .binamptheme"
        } else {
            entree_c.fichier.description.as_str()
        };
        let l1_max = (w_tc / 4.9).max(12.0) as usize;
        let lignes_d = decouper_lignes_texte(desc, l1_max, 2);
        for (li, ld) in lignes_d.iter().enumerate() {
            texte(
                toile,
                img,
                rep,
                ld,
                &theme.police_sans,
                8.2,
                400.0,
                x_tc,
                z_c.y + 55.0 + li as f32 * 13.0,
                theme.texte_secondaire,
                densite,
            );
        }

        // Carte latérale droite (thème suivant)
        if nb_themes > 1 {
            let idx_next = (idx_actif + 1) % nb_themes;
            let z_dr = Zone::new(z_c.droite() + gap_car, cy + 8.0, w_cote, h_car - 16.0);
            let surv_dr = sur(z_dr);
            cadre_theme(
                img,
                rep,
                theme,
                z_dr,
                if surv_dr { theme.surface_haute } else { theme.surface_ecran },
                if surv_dr { theme.accent } else { theme.bord },
                1.0,
                theme.rayon_bouton,
            );
            let z_ap_d = Zone::new(z_dr.x + 5.0, z_dr.y + 5.0, (z_dr.l - 10.0).max(20.0), 46.0);
            peindre_mini_lecteur_theme(
                img,
                rep,
                theme,
                z_ap_d,
                &ui.catalogue_themes[idx_next],
                false,
                None,
                None,
            );
            texte_centre(
                toile,
                img,
                rep,
                &tronquer(&ui.catalogue_themes[idx_next].fichier.nom, 11),
                &theme.police_sans,
                8.0,
                600.0,
                Zone::new(z_dr.x + 2.0, z_ap_d.bas() + 4.0, z_dr.l - 4.0, 16.0),
                if surv_dr { theme.texte } else { theme.texte_discret },
                densite,
            );
            geo.carrousel_carte_droite = Some((z_dr, idx_next));
        }
    }
    cy += h_car + 6.0;

    // Indicateurs de position du carrousel (cliquables)
    if nb_themes > 1 {
        let w_pt = 16.0_f32;
        let gap_pt = 5.0_f32;
        let tot_pt = nb_themes as f32 * w_pt + (nb_themes - 1) as f32 * gap_pt;
        let x0_pt = inner.x + ((inner.l - tot_pt) * 0.5).max(0.0);
        for i in 0..nb_themes {
            let z_clic = Zone::new(x0_pt + i as f32 * (w_pt + gap_pt), cy - 2.0, w_pt, 10.0);
            let z_vis = Zone::new(z_clic.x, cy + 1.0, w_pt, if i == idx_actif { 4.0 } else { 3.0 });
            let col = if i == idx_actif {
                theme.accent
            } else if sur(z_clic) {
                theme.texte_secondaire
            } else {
                theme.bord_fort
            };
            rect_theme(img, rep, theme, z_vis, col, 2.0);
            geo.carrousel_points.push((z_clic, i));
        }
        cy += 11.0;
    }

    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 9.0;

    // 2. Commandes d'apparence propres au thème actif
    let est_papier = reglages.style_theme == StyleTheme::Papier;
    let est_kinetik = reglages.style_theme == StyleTheme::Kinetik;
    let est_nothing = reglages.style_theme == StyleTheme::Nothing;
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
    } else if est_kinetik {
        format!("PALETTE KINÉTIK · {}", reglages.palette_kinetik.etiquette())
    } else if est_nothing {
        "FORMAT · PORTRAIT NOTHING OS".to_string()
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
    } else if est_kinetik {
        let gap_pk = 4.0;
        let bw_pk = ((w_d - 2.0 * gap_pk) / 3.0).floor().max(48.0);
        for (i, pk) in PaletteKinetik::TOUTES.into_iter().enumerate() {
            let zp = Zone::new(x_d + i as f32 * (bw_pk + gap_pk), cy, bw_pk, 23.0);
            let actif_pk = reglages.palette_kinetik == pk;
            let lbl_pk = match pk {
                PaletteKinetik::PopGalerie => "POP",
                PaletteKinetik::NeonShibuya => "SHIBUYA",
                PaletteKinetik::CubisteGouache => "GOUACHE",
            };
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                zp,
                lbl_pk,
                actif_pk,
                sur(zp),
                true,
                7.6,
                densite,
            );
            // 4 micro-pastilles de la sous-palette en bordure basse du bouton
            let q = pk.quatuor(reglages.mode_theme);
            let x0_sw = zp.x + (zp.l - 22.0) * 0.5;
            for (k, c_sw) in q.into_iter().enumerate() {
                img.disque(
                    Disque::plein([x0_sw + 2.5 + k as f32 * 5.8, zp.bas() - 3.0], 2.0, c_sw, rep),
                    Melange::Normal,
                );
            }
            geo.boutons_palette_kinetik[i] = (zp, pk);
        }
    } else if est_nothing {
        let z_info_n = Zone::new(x_d, cy, w_d, 23.0);
        cadre_theme(img, rep, theme, z_info_n, theme.surface_ecran, theme.bord, 1.0, theme.rayon_bouton);
        img.disque(
            Disque::plein([z_info_n.x + 11.0, z_info_n.y + z_info_n.h * 0.5], 3.4, theme.accent, rep),
            Melange::Normal,
        );
        texte(
            toile,
            img,
            rep,
            "DISQUE ROUGE · NDOT · MATRICE LED",
            &theme.police_mono,
            8.0,
            700.0,
            z_info_n.x + 20.0,
            z_info_n.y + 6.5,
            theme.texte_secondaire,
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

    // 3. Décoration platine (.binampdeco) — carrousel compact d'aperçus + accès catalogue dédié
    let nb_decos = ui.catalogue_decos.len();
    let idx_deco_actif = ui
        .catalogue_decos
        .iter()
        .position(|e| e.est_actif(reglages))
        .unwrap_or(0);
    let titre_dc = if nb_decos > 0 {
        format!("DÉCORATION · {}/{nb_decos}", idx_deco_actif + 1)
    } else {
        "DÉCORATION".to_string()
    };
    texte(
        toile,
        img,
        rep,
        &titre_dc,
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy + 5.0,
        theme.accent,
        densite,
    );

    let w_gerer_d = 138.0;
    let w_imp_d = 96.0;
    geo.bouton_gerer_decos = Zone::new(inner.droite() - w_gerer_d, cy, w_gerer_d, 22.0);
    geo.bouton_importer_deco = Zone::new(geo.bouton_gerer_decos.x - 6.0 - w_imp_d, cy, w_imp_d, 22.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_importer_deco,
        IconeParam::Importer,
        "IMPORTER",
        false,
        sur(geo.bouton_importer_deco),
        true,
        7.8,
        densite,
    );
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_gerer_decos,
        IconeParam::Liste,
        "LISTE DES DÉCOS ↗",
        ui.modale_decos_ouverte,
        sur(geo.bouton_gerer_decos),
        true,
        7.6,
        densite,
    );
    cy += 27.0;

    let h_car_d = 70.0;
    let w_nav_d = 24.0;
    let gap_car_d = 6.0;
    geo.deco_precedent = Zone::new(inner.x, cy + 8.0, w_nav_d, h_car_d - 16.0);
    geo.deco_suivant = Zone::new(inner.droite() - w_nav_d, cy + 8.0, w_nav_d, h_car_d - 16.0);
    let actif_nav_d = nb_decos > 1;
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.deco_precedent,
        "‹",
        false,
        actif_nav_d && sur(geo.deco_precedent),
        actif_nav_d,
        14.0,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.deco_suivant,
        "›",
        false,
        actif_nav_d && sur(geo.deco_suivant),
        actif_nav_d,
        14.0,
        densite,
    );

    let x_piste_d = geo.deco_precedent.droite() + gap_car_d;
    let w_piste_d = (geo.deco_suivant.x - gap_car_d - x_piste_d).max(160.0);
    if nb_decos > 0 {
        let w_centre = if nb_decos == 1 {
            w_piste_d
        } else {
            (w_piste_d * 0.58).floor().clamp(200.0, 380.0)
        };
        let w_cote = if nb_decos > 1 {
            ((w_piste_d - w_centre - 2.0 * gap_car_d) * 0.5).floor().max(52.0)
        } else {
            0.0
        };
        let x_centre = x_piste_d + if nb_decos > 1 { w_cote + gap_car_d } else { 0.0 };

        if nb_decos > 1 {
            let idx_prev = (idx_deco_actif + nb_decos - 1) % nb_decos;
            let zg = Zone::new(x_piste_d, cy + 5.0, w_cote, h_car_d - 10.0);
            let surv_g = sur(zg);
            cadre_theme(
                img,
                rep,
                theme,
                zg,
                if surv_g { theme.surface_haute } else { theme.surface_ecran },
                if surv_g { theme.accent } else { theme.bord },
                1.0,
                theme.rayon_bouton,
            );
            let z_ap_g = Zone::new(zg.x + 5.0, zg.y + 4.0, (zg.l - 10.0).max(20.0), 34.0);
            peindre_apercu_deco(img, rep, theme, z_ap_g, &ui.catalogue_decos[idx_prev], reglages, false, densite);
            texte_centre(
                toile,
                img,
                rep,
                &tronquer(&ui.catalogue_decos[idx_prev].fichier.nom, 11),
                &theme.police_sans,
                7.8,
                600.0,
                Zone::new(zg.x + 2.0, z_ap_g.bas() + 3.0, zg.l - 4.0, 14.0),
                if surv_g { theme.texte } else { theme.texte_discret },
                densite,
            );
            geo.deco_carte_gauche = Some((zg, idx_prev));
        }

        // Carte centrale active (cliquable pour ouvrir finitions & catalogue)
        let entree_c = &ui.catalogue_decos[idx_deco_actif];
        let zc = Zone::new(x_centre, cy, w_centre, h_car_d);
        let surv_c = sur(zc);
        lueur_rect(img, rep, theme, zc, theme.accent, 0.30);
        cadre_theme(
            img,
            rep,
            theme,
            zc,
            if surv_c { theme.surface_haute } else { theme.accent_sombre_fond },
            theme.accent,
            1.4,
            theme.rayon_bouton,
        );
        geo.deco_carte_centre = zc;

        let w_ap_c = (zc.l * 0.34).floor().clamp(64.0, 96.0);
        let z_ap_c = Zone::new(zc.x + 7.0, zc.y + 7.0, w_ap_c, zc.h - 14.0);
        peindre_apercu_deco(img, rep, theme, z_ap_c, entree_c, reglages, true, densite);

        let x_tc = z_ap_c.droite() + 9.0;
        let w_tc = (zc.droite() - x_tc - 7.0).max(60.0);
        texte(
            toile,
            img,
            rep,
            &tronquer(&entree_c.fichier.nom, (w_tc / 6.2).max(10.0) as usize),
            &theme.police_sans,
            10.6,
            700.0,
            x_tc,
            zc.y + 7.0,
            theme.accent,
            densite,
        );
        let badge = entree_c.badge();
        let z_badge = Zone::new(
            x_tc,
            zc.y + 24.0,
            (badge.chars().count() as f32 * 5.2 + 10.0).min(w_tc),
            14.0,
        );
        cadre_theme(
            img,
            rep,
            theme,
            z_badge,
            theme.surface,
            theme.bord_fort,
            1.0,
            theme.rayon_bouton.min(3.0),
        );
        texte_centre(
            toile,
            img,
            rep,
            badge,
            &theme.police_mono,
            6.9,
            700.0,
            z_badge,
            theme.texte_secondaire,
            densite,
        );
        let fin_txt = resume_finition_deco(entree_c, reglages);
        texte(
            toile,
            img,
            rep,
            &tronquer(&fin_txt, (w_tc / 4.9).max(14.0) as usize),
            &theme.police_sans,
            8.2,
            500.0,
            x_tc,
            zc.y + 44.0,
            theme.texte_secondaire,
            densite,
        );

        if nb_decos > 1 {
            let idx_next = (idx_deco_actif + 1) % nb_decos;
            let zd = Zone::new(zc.droite() + gap_car_d, cy + 5.0, w_cote, h_car_d - 10.0);
            let surv_d = sur(zd);
            cadre_theme(
                img,
                rep,
                theme,
                zd,
                if surv_d { theme.surface_haute } else { theme.surface_ecran },
                if surv_d { theme.accent } else { theme.bord },
                1.0,
                theme.rayon_bouton,
            );
            let z_ap_d = Zone::new(zd.x + 5.0, zd.y + 4.0, (zd.l - 10.0).max(20.0), 34.0);
            peindre_apercu_deco(img, rep, theme, z_ap_d, &ui.catalogue_decos[idx_next], reglages, false, densite);
            texte_centre(
                toile,
                img,
                rep,
                &tronquer(&ui.catalogue_decos[idx_next].fichier.nom, 11),
                &theme.police_sans,
                7.8,
                600.0,
                Zone::new(zd.x + 2.0, z_ap_d.bas() + 3.0, zd.l - 4.0, 14.0),
                if surv_d { theme.texte } else { theme.texte_discret },
                densite,
            );
            geo.deco_carte_droite = Some((zd, idx_next));
        }
    }
    cy += h_car_d + 5.0;

    if nb_decos > 1 {
        let nb_pts = nb_decos.min(10);
        let w_pt = 14.0_f32;
        let gap_pt = 4.5_f32;
        let tot_pt = nb_pts as f32 * w_pt + (nb_pts - 1) as f32 * gap_pt;
        let x0_pt = inner.x + ((inner.l - tot_pt) * 0.5).max(0.0);
        for i in 0..nb_pts {
            let z_clic = Zone::new(x0_pt + i as f32 * (w_pt + gap_pt), cy - 2.0, w_pt, 10.0);
            let z_vis = Zone::new(z_clic.x, cy + 1.0, w_pt, if i == idx_deco_actif { 4.0 } else { 3.0 });
            let col = if i == idx_deco_actif {
                theme.accent
            } else if sur(z_clic) {
                theme.texte_secondaire
            } else {
                theme.bord_fort
            };
            rect_theme(img, rep, theme, z_vis, col, 2.0);
            geo.deco_points.push((z_clic, i));
        }
        cy += 11.0;
    }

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
    cy += 14.0;

    geo.hauteur_totale_apparence = (cy - y_depart).max(0.0);
    let max_reel = (geo.hauteur_totale_apparence - inner.h).max(0.0);
    ui.defilement_apparence = ui.defilement_apparence.clamp(0.0, max_reel);

    if max_reel > 1.0 {
        let x_sb = inner.droite() - 3.0;
        let ratio_h = (inner.h / geo.hauteur_totale_apparence.max(1.0)).clamp(0.18, 1.0);
        let h_sb = (inner.h * ratio_h).max(24.0);
        let t_sb = ui.defilement_apparence / max_reel;
        let y_sb = inner.y + t_sb * (inner.h - h_sb);
        rect_theme(img, rep, theme, Zone::new(x_sb, inner.y, 3.0, inner.h), theme.bord, 1.5);
        rect_theme(img, rep, theme, Zone::new(x_sb, y_sb, 3.0, h_sb), theme.accent, 1.5);
    }

    img.decouper(None);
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

/* ——— ONGLET 3 : SYSTÈME (LECTEUR, FENÊTRES, CODECS DÉPLOYABLE, RÉSEAU & MISES À JOUR) ——— */

#[allow(clippy::too_many_arguments)]
fn peindre_onglet_systeme(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    inner: Zone,
    reglages: &ReglagesBinamp,
    ui: &mut EtatUiParametres,
    etat_maj: &EtatMiseAJour,
    survol: Option<[f32; 2]>,
    densite: f32,
    geo: &mut GeometrieParametres,
) {
    geo.zone_liste_systeme = inner;
    let hauteur_estimee = if ui.codecs_deplies { 448.0_f32 } else { 332.0_f32 };
    let max_defil = (hauteur_estimee - inner.h).max(0.0);
    ui.defilement_systeme = ui.defilement_systeme.clamp(0.0, max_defil);

    let sur = |zone: Zone| {
        survol.is_some_and(|[px, py]| inner.contient(px, py) && zone.contient(px, py))
    };

    decouper_zone(img, inner, densite);

    let mut cy = inner.y - ui.defilement_systeme;
    let y_depart = cy;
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
    cy += 34.0;

    // 1 a. Mode réduit (mini-barre compacte)
    let w_mr = ((inner.l - 6.0) * 0.5).floor().max(110.0);
    let zmr_comp = Zone::new(inner.x, cy, w_mr, 24.0);
    let zmr_red = Zone::new(zmr_comp.droite() + 6.0, cy, inner.droite() - zmr_comp.droite() - 6.0, 24.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        zmr_comp,
        "LECTEUR COMPLET",
        !reglages.mode_leger,
        sur(zmr_comp),
        true,
        8.2,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        zmr_red,
        "MODE RÉDUIT",
        reglages.mode_leger,
        sur(zmr_red),
        true,
        8.2,
        densite,
    );
    geo.boutons_mode_reduit = [(zmr_comp, false), (zmr_red, true)];
    cy += 34.0;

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
    cy += 10.0;

    // 2. Sous-menu déployable : Codecs & Décodage audio
    let ffmpeg_ok = trouver_ffmpeg().is_some();
    let z_ent_cod = Zone::new(inner.x, cy, inner.l, 26.0);
    geo.bouton_entete_codecs = z_ent_cod;
    let surv_cod = sur(z_ent_cod);
    cadre_theme(
        img,
        rep,
        theme,
        z_ent_cod,
        if ui.codecs_deplies {
            theme.accent_sombre_fond
        } else if surv_cod {
            theme.surface_haute
        } else {
            theme.surface_ecran
        },
        if ui.codecs_deplies || surv_cod {
            theme.accent
        } else {
            theme.bord
        },
        1.0,
        theme.rayon_bouton,
    );
    let fleche_cod = if ui.codecs_deplies { "▾" } else { "▸" };
    texte(
        toile,
        img,
        rep,
        &format!("{fleche_cod}  CODECS & DÉCODAGE AUDIO"),
        &theme.police_mono,
        8.8,
        700.0,
        z_ent_cod.x + 9.0,
        z_ent_cod.y + 7.0,
        if ui.codecs_deplies {
            theme.accent
        } else {
            theme.texte
        },
        densite,
    );
    let resume_cod = format!(
        "{} · {}",
        reglages.codecs.preference.etiquette(),
        if ffmpeg_ok { "FFMPEG ✓" } else { "NATIF" }
    );
    texte(
        toile,
        img,
        rep,
        &resume_cod,
        &theme.police_mono,
        8.0,
        600.0,
        z_ent_cod.droite() - (resume_cod.chars().count() as f32 * 5.2 + 12.0),
        z_ent_cod.y + 7.0,
        theme.texte_secondaire,
        densite,
    );
    cy += 30.0;

    if ui.codecs_deplies {
        let h_box = 104.0;
        let z_box = Zone::new(inner.x, cy, inner.l, h_box);
        cadre_theme(
            img,
            rep,
            theme,
            z_box,
            theme.surface_ecran,
            theme.bord,
            1.0,
            theme.rayon_bouton,
        );
        let pad_c = 8.0;
        let ix = z_box.x + pad_c;
        let iw = z_box.l - 2.0 * pad_c;
        let mut iy = z_box.y + 8.0;

        // Choix du décodeur préféré
        let w_pr = ((iw - 12.0) / 3.0).floor();
        let w_pr_der = (iw - 12.0 - 2.0 * w_pr).max(70.0);
        for (i, pref) in PreferenceDecodeur::TOUS.into_iter().enumerate() {
            let wp = if i == 2 { w_pr_der } else { w_pr };
            let zp = Zone::new(ix + i as f32 * (w_pr + 6.0), iy, wp, 23.0);
            let dispo = pref != PreferenceDecodeur::FfmpegPrioritaire || ffmpeg_ok;
            bouton_texte(
                toile,
                img,
                rep,
                theme,
                zp,
                pref.etiquette(),
                reglages.codecs.preference == pref,
                dispo && sur(zp),
                dispo,
                8.0,
                densite,
            );
            geo.boutons_pref_decodeur[i] = (zp, pref);
        }
        iy += 27.0;

        texte(
            toile,
            img,
            rep,
            reglages.codecs.preference.description(),
            &theme.police_sans,
            8.8,
            500.0,
            ix,
            iy,
            theme.texte_secondaire,
            densite,
        );
        iy += 16.0;

        // Bascules Pistes audio vidéo + Gapless
        let w_opt = ((iw - 6.0) * 0.5).floor();
        geo.bouton_codecs_video = Zone::new(ix, iy, w_opt, 23.0);
        geo.bouton_codecs_gapless = Zone::new(ix + w_opt + 6.0, iy, iw - w_opt - 6.0, 23.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_codecs_video,
            if reglages.codecs.autoriser_video {
                "AUDIO VIDÉO : ON"
            } else {
                "AUDIO VIDÉO : OFF"
            },
            reglages.codecs.autoriser_video,
            sur(geo.bouton_codecs_video),
            true,
            8.0,
            densite,
        );
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_codecs_gapless,
            if reglages.codecs.gapless {
                "LECTURE GAPLESS : ON"
            } else {
                "LECTURE GAPLESS : OFF"
            },
            reglages.codecs.gapless,
            sur(geo.bouton_codecs_gapless),
            true,
            8.0,
            densite,
        );
        iy += 28.0;

        // État réel des moteurs détectés sur la machine
        let etat_moteurs = if cfg!(windows) {
            format!(
                "Moteurs : Symphonia ✓ · Media Foundation ✓ · FFmpeg {}",
                if ffmpeg_ok { "✓" } else { "absent" }
            )
        } else {
            format!(
                "Moteurs : Symphonia (intégré) ✓ · FFmpeg {}",
                if ffmpeg_ok { "détecté ✓" } else { "absent" }
            )
        };
        texte(
            toile,
            img,
            rep,
            &etat_moteurs,
            &theme.police_mono,
            7.8,
            500.0,
            ix,
            iy,
            theme.texte_discret,
            densite,
        );

        cy += h_box + 8.0;
    }

    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 10.0;

    // 3. Réseau & Mises à jour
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
    cy += 28.0;

    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 10.0;

    // 4. Modules & Catalogue GitHub (thèmes, décos, visus, FX)
    texte(
        toile,
        img,
        rep,
        "MODULES & CATALOGUE GITHUB (THÈMES · DÉCOS · VISUS · FX)",
        &theme.police_mono,
        9.0,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 16.0;

    let est_officiel = ui.champ_depot_texte.trim().is_empty()
        || ui
            .champ_depot_texte
            .trim()
            .eq_ignore_ascii_case(DEPOT_MODULES_OFFICIEL);
    let w_cat = 138.0;
    let w_off = if est_officiel { 0.0 } else { 74.0 };
    let gap_m = 6.0;
    let w_dep =
        (inner.l - w_cat - if w_off > 0.0 { w_off + gap_m } else { 0.0 } - gap_m).max(110.0);

    geo.champ_depot_modules = Zone::new(inner.x, cy, w_dep, 26.0);
    let bord_dep = if ui.champ_depot_actif_systeme {
        theme.accent
    } else if sur(geo.champ_depot_modules) {
        theme.bord_fort
    } else {
        theme.bord
    };
    cadre_theme(
        img,
        rep,
        theme,
        geo.champ_depot_modules,
        theme.surface_ecran,
        bord_dep,
        if ui.champ_depot_actif_systeme { 1.4 } else { 1.0 },
        theme.rayon_bouton,
    );
    let max_c_dep = ((w_dep - 16.0) / 6.2).floor().max(12.0) as usize;
    let txt_dep = if ui.champ_depot_texte.is_empty() {
        if ui.champ_depot_actif_systeme {
            "|".to_string()
        } else {
            DEPOT_MODULES_OFFICIEL.to_string()
        }
    } else if ui.champ_depot_actif_systeme {
        format!("{}|", tronquer(&ui.champ_depot_texte, max_c_dep.saturating_sub(1)))
    } else {
        tronquer(&ui.champ_depot_texte, max_c_dep)
    };
    texte(
        toile,
        img,
        rep,
        &txt_dep,
        &theme.police_mono,
        8.8,
        500.0,
        geo.champ_depot_modules.x + 8.0,
        geo.champ_depot_modules.y + 7.0,
        if ui.champ_depot_texte.is_empty() && !ui.champ_depot_actif_systeme {
            theme.texte_discret
        } else {
            theme.texte
        },
        densite,
    );

    let mut xm = geo.champ_depot_modules.droite() + gap_m;
    if w_off > 0.0 {
        geo.bouton_depot_officiel = Zone::new(xm, cy, w_off, 26.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_depot_officiel,
            "OFFICIEL",
            false,
            sur(geo.bouton_depot_officiel),
            true,
            7.6,
            densite,
        );
        xm = geo.bouton_depot_officiel.droite() + gap_m;
    }

    geo.bouton_catalogue_en_ligne = Zone::new(xm, cy, w_cat, 26.0);
    bouton_icone_sobre(
        toile,
        img,
        rep,
        theme,
        geo.bouton_catalogue_en_ligne,
        IconeParam::Reseau,
        "CATALOGUE EN LIGNE",
        ui.modale_en_ligne_ouverte,
        sur(geo.bouton_catalogue_en_ligne),
        reglages.reseau_autorise,
        7.8,
        densite,
    );
    cy += 32.0;

    let aide_dep = if !reglages.reseau_autorise {
        "Activez le réseau ci-dessus pour parcourir et installer des modules depuis GitHub."
    } else {
        "Dépôt GitHub (utilisateur/depot ou URL). Aucun scan automatique : ouvert uniquement à la demande."
    };
    texte(
        toile,
        img,
        rep,
        aide_dep,
        &theme.police_sans,
        9.0,
        400.0,
        inner.x,
        cy,
        theme.texte_discret,
        densite,
    );
    cy += 20.0;

    geo.hauteur_totale_systeme = (cy - y_depart).max(0.0);
    let max_reel = (geo.hauteur_totale_systeme - inner.h).max(0.0);
    ui.defilement_systeme = ui.defilement_systeme.clamp(0.0, max_reel);

    img.decouper(None);
}
