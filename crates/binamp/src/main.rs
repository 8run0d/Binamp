//! Point d'entrée CLI et fenêtre desktop de Binamp.

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod acces;
mod app;
mod assignations;
mod catalogue_en_ligne;
mod decorations;
mod diagnostic;
mod ipc;
mod maj;
mod menu_visu;
mod menus_contextuels;
mod midi;
mod modale_export;
mod modale_tags;
mod mpris;
mod panneau_parametres;
mod panneau_playlist;
mod reglages;

use app::{BinampApp, OptionsApp};
use binamp_audio::ModeBandesEq;
use binamp_visuel::{
    ModeFormeOnde, ModeVisualiseur, PaletteKinetik, PaletteVisu, RackFxId, StyleCassette,
    StyleTheme, TypeDecoration,
};
use hote::{capturer, lancer, OptionsFenetre};
use ipc::MessageIpc;
use std::env;
use std::path::PathBuf;

/// Convertit un argument CLI (chemin local ou URI `file://...` avec `%XX`) en `PathBuf`.
fn chemin_depuis_arg(brut: &str) -> PathBuf {
    let nettoye = if let Some(reste) = brut.strip_prefix("file://") {
        let sans_hote = reste.strip_prefix("localhost").unwrap_or(reste);
        decoder_pourcent(sans_hote)
    } else {
        brut.to_string()
    };
    let p = PathBuf::from(&nettoye);
    if p.is_absolute() {
        p
    } else {
        env::current_dir().map(|d| d.join(&p)).unwrap_or(p)
    }
}

fn decoder_pourcent(s: &str) -> String {
    let octets = s.as_bytes();
    let mut sortie = Vec::with_capacity(octets.len());
    let mut i = 0;
    while i < octets.len() {
        if octets[i] == b'%' && i + 2 < octets.len() {
            if let (Some(h), Some(l)) = (val_hex(octets[i + 1]), val_hex(octets[i + 2])) {
                sortie.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        sortie.push(octets[i]);
        i += 1;
    }
    String::from_utf8_lossy(&sortie).into_owned()
}

fn val_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Retourne la ligne de version homogène de Binamp et du moteur BVue.
fn ligne_version() -> String {
    format!(
        "binamp {} — {}",
        env!("CARGO_PKG_VERSION"),
        hote::version_moteur()
    )
}

fn afficher_aide() {
    println!(
        "Binamp — lecteur audio desktop natif BVue\n\n\
         Usage :\n\
           binamp [FICHIERS/DOSSIERS...]     Ouvre Binamp (ou ajoute à l'instance en cours)\n\
           binamp --leger                    Ouvre directement en variante légère / compacte\n\
           binamp --play-pause               Bascule lecture / pause sur l'instance en cours\n\
           binamp --suivant | --precedent    Piste suivante ou précédente (IPC)\n\
           binamp --stop                     Arrête la lecture (IPC)\n\
           binamp --capture F.png [OPTIONS]  Capture hors écran (aucune fenêtre ouverte)\n\
             --taille LxH                    Dimensions de la capture (défaut 1360x820)\n\
             --t S                           Temps simulé en mode démo (défaut 0.25)\n\
             --demo                          Données et signal de démonstration\n\
             --params                        Affiche le panneau Paramètres\n\
             --clair                         Mode clair
             --sombre                        Mode sombre
             --theme classique|papier|hifi|golden-hifi|kinetik|nothing  Thème visuel\n\
             --mode-visu decibel|constellation|pulsar|cosmos|flux|grille3d|polygones|sinusoides|sismographe|relief|spectro|fft|oscillo\n\
             --palette accent|mono|nb|duo|gradient|halo\n\
           binamp --version | -V             Affiche la version de Binamp et du moteur BVue\n\
           binamp --aide                     Affiche cette aide\n\n\
         Raccourcis clavier :\n\
           Espace : Lecture/Pause · ←/→ : ±5 s · ↑/↓ : Volume · N/P : Suivant/Précédent\n\
           M : Muet · S : Aléatoire · R : Répétition · V : Visualisation · C : Palette visu · L : Mode réduit\n\
           1/2/3/4 : Masquer/Afficher Visu, Rack FX, Playlist, Paramètres · Ctrl+F : Filtrer · Ctrl+O : Ouvrir"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut opts = OptionsApp::default();
    let mut capture: Option<String> = None;
    let mut largeur = 1360_u32;
    let mut hauteur = 820_u32;
    let mut temps_capture = 0.25_f32;
    let mut cmd_ipc: Option<MessageIpc> = None;
    let mut remplacer = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--aide" | "-h" | "--help" => {
                afficher_aide();
                return;
            }
            "--version" | "-V" => {
                println!("{}", ligne_version());
                return;
            }
            "--leger" => opts.forcer_leger = true,
            "--demo" => opts.mode_demo = true,
            "--params" => opts.ouvrir_parametres = true,
            "--fenetre-params" => {
                opts.ouvrir_parametres = true;
                opts.mode_parametres_seul = true;
            }
            "--params-controles" => {
                opts.ouvrir_parametres = true;
                opts.onglet_params_initial = 1;
            }
            "--params-systeme" => {
                opts.ouvrir_parametres = true;
                opts.onglet_params_initial = 2;
            }
            "--params-codecs" => {
                opts.ouvrir_parametres = true;
                opts.onglet_params_initial = 2;
                opts.ouvrir_codecs = true;
            }
            "--modale-themes" => {
                opts.ouvrir_parametres = true;
                opts.onglet_params_initial = 0;
                opts.ouvrir_modale_themes = true;
            }
            "--catalogue-themes" => {
                opts.mode_catalogue_themes_seul = true;
            }
            "--catalogue-decos" => {
                opts.mode_catalogue_decos_seul = true;
            }
            "--catalogue-en-ligne" => {
                opts.mode_catalogue_en_ligne_seul = true;
            }
            "--fenetre-export" => {
                opts.ouvrir_export = true;
                opts.mode_export_seul = true;
            }
            "--fenetre-apropos" => {
                opts.ouvrir_aide = true;
                opts.mode_apropos_seul = true;
            }
            "--menu-app" => {
                opts.ouvrir_menu_app = true;
            }
            "--info-theme" => {
                opts.ouvrir_parametres = true;
                opts.onglet_params_initial = 0;
                opts.ouvrir_info_theme = Some(3);
            }
            "--vitesse-popover" => opts.ouvrir_popover_vitesse = true,
            "--sans-visu-fx" => opts.masquer_visu_fx = true,
            "--ordre-pl-gauche" => opts.playlist_sous_controles = true,
            "--vitesse" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    if let Ok(v) = s.parse::<f32>() {
                        opts.vitesse_initiale = Some(v.clamp(0.25, 2.0));
                    }
                }
            }
            "--maj-demo" => opts.simuler_maj_dispo = true,
            "--menu-visu" => opts.ouvrir_menu_visu = true,
            "--plein-ecran" => opts.ouvrir_plein_ecran = true,
            "--tags" => opts.ouvrir_tags = true,
            "--aide-modale" => opts.ouvrir_aide = true,
            "--clair" => opts.forcer_clair = true,
            "--sombre" => opts.forcer_sombre = true,
            "--theme" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.style_theme_initial = match s.to_ascii_lowercase().as_str() {
                        "classique" | "binamp" => Some(StyleTheme::Classique),
                        "papier" | "paper" => Some(StyleTheme::Papier),
                        "hifi" | "hi-fi" | "metal" => Some(StyleTheme::Hifi),
                        "golden" | "golden-hifi" | "goldenhifi" | "gold" | "or" => {
                            Some(StyleTheme::GoldenHifi)
                        }
                        "kinetik" | "kinetic" | "okazz" | "picasso" => Some(StyleTheme::Kinetik),
                        "nothing" | "nos" | "dot" | "portrait" => Some(StyleTheme::Nothing),
                        _ => None,
                    };
                }
            }
            "--palette-kinetik" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.palette_kinetik_initiale = match s.to_ascii_lowercase().as_str() {
                        "pop" | "galerie" | "pop-galerie" => Some(PaletteKinetik::PopGalerie),
                        "shibuya" | "neon" | "neon-shibuya" => Some(PaletteKinetik::NeonShibuya),
                        "gouache" | "cubiste" | "cubiste-gouache" => {
                            Some(PaletteKinetik::CubisteGouache)
                        }
                        _ => None,
                    };
                }
            }
            "--theme-fichier" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.theme_fichier_initial = Some(chemin_depuis_arg(s));
                }
            }
            "--deco" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.decoration_initiale = match s.to_ascii_lowercase().as_str() {
                        "disque" | "cd" | "vinyle" => Some(TypeDecoration::Disque),
                        "cassette" | "tape" => Some(TypeDecoration::Cassette),
                        "vertical" | "lecteur" | "hifi" => Some(TypeDecoration::LecteurVertical),
                        "carte" | "carte-perforee" | "perforee" | "accordeon" => {
                            Some(TypeDecoration::CartePerforee)
                        }
                        "image" | "fixe" | "image-fixe" | "miniature" => {
                            Some(TypeDecoration::ImageFixe)
                        }
                        "full" | "full-theme" | "fulltheme" | "piste" => {
                            Some(TypeDecoration::FullTheme)
                        }
                        "aucune" | "sans" | "none" => Some(TypeDecoration::Aucune),
                        _ => None,
                    };
                }
            }
            "--cassette" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.style_cassette_initial = match s.to_ascii_lowercase().as_str() {
                        "creme" | "vintage" | "type1" => Some(StyleCassette::CremeVintage),
                        "chrome" | "studio" | "type2" => Some(StyleCassette::ChromeStudio),
                        "fumee" | "transparente" => Some(StyleCassette::FumeeTransparente),
                        _ => None,
                    };
                }
            }
            "--ms" => opts.forcer_ms = true,
            "--fx" | "--fx-tous" => opts.ouvrir_effets = true,
            "--fx-selecteur" => opts.ouvrir_selecteur_fx = true,
            "--export" => opts.ouvrir_export = true,
            "--fx-zoom" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.zoom_fx_initial = match s.to_ascii_lowercase().as_str() {
                        "eq" | "egaliseur" => Some(RackFxId::Egaliseur),
                        "spatial" | "stereo" => Some(RackFxId::Spatial),
                        "vulf" | "comp" | "compresseur" => Some(RackFxId::Compresseur),
                        "tonalite" | "ton" | "accordeur" => Some(RackFxId::Tonalite),
                        _ => None,
                    };
                }
            }
            "--eq-presets" => opts.ouvrir_presets_eq = true,
            "--menu-disque" => opts.ouvrir_menu_disque = true,
            "--eq-bandes" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.mode_eq_initial = match s.as_str() {
                        "5" => Some(ModeBandesEq::Bandes5),
                        "10" => Some(ModeBandesEq::Bandes10),
                        "20" => Some(ModeBandesEq::Bandes20),
                        _ => None,
                    };
                }
            }
            "--mode-onde" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.mode_onde_initial = match s.to_ascii_lowercase().as_str() {
                        "piste" => Some(ModeFormeOnde::PisteComplete),
                        "onde" | "horizontale" => Some(ModeFormeOnde::OndeHorizontale),
                        "stereo" | "dedouble" => Some(ModeFormeOnde::OndeStereo),
                        "vu" | "vumetre" => Some(ModeFormeOnde::Vumetre),
                        "barres" => Some(ModeFormeOnde::BarresDynamiques),
                        _ => None,
                    };
                }
            }
            "--remplacer" => remplacer = true,
            "--ajouter" => opts.ne_pas_lancer_initial = true,
            "--play-pause" => cmd_ipc = Some(MessageIpc::PlayPause),
            "--stop" => cmd_ipc = Some(MessageIpc::Stop),
            "--suivant" => cmd_ipc = Some(MessageIpc::Suivant),
            "--precedent" => cmd_ipc = Some(MessageIpc::Precedent),
            "--capture" => {
                i += 1;
                if let Some(f) = args.get(i) {
                    capture = Some(f.clone());
                }
            }
            "--taille" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    if let Some((ls, hs)) = s.split_once('x') {
                        if let (Ok(l), Ok(h)) = (ls.parse(), hs.parse()) {
                            largeur = l;
                            hauteur = h;
                        }
                    }
                }
            }
            "--t" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    if let Ok(v) = s.parse() {
                        temps_capture = v;
                    }
                }
            }
            "--mode-visu" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.mode_visu_initial = ModeVisualiseur::depuis_cli(s);
                }
            }
            "--palette" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    opts.palette_visu_initial = match s.to_ascii_lowercase().as_str() {
                        "accent" => Some(PaletteVisu::Accent),
                        "mono" | "monochrome" => Some(PaletteVisu::Monochrome),
                        "nb" | "n&b" | "bw" => Some(PaletteVisu::NoirEtBlanc),
                        "duo" => Some(PaletteVisu::Duo),
                        "grad" | "gradient" => Some(PaletteVisu::Gradient),
                        "halo" | "halorealiste" => Some(PaletteVisu::HaloRealiste),
                        _ => None,
                    };
                }
            }
            "--riche" => opts.forcer_riche = true,
            autre if !autre.starts_with("--") => {
                opts.chemins_initiaux.push(chemin_depuis_arg(autre));
            }
            _ => {}
        }
        i += 1;
    }

    // Mode capture hors écran (aucune fenêtre)
    if let Some(fichier) = capture {
        opts.sans_services = true;
        if opts.forcer_leger && largeur == 1360 && hauteur == 820 {
            largeur = 760;
            hauteur = 66;
        }
        if let Err(err) = capturer(
            move |toile, _| BinampApp::nouvelle(toile, opts),
            largeur,
            hauteur,
            1.0,
            temps_capture,
            1.0 / 60.0,
            &[],
            &fichier,
        ) {
            eprintln!("erreur capture : {err}");
            std::process::exit(1);
        }
        return;
    }

    // Pilotage d'une instance déjà ouverte par IPC
    if let Some(msg) = cmd_ipc {
        if ipc::envoyer_instance_active(&msg).is_some() {
            return;
        }
        eprintln!("Aucune instance Binamp active.");
        std::process::exit(1);
    }

    if !opts.chemins_initiaux.is_empty() && !opts.mode_demo {
        let msg = MessageIpc::Ouvrir {
            chemins: opts.chemins_initiaux.clone(),
            remplacer,
            lancer: !opts.ne_pas_lancer_initial,
        };
        if ipc::envoyer_instance_active(&msg).is_some() {
            return;
        }
    }

    diagnostic::installer(&ligne_version());
    diagnostic::noter_etape("Chargement des reglages");

    let reglages_init = if opts.mode_demo {
        let mut r = reglages::ReglagesBinamp::default();
        if opts.masquer_visu_fx {
            r.panneaux.playlist = reglages::EtatPanneau::Ancre;
        } else {
            r.panneaux.visu = reglages::EtatPanneau::Ancre;
            r.panneaux.fx = reglages::EtatPanneau::Ancre;
            r.panneaux.playlist = reglages::EtatPanneau::Ancre;
        }
        if opts.forcer_leger {
            r.mode_leger = true;
        }
        r
    } else {
        let mut r = reglages::ReglagesBinamp::charger();
        if opts.forcer_leger {
            r.mode_leger = true;
        }
        r
    };
    let masquer_deco = reglages_init.decorations.masquer_par_defaut;
    let [w_init, h_init] = reglages_init.taille_fenetre_ideale(
        reglages::ReglagesBinamp::LARGEUR_1COL_DEFAUT,
        reglages::ReglagesBinamp::LARGEUR_2COL_DEFAUT,
        false,
        false,
    );
    let mode_decorations = if masquer_deco {
        hote::ModeDecorations::Sans
    } else {
        hote::ModeDecorations::Adaptatif
    };
    let options_fenetre = OptionsFenetre {
        titre: "Binamp".into(),
        maximisee: false,
        decorations: mode_decorations.natives(),
        mode_decorations: Some(mode_decorations),
        taille_initiale: Some((w_init, h_init)),
        icone: hote::IconeFenetre::depuis_png(include_bytes!("../../../outils/binamp-64.png")),
        nom: Some("binamp".into()),
        accessible: true,
        ..Default::default()
    };

    diagnostic::noter_etape("Ouverture fenetre et GPU (hote::lancer)");

    match lancer(options_fenetre, move |toile, _| {
        diagnostic::noter_etape("Initialisation BinampApp (audio, bibliotheque, packs)");
        diagnostic::noter_releve_gpu();
        let app = BinampApp::nouvelle(toile, opts);
        diagnostic::noter_etape("Binamp pret");
        app
    }) {
        Ok(()) => diagnostic::noter_etape("Arret normal"),
        Err(err) => {
            diagnostic::signaler_echec(&err, &format!("hote::lancer a échoué : {err}"));
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_inclut_binamp_et_moteur_bvue() {
        let v = ligne_version();
        assert!(
            v.starts_with(&format!("binamp {} — BVue ", env!("CARGO_PKG_VERSION"))),
            "format de version inattendu : {v}"
        );
        assert!(v.contains(hote::VERSION));
        assert!(v.contains(hote::COMMIT));
    }
}
