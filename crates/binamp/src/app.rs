//! Application desktop BVue `Binamp` : fenêtre mère modulaire, fenêtres filles détachables,
//! variante légère/compacte, raccourcis clavier, IPC et MPRIS2.

use crate::acces::{
    self, ContexteAcces, ID_BTN_ALEATOIRE, ID_BTN_PLAY_PAUSE, ID_BTN_PRECEDENT, ID_BTN_REPETITION,
    ID_BTN_STOP, ID_BTN_SUIVANT, ID_POSITION, ID_RECHERCHE, ID_VOLUME,
};
use crate::assignations::{
    canonique_nommee, canonique_texte, ActionRaccourci, BoutonSourisAssign, CibleApprentissage,
    CibleContinueMidi, Declencheur, SourceContinueMidi,
};
use crate::catalogue_en_ligne::{
    installer_module_en_ligne_sync, normaliser_depot_github, scanner_depot_github_sync,
    EtatCatalogueEnLigne, FiltreCatalogueEnLigne, ModuleEnLigne, ModuleInstalle,
    ResultatScanCatalogue, DEPOT_MODULES_OFFICIEL,
};
use crate::decorations::{CleMod, RegleDecorations};
use crate::ipc::{self, MessageIpc};
use crate::maj::{
    horodatage_unix_sec, ouvrir_url_navigateur, telecharger_et_lancer_maj_windows,
    verifier_mise_a_jour_sync, EtatMiseAJour, InfoMiseAJour, DELAI_VERIF_DIFFERE_SEC,
    INTERVALLE_VERIF_AUTO_SEC,
};
use crate::menu_visu::{
    clic_menu_visu, peindre_menu_visu, ActionMenuVisu, EtatMenuVisu, GeometrieMenuVisu,
};
use crate::menus_contextuels::{
    clic_menu_contextuel, peindre_menu_contextuel, ActionMenuContextuel, GeometrieMenuContextuel,
    MenuContextuel,
};
use crate::midi::{EvenementMidi, ServiceMidi};
use crate::modale_export::{
    clic_modale_export, formater_taille_si, peindre_fenetre_export, ActionModaleExport,
    EtatModaleExport, GeometrieModaleExport, InfosSourceExport, PorteeExport, ProgresExport,
};
use crate::modale_tags::{
    peindre_fenetre_apropos, peindre_modale_tags, EtatModaleTags, GeometrieModaleTags,
};
use crate::mpris::{self, CommandeMpris, EtatMpris};
use crate::panneau_parametres::{
    budget_depuis_x, peindre_fenetre_catalogue_decos, peindre_fenetre_catalogue_en_ligne,
    peindre_fenetre_catalogue_themes, peindre_modale_info_theme, peindre_parametres,
    EtatUiParametres, GeometrieModaleDecos, GeometrieModaleEnLigne, GeometrieModaleInfoTheme,
    GeometrieModaleThemes, GeometrieParametres, OngletParametres,
};
use crate::panneau_playlist::{peindre_playlist, EtatPlaylistUi, GeometriePlaylist};
use crate::reglages::{
    charger_ressources_paquet, dossier_decos, dossier_themes, dossier_visus, exporter_fichier_deco,
    exporter_fichier_theme, exporter_fichier_visu, importer_fichier_deco, importer_fichier_fx,
    importer_fichier_theme, importer_fichier_visu, lister_catalogue_decos, lister_catalogue_themes,
    lister_decos_utilisateur, lister_fx_utilisateur, lister_visus_utilisateur,
    retirer_deco_utilisateur, retirer_theme_utilisateur, EntreeDecoInstalle, EntreeThemeInstalle,
    EtatPanneau, PanneauContenu, PanneauId, PresetEqPerso, ReglagesBinamp, SauvegardeDifferee,
    SourceDeco, SourceTheme, ZoneAncrage,
};
use binamp_audio::{
    appliquer_config_codecs, est_conteneur_video, exporter_piste_detaille,
    forme_onde_demonstration, nom_fichier_export, trame_demonstration, trouver_ffmpeg,
    EtapeExport, EtatLecture, FormeOndePiste, FormatExportAudio, InfosFlux, InstantaneMoteur,
    ModeBandesEq, MoteurAudio, OptionsExport, PreferenceDecodeur, PrereglageEq, PresetCompresseur,
    ReglageEq, TrameAnalyse,
};
use binamp_biblio::{
    appliquer_masque_disque_cd, charger_pochette_disque, est_fichier_video, extraire_boucle_video,
    generer_pochette_demo, BoucleVideo, Playlist,
};
use binamp_visuel::{
    bouton_texte, cadre, cadre_materiel, cadre_theme,
    clic_droit_panneau_fx, clic_panneau_fx, clic_rack_fx_seul, echantillonner_pochette_oled_16x16,
    enregistrer_polices, entete_modale, entete_panneau, glisser_egaliseur, glisser_potard_effet,
    grip_perfore, ligne, lueur_rect, mettre_a_jour_sprites_golden_hifi,
    mettre_a_jour_textures_metal, mettre_a_jour_textures_papier,
    molette_egaliseur, molette_rack_effets, ombre_portee_theme, onglet_minimal,
    peindre_barre_legere, peindre_barre_legere_golden_hifi, peindre_brossage_plaque_hifi,
    peindre_calques_media,
    peindre_finition_plaque_hifi, peindre_fond_alu_alpha,
    peindre_fond_jaquette_full_theme, peindre_fond_media, peindre_grain_ecriture_papier,
    peindre_logo_binamp,
    peindre_lumiere_papier, peindre_module_visu, peindre_neuf_tranches, peindre_panneau_fx,
    peindre_pate_papier_alpha, peindre_popover_vitesse, peindre_rack_fx_seul,
    peindre_relief_papier, peindre_transport, poignet_redim_perfore, rect, rect_theme, texte,
    texte_centre, valeur_norm_effet, vitesse_depuis_x, ActionEq, ActionPanneauFx, AffichageRackFx,
    BanqueMediasGpu, BudgetGraphique, CurseurEffetActif, CurseurEqActif, DonneesTransport,
    EtatDisque, EtatRacksFx, EtatVisualiseur, FichierTheme, GeometrieLegere, GeometriePanneauFx,
    GeometriePopoverVitesse, GeometrieRackSeul, GeometrieTransport, GeometrieVisu,
    JeuTexturesMetal, JeuTexturesPapier, ModeFormeOnde, ModeRotationVisu, ModeTheme,
    ModeVisualiseur, NiveauPapier, OptionsDisque, PalettePiste, PaletteVisu, PlanCalque, RackFxId,
    SourceJaquette, StyleCassette, StyleTheme, TextureEcriture, ThemeBinamp, TypeDecoration, Zone,
    EXTENSION_DECO,
    PaletteKinetik,
    EXTENSION_FX, EXTENSION_THEME, EXTENSION_VISU,
};
use glam::camera::rh::proj::directx::orthographic;
use hote::{
    demander_fenetre, fenetre_agrandie, fenetre_decoree, fenetre_plein_ecran, Application, Bord,
    Bouton, Curseur, DemandeFenetre, Evenement, FilleDeclaree, ModeDecorations, Modificateurs,
    Modificatrice, Nommee, PhaseContact, PressePapiers, Reveil, Taille, ZoneFenetre,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;
use toile::{Couleur, Disque, FormatTexture, Image, Melange, Texture, Toile};

const ID_FENETRE_THEMES: &str = "catalogue-themes";
const ID_FENETRE_DECOS: &str = "catalogue-decos";
const ID_FENETRE_EN_LIGNE: &str = "catalogue-en-ligne";
const ID_FENETRE_EXPORT: &str = "enregistrer-sous";
const ID_FENETRE_APROPOS: &str = "a-propos";

/// Signature structurelle de la mise en page de la fenêtre mère permettant de ne demander un
/// redimensionnement automatique que lors d'un vrai changement de vues ou de mode (jamais en
/// boucle contre un redimensionnement manuel de l'utilisateur).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CleTailleAuto {
    mode_leger: bool,
    masque_barre: bool,
    style_theme: StyleTheme,
    nb_gauche: u8,
    nb_droite: u8,
    visu_ancre: bool,
    fx_ancre: bool,
    playlist_ancre: bool,
    nb_racks_fx: u8,
    modale_parametres: bool,
    modale_tags: bool,
}

impl CleTailleAuto {
    fn depuis(r: &ReglagesBinamp, modale_tags: bool) -> Self {
        let (pg, pd) = r.panneaux.ancres_par_zone();
        let nb_racks = if r.racks_fx.zoom.is_some() {
            1
        } else {
            r.racks_fx.visibles_dans_panneau().len()
        };
        Self {
            mode_leger: r.mode_leger,
            masque_barre: r.decorations.masquer_par_defaut,
            style_theme: r.style_theme,
            nb_gauche: pg.len() as u8,
            nb_droite: pd.len() as u8,
            visu_ancre: r.panneaux.visu == EtatPanneau::Ancre,
            fx_ancre: r.panneaux.fx == EtatPanneau::Ancre,
            playlist_ancre: r.panneaux.playlist == EtatPanneau::Ancre,
            nb_racks_fx: nb_racks as u8,
            modale_parametres: r.panneaux.parametres == EtatPanneau::Ancre,
            modale_tags,
        }
    }

    fn est_deux_colonnes(self) -> bool {
        !self.mode_leger && !self.style_theme.est_portrait() && self.nb_gauche > 0 && self.nb_droite > 0
    }
}

/// Options de création de l'application (réelle ou capture hors écran).
#[derive(Clone, Debug, Default)]
pub struct OptionsApp {
    pub chemins_initiaux: Vec<PathBuf>,
    pub forcer_leger: bool,
    pub mode_demo: bool,
    pub ouvrir_parametres: bool,
    pub onglet_params_initial: u8,
    pub ouvrir_modale_themes: bool,
    pub mode_catalogue_themes_seul: bool,
    pub mode_catalogue_decos_seul: bool,
    pub mode_catalogue_en_ligne_seul: bool,
    pub mode_parametres_seul: bool,
    pub mode_export_seul: bool,
    pub mode_apropos_seul: bool,
    pub ouvrir_menu_app: bool,
    pub ouvrir_info_theme: Option<usize>,
    pub ouvrir_codecs: bool,
    pub ouvrir_popover_vitesse: bool,
    pub masquer_visu_fx: bool,
    pub playlist_sous_controles: bool,
    pub vitesse_initiale: Option<f32>,
    pub simuler_maj_dispo: bool,
    pub ouvrir_menu_visu: bool,
    pub ouvrir_plein_ecran: bool,
    pub ouvrir_tags: bool,
    pub ouvrir_aide: bool,
    pub forcer_clair: bool,
    pub forcer_sombre: bool,
    pub style_theme_initial: Option<StyleTheme>,
    pub palette_kinetik_initiale: Option<PaletteKinetik>,
    pub theme_fichier_initial: Option<PathBuf>,
    pub decoration_initiale: Option<TypeDecoration>,
    pub style_cassette_initial: Option<StyleCassette>,
    pub forcer_riche: bool,
    pub forcer_ms: bool,
    pub ouvrir_effets: bool,
    pub ouvrir_selecteur_fx: bool,
    pub ouvrir_export: bool,
    pub zoom_fx_initial: Option<RackFxId>,
    pub ouvrir_presets_eq: bool,
    pub ouvrir_menu_disque: bool,
    pub mode_eq_initial: Option<ModeBandesEq>,
    pub mode_onde_initial: Option<ModeFormeOnde>,
    pub mode_visu_initial: Option<ModeVisualiseur>,
    pub palette_visu_initial: Option<PaletteVisu>,
    pub detacher_initial: Vec<PanneauId>,
    pub ne_pas_lancer_initial: bool,
    pub sans_services: bool,
}

#[derive(Clone, Debug)]
enum ResultatDialogue {
    Ajouter { chemins: Vec<PathBuf>, lancer_direct: bool },
    OuvrirPlaylist(PathBuf),
    SauverPlaylist(PathBuf),
    ExporterPiste(PathBuf),
    ExporterPlaylist(PathBuf),
    ChoisirSourceExport(PathBuf),
    ImporterTheme(PathBuf),
    ExporterTheme(PathBuf),
    ImporterDeco(PathBuf),
    ExporterDeco(PathBuf),
    ImporterVisu(PathBuf),
    ExporterVisu(PathBuf),
}

/// Animation fluide simulant la motorisation physique des faders d'égaliseur lors d'un changement de preset.
#[derive(Clone, Debug)]
struct AnimationFadersEq {
    depart: ReglageEq,
    cible: ReglageEq,
    ecoule: f32,
    duree: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum GlisserActif {
    Disque,
    FormeOnde,
    Volume,
    VolumeSecondaire,
    VolumeKnob {
        ancre_y: f32,
        val_init: f32,
    },
    Balance,
    BalanceKnob {
        ancre_y: f32,
        val_init: f32,
    },
    Vitesse,
    Budget,
    Teinte,
    Glow,
    GrainPapier,
    Eq(CurseurEqActif),
    Effet {
        curseur: CurseurEffetActif,
        ancre_y: f32,
        norm_init: f32,
    },
    ModaleParams {
        ancre_souris: [f32; 2],
        decalage_init: [f32; 2],
    },
    SeparateurColonnes,
    PanneauDock {
        id: PanneauContenu,
        depart: [f32; 2],
        depuis_onglet: bool,
        actif: bool,
    },
}

#[derive(Clone, Copy, Debug)]
struct RectPanneauAncre {
    id: PanneauContenu,
    zone_panneau: Zone,
    zone_entete: Zone,
    zone_detacher: Zone,
    zone_masquer: Zone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CibleDock {
    Ancrer {
        zone: ZoneAncrage,
        index: usize,
        apercu: Zone,
        libelle: &'static str,
    },
    AncrerRelatif {
        cible: PanneauContenu,
        au_dessus: bool,
        apercu: Zone,
    },
    Detacher,
}

#[derive(Clone, Debug, Default)]
struct ZonesBarreHaut {
    barre: Zone,
    menu_app: Zone,
    visu: Zone,
    fx: Zone,
    playlist: Zone,
    params: Zone,
    leger: Zone,
    reduire: Zone,
    agrandir: Zone,
    fermer: Zone,
}

#[derive(Clone, Debug, Default)]
struct EntetesPanneaux {
    panneaux: Vec<RectPanneauAncre>,
    separateur_colonnes: Zone,
    mode_colonne_unique: bool,
    par_mas: Zone,
}

pub struct BinampApp {
    moteur: MoteurAudio,
    playlist: Playlist,
    reglages: ReglagesBinamp,
    theme: ThemeBinamp,
    visu_mere: EtatVisualiseur,
    visu_fille: EtatVisualiseur,
    disque: EtatDisque,
    dernier_dt: f32,
    dt_en_attente: f32,
    derniere_avancee_etat: Instant,
    demo: bool,
    temps_demo: f32,
    forme_demo: FormeOndePiste,
    forme_cachee: FormeOndePiste,
    version_forme_cachee: u64,
    dernier_sync_mpris: Instant,
    visible: bool,
    quitter: bool,
    dernier_compte_fin: u64,

    // États d'interaction mère & filles
    survol: Option<[f32; 2]>,
    survol_fille: HashMap<String, [f32; 2]>,
    glisser: Option<GlisserActif>,
    glisser_fille_eq: Option<CurseurEqActif>,
    glisser_fille_effet: Option<(CurseurEffetActif, f32, f32)>,
    glisser_fille_budget: bool,
    glisser_fille_teinte: bool,
    glisser_fille_glow: bool,
    glisser_fille_grain: bool,
    selecteur_fx_ouvert: bool,
    selecteur_fx_fille_ouvert: bool,
    playlist_ui: EtatPlaylistUi,
    dernier_clic_piste: Option<(usize, Instant)>,
    dernier_clic_barre: Option<Instant>,
    dernier_clic_balance: Option<Instant>,
    dernier_clic_eq: Option<(CurseurEqActif, Instant)>,
    dernier_clic_visu: Option<Instant>,
    visu_plein_ecran: bool,
    etait_agrandie_avant_pe: bool,
    menu_visu: EtatMenuVisu,
    menu_visu_fille: EtatMenuVisu,
    survol_depot_fichier: bool,
    menu_ctx: MenuContextuel,
    menu_ctx_fille: MenuContextuel,
    modale_tags: EtatModaleTags,
    modale_export: EtatModaleExport,
    modale_aide: bool,
    message_statut: Option<(String, Instant)>,
    presse_papiers: Option<Box<dyn PressePapiers>>,
    // Cache GPU unique pour la pochette d'album circulaire du disque et le fond/façades Full Thème
    texture_pochette: Option<Texture>,
    texture_pochette_carree: Option<Texture>,
    pochette_rgba_carre: Option<(Vec<u8>, u32, u32)>,
    version_pochette: u64,
    pochette_oled_pixels: Option<[[u8; 3]; 256]>,
    palette_piste: Option<PalettePiste>,
    a_pochette_courante: bool,
    pochette_chemin: Option<PathBuf>,
    // Petite boucle vidéo asynchrone pilotée par BudgetGraphique (Sobre = fixe, Équilibré = 18f/8fps, Riche = 36f/12fps)
    tx_boucle_video: mpsc::Sender<(PathBuf, BudgetGraphique, Option<BoucleVideo>)>,
    rx_boucle_video: mpsc::Receiver<(PathBuf, BudgetGraphique, Option<BoucleVideo>)>,
    boucle_video: Option<BoucleVideo>,
    boucle_video_clef: Option<(PathBuf, BudgetGraphique)>,
    boucle_video_temps: f32,
    boucle_video_dernier_idx: Option<usize>,
    // Cache GPU des 3 textures papier (pâte + relief vélin + relief toilé, thème Papier)
    textures_papier: Option<JeuTexturesPapier>,
    clef_texture_papier: Option<([u8; 4], ModeTheme, u8)>,
    // Cache GPU des textures aluminium brossé anodisé (thème Hi-Fi, incluant la version de jaquette FullTheme)
    textures_metal: Option<JeuTexturesMetal>,
    clef_texture_metal: Option<(StyleTheme, [u8; 4], ModeTheme, bool, u64)>,
    // Banques GPU des médias déclaratifs embarqués dans les paquets ZIP v3 (thème, déco, visu, FX)
    banque_media_theme: BanqueMediasGpu,
    banque_media_deco: BanqueMediasGpu,
    banque_media_visu: BanqueMediasGpu,
    banque_media_fx: BanqueMediasGpu,
    temps_medias: f32,
    // Animation de motorisation physique des faders d'égaliseur au changement de preset
    anim_faders_eq: Option<AnimationFadersEq>,

    // Géométries du dernier rendu
    geo_haut: ZonesBarreHaut,
    geo_entetes: EntetesPanneaux,
    geo_transport: GeometrieTransport,
    geo_leger: GeometrieLegere,
    geo_visu: GeometrieVisu,
    geo_fx: GeometriePanneauFx,
    geo_playlist: GeometriePlaylist,
    geo_params: GeometrieParametres,
    geo_modale_themes: GeometrieModaleThemes,
    geo_modale_decos: GeometrieModaleDecos,
    geo_modale_en_ligne: GeometrieModaleEnLigne,
    geo_modale_info_theme: GeometrieModaleInfoTheme,
    fenetre_themes_info: Option<usize>,
    mode_catalogue_themes_seul: bool,
    mode_catalogue_decos_seul: bool,
    mode_catalogue_en_ligne_seul: bool,
    mode_parametres_seul: bool,
    mode_export_seul: bool,
    mode_apropos_seul: bool,
    rx_scan_catalogue: Option<Receiver<Result<ResultatScanCatalogue, String>>>,
    rx_install_module: Option<Receiver<(String, Result<ModuleInstalle, String>)>>,
    params_ui: EtatUiParametres,
    geo_boite_params: Zone,
    geo_entete_params: Zone,
    decalage_params: [f32; 2],
    vitesse_lecture: f32,
    popover_vitesse: bool,
    geo_vitesse: GeometriePopoverVitesse,
    appui_play_debut: Option<Instant>,
    play_clic_long_declenche: bool,
    midi: ServiceMidi,
    geo_tags: GeometrieModaleTags,
    geo_export: GeometrieModaleExport,
    geo_menu_visu: GeometrieMenuVisu,
    geo_menu_visu_fille: GeometrieMenuVisu,
    geo_menu_ctx: GeometrieMenuContextuel,
    geo_menu_ctx_fille: GeometrieMenuContextuel,
    geo_aide: (Zone, Zone),
    geo_fille_visu: GeometrieVisu,
    geo_fille_fx: GeometriePanneauFx,
    geo_fille_rack_eq: GeometrieRackSeul,
    geo_fille_rack_spatial: GeometrieRackSeul,
    geo_fille_rack_comp: GeometrieRackSeul,
    geo_fille_rack_tonalite: GeometrieRackSeul,
    geo_fille_playlist: GeometriePlaylist,
    geo_fille_params: GeometrieParametres,
    geo_fille_modale_info_theme: GeometrieModaleInfoTheme,
    /// Zones d'en-tête en surimpression des fenêtres filles : (barre_titre, epingle, ancrer, fermer).
    geo_fille_entete: HashMap<String, (Zone, Zone, Zone, Zone)>,
    decorations: RegleDecorations,
    mods_courants: Modificateurs,
    focus_acces: Option<hote::accesskit::NodeId>,

    // Canaux de fond (IPC, MPRIS, sélecteur fichiers, sauvegarde différée)
    sauvegarde: SauvegardeDifferee,
    dernier_analyse_active: bool,
    rx_ipc: Receiver<MessageIpc>,
    rx_mpris: Receiver<CommandeMpris>,
    etat_mpris: Arc<Mutex<EtatMpris>>,
    tx_fichiers: Sender<ResultatDialogue>,
    rx_fichiers: Receiver<ResultatDialogue>,
    reveil: Option<Reveil>,
    services_demarre: bool,
    sans_services: bool,
    tx_ipc_srv: Option<Sender<MessageIpc>>,
    tx_mpris_srv: Option<Sender<CommandeMpris>>,
    accum_dt_visu: f32,
    taille_fenetre: [f32; 2],
    cle_taille_auto: CleTailleAuto,
    largeur_1col: f32,
    largeur_2col: f32,
    taille_filles: HashMap<String, [f32; 2]>,
    inst_demarrage: Instant,
    verif_auto_maj_declenchee: bool,
    etat_maj: Arc<Mutex<EtatMiseAJour>>,
    annule_maj: Arc<AtomicBool>,
    derniere_verif_maj_a_sauver: Arc<AtomicBool>,
}

impl BinampApp {
    pub fn nouvelle(toile: &mut Toile, opts: OptionsApp) -> Self {
        enregistrer_polices(toile);

        let mut reglages = if opts.mode_demo || opts.sans_services {
            ReglagesBinamp::default()
        } else {
            ReglagesBinamp::charger()
        };
        if opts.mode_demo {
            // En démonstration, afficher la vitrine complète (sauf si --masquer-visu-fx est passé)
            reglages.panneaux.visu = EtatPanneau::Ancre;
            reglages.panneaux.fx = EtatPanneau::Ancre;
            reglages.panneaux.playlist = EtatPanneau::Ancre;
        }
        if opts.forcer_leger {
            reglages.mode_leger = true;
        }
        if let Some(st) = opts.style_theme_initial {
            reglages.appliquer_style_theme(st);
        }
        if let Some(pk) = opts.palette_kinetik_initiale {
            reglages.palette_kinetik = pk;
            let qs = pk.quatuor(ModeTheme::Sombre)[0].0;
            let qc = pk.quatuor(ModeTheme::Clair)[0].0;
            reglages.accent_sombre = [qs[0], qs[1], qs[2]];
            reglages.accent_clair = [qc[0], qc[1], qc[2]];
        }
        if let Some(ref chemin_th) = opts.theme_fichier_initial {
            if let Ok(octets) = std::fs::read(chemin_th) {
                if let Ok((ft, _)) = FichierTheme::depuis_octets(&octets) {
                    reglages.appliquer_fichier_theme_depuis(Some(chemin_th.clone()), ft);
                }
            }
        }
        if let Some(sc) = opts.style_cassette_initial {
            reglages.style_cassette = sc;
        }
        if let Some(dc) = opts.decoration_initiale {
            reglages.choisir_decoration(dc);
        }
        if opts.forcer_clair {
            reglages.mode_theme = ModeTheme::Clair;
        }
        if opts.forcer_sombre {
            reglages.mode_theme = ModeTheme::Sombre;
        }
        if opts.forcer_riche {
            reglages.budget = BudgetGraphique::Riche;
        }
        if opts.forcer_ms {
            reglages.minutage_millisecondes = true;
        }
        if let Some(mo) = opts.mode_onde_initial {
            reglages.mode_forme_onde = mo;
        }
        if opts.ouvrir_effets {
            reglages.panneaux.fx = EtatPanneau::Ancre;
            reglages.racks_fx.egaliseur = AffichageRackFx::Visible;
            reglages.racks_fx.compresseur = AffichageRackFx::Visible;
            reglages.racks_fx.spatial = AffichageRackFx::Visible;
            reglages.racks_fx.tonalite = AffichageRackFx::Visible;
            reglages.racks_fx.zoom = None;
        }
        if opts.ouvrir_selecteur_fx {
            reglages.panneaux.fx = EtatPanneau::Ancre;
        }
        if opts.masquer_visu_fx {
            reglages.panneaux.visu = EtatPanneau::Masque;
            reglages.panneaux.fx = EtatPanneau::Masque;
            reglages.panneaux.playlist = EtatPanneau::Ancre;
        }
        if opts.playlist_sous_controles {
            reglages
                .panneaux
                .placer_panneau(PanneauContenu::Playlist, ZoneAncrage::Principal, 0);
            reglages
                .panneaux
                .placer_panneau(PanneauContenu::Fx, ZoneAncrage::Droite, 0);
        }
        reglages.panneaux.normaliser();
        if let Some(rz) = opts.zoom_fx_initial {
            reglages.panneaux.fx = EtatPanneau::Ancre;
            reglages.racks_fx.basculer_zoom(rz);
        }
        if opts.mode_demo {
            if opts.ouvrir_effets || opts.zoom_fx_initial.is_some() {
                // Courbe EQ et effets démonstratifs uniquement quand un rack FX est ouvert
                reglages.eq.bandes_db = [3.5, 2.5, 1.0, -1.5, -0.5, 1.5, 3.0, 4.0, 2.5, 1.0];
                reglages.nom_preset_eq = Some("Studio".into());
                reglages.effets.spatial.actif = true;
                reglages.effets.spatial.largeur = 1.35;
                reglages.effets.spatial.mono_basses_hz = 110.0;
                reglages.effets.spatial.espace = 0.45;
                reglages.effets.compresseur = PresetCompresseur::Vulf.reglage(true);
            }
        }
        if let Some(mb) = opts.mode_eq_initial {
            reglages.eq.changer_mode_bandes(mb);
        }
        if opts.ouvrir_parametres {
            reglages.panneaux.parametres = EtatPanneau::Detache;
        }
        // Paramètres s'ouvre toujours en vraie fenêtre séparée flottant sur le bureau
        if reglages.panneaux.parametres == EtatPanneau::Ancre {
            reglages.panneaux.parametres = EtatPanneau::Detache;
        }
        if let Some(mv) = opts.mode_visu_initial {
            reglages.mode_visu = mv;
        }
        if let Some(pv) = opts.palette_visu_initial {
            reglages.palette_visu = pv;
        }
        for p in &opts.detacher_initial {
            if let Some(rack) = p.vers_rack() {
                reglages.racks_fx.definir_affichage(rack, AffichageRackFx::Detache);
            } else if *p != PanneauId::Parametres {
                reglages.panneaux.definir(*p, EtatPanneau::Detache);
            }
        }

        let sans_services = opts.sans_services || opts.mode_demo;
        let sauvegarde = SauvegardeDifferee::demarrer(!sans_services);
        let theme = reglages.theme();
        let moteur = MoteurAudio::demarrer(opts.mode_demo || opts.sans_services, None);
        moteur.regler_volume(reglages.volume);
        moteur.regler_balance(reglages.balance);
        moteur.regler_eq(reglages.eq.clone());
        moteur.regler_effets(reglages.effets.clone());

        // Mémoriser le dossier du premier fichier/dossier ouvert en argument (double-clic explorateur)
        if !opts.mode_demo && !opts.sans_services {
            if let Some(premier) = opts.chemins_initiaux.first() {
                if reglages.memoriser_dossier_depuis(premier) {
                    let _ = reglages.sauvegarder();
                }
            }
        }

        // Lecture immédiate façon Winamp : dès qu'un fichier média est ouvert en ligne de commande
        // (double-clic explorateur), on lance le décodage audio AVANT même de scanner les métadonnées.
        let mut deja_charge_direct = false;
        if !opts.mode_demo && !opts.ne_pas_lancer_initial && !opts.chemins_initiaux.is_empty() {
            let premier = &opts.chemins_initiaux[0];
            let est_pl = premier
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "playlist" | "m3u" | "m3u8" | "pls"));
            if !est_pl && premier.is_file() {
                moteur.charger(premier, true);
                deja_charge_direct = true;
            }
        }

        let mut playlist = if opts.mode_demo {
            Playlist::demonstration()
        } else if opts.chemins_initiaux.len() == 1
            && opts.chemins_initiaux[0]
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("playlist"))
        {
            Playlist::charger_fichier_playlist(&opts.chemins_initiaux[0]).unwrap_or_else(|_| {
                let mut pl = Playlist::nouvelle("Session");
                pl.ajouter_cible(&opts.chemins_initiaux[0]);
                pl
            })
        } else if !opts.chemins_initiaux.is_empty() {
            let mut pl = if opts.ne_pas_lancer_initial && reglages.conserver_playlist {
                Playlist::charger_defaut()
            } else {
                Playlist::nouvelle("Session")
            };
            for c in &opts.chemins_initiaux {
                pl.ajouter_cible(c);
            }
            pl
        } else if reglages.conserver_playlist {
            Playlist::charger_defaut()
        } else {
            Playlist::nouvelle("Principale")
        };

        if !opts.mode_demo
            && !opts.ne_pas_lancer_initial
            && !playlist.est_vide()
            && !opts.chemins_initiaux.is_empty()
        {
            if let Some(p) = playlist.choisir(0).cloned() {
                if !deja_charge_direct || p.chemin != opts.chemins_initiaux[0] {
                    moteur.charger(&p.chemin, true);
                }
            }
        }

        let mut visu_mere = EtatVisualiseur::nouveau();
        let mut visu_fille = EtatVisualiseur::nouveau();
        if opts.mode_demo {
            visu_mere.pre_remplir_demo(toile, &theme, reglages.palette_visu, 4.2);
            visu_fille.pre_remplir_demo(toile, &theme, reglages.palette_visu, 4.2);
        }

        let mut modale_tags = EtatModaleTags::default();
        if opts.ouvrir_tags {
            if let Some(idx) = playlist
                .index_courant
                .or_else(|| if !playlist.est_vide() { Some(0) } else { None })
            {
                if let Some(p) = playlist.pistes.get(idx).cloned() {
                    modale_tags.ouvrir_pour_piste(idx, &p, None, opts.mode_demo);
                }
            }
        }

        let mut menu_visu = EtatMenuVisu::default();
        if opts.ouvrir_menu_visu {
            menu_visu.ouvrir(420.0, 260.0);
        }

        let menu_ctx = if opts.ouvrir_menu_app {
            MenuContextuel::MenuApp {
                ancre: [6.0, 36.0],
            }
        } else if opts.ouvrir_presets_eq {
            MenuContextuel::PresetsEq {
                ancre: [160.0, 460.0],
                defilement: 0.0,
                saisie_nom: String::new(),
                champ_actif: false,
            }
        } else if opts.ouvrir_menu_disque {
            MenuContextuel::Disque {
                ancre: [190.0, 120.0],
            }
        } else {
            MenuContextuel::Aucun
        };

        let mut disque = EtatDisque::default();
        if opts.mode_demo {
            disque.vitesse_courante = 1.0;
        }

        let mut modale_export = EtatModaleExport::default();
        if opts.ouvrir_export {
            modale_export.ouverte = true;
        }

        let etat_maj_init = if opts.simuler_maj_dispo {
            EtatMiseAJour::Disponible(InfoMiseAJour {
                version: "0.2.0".into(),
                url_page: crate::maj::URL_RELEASES_GITHUB.into(),
                url_installeur_win: Some(
                    "https://github.com/8run0d/Binamp/releases/latest/download/Binamp-Setup.exe"
                        .into(),
                ),
                taille_installeur: 7_400_000,
                url_sha256: None,
                resume: "Nouveaux racks FX studio et export audio".into(),
            })
        } else {
            EtatMiseAJour::Inconnu
        };

        let (tx_ipc, rx_ipc) = mpsc::channel();
        let (tx_mpris, rx_mpris) = mpsc::channel();
        let (tx_fichiers, rx_fichiers) = mpsc::channel();
        let (tx_boucle_video, rx_boucle_video) = mpsc::channel();

        let deco_cfg_init = reglages.decorations;
        appliquer_config_codecs(reglages.codecs);

        let depot_modules_init = reglages.depot_modules_github.clone();
        let cle_taille_auto = CleTailleAuto::depuis(&reglages, modale_tags.ouverte);
        let taille_init = reglages.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            reglages.panneaux.parametres == EtatPanneau::Ancre,
            modale_tags.ouverte,
        );

        Self {
            moteur,
            playlist,
            reglages,
            theme,
            visu_mere,
            visu_fille,
            disque,
            dernier_dt: 1.0 / 60.0,
            dt_en_attente: 0.0,
            derniere_avancee_etat: Instant::now(),
            demo: opts.mode_demo,
            temps_demo: 4.2,
            forme_demo: if opts.mode_demo {
                forme_onde_demonstration(384)
            } else {
                FormeOndePiste::default()
            },
            forme_cachee: FormeOndePiste::default(),
            version_forme_cachee: 0,
            dernier_sync_mpris: Instant::now(),
            visible: true,
            quitter: false,
            dernier_compte_fin: 0,
            survol: None,
            survol_fille: HashMap::new(),
            glisser: None,
            glisser_fille_eq: None,
            glisser_fille_effet: None,
            glisser_fille_budget: false,
            glisser_fille_teinte: false,
            glisser_fille_glow: false,
            glisser_fille_grain: false,
            selecteur_fx_ouvert: opts.ouvrir_selecteur_fx,
            selecteur_fx_fille_ouvert: false,
            playlist_ui: EtatPlaylistUi::default(),
            dernier_clic_piste: None,
            dernier_clic_barre: None,
            dernier_clic_balance: None,
            dernier_clic_eq: None,
            dernier_clic_visu: None,
            visu_plein_ecran: opts.ouvrir_plein_ecran,
            etait_agrandie_avant_pe: false,
            menu_visu,
            menu_visu_fille: EtatMenuVisu::default(),
            survol_depot_fichier: false,
            menu_ctx,
            menu_ctx_fille: MenuContextuel::Aucun,
            modale_tags,
            modale_export,
            modale_aide: opts.ouvrir_aide,
            message_statut: None,
            presse_papiers: None,
            texture_pochette: None,
            texture_pochette_carree: None,
            pochette_rgba_carre: None,
            version_pochette: 0,
            pochette_oled_pixels: None,
            palette_piste: None,
            a_pochette_courante: false,
            pochette_chemin: None,
            tx_boucle_video,
            rx_boucle_video,
            boucle_video: None,
            boucle_video_clef: None,
            boucle_video_temps: 0.0,
            boucle_video_dernier_idx: None,
            textures_papier: None,
            clef_texture_papier: None,
            textures_metal: None,
            clef_texture_metal: None,
            banque_media_theme: BanqueMediasGpu::default(),
            banque_media_deco: BanqueMediasGpu::default(),
            banque_media_visu: BanqueMediasGpu::default(),
            banque_media_fx: BanqueMediasGpu::default(),
            temps_medias: 0.0,
            anim_faders_eq: None,
            geo_haut: ZonesBarreHaut::default(),
            geo_entetes: EntetesPanneaux::default(),
            geo_transport: GeometrieTransport::default(),
            geo_leger: GeometrieLegere::default(),
            geo_visu: GeometrieVisu::default(),
            geo_fx: GeometriePanneauFx::default(),
            geo_playlist: GeometriePlaylist::default(),
            geo_params: GeometrieParametres::default(),
            geo_modale_themes: GeometrieModaleThemes::default(),
            geo_modale_decos: GeometrieModaleDecos::default(),
            geo_modale_en_ligne: GeometrieModaleEnLigne::default(),
            geo_modale_info_theme: GeometrieModaleInfoTheme::default(),
            fenetre_themes_info: None,
            mode_catalogue_themes_seul: opts.mode_catalogue_themes_seul,
            mode_catalogue_decos_seul: opts.mode_catalogue_decos_seul,
            mode_catalogue_en_ligne_seul: opts.mode_catalogue_en_ligne_seul,
            mode_parametres_seul: opts.mode_parametres_seul,
            mode_export_seul: opts.mode_export_seul,
            mode_apropos_seul: opts.mode_apropos_seul,
            rx_scan_catalogue: None,
            rx_install_module: None,
            params_ui: EtatUiParametres {
                onglet: match opts.onglet_params_initial {
                    1 => OngletParametres::ControlesMidi,
                    2 => OngletParametres::Systeme,
                    _ => OngletParametres::Apparence,
                },
                modale_themes_ouverte: opts.ouvrir_modale_themes,
                info_theme_ouvert: opts.ouvrir_info_theme,
                champ_depot_texte: depot_modules_init,
                codecs_deplies: opts.ouvrir_codecs,
                catalogue_themes: lister_catalogue_themes(),
                catalogue_decos: lister_catalogue_decos(),
                decos_utilisateur: if opts.sans_services {
                    Vec::new()
                } else {
                    lister_decos_utilisateur()
                },
                visus_utilisateur: if opts.sans_services {
                    Vec::new()
                } else {
                    lister_visus_utilisateur()
                },
                fx_utilisateur: if opts.sans_services {
                    Vec::new()
                } else {
                    lister_fx_utilisateur()
                },
                ..Default::default()
            },
            geo_boite_params: Zone::default(),
            geo_entete_params: Zone::default(),
            decalage_params: [0.0, 0.0],
            vitesse_lecture: opts.vitesse_initiale.unwrap_or(1.0),
            popover_vitesse: opts.ouvrir_popover_vitesse,
            geo_vitesse: GeometriePopoverVitesse::default(),
            appui_play_debut: None,
            play_clic_long_declenche: false,
            midi: ServiceMidi::demarrer(false, None),
            geo_tags: GeometrieModaleTags::default(),
            geo_export: GeometrieModaleExport::default(),
            geo_menu_visu: GeometrieMenuVisu::default(),
            geo_menu_visu_fille: GeometrieMenuVisu::default(),
            geo_menu_ctx: GeometrieMenuContextuel::default(),
            geo_menu_ctx_fille: GeometrieMenuContextuel::default(),
            geo_aide: (Zone::default(), Zone::default()),
            geo_fille_visu: GeometrieVisu::default(),
            geo_fille_fx: GeometriePanneauFx::default(),
            geo_fille_rack_eq: GeometrieRackSeul::default(),
            geo_fille_rack_spatial: GeometrieRackSeul::default(),
            geo_fille_rack_comp: GeometrieRackSeul::default(),
            geo_fille_rack_tonalite: GeometrieRackSeul::default(),
            geo_fille_playlist: GeometriePlaylist::default(),
            geo_fille_params: GeometrieParametres::default(),
            geo_fille_modale_info_theme: GeometrieModaleInfoTheme::default(),
            geo_fille_entete: HashMap::new(),
            decorations: RegleDecorations::new(deco_cfg_init),
            mods_courants: Modificateurs::default(),
            focus_acces: None,
            sauvegarde,
            dernier_analyse_active: true,
            rx_ipc,
            rx_mpris,
            etat_mpris: Arc::new(Mutex::new(EtatMpris::default())),
            tx_fichiers,
            rx_fichiers,
            reveil: None,
            services_demarre: false,
            sans_services,
            tx_ipc_srv: Some(tx_ipc),
            tx_mpris_srv: Some(tx_mpris),
            accum_dt_visu: 0.0,
            taille_fenetre: taille_init,
            cle_taille_auto,
            largeur_1col: ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            largeur_2col: ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            taille_filles: HashMap::new(),
            inst_demarrage: Instant::now(),
            verif_auto_maj_declenchee: false,
            etat_maj: Arc::new(Mutex::new(etat_maj_init)),
            annule_maj: Arc::new(AtomicBool::new(false)),
            derniere_verif_maj_a_sauver: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Détermine le bord de redimensionnement sous `(x, y)` pour une fenêtre sans bordure OS.
    fn bord_redimensionnement(&self, x: f32, y: f32) -> Option<Bord> {
        if self.visu_plein_ecran || fenetre_agrandie() || fenetre_decoree() {
            return None;
        }
        let [l, h] = self.taille_fenetre;
        if l <= 40.0 || h <= 40.0 {
            return None;
        }
        const M: f32 = 6.0;
        const C: f32 = 16.0;
        let gauche = x <= M;
        let droite = x >= l - M;
        let haut = y <= M;
        let bas = y >= h - M;
        if (gauche && y <= C) || (haut && x <= C) {
            Some(Bord::HautGauche)
        } else if (droite && y <= C) || (haut && x >= l - C) {
            Some(Bord::HautDroite)
        } else if (gauche && y >= h - C) || (bas && x <= C) {
            Some(Bord::BasGauche)
        } else if (droite && y >= h - C) || (bas && x >= l - C) {
            Some(Bord::BasDroite)
        } else if haut {
            Some(Bord::Haut)
        } else if bas {
            Some(Bord::Bas)
        } else if gauche {
            Some(Bord::Gauche)
        } else if droite {
            Some(Bord::Droite)
        } else {
            None
        }
    }

    /// Détermine le bord de redimensionnement d'une fenêtre fille sous `(x, y)`
    /// (8 bords/angles + zone élargie 22×22 px sur la poignée perforée bas-droite).
    fn bord_redimensionnement_fille(&self, id: &str, x: f32, y: f32) -> Option<Bord> {
        if fenetre_decoree() {
            return None;
        }
        let &[l, h] = self.taille_filles.get(id)?;
        if l <= 40.0 || h <= 40.0 {
            return None;
        }
        // Poignée perforée bas-droite : cible généreuse
        if x >= l - 22.0 && y >= h - 22.0 {
            return Some(Bord::BasDroite);
        }
        const M: f32 = 6.0;
        const C: f32 = 16.0;
        let gauche = x <= M;
        let droite = x >= l - M;
        let haut = y <= M;
        let bas = y >= h - M;
        if (gauche && y <= C) || (haut && x <= C) {
            Some(Bord::HautGauche)
        } else if (droite && y <= C) || (haut && x >= l - C) {
            Some(Bord::HautDroite)
        } else if (gauche && y >= h - C) || (bas && x <= C) {
            Some(Bord::BasGauche)
        } else if (droite && y >= h - C) || (bas && x >= l - C) {
            Some(Bord::BasDroite)
        } else if haut {
            Some(Bord::Haut)
        } else if bas {
            Some(Bord::Bas)
        } else if gauche {
            Some(Bord::Gauche)
        } else if droite {
            Some(Bord::Droite)
        } else {
            None
        }
    }

    fn planifier_sauvegarde(&self, avec_icone: bool) {
        if !self.sans_services {
            self.sauvegarde.planifier(&self.reglages, avec_icone);
        }
    }

    fn a_fille_analyse(&self) -> bool {
        let fx_det = self.reglages.panneaux.fx == EtatPanneau::Detache;
        self.reglages.panneaux.visu == EtatPanneau::Detache
            || self.reglages.racks_fx.egaliseur == AffichageRackFx::Detache
            || self.reglages.racks_fx.spatial == AffichageRackFx::Detache
            || self.reglages.racks_fx.tonalite == AffichageRackFx::Detache
            || (fx_det
                && (self.reglages.racks_fx.egaliseur == AffichageRackFx::Visible
                    || self.reglages.racks_fx.spatial == AffichageRackFx::Visible
                    || self.reglages.racks_fx.tonalite == AffichageRackFx::Visible))
    }

    fn visu_visible_courante(&self) -> bool {
        self.visu_plein_ecran
            || self.reglages.panneaux.visu == EtatPanneau::Detache
            || (!self.reglages.mode_leger && self.reglages.panneaux.visu == EtatPanneau::Ancre)
    }

    /// Vrai si le panneau Visualisation demande une animation fluide même à l'arrêt
    /// (visualiseurs à ambiance continue ou transition en fondu en cours).
    fn visu_ambiance_active(&self) -> bool {
        if !self.visu_visible_courante() {
            return false;
        }
        if self.visu_mere.en_transition() || self.visu_fille.en_transition() {
            return true;
        }
        !matches!(
            self.reglages.mode_visu,
            ModeVisualiseur::Spectrogramme
                | ModeVisualiseur::SpectreFft
                | ModeVisualiseur::Oscilloscope
        )
    }

    fn rack_analyse_visible_courant(&self) -> bool {
        for id in [RackFxId::Egaliseur, RackFxId::Spatial, RackFxId::Tonalite] {
            let aff = self.reglages.racks_fx.affichage(id);
            if aff == AffichageRackFx::Detache {
                return true;
            }
            if aff != AffichageRackFx::Visible {
                continue;
            }
            if let Some(z) = self.reglages.racks_fx.zoom {
                if z != id {
                    continue;
                }
            }
            if self.reglages.panneaux.fx == EtatPanneau::Detache
                || (!self.reglages.mode_leger
                    && !self.visu_plein_ecran
                    && self.reglages.panneaux.fx == EtatPanneau::Ancre)
            {
                return true;
            }
        }
        false
    }

    fn besoin_analyse_courant(&self) -> bool {
        if self.demo {
            return false;
        }
        if !self.visible && !self.a_fille_analyse() {
            return false;
        }
        if self.visu_visible_courante() || self.rack_analyse_visible_courant() {
            return true;
        }
        if self.reglages.mode_leger {
            return false;
        }
        // En mode complet visible, le vumètre vertical du transport ou une onde dynamique consomment l'analyse
        self.visible
    }

    fn synchroniser_analyse_moteur(&mut self) {
        let besoin = self.besoin_analyse_courant();
        if besoin != self.dernier_analyse_active {
            self.dernier_analyse_active = besoin;
            self.moteur.definir_analyse_active(besoin);
        }
    }

    fn basculer_audio_rack(&mut self, id: RackFxId) {
        match id {
            RackFxId::Egaliseur => {
                self.reglages.eq.actif = !self.reglages.eq.actif;
                self.moteur.regler_eq(self.reglages.eq.clone());
                self.notifier_statut(if self.reglages.eq.actif {
                    "ÉGALISEUR : ON"
                } else {
                    "ÉGALISEUR : BYPASS"
                });
            }
            RackFxId::Spatial => {
                self.reglages.effets.spatial.actif = !self.reglages.effets.spatial.actif;
                self.moteur.regler_effets(self.reglages.effets.clone());
                self.notifier_statut(if self.reglages.effets.spatial.actif {
                    "IMAGERIE STÉRÉO : ON"
                } else {
                    "IMAGERIE STÉRÉO : OFF"
                });
            }
            RackFxId::Compresseur => {
                self.reglages.effets.compresseur.actif = !self.reglages.effets.compresseur.actif;
                self.moteur.regler_effets(self.reglages.effets.clone());
                self.notifier_statut(if self.reglages.effets.compresseur.actif {
                    "COMPRESSEUR : ON"
                } else {
                    "COMPRESSEUR : OFF"
                });
            }
            RackFxId::Tonalite => return,
        }
        self.planifier_sauvegarde(false);
    }

    fn appliquer_action_fx(
        &mut self,
        act: ActionPanneauFx,
        est_fille: bool,
        ancre_presets: Zone,
        clic_y: f32,
    ) -> bool {
        match act {
            ActionPanneauFx::Aucune => false,
            ActionPanneauFx::OuvrirSelecteur => {
                if est_fille {
                    self.selecteur_fx_fille_ouvert = true;
                } else {
                    self.selecteur_fx_ouvert = true;
                }
                true
            }
            ActionPanneauFx::FermerSelecteur => {
                if est_fille {
                    self.selecteur_fx_fille_ouvert = false;
                } else {
                    self.selecteur_fx_ouvert = false;
                }
                true
            }
            ActionPanneauFx::AjouterRack(id) => {
                self.reglages.racks_fx.definir_affichage(id, AffichageRackFx::Visible);
                if est_fille {
                    self.selecteur_fx_fille_ouvert = false;
                } else {
                    self.selecteur_fx_ouvert = false;
                }
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("RACK AJOUTÉ : {}", id.nom_complet()));
                true
            }
            ActionPanneauFx::BasculerPuce(id) => {
                self.reglages.racks_fx.basculer_visible(id);
                self.planifier_sauvegarde(false);
                true
            }
            ActionPanneauFx::BasculerAudio(id) => {
                self.basculer_audio_rack(id);
                true
            }
            ActionPanneauFx::Zoomer(id) => {
                self.reglages.racks_fx.basculer_zoom(id);
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!(
                    "ZOOM RACK : {}",
                    id.titre_rack(self.reglages.eq.mode_bandes.nb_bandes())
                ));
                true
            }
            ActionPanneauFx::Dezoomer => {
                self.reglages.racks_fx.zoom = None;
                self.planifier_sauvegarde(false);
                true
            }
            ActionPanneauFx::Separer(id) => {
                self.reglages.racks_fx.definir_affichage(id, AffichageRackFx::Detache);
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!(
                    "RACK SÉPARÉ : {}",
                    id.etiquette_courte()
                ));
                true
            }
            ActionPanneauFx::Masquer(id) => {
                self.reglages.racks_fx.definir_affichage(id, AffichageRackFx::Masque);
                // Retirer un rack coupe son traitement audio pour qu'aucun effet invisible ne reste actif
                match id {
                    RackFxId::Egaliseur => {
                        if self.reglages.eq.actif {
                            self.reglages.eq.actif = false;
                            self.moteur.regler_eq(self.reglages.eq.clone());
                        }
                    }
                    RackFxId::Compresseur => {
                        if self.reglages.effets.compresseur.actif {
                            self.reglages.effets.compresseur.actif = false;
                            self.moteur.regler_effets(self.reglages.effets.clone());
                        }
                    }
                    RackFxId::Spatial => {
                        if self.reglages.effets.spatial.actif {
                            self.reglages.effets.spatial.actif = false;
                            self.moteur.regler_effets(self.reglages.effets.clone());
                        }
                    }
                    RackFxId::Tonalite => {}
                }
                self.planifier_sauvegarde(false);
                true
            }
            ActionPanneauFx::RazTonalite => {
                self.moteur.raz_tonalite();
                self.notifier_statut("ANALYSE TONALITÉ RÉINITIALISÉE");
                true
            }
            ActionPanneauFx::Eq(act_eq, curs) => {
                match act_eq {
                    ActionEq::Aucune => {}
                    ActionEq::BasculerMenuPresets => {
                        let menu = if est_fille {
                            &mut self.menu_ctx_fille
                        } else {
                            &mut self.menu_ctx
                        };
                        if menu.est_presets_eq() {
                            menu.fermer();
                        } else {
                            if !est_fille {
                                self.menu_visu.fermer();
                            }
                            *menu = MenuContextuel::PresetsEq {
                                ancre: [ancre_presets.x, ancre_presets.bas() + 4.0],
                                defilement: 0.0,
                                saisie_nom: String::new(),
                                champ_actif: false,
                            };
                        }
                    }
                    ActionEq::Modifie(mut n) => {
                        if let Some(c) = curs {
                            // Manipulation manuelle d'un fader : cède immédiatement la main à l'utilisateur
                            self.anim_faders_eq = None;
                            let maintenant = Instant::now();
                            let double_clic = self.dernier_clic_eq.is_some_and(|(anc, t)| {
                                anc == c && maintenant.duration_since(t).as_millis() < 360
                            });
                            self.dernier_clic_eq = Some((c, maintenant));
                            if double_clic {
                                match c {
                                    CurseurEqActif::Preampli => n.preampli_db = 0.0,
                                    CurseurEqActif::Bande(i) => {
                                        if let Some(g) = n.gains_actifs_mut().get_mut(i) {
                                            *g = 0.0;
                                        }
                                    }
                                }
                                self.notifier_statut("FADER EQ REMIS À 0 dB");
                                self.planifier_sauvegarde(false);
                            } else if est_fille {
                                self.glisser_fille_eq = Some(c);
                            } else {
                                self.glisser = Some(GlisserActif::Eq(c));
                            }
                            self.reglages.nom_preset_eq = None;
                            self.reglages.eq = n.clone();
                            self.moteur.regler_eq(n);
                        } else {
                            // Clic bouton (RAZ, changement mode 5/10/20B, ON/OFF) : motorise les faders s'ils bougent
                            let raz = n.gains_actifs().iter().all(|g| g.abs() < 0.01)
                                && n.preampli_db.abs() < 0.01
                                && n.mode_bandes == self.reglages.eq.mode_bandes
                                && n.actif == self.reglages.eq.actif;
                            self.reglages.nom_preset_eq = if raz { Some("Plat".into()) } else { None };
                            if raz {
                                self.lancer_motorisation_eq(n);
                            } else {
                                self.anim_faders_eq = None;
                                self.reglages.eq = n.clone();
                                self.moteur.regler_eq(n);
                            }
                            self.planifier_sauvegarde(false);
                        }
                    }
                }
                true
            }
            ActionPanneauFx::Effets(n, curs) => {
                self.reglages.effets = n.clone();
                self.moteur.regler_effets(n);
                if let Some(c) = curs {
                    let norm_init = valeur_norm_effet(&self.reglages.effets, c);
                    if est_fille {
                        self.glisser_fille_effet = Some((c, clic_y, norm_init));
                    } else {
                        self.glisser = Some(GlisserActif::Effet {
                            curseur: c,
                            ancre_y: clic_y,
                            norm_init,
                        });
                    }
                } else {
                    self.planifier_sauvegarde(false);
                }
                true
            }
        }
    }

    fn memoriser_dernier_dossier(&mut self, chemin: &std::path::Path) {
        if self.reglages.memoriser_dossier_depuis(chemin) && !self.demo {
            self.planifier_sauvegarde(false);
        }
    }

    fn dossier_depart_selecteur(&self) -> Option<PathBuf> {
        self.reglages.dernier_dossier_existant().or_else(|| {
            self.playlist
                .piste_courante()
                .or_else(|| self.playlist.pistes.first())
                .and_then(|p| p.chemin.parent())
                .filter(|d| d.is_dir())
                .map(PathBuf::from)
        })
    }

    fn deposer_chemin(&mut self, chemin: PathBuf) {
        self.memoriser_dernier_dossier(&chemin);
        let ext = chemin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext.eq_ignore_ascii_case(EXTENSION_THEME) {
            match importer_fichier_theme(&chemin) {
                Ok((dest, theme)) => {
                    let nom = theme.nom.clone();
                    self.reglages.appliquer_fichier_theme_depuis(Some(dest), theme);
                    self.params_ui.catalogue_themes = lister_catalogue_themes();
                    self.rafraichir_theme();
                    self.notifier_statut(format!("THÈME IMPORTÉ : {nom}"));
                }
                Err(e) => self.notifier_statut(format!("THÈME INVALIDE : {e}")),
            }
            return;
        }
        if ext.eq_ignore_ascii_case(EXTENSION_DECO) {
            match importer_fichier_deco(&chemin) {
                Ok((dest, deco)) => {
                    let nom = deco.nom.clone();
                    self.reglages.appliquer_fichier_deco_depuis(Some(dest), deco);
                    self.params_ui.catalogue_decos = lister_catalogue_decos();
                    self.params_ui.decos_utilisateur = lister_decos_utilisateur();
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("DÉCORATION IMPORTÉE : {nom}"));
                }
                Err(e) => self.notifier_statut(format!("DÉCORATION INVALIDE : {e}")),
            }
            return;
        }
        if ext.eq_ignore_ascii_case(EXTENSION_VISU) {
            match importer_fichier_visu(&chemin) {
                Ok((dest, visu)) => {
                    let nom = visu.nom.clone();
                    self.reglages.appliquer_fichier_visu_depuis(Some(dest), visu);
                    self.params_ui.visus_utilisateur = lister_visus_utilisateur();
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("VISUALISATION IMPORTÉE : {nom}"));
                }
                Err(e) => self.notifier_statut(format!("VISUALISATION INVALIDE : {e}")),
            }
            return;
        }
        if ext.eq_ignore_ascii_case(EXTENSION_FX) {
            match importer_fichier_fx(&chemin) {
                Ok((dest, fx)) => {
                    let nom = fx.nom.clone();
                    self.reglages.appliquer_fichier_fx_depuis(Some(dest), fx);
                    self.moteur.regler_eq(self.reglages.eq.clone());
                    self.moteur.regler_effets(self.reglages.effets.clone());
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("PACK FX IMPORTÉ : {nom}"));
                }
                Err(e) => self.notifier_statut(format!("PACK FX INVALIDE : {e}")),
            }
            return;
        }
        if matches!(ext.as_str(), "playlist" | "m3u" | "m3u8" | "pls") {
            self.charger_collection_playlist(&chemin);
            return;
        }
        let ajoutes = self.playlist.ajouter_cible(&chemin);
        if ajoutes > 0 {
            if !self.demo {
                let _ = self.playlist.sauvegarder_defaut();
            }
            self.notifier_statut(if ajoutes == 1 {
                "1 PISTE AJOUTÉE À LA PLAYLIST".into()
            } else {
                format!("{ajoutes} PISTES AJOUTÉES À LA PLAYLIST")
            });
        } else {
            self.notifier_statut("FORMAT NON PRIS EN CHARGE");
        }
    }

    fn charger_piste_courante(&mut self, lire: bool) {
        if let Some(p) = self.playlist.piste_courante().cloned() {
            self.moteur.charger(&p.chemin, lire);
            if !self.demo {
                let _ = self.playlist.sauvegarder_defaut();
            }
        }
    }

    fn jouer_index(&mut self, index: usize) {
        if self.playlist.choisir(index).is_some() {
            self.charger_piste_courante(true);
        }
    }

    fn piste_suivante(&mut self, fin_naturelle: bool) {
        if self.playlist.suivante(fin_naturelle).is_some() {
            self.charger_piste_courante(true);
        }
    }

    fn piste_precedente(&mut self) {
        let etat = self.moteur.etat();
        if etat.position_sec > 3.5 {
            self.moteur.aller_a(0.0);
        } else if self.playlist.precedente().is_some() {
            self.charger_piste_courante(true);
        }
    }

    fn ouvrir_selecteur(&self, dossier: bool, lancer_direct: bool) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let _ = thread::Builder::new()
            .name("binamp-selecteur".into())
            .spawn(move || {
                let chemins = lancer_dialogue_systeme(dossier, depart.as_deref());
                if !chemins.is_empty() {
                    let _ = tx.send(ResultatDialogue::Ajouter { chemins, lancer_direct });
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn ouvrir_selecteur_playlist(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur().or_else(|| {
            self.playlist
                .fichier_source
                .as_ref()
                .and_then(|p| p.parent().map(PathBuf::from))
        });
        let _ = thread::Builder::new()
            .name("binamp-ouvrir-pl".into())
            .spawn(move || {
                if let Some(chemin) = lancer_dialogue_ouvrir_playlist(depart.as_deref()) {
                    let _ = tx.send(ResultatDialogue::OuvrirPlaylist(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn ouvrir_selecteur_importer_theme(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let _ = thread::Builder::new()
            .name("binamp-import-theme".into())
            .spawn(move || {
                if let Some(chemin) = lancer_dialogue_importer_theme(depart.as_deref()) {
                    let _ = tx.send(ResultatDialogue::ImporterTheme(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    #[allow(dead_code)]
    fn ouvrir_selecteur_exporter_theme(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let nom_base = self
            .reglages
            .theme_perso
            .as_ref()
            .map(|p| p.nom.clone())
            .unwrap_or_else(|| self.reglages.style_theme.nom().to_string());
        let slug: String = nom_base
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let nom_defaut = format!("{}.{EXTENSION_THEME}", slug.trim_matches('-'));
        let _ = thread::Builder::new()
            .name("binamp-export-theme".into())
            .spawn(move || {
                if let Some(chemin) =
                    lancer_dialogue_exporter_theme(depart.as_deref(), &nom_defaut)
                {
                    let _ = tx.send(ResultatDialogue::ExporterTheme(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn ouvrir_selecteur_importer_deco(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let _ = thread::Builder::new()
            .name("binamp-import-deco".into())
            .spawn(move || {
                if let Some(chemin) = lancer_dialogue_importer_deco(depart.as_deref()) {
                    let _ = tx.send(ResultatDialogue::ImporterDeco(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn ouvrir_selecteur_exporter_deco(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let deco = self.reglages.fichier_deco_courant();
        let slug: String = deco
            .nom
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let nom_defaut = format!("{}.{EXTENSION_DECO}", slug.trim_matches('-'));
        let _ = thread::Builder::new()
            .name("binamp-export-deco".into())
            .spawn(move || {
                if let Some(chemin) =
                    lancer_dialogue_exporter_deco(depart.as_deref(), &nom_defaut)
                {
                    let _ = tx.send(ResultatDialogue::ExporterDeco(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn ouvrir_selecteur_importer_visu(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let _ = thread::Builder::new()
            .name("binamp-import-visu".into())
            .spawn(move || {
                if let Some(chemin) = lancer_dialogue_importer_visu(depart.as_deref()) {
                    let _ = tx.send(ResultatDialogue::ImporterVisu(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn ouvrir_selecteur_exporter_visu(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let visu = self.reglages.fichier_visu_courant();
        let slug: String = visu
            .nom
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let nom_defaut = format!("{}.{EXTENSION_VISU}", slug.trim_matches('-'));
        let _ = thread::Builder::new()
            .name("binamp-export-visu".into())
            .spawn(move || {
                if let Some(chemin) =
                    lancer_dialogue_exporter_visu(depart.as_deref(), &nom_defaut)
                {
                    let _ = tx.send(ResultatDialogue::ExporterVisu(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    /// Lance l'animation de motorisation physique des faders d'égaliseur vers `cible`.
    fn lancer_motorisation_eq(&mut self, cible: ReglageEq) {
        let mut depart = self.reglages.eq.clone();
        let structure_changee =
            depart.mode_bandes != cible.mode_bandes || depart.actif != cible.actif;
        if depart.mode_bandes != cible.mode_bandes {
            depart.changer_mode_bandes(cible.mode_bandes);
        }
        depart.actif = cible.actif;
        let diff_pre = (depart.preampli_db - cible.preampli_db).abs();
        let diff_bandes = depart
            .gains_actifs()
            .iter()
            .zip(cible.gains_actifs().iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        if diff_pre < 0.05 && diff_bandes < 0.05 {
            self.anim_faders_eq = None;
            self.reglages.eq = cible.clone();
            self.moteur.regler_eq(cible);
            return;
        }
        if structure_changee {
            self.reglages.eq = depart.clone();
            self.moteur.regler_eq(depart.clone());
        }
        self.anim_faders_eq = Some(AnimationFadersEq {
            depart,
            cible,
            ecoule: 0.0,
            duree: 0.42,
        });
    }

    /// Fait glisser physiquement les faders d'égaliseur (courbe servomoteur amortie) pendant un changement de preset.
    fn avancer_motorisation_eq(&mut self, dt: f32) {
        let Some(ref mut anim) = self.anim_faders_eq else {
            return;
        };
        anim.ecoule += dt.clamp(0.0, 0.05);
        let u = (anim.ecoule / anim.duree).clamp(0.0, 1.0);
        // Courbe servomoteur douce (accélération brève puis freinage amorti précis sur la cible)
        let ease = 1.0 - (1.0 - u).powi(3);
        let mut cur = anim.cible.clone();
        cur.preampli_db = anim.depart.preampli_db + (anim.cible.preampli_db - anim.depart.preampli_db) * ease;
        let g_dep = anim.depart.gains_actifs().to_vec();
        let g_cib = anim.cible.gains_actifs().to_vec();
        let g_cur = cur.gains_actifs_mut();
        for i in 0..g_cur.len().min(g_dep.len()).min(g_cib.len()) {
            g_cur[i] = g_dep[i] + (g_cib[i] - g_dep[i]) * ease;
        }
        let fini = u >= 1.0;
        let final_eq = if fini { anim.cible.clone() } else { cur };
        if fini {
            self.anim_faders_eq = None;
        }
        self.reglages.eq = final_eq.clone();
        self.moteur.regler_eq(final_eq);
        if fini {
            self.planifier_sauvegarde(false);
        }
    }

    /// Avance l'état partagé entre fenêtre mère et fenêtres filles (MIDI, messages de fond, analyse audio,
    /// horloge démo et motorisation des faders EQ).
    ///
    /// Appelée depuis `image()` avec le `dt` de l'hôte, ou en secours depuis `image_fille()` lorsque la mère
    /// n'a pas encore avancé l'image (mère masquée, réduite ou encore en attente), sans jamais avancer deux fois
    /// la même trame.
    fn avancer_etat_partage(&mut self, dt_suggere: Option<f32>) -> (binamp_audio::InstantaneMoteur, f32) {
        let anim_depart = self
            .anim_faders_eq
            .as_ref()
            .is_some_and(|a| a.ecoule <= 0.0);
        let dt_brut = match dt_suggere {
            Some(dt) => Some(dt),
            None => {
                let ecoule = self.derniere_avancee_etat.elapsed().as_secs_f32();
                if ecoule >= 0.006 || anim_depart {
                    Some(ecoule.max(1.0 / 120.0))
                } else {
                    None
                }
            }
        };
        let Some(dt) = dt_brut else {
            return (self.moteur.etat(), 0.0);
        };
        self.derniere_avancee_etat = Instant::now();
        self.traiter_evenements_midi();
        let etat = self.moteur.etat();
        self.traiter_messages_fond(&etat);
        self.synchroniser_analyse_moteur();
        let dt_eff = (dt + std::mem::take(&mut self.dt_en_attente)).clamp(0.001, 0.05);
        self.dernier_dt = dt_eff;
        self.temps_medias += dt_eff;
        if self.demo {
            self.temps_demo += dt_eff;
        }
        self.avancer_motorisation_eq(dt_eff);
        (etat, dt_eff)
    }

    /// Synchronise les banques GPU de médias v3 pour les paquets actifs (thème, déco, visu, FX).
    fn synchroniser_medias_paquets(&mut self, toile: &mut Toile) {
        if let (Some(ref ft), Some(ref p)) = (&self.reglages.theme_perso, &self.reglages.theme_perso_chemin) {
            if let Some(ref m) = ft.medias {
                if !m.est_vide() {
                    let clef = format!("theme:{}", p.display());
                    if self.banque_media_theme.clef != clef {
                        let res = charger_ressources_paquet(p, &["theme.json", "manifest.json"]);
                        self.banque_media_theme.charger(toile, clef, m, &res);
                    }
                } else if !self.banque_media_theme.clef.is_empty() {
                    self.banque_media_theme.vider(toile);
                }
            } else if !self.banque_media_theme.clef.is_empty() {
                self.banque_media_theme.vider(toile);
            }
        } else if !self.banque_media_theme.clef.is_empty() {
            self.banque_media_theme.vider(toile);
        }

        if let (Some(ref fd), Some(ref p)) = (&self.reglages.deco_perso, &self.reglages.deco_perso_chemin) {
            if let Some(ref m) = fd.medias {
                if !m.est_vide() {
                    let clef = format!("deco:{}", p.display());
                    if self.banque_media_deco.clef != clef {
                        let res = charger_ressources_paquet(p, &["deco.json", "manifest.json"]);
                        self.banque_media_deco.charger(toile, clef, m, &res);
                    }
                } else if !self.banque_media_deco.clef.is_empty() {
                    self.banque_media_deco.vider(toile);
                }
            } else if !self.banque_media_deco.clef.is_empty() {
                self.banque_media_deco.vider(toile);
            }
        } else if !self.banque_media_deco.clef.is_empty() {
            self.banque_media_deco.vider(toile);
        }

        if let (Some(ref fv), Some(ref p)) = (&self.reglages.visu_perso, &self.reglages.visu_perso_chemin) {
            if let Some(ref m) = fv.medias {
                if !m.est_vide() {
                    let clef = format!("visu:{}", p.display());
                    if self.banque_media_visu.clef != clef {
                        let res = charger_ressources_paquet(p, &["visu.json", "manifest.json"]);
                        self.banque_media_visu.charger(toile, clef, m, &res);
                    }
                } else if !self.banque_media_visu.clef.is_empty() {
                    self.banque_media_visu.vider(toile);
                }
            } else if !self.banque_media_visu.clef.is_empty() {
                self.banque_media_visu.vider(toile);
            }
        } else if !self.banque_media_visu.clef.is_empty() {
            self.banque_media_visu.vider(toile);
        }

        if let (Some(ref fx), Some(ref p)) = (&self.reglages.fx_perso, &self.reglages.fx_perso_chemin) {
            if let Some(ref m) = fx.medias {
                if !m.est_vide() {
                    let clef = format!("fx:{}", p.display());
                    if self.banque_media_fx.clef != clef {
                        let res = charger_ressources_paquet(p, &["fx.json", "manifest.json"]);
                        self.banque_media_fx.charger(toile, clef, m, &res);
                    }
                } else if !self.banque_media_fx.clef.is_empty() {
                    self.banque_media_fx.vider(toile);
                }
            } else if !self.banque_media_fx.clef.is_empty() {
                self.banque_media_fx.vider(toile);
            }
        } else if !self.banque_media_fx.clef.is_empty() {
            self.banque_media_fx.vider(toile);
        }
    }

    /// Indique si l'un des paquets v3 actifs possède un calque à animation continue (hors lecture).
    fn medias_paquets_animes_continus(&self) -> bool {
        self.reglages
            .theme_perso
            .as_ref()
            .and_then(|f| f.medias.as_ref())
            .is_some_and(|m| m.a_animation_continue())
            || self
                .reglages
                .deco_perso
                .as_ref()
                .and_then(|f| f.medias.as_ref())
                .is_some_and(|m| m.a_animation_continue())
            || self
                .reglages
                .visu_perso
                .as_ref()
                .and_then(|f| f.medias.as_ref())
                .is_some_and(|m| m.a_animation_continue())
            || self
                .reglages
                .fx_perso
                .as_ref()
                .and_then(|f| f.medias.as_ref())
                .is_some_and(|m| m.a_animation_continue())
    }

    fn regler_vitesse_lecture(&mut self, v: f32) {
        let v = v.clamp(0.25, 2.0);
        let v = if (v - 1.0).abs() < 0.015 { 1.0 } else { v };
        self.vitesse_lecture = v;
        self.moteur.regler_vitesse_lecture(v);
        self.notifier_statut(format!("VITESSE DE LECTURE : {:.2}×", v));
    }

    fn executer_action_raccourci(&mut self, act: ActionRaccourci) {
        match act {
            ActionRaccourci::PlayPause => {
                if self.moteur.etat().piste.is_none() && !self.playlist.est_vide() {
                    self.jouer_index(self.playlist.index_courant.unwrap_or(0));
                } else {
                    self.moteur.basculer_lecture();
                }
            }
            ActionRaccourci::Stop => self.moteur.stop(),
            ActionRaccourci::Suivant => self.piste_suivante(false),
            ActionRaccourci::Precedent => self.piste_precedente(),
            ActionRaccourci::Avancer5s => {
                let pos = self.moteur.etat().position_sec + 5.0;
                self.moteur.aller_a(pos);
            }
            ActionRaccourci::Reculer5s => {
                let pos = (self.moteur.etat().position_sec - 5.0).max(0.0);
                self.moteur.aller_a(pos);
            }
            ActionRaccourci::VolumePlus => {
                self.reglages.volume = (self.reglages.volume + 0.05).clamp(0.0, 1.0);
                self.moteur.regler_volume(self.reglages.volume);
            }
            ActionRaccourci::VolumeMoins => {
                self.reglages.volume = (self.reglages.volume - 0.05).clamp(0.0, 1.0);
                self.moteur.regler_volume(self.reglages.volume);
            }
            ActionRaccourci::Muet => {
                let m = !self.moteur.etat().muet;
                self.moteur.regler_muet(m);
            }
            ActionRaccourci::VitessePlus => {
                let nv = ((self.vitesse_lecture + 0.10) * 20.0).round() / 20.0;
                self.regler_vitesse_lecture(nv);
            }
            ActionRaccourci::VitesseMoins => {
                let nv = ((self.vitesse_lecture - 0.10) * 20.0).round() / 20.0;
                self.regler_vitesse_lecture(nv);
            }
            ActionRaccourci::VitesseNormale => self.regler_vitesse_lecture(1.0),
            ActionRaccourci::BasculerCurseurVitesse => {
                self.popover_vitesse = !self.popover_vitesse;
            }
            ActionRaccourci::Aleatoire => {
                self.playlist.aleatoire = !self.playlist.aleatoire;
            }
            ActionRaccourci::Repetition => {
                self.playlist.repetition = self.playlist.repetition.suivant();
            }
            ActionRaccourci::ModeLeger => {
                self.reglages.mode_leger = !self.reglages.mode_leger;
                self.planifier_sauvegarde(false);
            }
            ActionRaccourci::VisuSuivante => {
                let cible = self.reglages.mode_visu.suivant();
                self.visu_mere.declencher_transition(cible);
                self.visu_fille.declencher_transition(cible);
                if self.reglages.showcase.mode_rotation == ModeRotationVisu::Fixe {
                    self.reglages.mode_visu = cible;
                }
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("VISUALISATION : {}", cible.etiquette()));
            }
            ActionRaccourci::PaletteVisuSuivante => {
                self.reglages.palette_visu = self.reglages.palette_visu.suivante();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("PALETTE VISU : {}", self.reglages.palette_visu.etiquette()));
            }
            ActionRaccourci::PleinEcranVisu => self.basculer_plein_ecran_visu(),
            ActionRaccourci::PanneauVisu => {
                self.reglages.panneaux.basculer_visibilite(PanneauId::Visu);
                self.planifier_sauvegarde(false);
            }
            ActionRaccourci::PanneauFx => {
                self.reglages.panneaux.basculer_visibilite(PanneauId::Fx);
                self.planifier_sauvegarde(false);
            }
            ActionRaccourci::PanneauPlaylist => {
                self.reglages.panneaux.basculer_visibilite(PanneauId::Playlist);
                self.planifier_sauvegarde(false);
            }
            ActionRaccourci::PanneauParametres => {
                self.reglages.panneaux.basculer_visibilite(PanneauId::Parametres);
                if self.reglages.panneaux.parametres != EtatPanneau::Masque {
                    self.params_ui.catalogue_themes = lister_catalogue_themes();
                } else {
                    self.params_ui.modale_themes_ouverte = false;
                }
                self.planifier_sauvegarde(false);
            }
            ActionRaccourci::BasculerEq => self.basculer_audio_rack(RackFxId::Egaliseur),
            ActionRaccourci::BasculerCompresseur => self.basculer_audio_rack(RackFxId::Compresseur),
            ActionRaccourci::BasculerSpatial => self.basculer_audio_rack(RackFxId::Spatial),
        }
    }

    fn appliquer_midi_continu(&mut self, cible: CibleContinueMidi, norm: f32) {
        let t = norm.clamp(0.0, 1.0);
        match cible {
            CibleContinueMidi::Volume => {
                self.reglages.volume = t;
                self.moteur.regler_volume(t);
            }
            CibleContinueMidi::Balance => {
                let mut b = t * 2.0 - 1.0;
                if b.abs() < 0.04 {
                    b = 0.0;
                }
                self.reglages.balance = b;
                self.moteur.regler_balance(b);
            }
            CibleContinueMidi::VitesseLecture => {
                let v = 0.25 + t * 1.75;
                let v = if (v - 1.0).abs() < 0.03 { 1.0 } else { v };
                self.vitesse_lecture = v;
                self.moteur.regler_vitesse_lecture(v);
            }
            CibleContinueMidi::PositionPiste => {
                let etat = self.moteur.etat();
                let (_, _, _, duree) = self.infos_piste_courante(&etat);
                if duree > 0.1 {
                    self.moteur.aller_a(t as f64 * duree);
                }
            }
            CibleContinueMidi::EqPreampli => {
                self.reglages.eq.preampli_db = -12.0 + t * 24.0;
                self.reglages.eq.actif = true;
                self.moteur.regler_eq(self.reglages.eq.clone());
            }
            CibleContinueMidi::CompSeuil => {
                self.reglages.effets.compresseur.seuil_db = -40.0 + t * 40.0;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::CompRatio => {
                self.reglages.effets.compresseur.ratio = 1.0 + t * 19.0;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::CompAttaque => {
                self.reglages.effets.compresseur.attaque_ms = 0.2 + t * 99.8;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::CompRelachement => {
                self.reglages.effets.compresseur.relachement_ms = 10.0 + t * 990.0;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::CompGain => {
                self.reglages.effets.compresseur.gain_db = -6.0 + t * 24.0;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::CompMix => {
                self.reglages.effets.compresseur.mix = t;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::SpatialLargeur => {
                self.reglages.effets.spatial.largeur = t * 2.0;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::SpatialMonoGraves => {
                self.reglages.effets.spatial.mono_basses_hz = t * 300.0;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
            CibleContinueMidi::SpatialEspace => {
                self.reglages.effets.spatial.espace = t;
                self.moteur.regler_effets(self.reglages.effets.clone());
            }
        }
    }

    fn traiter_evenements_midi(&mut self) {
        let mut evs = Vec::new();
        self.midi.drainer(&mut evs);
        for ev in evs {
            if let Some(cible_app) = self.params_ui.apprentissage {
                match (cible_app, ev) {
                    (
                        CibleApprentissage::Action(act),
                        EvenementMidi::NoteOn { canal, note, .. },
                    ) => {
                        let d = Declencheur::MidiNote {
                            canal: Some(canal),
                            note,
                        };
                        let etiq = d.etiquette();
                        self.reglages.assignations.assigner_action(act, d);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                        continue;
                    }
                    (
                        CibleApprentissage::Action(act),
                        EvenementMidi::ControlChange { canal, cc, valeur },
                    ) if valeur >= 64 => {
                        let d = Declencheur::MidiCcBouton {
                            canal: Some(canal),
                            cc,
                        };
                        let etiq = d.etiquette();
                        self.reglages.assignations.assigner_action(act, d);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                        continue;
                    }
                    (
                        CibleApprentissage::ContinuMidi(cible),
                        EvenementMidi::ControlChange { canal, cc, .. },
                    ) => {
                        let src = SourceContinueMidi::Cc {
                            canal: Some(canal),
                            cc,
                        };
                        self.reglages.assignations.assigner_continu(cible, src);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {}", cible.libelle(), src.etiquette()));
                        continue;
                    }
                    (
                        CibleApprentissage::ContinuMidi(cible),
                        EvenementMidi::PitchBend { canal, .. },
                    ) => {
                        let src = SourceContinueMidi::PitchBend { canal: Some(canal) };
                        self.reglages.assignations.assigner_continu(cible, src);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {}", cible.libelle(), src.etiquette()));
                        continue;
                    }
                    _ => continue,
                }
            }

            if let Some(act) = self.reglages.assignations.trouver_midi(ev) {
                self.executer_action_raccourci(act);
            }
            let cibles = self.reglages.assignations.cibles_continues(ev);
            for (cible, norm) in cibles {
                self.appliquer_midi_continu(cible, norm);
            }
        }
    }

    fn ouvrir_selecteur_sauver_playlist(&self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self
            .playlist
            .fichier_source
            .clone()
            .or_else(|| self.dossier_depart_selecteur());
        let nom_defaut = if self.playlist.nom.is_empty()
            || self.playlist.nom == "Principale"
            || self.playlist.nom == "Session"
        {
            "ma-collection.playlist".to_string()
        } else {
            let propre: String = self
                .playlist
                .nom
                .chars()
                .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '-' })
                .collect();
            format!("{}.playlist", propre.trim())
        };
        let _ = thread::Builder::new()
            .name("binamp-sauver-pl".into())
            .spawn(move || {
                if let Some(chemin) =
                    lancer_dialogue_sauver_playlist(depart.as_deref(), &nom_defaut)
                {
                    let _ = tx.send(ResultatDialogue::SauverPlaylist(chemin));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn charger_collection_playlist(&mut self, chemin: &std::path::Path) {
        let ext = chemin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "playlist" {
            match Playlist::charger_fichier_playlist(chemin) {
                Ok(pl) => {
                    let nom = pl.nom.clone();
                    let n = pl.len();
                    self.playlist = pl;
                    self.playlist_ui.selection = None;
                    self.playlist_ui.defilement = 0.0;
                    if !self.demo {
                        let _ = self.playlist.sauvegarder_defaut();
                    }
                    if n > 0 {
                        self.jouer_index(0);
                    }
                    self.notifier_statut(format!(
                        "PLAYLIST CHARGÉE : {} ({n} PISTES)",
                        nom.to_ascii_uppercase()
                    ));
                }
                Err(err) => {
                    self.notifier_statut(format!("ERREUR PLAYLIST : {err}"));
                }
            }
        } else {
            let nom = chemin
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Playlist")
                .to_string();
            let mut pl = Playlist::nouvelle(nom.clone());
            let n = pl.importer_playlist(chemin);
            if n > 0 {
                self.playlist = pl;
                self.playlist_ui.selection = None;
                self.playlist_ui.defilement = 0.0;
                if !self.demo {
                    let _ = self.playlist.sauvegarder_defaut();
                }
                self.jouer_index(0);
                self.notifier_statut(format!(
                    "PLAYLIST CHARGÉE : {} ({n} PISTES)",
                    nom.to_ascii_uppercase()
                ));
            } else {
                self.notifier_statut("AUCUNE PISTE TROUVÉE DANS CETTE PLAYLIST");
            }
        }
    }

    fn enregistrer_playlist_vers(&mut self, mut chemin: PathBuf) {
        let ext = chemin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext.is_empty() {
            chemin.set_extension("playlist");
        }
        let ext_eff = chemin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext_eff == "m3u" || ext_eff == "m3u8" {
            match self.playlist.exporter_m3u8(&chemin) {
                Ok(()) => self.notifier_statut(format!("M3U8 EXPORTÉE : {}", chemin.display())),
                Err(e) => self.notifier_statut(format!("ERREUR EXPORT : {e}")),
            }
        } else {
            if let Some(stem) = chemin.file_stem().and_then(|s| s.to_str()) {
                if !stem.trim().is_empty() {
                    self.playlist.nom = stem.trim().to_string();
                }
            }
            match self.playlist.enregistrer_playlist(&chemin) {
                Ok(()) => {
                    self.playlist.fichier_source = Some(chemin.clone());
                    if !self.demo {
                        let _ = self.playlist.sauvegarder_defaut();
                    }
                    self.notifier_statut(format!(
                        "PLAYLIST ENREGISTRÉE : {}",
                        chemin
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("collection.playlist")
                    ));
                }
                Err(e) => self.notifier_statut(format!("ERREUR SAUVEGARDE : {e}")),
            }
        }
    }

    fn titre_entete_playlist(&self) -> String {
        let nom = self.playlist.nom.trim();
        if nom.is_empty() || nom.eq_ignore_ascii_case("principale") || nom.eq_ignore_ascii_case("session") {
            format!("[ PLAYLIST · {} ]", self.playlist.len())
        } else {
            format!("[ PLAYLIST · {} · {} ]", nom.to_ascii_uppercase(), self.playlist.len())
        }
    }

    fn notifier_statut(&mut self, msg: impl Into<String>) {
        self.message_statut = Some((msg.into(), Instant::now()));
    }

    fn ouvrir_modale_tags_courante(&mut self) {
        let idx = self
            .playlist
            .index_courant
            .or(self.playlist_ui.selection)
            .or_else(|| if !self.playlist.est_vide() { Some(0) } else { None });
        if let Some(i) = idx {
            if let Some(p) = self.playlist.pistes.get(i).cloned() {
                let infos_flux = self.moteur.etat().infos;
                let flux_ref = if infos_flux.frequence_hz > 0 {
                    Some(&infos_flux)
                } else {
                    None
                };
                self.modale_tags.ouvrir_pour_piste(i, &p, flux_ref, self.demo);
                self.modale_aide = false;
                if self.reglages.panneaux.parametres == EtatPanneau::Ancre {
                    self.reglages.panneaux.parametres = EtatPanneau::Masque;
                }
            }
        } else {
            self.notifier_statut("AUCUNE PISTE À INSPECTER");
        }
    }

    fn ouvrir_modale_export(&mut self, portee_preferee: Option<PorteeExport>) {
        if let Ok(mut p) = self.modale_export.progres.lock() {
            if !p.en_cours {
                p.erreur = None;
                p.message_fin = None;
                p.detail_fin = None;
                p.annulation_demandee = false;
            }
        }
        self.modale_export.portee = match portee_preferee {
            Some(p) => p,
            None => {
                if self.piste_cible_export().is_some() {
                    PorteeExport::PisteCourante
                } else if !self.playlist.est_vide() {
                    PorteeExport::PlaylistComplete
                } else if self.modale_export.fichier_externe.is_some() {
                    PorteeExport::FichierExterne
                } else {
                    PorteeExport::PisteCourante
                }
            }
        };
        self.modale_export.ouverte = true;
    }

    fn infos_source_export_active(&self) -> Option<InfosSourceExport> {
        match self.modale_export.portee {
            PorteeExport::PlaylistComplete => None,
            PorteeExport::FichierExterne => {
                let ch = self.modale_export.fichier_externe.as_ref()?;
                let nom = ch
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| ch.display().to_string());
                let taille = std::fs::metadata(ch).ok().map(|m| m.len());
                Some(InfosSourceExport {
                    nom,
                    est_video: est_conteneur_video(ch),
                    taille_octets: taille,
                    duree_sec: 0.0,
                })
            }
            PorteeExport::PisteCourante => {
                let p = self.piste_cible_export()?;
                let nom = if !p.titre.is_empty() {
                    if p.artiste.is_empty() {
                        p.titre.clone()
                    } else {
                        format!("{} — {}", p.artiste, p.titre)
                    }
                } else {
                    p.chemin
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default()
                };
                let taille = std::fs::metadata(&p.chemin).ok().map(|m| m.len());
                Some(InfosSourceExport {
                    nom,
                    est_video: est_conteneur_video(&p.chemin),
                    taille_octets: taille,
                    duree_sec: p.duree_sec,
                })
            }
        }
    }

    fn ouvrir_selecteur_source_export(&mut self) {
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        let depart = self.dossier_depart_selecteur();
        let _ = thread::Builder::new()
            .name("binamp-dlg-src-export".into())
            .spawn(move || {
                let chemins = lancer_dialogue_systeme(false, depart.as_deref());
                if let Some(ch) = chemins.into_iter().next() {
                    let _ = tx.send(ResultatDialogue::ChoisirSourceExport(ch));
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                }
            });
    }

    fn chemin_source_export_unique(&self) -> Option<(PathBuf, String)> {
        match self.modale_export.portee {
            PorteeExport::FichierExterne => {
                let ch = self.modale_export.fichier_externe.clone()?;
                let base = ch
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "audio".into());
                Some((ch, base))
            }
            PorteeExport::PisteCourante => {
                let piste = self.piste_cible_export()?;
                let base = if !piste.titre.is_empty() {
                    if piste.artiste.is_empty() {
                        piste.titre.clone()
                    } else {
                        format!("{} - {}", piste.artiste, piste.titre)
                    }
                } else {
                    piste
                        .chemin
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "piste".into())
                };
                Some((piste.chemin, base))
            }
            PorteeExport::PlaylistComplete => None,
        }
    }

    fn piste_cible_export(&self) -> Option<binamp_biblio::Piste> {
        self.playlist
            .piste_courante()
            .or_else(|| {
                self.playlist_ui
                    .selection
                    .and_then(|i| self.playlist.pistes.get(i))
            })
            .or_else(|| self.playlist.pistes.first())
            .cloned()
    }

    fn export_en_cours(&self) -> bool {
        self.modale_export
            .progres
            .lock()
            .map(|p| p.en_cours)
            .unwrap_or(false)
    }

    fn ouvrir_selecteur_export(&mut self) {
        if self.demo {
            self.notifier_statut("EXPORT AUDIO DÉSACTIVÉ EN MODE DÉMO");
            return;
        }
        let fmt = self.modale_export.format;
        let tx = self.tx_fichiers.clone();
        let reveil = self.reveil.clone();
        match self.modale_export.portee {
            PorteeExport::PisteCourante | PorteeExport::FichierExterne => {
                let Some((chemin_src, base)) = self.chemin_source_export_unique() else {
                    self.notifier_statut("AUCUN FICHIER SOURCE À EXPORTER");
                    return;
                };
                let depart = self
                    .dossier_depart_selecteur()
                    .or_else(|| chemin_src.parent().map(PathBuf::from));
                let nom_defaut = nom_fichier_export(None, &base, fmt);
                let _ = thread::Builder::new()
                    .name("binamp-dlg-export".into())
                    .spawn(move || {
                        if let Some(chemin) =
                            lancer_dialogue_export_fichier(depart.as_deref(), &nom_defaut, fmt)
                        {
                            let _ = tx.send(ResultatDialogue::ExporterPiste(chemin));
                            if let Some(r) = reveil {
                                r.reveiller();
                            }
                        }
                    });
            }
            PorteeExport::PlaylistComplete => {
                if self.playlist.est_vide() {
                    self.notifier_statut("LA PLAYLIST EST VIDE");
                    return;
                }
                let depart = self.dossier_depart_selecteur().or_else(|| {
                    self.playlist
                        .pistes
                        .first()
                        .and_then(|p| p.chemin.parent().map(PathBuf::from))
                });
                let _ = thread::Builder::new()
                    .name("binamp-dlg-export-pl".into())
                    .spawn(move || {
                        if let Some(dossier) = lancer_dialogue_export_dossier(depart.as_deref()) {
                            let _ = tx.send(ResultatDialogue::ExporterPlaylist(dossier));
                            if let Some(r) = reveil {
                                r.reveiller();
                            }
                        }
                    });
            }
        }
    }

    fn lancer_tache_export(&mut self, taches: Vec<(PathBuf, PathBuf, String)>) {
        if taches.is_empty() || self.export_en_cours() {
            return;
        }
        let options = OptionsExport {
            format: self.modale_export.format,
            appliquer_fx: self.modale_export.appliquer_fx,
            eq: self.reglages.eq.clone(),
            effets: self.reglages.effets.clone(),
        };
        let progres = Arc::clone(&self.modale_export.progres);
        let annule = Arc::clone(&self.modale_export.annule);
        annule.store(false, Ordering::Relaxed);
        let total = taches.len();
        let est_vid0 = est_conteneur_video(&taches[0].0);
        if let Ok(mut p) = progres.lock() {
            *p = ProgresExport {
                en_cours: true,
                annulation_demandee: false,
                index_piste: 0,
                total_pistes: total,
                nom_piste: taches[0].2.clone(),
                etape: EtapeExport::Ouverture,
                progression_piste: Some(0.0),
                duree_traitee_sec: 0.0,
                duree_totale_sec: 0.0,
                octets_ecrits: 0,
                vitesse_x: 0.0,
                est_video: est_vid0,
                message_fin: None,
                detail_fin: None,
                erreur: None,
            };
        }
        let reveil = self.reveil.clone();
        let _ = thread::Builder::new()
            .name("binamp-export".into())
            .spawn(move || {
                let debut_lot = Instant::now();
                let mut reussies = 0usize;
                let mut octets_totaux: u64 = 0;
                let mut dernier_nom_dst = String::new();
                let mut derniere_erreur: Option<String> = None;
                for (idx, (src, dst, nom)) in taches.into_iter().enumerate() {
                    if annule.load(Ordering::Relaxed) {
                        derniere_erreur = Some("Export annulé — fichier partiel nettoyé.".into());
                        break;
                    }
                    let est_vid = est_conteneur_video(&src);
                    if let Ok(mut p) = progres.lock() {
                        p.index_piste = idx;
                        p.nom_piste = nom.clone();
                        p.etape = EtapeExport::Ouverture;
                        p.progression_piste = Some(0.0);
                        p.duree_traitee_sec = 0.0;
                        p.duree_totale_sec = 0.0;
                        p.octets_ecrits = 0;
                        p.vitesse_x = 0.0;
                        p.est_video = est_vid;
                    }
                    if let Some(ref r) = reveil {
                        r.reveiller();
                    }
                    let prog_cb = Arc::clone(&progres);
                    let rev_cb = reveil.clone();
                    match exporter_piste_detaille(&src, &dst, &options, &annule, |av| {
                        if let Ok(mut p) = prog_cb.lock() {
                            p.etape = av.etape;
                            p.progression_piste = av.progression;
                            p.duree_traitee_sec = av.duree_traitee_sec;
                            p.duree_totale_sec = av.duree_totale_sec;
                            p.octets_ecrits = av.octets_ecrits;
                            p.vitesse_x = av.vitesse_x;
                            p.est_video = av.est_video;
                        }
                        if let Some(ref r) = rev_cb {
                            r.reveiller();
                        }
                    }) {
                        Ok(()) => {
                            reussies += 1;
                            octets_totaux += std::fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
                            dernier_nom_dst = dst
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                        }
                        Err(e) => {
                            if annule.load(Ordering::Relaxed) {
                                derniere_erreur =
                                    Some("Export annulé — fichier partiel nettoyé.".into());
                                break;
                            }
                            derniere_erreur = Some(format!("{nom} : {e}"));
                        }
                    }
                }
                let ecoule = debut_lot.elapsed().as_secs_f32();
                if let Ok(mut p) = progres.lock() {
                    p.en_cours = false;
                    p.annulation_demandee = false;
                    p.progression_piste = Some(1.0);
                    p.etape = EtapeExport::Termine;
                    if let Some(err) = derniere_erreur {
                        p.erreur = Some(err);
                    } else if reussies == 1 {
                        p.message_fin = Some(format!(
                            "EXPORT TERMINÉ ({})",
                            options.format.etiquette()
                        ));
                        p.detail_fin = Some(format!(
                            "{} ({}) en {:.1} s",
                            dernier_nom_dst,
                            formater_taille_si(octets_totaux),
                            ecoule
                        ));
                    } else {
                        p.message_fin = Some(format!(
                            "{reussies}/{total} PISTES EXPORTÉES ({})",
                            options.format.etiquette()
                        ));
                        p.detail_fin = Some(format!(
                            "Volume total : {} en {:.1} s",
                            formater_taille_si(octets_totaux),
                            ecoule
                        ));
                    }
                }
                if let Some(r) = reveil {
                    r.reveiller();
                }
            });
    }

    fn a_modale_ouverte(&self) -> bool {
        self.menu_visu.ouvert
            || self.menu_ctx.est_ouvert()
            || self.modale_tags.ouverte
            || self.reglages.panneaux.parametres == EtatPanneau::Ancre
    }

    fn synchroniser_pochette(&mut self, toile: &mut Toile) {
        if self.demo {
            if !self.a_pochette_courante {
                let poch = generer_pochette_demo();
                let tex = match self.texture_pochette {
                    Some(t) => t,
                    None => {
                        let t = toile.creer_texture(
                            poch.largeur,
                            poch.hauteur,
                            FormatTexture::Couleur,
                            false,
                        );
                        self.texture_pochette = Some(t);
                        t
                    }
                };
                toile.ecrire_texture(tex, [0, 0, poch.largeur, poch.hauteur], &poch.rgba);
                let tex_c = match self.texture_pochette_carree {
                    Some(t) => t,
                    None => {
                        let t = toile.creer_texture(
                            poch.largeur,
                            poch.hauteur,
                            FormatTexture::Couleur,
                            false,
                        );
                        self.texture_pochette_carree = Some(t);
                        t
                    }
                };
                toile.ecrire_texture(tex_c, [0, 0, poch.largeur, poch.hauteur], &poch.rgba_carre);
                let grille = echantillonner_pochette_oled_16x16(
                    &poch.rgba_carre,
                    poch.largeur,
                    poch.hauteur,
                );
                self.pochette_rgba_carre = Some((poch.rgba_carre, poch.largeur, poch.hauteur));
                self.version_pochette = self.version_pochette.wrapping_add(1);
                self.pochette_oled_pixels = Some(grille);
                self.palette_piste = Some(PalettePiste::depuis_grille_oled(&grille));
                self.a_pochette_courante = true;
                self.appliquer_theme_effectif();
            }
            return;
        }

        let chemin_actuel = self.playlist.piste_courante().map(|p| p.chemin.clone());
        if chemin_actuel == self.pochette_chemin {
            return;
        }
        self.pochette_chemin = chemin_actuel.clone();
        self.a_pochette_courante = false;
        self.pochette_oled_pixels = None;
        self.pochette_rgba_carre = None;
        self.boucle_video = None;
        self.boucle_video_clef = None;
        self.boucle_video_temps = 0.0;
        self.boucle_video_dernier_idx = None;
        self.version_pochette = self.version_pochette.wrapping_add(1);

        let Some(chemin) = chemin_actuel else {
            self.palette_piste = None;
            self.appliquer_theme_effectif();
            return;
        };
        if let Some(poch) = charger_pochette_disque(&chemin) {
            let tex = match self.texture_pochette {
                Some(t) => t,
                None => {
                    let t = toile.creer_texture(
                        poch.largeur,
                        poch.hauteur,
                        FormatTexture::Couleur,
                        false,
                    );
                    self.texture_pochette = Some(t);
                    t
                }
            };
            toile.ecrire_texture(tex, [0, 0, poch.largeur, poch.hauteur], &poch.rgba);
            let tex_c = match self.texture_pochette_carree {
                Some(t) => t,
                None => {
                    let t = toile.creer_texture(
                        poch.largeur,
                        poch.hauteur,
                        FormatTexture::Couleur,
                        false,
                    );
                    self.texture_pochette_carree = Some(t);
                    t
                }
            };
            toile.ecrire_texture(tex_c, [0, 0, poch.largeur, poch.hauteur], &poch.rgba_carre);
            let grille = echantillonner_pochette_oled_16x16(
                &poch.rgba_carre,
                poch.largeur,
                poch.hauteur,
            );
            self.pochette_rgba_carre = Some((poch.rgba_carre, poch.largeur, poch.hauteur));
            self.pochette_oled_pixels = Some(grille);
            self.palette_piste = Some(PalettePiste::depuis_grille_oled(&grille));
            self.a_pochette_courante = true;
            self.appliquer_theme_effectif();
        } else {
            let cle = self
                .playlist
                .piste_courante()
                .map(|p| format!("{}|{}", p.titre, p.artiste))
                .unwrap_or_else(|| chemin.display().to_string());
            self.palette_piste = Some(PalettePiste::depuis_cle_texte(&cle));
            self.appliquer_theme_effectif();
        }
    }

    /// Gère l'extraction asynchrone et l'animation en boucle ping-pong des miniatures vidéo
    /// selon le budget graphique actif :
    /// - `Sobre` : frame fixe uniquement (0 % CPU/GPU en lecture) ;
    /// - `Equilibre` : boucle légère 18 frames à 8 IPS (~4,5 Mio RAM) ;
    /// - `Riche` : boucle fluide 36 frames à 12 IPS (~9 Mio RAM).
    fn synchroniser_boucle_video(
        &mut self,
        toile: &mut Toile,
        dt: f32,
        en_lecture: bool,
        duree_sec: f64,
    ) {
        if self.demo {
            return;
        }
        let budget = self.reglages.budget;
        let chemin_actuel = self.playlist.piste_courante().map(|p| p.chemin.clone());

        // 1. Vider les résultats asynchrones arrivés du thread d'extraction vidéo
        while let Ok((ch_recu, bud_recu, bv_opt)) = self.rx_boucle_video.try_recv() {
            if chemin_actuel.as_ref() == Some(&ch_recu) && bud_recu == budget {
                self.boucle_video = bv_opt;
                self.boucle_video_temps = 0.0;
                self.boucle_video_dernier_idx = None;
            }
        }

        // 2. Adapter la boucle au budget graphique courant
        let params = match budget {
            BudgetGraphique::Sobre => None,
            BudgetGraphique::Equilibre => Some((18_usize, 8.0_f32)),
            BudgetGraphique::Riche => Some((36_usize, 12.0_f32)),
        };

        let Some((nb_frames, ips)) = params else {
            // Budget Sobre : libérer toute boucle en mémoire et restaurer la frame représentative fixe
            if self.boucle_video.is_some() || self.boucle_video_clef.is_some() {
                self.boucle_video = None;
                self.boucle_video_clef = None;
                self.boucle_video_temps = 0.0;
                self.boucle_video_dernier_idx = None;
                if let Some((ref rgba_c, l, h)) = self.pochette_rgba_carre {
                    if let Some(tex_c) = self.texture_pochette_carree {
                        toile.ecrire_texture(tex_c, [0, 0, l, h], rgba_c);
                    }
                    if let Some(tex_d) = self.texture_pochette {
                        let disque_rgba = appliquer_masque_disque_cd(rgba_c, l, h);
                        toile.ecrire_texture(tex_d, [0, 0, l, h], &disque_rgba);
                    }
                    self.pochette_oled_pixels = Some(echantillonner_pochette_oled_16x16(rgba_c, l, h));
                }
            }
            return;
        };

        // 3. Lancer l'extraction asynchrone si la piste courante est une vidéo non encore préparée pour ce budget
        if let Some(ref chemin) = chemin_actuel {
            if est_fichier_video(chemin) {
                let clef_cible = (chemin.clone(), budget);
                if self.boucle_video_clef.as_ref() != Some(&clef_cible) {
                    self.boucle_video_clef = Some(clef_cible);
                    self.boucle_video = None;
                    self.boucle_video_temps = 0.0;
                    self.boucle_video_dernier_idx = None;
                    let tx = self.tx_boucle_video.clone();
                    let chemin_th = chemin.clone();
                    let reveil = self.reveil.clone();
                    let _ = thread::Builder::new()
                        .name("binamp-boucle-video".into())
                        .spawn(move || {
                            let res = extraire_boucle_video(&chemin_th, duree_sec, nb_frames, ips);
                            let _ = tx.send((chemin_th, budget, res));
                            if let Some(r) = reveil {
                                r.reveiller();
                            }
                        });
                }
            }
        }

        // 4. Avancer la boucle uniquement quand la lecture est active (0 upload GPU en pause ou masqué)
        if !en_lecture {
            return;
        }
        let Some(ref bv) = self.boucle_video else {
            return;
        };
        if bv.frames_carre.is_empty() {
            return;
        }
        self.boucle_video_temps += dt.clamp(0.0, 0.1);
        let idx = bv.index_frame_pingpong(self.boucle_video_temps);
        if self.boucle_video_dernier_idx == Some(idx) {
            return;
        }
        self.boucle_video_dernier_idx = Some(idx);

        let frame_carre = &bv.frames_carre[idx];
        let (l, h) = (bv.largeur, bv.hauteur);
        let tex_c = match self.texture_pochette_carree {
            Some(t) => t,
            None => {
                let t = toile.creer_texture(l, h, FormatTexture::Couleur, false);
                self.texture_pochette_carree = Some(t);
                t
            }
        };
        toile.ecrire_texture(tex_c, [0, 0, l, h], frame_carre);

        let frame_disque = appliquer_masque_disque_cd(frame_carre, l, h);
        let tex_d = match self.texture_pochette {
            Some(t) => t,
            None => {
                let t = toile.creer_texture(l, h, FormatTexture::Couleur, false);
                self.texture_pochette = Some(t);
                t
            }
        };
        toile.ecrire_texture(tex_d, [0, 0, l, h], &frame_disque);
        self.pochette_oled_pixels = Some(echantillonner_pochette_oled_16x16(frame_carre, l, h));
        self.a_pochette_courante = true;
    }

    fn synchroniser_textures_papier(&mut self, toile: &mut Toile) -> Option<JeuTexturesPapier> {
        if self.theme.style != StyleTheme::Papier {
            return None;
        }
        let grain_q = (self.reglages.grain_papier.clamp(0.0, 1.0) * 100.0).round() as u8;
        let clef = (self.theme.fond.0, self.theme.mode, grain_q);
        if self.clef_texture_papier == Some(clef) && self.textures_papier.is_some() {
            return self.textures_papier;
        }
        let jeu = mettre_a_jour_textures_papier(
            toile,
            self.textures_papier,
            self.theme.fond,
            self.theme.mode,
            self.reglages.grain_papier,
        );
        self.textures_papier = Some(jeu);
        self.clef_texture_papier = Some(clef);
        Some(jeu)
    }

    fn synchroniser_textures_metal(&mut self, toile: &mut Toile) -> Option<JeuTexturesMetal> {
        if !matches!(self.theme.style, StyleTheme::Hifi | StyleTheme::GoldenHifi) {
            return None;
        }
        let ft = self.theme.full_theme_actif();
        let ver_jaq = if ft && self.a_pochette_courante {
            self.version_pochette
        } else {
            0
        };
        let clef = (self.theme.style, self.theme.fond.0, self.theme.mode, ft, ver_jaq);
        if self.clef_texture_metal == Some(clef) && self.textures_metal.is_some() {
            return self.textures_metal;
        }
        let source_jaq = if ft && self.a_pochette_courante {
            self.pochette_rgba_carre
                .as_ref()
                .map(|(rgba, l, h)| SourceJaquette {
                    rgba,
                    largeur: *l,
                    hauteur: *h,
                })
        } else {
            None
        };
        let mut jeu = mettre_a_jour_textures_metal(
            toile,
            self.textures_metal,
            self.theme.fond,
            self.theme.mode,
            source_jaq,
        );
        if self.theme.style == StyleTheme::GoldenHifi {
            let exist_golden = self.textures_metal.and_then(|j| j.sprites.golden);
            jeu.sprites.golden = Some(mettre_a_jour_sprites_golden_hifi(
                toile,
                exist_golden,
                self.theme.mode,
                source_jaq,
            ));
        }
        self.textures_metal = Some(jeu);
        self.clef_texture_metal = Some(clef);
        Some(jeu)
    }

    fn options_disque_courantes(&self) -> OptionsDisque {
        OptionsDisque {
            style: self.reglages.style_disque,
            glow_rotation: self.reglages.glow_disque,
            texture_pochette: if self.a_pochette_courante {
                self.texture_pochette
            } else {
                None
            },
            texture_jaquette: if self.a_pochette_courante {
                self.texture_pochette_carree
            } else {
                None
            },
        }
    }

    fn nom_preset_eq_courant(&self, eq: &ReglageEq) -> String {
        let gains = eq.gains_actifs();
        if let Some(ref nom) = self.reglages.nom_preset_eq {
            if let Some(p) = self.reglages.presets_eq.iter().find(|p| &p.nom == nom) {
                if p.reglage.mode_bandes == eq.mode_bandes
                    && p.reglage.gains_actifs() == gains
                    && (p.reglage.preampli_db - eq.preampli_db).abs() < 0.05
                {
                    return nom.clone();
                }
            }
            if let Some(&p) = PrereglageEq::TOUS
                .iter()
                .find(|p| p.nom().eq_ignore_ascii_case(nom))
            {
                if p.reglage_pour_mode(eq.mode_bandes).gains_actifs() == gains {
                    return p.nom().to_string();
                }
            }
        }
        for p in PrereglageEq::TOUS {
            if p.reglage_pour_mode(eq.mode_bandes).gains_actifs() == gains {
                return p.nom().to_string();
            }
        }
        for p in &self.reglages.presets_eq {
            if p.reglage.mode_bandes == eq.mode_bandes
                && p.reglage.gains_actifs() == gains
                && (p.reglage.preampli_db - eq.preampli_db).abs() < 0.05
            {
                return p.nom.clone();
            }
        }
        "PERSONNALISÉ".into()
    }

    fn appliquer_action_menu_contextuel(
        &mut self,
        act: ActionMenuContextuel,
        est_fille: bool,
    ) {
        let menu = if est_fille {
            &mut self.menu_ctx_fille
        } else {
            &mut self.menu_ctx
        };
        match act {
            ActionMenuContextuel::Aucune => {}
            ActionMenuContextuel::Fermer => {
                menu.fermer();
            }
            ActionMenuContextuel::BasculerGlowDisque => {
                self.reglages.glow_disque = !self.reglages.glow_disque;
                self.reglages.memoriser_prefs_theme_courant();
                self.planifier_sauvegarde(false);
                self.notifier_statut(if self.reglages.glow_disque {
                    "GLOW DISQUE : ACTIVÉ"
                } else {
                    "GLOW DISQUE : DÉSACTIVÉ"
                });
            }
            ActionMenuContextuel::ChoisirDecoration(td) => {
                self.reglages.choisir_decoration(td);
                self.appliquer_theme_effectif();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("DÉCORATION : {}", td.etiquette()));
            }
            ActionMenuContextuel::ChoisirStyleDisque(st) => {
                self.reglages.style_disque = st;
                self.reglages.memoriser_prefs_theme_courant();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("DISQUE : {}", st.etiquette()));
            }
            ActionMenuContextuel::ChoisirStyleCassette(st) => {
                self.reglages.style_cassette = st;
                self.reglages.memoriser_prefs_theme_courant();
                menu.fermer();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("CASSETTE : {}", st.etiquette()));
            }
            ActionMenuContextuel::ChoisirStyleLecteur(st) => {
                self.reglages.style_lecteur_vertical = st;
                self.reglages.memoriser_prefs_theme_courant();
                menu.fermer();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("LECTEUR VERTICAL : {}", st.etiquette()));
            }
            ActionMenuContextuel::ChoisirStyleCarte(st) => {
                self.reglages.style_carte = st;
                self.reglages.memoriser_prefs_theme_courant();
                menu.fermer();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("CARTE PERFORÉE : {}", st.etiquette()));
            }
            ActionMenuContextuel::AppliquerDecoPerso(idx) => {
                if let Some((chemin, fd)) = self.params_ui.decos_utilisateur.get(idx).cloned() {
                    let nom = fd.nom.clone();
                    menu.fermer();
                    self.reglages.appliquer_fichier_deco_depuis(Some(chemin), fd);
                    self.appliquer_theme_effectif();
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("DÉCORATION : {nom}"));
                }
            }
            ActionMenuContextuel::ImporterDeco => {
                menu.fermer();
                self.ouvrir_selecteur_importer_deco();
            }
            ActionMenuContextuel::ExporterDeco => {
                menu.fermer();
                self.ouvrir_selecteur_exporter_deco();
            }
            ActionMenuContextuel::ChoisirModeOnde(m) => {
                self.reglages.mode_forme_onde = m;
                menu.fermer();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("NAVIGATION : {}", m.etiquette()));
            }
            ActionMenuContextuel::DefinirMinutageRestant(restant) => {
                self.reglages.minutage_restant = restant;
                self.planifier_sauvegarde(false);
            }
            ActionMenuContextuel::BasculerMinutageMs => {
                self.reglages.minutage_millisecondes = !self.reglages.minutage_millisecondes;
                self.planifier_sauvegarde(false);
            }
            ActionMenuContextuel::ChargerPresetEqIntegre(p) => {
                let mut n = p.reglage_pour_mode(self.reglages.eq.mode_bandes);
                n.preampli_db = self.reglages.eq.preampli_db;
                self.reglages.nom_preset_eq = Some(p.nom().to_string());
                menu.fermer();
                self.lancer_motorisation_eq(n);
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("PRÉRÉGLAGE EQ : {}", p.nom().to_ascii_uppercase()));
            }
            ActionMenuContextuel::ChargerPresetEqPerso(idx) => {
                if let Some(p) = self.reglages.presets_eq.get(idx).cloned() {
                    self.reglages.nom_preset_eq = Some(p.nom.clone());
                    menu.fermer();
                    self.lancer_motorisation_eq(p.reglage);
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("PRÉRÉGLAGE EQ : {}", p.nom.to_ascii_uppercase()));
                }
            }
            ActionMenuContextuel::SupprimerPresetEqPerso(idx) => {
                if idx < self.reglages.presets_eq.len() {
                    let nom = self.reglages.presets_eq.remove(idx).nom;
                    if self.reglages.nom_preset_eq.as_deref() == Some(nom.as_str()) {
                        self.reglages.nom_preset_eq = None;
                    }
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("PRÉRÉGLAGE SUPPRIMÉ : {}", nom.to_ascii_uppercase()));
                }
            }
            ActionMenuContextuel::ActiverChampPresetEq => {
                if let MenuContextuel::PresetsEq { champ_actif, .. } = menu {
                    *champ_actif = true;
                }
            }
            ActionMenuContextuel::SauverPresetEqPerso => {
                let nom_brut = if let MenuContextuel::PresetsEq { saisie_nom, .. } = menu {
                    saisie_nom.trim().to_string()
                } else {
                    String::new()
                };
                if nom_brut.is_empty() {
                    if let MenuContextuel::PresetsEq { champ_actif, .. } = menu {
                        *champ_actif = true;
                    }
                    self.notifier_statut("SAISISSEZ UN NOM POUR LE PRÉRÉGLAGE");
                    return;
                }
                let reg = self.reglages.eq.clone();
                if let Some(existant) = self
                    .reglages
                    .presets_eq
                    .iter_mut()
                    .find(|p| p.nom.eq_ignore_ascii_case(&nom_brut))
                {
                    existant.nom = nom_brut.clone();
                    existant.reglage = reg;
                } else {
                    self.reglages.presets_eq.push(PresetEqPerso {
                        nom: nom_brut.clone(),
                        reglage: reg,
                    });
                }
                self.reglages.nom_preset_eq = Some(nom_brut.clone());
                if let MenuContextuel::PresetsEq {
                    saisie_nom,
                    champ_actif,
                    ..
                } = menu
                {
                    saisie_nom.clear();
                    *champ_actif = false;
                }
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!(
                    "PRÉRÉGLAGE EQ ENREGISTRÉ : {}",
                    nom_brut.to_ascii_uppercase()
                ));
            }
            ActionMenuContextuel::DockDeplacer { panneau, monter } => {
                let col_u = self.geo_entetes.mode_colonne_unique;
                self.reglages.panneaux.deplacer_vertical(panneau, monter, col_u);
                menu.fermer();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!(
                    "{} {}",
                    panneau.nom().to_ascii_uppercase(),
                    if monter { "MONTÉ" } else { "DESCENDU" }
                ));
            }
            ActionMenuContextuel::DockPlacer {
                panneau,
                zone,
                en_haut,
            } => {
                let idx = if en_haut { 0 } else { 99 };
                self.reglages.panneaux.placer_panneau(panneau, zone, idx);
                menu.fermer();
                self.planifier_sauvegarde(false);
                let ou = match zone {
                    ZoneAncrage::Principal => "SOUS LES CONTRÔLES",
                    ZoneAncrage::Droite => "À DROITE",
                };
                self.notifier_statut(format!("{} ANCRÉ {ou}", panneau.nom().to_ascii_uppercase()));
            }
            ActionMenuContextuel::DockDetacher(panneau) => {
                self.reglages
                    .panneaux
                    .definir(panneau.vers_id(), EtatPanneau::Detache);
                menu.fermer();
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("{} DÉTACHÉ", panneau.nom().to_ascii_uppercase()));
            }
            ActionMenuContextuel::DockMasquer(panneau) => {
                self.reglages
                    .panneaux
                    .definir(panneau.vers_id(), EtatPanneau::Masque);
                menu.fermer();
                self.planifier_sauvegarde(false);
            }
            ActionMenuContextuel::AppOuvrirFichiers => {
                menu.fermer();
                self.ouvrir_selecteur(false, true);
            }
            ActionMenuContextuel::AppEnregistrerSous => {
                menu.fermer();
                self.ouvrir_modale_export(Some(PorteeExport::PisteCourante));
            }
            ActionMenuContextuel::AppExporterPlaylist => {
                menu.fermer();
                self.ouvrir_modale_export(Some(PorteeExport::PlaylistComplete));
            }
            ActionMenuContextuel::AppParametres => {
                menu.fermer();
                if self.reglages.panneaux.parametres == EtatPanneau::Masque {
                    self.reglages.panneaux.parametres = EtatPanneau::Detache;
                    self.planifier_sauvegarde(false);
                }
            }
            ActionMenuContextuel::AppAPropos => {
                menu.fermer();
                self.modale_aide = true;
            }
            ActionMenuContextuel::AppQuitter => {
                menu.fermer();
                self.quitter = true;
            }
        }
    }

    /// Calcule la cible d'ancrage (ou détachement) lors d'un glisser-déposer de panneau / onglet.
    fn calculer_cible_dock(&self, id: PanneauContenu, x: f32, y: f32) -> CibleDock {
        let [w, h] = self.taille_fenetre;
        let marge = 12.0;
        let y0 = 34.0 + marge;
        let h_pied = 22.0;
        let limite_bas = (h - h_pied - marge).max(y0 + 80.0);
        let w_dispo = (w - 2.0 * marge).max(200.0);
        let h_dispo = (limite_bas - y0).max(80.0);

        // Sortie au ras du bord extérieur → détacher en fenêtre libre
        if x < 10.0 || x > w - 10.0 || y < 10.0 || y > h - 10.0 {
            return CibleDock::Detacher;
        }

        let est_portrait_ou_etroit =
            w_dispo < 820.0 || (w_dispo < 1000.0 && h_dispo > w_dispo * 0.92);
        let autres: Vec<RectPanneauAncre> = self
            .geo_entetes
            .panneaux
            .iter()
            .copied()
            .filter(|p| p.id != id)
            .collect();

        // Sur écran paysage large : le quart droit permet d'ancrer en colonne de droite
        let seuil_droite = w - (w_dispo * 0.28).clamp(180.0, 320.0);
        if !est_portrait_ou_etroit && !autres.is_empty() && x >= seuil_droite && y >= y0 {
            let dans_droite: Vec<RectPanneauAncre> = autres
                .iter()
                .copied()
                .filter(|p| self.reglages.panneaux.zone_de(p.id) == ZoneAncrage::Droite)
                .collect();
            for p in &dans_droite {
                if p.zone_panneau.contient(x, y) {
                    let au_dessus = y < p.zone_panneau.y + p.zone_panneau.h * 0.5;
                    let ap = if au_dessus {
                        Zone::new(
                            p.zone_panneau.x,
                            p.zone_panneau.y,
                            p.zone_panneau.l,
                            p.zone_panneau.h * 0.5,
                        )
                    } else {
                        Zone::new(
                            p.zone_panneau.x,
                            p.zone_panneau.y + p.zone_panneau.h * 0.5,
                            p.zone_panneau.l,
                            p.zone_panneau.h * 0.5,
                        )
                    };
                    return CibleDock::AncrerRelatif {
                        cible: p.id,
                        au_dessus,
                        apercu: ap,
                    };
                }
            }
            let w_ap = (w_dispo * (1.0 - self.reglages.panneaux.ratio_colonnes))
                .clamp(200.0, w_dispo * 0.45);
            return CibleDock::Ancrer {
                zone: ZoneAncrage::Droite,
                index: if y < y0 + h_dispo * 0.5 { 0 } else { 99 },
                apercu: Zone::new(w - marge - w_ap, y0, w_ap, h_dispo),
                libelle: "→ ANCRER DANS LA COLONNE DE DROITE",
            };
        }

        // Survol direct d'un autre panneau → insérer juste au-dessus ou en dessous de lui
        for p in &autres {
            if p.zone_panneau.contient(x, y) {
                let au_dessus = y < p.zone_panneau.y + p.zone_panneau.h * 0.5;
                let ap = if au_dessus {
                    Zone::new(
                        p.zone_panneau.x,
                        p.zone_panneau.y,
                        p.zone_panneau.l,
                        p.zone_panneau.h * 0.5,
                    )
                } else {
                    Zone::new(
                        p.zone_panneau.x,
                        p.zone_panneau.y + p.zone_panneau.h * 0.5,
                        p.zone_panneau.l,
                        p.zone_panneau.h * 0.5,
                    )
                };
                return CibleDock::AncrerRelatif {
                    cible: p.id,
                    au_dessus,
                    apercu: ap,
                };
            }
        }

        // Sinon : ancrer sous les contrôles (haut ou bas selon y)
        let y_trans_bas = (y0 + 190.0).min(limite_bas - 60.0);
        let h_ap = (limite_bas - y_trans_bas).max(60.0);
        let en_haut = y < y_trans_bas + h_ap * 0.5;
        CibleDock::Ancrer {
            zone: ZoneAncrage::Principal,
            index: if en_haut { 0 } else { 99 },
            apercu: Zone::new(marge, y_trans_bas, w_dispo, h_ap),
            libelle: if en_haut {
                "↙ ANCRER SOUS LES CONTRÔLES (HAUT)"
            } else {
                "↙ ANCRER SOUS LES CONTRÔLES (BAS)"
            },
        }
    }

    fn appliquer_cible_dock(&mut self, id: PanneauContenu, cible: CibleDock) {
        match cible {
            CibleDock::Detacher => {
                self.reglages
                    .panneaux
                    .definir(id.vers_id(), EtatPanneau::Detache);
                self.notifier_statut(format!("{} DÉTACHÉ", id.nom().to_ascii_uppercase()));
            }
            CibleDock::Ancrer { zone, index, .. } => {
                self.reglages.panneaux.placer_panneau(id, zone, index);
                let ou = match zone {
                    ZoneAncrage::Principal => "SOUS LES CONTRÔLES",
                    ZoneAncrage::Droite => "À DROITE",
                };
                self.notifier_statut(format!("{} ANCRÉ {ou}", id.nom().to_ascii_uppercase()));
            }
            CibleDock::AncrerRelatif {
                cible: ref_pan,
                au_dessus,
                ..
            } => {
                self.reglages
                    .panneaux
                    .placer_relatif(id, ref_pan, au_dessus);
                self.notifier_statut(format!(
                    "{} PLACÉ {} {}",
                    id.nom().to_ascii_uppercase(),
                    if au_dessus { "AU-DESSUS DE" } else { "SOUS" },
                    ref_pan.nom().to_ascii_uppercase()
                ));
            }
        }
        self.planifier_sauvegarde(false);
    }

    /// Peint un panneau de contenu (`Visu`, `Fx` ou `Playlist`) dans le rectangle arbitraire `z_pan`.
    #[allow(clippy::too_many_arguments)]
    fn peindre_panneau_contenu(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        pid: PanneauContenu,
        z_pan: Zone,
        etat: &InstantaneMoteur,
        trame: &TrameAnalyse,
        en_lecture_visu: bool,
        survol_fond: Option<[f32; 2]>,
        d: f32,
    ) -> RectPanneauAncre {
        cadre_materiel(image, rep, &self.theme, z_pan, self.theme.surface);
        if self.theme.style == StyleTheme::Hifi {
            if let Some(jeu_m) = self.textures_metal {
                peindre_brossage_plaque_hifi(image, rep, &self.theme, z_pan, jeu_m, d);
            }
        }
        let z_ent = Zone::new(z_pan.x, z_pan.y, z_pan.l, 26.0);
        let z_corps = Zone::new(z_pan.x, z_ent.bas(), z_pan.l, (z_pan.h - 26.0).max(20.0));

        let (zd, zm) = match pid {
            PanneauContenu::Visu => {
                let titre_entete_visu = format!(
                    "[ VISUALISATION · {} · {} ]",
                    self.reglages.mode_visu.etiquette(),
                    self.reglages.showcase.mode_rotation.etiquette()
                );
                let btns = entete_panneau(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ent,
                    "02",
                    &titre_entete_visu,
                    false,
                    survol_fond,
                    d,
                );
                let surv_visu = survol_fond.is_some_and(|[px, py]| z_corps.contient(px, py));
                self.visu_mere.avancer_showcase(
                    self.dernier_dt,
                    &mut self.reglages.mode_visu,
                    &self.reglages.showcase,
                    trame,
                    en_lecture_visu,
                );
                if let Some(ref medias_v) = self.reglages.visu_perso.as_ref().and_then(|v| v.medias.as_ref()) {
                    if let Some(ref f) = medias_v.fond {
                        peindre_fond_media(image, rep, z_corps, &self.banque_media_visu, f);
                    }
                    peindre_calques_media(
                        image,
                        rep,
                        z_corps,
                        &self.banque_media_visu,
                        medias_v,
                        PlanCalque::ArrierePlan,
                        self.temps_medias,
                        en_lecture_visu,
                        Some(trame),
                    );
                }
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                if self.theme.style == StyleTheme::Papier {
                    if let Some(jeu) = self.textures_papier {
                        // Passe-partout (marge de 7 px autour de l'écran visu) en papier toilé
                        peindre_relief_papier(
                            image,
                            rep,
                            z_corps,
                            0.0,
                            jeu,
                            NiveauPapier::Panneau,
                            self.reglages.grain_papier,
                            d,
                        );
                    }
                }
                self.geo_visu = peindre_module_visu(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_corps,
                    self.reglages.mode_visu,
                    self.reglages.palette_visu,
                    self.reglages.couleurs_visu_actives(),
                    &self.reglages.showcase,
                    trame,
                    &mut self.visu_mere,
                    None,
                    false,
                    surv_visu,
                    d,
                    sprites_hifi,
                );
                if let Some(ref medias_v) = self.reglages.visu_perso.as_ref().and_then(|v| v.medias.as_ref()) {
                    if let Some(ref c) = medias_v.cadre_9slice {
                        peindre_neuf_tranches(image, rep, z_corps, &self.banque_media_visu, c);
                    }
                    peindre_calques_media(
                        image,
                        rep,
                        z_corps,
                        &self.banque_media_visu,
                        medias_v,
                        PlanCalque::AvantPlan,
                        self.temps_medias,
                        en_lecture_visu,
                        Some(trame),
                    );
                }
                btns
            }
            PanneauContenu::Fx => {
                let titre_fx = match self.reglages.racks_fx.zoom {
                    Some(rz) => format!(
                        "[ RACK FX · FOCUS {} ]",
                        rz.titre_rack(self.reglages.eq.mode_bandes.nb_bandes())
                    ),
                    None => "[ RACK FX ]".to_string(),
                };
                let btns = entete_panneau(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ent,
                    "03",
                    &titre_fx,
                    false,
                    survol_fond,
                    d,
                );
                let gr_db = if self.demo && self.reglages.effets.compresseur.actif {
                    -(3.5 + 3.2 * (self.temps_demo * 4.2).sin().abs())
                } else {
                    etat.reduction_gain_db
                };
                let eq_courant = self.reglages.eq.clone();
                let nom_preset = self.nom_preset_eq_courant(&eq_courant);
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                if let Some(ref medias_fx) = self.reglages.fx_perso.as_ref().and_then(|f| f.medias.as_ref()) {
                    if let Some(ref f) = medias_fx.fond {
                        peindre_fond_media(image, rep, z_corps, &self.banque_media_fx, f);
                    }
                    peindre_calques_media(
                        image,
                        rep,
                        z_corps,
                        &self.banque_media_fx,
                        medias_fx,
                        PlanCalque::ArrierePlan,
                        self.temps_medias,
                        en_lecture_visu,
                        Some(trame),
                    );
                }
                if self.theme.style == StyleTheme::Papier {
                    if let Some(jeu) = self.textures_papier {
                        // Fond du Rack FX en papier toilé gaufré posé sous le Post-it photo
                        peindre_relief_papier(
                            image,
                            rep,
                            z_corps,
                            0.0,
                            jeu,
                            NiveauPapier::Panneau,
                            self.reglages.grain_papier,
                            d,
                        );
                    }
                }
                self.geo_fx = peindre_panneau_fx(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_corps,
                    &self.reglages.racks_fx,
                    self.selecteur_fx_ouvert,
                    &eq_courant,
                    &nom_preset,
                    self.menu_ctx.est_presets_eq(),
                    Some(trame),
                    &self.reglages.effets,
                    gr_db,
                    survol_fond,
                    d,
                    sprites_hifi,
                    if self.theme.style == StyleTheme::Papier {
                        self.textures_papier
                    } else {
                        None
                    },
                );
                if let Some(ref medias_fx) = self.reglages.fx_perso.as_ref().and_then(|f| f.medias.as_ref()) {
                    if let Some(ref c) = medias_fx.cadre_9slice {
                        peindre_neuf_tranches(image, rep, z_corps, &self.banque_media_fx, c);
                    }
                    peindre_calques_media(
                        image,
                        rep,
                        z_corps,
                        &self.banque_media_fx,
                        medias_fx,
                        PlanCalque::AvantPlan,
                        self.temps_medias,
                        en_lecture_visu,
                        Some(trame),
                    );
                }
                btns
            }
            PanneauContenu::Playlist => {
                let titre_pl = self.titre_entete_playlist();
                let btns = entete_panneau(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ent,
                    "04",
                    &titre_pl,
                    false,
                    survol_fond,
                    d,
                );
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                self.geo_playlist = peindre_playlist(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_corps,
                    &self.playlist,
                    &mut self.playlist_ui,
                    survol_fond,
                    d,
                    sprites_hifi,
                );
                if self.theme.style == StyleTheme::Kinetik {
                    let y_fin_lignes = self
                        .geo_playlist
                        .lignes
                        .last()
                        .map(|a| a.zone_ligne.bas() + 12.0)
                        .unwrap_or(self.geo_playlist.zone_liste.y + 12.0);
                    let y_bas_l = self.geo_playlist.zone_liste.bas() - 8.0;
                    if y_bas_l - y_fin_lignes >= 64.0 && self.geo_playlist.zone_liste.l >= 180.0 {
                        let zl = self.geo_playlist.zone_liste;
                        let pal = self.theme.couleurs_kinetik();
                        let t = self.inst_demarrage.elapsed().as_secs_f32();
                        let k_anim = binamp_visuel::kinetik::facteur_animation_budget(self.theme.budget);
                        let yb = y_bas_l - 22.0;
                        binamp_visuel::kinetik::peindre_conduit_a_billes(
                            image,
                            rep,
                            &self.theme,
                            &[
                                [zl.x + 14.0, yb],
                                [zl.x + zl.l * 0.36, yb],
                                [zl.x + zl.l * 0.46, yb - 16.0],
                                [zl.droite() - 18.0, yb - 16.0],
                            ],
                            2,
                            0.22 * k_anim,
                            t,
                            0.15,
                            pal[0],
                        );
                        binamp_visuel::kinetik::peindre_levier_anime(
                            image,
                            rep,
                            &self.theme,
                            [zl.x + 28.0, yb - 24.0],
                            16.0,
                            -std::f32::consts::FRAC_PI_2 + 0.25,
                            0.42,
                            t,
                            0.9,
                            pal[1],
                        );
                        binamp_visuel::kinetik::peindre_roue_okazz(
                            image,
                            rep,
                            &self.theme,
                            [zl.droite() - 28.0, yb - 36.0],
                            10.0,
                            t * 0.9 * k_anim,
                            pal[3],
                        );
                        for k in 0..3 {
                            let cx_i = zl.x + zl.l * 0.48 + k as f32 * 24.0;
                            let dy = (t * 2.2 * k_anim + k as f32 * 1.1).sin() * 4.0;
                            let cb = pal[(k + 1) % 4];
                            binamp_visuel::kinetik::peindre_cube_iso(
                                image,
                                rep,
                                &self.theme,
                                [cx_i, yb - 34.0 + dy],
                                8.5,
                                8.0 + (k as f32) * 2.0,
                                cb,
                                binamp_visuel::melanger(cb, Couleur([12, 14, 20, 255]), 0.26),
                                pal[k % 4],
                            );
                        }
                    }
                }
                btns
            }
        };

        // En thème Papier : chaque fond de couleur différente reçoit sa propre matière de papier :
        // - en-tête : bristol vergé vertical (`Section`)
        // - passe-partout / Rack FX : toilé gaufré lin (`Panneau`)
        // - écran de visualisation : papier aquarelle grain torchon (`Visu`)
        // - calepin Playlist : papier cahier satiné (`Calepin`) + champ filtre en recyclé moucheté (`Ecran`)
        if self.theme.style == StyleTheme::Papier {
            if let Some(jeu) = self.textures_papier {
                let g = self.reglages.grain_papier;
                peindre_relief_papier(image, rep, z_ent, 0.0, jeu, NiveauPapier::Section, g, d);
                peindre_grain_ecriture_papier(
                    image,
                    rep,
                    z_ent,
                    jeu,
                    g,
                    TextureEcriture::EncreImprimerie,
                    d,
                );
                match pid {
                    PanneauContenu::Visu => {
                        let z_v = if self.geo_visu.zone_ecran.l > 8.0 && self.geo_visu.zone_ecran.h > 8.0 {
                            self.geo_visu.zone_ecran
                        } else {
                            z_corps
                        };
                        peindre_relief_papier(image, rep, z_v, 0.0, jeu, NiveauPapier::Visu, g, d);
                        peindre_grain_ecriture_papier(
                            image,
                            rep,
                            z_v,
                            jeu,
                            g,
                            TextureEcriture::EncreImprimerie,
                            d,
                        );
                    }
                    PanneauContenu::Fx => {
                        peindre_grain_ecriture_papier(
                            image,
                            rep,
                            z_corps,
                            jeu,
                            g,
                            TextureEcriture::EncreImprimerie,
                            d,
                        );
                    }
                    PanneauContenu::Playlist => {
                        peindre_relief_papier(image, rep, z_corps, 0.0, jeu, NiveauPapier::Calepin, g, d);
                        if self.geo_playlist.champ_filtre.l > 8.0 && self.geo_playlist.champ_filtre.h > 8.0 {
                            peindre_relief_papier(
                                image,
                                rep,
                                self.geo_playlist.champ_filtre,
                                0.0,
                                jeu,
                                NiveauPapier::Ecran,
                                g,
                                d,
                            );
                        }
                        peindre_grain_ecriture_papier(
                            image,
                            rep,
                            z_corps,
                            jeu,
                            g,
                            TextureEcriture::CrayonPapier,
                            d,
                        );
                    }
                }
            }
        } else if self.theme.style == StyleTheme::Hifi {
            if let Some(jeu_m) = self.textures_metal {
                peindre_finition_plaque_hifi(image, rep, &self.theme, z_pan, jeu_m, true, d);
            }
        }

        RectPanneauAncre {
            id: pid,
            zone_panneau: z_pan,
            zone_entete: z_ent,
            zone_detacher: zd,
            zone_masquer: zm,
        }
    }

    fn basculer_plein_ecran_visu(&mut self) {
        if self.visu_plein_ecran {
            self.visu_plein_ecran = false;
            self.menu_visu.fermer();
            demander_fenetre(DemandeFenetre::PleinEcran(false));
            if self.etait_agrandie_avant_pe {
                demander_fenetre(DemandeFenetre::Agrandir(true));
            }
        } else {
            self.etait_agrandie_avant_pe = fenetre_agrandie();
            self.visu_plein_ecran = true;
            self.menu_visu.fermer();
            self.reglages.mode_leger = false;
            demander_fenetre(DemandeFenetre::PleinEcran(true));
        }
    }

    fn fermer_modale_active(&mut self) -> bool {
        if self.params_ui.apprentissage.is_some() {
            self.params_ui.apprentissage = None;
            return true;
        }
        if self.popover_vitesse {
            self.popover_vitesse = false;
            return true;
        }
        if self.menu_ctx.est_ouvert() {
            self.menu_ctx.fermer();
            return true;
        }
        if self.menu_visu.ouvert {
            self.menu_visu.fermer();
            return true;
        }
        if self.modale_export.ouverte {
            if self.export_en_cours() {
                self.modale_export.annule.store(true, Ordering::Relaxed);
            }
            self.modale_export.ouverte = false;
            return true;
        }
        if self.modale_tags.ouverte {
            self.modale_tags.ouverte = false;
            return true;
        }
        if self.modale_aide {
            self.modale_aide = false;
            return true;
        }
        if self.params_ui.info_theme_ouvert.is_some() {
            self.params_ui.info_theme_ouvert = None;
            return true;
        }
        if self.params_ui.modale_en_ligne_ouverte {
            self.params_ui.modale_en_ligne_ouverte = false;
            self.params_ui.champ_depot_actif_fenetre = false;
            return true;
        }
        if self.params_ui.champ_depot_actif_systeme {
            self.params_ui.champ_depot_actif_systeme = false;
            return true;
        }
        if self.reglages.panneaux.parametres != EtatPanneau::Masque {
            self.reglages.panneaux.parametres = EtatPanneau::Masque;
            if !self.sans_services {
                self.reglages.sauvegarder();
            }
            return true;
        }
        if self.visu_plein_ecran {
            self.basculer_plein_ecran_visu();
            return true;
        }
        false
    }

    fn etat_maj_courant(&self) -> EtatMiseAJour {
        self.etat_maj
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    fn maj_a_signaler(&self) -> bool {
        self.reglages.reseau_autorise
            && !self.reglages.ignorer_toutes_maj
            && self.etat_maj_courant().disponible().is_some()
    }

    fn lancer_verif_maj(&mut self, manuelle: bool) {
        if !self.reglages.reseau_autorise {
            if manuelle {
                self.notifier_statut("MODE HORS-LIGNE ACTIF");
            }
            return;
        }
        if self.etat_maj_courant().est_occupe() {
            return;
        }
        if let Ok(mut e) = self.etat_maj.lock() {
            *e = EtatMiseAJour::VerificationEnCours;
        }
        let etat_maj = Arc::clone(&self.etat_maj);
        let flag_sauver = Arc::clone(&self.derniere_verif_maj_a_sauver);
        let reveil = self.reveil.clone();
        let _ = thread::Builder::new()
            .name("binamp-maj-verif".into())
            .spawn(move || {
                let res = verifier_mise_a_jour_sync();
                if let Ok(mut e) = etat_maj.lock() {
                    match res {
                        Ok(Some(info)) => {
                            *e = EtatMiseAJour::Disponible(info);
                            flag_sauver.store(true, Ordering::Relaxed);
                        }
                        Ok(None) => {
                            *e = EtatMiseAJour::AJour;
                            flag_sauver.store(true, Ordering::Relaxed);
                        }
                        Err(err) => {
                            if manuelle {
                                *e = EtatMiseAJour::Erreur(err);
                            } else {
                                *e = EtatMiseAJour::Inconnu;
                            }
                        }
                    }
                }
                if let Some(r) = reveil {
                    r.reveiller();
                }
            });
    }

    fn lancer_installation_maj(&mut self) {
        if !self.reglages.reseau_autorise {
            return;
        }
        let Some(info) = self.etat_maj_courant().disponible().cloned() else {
            return;
        };
        if self.demo {
            self.notifier_statut("INSTALLATION MAJ DÉSACTIVÉE EN MODE DÉMO");
            return;
        }
        if cfg!(windows) && info.url_installeur_win.is_some() {
            self.annule_maj.store(false, Ordering::Relaxed);
            if let Ok(mut e) = self.etat_maj.lock() {
                *e = EtatMiseAJour::Telechargement {
                    version: info.version.clone(),
                    progression: 0.0,
                };
            }
            let etat_maj = Arc::clone(&self.etat_maj);
            let annule = Arc::clone(&self.annule_maj);
            let reveil = self.reveil.clone();
            let _ = thread::Builder::new()
                .name("binamp-maj-dl".into())
                .spawn(move || {
                    let etat_cb = Arc::clone(&etat_maj);
                    let rev_cb = reveil.clone();
                    let ver_cb = info.version.clone();
                    let res = telecharger_et_lancer_maj_windows(&info, &annule, move |p| {
                        if let Ok(mut e) = etat_cb.lock() {
                            *e = EtatMiseAJour::Telechargement {
                                version: ver_cb.clone(),
                                progression: p,
                            };
                        }
                        if let Some(ref r) = rev_cb {
                            r.reveiller();
                        }
                    });
                    if let Ok(mut e) = etat_maj.lock() {
                        match res {
                            Ok(()) => *e = EtatMiseAJour::RelanceEnCours(info.version.clone()),
                            Err(err) => *e = EtatMiseAJour::Erreur(err),
                        }
                    }
                    if let Some(r) = reveil {
                        r.reveiller();
                    }
                });
        } else {
            ouvrir_url_navigateur(&info.url_page);
            self.notifier_statut(format!("PAGE RELEASE v{} OUVERTE", info.version));
        }
    }

    fn appliquer_theme_effectif(&mut self) {
        let base = self.reglages.theme();
        self.theme = if self.reglages.decoration_effective() == TypeDecoration::FullTheme {
            let pal = self.palette_piste.unwrap_or_else(|| {
                let cle = self
                    .playlist
                    .piste_courante()
                    .map(|p| format!("{}|{}", p.titre, p.artiste))
                    .unwrap_or_else(|| "Binamp".to_string());
                PalettePiste::depuis_cle_texte(&cle)
            });
            base.appliquer_full_theme(pal)
        } else {
            base
        };
    }

    fn rafraichir_theme(&mut self) {
        self.reglages.memoriser_prefs_theme_courant();
        self.appliquer_theme_effectif();
        self.planifier_sauvegarde(true);
    }

    fn traiter_messages_fond(&mut self, etat: &InstantaneMoteur) {
        while let Ok(res) = self.rx_fichiers.try_recv() {
            match res {
                ResultatDialogue::Ajouter { chemins, lancer_direct } => {
                    if let Some(dernier) = chemins.last() {
                        self.memoriser_dernier_dossier(dernier);
                    }
                    if chemins.len() == 1
                        && chemins[0]
                            .extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "playlist" | "m3u" | "m3u8" | "pls"))
                    {
                        self.charger_collection_playlist(&chemins[0]);
                    } else {
                        let index_depart = self.playlist.len();
                        let mut ajoutes = 0;
                        for c in chemins {
                            ajoutes += self.playlist.ajouter_cible(&c);
                        }
                        if ajoutes > 0 {
                            if !self.demo {
                                let _ = self.playlist.sauvegarder_defaut();
                            }
                            if lancer_direct {
                                self.jouer_index(index_depart);
                            }
                            self.notifier_statut(if ajoutes == 1 {
                                "1 PISTE AJOUTÉE À LA PLAYLIST".into()
                            } else {
                                format!("{ajoutes} PISTES AJOUTÉES À LA PLAYLIST")
                            });
                        } else {
                            self.notifier_statut("FORMAT NON PRIS EN CHARGE");
                        }
                    }
                }
                ResultatDialogue::OuvrirPlaylist(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    self.charger_collection_playlist(&chemin);
                }
                ResultatDialogue::SauverPlaylist(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    self.enregistrer_playlist_vers(chemin);
                }
                ResultatDialogue::ImporterTheme(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    match importer_fichier_theme(&chemin) {
                        Ok((dest, theme)) => {
                            let nom = theme.nom.clone();
                            self.reglages.appliquer_fichier_theme_depuis(Some(dest), theme);
                            self.params_ui.catalogue_themes = lister_catalogue_themes();
                            self.rafraichir_theme();
                            self.notifier_statut(format!("THÈME IMPORTÉ : {nom}"));
                        }
                        Err(e) => self.notifier_statut(format!("IMPORT THÈME : {e}")),
                    }
                }
                ResultatDialogue::ExporterTheme(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    let f = self.reglages.fichier_theme_courant();
                    match exporter_fichier_theme(&f, &chemin) {
                        Ok(cible) => {
                            let nom = cible
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| "theme.binamptheme".into());
                            self.notifier_statut(format!("THÈME EXPORTÉ : {nom}"));
                        }
                        Err(e) => self.notifier_statut(format!("EXPORT THÈME : {e}")),
                    }
                }
                ResultatDialogue::ImporterDeco(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    match importer_fichier_deco(&chemin) {
                        Ok((dest, deco)) => {
                            let nom = deco.nom.clone();
                            self.reglages.appliquer_fichier_deco_depuis(Some(dest), deco);
                            self.params_ui.catalogue_decos = lister_catalogue_decos();
                            self.params_ui.decos_utilisateur = lister_decos_utilisateur();
                            self.planifier_sauvegarde(false);
                            self.notifier_statut(format!("DÉCORATION IMPORTÉE : {nom}"));
                        }
                        Err(e) => self.notifier_statut(format!("IMPORT DÉCO : {e}")),
                    }
                }
                ResultatDialogue::ExporterDeco(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    let f = self.reglages.fichier_deco_courant();
                    match exporter_fichier_deco(&f, &chemin) {
                        Ok(cible) => {
                            let nom = cible
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| format!("deco.{EXTENSION_DECO}"));
                            self.notifier_statut(format!("DÉCORATION EXPORTÉE : {nom}"));
                        }
                        Err(e) => self.notifier_statut(format!("EXPORT DÉCO : {e}")),
                    }
                }
                ResultatDialogue::ImporterVisu(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    match importer_fichier_visu(&chemin) {
                        Ok((dest, visu)) => {
                            let nom = visu.nom.clone();
                            self.reglages.appliquer_fichier_visu_depuis(Some(dest), visu);
                            self.params_ui.visus_utilisateur = lister_visus_utilisateur();
                            self.planifier_sauvegarde(false);
                            self.notifier_statut(format!("VISUALISATION IMPORTÉE : {nom}"));
                        }
                        Err(e) => self.notifier_statut(format!("IMPORT VISU : {e}")),
                    }
                }
                ResultatDialogue::ExporterVisu(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    let f = self.reglages.fichier_visu_courant();
                    match exporter_fichier_visu(&f, &chemin) {
                        Ok(cible) => {
                            let nom = cible
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| format!("visu.{EXTENSION_VISU}"));
                            self.notifier_statut(format!("VISUALISATION EXPORTÉE : {nom}"));
                        }
                        Err(e) => self.notifier_statut(format!("EXPORT VISU : {e}")),
                    }
                }
                ResultatDialogue::ExporterPiste(mut dest) => {
                    self.memoriser_dernier_dossier(&dest);
                    let fmt = self.modale_export.format;
                    if dest.extension().is_none() {
                        dest.set_extension(fmt.extension());
                    }
                    if let Some((chemin_src, base)) = self.chemin_source_export_unique() {
                        self.lancer_tache_export(vec![(chemin_src, dest, base)]);
                    }
                }
                ResultatDialogue::ChoisirSourceExport(chemin) => {
                    self.memoriser_dernier_dossier(&chemin);
                    self.modale_export.fichier_externe = Some(chemin);
                    self.modale_export.portee = PorteeExport::FichierExterne;
                    if let Ok(mut p) = self.modale_export.progres.lock() {
                        if !p.en_cours {
                            p.erreur = None;
                            p.message_fin = None;
                            p.detail_fin = None;
                        }
                    }
                }
                ResultatDialogue::ExporterPlaylist(dossier) => {
                    self.memoriser_dernier_dossier(&dossier);
                    let fmt = self.modale_export.format;
                    let mut taches = Vec::with_capacity(self.playlist.pistes.len());
                    for (i, p) in self.playlist.pistes.iter().enumerate() {
                        let base = if !p.titre.is_empty() {
                            if p.artiste.is_empty() {
                                p.titre.clone()
                            } else {
                                format!("{} - {}", p.artiste, p.titre)
                            }
                        } else {
                            p.chemin
                                .file_stem()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_else(|| format!("piste-{}", i + 1))
                        };
                        let idx_opt = (self.playlist.pistes.len() > 1).then_some(i);
                        let nom_f = nom_fichier_export(idx_opt, &base, fmt);
                        let dst = dossier.join(nom_f);
                        let label = if p.titre.is_empty() {
                            p.chemin
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| format!("Piste {}", i + 1))
                        } else {
                            p.titre.clone()
                        };
                        taches.push((p.chemin.clone(), dst, label));
                    }
                    self.lancer_tache_export(taches);
                }
            }
        }

        while let Ok(msg) = self.rx_ipc.try_recv() {
            match msg {
                MessageIpc::Ouvrir {
                    chemins,
                    remplacer,
                    lancer,
                } => {
                    if let Some(premier) = chemins.first() {
                        self.memoriser_dernier_dossier(premier);
                    }
                    if chemins.len() == 1
                        && chemins[0]
                            .extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| e.eq_ignore_ascii_case("playlist"))
                    {
                        self.charger_collection_playlist(&chemins[0]);
                    } else {
                        if remplacer {
                            self.playlist.vider();
                        }
                        let premier = self.playlist.len();
                        let mut aj = 0;
                        for c in chemins {
                            aj += self.playlist.ajouter_cible(&c);
                        }
                        if aj > 0 {
                            if !self.demo {
                                let _ = self.playlist.sauvegarder_defaut();
                            }
                            if lancer {
                                self.jouer_index(if remplacer { 0 } else { premier });
                            } else {
                                self.notifier_statut(if aj == 1 {
                                    "1 PISTE AJOUTÉE À LA PLAYLIST".into()
                                } else {
                                    format!("{aj} PISTES AJOUTÉES À LA PLAYLIST")
                                });
                            }
                        }
                    }
                }
                MessageIpc::PlayPause => self.moteur.basculer_lecture(),
                MessageIpc::Stop => self.moteur.stop(),
                MessageIpc::Suivant => self.piste_suivante(false),
                MessageIpc::Precedent => self.piste_precedente(),
                MessageIpc::BasculerLeger => {
                    self.reglages.mode_leger = !self.reglages.mode_leger;
                    self.planifier_sauvegarde(false);
                }
                MessageIpc::DemanderEtat => {}
            }
        }

        while let Ok(cmd) = self.rx_mpris.try_recv() {
            match cmd {
                CommandeMpris::Lire => {
                    if self.moteur.etat().piste.is_none() && !self.playlist.est_vide() {
                        self.jouer_index(self.playlist.index_courant.unwrap_or(0));
                    } else {
                        self.moteur.lire();
                    }
                }
                CommandeMpris::Pause => self.moteur.pause(),
                CommandeMpris::PlayPause => self.moteur.basculer_lecture(),
                CommandeMpris::Stop => self.moteur.stop(),
                CommandeMpris::Suivant => self.piste_suivante(false),
                CommandeMpris::Precedent => self.piste_precedente(),
                CommandeMpris::AllerA(s) => self.moteur.aller_a(s),
                CommandeMpris::Volume(v) => {
                    self.reglages.volume = v as f32;
                    self.moteur.regler_volume(self.reglages.volume);
                }
            }
        }

        // Vérification différée des mises à jour : jamais au démarrage, 1× / 24 h max, uniquement si autorisé
        if !self.demo
            && !self.sans_services
            && !self.verif_auto_maj_declenchee
            && self.reglages.reseau_autorise
            && self.reglages.maj_auto
            && !self.reglages.ignorer_toutes_maj
            && self.inst_demarrage.elapsed().as_secs() >= DELAI_VERIF_DIFFERE_SEC
        {
            self.verif_auto_maj_declenchee = true;
            let maintenant = horodatage_unix_sec();
            if maintenant.saturating_sub(self.reglages.derniere_verif_maj_sec)
                >= INTERVALLE_VERIF_AUTO_SEC
            {
                self.lancer_verif_maj(false);
            }
        }
        if self.derniere_verif_maj_a_sauver.swap(false, Ordering::Relaxed) {
            self.reglages.derniere_verif_maj_sec = horodatage_unix_sec();
            self.planifier_sauvegarde(false);
        }
        if matches!(self.etat_maj_courant(), EtatMiseAJour::RelanceEnCours(_)) {
            self.quitter = true;
        }
        self.traiter_retours_catalogue_en_ligne();

        // Enchaînement automatique en fin de piste
        if etat.pistes_terminees != self.dernier_compte_fin {
            self.dernier_compte_fin = etat.pistes_terminees;
            self.piste_suivante(true);
        }

        // Synchroniser l'état exposé par MPRIS toutes les 250 ms (évite 120 verrous/s)
        if self.dernier_sync_mpris.elapsed().as_millis() >= 250 {
            self.dernier_sync_mpris = Instant::now();
            let (titre, artiste, album, duree) = self.infos_piste_courante(etat);
            if let Ok(mut em) = self.etat_mpris.lock() {
                *em = EtatMpris::depuis(
                    etat.etat,
                    &titre,
                    &artiste,
                    &album,
                    duree,
                    etat.position_sec,
                    etat.volume,
                );
            }
        }
    }

    fn infos_piste_courante(&self, etat: &binamp_audio::InstantaneMoteur) -> (String, String, String, f64) {
        if let Some(p) = self.playlist.piste_courante() {
            let duree = if etat.infos.duree_sec > 0.1 {
                etat.infos.duree_sec
            } else {
                p.duree_sec
            };
            (p.titre.clone(), p.artiste.clone(), p.album.clone(), duree)
        } else {
            (String::new(), String::new(), String::new(), etat.infos.duree_sec)
        }
    }

    fn trame_courante(&self) -> TrameAnalyse {
        if self.demo {
            trame_demonstration(self.temps_demo)
        } else {
            self.moteur.analyse()
        }
    }

    fn forme_courante(&mut self) -> &FormeOndePiste {
        if self.demo {
            &self.forme_demo
        } else {
            let ver = self.moteur.version_forme_onde();
            if ver != self.version_forme_cachee {
                self.version_forme_cachee = ver;
                self.forme_cachee = if ver == 0 {
                    FormeOndePiste::default()
                } else {
                    self.moteur.forme_onde()
                };
            }
            &self.forme_cachee
        }
    }

    fn donnees_transport_courantes(
        &self,
        etat: &binamp_audio::InstantaneMoteur,
    ) -> (String, String, String, InfosFlux, EtatLecture, f64, f64, String) {
        let (titre, artiste, album, duree) = self.infos_piste_courante(etat);
        if self.demo {
            let infos = InfosFlux {
                codec: "FLAC".into(),
                frequence_hz: 48_000,
                canaux: 2,
                bits_par_echantillon: Some(24),
                debit_kbps: Some(1536),
                duree_sec: duree.max(194.0),
            };
            (
                titre,
                artiste,
                album,
                infos,
                EtatLecture::EnLecture,
                (74.0 + self.temps_demo as f64) % duree.max(194.0),
                duree.max(194.0),
                "PipeWire".into(),
            )
        } else {
            (
                titre,
                artiste,
                album,
                etat.infos.clone(),
                etat.etat,
                etat.position_sec,
                duree,
                etat.backend.clone(),
            )
        }
    }

    fn peindre_barre_superieure(
        &mut self,
        toile: &mut Toile,
        img: &mut Image,
        rep: u32,
        w: f32,
        densite: f32,
    ) {
        let h = 34.0;
        let z = Zone::new(0.0, 0.0, w, h);
        rect(
            img,
            rep,
            z,
            if self.theme.full_theme_actif() {
                self.theme.surface.alpha(0.56)
            } else {
                self.theme.surface
            },
        );
        ligne(img, rep, 0.0, h, w, h, self.theme.bord_fort, 1.0);
        // Repère vertical d'accent en Classique ; en Papier, identité épurée sans bande militaire
        if self.theme.style != StyleTheme::Papier {
            let z_rep_haut = Zone::new(0.0, 0.0, 4.0, h);
            lueur_rect(img, rep, &self.theme, z_rep_haut, self.theme.accent, 0.75);
            rect(img, rep, z_rep_haut, self.theme.accent);
        }
        let sur = |zone: Zone| self.survol.is_some_and(|[px, py]| zone.contient(px, py));
        let barre_compacte = w < 540.0;
        let w_menu_app = if barre_compacte {
            if self.theme.style == StyleTheme::Nothing { 96.0 } else { 88.0 }
        } else {
            108.0
        };
        let z_menu_app = Zone::new(6.0, 4.0, w_menu_app, 26.0);
        let menu_app_ouvert = matches!(self.menu_ctx, MenuContextuel::MenuApp { .. });
        let surv_menu_app = sur(z_menu_app);
        if self.theme.style == StyleTheme::Nothing {
            if menu_app_ouvert || surv_menu_app {
                rect_theme(
                    img,
                    rep,
                    &self.theme,
                    z_menu_app,
                    if menu_app_ouvert {
                        self.theme.accent_sombre_fond
                    } else {
                        self.theme.surface_haute.alpha(0.85)
                    },
                    10.0,
                );
            }
            // Pastille rouge Nothing + logotype NDot complet (pas ajusté en barre compacte)
            let pas_ndot = if barre_compacte { 1.48 } else { 1.85 };
            let h_ndot = pas_ndot * 7.0;
            img.disque(
                Disque::plein([z_menu_app.x + 10.0, z_menu_app.y + z_menu_app.h * 0.5], 4.0, self.theme.accent, rep),
                Melange::Normal,
            );
            binamp_visuel::peindre_texte_ndot(
                img,
                rep,
                "BINAMP",
                z_menu_app.x + 19.0,
                z_menu_app.y + (z_menu_app.h - h_ndot) * 0.5,
                pas_ndot,
                if menu_app_ouvert || surv_menu_app {
                    self.theme.accent
                } else {
                    self.theme.texte
                },
                z_menu_app.l - 30.0,
            );
        } else if self.theme.style == StyleTheme::Kinetik {
            // Logo BINAMP sans conteneur lourd : onde + logotype + conduit souligné animé
            let pal = self.theme.couleurs_kinetik();
            let c_encre = binamp_visuel::kinetik::encre_contour_kinetik(&self.theme);
            let col = if menu_app_ouvert || surv_menu_app { pal[1] } else { pal[0] };
            let mut t_logo = self.theme.clone();
            t_logo.accent = col;
            peindre_logo_binamp(img, rep, &t_logo, Zone::new(10.0, 6.0, 30.0, 22.0));
            texte(
                toile,
                img,
                rep,
                "BINAMP",
                &self.theme.police_mono,
                13.0,
                800.0,
                44.0,
                8.5,
                if menu_app_ouvert || surv_menu_app { col } else { self.theme.texte },
                densite,
            );
            let y_sol = z_menu_app.bas() - 1.5;
            ligne(img, rep, z_menu_app.x + 4.0, y_sol, z_menu_app.droite() - 4.0, y_sol, col, 2.4);
            let u = (self.inst_demarrage.elapsed().as_secs_f32() * 0.45).sin() * 0.5 + 0.5;
            let bx = z_menu_app.x + 8.0 + u * (z_menu_app.l - 16.0);
            img.disque(toile::Disque::plein([bx, y_sol], 3.0, c_encre, rep), toile::Melange::Normal);
            img.disque(toile::Disque::plein([bx, y_sol], 1.9, pal[1], rep), toile::Melange::Normal);
        } else {
            if menu_app_ouvert || surv_menu_app {
                rect_theme(
                    img,
                    rep,
                    &self.theme,
                    z_menu_app,
                    if menu_app_ouvert {
                        self.theme.accent_sombre_fond
                    } else {
                        self.theme.surface_haute.alpha(0.75)
                    },
                    self.theme.rayon_bouton.min(6.0),
                );
            }
            peindre_logo_binamp(img, rep, &self.theme, Zone::new(10.0, 6.0, 30.0, 22.0));

            // Logotype typographique cliquable (ouvre le menu système d'application Binamp)
            let c_titre_app = if menu_app_ouvert || surv_menu_app {
                self.theme.accent
            } else {
                self.theme.texte
            };
            if self.theme.style == StyleTheme::Papier {
                texte(
                    toile,
                    img,
                    rep,
                    "Binamp",
                    &self.theme.police_sans,
                    14.5,
                    700.0,
                    44.0,
                    8.0,
                    c_titre_app,
                    densite,
                );
            } else {
                texte(
                    toile,
                    img,
                    rep,
                    "BINAMP",
                    &self.theme.police_mono,
                    13.0,
                    700.0,
                    44.0,
                    9.0,
                    c_titre_app,
                    densite,
                );
            }
        }
        // Petit chevron discret indiquant le menu d'application sur le logo BINAMP
        let cx_ch = z_menu_app.droite() - 10.0;
        let cy_ch = z_menu_app.y + z_menu_app.h * 0.5 + 0.5;
        let c_ch = if menu_app_ouvert || surv_menu_app {
            self.theme.accent
        } else {
            self.theme.texte_discret
        };
        ligne(img, rep, cx_ch - 3.2, cy_ch - 1.5, cx_ch, cy_ch + 1.8, c_ch, 1.35);
        ligne(img, rep, cx_ch, cy_ch + 1.8, cx_ch + 3.2, cy_ch - 1.5, c_ch, 1.35);

        let bh = 22.0;
        let by = 6.0;
        let mut bx = z_menu_app.droite() + if barre_compacte { 6.0 } else { 8.0 };

        let mut gh = ZonesBarreHaut {
            barre: z,
            menu_app: z_menu_app,
            ..Default::default()
        };

        // Onglets d'affichage/masquage des 3 panneaux de contenu (VISU, FX, PLAYLIST)
        let eq_present = self.reglages.racks_fx.egaliseur != AffichageRackFx::Masque;
        let comp_present = self.reglages.racks_fx.compresseur != AffichageRackFx::Masque;
        let spatial_present = self.reglages.racks_fx.spatial != AffichageRackFx::Masque;
        let fx_traitement_actif = (eq_present
            && self.reglages.eq.actif
            && !self.reglages.eq.est_plat())
            || (comp_present && self.reglages.effets.compresseur.actif)
            || (spatial_present && self.reglages.effets.spatial.actif);
        let rack_fx_detache = RackFxId::TOUS
            .iter()
            .any(|&r| self.reglages.racks_fx.affichage(r) == AffichageRackFx::Detache);
        let vues = if barre_compacte {
            [
                (PanneauId::Visu, "VISU", 40.0),
                (PanneauId::Fx, "FX", 28.0),
                (PanneauId::Playlist, "PL", 30.0),
            ]
        } else {
            [
                (PanneauId::Visu, "VISU", 46.0),
                (PanneauId::Fx, "FX", 36.0),
                (PanneauId::Playlist, "PLAYLIST", 68.0),
            ]
        };
        for (pid, lbl, bw) in vues {
            let zb = Zone::new(bx, by, bw, bh);
            let st = self.reglages.panneaux.etat(pid);
            let actif = st != EtatPanneau::Masque || (pid == PanneauId::Fx && rack_fx_detache);
            onglet_minimal(
                toile,
                img,
                rep,
                &self.theme,
                zb,
                lbl,
                actif,
                sur(zb),
                densite,
            );
            // Petit repère carré si la vue (ou un rack) est détachée en fenêtre fille,
            // ou si au moins un rack FX présent a son traitement audio allumé
            if st == EtatPanneau::Detache
                || (pid == PanneauId::Fx && (fx_traitement_actif || rack_fx_detache))
            {
                let z_dot = Zone::new(zb.droite() - 5.0, zb.y + 3.0, 3.0, 3.0);
                if self.theme.style == StyleTheme::Papier {
                    img.disque(
                        Disque::plein(z_dot.centre(), 2.2, self.theme.accent, rep),
                        Melange::Normal,
                    );
                } else {
                    lueur_rect(img, rep, &self.theme, z_dot, self.theme.accent, 0.85);
                    rect(img, rep, z_dot, self.theme.accent);
                }
            }
            match pid {
                PanneauId::Visu => gh.visu = zb,
                PanneauId::Fx => gh.fx = zb,
                PanneauId::Playlist => gh.playlist = zb,
                _ => {}
            }
            bx += bw + 4.0;
        }

        // À droite : contrôles fenêtre (—, □, ×) uniquement si l'OS n'affiche pas sa propre barre de titre,
        // suivis du bouton Paramètres (engrenage + LED MAJ). Le mode réduit vit dans Paramètres › Système.
        let deco_os = fenetre_decoree();
        let mut x_droite_barre = if deco_os {
            w - 2.0
        } else {
            gh.fermer = Zone::new(w - 28.0, by, 22.0, bh);
            gh.agrandir = Zone::new(gh.fermer.x - 25.0, by, 22.0, bh);
            gh.reduire = Zone::new(gh.agrandir.x - 25.0, by, 22.0, bh);
            gh.reduire.x - 4.0
        };
        let _ = barre_compacte;

        let w_params = if x_droite_barre - 80.0 > bx + 8.0 {
            76.0
        } else if x_droite_barre - 28.0 > bx + 8.0 {
            24.0
        } else {
            0.0
        };
        if w_params > 0.0 {
            gh.params = Zone::new(x_droite_barre - (w_params + 4.0), by, w_params, bh);
            x_droite_barre = gh.params.x;
            let par_actif = self.reglages.panneaux.parametres != EtatPanneau::Masque;
            let surv_p = sur(gh.params);
            let fond_p = if par_actif {
                self.theme.accent
            } else if surv_p {
                self.theme.bouton_survol
            } else {
                Couleur([0, 0, 0, 0])
            };
            let encre_p = if par_actif || surv_p {
                self.theme.bouton_texte_survol
            } else {
                self.theme.texte_secondaire
            };
            if par_actif {
                lueur_rect(img, rep, &self.theme, gh.params, self.theme.accent, 0.75);
            }
            if fond_p.0[3] > 0 {
                rect_theme(img, rep, &self.theme, gh.params, fond_p, self.theme.rayon_bouton);
            }
            // Icône engrenage vectorielle (centrée en mode compact, à gauche du texte sinon)
            let gcx = if w_params > 36.0 {
                gh.params.x + 11.0
            } else {
                gh.params.x + gh.params.l * 0.5
            };
            let gcy = gh.params.y + gh.params.h * 0.5;
            let c_eng = if par_actif || surv_p {
                encre_p
            } else {
                self.theme.texte_secondaire
            };
            for k in 0..6 {
                let a = (k as f32) * (std::f32::consts::TAU / 6.0);
                ligne(
                    img,
                    rep,
                    gcx + 2.4 * a.cos(),
                    gcy + 2.4 * a.sin(),
                    gcx + 4.8 * a.cos(),
                    gcy + 4.8 * a.sin(),
                    c_eng,
                    1.3,
                );
            }
            img.disque(Disque::plein([gcx, gcy], 3.1, c_eng, rep), Melange::Normal);
            img.disque(
                Disque::plein(
                    [gcx, gcy],
                    1.4,
                    if fond_p.0[3] > 0 { fond_p } else { self.theme.surface },
                    rep,
                ),
                Melange::Normal,
            );
            if w_params > 36.0 {
                texte_centre(
                    toile,
                    img,
                    rep,
                    "PARAMS",
                    &self.theme.police_mono,
                    9.0,
                    700.0,
                    Zone::new(gh.params.x + 19.0, gh.params.y, gh.params.l - 22.0, gh.params.h),
                    encre_p,
                    densite,
                );
            }
            // Petite lumière discrète sur PARAMS lorsqu'une mise à jour GitHub est disponible
            if self.maj_a_signaler() {
                let c_led = if self.theme.mode == ModeTheme::Clair {
                    Couleur([20, 146, 94, 255])
                } else {
                    Couleur([52, 224, 148, 255])
                };
                let z_led = Zone::new(gh.params.droite() - 6.0, gh.params.y + 3.0, 4.0, 4.0);
                if self.theme.style == StyleTheme::Papier {
                    img.disque(Disque::plein(z_led.centre(), 2.6, c_led, rep), Melange::Normal);
                } else {
                    lueur_rect(img, rep, &self.theme, z_led, c_led, 0.9);
                    rect(img, rep, z_led, c_led);
                }
            }
        }
        if !deco_os {
            onglet_minimal(toile, img, rep, &self.theme, gh.reduire, "—", false, sur(gh.reduire), densite);
            onglet_minimal(toile, img, rep, &self.theme, gh.agrandir, "□", false, sur(gh.agrandir), densite);
            bouton_texte(
                toile,
                img,
                rep,
                &self.theme,
                gh.fermer,
                "×",
                false,
                sur(gh.fermer),
                true,
                12.0,
                densite,
            );
        }

        // Motif micro-perforé fin et allongé centré dans la barre de titre, avec fondu aux bouts
        let espace_centre = x_droite_barre - bx - 24.0;
        if espace_centre >= 84.0 {
            let gl = espace_centre.min(240.0);
            let gx = bx + 12.0 + (espace_centre - gl) * 0.5;
            grip_perfore(
                img,
                rep,
                &self.theme,
                Zone::new(gx, 12.0, gl, 10.0),
                64,
                2,
                false,
            );
        }

        self.geo_haut = gh;
    }

    /// Peint la fenêtre flottante déplaçable Paramètres & Thème (sans bouton Détacher)
    /// aussi bien en mode normal qu'au-dessus du plein écran Visualisation.
    fn peindre_modale_parametres(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        w: f32,
        h: f32,
        d: f32,
    ) -> Zone {
        let z_ecran = Zone::new(0.0, 0.0, w, h);
        let clair = self.theme.mode == ModeTheme::Clair;
        rect(
            image,
            rep,
            z_ecran,
            Couleur([0, 0, 0, if clair { 44 } else { 108 }]),
        );
        let mw = 540.0_f32.min((w - 32.0).max(280.0));
        let h_cible = 548.0_f32;
        let mh = h_cible.min((h - 32.0).max(260.0));
        let base_x = (w - mw) * 0.5;
        let base_y = (h - mh) * 0.5;
        let px = (base_x + self.decalage_params[0]).clamp(12.0, (w - mw - 12.0).max(12.0));
        let py = (base_y + self.decalage_params[1]).clamp(12.0, (h - mh - 12.0).max(12.0));
        self.decalage_params = [px - base_x, py - base_y];

        let z_pan = Zone::new(px, py, mw, mh);
        self.geo_boite_params = z_pan;

        ombre_portee_theme(image, rep, &self.theme, z_pan);
        cadre_theme(
            image,
            rep,
            &self.theme,
            z_pan,
            self.theme.surface,
            self.theme.bord_fort,
            1.2,
            self.theme.rayon_panneau,
        );
        if self.theme.style != StyleTheme::Papier {
            rect(
                image,
                rep,
                Zone::new(z_pan.x, z_pan.y, z_pan.l, 2.0),
                self.theme.accent,
            );
        }
        let z_ent = Zone::new(z_pan.x, z_pan.y + 2.0, z_pan.l, 28.0);
        let survol_par = if self.params_ui.info_theme_ouvert.is_some() {
            None
        } else {
            self.survol
        };
        let z_fermer = entete_modale(
            toile,
            image,
            rep,
            &self.theme,
            z_ent,
            "05",
            "[ PARAMÈTRES ]",
            survol_par,
            d,
        );
        self.geo_entete_params = z_ent;
        let z_corps = Zone::new(z_pan.x, z_ent.bas(), z_pan.l, (z_pan.h - 30.0).max(40.0));
        let etat_maj = self.etat_maj_courant();
        let etat_midi = self.midi.etat();
        self.geo_params = peindre_parametres(
            toile,
            image,
            rep,
            &self.theme,
            z_corps,
            &self.reglages,
            &mut self.params_ui,
            &etat_maj,
            &etat_midi,
            survol_par,
            d,
        );
        if self.theme.style == StyleTheme::Papier {
            if let Some(jeu) = self.textures_papier {
                let r_par = self
                    .theme
                    .rayon_boite(z_pan.l, z_pan.h, self.theme.rayon_panneau);
                peindre_relief_papier(
                    image,
                    rep,
                    z_pan,
                    r_par,
                    jeu,
                    NiveauPapier::Section,
                    self.reglages.grain_papier,
                    d,
                );
            }
        }
        if let Some(idx_info) = self.params_ui.info_theme_ouvert {
            if let Some(entree) = self.params_ui.catalogue_themes.get(idx_info).cloned() {
                self.geo_modale_info_theme = peindre_modale_info_theme(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ecran,
                    &self.reglages,
                    &entree,
                    idx_info,
                    self.survol,
                    d,
                );
            } else {
                self.params_ui.info_theme_ouvert = None;
                self.geo_modale_info_theme = GeometrieModaleInfoTheme::default();
            }
        } else {
            self.geo_modale_info_theme = GeometrieModaleInfoTheme::default();
        }
        z_fermer
    }

    fn appliquer_action_menu_visu(&mut self, act: ActionMenuVisu, est_fille: bool) {
        match act {
            ActionMenuVisu::Aucune => {}
            ActionMenuVisu::Fermer => {
                if est_fille {
                    self.menu_visu_fille.fermer();
                } else {
                    self.menu_visu.fermer();
                }
            }
            ActionMenuVisu::ChangerRotation(mr) => {
                self.reglages.showcase.mode_rotation = mr;
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("MODE VISU : {}", mr.etiquette()));
            }
            ActionMenuVisu::ChangerDuree(dur) => {
                self.reglages.showcase.duree_sec = dur;
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("ROTATION VISU : {} s", dur as u32));
            }
            ActionMenuVisu::BasculerShuffle => {
                self.reglages.showcase.shuffle = !self.reglages.showcase.shuffle;
                self.planifier_sauvegarde(false);
            }
            ActionMenuVisu::ChoisirVisu(m) => {
                if m != self.reglages.mode_visu {
                    self.visu_mere.declencher_transition(m);
                    self.visu_fille.declencher_transition(m);
                }
                if self.reglages.showcase.mode_rotation == ModeRotationVisu::Fixe {
                    self.reglages.mode_visu = m;
                }
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("VISUALISATION : {}", m.etiquette()));
            }
            ActionMenuVisu::BasculerFavori(m) => {
                let ajoute = self.reglages.showcase.basculer_favori(m);
                self.planifier_sauvegarde(false);
                self.notifier_statut(if ajoute {
                    format!("★ {} AJOUTÉ AU SHOWCASE", m.etiquette())
                } else {
                    format!("☆ {} RETIRÉ DU SHOWCASE", m.etiquette())
                });
            }
            ActionMenuVisu::ChangerPalette(p) => {
                self.reglages.visu_perso = None;
                self.reglages.palette_visu = p;
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("PALETTE VISU : {}", p.etiquette()));
            }
            ActionMenuVisu::BasculerHud => {
                self.reglages.showcase.afficher_hud = !self.reglages.showcase.afficher_hud;
                self.planifier_sauvegarde(false);
            }
            ActionMenuVisu::BasculerPleinEcran => {
                if est_fille {
                    self.menu_visu_fille.fermer();
                    self.reglages.panneaux.visu = EtatPanneau::Ancre;
                }
                self.basculer_plein_ecran_visu();
            }
            ActionMenuVisu::AppliquerVisuPerso(idx) => {
                if let Some((chemin, fv)) = self.params_ui.visus_utilisateur.get(idx).cloned() {
                    let nom = fv.nom.clone();
                    self.reglages.appliquer_fichier_visu_depuis(Some(chemin), fv);
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("VISUALISATION : {nom}"));
                }
            }
            ActionMenuVisu::ImporterVisu => {
                if est_fille {
                    self.menu_visu_fille.fermer();
                } else {
                    self.menu_visu.fermer();
                }
                self.ouvrir_selecteur_importer_visu();
            }
            ActionMenuVisu::ExporterVisu => {
                if est_fille {
                    self.menu_visu_fille.fermer();
                } else {
                    self.menu_visu.fermer();
                }
                self.ouvrir_selecteur_exporter_visu();
            }
        }
    }

    fn appliquer_entree_deco(&mut self, entree: &EntreeDecoInstalle) {
        let nom = entree.fichier.nom.clone();
        match entree.source {
            SourceDeco::Integre(td) => {
                self.reglages.choisir_decoration(td);
            }
            SourceDeco::PackInstalle | SourceDeco::Utilisateur => {
                self.reglages
                    .appliquer_fichier_deco_depuis(entree.chemin.clone(), entree.fichier.clone());
            }
        }
        self.appliquer_theme_effectif();
        self.planifier_sauvegarde(false);
        self.notifier_statut(format!("DÉCORATION : {nom}"));
    }

    fn traiter_clic_fenetre_catalogue_decos(&mut self, geo: &GeometrieModaleDecos, x: f32, y: f32) {
        if geo.bouton_fermer.contient(x, y) || geo.bouton_fermer_bas.contient(x, y) {
            self.params_ui.modale_decos_ouverte = false;
            return;
        }
        if geo.bouton_importer.l > 0.0 && geo.bouton_importer.contient(x, y) {
            self.ouvrir_selecteur_importer_deco();
            return;
        }
        if geo.bouton_exporter.l > 0.0 && geo.bouton_exporter.contient(x, y) {
            self.ouvrir_selecteur_exporter_deco();
            return;
        }
        if geo.bouton_en_ligne.l > 0.0 && geo.bouton_en_ligne.contient(x, y) {
            self.ouvrir_catalogue_en_ligne(FiltreCatalogueEnLigne::Deco);
            return;
        }
        if geo.bouton_actualiser.l > 0.0 && geo.bouton_actualiser.contient(x, y) {
            self.params_ui.catalogue_decos = lister_catalogue_decos();
            self.params_ui.decos_utilisateur = lister_decos_utilisateur();
            self.notifier_statut(format!(
                "DÉCORATIONS ACTUALISÉES ({})",
                self.params_ui.catalogue_decos.len()
            ));
            return;
        }
        // Finitions propres à la décoration active
        for (zc, st) in geo.boutons_style_cassette {
            if zc.l > 0.0 && zc.contient(x, y) {
                self.reglages.style_cassette = st;
                self.rafraichir_theme();
                self.notifier_statut(format!("CASSETTE : {}", st.etiquette()));
                return;
            }
        }
        for (zl, st) in geo.boutons_style_lecteur {
            if zl.l > 0.0 && zl.contient(x, y) {
                self.reglages.style_lecteur_vertical = st;
                self.rafraichir_theme();
                self.notifier_statut(format!("LECTEUR VERTICAL : {}", st.etiquette()));
                return;
            }
        }
        for (zcp, st) in geo.boutons_style_carte {
            if zcp.l > 0.0 && zcp.contient(x, y) {
                self.reglages.style_carte = st;
                self.rafraichir_theme();
                self.notifier_statut(format!("CARTE PERFORÉE : {}", st.etiquette()));
                return;
            }
        }
        for &(zd, st) in &geo.boutons_style_disque {
            if zd.l > 0.0 && zd.contient(x, y) {
                self.reglages.style_disque = st;
                self.rafraichir_theme();
                self.notifier_statut(format!("DISQUE : {}", st.etiquette()));
                return;
            }
        }
        if geo.bouton_glow_disque.l > 0.0 && geo.bouton_glow_disque.contient(x, y) {
            self.reglages.glow_disque = !self.reglages.glow_disque;
            self.rafraichir_theme();
            return;
        }
        for &(zr, idx) in &geo.lignes_retirer {
            if zr.contient(x, y) {
                if let Some(entree) = self.params_ui.catalogue_decos.get(idx).cloned() {
                    if let Some(ref chemin) = entree.chemin {
                        let etait_actif = entree.est_actif(&self.reglages);
                        match retirer_deco_utilisateur(chemin) {
                            Ok(()) => {
                                if etait_actif {
                                    let def = TypeDecoration::defaut_pour_theme(self.reglages.style_theme);
                                    self.reglages.choisir_decoration(def);
                                    self.appliquer_theme_effectif();
                                    self.planifier_sauvegarde(false);
                                }
                                self.params_ui.catalogue_decos = lister_catalogue_decos();
                                self.params_ui.decos_utilisateur = lister_decos_utilisateur();
                                self.notifier_statut(format!(
                                    "DÉCORATION RETIRÉE : {}",
                                    entree.fichier.nom
                                ));
                            }
                            Err(e) => self.notifier_statut(format!("RETRAIT DÉCO : {e}")),
                        }
                    }
                }
                return;
            }
        }
        for &(za, idx) in &geo.lignes_appliquer {
            if za.contient(x, y) {
                if let Some(entree) = self.params_ui.catalogue_decos.get(idx).cloned() {
                    self.appliquer_entree_deco(&entree);
                }
                return;
            }
        }
        for &(zc, idx) in &geo.lignes_carte {
            if zc.contient(x, y) {
                if let Some(entree) = self.params_ui.catalogue_decos.get(idx).cloned() {
                    self.appliquer_entree_deco(&entree);
                }
                return;
            }
        }
    }

    fn peindre_contenu_fenetre_decos(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        w: f32,
        h: f32,
        d: f32,
        survol: Option<[f32; 2]>,
        afficher_entete: bool,
    ) {
        let z_ecran = Zone::new(0.0, 0.0, w, h);
        rect(image, rep, z_ecran, self.theme.fond);
        if self.theme.full_theme_actif() {
            peindre_fond_jaquette_full_theme(
                image,
                rep,
                z_ecran,
                if self.a_pochette_courante {
                    self.texture_pochette_carree
                } else {
                    None
                },
                &self.theme,
            );
        } else {
            cadre_materiel(image, rep, &self.theme, z_ecran, self.theme.surface);
        }
        let jeu_fille = self.synchroniser_textures_papier(toile);
        if let Some(jeu) = jeu_fille {
            peindre_pate_papier_alpha(
                image,
                rep,
                z_ecran,
                jeu,
                if self.theme.full_theme_actif() { 0.14 } else { 1.0 },
                d,
            );
        }
        let jeu_metal_fille = self.synchroniser_textures_metal(toile);
        if let Some(jeu_m) = jeu_metal_fille {
            peindre_fond_alu_alpha(
                image,
                rep,
                z_ecran,
                jeu_m,
                self.theme.mode,
                if self.theme.full_theme_actif() { 0.55 } else { 1.0 },
                d,
            );
        }
        let corps = if afficher_entete {
            let z_ent = Zone::new(0.0, 0.0, w, 28.0);
            let z_fermer = entete_modale(
                toile,
                image,
                rep,
                &self.theme,
                z_ent,
                "05D",
                "[ CATALOGUE DES DÉCORATIONS ]",
                survol,
                d,
            );
            self.geo_fille_entete.insert(
                ID_FENETRE_DECOS.to_string(),
                (z_ent, Zone::default(), Zone::default(), z_fermer),
            );
            Zone::new(0.0, 28.0, w, (h - 28.0).max(40.0))
        } else {
            self.geo_fille_entete.remove(ID_FENETRE_DECOS);
            z_ecran
        };

        self.geo_modale_decos = peindre_fenetre_catalogue_decos(
            toile,
            image,
            rep,
            &self.theme,
            corps,
            &self.reglages,
            &mut self.params_ui,
            survol,
            d,
        );
    }

    fn ouvrir_catalogue_en_ligne(&mut self, filtre: FiltreCatalogueEnLigne) {
        if !self.reglages.reseau_autorise {
            self.notifier_statut("MODE HORS-LIGNE : ACTIVEZ LE RÉSEAU DANS PARAMÈTRES › SYSTÈME");
            return;
        }
        if self.params_ui.champ_depot_texte.trim().is_empty() {
            self.params_ui.champ_depot_texte = self.reglages.depot_modules_github.clone();
        }
        self.params_ui.filtre_en_ligne = filtre;
        self.params_ui.defilement_modale_en_ligne = 0.0;
        self.params_ui.modale_en_ligne_ouverte = true;
        self.params_ui.champ_depot_actif_systeme = false;
        self.rafraichir_catalogues_locaux();
        if matches!(self.params_ui.etat_catalogue_en_ligne, EtatCatalogueEnLigne::Inactif) {
            self.lancer_scan_catalogue_en_ligne();
        }
    }

    fn rafraichir_catalogues_locaux(&mut self) {
        self.params_ui.catalogue_themes = lister_catalogue_themes();
        self.params_ui.catalogue_decos = lister_catalogue_decos();
        if !self.sans_services {
            self.params_ui.decos_utilisateur = lister_decos_utilisateur();
            self.params_ui.visus_utilisateur = lister_visus_utilisateur();
            self.params_ui.fx_utilisateur = lister_fx_utilisateur();
        }
    }

    fn lancer_scan_catalogue_en_ligne(&mut self) {
        if !self.reglages.reseau_autorise {
            self.params_ui.etat_catalogue_en_ligne =
                EtatCatalogueEnLigne::Erreur("Mode Hors-ligne actif.".into());
            return;
        }
        if self.params_ui.etat_catalogue_en_ligne.est_en_cours() {
            return;
        }
        let source = match normaliser_depot_github(&self.params_ui.champ_depot_texte) {
            Ok(s) => s,
            Err(err) => {
                self.params_ui.etat_catalogue_en_ligne = EtatCatalogueEnLigne::Erreur(err.clone());
                self.params_ui.message_en_ligne = Some((err, true));
                return;
            }
        };
        let libelle = source.libelle_complet();
        self.params_ui.champ_depot_texte = libelle.clone();
        if self.reglages.depot_modules_github != libelle {
            self.reglages.depot_modules_github = libelle.clone();
            self.planifier_sauvegarde(false);
        }
        self.params_ui.message_en_ligne = None;
        self.params_ui.defilement_modale_en_ligne = 0.0;
        self.params_ui.etat_catalogue_en_ligne = EtatCatalogueEnLigne::ScanEnCours(libelle);

        let (tx, rx) = mpsc::channel();
        self.rx_scan_catalogue = Some(rx);
        thread::spawn(move || {
            let res = scanner_depot_github_sync(&source);
            let _ = tx.send(res);
        });
    }

    fn lancer_install_module_en_ligne(&mut self, module: ModuleEnLigne) {
        if !self.reglages.reseau_autorise || self.params_ui.install_en_cours_chemin.is_some() {
            return;
        }
        let chemin_cle = module.chemin.clone();
        self.params_ui.install_en_cours_chemin = Some(chemin_cle.clone());
        self.params_ui.message_en_ligne =
            Some((format!("Téléchargement de « {} »…", module.nom), false));

        let (tx, rx) = mpsc::channel();
        self.rx_install_module = Some(rx);
        thread::spawn(move || {
            let res = installer_module_en_ligne_sync(&module);
            let _ = tx.send((chemin_cle, res));
        });
    }

    fn appliquer_module_installe(&mut self, inst: &ModuleInstalle) {
        match inst {
            ModuleInstalle::Theme { chemin, theme } => {
                let nom = theme.nom.clone();
                self.reglages
                    .appliquer_fichier_theme_depuis(Some(chemin.clone()), theme.clone());
                self.rafraichir_theme();
                self.notifier_statut(format!("THÈME APPLIQUÉ : {nom}"));
            }
            ModuleInstalle::Deco { chemin, deco } => {
                let nom = deco.nom.clone();
                self.reglages
                    .appliquer_fichier_deco_depuis(Some(chemin.clone()), deco.clone());
                self.rafraichir_theme();
                self.notifier_statut(format!("DÉCORATION APPLIQUÉE : {nom}"));
            }
            ModuleInstalle::Visu { chemin, visu } => {
                let nom = visu.nom.clone();
                self.reglages
                    .appliquer_fichier_visu_depuis(Some(chemin.clone()), visu.clone());
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("VISUALISATION APPLIQUÉE : {nom}"));
            }
            ModuleInstalle::Fx { chemin, fx } => {
                let nom = fx.nom.clone();
                self.reglages
                    .appliquer_fichier_fx_depuis(Some(chemin.clone()), fx.clone());
                self.moteur.regler_eq(self.reglages.eq.clone());
                self.moteur.regler_effets(self.reglages.effets.clone());
                self.planifier_sauvegarde(false);
                self.notifier_statut(format!("PACK FX APPLIQUÉ : {nom}"));
            }
        }
    }

    fn traiter_retours_catalogue_en_ligne(&mut self) {
        if let Some(ref rx) = self.rx_scan_catalogue {
            if let Ok(res) = rx.try_recv() {
                self.rx_scan_catalogue = None;
                match res {
                    Ok(cat) => {
                        let nb = cat.modules.len();
                        let src = cat.source.identifiant();
                        self.params_ui.etat_catalogue_en_ligne = EtatCatalogueEnLigne::Pret(cat);
                        self.params_ui.message_en_ligne = None;
                        self.notifier_statut(format!("CATALOGUE GITHUB : {nb} MODULE(S) ({src})"));
                    }
                    Err(err) => {
                        self.params_ui.etat_catalogue_en_ligne =
                            EtatCatalogueEnLigne::Erreur(err.clone());
                        self.params_ui.message_en_ligne = Some((err, true));
                    }
                }
            }
        }
        if let Some(ref rx) = self.rx_install_module {
            if let Ok((chemin_cle, res)) = rx.try_recv() {
                self.rx_install_module = None;
                self.params_ui.install_en_cours_chemin = None;
                match res {
                    Ok(inst) => {
                        let nom = inst.nom().to_string();
                        let badge = inst.categorie().badge();
                        self.params_ui
                            .modules_installes_session
                            .insert(chemin_cle, inst);
                        self.rafraichir_catalogues_locaux();
                        let msg = format!("{badge} « {nom} » installé — cliquez sur APPLIQUER pour l'essayer.");
                        self.params_ui.message_en_ligne = Some((msg, false));
                        self.notifier_statut(format!("{badge} INSTALLÉ : {nom}"));
                    }
                    Err(err) => {
                        self.params_ui.message_en_ligne = Some((err.clone(), true));
                        self.notifier_statut(format!("INSTALLATION MODULE : {err}"));
                    }
                }
            }
        }
    }

    fn gerer_clavier_champ_depot(
        &mut self,
        nommee: Option<Nommee>,
        texte: Option<&str>,
        mods: Modificateurs,
        dans_fenetre_en_ligne: bool,
    ) -> bool {
        let actif = if dans_fenetre_en_ligne {
            self.params_ui.champ_depot_actif_fenetre
        } else {
            self.params_ui.champ_depot_actif_systeme
        };
        if !actif {
            return false;
        }
        if nommee == Some(Nommee::Echap) {
            if dans_fenetre_en_ligne {
                self.params_ui.champ_depot_actif_fenetre = false;
            } else {
                self.params_ui.champ_depot_actif_systeme = false;
            }
            return true;
        }
        if nommee == Some(Nommee::Entree) {
            if dans_fenetre_en_ligne {
                self.params_ui.champ_depot_actif_fenetre = false;
                self.lancer_scan_catalogue_en_ligne();
            } else {
                self.params_ui.champ_depot_actif_systeme = false;
                if let Ok(src) = normaliser_depot_github(&self.params_ui.champ_depot_texte) {
                    let lib = src.libelle_complet();
                    self.params_ui.champ_depot_texte = lib.clone();
                    self.reglages.depot_modules_github = lib;
                    self.planifier_sauvegarde(false);
                }
            }
            return true;
        }
        if nommee == Some(Nommee::Retour) {
            self.params_ui.champ_depot_texte.pop();
            return true;
        }
        if mods.ctrl && !mods.alt {
            if let Some(t) = texte {
                match t.to_ascii_lowercase().as_str() {
                    "a" => {
                        self.params_ui.champ_depot_texte.clear();
                        return true;
                    }
                    "c" => {
                        if let Some(ref mut pp) = self.presse_papiers {
                            pp.ecrire(&self.params_ui.champ_depot_texte);
                        }
                        return true;
                    }
                    "v" => {
                        if let Some(ref mut pp) = self.presse_papiers {
                            if let Some(colle) = pp.lire() {
                                let propre: String = colle
                                    .lines()
                                    .next()
                                    .unwrap_or("")
                                    .trim()
                                    .chars()
                                    .take(140)
                                    .collect();
                                if !propre.is_empty() {
                                    self.params_ui.champ_depot_texte = propre;
                                }
                            }
                        }
                        return true;
                    }
                    _ => {}
                }
            }
            return true;
        }
        if !mods.ctrl && !mods.alt {
            if let Some(t) = texte {
                for ch in t.chars() {
                    if !ch.is_control()
                        && !ch.is_whitespace()
                        && self.params_ui.champ_depot_texte.chars().count() < 140
                    {
                        self.params_ui.champ_depot_texte.push(ch);
                    }
                }
                return true;
            }
        }
        true
    }

    fn traiter_clic_fenetre_catalogue_en_ligne(
        &mut self,
        geo: &GeometrieModaleEnLigne,
        x: f32,
        y: f32,
    ) {
        if geo.bouton_fermer.contient(x, y) || geo.bouton_fermer_bas.contient(x, y) {
            self.params_ui.modale_en_ligne_ouverte = false;
            self.params_ui.champ_depot_actif_fenetre = false;
            return;
        }
        if geo.champ_depot.l > 0.0 && geo.champ_depot.contient(x, y) {
            self.params_ui.champ_depot_actif_fenetre = true;
            return;
        }
        self.params_ui.champ_depot_actif_fenetre = false;

        if geo.bouton_officiel.l > 0.0 && geo.bouton_officiel.contient(x, y) {
            self.params_ui.champ_depot_texte = DEPOT_MODULES_OFFICIEL.to_string();
            self.reglages.depot_modules_github = DEPOT_MODULES_OFFICIEL.to_string();
            self.planifier_sauvegarde(false);
            self.lancer_scan_catalogue_en_ligne();
            return;
        }
        if geo.bouton_scanner.l > 0.0 && geo.bouton_scanner.contient(x, y) {
            self.lancer_scan_catalogue_en_ligne();
            return;
        }
        for (zf, filtre) in geo.boutons_filtre {
            if zf.l > 0.0 && zf.contient(x, y) {
                self.params_ui.filtre_en_ligne = filtre;
                self.params_ui.defilement_modale_en_ligne = 0.0;
                return;
            }
        }
        for &(za, idx) in &geo.lignes_appliquer {
            if za.contient(x, y) {
                let cle = self
                    .params_ui
                    .etat_catalogue_en_ligne
                    .resultat()
                    .and_then(|r| r.modules.get(idx))
                    .map(|m| m.chemin.clone());
                if let Some(cle) = cle {
                    if let Some(inst) = self.params_ui.modules_installes_session.get(&cle).cloned() {
                        self.appliquer_module_installe(&inst);
                    }
                }
                return;
            }
        }
        for &(zi, idx) in &geo.lignes_installer {
            if zi.contient(x, y) {
                let module = self
                    .params_ui
                    .etat_catalogue_en_ligne
                    .resultat()
                    .and_then(|r| r.modules.get(idx))
                    .cloned();
                if let Some(m) = module {
                    self.lancer_install_module_en_ligne(m);
                }
                return;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn peindre_contenu_fenetre_en_ligne(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        w: f32,
        h: f32,
        d: f32,
        survol: Option<[f32; 2]>,
        afficher_entete: bool,
    ) {
        let z_ecran = Zone::new(0.0, 0.0, w, h);
        rect(image, rep, z_ecran, self.theme.fond);
        if self.theme.full_theme_actif() {
            peindre_fond_jaquette_full_theme(
                image,
                rep,
                z_ecran,
                if self.a_pochette_courante {
                    self.texture_pochette_carree
                } else {
                    None
                },
                &self.theme,
            );
        } else {
            cadre_materiel(image, rep, &self.theme, z_ecran, self.theme.surface);
        }
        let jeu_fille = self.synchroniser_textures_papier(toile);
        if let Some(jeu) = jeu_fille {
            peindre_pate_papier_alpha(
                image,
                rep,
                z_ecran,
                jeu,
                if self.theme.full_theme_actif() { 0.14 } else { 1.0 },
                d,
            );
        }
        let corps = if afficher_entete {
            let z_ent = Zone::new(0.0, 0.0, w, 28.0);
            let z_fermer = entete_modale(
                toile,
                image,
                rep,
                &self.theme,
                z_ent,
                "05G",
                "[ CATALOGUE EN LIGNE · GITHUB ]",
                survol,
                d,
            );
            self.geo_fille_entete.insert(
                ID_FENETRE_EN_LIGNE.to_string(),
                (z_ent, Zone::default(), Zone::default(), z_fermer),
            );
            Zone::new(0.0, 28.0, w, (h - 28.0).max(40.0))
        } else {
            self.geo_fille_entete.remove(ID_FENETRE_EN_LIGNE);
            z_ecran
        };

        self.geo_modale_en_ligne = peindre_fenetre_catalogue_en_ligne(
            toile,
            image,
            rep,
            &self.theme,
            corps,
            &self.reglages,
            &mut self.params_ui,
            survol,
            d,
        );
    }

    /// Ajuste automatiquement la taille de la fenêtre mère dès qu'une vue est ajoutée, retirée,
    /// détachée, réancrée ou qu'une modale interne / le mode léger bascule, sans jamais combattre
    /// un redimensionnement manuel ni toucher une fenêtre maximisée ou plein écran.
    fn synchroniser_taille_auto(&mut self, w: f32, h: f32) {
        let cle_now = CleTailleAuto::depuis(&self.reglages, self.modale_tags.ouverte);
        if cle_now == self.cle_taille_auto {
            return;
        }
        let prec = self.cle_taille_auto;
        // Mémoriser la largeur utilisateur du régime paysage précédent avant de changer de configuration
        if !prec.mode_leger && !prec.style_theme.est_portrait() && w >= 600.0 {
            if prec.est_deux_colonnes() {
                self.largeur_2col = w.clamp(1080.0, 1600.0);
            } else {
                self.largeur_1col = w.clamp(680.0, 1280.0);
            }
        }
        self.cle_taille_auto = cle_now;

        if self.visu_plein_ecran || fenetre_agrandie() || fenetre_plein_ecran() {
            return;
        }

        // Si le seul changement est l'ouverture/fermeture d'une modale interne alors que la
        // fenêtre est déjà assez grande pour l'accueillir, ne pas redimensionner inutilement.
        let seul_changement_modale = prec.mode_leger == cle_now.mode_leger
            && prec.masque_barre == cle_now.masque_barre
            && prec.style_theme == cle_now.style_theme
            && prec.nb_gauche == cle_now.nb_gauche
            && prec.nb_droite == cle_now.nb_droite
            && prec.visu_ancre == cle_now.visu_ancre
            && prec.fx_ancre == cle_now.fx_ancre
            && prec.playlist_ancre == cle_now.playlist_ancre
            && prec.nb_racks_fx == cle_now.nb_racks_fx;
        if seul_changement_modale {
            let [w_base, h_base] = self.reglages.taille_fenetre_ideale(
                self.largeur_1col,
                self.largeur_2col,
                false,
                false,
            );
            let [w_cible, h_cible] = self.reglages.taille_fenetre_ideale(
                self.largeur_1col,
                self.largeur_2col,
                cle_now.modale_parametres,
                cle_now.modale_tags,
            );
            // Si la taille de base suffisait déjà à la modale, ne rien toucher
            if w_base >= w_cible && h_base >= h_cible && w >= w_cible && h >= h_cible {
                return;
            }
            if (w_cible - w).abs() >= 2.0 || (h_cible - h).abs() >= 2.0 {
                demander_fenetre(DemandeFenetre::Taille(
                    w_cible.round().max(1.0) as u32,
                    h_cible.round().max(1.0) as u32,
                ));
            }
            return;
        }

        let [w_cible, h_cible] = self.reglages.taille_fenetre_ideale(
            self.largeur_1col,
            self.largeur_2col,
            cle_now.modale_parametres,
            cle_now.modale_tags,
        );
        if (w_cible - w).abs() >= 2.0 || (h_cible - h).abs() >= 2.0 {
            demander_fenetre(DemandeFenetre::Taille(
                w_cible.round().max(1.0) as u32,
                h_cible.round().max(1.0) as u32,
            ));
        }
    }

    fn appliquer_entree_theme(&mut self, entree: &EntreeThemeInstalle) {
        let nom = entree.fichier.nom.clone();
        match entree.source {
            SourceTheme::Integre(st) => {
                self.reglages.appliquer_style_theme(st);
            }
            SourceTheme::PackInstalle | SourceTheme::Utilisateur => {
                self.reglages
                    .appliquer_fichier_theme_depuis(entree.chemin.clone(), entree.fichier.clone());
            }
        }
        self.rafraichir_theme();
        self.notifier_statut(format!("THÈME : {nom}"));
    }

    fn traiter_clic_modale_info_theme(
        &mut self,
        geo: &GeometrieModaleInfoTheme,
        x: f32,
        y: f32,
        dans_fenetre_catalogue: bool,
    ) {
        let fermer = |app: &mut Self| {
            if dans_fenetre_catalogue {
                app.fenetre_themes_info = None;
            } else {
                app.params_ui.info_theme_ouvert = None;
            }
        };
        if geo.bouton_fermer.contient(x, y)
            || geo.bouton_fermer_bas.contient(x, y)
            || !geo.boite.contient(x, y)
        {
            fermer(self);
            return;
        }
        if geo.bouton_appliquer.l > 0.0 && geo.bouton_appliquer.contient(x, y) {
            if let Some(idx) = geo.index_theme {
                if let Some(entree) = self.params_ui.catalogue_themes.get(idx).cloned() {
                    self.appliquer_entree_theme(&entree);
                }
            }
            fermer(self);
        }
    }

    fn traiter_clic_fenetre_catalogue_themes(&mut self, geo: &GeometrieModaleThemes, x: f32, y: f32) {
        if geo.bouton_fermer.contient(x, y) || geo.bouton_fermer_bas.contient(x, y) {
            self.params_ui.modale_themes_ouverte = false;
            self.fenetre_themes_info = None;
            return;
        }
        if geo.bouton_importer.l > 0.0 && geo.bouton_importer.contient(x, y) {
            self.ouvrir_selecteur_importer_theme();
            return;
        }
        if geo.bouton_en_ligne.l > 0.0 && geo.bouton_en_ligne.contient(x, y) {
            self.ouvrir_catalogue_en_ligne(FiltreCatalogueEnLigne::Theme);
            return;
        }
        if geo.bouton_actualiser.l > 0.0 && geo.bouton_actualiser.contient(x, y) {
            self.params_ui.catalogue_themes = lister_catalogue_themes();
            self.notifier_statut(format!(
                "THÈMES ACTUALISÉS ({})",
                self.params_ui.catalogue_themes.len()
            ));
            return;
        }
        for &(zi, idx) in &geo.lignes_info {
            if zi.contient(x, y) {
                self.fenetre_themes_info = Some(idx);
                return;
            }
        }
        for &(zr, idx) in &geo.lignes_retirer {
            if zr.contient(x, y) {
                if let Some(entree) = self.params_ui.catalogue_themes.get(idx).cloned() {
                    if let Some(ref chemin) = entree.chemin {
                        let etait_actif = entree.est_actif(&self.reglages);
                        match retirer_theme_utilisateur(chemin) {
                            Ok(()) => {
                                if etait_actif {
                                    self.reglages.appliquer_style_theme(StyleTheme::Classique);
                                    self.rafraichir_theme();
                                }
                                self.params_ui.catalogue_themes = lister_catalogue_themes();
                                self.notifier_statut(format!(
                                    "THÈME RETIRÉ : {}",
                                    entree.fichier.nom
                                ));
                            }
                            Err(e) => self.notifier_statut(format!("RETRAIT THÈME : {e}")),
                        }
                    }
                }
                return;
            }
        }
        for &(za, idx) in &geo.lignes_appliquer {
            if za.contient(x, y) {
                if let Some(entree) = self.params_ui.catalogue_themes.get(idx).cloned() {
                    self.appliquer_entree_theme(&entree);
                }
                return;
            }
        }
        for &(zc, idx) in &geo.lignes_carte {
            if zc.contient(x, y) {
                if let Some(entree) = self.params_ui.catalogue_themes.get(idx).cloned() {
                    self.appliquer_entree_theme(&entree);
                }
                return;
            }
        }
    }

    fn peindre_fond_fenetre_dediee(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        w: f32,
        h: f32,
        d: f32,
    ) {
        let z_ecran = Zone::new(0.0, 0.0, w, h);
        rect(image, rep, z_ecran, self.theme.fond);
        if self.theme.full_theme_actif() {
            peindre_fond_jaquette_full_theme(
                image,
                rep,
                z_ecran,
                if self.a_pochette_courante {
                    self.texture_pochette_carree
                } else {
                    None
                },
                &self.theme,
            );
        } else {
            cadre_materiel(image, rep, &self.theme, z_ecran, self.theme.surface);
        }
        let jeu_fille = self.synchroniser_textures_papier(toile);
        if let Some(jeu) = jeu_fille {
            peindre_pate_papier_alpha(
                image,
                rep,
                z_ecran,
                jeu,
                if self.theme.full_theme_actif() { 0.14 } else { 1.0 },
                d,
            );
        }
        let jeu_metal_fille = self.synchroniser_textures_metal(toile);
        if let Some(jeu_m) = jeu_metal_fille {
            peindre_fond_alu_alpha(
                image,
                rep,
                z_ecran,
                jeu_m,
                self.theme.mode,
                if self.theme.full_theme_actif() { 0.55 } else { 1.0 },
                d,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn peindre_contenu_fenetre_export(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        w: f32,
        h: f32,
        d: f32,
        survol: Option<[f32; 2]>,
        afficher_entete: bool,
    ) {
        self.peindre_fond_fenetre_dediee(toile, image, rep, w, h, d);
        let corps = if afficher_entete {
            let z_ent = Zone::new(0.0, 0.0, w, 28.0);
            let z_fermer = entete_modale(
                toile,
                image,
                rep,
                &self.theme,
                z_ent,
                "EX",
                "[ ENREGISTRER SOUS · CONVERTIR / EXTRAIRE AUDIO ]",
                survol,
                d,
            );
            self.geo_fille_entete.insert(
                ID_FENETRE_EXPORT.to_string(),
                (z_ent, Zone::default(), Zone::default(), z_fermer),
            );
            Zone::new(0.0, 28.0, w, (h - 28.0).max(80.0))
        } else {
            self.geo_fille_entete.remove(ID_FENETRE_EXPORT);
            Zone::new(0.0, 0.0, w, h)
        };
        let src_info = self.infos_source_export_active();
        let temps_anim = self.inst_demarrage.elapsed().as_secs_f32();
        self.geo_export = peindre_fenetre_export(
            toile,
            image,
            rep,
            &self.theme,
            corps,
            &self.modale_export,
            src_info.as_ref(),
            self.playlist.len(),
            temps_anim,
            survol,
            d,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn peindre_contenu_fenetre_apropos(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        w: f32,
        h: f32,
        d: f32,
        survol: Option<[f32; 2]>,
        afficher_entete: bool,
    ) {
        self.peindre_fond_fenetre_dediee(toile, image, rep, w, h, d);
        let corps = if afficher_entete {
            let z_ent = Zone::new(0.0, 0.0, w, 28.0);
            let z_fermer = entete_modale(
                toile,
                image,
                rep,
                &self.theme,
                z_ent,
                "IN",
                "[ À PROPOS DE BINAMP & RACCOURCIS ]",
                survol,
                d,
            );
            self.geo_fille_entete.insert(
                ID_FENETRE_APROPOS.to_string(),
                (z_ent, Zone::default(), Zone::default(), z_fermer),
            );
            Zone::new(0.0, 28.0, w, (h - 28.0).max(80.0))
        } else {
            self.geo_fille_entete.remove(ID_FENETRE_APROPOS);
            Zone::new(0.0, 0.0, w, h)
        };
        let backend = self.moteur.etat().backend;
        peindre_fenetre_apropos(
            toile,
            image,
            rep,
            &self.theme,
            corps,
            trouver_ffmpeg().is_some(),
            &backend,
            d,
        );
    }

    fn traiter_action_export(&mut self, act: ActionModaleExport) {
        let en_cours = self.export_en_cours();
        match act {
            ActionModaleExport::Aucune => {}
            ActionModaleExport::Fermer => {
                if en_cours {
                    self.modale_export.annule.store(true, Ordering::Relaxed);
                    if let Ok(mut p) = self.modale_export.progres.lock() {
                        p.annulation_demandee = true;
                    }
                }
                self.modale_export.ouverte = false;
            }
            ActionModaleExport::ChoisirPortee(p) if !en_cours => {
                self.modale_export.portee = p;
            }
            ActionModaleExport::ParcourirFichierExterne if !en_cours => {
                self.ouvrir_selecteur_source_export();
            }
            ActionModaleExport::ChoisirFormat(f) if !en_cours => {
                self.modale_export.format = f;
            }
            ActionModaleExport::ChoisirFx(oui) if !en_cours => {
                self.modale_export.appliquer_fx = oui;
            }
            ActionModaleExport::Lancer if !en_cours => {
                self.ouvrir_selecteur_export();
            }
            ActionModaleExport::AnnulerExport => {
                self.modale_export.annule.store(true, Ordering::Relaxed);
                if let Ok(mut p) = self.modale_export.progres.lock() {
                    p.annulation_demandee = true;
                }
            }
            _ => {}
        }
    }

    fn peindre_contenu_fenetre_themes(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        rep: u32,
        w: f32,
        h: f32,
        d: f32,
        survol: Option<[f32; 2]>,
        afficher_entete: bool,
    ) {
        let z_ecran = Zone::new(0.0, 0.0, w, h);
        rect(image, rep, z_ecran, self.theme.fond);
        if self.theme.full_theme_actif() {
            peindre_fond_jaquette_full_theme(
                image,
                rep,
                z_ecran,
                if self.a_pochette_courante {
                    self.texture_pochette_carree
                } else {
                    None
                },
                &self.theme,
            );
        } else {
            cadre_materiel(image, rep, &self.theme, z_ecran, self.theme.surface);
        }
        let jeu_fille = self.synchroniser_textures_papier(toile);
        if let Some(jeu) = jeu_fille {
            peindre_pate_papier_alpha(
                image,
                rep,
                z_ecran,
                jeu,
                if self.theme.full_theme_actif() { 0.14 } else { 1.0 },
                d,
            );
        }
        let jeu_metal_fille = self.synchroniser_textures_metal(toile);
        if let Some(jeu_m) = jeu_metal_fille {
            peindre_fond_alu_alpha(
                image,
                rep,
                z_ecran,
                jeu_m,
                self.theme.mode,
                if self.theme.full_theme_actif() { 0.55 } else { 1.0 },
                d,
            );
        }
        let corps = if afficher_entete {
            let z_ent = Zone::new(0.0, 0.0, w, 28.0);
            let z_fermer = entete_modale(
                toile,
                image,
                rep,
                &self.theme,
                z_ent,
                "05T",
                "[ CATALOGUE DES THÈMES ]",
                if self.fenetre_themes_info.is_some() { None } else { survol },
                d,
            );
            self.geo_fille_entete.insert(
                ID_FENETRE_THEMES.to_string(),
                (z_ent, Zone::default(), Zone::default(), z_fermer),
            );
            Zone::new(0.0, 28.0, w, (h - 28.0).max(40.0))
        } else {
            self.geo_fille_entete.remove(ID_FENETRE_THEMES);
            z_ecran
        };

        let survol_cat = if self.fenetre_themes_info.is_some() {
            None
        } else {
            survol
        };
        let prev_info = self.params_ui.info_theme_ouvert;
        self.params_ui.info_theme_ouvert = self.fenetre_themes_info;
        self.geo_modale_themes = peindre_fenetre_catalogue_themes(
            toile,
            image,
            rep,
            &self.theme,
            corps,
            &self.reglages,
            &mut self.params_ui,
            survol_cat,
            d,
        );
        self.params_ui.info_theme_ouvert = prev_info;

        if let Some(idx_info) = self.fenetre_themes_info {
            if let Some(entree) = self.params_ui.catalogue_themes.get(idx_info).cloned() {
                self.geo_fille_modale_info_theme = peindre_modale_info_theme(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ecran,
                    &self.reglages,
                    &entree,
                    idx_info,
                    survol,
                    d,
                );
            } else {
                self.fenetre_themes_info = None;
                self.geo_fille_modale_info_theme = GeometrieModaleInfoTheme::default();
            }
        } else {
            self.geo_fille_modale_info_theme = GeometrieModaleInfoTheme::default();
        }
    }

    fn traiter_clic_parametres(&mut self, geo: &GeometrieParametres, x: f32, y: f32) -> bool {
        if !(geo.champ_depot_modules.l > 0.0 && geo.champ_depot_modules.contient(x, y)) {
            if self.params_ui.champ_depot_actif_systeme {
                self.params_ui.champ_depot_actif_systeme = false;
                if let Ok(src) = normaliser_depot_github(&self.params_ui.champ_depot_texte) {
                    let lib = src.libelle_complet();
                    self.params_ui.champ_depot_texte = lib.clone();
                    if self.reglages.depot_modules_github != lib {
                        self.reglages.depot_modules_github = lib;
                        self.planifier_sauvegarde(false);
                    }
                }
            }
        }
        for (zo, ong) in geo.onglets {
            if zo.contient(x, y) {
                self.params_ui.onglet = ong;
                self.params_ui.apprentissage = None;
                if ong == OngletParametres::Apparence {
                    self.params_ui.catalogue_themes = lister_catalogue_themes();
                    self.params_ui.catalogue_decos = lister_catalogue_decos();
                    if !self.sans_services {
                        self.params_ui.decos_utilisateur = lister_decos_utilisateur();
                        self.params_ui.visus_utilisateur = lister_visus_utilisateur();
                    }
                }
                return true;
            }
        }
        if geo.bouton_en_ligne_themes.l > 0.0 && geo.bouton_en_ligne_themes.contient(x, y) {
            self.ouvrir_catalogue_en_ligne(FiltreCatalogueEnLigne::Theme);
            return true;
        }
        if geo.bouton_importer_theme.l > 0.0 && geo.bouton_importer_theme.contient(x, y) {
            self.ouvrir_selecteur_importer_theme();
            return true;
        }
        if geo.bouton_gerer_themes.l > 0.0 && geo.bouton_gerer_themes.contient(x, y) {
            self.params_ui.catalogue_themes = lister_catalogue_themes();
            self.params_ui.modale_themes_ouverte = !self.params_ui.modale_themes_ouverte;
            if !self.params_ui.modale_themes_ouverte {
                self.fenetre_themes_info = None;
            }
            return true;
        }
        if let Some((zi, idx)) = geo.bouton_info_theme_centre {
            if zi.contient(x, y) {
                self.params_ui.info_theme_ouvert = Some(idx);
                return true;
            }
        }
        let nb_th = self.params_ui.catalogue_themes.len();
        if nb_th > 1 {
            let idx_cur = self
                .params_ui
                .catalogue_themes
                .iter()
                .position(|e| e.est_actif(&self.reglages))
                .unwrap_or(0);
            if geo.carrousel_precedent.l > 0.0 && geo.carrousel_precedent.contient(x, y) {
                let cible = (idx_cur + nb_th - 1) % nb_th;
                if let Some(entree) = self.params_ui.catalogue_themes.get(cible).cloned() {
                    self.appliquer_entree_theme(&entree);
                }
                return true;
            }
            if geo.carrousel_suivant.l > 0.0 && geo.carrousel_suivant.contient(x, y) {
                let cible = (idx_cur + 1) % nb_th;
                if let Some(entree) = self.params_ui.catalogue_themes.get(cible).cloned() {
                    self.appliquer_entree_theme(&entree);
                }
                return true;
            }
            if let Some((zg, idx)) = geo.carrousel_carte_gauche {
                if zg.contient(x, y) {
                    if let Some(entree) = self.params_ui.catalogue_themes.get(idx).cloned() {
                        self.appliquer_entree_theme(&entree);
                    }
                    return true;
                }
            }
            if let Some((zd, idx)) = geo.carrousel_carte_droite {
                if zd.contient(x, y) {
                    if let Some(entree) = self.params_ui.catalogue_themes.get(idx).cloned() {
                        self.appliquer_entree_theme(&entree);
                    }
                    return true;
                }
            }
            for &(zp, idx) in &geo.carrousel_points {
                if zp.contient(x, y) {
                    if let Some(entree) = self.params_ui.catalogue_themes.get(idx).cloned() {
                        self.appliquer_entree_theme(&entree);
                    }
                    return true;
                }
            }
        }
        for (zb, m) in geo.boutons_mode {
            if zb.contient(x, y) {
                self.reglages.mode_theme = m;
                self.rafraichir_theme();
                return true;
            }
        }
        if geo.barre_budget.l > 0.0 && geo.barre_budget.contient(x, y) {
            self.reglages.budget = budget_depuis_x(geo.barre_budget, x);
            self.rafraichir_theme();
            return true;
        }
        for (zp, idx) in &geo.pastilles_accent {
            if zp.contient(x, y) {
                let accents = self.reglages.accents_actifs();
                if let Some((_, sombre, clair)) = accents.get(*idx) {
                    self.reglages.accent_sombre = *sombre;
                    self.reglages.accent_clair = *clair;
                    self.reglages.teinte_libre = None;
                    self.rafraichir_theme();
                }
                return true;
            }
        }
        if geo.barre_teinte.l > 0.0 && geo.barre_teinte.contient(x, y) {
            let part = ((x - geo.barre_teinte.x) / geo.barre_teinte.l).clamp(0.0, 1.0);
            self.reglages.appliquer_teinte_libre(part * 360.0);
            self.rafraichir_theme();
            return true;
        }
        if geo.bouton_glow_off.l > 0.0 && geo.bouton_glow_off.contient(x, y) {
            self.reglages.glow_accent = 0.0;
            self.rafraichir_theme();
            return true;
        }
        if geo.barre_glow.l > 0.0 && geo.barre_glow.contient(x, y) {
            let part = ((x - geo.barre_glow.x) / geo.barre_glow.l).clamp(0.0, 1.0);
            self.reglages.glow_accent = part;
            self.rafraichir_theme();
            return true;
        }
        if geo.barre_grain_papier.l > 0.0 && geo.barre_grain_papier.contient(x, y) {
            let part = ((x - geo.barre_grain_papier.x) / geo.barre_grain_papier.l).clamp(0.0, 1.0);
            self.reglages.grain_papier = part;
            self.rafraichir_theme();
            return true;
        }
        if geo.bouton_importer_deco.l > 0.0 && geo.bouton_importer_deco.contient(x, y) {
            self.ouvrir_selecteur_importer_deco();
            return true;
        }
        if geo.bouton_gerer_decos.l > 0.0 && geo.bouton_gerer_decos.contient(x, y) {
            self.params_ui.catalogue_decos = lister_catalogue_decos();
            self.params_ui.modale_decos_ouverte = !self.params_ui.modale_decos_ouverte;
            return true;
        }
        if geo.deco_carte_centre.l > 0.0 && geo.deco_carte_centre.contient(x, y) {
            self.params_ui.catalogue_decos = lister_catalogue_decos();
            self.params_ui.modale_decos_ouverte = true;
            return true;
        }
        let nb_dc = self.params_ui.catalogue_decos.len();
        if nb_dc > 1 {
            let idx_cur = self
                .params_ui
                .catalogue_decos
                .iter()
                .position(|e| e.est_actif(&self.reglages))
                .unwrap_or(0);
            if geo.deco_precedent.l > 0.0 && geo.deco_precedent.contient(x, y) {
                let cible = (idx_cur + nb_dc - 1) % nb_dc;
                if let Some(entree) = self.params_ui.catalogue_decos.get(cible).cloned() {
                    self.appliquer_entree_deco(&entree);
                }
                return true;
            }
            if geo.deco_suivant.l > 0.0 && geo.deco_suivant.contient(x, y) {
                let cible = (idx_cur + 1) % nb_dc;
                if let Some(entree) = self.params_ui.catalogue_decos.get(cible).cloned() {
                    self.appliquer_entree_deco(&entree);
                }
                return true;
            }
            if let Some((zg, idx)) = geo.deco_carte_gauche {
                if zg.contient(x, y) {
                    if let Some(entree) = self.params_ui.catalogue_decos.get(idx).cloned() {
                        self.appliquer_entree_deco(&entree);
                    }
                    return true;
                }
            }
            if let Some((zd, idx)) = geo.deco_carte_droite {
                if zd.contient(x, y) {
                    if let Some(entree) = self.params_ui.catalogue_decos.get(idx).cloned() {
                        self.appliquer_entree_deco(&entree);
                    }
                    return true;
                }
            }
            for &(zp, idx) in &geo.deco_points {
                if zp.contient(x, y) {
                    if let Some(entree) = self.params_ui.catalogue_decos.get(idx).cloned() {
                        self.appliquer_entree_deco(&entree);
                    }
                    return true;
                }
            }
        }
        for (zp, pk) in geo.boutons_palette_kinetik {
            if zp.l > 0.0 && zp.contient(x, y) {
                self.reglages.palette_kinetik = pk;
                let qs = pk.quatuor(ModeTheme::Sombre)[0].0;
                let qc = pk.quatuor(ModeTheme::Clair)[0].0;
                self.reglages.accent_sombre = [qs[0], qs[1], qs[2]];
                self.reglages.accent_clair = [qc[0], qc[1], qc[2]];
                self.reglages.teinte_libre = None;
                self.reglages.memoriser_prefs_theme_courant();
                self.rafraichir_theme();
                self.notifier_statut(format!("PALETTE KINÉTIK : {}", pk.etiquette()));
                return true;
            }
        }
        if geo.bouton_importer_visu.l > 0.0 && geo.bouton_importer_visu.contient(x, y) {
            self.ouvrir_selecteur_importer_visu();
            return true;
        }
        if geo.bouton_exporter_visu.l > 0.0 && geo.bouton_exporter_visu.contient(x, y) {
            self.ouvrir_selecteur_exporter_visu();
            return true;
        }
        // Onglet Contrôles & MIDI
        if geo.bouton_scanner_midi.l > 0.0 && geo.bouton_scanner_midi.contient(x, y) {
            self.midi.demander_rescan();
            self.notifier_statut("SCAN DES PORTS MIDI…");
            return true;
        }
        for (zs, sv) in geo.boutons_sous_vue {
            if zs.l > 0.0 && zs.contient(x, y) {
                self.params_ui.sous_vue = sv;
                self.params_ui.defilement_controles = 0.0;
                self.params_ui.apprentissage = None;
                return true;
            }
        }
        if geo.zone_liste_controles.l > 0.0 && geo.zone_liste_controles.contient(x, y) {
            for (zb, act) in &geo.boutons_apprendre_action {
                if zb.contient(x, y) {
                    let cible = CibleApprentissage::Action(*act);
                    self.params_ui.apprentissage = if self.params_ui.apprentissage == Some(cible) {
                        None
                    } else {
                        Some(cible)
                    };
                    return true;
                }
            }
            for (zb, act) in &geo.boutons_effacer_action {
                if zb.contient(x, y) {
                    self.reglages.assignations.effacer_action(*act);
                    self.params_ui.apprentissage = None;
                    self.planifier_sauvegarde(false);
                    return true;
                }
            }
            for (zb, cible) in &geo.boutons_apprendre_continu {
                if zb.contient(x, y) {
                    let c = CibleApprentissage::ContinuMidi(*cible);
                    self.params_ui.apprentissage = if self.params_ui.apprentissage == Some(c) {
                        None
                    } else {
                        Some(c)
                    };
                    return true;
                }
            }
            for (zb, cible) in &geo.boutons_effacer_continu {
                if zb.contient(x, y) {
                    self.reglages.assignations.effacer_continu(*cible);
                    self.params_ui.apprentissage = None;
                    self.planifier_sauvegarde(false);
                    return true;
                }
            }
        }
        if geo.bouton_raz_controles.l > 0.0 && geo.bouton_raz_controles.contient(x, y) {
            self.reglages.assignations = Default::default();
            self.params_ui.apprentissage = None;
            self.planifier_sauvegarde(false);
            self.notifier_statut("RACCOURCIS & MIDI RÉINITIALISÉS");
            return true;
        }
        for (zb, conserver) in geo.boutons_playlist_demarrage {
            if zb.contient(x, y) {
                self.reglages.conserver_playlist = conserver;
                if conserver && !self.demo {
                    let _ = self.playlist.sauvegarder_defaut();
                }
                self.planifier_sauvegarde(false);
                self.notifier_statut(if conserver {
                    "PLAYLIST CONSERVÉE AU DÉMARRAGE"
                } else {
                    "PLAYLIST VIDE AU DÉMARRAGE"
                });
                return true;
            }
        }
        for (zmr, reduit) in geo.boutons_mode_reduit {
            if zmr.l > 0.0 && zmr.contient(x, y) {
                if self.reglages.mode_leger != reduit {
                    self.reglages.mode_leger = reduit;
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(if reduit {
                        "MODE RÉDUIT ACTIVÉ"
                    } else {
                        "LECTEUR COMPLET"
                    });
                }
                return true;
            }
        }
        for (zm, masquer) in geo.boutons_masquer_deco {
            if zm.contient(x, y) {
                self.reglages.decorations.masquer_par_defaut = masquer;
                self.reglages.decorations.garantir_declencheur();
                self.decorations.mettre_a_jour_config(self.reglages.decorations);
                demander_fenetre(DemandeFenetre::Decorations(if masquer {
                    false
                } else {
                    ModeDecorations::Adaptatif.natives()
                }));
                self.planifier_sauvegarde(false);
                self.notifier_statut(if masquer {
                    "BARRES MASQUÉES (AUTO)"
                } else {
                    "BARRES TOUJOURS AFFICHÉES"
                });
                return true;
            }
        }
        for (zt, decl) in geo.boutons_declencheur_deco {
            if zt.contient(x, y) {
                if self.reglages.decorations.basculer_declencheur(decl) {
                    self.decorations.mettre_a_jour_config(self.reglages.decorations);
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(&format!(
                        "RÉVEIL BARRES : {}",
                        self.reglages.decorations.resume_pied()
                    ));
                } else {
                    self.notifier_statut("AU MOINS UN DÉCLENCHEUR REQUIS");
                }
                return true;
            }
        }
        if geo.bouton_entete_codecs.l > 0.0 && geo.bouton_entete_codecs.contient(x, y) {
            self.params_ui.codecs_deplies = !self.params_ui.codecs_deplies;
            return true;
        }
        if self.params_ui.codecs_deplies {
            for (zp, pref) in geo.boutons_pref_decodeur {
                if zp.l > 0.0 && zp.contient(x, y) {
                    if pref == PreferenceDecodeur::FfmpegPrioritaire && trouver_ffmpeg().is_none() {
                        self.notifier_statut("FFMPEG NON DÉTECTÉ SUR CE SYSTÈME");
                        return true;
                    }
                    self.reglages.codecs.preference = pref;
                    appliquer_config_codecs(self.reglages.codecs);
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("DÉCODEUR : {}", pref.etiquette()));
                    return true;
                }
            }
            if geo.bouton_codecs_video.l > 0.0 && geo.bouton_codecs_video.contient(x, y) {
                self.reglages.codecs.autoriser_video = !self.reglages.codecs.autoriser_video;
                appliquer_config_codecs(self.reglages.codecs);
                self.planifier_sauvegarde(false);
                self.notifier_statut(if self.reglages.codecs.autoriser_video {
                    "PISTES AUDIO VIDÉO ACTIVÉES"
                } else {
                    "PISTES AUDIO VIDÉO DÉSACTIVÉES"
                });
                return true;
            }
            if geo.bouton_codecs_gapless.l > 0.0 && geo.bouton_codecs_gapless.contient(x, y) {
                self.reglages.codecs.gapless = !self.reglages.codecs.gapless;
                appliquer_config_codecs(self.reglages.codecs);
                self.planifier_sauvegarde(false);
                self.notifier_statut(if self.reglages.codecs.gapless {
                    "LECTURE GAPLESS ACTIVÉE"
                } else {
                    "LECTURE GAPLESS DÉSACTIVÉE"
                });
                return true;
            }
        }
        for (zb, autorise) in geo.boutons_reseau {
            if zb.contient(x, y) && !self.etat_maj_courant().est_occupe() {
                self.reglages.reseau_autorise = autorise;
                if !autorise {
                    self.annule_maj.store(true, Ordering::Relaxed);
                    if let Ok(mut e) = self.etat_maj.lock() {
                        *e = EtatMiseAJour::Inconnu;
                    }
                }
                self.planifier_sauvegarde(false);
                self.notifier_statut(if autorise {
                    "RÉSEAU AUTORISÉ (MISES À JOUR GITHUB)"
                } else {
                    "MODE HORS-LIGNE ACTIF (0 RÉSEAU)"
                });
                return true;
            }
        }
        if geo.bouton_maj_auto.l > 0.0
            && geo.bouton_maj_auto.contient(x, y)
            && !self.reglages.ignorer_toutes_maj
            && !self.etat_maj_courant().est_occupe()
        {
            self.reglages.maj_auto = !self.reglages.maj_auto;
            self.planifier_sauvegarde(false);
            self.notifier_statut(if self.reglages.maj_auto {
                "VÉRIFICATION MAJ AUTO ACTIVÉE (DIFFÉRÉE)"
            } else {
                "VÉRIFICATION MAJ MANUELLE UNIQUEMENT"
            });
            return true;
        }
        if geo.bouton_ignorer_maj.l > 0.0
            && geo.bouton_ignorer_maj.contient(x, y)
            && !self.etat_maj_courant().est_occupe()
        {
            self.reglages.ignorer_toutes_maj = !self.reglages.ignorer_toutes_maj;
            self.planifier_sauvegarde(false);
            self.notifier_statut(if self.reglages.ignorer_toutes_maj {
                "TOUTES LES MISES À JOUR IGNORÉES"
            } else {
                "ALERTES DE MISE À JOUR RÉACTIVÉES"
            });
            return true;
        }
        if geo.bouton_verifier_maj.l > 0.0 && geo.bouton_verifier_maj.contient(x, y) {
            if matches!(self.etat_maj_courant(), EtatMiseAJour::Telechargement { .. }) {
                self.annule_maj.store(true, Ordering::Relaxed);
            } else {
                self.lancer_verif_maj(true);
            }
            return true;
        }
        if geo.bouton_installer_maj.l > 0.0 && geo.bouton_installer_maj.contient(x, y) {
            self.lancer_installation_maj();
            return true;
        }
        if geo.champ_depot_modules.l > 0.0 && geo.champ_depot_modules.contient(x, y) {
            self.params_ui.champ_depot_actif_systeme = true;
            return true;
        }
        if geo.bouton_depot_officiel.l > 0.0 && geo.bouton_depot_officiel.contient(x, y) {
            self.params_ui.champ_depot_texte = DEPOT_MODULES_OFFICIEL.to_string();
            self.reglages.depot_modules_github = DEPOT_MODULES_OFFICIEL.to_string();
            self.params_ui.etat_catalogue_en_ligne = EtatCatalogueEnLigne::Inactif;
            self.planifier_sauvegarde(false);
            self.notifier_statut("DÉPÔT MODULES RÉINITIALISÉ (8run0d/Binamp)");
            return true;
        }
        if geo.bouton_catalogue_en_ligne.l > 0.0 && geo.bouton_catalogue_en_ligne.contient(x, y) {
            if let Ok(src) = normaliser_depot_github(&self.params_ui.champ_depot_texte) {
                let lib = src.libelle_complet();
                if self.reglages.depot_modules_github != lib {
                    self.reglages.depot_modules_github = lib.clone();
                    self.params_ui.champ_depot_texte = lib;
                    self.params_ui.etat_catalogue_en_ligne = EtatCatalogueEnLigne::Inactif;
                    self.planifier_sauvegarde(false);
                }
            }
            self.ouvrir_catalogue_en_ligne(FiltreCatalogueEnLigne::Tous);
            return true;
        }
        if geo.bouton_raz_panneaux.contient(x, y) {
            let etat_par = self.reglages.panneaux.parametres;
            self.reglages.panneaux = Default::default();
            self.reglages.panneaux.parametres = etat_par;
            self.reglages.racks_fx = EtatRacksFx::default();
            self.glisser = None;
            self.glisser_fille_teinte = false;
            self.planifier_sauvegarde(false);
            self.notifier_statut("PANNEAUX RÉANCRÉS");
            return true;
        }
        false
    }

    fn traiter_clic_playlist(&mut self, geo: &GeometriePlaylist, x: f32, y: f32) -> bool {
        if geo.bouton_ajouter_fichiers.contient(x, y) {
            self.ouvrir_selecteur(false, false);
            return true;
        }
        if geo.bouton_ajouter_dossier.contient(x, y) {
            self.ouvrir_selecteur(true, false);
            return true;
        }
        if geo.bouton_ouvrir_playlist.contient(x, y) {
            self.ouvrir_selecteur_playlist();
            return true;
        }
        if geo.bouton_exporter.contient(x, y) {
            self.ouvrir_selecteur_sauver_playlist();
            return true;
        }
        if geo.bouton_convertir.contient(x, y) {
            self.ouvrir_modale_export(None);
            return true;
        }
        if geo.bouton_vider.contient(x, y) {
            self.playlist.vider();
            self.moteur.stop();
            if !self.demo {
                let _ = self.playlist.sauvegarder_defaut();
            }
            return true;
        }
        if geo.champ_filtre.contient(x, y) {
            self.playlist_ui.filtre_actif = true;
            return true;
        } else {
            self.playlist_ui.filtre_actif = false;
        }

        if geo.zone_liste.contient(x, y) {
            for act in &geo.lignes {
                if act.zone_ligne.contient(x, y) {
                    let idx = act.index;
                    if act.bouton_file.contient(x, y) {
                        self.playlist.mettre_en_file(idx);
                        self.notifier_statut("PISTE AJOUTÉE EN FILE D'ATTENTE");
                        return true;
                    }
                    if act.bouton_monter.contient(x, y) {
                        if idx > 0 {
                            self.playlist.deplacer(idx, idx - 1);
                            self.playlist_ui.selection = Some(idx - 1);
                            if !self.demo {
                                let _ = self.playlist.sauvegarder_defaut();
                            }
                        }
                        return true;
                    }
                    if act.bouton_descendre.contient(x, y) {
                        if idx + 1 < self.playlist.len() {
                            self.playlist.deplacer(idx, idx + 1);
                            self.playlist_ui.selection = Some(idx + 1);
                            if !self.demo {
                                let _ = self.playlist.sauvegarder_defaut();
                            }
                        }
                        return true;
                    }
                    if act.bouton_retirer.contient(x, y) {
                        self.playlist.retirer(idx);
                        if self.playlist_ui.selection == Some(idx) {
                            self.playlist_ui.selection = None;
                        }
                        if !self.demo {
                            let _ = self.playlist.sauvegarder_defaut();
                        }
                        self.notifier_statut("PISTE RETIRÉE");
                        return true;
                    }

                    let maintenant = Instant::now();
                    let double_clic = self.dernier_clic_piste.is_some_and(|(anc, t)| {
                        anc == idx && maintenant.duration_since(t).as_millis() < 420
                    });
                    self.playlist_ui.selection = Some(idx);
                    self.dernier_clic_piste = Some((idx, maintenant));
                    if double_clic {
                        self.jouer_index(idx);
                    }
                    return true;
                }
            }
        }
        false
    }
}

impl Application for BinampApp {
    fn modificateurs(&mut self, m: Modificateurs) {
        self.mods_courants = m;
    }

    fn modificatrice(&mut self, touche: Modificatrice, appuyee: bool) {
        let t = self.inst_demarrage.elapsed().as_secs_f64();
        let cle = CleMod::depuis_hote(touche);
        if appuyee {
            let seule = if cle == CleMod::AltGr {
                // Sous Windows, winit peut positionner ctrl+alt avec AltGr : on n'exclut que Maj/Logo
                !self.mods_courants.maj && !self.mods_courants.logo
            } else {
                !self.mods_courants.ctrl
                    && !self.mods_courants.maj
                    && !self.mods_courants.logo
                    && (cle == CleMod::Alt || !self.mods_courants.alt)
            };
            self.decorations.appui(cle, t, seule);
        } else {
            self.decorations.relache(cle, t);
        }
    }

    fn focus(&mut self, oui: bool) {
        if !oui {
            self.mods_courants = Modificateurs::default();
            self.decorations.cacher();
        }
    }

    fn fond(&self) -> Couleur {
        self.theme.fond
    }

    fn titre(&self) -> Option<String> {
        if let Some(p) = self.playlist.piste_courante() {
            if p.titre.is_empty() {
                Some("Binamp".into())
            } else if p.artiste.is_empty() {
                Some(format!("{} — Binamp", p.titre))
            } else {
                Some(format!("{} — {} · Binamp", p.artiste, p.titre))
            }
        } else {
            Some("Binamp".into())
        }
    }

    fn quitter(&self) -> bool {
        self.quitter
    }

    fn visible(&mut self, oui: bool) {
        self.visible = oui;
        if !oui {
            self.glisser = None;
            self.survol_depot_fichier = false;
        }
        self.synchroniser_analyse_moteur();
    }

    fn reprendre(&mut self, dormi: f32) {
        self.dt_en_attente = (self.dt_en_attente + dormi).min(0.1);
    }

    fn presse_papiers(&mut self, pp: Box<dyn PressePapiers>) {
        self.presse_papiers = Some(pp);
    }

    fn gpu_reconstruit(&mut self, toile: &mut Toile) {
        // Ré-enregistre les polices embarquées sur la nouvelle toile GPU
        enregistrer_polices(toile);

        // Oublie tous les handles GPU issus de l'ancien appareil sans toucher à l'audio,
        // à la playlist ni à la disposition des panneaux.
        self.texture_pochette = None;
        self.texture_pochette_carree = None;
        self.boucle_video_dernier_idx = None;
        self.textures_papier = None;
        self.clef_texture_papier = None;
        self.textures_metal = None;
        self.clef_texture_metal = None;
        self.banque_media_theme.oublier_gpu();
        self.banque_media_deco.oublier_gpu();
        self.banque_media_visu.oublier_gpu();
        self.banque_media_fx.oublier_gpu();
        self.visu_mere.oublier_gpu();
        self.visu_fille.oublier_gpu();

        // Recrée immédiatement les textures de pochette depuis le tampon CPU en mémoire
        if self.a_pochette_courante {
            if let Some((ref rgba_c, l, h)) = self.pochette_rgba_carre {
                let tex_c = toile.creer_texture(l, h, FormatTexture::Couleur, false);
                toile.ecrire_texture(tex_c, [0, 0, l, h], rgba_c);
                self.texture_pochette_carree = Some(tex_c);

                let disque_rgba = appliquer_masque_disque_cd(rgba_c, l, h);
                let tex_d = toile.creer_texture(l, h, FormatTexture::Couleur, false);
                toile.ecrire_texture(tex_d, [0, 0, l, h], &disque_rgba);
                self.texture_pochette = Some(tex_d);
            } else {
                self.a_pochette_courante = false;
                self.pochette_chemin = None;
                self.synchroniser_pochette(toile);
            }
        } else if self.demo {
            self.synchroniser_pochette(toile);
        }

        // Recrée les textures de thème actives et les banques de médias v3
        let _ = self.synchroniser_textures_papier(toile);
        let _ = self.synchroniser_textures_metal(toile);
        self.synchroniser_medias_paquets(toile);
    }

    fn arbre_acces(&mut self, taille: Taille) -> hote::accesskit::TreeUpdate {
        let etat = self.moteur.etat();
        let (titre, artiste, _album, _infos, etat_lect, pos_sec, duree_sec, _backend) =
            self.donnees_transport_courantes(&etat);
        let ctx = ContexteAcces {
            taille,
            titre: &titre,
            artiste: &artiste,
            etat: etat_lect,
            position_sec: pos_sec,
            duree_sec,
            volume: self.reglages.volume,
            muet: etat.muet,
            aleatoire: self.playlist.aleatoire,
            repetition: self.playlist.repetition,
            mode_leger: self.reglages.mode_leger,
            filtre: &self.playlist_ui.filtre,
            filtre_actif: self.playlist_ui.filtre_actif,
            selection_playlist: self.playlist_ui.selection,
            playlist: &self.playlist,
            geo_transport: &self.geo_transport,
            geo_leger: &self.geo_leger,
            geo_playlist: &self.geo_playlist,
            focus: self.focus_acces,
        };
        acces::construire_arbre(&ctx)
    }

    fn action_acces(&mut self, demande: hote::accesskit::ActionRequest) {
        use hote::accesskit::{Action, ActionData};

        match demande.action {
            Action::Focus => {
                self.focus_acces = Some(demande.target_node);
                if demande.target_node == ID_RECHERCHE {
                    if self.reglages.panneaux.playlist == EtatPanneau::Masque {
                        self.reglages.panneaux.playlist = EtatPanneau::Ancre;
                    }
                    self.playlist_ui.filtre_actif = true;
                } else {
                    self.playlist_ui.filtre_actif = false;
                    if let Some(idx) = acces::index_piste_depuis_id(demande.target_node) {
                        if idx < self.playlist.len() {
                            self.playlist_ui.selection = Some(idx);
                        }
                    }
                }
            }
            Action::Click => {
                self.focus_acces = Some(demande.target_node);
                match demande.target_node {
                    ID_BTN_PLAY_PAUSE => self.executer_action_raccourci(ActionRaccourci::PlayPause),
                    ID_BTN_PRECEDENT => self.executer_action_raccourci(ActionRaccourci::Precedent),
                    ID_BTN_STOP => self.executer_action_raccourci(ActionRaccourci::Stop),
                    ID_BTN_SUIVANT => self.executer_action_raccourci(ActionRaccourci::Suivant),
                    ID_BTN_ALEATOIRE => self.executer_action_raccourci(ActionRaccourci::Aleatoire),
                    ID_BTN_REPETITION => self.executer_action_raccourci(ActionRaccourci::Repetition),
                    ID_RECHERCHE => {
                        if self.reglages.panneaux.playlist == EtatPanneau::Masque {
                            self.reglages.panneaux.playlist = EtatPanneau::Ancre;
                        }
                        self.playlist_ui.filtre_actif = true;
                    }
                    id => {
                        if let Some(idx) = acces::index_piste_depuis_id(id) {
                            if idx < self.playlist.len() {
                                self.playlist_ui.selection = Some(idx);
                                self.jouer_index(idx);
                            }
                        }
                    }
                }
            }
            Action::Increment => match demande.target_node {
                ID_VOLUME => self.executer_action_raccourci(ActionRaccourci::VolumePlus),
                ID_POSITION => self.executer_action_raccourci(ActionRaccourci::Avancer5s),
                _ => {}
            },
            Action::Decrement => match demande.target_node {
                ID_VOLUME => self.executer_action_raccourci(ActionRaccourci::VolumeMoins),
                ID_POSITION => self.executer_action_raccourci(ActionRaccourci::Reculer5s),
                _ => {}
            },
            Action::SetValue => match demande.target_node {
                ID_VOLUME => {
                    if let Some(ActionData::NumericValue(v)) = demande.data {
                        self.reglages.volume = ((v as f32) / 100.0).clamp(0.0, 1.0);
                        self.moteur.regler_volume(self.reglages.volume);
                    }
                }
                ID_POSITION => {
                    if let Some(ActionData::NumericValue(v)) = demande.data {
                        self.moteur.aller_a(v.max(0.0));
                    }
                }
                ID_RECHERCHE => {
                    if let Some(ActionData::Value(val)) = demande.data {
                        self.playlist_ui.filtre = val.into_string();
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn reveil(&mut self, r: Reveil) {
        self.reveil = Some(r.clone());
        if !self.services_demarre && !self.sans_services {
            self.services_demarre = true;
            let fn_reveil: Arc<dyn Fn() + Send + Sync> = Arc::new(move || r.reveiller());
            if let Some(tx_ipc) = self.tx_ipc_srv.take() {
                ipc::demarrer_serveur(tx_ipc, Arc::clone(&fn_reveil));
            }
            if let Some(tx_mpris) = self.tx_mpris_srv.take() {
                mpris::demarrer_mpris(Arc::clone(&self.etat_mpris), tx_mpris, Arc::clone(&fn_reveil));
            }
            self.midi = ServiceMidi::demarrer(true, Some(fn_reveil));
        }
    }

    fn curseur(&self) -> Curseur {
        let Some([x, y]) = self.survol else {
            return Curseur::Defaut;
        };
        if self.glisser == Some(GlisserActif::SeparateurColonnes) {
            return Curseur::RedimH;
        }
        if self.glisser.is_some() || self.disque.saisi {
            return Curseur::Saisie;
        }
        if let Some(bord) = self.bord_redimensionnement(x, y) {
            return match bord {
                Bord::Haut | Bord::Bas => Curseur::RedimV,
                Bord::Gauche | Bord::Droite => Curseur::RedimH,
                Bord::HautGauche | Bord::BasDroite => Curseur::RedimDiagonale,
                Bord::HautDroite | Bord::BasGauche => Curseur::RedimContreDiagonale,
            };
        }
        if !self.a_modale_ouverte()
            && self.geo_entetes.separateur_colonnes.l > 0.0
            && self.geo_entetes.separateur_colonnes.contient(x, y)
        {
            return Curseur::RedimH;
        }
        if !self.a_modale_ouverte() {
            for p in &self.geo_entetes.panneaux {
                if p.zone_detacher.contient(x, y) || p.zone_masquer.contient(x, y) {
                    return Curseur::Main;
                }
                if p.zone_entete.contient(x, y) {
                    return Curseur::Saisir;
                }
            }
        }
        if self.reglages.panneaux.parametres != EtatPanneau::Masque
            && self.geo_entete_params.contient(x, y)
            && !self.geo_entetes.par_mas.contient(x, y)
        {
            return Curseur::Saisir;
        }
        if self.geo_transport.contient_disque(x, y) || self.geo_leger.disque.contient(x, y) {
            return Curseur::Saisir;
        }
        if self.geo_playlist.champ_filtre.contient(x, y) {
            return Curseur::Texte;
        }
        let interactifs = [
            self.geo_haut.menu_app,
            self.geo_haut.visu,
            self.geo_haut.fx,
            self.geo_haut.playlist,
            self.geo_haut.params,
            self.geo_haut.leger,
            self.geo_haut.reduire,
            self.geo_haut.agrandir,
            self.geo_haut.fermer,
            self.geo_transport.zone_titre,
            self.geo_transport.precedent,
            self.geo_transport.zone_minutage,
            self.geo_transport.lecture,
            self.geo_transport.stop,
            self.geo_transport.suivant,
            self.geo_transport.aleatoire,
            self.geo_transport.repetition,
            self.geo_transport.muet,
            self.geo_transport.barre_volume,
            self.geo_transport.barre_balance,
            self.geo_transport.forme_onde,
            self.geo_transport.bouton_tags,
            self.geo_transport.bouton_ouvrir,
            self.geo_leger.precedent,
            self.geo_leger.zone_titre,
            self.geo_leger.lecture,
            self.geo_leger.stop,
            self.geo_leger.suivant,
            self.geo_leger.barre_prog,
            self.geo_leger.barre_volume,
            self.geo_leger.bouton_complet,
        ];
        if interactifs.iter().any(|z| z.contient(x, y)) {
            return Curseur::Main;
        }
        Curseur::Defaut
    }

    fn image(&mut self, toile: &mut Toile, image: &mut Image, taille: Taille, dt: f32) -> bool {
        // Clic long (>= 300 ms) sur le bouton Play/Pause → déploie le curseur de vitesse de lecture
        if let Some(debut) = self.appui_play_debut {
            if !self.play_clic_long_declenche && debut.elapsed().as_millis() >= 300 {
                self.play_clic_long_declenche = true;
                self.appui_play_debut = None;
                self.popover_vitesse = true;
            }
        }
        let (etat, dt_eff) = self.avancer_etat_partage(Some(dt));

        let (w, h, d) = (taille.largeur, taille.hauteur, taille.densite);
        self.taille_fenetre = [w, h];
        let ecran_mat = orthographic(0.0, w, h, 0.0, -1.0, 1.0);
        let rep = image.repere(ecran_mat);
        if self.mode_catalogue_themes_seul {
            self.peindre_contenu_fenetre_themes(toile, image, rep, w, h, d, self.survol, true);
            return false;
        }
        if self.mode_catalogue_decos_seul {
            self.peindre_contenu_fenetre_decos(toile, image, rep, w, h, d, self.survol, true);
            return false;
        }
        if self.mode_catalogue_en_ligne_seul {
            self.peindre_contenu_fenetre_en_ligne(toile, image, rep, w, h, d, self.survol, true);
            return self.params_ui.etat_catalogue_en_ligne.est_en_cours()
                || self.params_ui.install_en_cours_chemin.is_some();
        }
        if self.mode_parametres_seul {
            self.image_fille(PanneauId::Parametres.id_fille(), toile, image, taille);
            return false;
        }
        if self.mode_export_seul {
            self.peindre_contenu_fenetre_export(toile, image, rep, w, h, d, self.survol, true);
            return self.export_en_cours();
        }
        if self.mode_apropos_seul {
            self.peindre_contenu_fenetre_apropos(toile, image, rep, w, h, d, self.survol, true);
            return false;
        }
        self.synchroniser_taille_auto(w, h);
        self.synchroniser_pochette(toile);
        self.synchroniser_boucle_video(
            toile,
            dt_eff,
            etat.etat == EtatLecture::EnLecture && self.visible,
            etat.infos.duree_sec,
        );
        let z_ecran_fond = Zone::new(0.0, 0.0, w, h);
        rect(image, rep, z_ecran_fond, self.theme.fond);
        if self.theme.full_theme_actif() {
            peindre_fond_jaquette_full_theme(
                image,
                rep,
                z_ecran_fond,
                if self.a_pochette_courante {
                    self.texture_pochette_carree
                } else {
                    None
                },
                &self.theme,
            );
        }
        let jeu_papier = self.synchroniser_textures_papier(toile);
        if let Some(jeu) = jeu_papier {
            peindre_pate_papier_alpha(
                image,
                rep,
                z_ecran_fond,
                jeu,
                if self.theme.full_theme_actif() { 0.14 } else { 1.0 },
                d,
            );
            // Marges et fond de sous-main de la fenêtre : carton kraft fibreux à grosses vergeures
            let g_marge = if self.theme.full_theme_actif() {
                self.reglages.grain_papier * 0.25
            } else {
                self.reglages.grain_papier
            };
            peindre_relief_papier(
                image,
                rep,
                z_ecran_fond,
                0.0,
                jeu,
                NiveauPapier::Marge,
                g_marge,
                d,
            );
        }
        let jeu_metal = self.synchroniser_textures_metal(toile);
        if let Some(jeu_m) = jeu_metal {
            peindre_fond_alu_alpha(
                image,
                rep,
                z_ecran_fond,
                jeu_m,
                self.theme.mode,
                if self.theme.full_theme_actif() { 0.55 } else { 1.0 },
                d,
            );
        }
        self.synchroniser_medias_paquets(toile);

        let trame = if self.demo || self.dernier_analyse_active {
            self.trame_courante()
        } else {
            TrameAnalyse::default()
        };
        let forme = self.forme_courante().clone();
        let (titre, artiste, album, infos, etat_lect, pos_sec, duree_sec, backend) =
            self.donnees_transport_courantes(&etat);

        // Physique du disque rotatif et des deux bobines de la cassette (mode complet ET léger)
        let en_lecture_visu = etat_lect == EtatLecture::EnLecture || self.demo;
        if let Some(ref medias_th) = self.reglages.theme_perso.as_ref().and_then(|t| t.medias.as_ref()) {
            let z_fond = Zone::new(0.0, 0.0, w, h);
            if let Some(ref f) = medias_th.fond {
                peindre_fond_media(image, rep, z_fond, &self.banque_media_theme, f);
            }
            if let Some(ref c) = medias_th.cadre_9slice {
                peindre_neuf_tranches(image, rep, z_fond, &self.banque_media_theme, c);
            }
            peindre_calques_media(
                image,
                rep,
                z_fond,
                &self.banque_media_theme,
                medias_th,
                PlanCalque::ArrierePlan,
                self.temps_medias,
                en_lecture_visu,
                Some(&trame),
            );
        }
        let prog_courante = if duree_sec > 0.01 {
            (pos_sec / duree_sec) as f32
        } else {
            0.0
        };
        if let Some(v_geste) =
            self.disque
                .avancer_avec_progression(dt_eff, en_lecture_visu, prog_courante)
        {
            self.moteur.regler_vitesse_manuelle(Some(v_geste));
        }

        let options_disque = self.options_disque_courantes();
        let palette_deco = self.reglages.palette_deco_active().cloned();
        let pochette_oled = self.pochette_oled_pixels;
        let donnees = DonneesTransport {
            titre: &titre,
            artiste: &artiste,
            album: &album,
            infos: &infos,
            etat: etat_lect,
            position_sec: pos_sec,
            duree_sec,
            volume: etat.volume,
            balance: etat.balance,
            muet: etat.muet,
            aleatoire: self.playlist.aleatoire,
            repetition: self.playlist.repetition,
            backend: &backend,
            options_disque,
            decoration: self.reglages.decoration_effective(),
            style_cassette: self.reglages.style_cassette,
            style_lecteur_vertical: self.reglages.style_lecteur_vertical,
            style_carte: self.reglages.style_carte,
            palette_deco: palette_deco.as_ref(),
            mode_forme_onde: self.reglages.mode_forme_onde,
            minutage_restant: self.reglages.minutage_restant,
            minutage_millisecondes: self.reglages.minutage_millisecondes,
            vitesse_lecture: self.vitesse_lecture,
            pochette_oled: pochette_oled.as_ref(),
            temps_anim: self.inst_demarrage.elapsed().as_secs_f32(),
            textures_papier: if self.theme.style == StyleTheme::Papier {
                self.textures_papier
            } else {
                None
            },
        };

        // Mode plein écran immersif de la visualisation (double-clic ou menu clic droit)
        if self.visu_plein_ecran {
            let z_ecran = Zone::new(0.0, 0.0, w, h);
            let titre_hud = if artiste.is_empty() {
                titre.clone()
            } else {
                format!("{artiste} — {titre}")
            };
            let par_ouvert = self.reglages.panneaux.parametres != EtatPanneau::Masque;
            let surv_visu = self.survol.is_some() && !self.menu_visu.ouvert && !par_ouvert;
            self.visu_mere.avancer_showcase(
                self.dernier_dt,
                &mut self.reglages.mode_visu,
                &self.reglages.showcase,
                &trame,
                en_lecture_visu,
            );
            self.geo_visu = peindre_module_visu(
                toile,
                image,
                rep,
                &self.theme,
                z_ecran,
                self.reglages.mode_visu,
                self.reglages.palette_visu,
                self.reglages.couleurs_visu_actives(),
                &self.reglages.showcase,
                &trame,
                &mut self.visu_mere,
                Some(&titre_hud),
                true,
                surv_visu,
                d,
                None,
            );
            if let Some(jeu) = jeu_papier {
                peindre_relief_papier(
                    image,
                    rep,
                    z_ecran,
                    0.0,
                    jeu,
                    NiveauPapier::Visu,
                    self.reglages.grain_papier,
                    d,
                );
            }
            self.geo_params = GeometrieParametres::default();
            self.geo_modale_themes = GeometrieModaleThemes::default();
            self.geo_modale_info_theme = GeometrieModaleInfoTheme::default();
            self.geo_boite_params = Zone::default();
            self.geo_entete_params = Zone::default();
            self.geo_entetes.par_mas = Zone::default();
            if par_ouvert {
                self.geo_entetes.par_mas =
                    self.peindre_modale_parametres(toile, image, rep, w, h, d);
            }
            self.geo_menu_visu = if self.menu_visu.ouvert {
                peindre_menu_visu(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ecran,
                    &mut self.menu_visu,
                    self.reglages.mode_visu,
                    self.reglages.palette_visu,
                    &self.reglages.showcase,
                    &self.params_ui.visus_utilisateur,
                    self.reglages.visu_perso.as_ref().map(|v| v.nom.as_str()),
                    true,
                    self.survol,
                    d,
                )
            } else {
                GeometrieMenuVisu::default()
            };
            return false;
        }

        // Mode léger / compact : barre Winamp haute densité
        if self.reglages.mode_leger || h < 110.0 {
            let z_barre = Zone::new(4.0, 4.0, (w - 8.0).max(120.0), (h - 8.0).clamp(46.0, 74.0));
            self.geo_leger = if self.theme.style == StyleTheme::GoldenHifi {
                peindre_barre_legere_golden_hifi(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_barre,
                    &donnees,
                    &trame,
                    jeu_metal.as_ref().and_then(|j| j.sprites.golden.as_ref()),
                    self.survol,
                    d,
                )
            } else {
                peindre_barre_legere(
                    toile,
                    image,
                    rep,
                    ecran_mat,
                    &self.theme,
                    z_barre,
                    &donnees,
                    &self.disque,
                    &trame,
                    self.survol,
                    d,
                )
            };
            if let Some(jeu) = jeu_papier {
                peindre_relief_papier(
                    image,
                    rep,
                    z_barre,
                    0.0,
                    jeu,
                    NiveauPapier::Section,
                    self.reglages.grain_papier,
                    d,
                );
                peindre_grain_ecriture_papier(
                    image,
                    rep,
                    z_barre,
                    jeu,
                    self.reglages.grain_papier,
                    TextureEcriture::EncreImprimerie,
                    d,
                );
            }
            self.geo_transport = GeometrieTransport::default();
            if self.menu_ctx.est_ouvert() {
                let z_ecran = Zone::new(0.0, 0.0, w, h);
                let nom_eq = self.nom_preset_eq_courant(&etat.eq);
                self.geo_menu_ctx = peindre_menu_contextuel(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ecran,
                    &mut self.menu_ctx,
                    self.reglages.glow_disque,
                    self.reglages.decoration_effective(),
                    self.reglages.style_disque,
                    self.reglages.style_cassette,
                    self.reglages.style_lecteur_vertical,
                    self.reglages.style_carte,
                    &self.params_ui.decos_utilisateur,
                    self.reglages.deco_perso.as_ref().map(|d| d.nom.as_str()),
                    self.a_pochette_courante,
                    self.reglages.mode_forme_onde,
                    self.reglages.minutage_restant,
                    self.reglages.minutage_millisecondes,
                    &self.reglages.presets_eq,
                    Some(&nom_eq),
                    self.survol,
                    d,
                );
            }
            return false;
        }

        self.geo_leger = GeometrieLegere::default();
        let t_deco = self.inst_demarrage.elapsed().as_secs_f64();
        let masque_auto = self.decorations.est_masque_auto();
        let deco_visibles = self.decorations.visible_mere(t_deco);
        if !masque_auto {
            // Mode par défaut : la barre supérieure fait partie de la mise en page permanente
            self.peindre_barre_superieure(toile, image, rep, w, d);
            if let Some(jeu) = jeu_papier {
                peindre_relief_papier(
                    image,
                    rep,
                    Zone::new(0.0, 0.0, w, 34.0),
                    0.0,
                    jeu,
                    NiveauPapier::Section,
                    self.reglages.grain_papier,
                    d,
                );
                peindre_grain_ecriture_papier(
                    image,
                    rep,
                    Zone::new(0.0, 0.0, w, 34.0),
                    jeu,
                    self.reglages.grain_papier,
                    TextureEcriture::EncreImprimerie,
                    d,
                );
            }
        } else if !deco_visibles {
            self.geo_haut = Default::default();
        }

        let marge = 12.0;
        let h_pied = 22.0;
        let y0 = if masque_auto { marge } else { 34.0 + marge };
        let h_dispo = (h - y0 - marge - h_pied).max(120.0);
        let w_dispo = (w - 2.0 * marge).max(240.0);

        let par_modale = self.reglages.panneaux.parametres == EtatPanneau::Ancre;
        let (p_gauche, p_droite) = self.reglages.panneaux.ancres_par_zone();
        let est_portrait_ou_etroit =
            w_dispo < 820.0 || (w_dispo < 1000.0 && h_dispo > w_dispo * 0.92);
        let est_colonne_unique =
            est_portrait_ou_etroit || p_gauche.is_empty() || p_droite.is_empty();

        // Survol masqué pour les calques sous une modale ouverte
        let survol_fond = if self.a_modale_ouverte() { None } else { self.survol };

        let mut entetes = EntetesPanneaux {
            mode_colonne_unique: est_colonne_unique,
            ..Default::default()
        };
        self.geo_visu = GeometrieVisu::default();
        self.geo_fx = GeometriePanneauFx::default();
        self.geo_playlist = GeometriePlaylist::default();

        let nb_racks_visibles = if self.reglages.racks_fx.zoom.is_some() {
            1
        } else {
            self.reglages.racks_fx.visibles_dans_panneau().len()
        };

        let repartir_pile = |panneaux: &[PanneauContenu],
                             x: f32,
                             y_deb: f32,
                             l: f32,
                             h_tot: f32|
         -> Vec<(PanneauContenu, Zone)> {
            if panneaux.is_empty() || h_tot < 44.0 || l < 120.0 {
                return Vec::new();
            }
            let n = panneaux.len();
            let espaces = marge * (n.saturating_sub(1) as f32);
            let h_utile = (h_tot - espaces).max(40.0 * (n as f32));
            let poids: Vec<f32> = panneaux
                .iter()
                .map(|p| match p {
                    PanneauContenu::Playlist => 1.15,
                    PanneauContenu::Fx => {
                        if nb_racks_visibles >= 2 {
                            1.35
                        } else {
                            0.95
                        }
                    }
                    PanneauContenu::Visu => 0.90,
                })
                .collect();
            let somme: f32 = poids.iter().sum::<f32>().max(0.01);
            let mut out = Vec::with_capacity(n);
            let mut cy_loc = y_deb;
            let y_fin = y_deb + h_tot;
            for (i, &pc) in panneaux.iter().enumerate() {
                let h_p = if i + 1 == n {
                    (y_fin - cy_loc).max(44.0)
                } else {
                    (h_utile * (poids[i] / somme)).floor().max(56.0)
                };
                out.push((pc, Zone::new(x, cy_loc, l, h_p)));
                cy_loc += h_p + marge;
            }
            out
        };

        let limite_bas = h - h_pied - marge;
        let est_theme_portrait = self.theme.style.est_portrait();
        let a_des_panneaux = !p_gauche.is_empty() || !p_droite.is_empty();
        let portrait_cote_a_cote = est_theme_portrait && a_des_panneaux && w_dispo >= 640.0;

        let h_transport = if est_theme_portrait {
            if !a_des_panneaux || portrait_cote_a_cote {
                h_dispo
            } else {
                (h_dispo * 0.58).clamp(320.0, 520.0).min(h_dispo)
            }
        } else if self.theme.style == StyleTheme::GoldenHifi {
            let cible = if !a_des_panneaux {
                (h_dispo).clamp(220.0, 310.0)
            } else if est_colonne_unique && (p_gauche.len() + p_droite.len()) >= 3 {
                212.0_f32
            } else {
                238.0_f32
            };
            cible.min(h_dispo)
        } else if self.theme.style == StyleTheme::Kinetik {
            let cible = if est_colonne_unique && (p_gauche.len() + p_droite.len()) >= 3 {
                198.0_f32
            } else {
                218.0_f32
            };
            cible.min((h_dispo * 0.38).max(186.0)).min(h_dispo)
        } else if est_colonne_unique && (p_gauche.len() + p_droite.len()) >= 3 {
            168.0_f32.min(h_dispo)
        } else {
            186.0_f32.min(h_dispo)
        };

        let w_gauche = if portrait_cote_a_cote {
            let ratio = self.reglages.panneaux.ratio_colonnes.clamp(0.34, 0.52);
            (w_dispo * ratio).floor().clamp(330.0, 415.0)
        } else if est_theme_portrait || est_colonne_unique {
            w_dispo
        } else {
            let ratio = self.reglages.panneaux.ratio_colonnes.clamp(0.38, 0.78);
            (w_dispo * ratio)
                .floor()
                .max(260.0)
                .min((w_dispo - 180.0 - marge).max(220.0))
        };

        // Bloc Transport + décoration (feuille vélin coupée net en Papier, plaque alu en Hi-Fi)
        let z_transport = Zone::new(marge, y0, w_gauche, h_transport);
        let sprites_hifi = jeu_metal.as_ref().map(|j| &j.sprites);
        if let Some(jeu) = jeu_papier {
            cadre_materiel(image, rep, &self.theme, z_transport, self.theme.surface_haute);
            peindre_relief_papier(
                image,
                rep,
                z_transport,
                0.0,
                jeu,
                NiveauPapier::Page,
                self.reglages.grain_papier,
                d,
            );
        } else if let Some(jeu_m) = jeu_metal {
            if !matches!(
                self.theme.disposition_transport().mode,
                binamp_visuel::DispositionTransport::MarantzCd70
                    | binamp_visuel::DispositionTransport::GoldenHifi
            ) {
                let z_plaque_tr = Zone::new(
                    z_transport.x - 4.0,
                    z_transport.y - 4.0,
                    z_transport.l + 8.0,
                    z_transport.h + 6.0,
                );
                cadre_materiel(image, rep, &self.theme, z_plaque_tr, self.theme.surface);
                peindre_brossage_plaque_hifi(image, rep, &self.theme, z_plaque_tr, jeu_m, d);
            }
        }
        self.geo_transport = peindre_transport(
            toile,
            image,
            rep,
            ecran_mat,
            &self.theme,
            z_transport,
            &donnees,
            &self.disque,
            &forme,
            &trame,
            survol_fond,
            d,
            sprites_hifi,
        );
        // Fin filet séparateur entre commandes et panneaux (uniquement si panneaux empilés dessous)
        if a_des_panneaux && !portrait_cote_a_cote && jeu_papier.is_none() {
            ligne(
                image,
                rep,
                z_transport.x,
                z_transport.bas() + 2.0,
                z_transport.droite(),
                z_transport.bas() + 2.0,
                self.theme.bord,
                1.0,
            );
        }
        // En thème Papier : grain d'encre d'imprimerie par-dessus les textes du Transport
        if let Some(jeu) = jeu_papier {
            peindre_grain_ecriture_papier(
                image,
                rep,
                z_transport,
                jeu,
                self.reglages.grain_papier,
                TextureEcriture::EncreImprimerie,
                d,
            );
        } else if let Some(jeu_m) = jeu_metal {
            if self.theme.style == StyleTheme::Hifi {
                peindre_finition_plaque_hifi(
                    image,
                    rep,
                    &self.theme,
                    Zone::new(z_transport.x - 4.0, z_transport.y - 4.0, z_transport.l + 8.0, z_transport.h + 6.0),
                    jeu_m,
                    false,
                    d,
                );
            }
        }

        let cy = z_transport.bas() + marge + 2.0;
        let reste_sous_transport = (limite_bas - cy).max(0.0);

        if portrait_cote_a_cote {
            // Mode portrait Nothing OS avec vues ancrées : corps portrait fixe à gauche,
            // tous les panneaux actifs empilés proprement dans la colonne de droite.
            let mut pile = p_gauche;
            pile.extend(p_droite);
            let x_droite = marge + w_gauche + marge;
            let w_droite = (w - x_droite - marge).max(200.0);
            for (pc, z_pan) in
                repartir_pile(&pile, x_droite, y0, w_droite, (limite_bas - y0).max(90.0))
            {
                let r = self.peindre_panneau_contenu(
                    toile,
                    image,
                    rep,
                    pc,
                    z_pan,
                    &etat,
                    &trame,
                    en_lecture_visu,
                    survol_fond,
                    d,
                );
                entetes.panneaux.push(r);
            }
            let z_sep = Zone::new(
                marge + w_gauche - 2.0,
                y0,
                marge + 4.0,
                (limite_bas - y0).max(40.0),
            );
            entetes.separateur_colonnes = z_sep;
        } else if est_colonne_unique {
            // Mode adaptatif 1 colonne (portrait, fenêtre étroite, ou une seule colonne active) :
            // aucun vide sous les contrôles, tous les panneaux actifs occupent 100 % de la largeur.
            let mut pile = p_gauche;
            pile.extend(p_droite);
            for (pc, z_pan) in repartir_pile(&pile, marge, cy, w_dispo, reste_sous_transport) {
                let r = self.peindre_panneau_contenu(
                    toile,
                    image,
                    rep,
                    pc,
                    z_pan,
                    &etat,
                    &trame,
                    en_lecture_visu,
                    survol_fond,
                    d,
                );
                entetes.panneaux.push(r);
            }
        } else {
            // Mode 2 colonnes (paysage avec au moins 1 panneau sous les contrôles et 1 à droite)
            for (pc, z_pan) in repartir_pile(&p_gauche, marge, cy, w_gauche, reste_sous_transport) {
                let r = self.peindre_panneau_contenu(
                    toile,
                    image,
                    rep,
                    pc,
                    z_pan,
                    &etat,
                    &trame,
                    en_lecture_visu,
                    survol_fond,
                    d,
                );
                entetes.panneaux.push(r);
            }

            let x_droite = marge + w_gauche + marge;
            let w_droite = (w - x_droite - marge).max(160.0);
            for (pc, z_pan) in
                repartir_pile(&p_droite, x_droite, y0, w_droite, (limite_bas - y0).max(90.0))
            {
                let r = self.peindre_panneau_contenu(
                    toile,
                    image,
                    rep,
                    pc,
                    z_pan,
                    &etat,
                    &trame,
                    en_lecture_visu,
                    survol_fond,
                    d,
                );
                entetes.panneaux.push(r);
            }

            let z_sep = Zone::new(
                marge + w_gauche - 2.0,
                y0,
                marge + 4.0,
                (limite_bas - y0).max(40.0),
            );
            entetes.separateur_colonnes = z_sep;
            let sep_actif = self.glisser == Some(GlisserActif::SeparateurColonnes)
                || survol_fond.is_some_and(|[px, py]| z_sep.contient(px, py));
            if sep_actif {
                let x_ligne = marge + w_gauche + marge * 0.5;
                ligne(
                    image,
                    rep,
                    x_ligne,
                    y0 + 8.0,
                    x_ligne,
                    limite_bas - 8.0,
                    self.theme.accent,
                    2.0,
                );
            }
        }

        // Longues bandes ergonomiques micro-perforées fines sur les rebords latéraux (fondu aux bouts)
        if h >= 320.0 {
            let cy_bord = (y0 + limite_bas) * 0.5;
            let h_bord = ((limite_bas - y0) * 0.42).clamp(96.0, 210.0);
            grip_perfore(
                image,
                rep,
                &self.theme,
                Zone::new(2.0, cy_bord - h_bord * 0.5, 8.0, h_bord),
                1,
                56,
                false,
            );
            grip_perfore(
                image,
                rep,
                &self.theme,
                Zone::new(w - 10.0, cy_bord - h_bord * 0.5, 8.0, h_bord),
                1,
                56,
                false,
            );
        }

        // Barre d'état technique discrète en bas de fenêtre
        let z_pied = Zone::new(0.0, h - h_pied, w, h_pied);
        rect(image, rep, z_pied, self.theme.surface);
        ligne(image, rep, 0.0, z_pied.y, w, z_pied.y, self.theme.bord, 1.0);
        if !fenetre_decoree() {
            poignet_redim_perfore(image, rep, &self.theme, [w - 4.0, h - 4.0]);
        }
        let aide_support = match self.reglages.decoration_effective() {
            TypeDecoration::CartePerforee => "CARTE PERFORÉE EN ACCORDÉON",
            TypeDecoration::Cassette => "BOBINES GLISSER/RETENIR",
            TypeDecoration::Disque | TypeDecoration::LecteurVertical => "DISQUE GLISSER/RETENIR",
            TypeDecoration::ImageFixe | TypeDecoration::FullTheme | TypeDecoration::Aucune => {
                "CLIC DROIT DÉCORATION"
            }
        };
        let msg_gauche = if self.disque.saisi {
            format!("LECTURE MANUELLE : {:+.2}×", self.disque.vitesse_courante)
        } else if let Some((ref m, t)) = self.message_statut {
            if t.elapsed().as_secs_f32() < 4.0 {
                m.clone()
            } else {
                if self.reglages.decorations.masquer_par_defaut {
                    format!(
                        "SORTIE : {}  ·  {} XRUN  ·  ESPACE LECTURE  ·  {} BARRE  ·  {aide_support}",
                        if backend.is_empty() { "PIPEWIRE RT" } else { &backend },
                        etat.underflows,
                        self.reglages.decorations.resume_pied()
                    )
                } else {
                    format!(
                        "SORTIE : {}  ·  {} XRUN  ·  ESPACE LECTURE  ·  {aide_support}",
                        if backend.is_empty() { "PIPEWIRE RT" } else { &backend },
                        etat.underflows
                    )
                }
            }
        } else if self.reglages.decorations.masquer_par_defaut {
            format!(
                "SORTIE : {}  ·  {} XRUN  ·  ESPACE LECTURE  ·  {} BARRE  ·  {aide_support}",
                if backend.is_empty() { "PIPEWIRE RT" } else { &backend },
                etat.underflows,
                self.reglages.decorations.resume_pied()
            )
        } else {
            format!(
                "SORTIE : {}  ·  {} XRUN  ·  ESPACE LECTURE  ·  {aide_support}",
                if backend.is_empty() { "PIPEWIRE RT" } else { &backend },
                etat.underflows
            )
        };
        let max_chars_pied = ((w - 30.0) / 5.4).floor().max(24.0) as usize;
        let msg_pied_aff = binamp_visuel::tronquer(&msg_gauche, max_chars_pied);
        texte(
            toile,
            image,
            rep,
            &msg_pied_aff,
            &self.theme.police_mono,
            8.5,
            500.0,
            10.0,
            z_pied.y + 5.5,
            self.theme.texte_discret,
            d,
        );
        if let Some(jeu) = jeu_papier {
            peindre_relief_papier(
                image,
                rep,
                z_pied,
                0.0,
                jeu,
                NiveauPapier::Section,
                self.reglages.grain_papier,
                d,
            );
            peindre_grain_ecriture_papier(
                image,
                rep,
                z_pied,
                jeu,
                self.reglages.grain_papier,
                TextureEcriture::EncreImprimerie,
                d,
            );
        }

        // ——— Calques supérieurs : Modales avec légère ombre portée ———
        self.geo_params = GeometrieParametres::default();
        self.geo_modale_themes = GeometrieModaleThemes::default();
        self.geo_modale_info_theme = GeometrieModaleInfoTheme::default();
        self.geo_boite_params = Zone::default();
        self.geo_entete_params = Zone::default();
        self.geo_tags = GeometrieModaleTags::default();
        self.geo_export = GeometrieModaleExport::default();
        self.geo_aide = (Zone::default(), Zone::default());

        let z_ecran = Zone::new(0.0, 0.0, w, h);

        if par_modale {
            entetes.par_mas = self.peindre_modale_parametres(toile, image, rep, w, h, d);
        }

        if self.modale_tags.ouverte {
            self.geo_tags = peindre_modale_tags(
                toile,
                image,
                rep,
                &self.theme,
                z_ecran,
                &self.modale_tags,
                self.survol,
                d,
            );
        }

        self.geo_menu_visu = if self.menu_visu.ouvert {
            peindre_menu_visu(
                toile,
                image,
                rep,
                &self.theme,
                z_ecran,
                &mut self.menu_visu,
                self.reglages.mode_visu,
                self.reglages.palette_visu,
                &self.reglages.showcase,
                &self.params_ui.visus_utilisateur,
                self.reglages.visu_perso.as_ref().map(|v| v.nom.as_str()),
                false,
                self.survol,
                d,
            )
        } else {
            GeometrieMenuVisu::default()
        };

        if self.survol_depot_fichier {
            let clair = self.theme.mode == ModeTheme::Clair;
            rect(
                image,
                rep,
                z_ecran,
                Couleur([0, 0, 0, if clair { 54 } else { 112 }]),
            );
            let cadre_dep = z_ecran.retrait(10.0);
            cadre(
                image,
                rep,
                cadre_dep,
                Couleur([0, 0, 0, 0]),
                self.theme.accent,
                2.5,
            );
            let bw = 380.0_f32.min((w - 40.0).max(200.0));
            let bh = 52.0;
            let zb = Zone::new((w - bw) * 0.5, (h - bh) * 0.5, bw, bh);
            ombre_portee_theme(image, rep, &self.theme, zb);
            cadre_theme(
                image,
                rep,
                &self.theme,
                zb,
                self.theme.surface,
                self.theme.accent,
                1.5,
                self.theme.rayon_panneau,
            );
            texte_centre(
                toile,
                image,
                rep,
                "[ DÉPOSER FICHIERS AUDIO · VIDÉO · DOSSIER · PLAYLIST ]",
                &self.theme.police_mono,
                10.0,
                700.0,
                zb,
                self.theme.texte,
                d,
            );
        }

        let nom_eq_actif = self.nom_preset_eq_courant(&self.reglages.eq);
        self.geo_menu_ctx = if self.menu_ctx.est_ouvert() {
            peindre_menu_contextuel(
                toile,
                image,
                rep,
                &self.theme,
                z_ecran,
                &mut self.menu_ctx,
                self.reglages.glow_disque,
                self.reglages.decoration_effective(),
                self.reglages.style_disque,
                self.reglages.style_cassette,
                self.reglages.style_lecteur_vertical,
                self.reglages.style_carte,
                &self.params_ui.decos_utilisateur,
                self.reglages.deco_perso.as_ref().map(|d| d.nom.as_str()),
                self.a_pochette_courante,
                self.reglages.mode_forme_onde,
                self.reglages.minutage_restant,
                self.reglages.minutage_millisecondes,
                &self.reglages.presets_eq,
                Some(&nom_eq_actif),
                self.survol,
                d,
            )
        } else {
            GeometrieMenuContextuel::default()
        };

        self.geo_vitesse = if self.popover_vitesse && !self.reglages.mode_leger && !self.visu_plein_ecran {
            peindre_popover_vitesse(
                toile,
                image,
                rep,
                &self.theme,
                z_ecran,
                self.geo_transport.lecture,
                self.vitesse_lecture,
                self.survol,
                d,
            )
        } else {
            GeometriePopoverVitesse::default()
        };

        // Aperçu d'ancrage / détachement lors d'un glisser-déposer d'en-tête ou d'onglet de panneau
        self.geo_entetes = entetes;
        if let Some(GlisserActif::PanneauDock { id, actif: true, .. }) = self.glisser {
            if let Some([sx, sy]) = self.survol {
                let cible = self.calculer_cible_dock(id, sx, sy);
                let [ar, ag, ab, _] = self.theme.accent.0;
                let voile = Couleur([ar, ag, ab, 40]);
                match cible {
                    CibleDock::Detacher => {
                        cadre(
                            image,
                            rep,
                            z_ecran.retrait(6.0),
                            Couleur([0, 0, 0, 0]),
                            self.theme.accent,
                            2.5,
                        );
                        let bw = 340.0_f32.min((w - 32.0).max(200.0));
                        let bh = 36.0;
                        let zb = Zone::new(
                            (sx - bw * 0.5).clamp(16.0, (w - bw - 16.0).max(16.0)),
                            (sy - bh - 12.0).clamp(42.0, (h - bh - 28.0).max(42.0)),
                            bw,
                            bh,
                        );
                        ombre_portee_theme(image, rep, &self.theme, zb);
                        cadre_theme(
                            image,
                            rep,
                            &self.theme,
                            zb,
                            self.theme.surface,
                            self.theme.accent,
                            1.5,
                            self.theme.rayon_bouton,
                        );
                        texte_centre(
                            toile,
                            image,
                            rep,
                            &format!("↗ DÉTACHER {} EN FENÊTRE SÉPARÉE", id.nom().to_ascii_uppercase()),
                            &self.theme.police_mono,
                            9.5,
                            700.0,
                            zb,
                            self.theme.texte,
                            d,
                        );
                    }
                    CibleDock::Ancrer { apercu, libelle, .. } => {
                        rect_theme(image, rep, &self.theme, apercu, voile, self.theme.rayon_panneau);
                        cadre_theme(
                            image,
                            rep,
                            &self.theme,
                            apercu,
                            Couleur([0, 0, 0, 0]),
                            self.theme.accent,
                            2.0,
                            self.theme.rayon_panneau,
                        );
                        let bw = (apercu.l - 24.0).clamp(160.0, 320.0);
                        let bh = 30.0;
                        let zb = Zone::new(
                            apercu.x + (apercu.l - bw) * 0.5,
                            apercu.y + (apercu.h - bh) * 0.5,
                            bw,
                            bh,
                        );
                        cadre_theme(
                            image,
                            rep,
                            &self.theme,
                            zb,
                            self.theme.surface,
                            self.theme.accent,
                            1.2,
                            self.theme.rayon_bouton,
                        );
                        texte_centre(
                            toile,
                            image,
                            rep,
                            libelle,
                            &self.theme.police_mono,
                            9.0,
                            700.0,
                            zb,
                            self.theme.texte,
                            d,
                        );
                    }
                    CibleDock::AncrerRelatif {
                        cible: c_pan,
                        au_dessus,
                        apercu,
                    } => {
                        rect_theme(image, rep, &self.theme, apercu, voile, self.theme.rayon_panneau);
                        cadre_theme(
                            image,
                            rep,
                            &self.theme,
                            apercu,
                            Couleur([0, 0, 0, 0]),
                            self.theme.accent,
                            2.0,
                            self.theme.rayon_panneau,
                        );
                        let lib = format!(
                            "{} {}",
                            if au_dessus { "↑ AU-DESSUS DE" } else { "↓ SOUS" },
                            c_pan.nom().to_ascii_uppercase()
                        );
                        let bw = (apercu.l - 24.0).clamp(150.0, 280.0);
                        let bh = 28.0;
                        let zb = Zone::new(
                            apercu.x + (apercu.l - bw) * 0.5,
                            apercu.y + (apercu.h - bh) * 0.5,
                            bw,
                            bh,
                        );
                        cadre_theme(
                            image,
                            rep,
                            &self.theme,
                            zb,
                            self.theme.surface,
                            self.theme.accent,
                            1.2,
                            self.theme.rayon_bouton,
                        );
                        texte_centre(
                            toile,
                            image,
                            rep,
                            &lib,
                            &self.theme.police_mono,
                            9.0,
                            700.0,
                            zb,
                            self.theme.texte,
                            d,
                        );
                    }
                }
            }
        }

        // Calques avant-plan d'un thème paquet ZIP v3 (personnage/mascotte/logo illustré ou animé)
        if let Some(ref medias_th) = self.reglages.theme_perso.as_ref().and_then(|t| t.medias.as_ref()) {
            peindre_calques_media(
                image,
                rep,
                z_ecran,
                &self.banque_media_theme,
                medias_th,
                PlanCalque::AvantPlan,
                self.temps_medias,
                en_lecture_visu,
                Some(&trame),
            );
        }

        // Lumière chaude théâtrale Timplanning posée par-dessus toute la page en thème Papier
        if jeu_papier.is_some() {
            peindre_lumiere_papier(
                image,
                rep,
                z_ecran,
                self.theme.mode,
                self.reglages.grain_papier,
            );
        }

        // En mode masqué : barre de décorations en surimpression (Alt, AltGr et/ou survol du haut)
        if masque_auto && deco_visibles {
            rect(
                image,
                rep,
                Zone::new(0.0, 34.0, w, 6.0),
                Couleur([0, 0, 0, 95]),
            );
            self.peindre_barre_superieure(toile, image, rep, w, d);
            if let Some(jeu) = jeu_papier {
                peindre_relief_papier(
                    image,
                    rep,
                    Zone::new(0.0, 0.0, w, 34.0),
                    0.0,
                    jeu,
                    NiveauPapier::Section,
                    self.reglages.grain_papier,
                    d,
                );
                peindre_grain_ecriture_papier(
                    image,
                    rep,
                    Zone::new(0.0, 0.0, w, 34.0),
                    jeu,
                    self.reglages.grain_papier,
                    TextureEcriture::EncreImprimerie,
                    d,
                );
            }
        }

        // Cadence stricte et unifiée via `prochaine_image()` (respecte le budget graphique et évite toute famine entre fenêtres)
        let _ = (self.accum_dt_visu, en_lecture_visu, t_deco);
        false
    }

    fn prochaine_image(&self) -> Option<f32> {
        if !self.visible {
            return None;
        }
        let ips_max = self.reglages.budget.ips_cible();
        let t_deco = self.inst_demarrage.elapsed().as_secs_f64();
        if self.decorations.en_attente(t_deco) {
            return Some(1.0 / 30.0);
        }
        if self.anim_faders_eq.is_some() {
            return Some(1.0 / ips_max.max(60.0));
        }
        if self.export_en_cours()
            || self.etat_maj_courant().est_occupe()
            || self.appui_play_debut.is_some()
        {
            return Some(1.0 / 30.0);
        }
        let en_lecture = self.demo || self.moteur.est_en_lecture();
        let disque_actif = self.disque.saisi || self.disque.vitesse_courante.abs() > 0.005;
        if !en_lecture && !disque_actif {
            if self.visu_ambiance_active() || self.medias_paquets_animes_continus() {
                return Some(1.0 / ips_max.min(60.0));
            }
            if self.theme.style == StyleTheme::Kinetik {
                return Some(1.0 / ips_max.min(30.0));
            }
            return None;
        }
        let comp_visible_actif = self.reglages.effets.compresseur.actif
            && (self.reglages.racks_fx.compresseur == AffichageRackFx::Detache
                || (self.reglages.racks_fx.compresseur == AffichageRackFx::Visible
                    && (self.reglages.panneaux.fx == EtatPanneau::Detache
                        || (!self.reglages.mode_leger
                            && !self.visu_plein_ecran
                            && self.reglages.panneaux.fx == EtatPanneau::Ancre))));
        let besoin_haute_cadence = self.visu_visible_courante()
            || self.rack_analyse_visible_courant()
            || comp_visible_actif
            || disque_actif
            || self.theme.style == StyleTheme::Kinetik
            || (!self.reglages.mode_leger && self.reglages.mode_forme_onde != ModeFormeOnde::PisteComplete);
        let ips = if besoin_haute_cadence {
            ips_max
        } else if self.reglages.mode_leger {
            ips_max.min(24.0)
        } else {
            ips_max.min(30.0)
        };
        Some(1.0 / ips)
    }

    fn evenement(&mut self, e: &Evenement) {
        match e {
            Evenement::Pointeur { x, y } => {
                self.survol = Some([*x, *y]);
                self.decorations.maj_survol_mere(Some(*y));
                if let Some(gl) = self.glisser {
                    let etat = self.moteur.etat();
                    let (_, _, _, duree) = self.infos_piste_courante(&etat);
                    match gl {
                        GlisserActif::Disque => {
                            let centre = if self.reglages.mode_leger {
                                self.geo_leger.disque.centre
                            } else {
                                self.geo_transport.centre_bobine(self.disque.bobine_saisie)
                            };
                            let prog = if duree > 0.01 {
                                (etat.position_sec / duree) as f32
                            } else {
                                0.0
                            };
                            let v = self.disque.deplacer_avec_progression(
                                centre,
                                *x,
                                *y,
                                self.dernier_dt,
                                prog,
                            );
                            self.moteur.regler_vitesse_manuelle(Some(v));
                        }
                        GlisserActif::FormeOnde => {
                            if !self.reglages.mode_leger {
                                if let Some(ao) = self.geo_transport.anneau_onde {
                                    if duree > 0.1 {
                                        if let Some(part) = ao.valeur_depuis_point(*x, *y, false) {
                                            self.moteur.aller_a(part as f64 * duree);
                                        }
                                    }
                                    return;
                                }
                            }
                            let zone = if self.reglages.mode_leger {
                                self.geo_leger.barre_prog
                            } else {
                                self.geo_transport.forme_onde
                            };
                            if zone.l > 1.0 && duree > 0.1 {
                                let part = ((*x - zone.x) / zone.l).clamp(0.0, 1.0) as f64;
                                self.moteur.aller_a(part * duree);
                            }
                        }
                        GlisserActif::Volume => {
                            if !self.reglages.mode_leger {
                                if let Some(av) = self.geo_transport.anneau_volume {
                                    if let Some(v) = av.valeur_depuis_point(*x, *y, false) {
                                        self.reglages.volume = v;
                                        self.moteur.regler_volume(v);
                                    }
                                    return;
                                }
                            }
                            let (zone, vertical) = if self.reglages.mode_leger {
                                (self.geo_leger.barre_volume, false)
                            } else {
                                (self.geo_transport.barre_volume, self.geo_transport.volume_vertical)
                            };
                            if vertical && zone.h > 1.0 {
                                let v = (1.0 - (*y - zone.y) / zone.h).clamp(0.0, 1.0);
                                self.reglages.volume = v;
                                self.moteur.regler_volume(v);
                            } else if !vertical && zone.l > 1.0 {
                                let v = ((*x - zone.x) / zone.l).clamp(0.0, 1.0);
                                self.reglages.volume = v;
                                self.moteur.regler_volume(v);
                            }
                        }
                        GlisserActif::VolumeSecondaire => {
                            let zone = self.geo_transport.barre_volume_secondaire;
                            if zone.h > 1.0 {
                                let v = (1.0 - (*y - zone.y) / zone.h).clamp(0.0, 1.0);
                                self.reglages.volume = v;
                                self.moteur.regler_volume(v);
                            }
                        }
                        GlisserActif::VolumeKnob { ancre_y, val_init } => {
                            let v = (val_init + (ancre_y - *y) / 140.0).clamp(0.0, 1.0);
                            self.reglages.volume = v;
                            self.moteur.regler_volume(v);
                        }
                        GlisserActif::Balance => {
                            if let Some(ab) = self.geo_transport.anneau_balance {
                                if let Some(n) = ab.valeur_depuis_point(*x, *y, false) {
                                    let mut b = (n * 2.0 - 1.0).clamp(-1.0, 1.0);
                                    if b.abs() < 0.06 {
                                        b = 0.0;
                                    }
                                    self.reglages.balance = b;
                                    self.moteur.regler_balance(b);
                                }
                                return;
                            }
                            let zone = self.geo_transport.barre_balance;
                            if zone.l > 1.0 {
                                let mut b = (((*x - zone.x) / zone.l) * 2.0 - 1.0).clamp(-1.0, 1.0);
                                if b.abs() < 0.06 {
                                    b = 0.0;
                                }
                                self.reglages.balance = b;
                                self.moteur.regler_balance(b);
                            }
                        }
                        GlisserActif::BalanceKnob { ancre_y, val_init } => {
                            let mut b = (val_init + (ancre_y - *y) / 90.0).clamp(-1.0, 1.0);
                            if b.abs() < 0.06 {
                                b = 0.0;
                            }
                            self.reglages.balance = b;
                            self.moteur.regler_balance(b);
                        }
                        GlisserActif::Vitesse => {
                            let zv = self.geo_vitesse.barre;
                            if zv.l > 1.0 {
                                let v = vitesse_depuis_x(zv, *x);
                                self.regler_vitesse_lecture(v);
                            }
                        }
                        GlisserActif::Budget => {
                            let zb = self.geo_params.barre_budget;
                            if zb.l > 1.0 {
                                let b = budget_depuis_x(zb, *x);
                                if b != self.reglages.budget {
                                    self.reglages.budget = b;
                                    self.rafraichir_theme();
                                }
                            }
                        }
                        GlisserActif::Teinte => {
                            let zt = self.geo_params.barre_teinte;
                            if zt.l > 1.0 {
                                let part = ((*x - zt.x) / zt.l).clamp(0.0, 1.0);
                                self.reglages.appliquer_teinte_libre(part * 360.0);
                                self.rafraichir_theme();
                            }
                        }
                        GlisserActif::Glow => {
                            let zg = self.geo_params.barre_glow;
                            if zg.l > 1.0 {
                                let part = ((*x - zg.x) / zg.l).clamp(0.0, 1.0);
                                self.reglages.glow_accent = part;
                                self.rafraichir_theme();
                            }
                        }
                        GlisserActif::GrainPapier => {
                            let zgp = self.geo_params.barre_grain_papier;
                            if zgp.l > 1.0 {
                                let part = ((*x - zgp.x) / zgp.l).clamp(0.0, 1.0);
                                self.reglages.grain_papier = part;
                                self.rafraichir_theme();
                            }
                        }
                        GlisserActif::Eq(c) => {
                            let n = glisser_egaliseur(&self.geo_fx.eq, &self.reglages.eq, c, *y);
                            self.reglages.nom_preset_eq = None;
                            self.reglages.eq = n.clone();
                            self.moteur.regler_eq(n);
                        }
                        GlisserActif::Effet {
                            curseur,
                            ancre_y,
                            norm_init,
                        } => {
                            let n = glisser_potard_effet(
                                &self.reglages.effets,
                                curseur,
                                norm_init,
                                *y - ancre_y,
                            );
                            self.reglages.effets = n.clone();
                            self.moteur.regler_effets(n);
                        }
                        GlisserActif::ModaleParams {
                            ancre_souris,
                            decalage_init,
                        } => {
                            self.decalage_params = [
                                decalage_init[0] + (*x - ancre_souris[0]),
                                decalage_init[1] + (*y - ancre_souris[1]),
                            ];
                        }
                        GlisserActif::SeparateurColonnes => {
                            let w_dispo = (self.taille_fenetre[0] - 24.0).max(200.0);
                            self.reglages.panneaux.ratio_colonnes =
                                ((*x - 12.0) / w_dispo).clamp(0.38, 0.78);
                        }
                        GlisserActif::PanneauDock {
                            id,
                            depart,
                            depuis_onglet,
                            actif,
                        } => {
                            if !actif && (*x - depart[0]).hypot(*y - depart[1]) > 6.0 {
                                self.glisser = Some(GlisserActif::PanneauDock {
                                    id,
                                    depart,
                                    depuis_onglet,
                                    actif: true,
                                });
                            }
                        }
                    }
                }
            }
            Evenement::Quitte => {
                self.survol = None;
                self.decorations.maj_survol_mere(None);
            }
            Evenement::SurvolFichier(oui) => {
                self.survol_depot_fichier = *oui;
            }
            Evenement::FichierDepose(chemin) => {
                self.survol_depot_fichier = false;
                self.deposer_chemin(chemin.clone());
            }
            Evenement::Relache { bouton: Bouton::Gauche, .. } => {
                if let Some(_debut) = self.appui_play_debut.take() {
                    if !self.play_clic_long_declenche {
                        if self.moteur.etat().piste.is_none() && !self.playlist.est_vide() {
                            self.jouer_index(self.playlist.index_courant.unwrap_or(0));
                        } else {
                            self.moteur.basculer_lecture();
                        }
                    }
                    self.play_clic_long_declenche = false;
                }
                match self.glisser.take() {
                    Some(GlisserActif::Disque) => {
                        self.disque.relacher();
                        self.moteur.regler_vitesse_manuelle(None);
                    }
                    Some(GlisserActif::PanneauDock {
                        id,
                        depuis_onglet,
                        actif,
                        ..
                    }) => {
                        if actif {
                            let [sx, sy] = self.survol.unwrap_or([0.0, 0.0]);
                            let cible = self.calculer_cible_dock(id, sx, sy);
                            self.appliquer_cible_dock(id, cible);
                        } else if depuis_onglet {
                            self.reglages.panneaux.basculer_visibilite(id.vers_id());
                            self.planifier_sauvegarde(false);
                        }
                    }
                    Some(_) => {
                        self.planifier_sauvegarde(false);
                    }
                    None => {}
                }
            }
            Evenement::Contact { id, phase, x, y } => {
                match phase {
                    PhaseContact::Debut => {
                        let cible = if self.reglages.mode_leger {
                            self.geo_leger
                                .disque
                                .contient(*x, *y)
                                .then_some((0_u8, self.geo_leger.disque))
                        } else {
                            self.geo_transport.disque_sous(*x, *y)
                        };
                        if let Some((bob, geo_d)) = cible {
                            self.disque.saisir_bobine(bob, geo_d.centre, *x, *y, Some(*id));
                            self.moteur.regler_vitesse_manuelle(Some(0.0));
                        }
                    }
                    PhaseContact::Mouvement if self.disque.contact_tactile == Some(*id) => {
                        let centre = if self.reglages.mode_leger {
                            self.geo_leger.disque.centre
                        } else {
                            self.geo_transport.centre_bobine(self.disque.bobine_saisie)
                        };
                        let etat = self.moteur.etat();
                        let (_, _, _, duree) = self.infos_piste_courante(&etat);
                        let prog = if duree > 0.01 {
                            (etat.position_sec / duree) as f32
                        } else {
                            0.0
                        };
                        let v = self.disque.deplacer_avec_progression(
                            centre,
                            *x,
                            *y,
                            self.dernier_dt,
                            prog,
                        );
                        self.moteur.regler_vitesse_manuelle(Some(v));
                    }
                    PhaseContact::Fin | PhaseContact::Annule
                        if self.disque.contact_tactile == Some(*id) =>
                    {
                        self.disque.relacher();
                        self.moteur.regler_vitesse_manuelle(None);
                    }
                    _ => {}
                }
            }
            Evenement::Appui {
                x: _,
                y: _,
                bouton:
                    bouton @ (Bouton::Milieu
                    | Bouton::Arriere
                    | Bouton::Avant
                    | Bouton::Special(_)
                    | Bouton::Autre),
            } => {
                if let Some(bs) = BoutonSourisAssign::depuis_hote(*bouton) {
                    if let Some(CibleApprentissage::Action(act)) = self.params_ui.apprentissage {
                        let d = Declencheur::souris(bs, Modificateurs::default());
                        let etiq = d.etiquette();
                        self.reglages.assignations.assigner_action(act, d);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                        return;
                    }
                    if let Some(act) = self
                        .reglages
                        .assignations
                        .trouver_souris(bs, Modificateurs::default())
                    {
                        self.executer_action_raccourci(act);
                    }
                }
            }
            Evenement::Appui { x, y, bouton: Bouton::Droit } => {
                let (x, y) = (*x, *y);
                if let Some(CibleApprentissage::Action(act)) = self.params_ui.apprentissage {
                    let d = Declencheur::souris(BoutonSourisAssign::Droit, Modificateurs::default());
                    let etiq = d.etiquette();
                    self.reglages.assignations.assigner_action(act, d);
                    self.params_ui.apprentissage = None;
                    self.planifier_sauvegarde(false);
                    self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                    return;
                }
                if !self.visu_plein_ecran && self.geo_transport.lecture.contient(x, y) {
                    self.popover_vitesse = !self.popover_vitesse;
                    return;
                }
                if self.reglages.panneaux.parametres != EtatPanneau::Masque
                    && self.geo_boite_params.contient(x, y)
                {
                    return;
                }
                if !self.visu_plein_ecran {
                    for (zo, pc) in [
                        (self.geo_haut.visu, PanneauContenu::Visu),
                        (self.geo_haut.fx, PanneauContenu::Fx),
                        (self.geo_haut.playlist, PanneauContenu::Playlist),
                    ] {
                        if zo.contient(x, y) {
                            let est_detache = self.reglages.panneaux.etat(pc.vers_id())
                                == EtatPanneau::Detache;
                            self.menu_visu.fermer();
                            self.menu_ctx = MenuContextuel::PanneauDock {
                                ancre: [x, y],
                                panneau: pc,
                                est_detache,
                            };
                            return;
                        }
                    }
                    for p in &self.geo_entetes.panneaux {
                        if p.zone_entete.contient(x, y) {
                            self.menu_visu.fermer();
                            self.menu_ctx = MenuContextuel::PanneauDock {
                                ancre: [x, y],
                                panneau: p.id,
                                est_detache: false,
                            };
                            return;
                        }
                    }
                    // Clic droit sur n'importe quelle décoration de platine (Disque, Cassette, Lecteur vertical
                    // ou miniature OLED Hi-Fi), quel que soit le thème actif
                    if self.geo_transport.zone_cassette.contient(x, y)
                        || self.geo_transport.disque.contient(x, y)
                        || self
                            .geo_transport
                            .disque_secondaire
                            .is_some_and(|d| d.contient(x, y))
                        || self.geo_transport.zone_miniature_oled.contient(x, y)
                        || self.geo_leger.disque.contient(x, y)
                    {
                        self.menu_visu.fermer();
                        self.menu_ctx = MenuContextuel::Disque { ancre: [x, y] };
                        return;
                    }
                    if self.geo_transport.forme_onde.contient(x, y)
                        || (self.geo_transport.zone_ecran_oled.contient(x, y)
                            && !self.geo_transport.zone_minutage.contient(x, y))
                    {
                        self.menu_visu.fermer();
                        self.menu_ctx = MenuContextuel::FormeOnde { ancre: [x, y] };
                        return;
                    }
                    if self.geo_transport.zone_minutage.contient(x, y) {
                        self.menu_visu.fermer();
                        self.menu_ctx = MenuContextuel::Minutage { ancre: [x, y] };
                        return;
                    }
                    if let Some(rack_id) = clic_droit_panneau_fx(&self.geo_fx, x, y) {
                        self.menu_visu.fermer();
                        self.menu_ctx.fermer();
                        self.basculer_audio_rack(rack_id);
                        return;
                    }
                    // Clic droit sur toute zone libre du corps (y compris lorsque la décoration est
                    // masquée en « Aucune ») : ouvre directement le menu Décoration pour la gérer/réactiver
                    if self.geo_transport.zone_corps.contient(x, y) {
                        self.menu_visu.fermer();
                        self.menu_ctx = MenuContextuel::Disque { ancre: [x, y] };
                        return;
                    }
                }
                if self.visu_plein_ecran || self.geo_visu.zone_ecran.contient(x, y) {
                    self.menu_ctx.fermer();
                    self.menu_visu.ouvrir(x, y);
                } else {
                    self.menu_visu.fermer();
                    self.menu_ctx.fermer();
                }
            }
            Evenement::Appui { x, y, bouton: Bouton::Gauche } => {
                let (x, y) = (*x, *y);
                self.glisser = None;
                let t_deco = self.inst_demarrage.elapsed().as_secs_f64();
                let surimpression_active =
                    self.decorations.est_masque_auto() && self.decorations.visible_mere(t_deco);

                // Barre de décorations en surimpression (mode masqué uniquement) : prioritaire sur la scène
                if surimpression_active {
                    if self.geo_haut.barre.contient(x, y) {
                        if self.geo_haut.fermer.contient(x, y) {
                            self.quitter = true;
                            return;
                        }
                        if self.geo_haut.reduire.contient(x, y) {
                            self.decorations.cacher();
                            demander_fenetre(DemandeFenetre::Reduire);
                            return;
                        }
                        if self.geo_haut.agrandir.contient(x, y) {
                            self.decorations.cacher();
                            demander_fenetre(DemandeFenetre::Agrandir(!fenetre_agrandie()));
                            return;
                        }
                        if self.geo_haut.menu_app.contient(x, y) {
                            if matches!(self.menu_ctx, MenuContextuel::MenuApp { .. }) {
                                self.menu_ctx.fermer();
                            } else {
                                self.menu_ctx = MenuContextuel::MenuApp {
                                    ancre: [6.0, 36.0],
                                };
                            }
                            return;
                        }
                        if self.geo_haut.leger.contient(x, y) {
                            self.decorations.cacher();
                            self.reglages.mode_leger = true;
                            self.planifier_sauvegarde(false);
                            return;
                        }
                        if self.geo_haut.params.contient(x, y) {
                            self.decorations.cacher();
                            self.reglages.panneaux.basculer_visibilite(PanneauId::Parametres);
                            self.planifier_sauvegarde(false);
                            return;
                        }
                        if self.geo_haut.visu.contient(x, y) {
                            self.glisser = Some(GlisserActif::PanneauDock {
                                id: PanneauContenu::Visu,
                                depart: [x, y],
                                depuis_onglet: true,
                                actif: false,
                            });
                            return;
                        }
                        if self.geo_haut.fx.contient(x, y) {
                            self.glisser = Some(GlisserActif::PanneauDock {
                                id: PanneauContenu::Fx,
                                depart: [x, y],
                                depuis_onglet: true,
                                actif: false,
                            });
                            return;
                        }
                        if self.geo_haut.playlist.contient(x, y) {
                            self.glisser = Some(GlisserActif::PanneauDock {
                                id: PanneauContenu::Playlist,
                                depart: [x, y],
                                depuis_onglet: true,
                                actif: false,
                            });
                            return;
                        }
                        let maintenant = Instant::now();
                        if self
                            .dernier_clic_barre
                            .is_some_and(|t| maintenant.duration_since(t).as_millis() < 360)
                        {
                            self.dernier_clic_barre = None;
                            self.decorations.cacher();
                            demander_fenetre(DemandeFenetre::Agrandir(!fenetre_agrandie()));
                        } else {
                            self.dernier_clic_barre = Some(maintenant);
                            demander_fenetre(DemandeFenetre::Deplacer);
                        }
                        return;
                    } else {
                        self.decorations.clic_dehors();
                    }
                }

                // Redimensionnement par les bords de la fenêtre sans décorations OS (hors boutons de fenêtre)
                if !self.geo_haut.fermer.contient(x, y)
                    && !self.geo_haut.agrandir.contient(x, y)
                    && !self.geo_haut.reduire.contient(x, y)
                {
                    if let Some(bord) = self.bord_redimensionnement(x, y) {
                        demander_fenetre(DemandeFenetre::Redimensionner(bord));
                        return;
                    }
                }

                // Popover curseur de vitesse (priorité haute juste sous les menus contextuels)
                if self.popover_vitesse {
                    let gv = self.geo_vitesse.clone();
                    if gv.bouton_fermer.contient(x, y) || !gv.boite.contient(x, y) {
                        self.popover_vitesse = false;
                        return;
                    }
                    if gv.bouton_raz.contient(x, y) {
                        self.regler_vitesse_lecture(1.0);
                        return;
                    }
                    if gv.barre.contient(x, y) {
                        let v = vitesse_depuis_x(gv.barre, x);
                        self.regler_vitesse_lecture(v);
                        self.glisser = Some(GlisserActif::Vitesse);
                        return;
                    }
                    for (zp, v) in gv.presets {
                        if zp.contient(x, y) {
                            self.regler_vitesse_lecture(v);
                            return;
                        }
                    }
                    return;
                }

                // Menus contextuels (Disque, Forme d'onde, Minutage, Presets EQ) : priorité maximale
                if self.menu_ctx.est_ouvert() {
                    let geo_c = self.geo_menu_ctx.clone();
                    let act = clic_menu_contextuel(&geo_c, &self.menu_ctx, x, y);
                    self.appliquer_action_menu_contextuel(act, false);
                    return;
                }

                // Menu contextuel Visualisation : priorité maximale sur tous les autres calques
                if self.menu_visu.ouvert {
                    let geo_m = self.geo_menu_visu.clone();
                    let act = clic_menu_visu(&geo_m, x, y);
                    self.appliquer_action_menu_visu(act, false);
                    return;
                }

                // Fiche locale « Info auteur & métadonnées » d'un thème (au-dessus de Paramètres)
                if self.params_ui.info_theme_ouvert.is_some() {
                    let geo_it = self.geo_modale_info_theme.clone();
                    self.traiter_clic_modale_info_theme(&geo_it, x, y, false);
                    return;
                }

                // Modale Paramètres flottante et déplaçable (active en mode normal ET en plein écran)
                if self.reglages.panneaux.parametres != EtatPanneau::Masque {
                    if self.geo_entetes.par_mas.contient(x, y)
                        || !self.geo_boite_params.contient(x, y)
                    {
                        self.reglages.panneaux.definir(PanneauId::Parametres, EtatPanneau::Masque);
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if self.geo_entete_params.contient(x, y) {
                        self.glisser = Some(GlisserActif::ModaleParams {
                            ancre_souris: [x, y],
                            decalage_init: self.decalage_params,
                        });
                        return;
                    }
                    let geo_par = self.geo_params.clone();
                    if self.traiter_clic_parametres(&geo_par, x, y) {
                        if geo_par.barre_budget.contient(x, y) {
                            self.glisser = Some(GlisserActif::Budget);
                        } else if geo_par.barre_teinte.contient(x, y) {
                            self.glisser = Some(GlisserActif::Teinte);
                        } else if geo_par.barre_glow.contient(x, y) {
                            self.glisser = Some(GlisserActif::Glow);
                        } else if geo_par.barre_grain_papier.contient(x, y) {
                            self.glisser = Some(GlisserActif::GrainPapier);
                        }
                    }
                    return;
                }

                // Plein écran immersif : double-clic pour quitter
                if self.visu_plein_ecran {
                    let maintenant = Instant::now();
                    let double_clic = self
                        .dernier_clic_visu
                        .is_some_and(|t| maintenant.duration_since(t).as_millis() < 380);
                    self.dernier_clic_visu = Some(maintenant);
                    if double_clic {
                        self.dernier_clic_visu = None;
                        self.basculer_plein_ecran_visu();
                    }
                    return;
                }

                // Mode léger
                if self.reglages.mode_leger {
                    if self.geo_leger.disque.contient(x, y) {
                        self.disque.saisir(self.geo_leger.disque.centre, x, y, None);
                        self.moteur.regler_vitesse_manuelle(Some(0.0));
                        self.glisser = Some(GlisserActif::Disque);
                        return;
                    }
                    if self.geo_leger.precedent.contient(x, y) {
                        self.piste_precedente();
                        return;
                    }
                    if self.geo_leger.lecture.contient(x, y) {
                        if self.moteur.etat().piste.is_none() && !self.playlist.est_vide() {
                            self.jouer_index(self.playlist.index_courant.unwrap_or(0));
                        } else {
                            self.moteur.basculer_lecture();
                        }
                        return;
                    }
                    if self.geo_leger.stop.contient(x, y) {
                        self.moteur.stop();
                        return;
                    }
                    if self.geo_leger.suivant.contient(x, y) {
                        self.piste_suivante(false);
                        return;
                    }
                    if self.geo_leger.zone_titre.contient(x, y) {
                        self.reglages.mode_leger = false;
                        self.planifier_sauvegarde(false);
                        self.ouvrir_modale_tags_courante();
                        return;
                    }
                    if self.geo_leger.bouton_complet.contient(x, y) {
                        self.reglages.mode_leger = false;
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if self.geo_leger.barre_prog.contient(x, y) {
                        let etat = self.moteur.etat();
                        let (_, _, _, duree) = self.infos_piste_courante(&etat);
                        if duree > 0.1 {
                            let p = ((x - self.geo_leger.barre_prog.x) / self.geo_leger.barre_prog.l).clamp(0.0, 1.0) as f64;
                            self.moteur.aller_a(p * duree);
                            self.glisser = Some(GlisserActif::FormeOnde);
                        }
                        return;
                    }
                    if self.geo_leger.barre_volume.contient(x, y) {
                        let v = ((x - self.geo_leger.barre_volume.x) / self.geo_leger.barre_volume.l).clamp(0.0, 1.0);
                        self.reglages.volume = v;
                        self.moteur.regler_volume(v);
                        self.glisser = Some(GlisserActif::Volume);
                        return;
                    }
                    demander_fenetre(DemandeFenetre::Deplacer);
                    return;
                }

                // ——— Hiérarchie de calques : les modales prennent tout en priorité ———
                if self.modale_tags.ouverte {
                    let geo_t = self.geo_tags.clone();
                    if geo_t.fermer.contient(x, y) || !geo_t.boite.contient(x, y) {
                        self.modale_tags.ouverte = false;
                        return;
                    }
                    if geo_t.enregistrer.contient(x, y) {
                        match self.modale_tags.enregistrer(self.demo) {
                            Ok(()) => {
                                if let Some(idx) = self.modale_tags.index_piste {
                                    if let Some(p) = self.playlist.pistes.get_mut(idx) {
                                        p.titre = self.modale_tags.titre.trim().to_string();
                                        p.artiste = self.modale_tags.artiste.trim().to_string();
                                        p.album = self.modale_tags.album.trim().to_string();
                                        p.annee = self.modale_tags.annee.trim().parse().ok();
                                    }
                                    if !self.demo {
                                        let _ = self.playlist.sauvegarder_defaut();
                                    }
                                }
                                self.notifier_statut("TAGS ENREGISTRÉS");
                            }
                            Err(err) => {
                                self.modale_tags.statut = Some(format!("Erreur : {err}"));
                            }
                        }
                        return;
                    }
                    for (zc, champ) in &geo_t.champs {
                        if zc.contient(x, y) {
                            self.modale_tags.champ_actif = Some(*champ);
                            return;
                        }
                    }
                    return;
                }

                // Barre supérieure
                if self.geo_haut.fermer.contient(x, y) {
                    self.quitter = true;
                    return;
                }
                if self.geo_haut.reduire.contient(x, y) {
                    demander_fenetre(DemandeFenetre::Reduire);
                    return;
                }
                if self.geo_haut.agrandir.contient(x, y) {
                    demander_fenetre(DemandeFenetre::Agrandir(!fenetre_agrandie()));
                    return;
                }
                if self.geo_haut.menu_app.contient(x, y) {
                    if matches!(self.menu_ctx, MenuContextuel::MenuApp { .. }) {
                        self.menu_ctx.fermer();
                    } else {
                        self.menu_ctx = MenuContextuel::MenuApp {
                            ancre: [6.0, 36.0],
                        };
                    }
                    return;
                }
                if self.geo_haut.leger.contient(x, y) {
                    self.reglages.mode_leger = true;
                    self.planifier_sauvegarde(false);
                    return;
                }
                if self.geo_haut.visu.contient(x, y) {
                    self.glisser = Some(GlisserActif::PanneauDock {
                        id: PanneauContenu::Visu,
                        depart: [x, y],
                        depuis_onglet: true,
                        actif: false,
                    });
                    return;
                }
                if self.geo_haut.fx.contient(x, y) {
                    self.glisser = Some(GlisserActif::PanneauDock {
                        id: PanneauContenu::Fx,
                        depart: [x, y],
                        depuis_onglet: true,
                        actif: false,
                    });
                    return;
                }
                if self.geo_haut.playlist.contient(x, y) {
                    self.glisser = Some(GlisserActif::PanneauDock {
                        id: PanneauContenu::Playlist,
                        depart: [x, y],
                        depuis_onglet: true,
                        actif: false,
                    });
                    return;
                }
                if self.geo_haut.params.contient(x, y) {
                    self.reglages.panneaux.basculer_visibilite(PanneauId::Parametres);
                    self.planifier_sauvegarde(false);
                    return;
                }
                if self.geo_haut.barre.contient(x, y) && !fenetre_decoree() {
                    let maintenant = Instant::now();
                    if self.dernier_clic_barre.is_some_and(|t| maintenant.duration_since(t).as_millis() < 360) {
                        self.dernier_clic_barre = None;
                        demander_fenetre(DemandeFenetre::Agrandir(!fenetre_agrandie()));
                    } else {
                        self.dernier_clic_barre = Some(maintenant);
                        demander_fenetre(DemandeFenetre::Deplacer);
                    }
                    return;
                }

                // Séparateur redimensionnable entre la colonne principale et la colonne droite
                if self.geo_entetes.separateur_colonnes.l > 0.0
                    && self.geo_entetes.separateur_colonnes.contient(x, y)
                {
                    self.glisser = Some(GlisserActif::SeparateurColonnes);
                    return;
                }

                // En-têtes des panneaux ancrés : détacher, masquer, ou saisir pour réordonner / déplacer
                for p in self.geo_entetes.panneaux.clone() {
                    if p.zone_detacher.contient(x, y) {
                        self.reglages.panneaux.basculer_detachement(p.id.vers_id());
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if p.zone_masquer.contient(x, y) {
                        self.reglages
                            .panneaux
                            .definir(p.id.vers_id(), EtatPanneau::Masque);
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if p.zone_entete.contient(x, y) {
                        self.glisser = Some(GlisserActif::PanneauDock {
                            id: p.id,
                            depart: [x, y],
                            depuis_onglet: false,
                            actif: false,
                        });
                        return;
                    }
                }

                // Transport : Titre cliquable (Infos & Tags), Disque rotatif & Minutage cliquable
                if self.geo_transport.zone_titre.contient(x, y) {
                    self.ouvrir_modale_tags_courante();
                    return;
                }
                if self.geo_transport.zone_minutage.contient(x, y) {
                    self.reglages.minutage_restant = !self.reglages.minutage_restant;
                    self.planifier_sauvegarde(false);
                    return;
                }
                if let Some((bob, geo_d)) = self.geo_transport.disque_sous(x, y) {
                    self.disque.saisir_bobine(bob, geo_d.centre, x, y, None);
                    self.moteur.regler_vitesse_manuelle(Some(0.0));
                    self.glisser = Some(GlisserActif::Disque);
                    return;
                }
                if self.geo_transport.precedent.contient(x, y) {
                    self.piste_precedente();
                    return;
                }
                if self.geo_transport.badge_vitesse.l > 0.0
                    && self.geo_transport.badge_vitesse.contient(x, y)
                {
                    self.popover_vitesse = !self.popover_vitesse;
                    return;
                }
                if self.geo_transport.lecture.contient(x, y) {
                    // Clic court (au relâchement) : Lecture/Pause ; clic long (>= 300 ms) : curseur vitesse
                    self.appui_play_debut = Some(Instant::now());
                    self.play_clic_long_declenche = false;
                    return;
                }
                if self.geo_transport.stop.contient(x, y) {
                    self.moteur.stop();
                    return;
                }
                if self.geo_transport.suivant.contient(x, y) {
                    self.piste_suivante(false);
                    return;
                }
                if self.geo_transport.aleatoire.contient(x, y) {
                    self.playlist.aleatoire = !self.playlist.aleatoire;
                    return;
                }
                if self.geo_transport.repetition.contient(x, y) {
                    self.playlist.repetition = self.playlist.repetition.suivant();
                    return;
                }
                if self.geo_transport.muet.contient(x, y) {
                    let m = !self.moteur.etat().muet;
                    self.moteur.regler_muet(m);
                    return;
                }
                if self.geo_transport.bouton_tags.contient(x, y) {
                    self.ouvrir_modale_tags_courante();
                    return;
                }
                if self.geo_transport.bouton_ouvrir.contient(x, y) {
                    self.ouvrir_selecteur(false, true);
                    return;
                }
                if let Some(av) = self.geo_transport.anneau_volume {
                    if let Some(v) = av.valeur_depuis_point(x, y, true) {
                        self.reglages.volume = v;
                        self.moteur.regler_volume(v);
                        self.glisser = Some(GlisserActif::Volume);
                        return;
                    }
                }
                if let Some(ab) = self.geo_transport.anneau_balance {
                    if let Some(n) = ab.valeur_depuis_point(x, y, true) {
                        let maintenant = Instant::now();
                        let double_clic = self
                            .dernier_clic_balance
                            .is_some_and(|t| maintenant.duration_since(t).as_millis() < 360);
                        self.dernier_clic_balance = Some(maintenant);
                        let mut b = if double_clic { 0.0 } else { (n * 2.0 - 1.0).clamp(-1.0, 1.0) };
                        if b.abs() < 0.06 {
                            b = 0.0;
                        }
                        self.reglages.balance = b;
                        self.moteur.regler_balance(b);
                        self.glisser = Some(GlisserActif::Balance);
                        return;
                    }
                }
                if let Some(ao) = self.geo_transport.anneau_onde {
                    if let Some(p) = ao.valeur_depuis_point(x, y, true) {
                        let etat = self.moteur.etat();
                        let (_, _, _, duree) = self.infos_piste_courante(&etat);
                        if duree > 0.1 {
                            self.moteur.aller_a(p as f64 * duree);
                            self.glisser = Some(GlisserActif::FormeOnde);
                        }
                        return;
                    }
                }
                if self.geo_transport.anneau_onde.is_none() && self.geo_transport.forme_onde.contient(x, y) {
                    let etat = self.moteur.etat();
                    let (_, _, _, duree) = self.infos_piste_courante(&etat);
                    if duree > 0.1 {
                        let p = ((x - self.geo_transport.forme_onde.x) / self.geo_transport.forme_onde.l).clamp(0.0, 1.0) as f64;
                        self.moteur.aller_a(p * duree);
                        self.glisser = Some(GlisserActif::FormeOnde);
                    }
                    return;
                }
                if self.geo_transport.barre_volume_secondaire.contient(x, y)
                    && self.geo_transport.barre_volume_secondaire.h > 1.0
                {
                    let z_v = self.geo_transport.barre_volume_secondaire;
                    let v = (1.0 - (y - z_v.y) / z_v.h).clamp(0.0, 1.0);
                    self.reglages.volume = v;
                    self.moteur.regler_volume(v);
                    self.glisser = Some(GlisserActif::VolumeSecondaire);
                    return;
                }
                if self.geo_transport.anneau_volume.is_none() && self.geo_transport.barre_volume.contient(x, y) {
                    if self.geo_transport.volume_rotatif {
                        self.glisser = Some(GlisserActif::VolumeKnob {
                            ancre_y: y,
                            val_init: self.reglages.volume,
                        });
                    } else if self.geo_transport.volume_vertical {
                        let v = (1.0 - (y - self.geo_transport.barre_volume.y) / self.geo_transport.barre_volume.h).clamp(0.0, 1.0);
                        self.reglages.volume = v;
                        self.moteur.regler_volume(v);
                        self.glisser = Some(GlisserActif::Volume);
                    } else {
                        let v = ((x - self.geo_transport.barre_volume.x) / self.geo_transport.barre_volume.l).clamp(0.0, 1.0);
                        self.reglages.volume = v;
                        self.moteur.regler_volume(v);
                        self.glisser = Some(GlisserActif::Volume);
                    }
                    return;
                }
                if self.geo_transport.anneau_balance.is_none() && self.geo_transport.barre_balance.contient(x, y) {
                    let maintenant = Instant::now();
                    let double_clic = self
                        .dernier_clic_balance
                        .is_some_and(|t| maintenant.duration_since(t).as_millis() < 360);
                    self.dernier_clic_balance = Some(maintenant);
                    if self.geo_transport.balance_rotatif {
                        if double_clic {
                            self.reglages.balance = 0.0;
                            self.moteur.regler_balance(0.0);
                        }
                        self.glisser = Some(GlisserActif::BalanceKnob {
                            ancre_y: y,
                            val_init: self.reglages.balance,
                        });
                        return;
                    }
                    let b = if double_clic {
                        0.0
                    } else {
                        let mut v = (((x - self.geo_transport.barre_balance.x) / self.geo_transport.barre_balance.l) * 2.0 - 1.0).clamp(-1.0, 1.0);
                        if v.abs() < 0.06 {
                            v = 0.0;
                        }
                        v
                    };
                    self.reglages.balance = b;
                    self.moteur.regler_balance(b);
                    self.glisser = Some(GlisserActif::Balance);
                    return;
                }

                // Double-clic gauche dans la visualisation → plein écran immersif
                if self.geo_visu.zone_ecran.contient(x, y) {
                    let maintenant = Instant::now();
                    let double_clic = self
                        .dernier_clic_visu
                        .is_some_and(|t| maintenant.duration_since(t).as_millis() < 380);
                    self.dernier_clic_visu = Some(maintenant);
                    if double_clic {
                        self.dernier_clic_visu = None;
                        self.basculer_plein_ecran_visu();
                    }
                    return;
                }

                // Panneau FX unifié (bouton `+`, sélecteur, racks studio EQ / Compresseur / Stéréo / Tonalité)
                let act_fx = clic_panneau_fx(
                    &self.geo_fx,
                    &self.reglages.eq,
                    &self.reglages.effets,
                    x,
                    y,
                );
                let ancre_presets = self.geo_fx.eq.bouton_presets;
                if self.appliquer_action_fx(act_fx, false, ancre_presets, y) {
                    return;
                }

                // Playlist
                let geo_pl = self.geo_playlist.clone();
                let _ = self.traiter_clic_playlist(&geo_pl, x, y);
            }
            Evenement::Molette { dy, x, y, .. } => {
                // Mode apprentissage molette (quand l'utilisateur veut assigner Molette Haut/Bas)
                if let Some(CibleApprentissage::Action(act)) = self.params_ui.apprentissage {
                    if !self.geo_params.zone_liste_controles.contient(*x, *y) {
                        let bs = if *dy < 0.0 {
                            BoutonSourisAssign::MoletteHaut
                        } else {
                            BoutonSourisAssign::MoletteBas
                        };
                        let d = Declencheur::souris(bs, Modificateurs::default());
                        let etiq = d.etiquette();
                        self.reglages.assignations.assigner_action(act, d);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                        return;
                    }
                }
                if self.params_ui.info_theme_ouvert.is_some() {
                    return;
                }
                if self.reglages.panneaux.parametres != EtatPanneau::Masque
                    && self.geo_params.zone_liste_apparence.contient(*x, *y)
                {
                    self.params_ui.defilement_apparence += *dy;
                    return;
                }
                if self.reglages.panneaux.parametres != EtatPanneau::Masque
                    && self.geo_params.zone_liste_systeme.contient(*x, *y)
                {
                    self.params_ui.defilement_systeme += *dy;
                    return;
                }
                if self.reglages.panneaux.parametres != EtatPanneau::Masque
                    && self.geo_params.zone_liste_controles.contient(*x, *y)
                {
                    self.params_ui.defilement_controles += *dy;
                    return;
                }
                if self.popover_vitesse && self.geo_vitesse.boite.contient(*x, *y) {
                    let delta = if *dy < 0.0 { 0.05 } else { -0.05 };
                    let nv = ((self.vitesse_lecture + delta) * 20.0).round() / 20.0;
                    self.regler_vitesse_lecture(nv);
                    return;
                }
                // Dans BVue `hote`, `dy` est positif vers le bas : défilement naturel += dy.
                if let MenuContextuel::PresetsEq { defilement, .. } = &mut self.menu_ctx {
                    if self.geo_menu_ctx.zone_liste.contient(*x, *y) {
                        *defilement += *dy;
                        return;
                    }
                }
                if self.menu_visu.ouvert && self.geo_menu_visu.zone_liste.contient(*x, *y) {
                    self.menu_visu.defilement += *dy;
                    return;
                }
                if self.geo_playlist.zone_liste.contient(*x, *y) {
                    self.playlist_ui.defilement += *dy;
                    return;
                }
                if let Some(n) = molette_egaliseur(&self.geo_fx.eq, &self.reglages.eq, *x, *y, *dy) {
                    self.reglages.nom_preset_eq = None;
                    self.reglages.eq = n.clone();
                    self.moteur.regler_eq(n);
                    self.planifier_sauvegarde(false);
                    return;
                }
                if let Some(n) =
                    molette_rack_effets(&self.geo_fx.effets, &self.reglages.effets, *x, *y, *dy)
                {
                    self.reglages.effets = n.clone();
                    self.moteur.regler_effets(n);
                    self.planifier_sauvegarde(false);
                    return;
                }
                if self.geo_transport.barre_volume.contient(*x, *y)
                    || self.geo_leger.barre_volume.contient(*x, *y)
                {
                    let delta = if *dy < 0.0 { 0.05 } else { -0.05 };
                    self.reglages.volume = (self.reglages.volume + delta).clamp(0.0, 1.0);
                    self.moteur.regler_volume(self.reglages.volume);
                }
            }
            Evenement::Touche { nommee, texte, mods } => {
                // Échap referme les décorations de fenêtre si elles sont affichées
                let t_deco = self.inst_demarrage.elapsed().as_secs_f64();
                if *nommee == Some(Nommee::Echap) && self.decorations.echap(t_deco) {
                    return;
                }
                // Ctrl+, ouvre directement Paramètres ; la touche de modification (Alt / AltGr)
                // arrive aussi en frappe sans nom ni texte : l'ignorer pour ne pas annuler Alt/AltGr
                if mods.ctrl && !mods.alt && texte.as_deref() == Some(",") {
                    self.decorations.cacher();
                    self.reglages.panneaux.basculer_visibilite(PanneauId::Parametres);
                    self.planifier_sauvegarde(false);
                    return;
                }
                if nommee.is_some() || texte.is_some() {
                    self.decorations.autre_touche(mods.alt);
                }
                // Apprentissage clavier actif : Échap annule, toute autre touche s'assigne
                if let Some(cible) = self.params_ui.apprentissage {
                    if *nommee == Some(Nommee::Echap) {
                        self.params_ui.apprentissage = None;
                        return;
                    }
                    if let CibleApprentissage::Action(act) = cible {
                        let touche_opt = nommee
                            .and_then(canonique_nommee)
                            .map(str::to_string)
                            .or_else(|| texte.as_deref().and_then(canonique_texte));
                        if let Some(t_can) = touche_opt {
                            let d = Declencheur::clavier_mods(&t_can, *mods);
                            let etiq = d.etiquette();
                            self.reglages.assignations.assigner_action(act, d);
                            self.params_ui.apprentissage = None;
                            self.planifier_sauvegarde(false);
                            self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                        }
                    }
                    return;
                }

                // Saisie du dépôt GitHub dans Paramètres › Système
                if self.params_ui.champ_depot_actif_systeme {
                    if self.gerer_clavier_champ_depot(*nommee, texte.as_deref(), *mods, false) {
                        return;
                    }
                }

                // Échap ferme toujours la modale active en priorité (règle : toujours pouvoir fermer)
                if *nommee == Some(Nommee::Echap) && self.fermer_modale_active() {
                    return;
                }

                // Saisie du nom d'un préréglage EQ utilisateur
                if let MenuContextuel::PresetsEq {
                    saisie_nom,
                    champ_actif: true,
                    ..
                } = &mut self.menu_ctx
                {
                    if *nommee == Some(Nommee::Entree) {
                        self.appliquer_action_menu_contextuel(
                            ActionMenuContextuel::SauverPresetEqPerso,
                            false,
                        );
                        return;
                    }
                    if *nommee == Some(Nommee::Retour) {
                        saisie_nom.pop();
                        return;
                    }
                    if !mods.ctrl && !mods.alt {
                        let texte_eff = texte
                            .as_deref()
                            .or((*nommee == Some(Nommee::Espace)).then_some(" "));
                        if let Some(t) = texte_eff {
                            if saisie_nom.chars().count() < 28 {
                                saisie_nom.push_str(t);
                            }
                            return;
                        }
                    }
                    return;
                }

                // Saisie clavier dans la modale Tags
                if self.modale_tags.ouverte {
                    if *nommee == Some(Nommee::Tab) {
                        let cur = self.modale_tags.champ_actif.unwrap_or(crate::modale_tags::ChampTag::Titre);
                        self.modale_tags.champ_actif = Some(cur.suivant());
                        return;
                    }
                    if *nommee == Some(Nommee::Entree) {
                        if self.modale_tags.enregistrer(self.demo).is_ok() {
                            self.notifier_statut("TAGS ENREGISTRÉS");
                        }
                        return;
                    }
                    if let Some(champ) = self.modale_tags.champ_actif {
                        if *nommee == Some(Nommee::Retour) {
                            self.modale_tags.valeur_champ_mut(champ).pop();
                            self.modale_tags.modifie = true;
                            return;
                        }
                        if !mods.ctrl && !mods.alt {
                            let texte_eff = texte
                                .as_deref()
                                .or((*nommee == Some(Nommee::Espace)).then_some(" "));
                            if let Some(t) = texte_eff {
                                self.modale_tags.valeur_champ_mut(champ).push_str(t);
                                self.modale_tags.modifie = true;
                                return;
                            }
                        }
                    }
                    return;
                }

                if self.modale_aide {
                    if texte.as_deref() == Some("?") {
                        self.modale_aide = false;
                    }
                    return;
                }

                // Saisie active dans le filtre de playlist
                if self.playlist_ui.filtre_actif {
                    match nommee {
                        Some(Nommee::Echap) => {
                            self.playlist_ui.filtre.clear();
                            self.playlist_ui.filtre_actif = false;
                            return;
                        }
                        Some(Nommee::Entree) => {
                            let res = self.playlist.filtrer(&self.playlist_ui.filtre);
                            if let Some(&idx) = res.first() {
                                self.jouer_index(idx);
                            }
                            self.playlist_ui.filtre_actif = false;
                            return;
                        }
                        Some(Nommee::Retour) => {
                            self.playlist_ui.filtre.pop();
                            return;
                        }
                        _ => {}
                    }
                    if !mods.ctrl && !mods.alt {
                        let texte_eff = texte
                            .as_deref()
                            .or((*nommee == Some(Nommee::Espace)).then_some(" "));
                        if let Some(t) = texte_eff {
                            self.playlist_ui.filtre.push_str(t);
                            return;
                        }
                    }
                }

                // Raccourcis globaux
                if mods.ctrl && mods.maj && !mods.alt {
                    if let Some(t) = texte {
                        if t.eq_ignore_ascii_case("s") {
                            self.ouvrir_modale_export(None);
                            return;
                        }
                    }
                }
                if *mods == Modificateurs::CTRL {
                    if let Some(t) = texte {
                        match t.to_ascii_lowercase().as_str() {
                            "f" => {
                                self.reglages.panneaux.playlist = EtatPanneau::Ancre;
                                self.playlist_ui.filtre_actif = true;
                                return;
                            }
                            "o" => {
                                self.ouvrir_selecteur(false, true);
                                return;
                            }
                            "s" => {
                                if let Some(ref cible) = self.playlist.fichier_source.clone() {
                                    self.enregistrer_playlist_vers(cible.clone());
                                } else {
                                    self.ouvrir_selecteur_sauver_playlist();
                                }
                                return;
                            }
                            "v" => {
                                if let Some(ref mut pp) = self.presse_papiers {
                                    if let Some(txt) = pp.lire() {
                                        let mut aj = 0;
                                        for ligne in txt.lines() {
                                            let brut = ligne.trim().trim_matches('"');
                                            let p = PathBuf::from(brut.strip_prefix("file://").unwrap_or(brut));
                                            if p.exists() {
                                                aj += self.playlist.ajouter_cible(&p);
                                            }
                                        }
                                        if aj > 0 {
                                            if !self.demo {
                                                let _ = self.playlist.sauvegarder_defaut();
                                            }
                                            self.notifier_statut(format!("{aj} PISTE(S) COLLÉE(S)"));
                                        }
                                    }
                                }
                                return;
                            }
                            "q" => {
                                self.quitter = true;
                                return;
                            }
                            "," => {
                                self.reglages.panneaux.basculer_visibilite(PanneauId::Parametres);
                                return;
                            }
                            _ => {}
                        }
                    }
                }

                // Raccourcis éditables (clavier : touches nommées et caractères)
                if let Some(n) = nommee {
                    if mods.alt && (*n == Nommee::Haut || *n == Nommee::Bas) {
                        if let Some(sel) = self.playlist_ui.selection {
                            if *n == Nommee::Haut && sel > 0 {
                                self.playlist.deplacer(sel, sel - 1);
                                self.playlist_ui.selection = Some(sel - 1);
                            } else if *n == Nommee::Bas && sel + 1 < self.playlist.len() {
                                self.playlist.deplacer(sel, sel + 1);
                                self.playlist_ui.selection = Some(sel + 1);
                            }
                        }
                        return;
                    }
                    if let Some(t_can) = canonique_nommee(*n) {
                        if let Some(act) = self.reglages.assignations.trouver_clavier(t_can, *mods) {
                            self.executer_action_raccourci(act);
                            return;
                        }
                    }
                    match n {
                        Nommee::Entree => {
                            if let Some(sel) = self.playlist_ui.selection {
                                self.jouer_index(sel);
                            }
                            return;
                        }
                        Nommee::Suppr => {
                            if let Some(sel) = self.playlist_ui.selection {
                                self.playlist.retirer(sel);
                                self.playlist_ui.selection = None;
                            }
                            return;
                        }
                        _ => {}
                    }
                }

                if let Some(t) = texte {
                    if let Some(t_can) = canonique_texte(t) {
                        if let Some(act) = self.reglages.assignations.trouver_clavier(&t_can, *mods) {
                            self.executer_action_raccourci(act);
                            return;
                        }
                    }
                    match t.to_ascii_lowercase().as_str() {
                        "q" => {
                            if let Some(sel) = self.playlist_ui.selection {
                                self.playlist.mettre_en_file(sel);
                            }
                        }
                        "i" | "t" => self.ouvrir_modale_tags_courante(),
                        "?" => self.modale_aide = !self.modale_aide,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /* ——— Fenêtres filles détachables (BVue hote::Application::filles) ——— */

    fn filles(&self) -> Vec<FilleDeclaree> {
        let decorations = if self.decorations.est_masque_auto() {
            ModeDecorations::Sans
        } else {
            ModeDecorations::Adaptatif
        };
        let mut liste = Vec::new();
        for pid in [
            PanneauId::Visu,
            PanneauId::Fx,
            PanneauId::Playlist,
            PanneauId::Parametres,
        ] {
            if self.reglages.panneaux.etat(pid) == EtatPanneau::Detache {
                let id_f = pid.id_fille();
                liste.push(FilleDeclaree {
                    id: id_f.into(),
                    titre: pid.titre_fenetre().into(),
                    taille: self.reglages.taille_fille_memorisee(id_f, pid.taille_defaut()),
                    position: self.reglages.position_fille_memorisee(id_f),
                    premier_plan: self.reglages.est_fenetre_epinglee(pid),
                    decorations,
                });
            }
        }
        for rack in RackFxId::TOUS {
            if self.reglages.racks_fx.affichage(rack) == AffichageRackFx::Detache {
                let pid = PanneauId::depuis_rack(rack);
                let id_f = pid.id_fille();
                liste.push(FilleDeclaree {
                    id: id_f.into(),
                    titre: pid.titre_fenetre().into(),
                    taille: self.reglages.taille_fille_memorisee(id_f, pid.taille_defaut()),
                    position: self.reglages.position_fille_memorisee(id_f),
                    premier_plan: self.reglages.est_fenetre_epinglee(pid),
                    decorations,
                });
            }
        }
        if self.params_ui.modale_themes_ouverte {
            liste.push(FilleDeclaree {
                id: ID_FENETRE_THEMES.into(),
                titre: "Binamp — Catalogue des thèmes".into(),
                taille: self.reglages.taille_fille_memorisee(ID_FENETRE_THEMES, [680.0, 560.0]),
                position: self.reglages.position_fille_memorisee(ID_FENETRE_THEMES),
                premier_plan: false,
                decorations,
            });
        }
        if self.params_ui.modale_decos_ouverte {
            liste.push(FilleDeclaree {
                id: ID_FENETRE_DECOS.into(),
                titre: "Binamp — Catalogue des décorations".into(),
                taille: self.reglages.taille_fille_memorisee(ID_FENETRE_DECOS, [660.0, 560.0]),
                position: self.reglages.position_fille_memorisee(ID_FENETRE_DECOS),
                premier_plan: false,
                decorations,
            });
        }
        if self.params_ui.modale_en_ligne_ouverte {
            liste.push(FilleDeclaree {
                id: ID_FENETRE_EN_LIGNE.into(),
                titre: "Binamp — Catalogue en ligne (GitHub)".into(),
                taille: self
                    .reglages
                    .taille_fille_memorisee(ID_FENETRE_EN_LIGNE, [680.0, 560.0]),
                position: self.reglages.position_fille_memorisee(ID_FENETRE_EN_LIGNE),
                premier_plan: false,
                decorations,
            });
        }
        if self.modale_export.ouverte {
            liste.push(FilleDeclaree {
                id: ID_FENETRE_EXPORT.into(),
                titre: "Binamp — Enregistrer sous / Convertir".into(),
                taille: self.reglages.taille_fille_memorisee(ID_FENETRE_EXPORT, [560.0, 440.0]),
                position: self.reglages.position_fille_memorisee(ID_FENETRE_EXPORT),
                premier_plan: false,
                decorations,
            });
        }
        if self.modale_aide {
            liste.push(FilleDeclaree {
                id: ID_FENETRE_APROPOS.into(),
                titre: format!("Binamp v{} — À propos", env!("CARGO_PKG_VERSION")),
                taille: self.reglages.taille_fille_memorisee(ID_FENETRE_APROPOS, [560.0, 470.0]),
                position: self.reglages.position_fille_memorisee(ID_FENETRE_APROPOS),
                premier_plan: false,
                decorations,
            });
        }
        liste
    }

    fn image_fille(&mut self, id: &str, toile: &mut Toile, image: &mut Image, taille: Taille) -> bool {
        if id == ID_FENETRE_THEMES {
            let (w, h, d) = (taille.largeur, taille.hauteur, taille.densite);
            self.taille_filles.insert(id.to_string(), [w, h]);
            let rep = image.repere(orthographic(0.0, w, h, 0.0, -1.0, 1.0));
            let survol = self.survol_fille.get(id).copied();
            let afficher_entete = !self.decorations.est_masque_auto();
            self.peindre_contenu_fenetre_themes(toile, image, rep, w, h, d, survol, afficher_entete);
            return false;
        }
        if id == ID_FENETRE_DECOS {
            let (w, h, d) = (taille.largeur, taille.hauteur, taille.densite);
            self.taille_filles.insert(id.to_string(), [w, h]);
            let rep = image.repere(orthographic(0.0, w, h, 0.0, -1.0, 1.0));
            let survol = self.survol_fille.get(id).copied();
            let afficher_entete = !self.decorations.est_masque_auto();
            self.peindre_contenu_fenetre_decos(toile, image, rep, w, h, d, survol, afficher_entete);
            return false;
        }
        if id == ID_FENETRE_EN_LIGNE {
            let (w, h, d) = (taille.largeur, taille.hauteur, taille.densite);
            self.taille_filles.insert(id.to_string(), [w, h]);
            let rep = image.repere(orthographic(0.0, w, h, 0.0, -1.0, 1.0));
            let survol = self.survol_fille.get(id).copied();
            let afficher_entete = !self.decorations.est_masque_auto();
            self.peindre_contenu_fenetre_en_ligne(
                toile,
                image,
                rep,
                w,
                h,
                d,
                survol,
                afficher_entete,
            );
            return self.params_ui.etat_catalogue_en_ligne.est_en_cours()
                || self.params_ui.install_en_cours_chemin.is_some();
        }
        if id == ID_FENETRE_EXPORT {
            let (w, h, d) = (taille.largeur, taille.hauteur, taille.densite);
            self.taille_filles.insert(id.to_string(), [w, h]);
            let rep = image.repere(orthographic(0.0, w, h, 0.0, -1.0, 1.0));
            let survol = self.survol_fille.get(id).copied();
            let afficher_entete = !self.decorations.est_masque_auto();
            self.peindre_contenu_fenetre_export(toile, image, rep, w, h, d, survol, afficher_entete);
            return self.export_en_cours();
        }
        if id == ID_FENETRE_APROPOS {
            let (w, h, d) = (taille.largeur, taille.hauteur, taille.densite);
            self.taille_filles.insert(id.to_string(), [w, h]);
            let rep = image.repere(orthographic(0.0, w, h, 0.0, -1.0, 1.0));
            let survol = self.survol_fille.get(id).copied();
            let afficher_entete = !self.decorations.est_masque_auto();
            self.peindre_contenu_fenetre_apropos(toile, image, rep, w, h, d, survol, afficher_entete);
            return false;
        }
        let Some(pid) = PanneauId::depuis_id_fille(id) else {
            return false;
        };
        let (w, h, d) = (taille.largeur, taille.hauteur, taille.densite);
        self.taille_filles.insert(id.to_string(), [w, h]);
        let rep = image.repere(orthographic(0.0, w, h, 0.0, -1.0, 1.0));
        let survol = self.survol_fille.get(id).copied();

        self.synchroniser_pochette(toile);
        let duree_fille = self.moteur.etat().infos.duree_sec;
        self.synchroniser_boucle_video(toile, 0.0, false, duree_fille);
        let z_fille_fond = Zone::new(0.0, 0.0, w, h);
        rect(image, rep, z_fille_fond, self.theme.fond);
        if self.theme.full_theme_actif() {
            peindre_fond_jaquette_full_theme(
                image,
                rep,
                z_fille_fond,
                if self.a_pochette_courante {
                    self.texture_pochette_carree
                } else {
                    None
                },
                &self.theme,
            );
        } else {
            cadre_materiel(image, rep, &self.theme, z_fille_fond, self.theme.surface);
        }
        let jeu_fille = self.synchroniser_textures_papier(toile);
        if let Some(jeu) = jeu_fille {
            peindre_pate_papier_alpha(
                image,
                rep,
                z_fille_fond,
                jeu,
                if self.theme.full_theme_actif() { 0.14 } else { 1.0 },
                d,
            );
        }
        let jeu_metal_fille = self.synchroniser_textures_metal(toile);
        if let Some(jeu_m) = jeu_metal_fille {
            peindre_fond_alu_alpha(
                image,
                rep,
                z_fille_fond,
                jeu_m,
                self.theme.mode,
                if self.theme.full_theme_actif() { 0.55 } else { 1.0 },
                d,
            );
        }
        self.synchroniser_medias_paquets(toile);
        if let Some(ref medias_th) = self.reglages.theme_perso.as_ref().and_then(|t| t.medias.as_ref()) {
            let z_f = Zone::new(0.0, 0.0, w, h);
            if let Some(ref f) = medias_th.fond {
                peindre_fond_media(image, rep, z_f, &self.banque_media_theme, f);
            }
            if let Some(ref c) = medias_th.cadre_9slice {
                peindre_neuf_tranches(image, rep, z_f, &self.banque_media_theme, c);
            }
        }
        if !fenetre_decoree() {
            poignet_redim_perfore(image, rep, &self.theme, [w - 4.0, h - 4.0]);
        }
        let t_deco = self.inst_demarrage.elapsed().as_secs_f64();
        let masque_auto = self.decorations.est_masque_auto();
        let deco_visibles = self.decorations.visible_fille(id, t_deco);
        if !deco_visibles {
            self.geo_fille_entete.remove(id);
        }

        // En mode normal (par défaut) : barre permanente de 28 px ; en mode masqué : 100 % du contenu
        let corps = if masque_auto {
            Zone::new(0.0, 0.0, w, h.max(20.0))
        } else {
            Zone::new(0.0, 28.0, w, (h - 28.0).max(20.0))
        };
        let (etat, _) = self.avancer_etat_partage(None);
        let en_lecture = etat.etat == EtatLecture::EnLecture || self.demo;
        let gr_db = if self.demo && self.reglages.effets.compresseur.actif {
            -(3.5 + 3.2 * (self.temps_demo * 4.2).sin().abs())
        } else {
            etat.reduction_gain_db
        };

        let menu_ctx_pour_cette_fille = match self.menu_ctx_fille {
            MenuContextuel::PanneauDock { panneau, .. } => {
                PanneauContenu::depuis_id(pid) == Some(panneau)
            }
            MenuContextuel::PresetsEq { .. } => matches!(pid, PanneauId::Fx | PanneauId::RackEq),
            _ => false,
        };
        let survol_contenu = if menu_ctx_pour_cette_fille { None } else { survol };

        let animer = match pid {
            PanneauId::Visu => {
                let surv_v = survol_contenu.is_some() && !self.menu_visu_fille.ouvert;
                let trame = self.trame_courante();
                self.visu_fille.avancer_showcase(
                    self.dernier_dt,
                    &mut self.reglages.mode_visu,
                    &self.reglages.showcase,
                    &trame,
                    en_lecture,
                );
                let sprites_hifi_fille = jeu_metal_fille.as_ref().map(|j| &j.sprites);
                self.geo_fille_visu = peindre_module_visu(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    self.reglages.mode_visu,
                    self.reglages.palette_visu,
                    self.reglages.couleurs_visu_actives(),
                    &self.reglages.showcase,
                    &trame,
                    &mut self.visu_fille,
                    None,
                    false,
                    surv_v,
                    d,
                    sprites_hifi_fille,
                );
                self.geo_menu_visu_fille = if self.menu_visu_fille.ouvert {
                    peindre_menu_visu(
                        toile,
                        image,
                        rep,
                        &self.theme,
                        Zone::new(0.0, 0.0, w, h),
                        &mut self.menu_visu_fille,
                        self.reglages.mode_visu,
                        self.reglages.palette_visu,
                        &self.reglages.showcase,
                        &self.params_ui.visus_utilisateur,
                        self.reglages.visu_perso.as_ref().map(|v| v.nom.as_str()),
                        false,
                        survol,
                        d,
                    )
                } else {
                    GeometrieMenuVisu::default()
                };
                // L'hôte cadence toutes les fenêtres via `prochaine_image()` (que la mère soit visible ou masquée) :
                // ne jamais demander un redessin en boucle serrée sur une fille Mailbox.
                false
            }
            PanneauId::Fx => {
                let trame = self.trame_courante();
                let eq_courant = self.reglages.eq.clone();
                let nom_preset = self.nom_preset_eq_courant(&eq_courant);
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                self.geo_fille_fx = peindre_panneau_fx(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    &self.reglages.racks_fx,
                    self.selecteur_fx_fille_ouvert,
                    &eq_courant,
                    &nom_preset,
                    self.menu_ctx_fille.est_presets_eq(),
                    Some(&trame),
                    &self.reglages.effets,
                    gr_db,
                    survol_contenu,
                    d,
                    sprites_hifi,
                    if self.theme.style == StyleTheme::Papier {
                        self.textures_papier
                    } else {
                        None
                    },
                );
                false
            }
            PanneauId::RackEq => {
                let trame = self.trame_courante();
                let eq_courant = self.reglages.eq.clone();
                let nom_preset = self.nom_preset_eq_courant(&eq_courant);
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                self.geo_fille_rack_eq = peindre_rack_fx_seul(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    RackFxId::Egaliseur,
                    &eq_courant,
                    &nom_preset,
                    self.menu_ctx_fille.est_presets_eq(),
                    Some(&trame),
                    &self.reglages.effets,
                    gr_db,
                    survol_contenu,
                    d,
                    sprites_hifi,
                );
                false
            }
            PanneauId::RackSpatial => {
                let trame = self.trame_courante();
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                self.geo_fille_rack_spatial = peindre_rack_fx_seul(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    RackFxId::Spatial,
                    &self.reglages.eq,
                    "",
                    false,
                    Some(&trame),
                    &self.reglages.effets,
                    gr_db,
                    survol_contenu,
                    d,
                    sprites_hifi,
                );
                false
            }
            PanneauId::RackComp => {
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                self.geo_fille_rack_comp = peindre_rack_fx_seul(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    RackFxId::Compresseur,
                    &self.reglages.eq,
                    "",
                    false,
                    None,
                    &self.reglages.effets,
                    gr_db,
                    survol_contenu,
                    d,
                    sprites_hifi,
                );
                false
            }
            PanneauId::RackTonalite => {
                let trame = self.trame_courante();
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                self.geo_fille_rack_tonalite = peindre_rack_fx_seul(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    RackFxId::Tonalite,
                    &self.reglages.eq,
                    "",
                    false,
                    Some(&trame),
                    &self.reglages.effets,
                    gr_db,
                    survol_contenu,
                    d,
                    sprites_hifi,
                );
                false
            }
            PanneauId::Playlist => {
                let sprites_hifi = self.textures_metal.as_ref().map(|j| &j.sprites);
                self.geo_fille_playlist = peindre_playlist(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    &self.playlist,
                    &mut self.playlist_ui,
                    survol_contenu,
                    d,
                    sprites_hifi,
                );
                false
            }
            PanneauId::Parametres => {
                let etat_maj = self.etat_maj_courant();
                let etat_midi = self.midi.etat();
                let survol_par = if self.params_ui.info_theme_ouvert.is_some() {
                    None
                } else {
                    survol_contenu
                };
                self.geo_fille_params = peindre_parametres(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    corps,
                    &self.reglages,
                    &mut self.params_ui,
                    &etat_maj,
                    &etat_midi,
                    survol_par,
                    d,
                );
                if let Some(idx_info) = self.params_ui.info_theme_ouvert {
                    if let Some(entree) = self.params_ui.catalogue_themes.get(idx_info).cloned() {
                        self.geo_fille_modale_info_theme = peindre_modale_info_theme(
                            toile,
                            image,
                            rep,
                            &self.theme,
                            Zone::new(0.0, 0.0, w, h),
                            &self.reglages,
                            &entree,
                            idx_info,
                            survol,
                            d,
                        );
                    } else {
                        self.params_ui.info_theme_ouvert = None;
                        self.geo_fille_modale_info_theme = GeometrieModaleInfoTheme::default();
                    }
                } else {
                    self.geo_fille_modale_info_theme = GeometrieModaleInfoTheme::default();
                }
                false
            }
        };

        if menu_ctx_pour_cette_fille {
            let nom_preset = self.nom_preset_eq_courant(&self.reglages.eq);
            self.geo_menu_ctx_fille = peindre_menu_contextuel(
                toile,
                image,
                rep,
                &self.theme,
                Zone::new(0.0, 0.0, w, h),
                &mut self.menu_ctx_fille,
                self.reglages.glow_disque,
                self.reglages.decoration_effective(),
                self.reglages.style_disque,
                self.reglages.style_cassette,
                self.reglages.style_lecteur_vertical,
                self.reglages.style_carte,
                &self.params_ui.decos_utilisateur,
                self.reglages.deco_perso.as_ref().map(|d| d.nom.as_str()),
                self.a_pochette_courante,
                self.reglages.mode_forme_onde,
                self.reglages.minutage_restant,
                self.reglages.minutage_millisecondes,
                &self.reglages.presets_eq,
                Some(&nom_preset),
                survol,
                d,
            );
        }

        if let Some(jeu) = jeu_fille {
            let niveau_fille = match pid {
                PanneauId::Visu => NiveauPapier::Visu,
                PanneauId::Playlist => NiveauPapier::Calepin,
                PanneauId::Parametres => NiveauPapier::Section,
                _ => NiveauPapier::Panneau,
            };
            peindre_relief_papier(
                image,
                rep,
                Zone::new(0.0, 0.0, w, h),
                0.0,
                jeu,
                niveau_fille,
                self.reglages.grain_papier,
                d,
            );
            peindre_grain_ecriture_papier(
                image,
                rep,
                Zone::new(0.0, 0.0, w, h),
                jeu,
                self.reglages.grain_papier,
                if pid == PanneauId::Playlist {
                    TextureEcriture::CrayonPapier
                } else {
                    TextureEcriture::EncreImprimerie
                },
                d,
            );
            peindre_lumiere_papier(
                image,
                rep,
                Zone::new(0.0, 0.0, w, h),
                self.theme.mode,
                self.reglages.grain_papier,
            );
        } else if let Some(jeu_m) = jeu_metal_fille {
            peindre_finition_plaque_hifi(
                image,
                rep,
                &self.theme,
                Zone::new(0.0, 0.0, w, h),
                jeu_m,
                true,
                d,
            );
        }

        // Barre de titre des sous-fenêtres détachées (permanente par défaut, ou en surimpression si masquée)
        if deco_visibles {
            let z_ent = Zone::new(0.0, 0.0, w, 28.0);
            if masque_auto {
                rect(image, rep, Zone::new(0.0, 28.0, w, 5.0), Couleur([0, 0, 0, 95]));
            }
            let titre_pl_fille;
            let (code, titre) = match pid {
                PanneauId::Visu => ("02", "[ VISUALISATION ]"),
                PanneauId::Fx => ("03", "[ RACK FX ]"),
                PanneauId::Playlist => {
                    titre_pl_fille = self.titre_entete_playlist();
                    ("04", titre_pl_fille.as_str())
                }
                PanneauId::Parametres => ("05", "[ PARAMÈTRES & THÈME ]"),
                PanneauId::RackEq => ("FX", "[ ÉGALISEUR ]"),
                PanneauId::RackSpatial => ("FX", "[ IMAGERIE STÉRÉO ]"),
                PanneauId::RackComp => ("FX", "[ COMPRESSEUR ]"),
                PanneauId::RackTonalite => ("FX", "[ TONALITÉ ]"),
            };
            let (z_ancrer, z_fermer) = if pid == PanneauId::Parametres {
                let z_f = entete_modale(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ent,
                    code,
                    titre,
                    survol,
                    d,
                );
                (Zone::default(), z_f)
            } else {
                entete_panneau(
                    toile,
                    image,
                    rep,
                    &self.theme,
                    z_ent,
                    code,
                    titre,
                    true,
                    survol,
                    d,
                )
            };
            // Bouton ÉPINGLER au premier plan (choix explicite par fenêtre)
            let epingle = self.reglages.est_fenetre_epinglee(pid);
            let w_pin = 64.0;
            let ancre_pin_x = if z_ancrer.l > 0.0 {
                z_ancrer.x
            } else {
                z_fermer.x
            };
            let z_epingle = Zone::new(
                (ancre_pin_x - w_pin - 6.0).max(80.0),
                z_ent.y + 4.0,
                w_pin,
                20.0,
            );
            let surv_pin = survol.is_some_and(|[px, py]| z_epingle.contient(px, py));
            bouton_texte(
                toile,
                image,
                rep,
                &self.theme,
                z_epingle,
                if epingle { "ÉPINGLÉ" } else { "ÉPINGLER" },
                epingle,
                surv_pin,
                true,
                7.6,
                d,
            );
            self.geo_fille_entete
                .insert(id.to_string(), (z_ent, z_epingle, z_ancrer, z_fermer));
        }

        let _ = animer;
        false
    }

    fn evenement_fille(&mut self, id: &str, e: &Evenement) {
        if id == ID_FENETRE_EXPORT {
            match e {
                Evenement::Taille(t) => {
                    self.taille_filles
                        .insert(id.to_string(), [t.largeur, t.hauteur]);
                    if self.reglages.memoriser_taille_fille(id, t.largeur, t.hauteur) {
                        self.planifier_sauvegarde(false);
                    }
                }
                Evenement::Pointeur { x, y } => {
                    self.survol_fille.insert(id.to_string(), [*x, *y]);
                }
                Evenement::Quitte => {
                    self.survol_fille.remove(id);
                }
                Evenement::FichierDepose(chemin) => {
                    if !self.export_en_cours() {
                        self.memoriser_dernier_dossier(chemin);
                        self.modale_export.fichier_externe = Some(chemin.clone());
                        self.modale_export.portee = PorteeExport::FichierExterne;
                    }
                }
                Evenement::Appui {
                    bouton: Bouton::Gauche,
                    x,
                    y,
                    ..
                } => {
                    if let Some((z_ent, _, _, z_fermer)) = self.geo_fille_entete.get(id).copied() {
                        if z_fermer.contient(*x, *y) {
                            self.traiter_action_export(ActionModaleExport::Fermer);
                            return;
                        }
                        if z_ent.contient(*x, *y) {
                            demander_fenetre(DemandeFenetre::Deplacer);
                            return;
                        }
                    }
                    let act = clic_modale_export(&self.geo_export, *x, *y);
                    self.traiter_action_export(act);
                }
                _ => {}
            }
            return;
        }
        if id == ID_FENETRE_APROPOS {
            match e {
                Evenement::Taille(t) => {
                    self.taille_filles
                        .insert(id.to_string(), [t.largeur, t.hauteur]);
                    if self.reglages.memoriser_taille_fille(id, t.largeur, t.hauteur) {
                        self.planifier_sauvegarde(false);
                    }
                }
                Evenement::Pointeur { x, y } => {
                    self.survol_fille.insert(id.to_string(), [*x, *y]);
                }
                Evenement::Quitte => {
                    self.survol_fille.remove(id);
                }
                Evenement::Appui {
                    bouton: Bouton::Gauche,
                    x,
                    y,
                    ..
                } => {
                    if let Some((z_ent, _, _, z_fermer)) = self.geo_fille_entete.get(id).copied() {
                        if z_fermer.contient(*x, *y) {
                            self.modale_aide = false;
                            return;
                        }
                        if z_ent.contient(*x, *y) {
                            demander_fenetre(DemandeFenetre::Deplacer);
                            return;
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        if id == ID_FENETRE_THEMES {
            match e {
                Evenement::Taille(t) => {
                    self.taille_filles
                        .insert(id.to_string(), [t.largeur, t.hauteur]);
                    if self.reglages.memoriser_taille_fille(id, t.largeur, t.hauteur) {
                        self.planifier_sauvegarde(false);
                    }
                }
                Evenement::Pointeur { x, y } => {
                    self.survol_fille.insert(id.to_string(), [*x, *y]);
                }
                Evenement::Quitte => {
                    self.survol_fille.remove(id);
                }
                Evenement::SurvolFichier(oui) => {
                    self.survol_depot_fichier = *oui;
                }
                Evenement::FichierDepose(chemin) => {
                    self.survol_depot_fichier = false;
                    self.deposer_chemin(chemin.clone());
                }
                Evenement::Molette { dy, x, y, .. } => {
                    if self.fenetre_themes_info.is_some() {
                        return;
                    }
                    if self.geo_modale_themes.zone_liste.contient(*x, *y) {
                        self.params_ui.defilement_modale_themes += *dy;
                    }
                }
                Evenement::Appui {
                    bouton: Bouton::Gauche,
                    x,
                    y,
                    ..
                } => {
                    let (x, y) = (*x, *y);
                    if self.fenetre_themes_info.is_some() {
                        let geo_it = self.geo_fille_modale_info_theme.clone();
                        self.traiter_clic_modale_info_theme(&geo_it, x, y, true);
                        return;
                    }
                    if let Some(&(_, _, _, z_fermer)) = self.geo_fille_entete.get(id) {
                        if z_fermer.contient(x, y) {
                            self.params_ui.modale_themes_ouverte = false;
                            self.fenetre_themes_info = None;
                            return;
                        }
                    }
                    let geo_cat = self.geo_modale_themes.clone();
                    self.traiter_clic_fenetre_catalogue_themes(&geo_cat, x, y);
                }
                Evenement::Touche {
                    nommee: Some(Nommee::Echap),
                    ..
                } => {
                    if self.fenetre_themes_info.is_some() {
                        self.fenetre_themes_info = None;
                    } else {
                        self.params_ui.modale_themes_ouverte = false;
                    }
                }
                _ => {}
            }
            return;
        }
        if id == ID_FENETRE_DECOS {
            match e {
                Evenement::Taille(t) => {
                    self.taille_filles
                        .insert(id.to_string(), [t.largeur, t.hauteur]);
                    if self.reglages.memoriser_taille_fille(id, t.largeur, t.hauteur) {
                        self.planifier_sauvegarde(false);
                    }
                }
                Evenement::Pointeur { x, y } => {
                    self.survol_fille.insert(id.to_string(), [*x, *y]);
                }
                Evenement::Quitte => {
                    self.survol_fille.remove(id);
                }
                Evenement::SurvolFichier(oui) => {
                    self.survol_depot_fichier = *oui;
                }
                Evenement::FichierDepose(chemin) => {
                    self.survol_depot_fichier = false;
                    self.deposer_chemin(chemin.clone());
                }
                Evenement::Molette { dy, x, y, .. } => {
                    if self.geo_modale_decos.zone_liste.contient(*x, *y) {
                        self.params_ui.defilement_modale_decos += *dy;
                    }
                }
                Evenement::Appui {
                    bouton: Bouton::Gauche,
                    x,
                    y,
                    ..
                } => {
                    let (x, y) = (*x, *y);
                    if let Some(&(_, _, _, z_fermer)) = self.geo_fille_entete.get(id) {
                        if z_fermer.contient(x, y) {
                            self.params_ui.modale_decos_ouverte = false;
                            return;
                        }
                    }
                    let geo_cat = self.geo_modale_decos.clone();
                    self.traiter_clic_fenetre_catalogue_decos(&geo_cat, x, y);
                }
                Evenement::Touche {
                    nommee: Some(Nommee::Echap),
                    ..
                } => {
                    self.params_ui.modale_decos_ouverte = false;
                }
                _ => {}
            }
            return;
        }
        if id == ID_FENETRE_EN_LIGNE {
            match e {
                Evenement::Taille(t) => {
                    self.taille_filles
                        .insert(id.to_string(), [t.largeur, t.hauteur]);
                    if self.reglages.memoriser_taille_fille(id, t.largeur, t.hauteur) {
                        self.planifier_sauvegarde(false);
                    }
                }
                Evenement::Pointeur { x, y } => {
                    self.survol_fille.insert(id.to_string(), [*x, *y]);
                }
                Evenement::Quitte => {
                    self.survol_fille.remove(id);
                }
                Evenement::Molette { dy, x, y, .. } => {
                    if self.geo_modale_en_ligne.zone_liste.contient(*x, *y) {
                        self.params_ui.defilement_modale_en_ligne += *dy;
                    }
                }
                Evenement::Appui {
                    bouton: Bouton::Gauche,
                    x,
                    y,
                    ..
                } => {
                    let (x, y) = (*x, *y);
                    if let Some(&(_, _, _, z_fermer)) = self.geo_fille_entete.get(id) {
                        if z_fermer.contient(x, y) {
                            self.params_ui.modale_en_ligne_ouverte = false;
                            self.params_ui.champ_depot_actif_fenetre = false;
                            return;
                        }
                    }
                    let geo_cat = self.geo_modale_en_ligne.clone();
                    self.traiter_clic_fenetre_catalogue_en_ligne(&geo_cat, x, y);
                }
                Evenement::Touche {
                    nommee,
                    texte,
                    mods,
                    ..
                } => {
                    if self.params_ui.champ_depot_actif_fenetre {
                        let _ = self.gerer_clavier_champ_depot(
                            *nommee,
                            texte.as_deref(),
                            *mods,
                            true,
                        );
                    } else if *nommee == Some(Nommee::Echap) {
                        self.params_ui.modale_en_ligne_ouverte = false;
                    }
                }
                _ => {}
            }
            return;
        }
        let Some(pid) = PanneauId::depuis_id_fille(id) else {
            return;
        };
        match e {
            Evenement::Taille(t) => {
                self.taille_filles
                    .insert(id.to_string(), [t.largeur, t.hauteur]);
                if self.reglages.memoriser_taille_fille(id, t.largeur, t.hauteur) {
                    self.planifier_sauvegarde(false);
                }
            }
            Evenement::Pointeur { x, y } => {
                self.survol_fille.insert(id.to_string(), [*x, *y]);
                self.decorations.maj_survol_fille(id, Some(*y));
                if let Some(c) = self.glisser_fille_eq {
                    let geo_eq = match pid {
                        PanneauId::Fx => Some(&self.geo_fille_fx.eq),
                        PanneauId::RackEq => Some(&self.geo_fille_rack_eq.eq),
                        _ => None,
                    };
                    if let Some(g) = geo_eq {
                        let n = glisser_egaliseur(g, &self.reglages.eq, c, *y);
                        self.reglages.nom_preset_eq = None;
                        self.reglages.eq = n.clone();
                        self.moteur.regler_eq(n);
                    }
                } else if let Some((c, ancre_y, norm_init)) = self.glisser_fille_effet {
                    if matches!(pid, PanneauId::Fx | PanneauId::RackSpatial | PanneauId::RackComp) {
                        let n = glisser_potard_effet(
                            &self.reglages.effets,
                            c,
                            norm_init,
                            *y - ancre_y,
                        );
                        self.reglages.effets = n.clone();
                        self.moteur.regler_effets(n);
                    }
                } else if pid == PanneauId::Parametres && self.glisser_fille_budget {
                    let zb = self.geo_fille_params.barre_budget;
                    if zb.l > 1.0 {
                        let b = budget_depuis_x(zb, *x);
                        if b != self.reglages.budget {
                            self.reglages.budget = b;
                            self.rafraichir_theme();
                        }
                    }
                } else if pid == PanneauId::Parametres && self.glisser_fille_teinte {
                    let zt = self.geo_fille_params.barre_teinte;
                    if zt.l > 1.0 {
                        let part = ((*x - zt.x) / zt.l).clamp(0.0, 1.0);
                        self.reglages.appliquer_teinte_libre(part * 360.0);
                        self.rafraichir_theme();
                    }
                } else if pid == PanneauId::Parametres && self.glisser_fille_glow {
                    let zg = self.geo_fille_params.barre_glow;
                    if zg.l > 1.0 {
                        let part = ((*x - zg.x) / zg.l).clamp(0.0, 1.0);
                        self.reglages.glow_accent = part;
                        self.rafraichir_theme();
                    }
                } else if pid == PanneauId::Parametres && self.glisser_fille_grain {
                    let zp = self.geo_fille_params.barre_grain_papier;
                    if zp.l > 1.0 {
                        let part = ((*x - zp.x) / zp.l).clamp(0.0, 1.0);
                        self.reglages.grain_papier = part;
                        self.rafraichir_theme();
                    }
                }
            }
            Evenement::Quitte => {
                self.survol_fille.remove(id);
                self.decorations.maj_survol_fille(id, None);
            }
            Evenement::SurvolFichier(oui) => {
                self.survol_depot_fichier = *oui;
            }
            Evenement::FichierDepose(chemin) => {
                self.survol_depot_fichier = false;
                self.deposer_chemin(chemin.clone());
            }
            Evenement::Relache { bouton: Bouton::Gauche, .. } => {
                if self.glisser_fille_eq.is_some()
                    || self.glisser_fille_effet.is_some()
                    || self.glisser_fille_budget
                    || self.glisser_fille_teinte
                    || self.glisser_fille_glow
                    || self.glisser_fille_grain
                {
                    self.planifier_sauvegarde(false);
                }
                self.glisser_fille_eq = None;
                self.glisser_fille_effet = None;
                self.glisser_fille_budget = false;
                self.glisser_fille_teinte = false;
                self.glisser_fille_glow = false;
                self.glisser_fille_grain = false;
            }
            Evenement::Appui {
                bouton:
                    bouton @ (Bouton::Milieu
                    | Bouton::Arriere
                    | Bouton::Avant
                    | Bouton::Special(_)
                    | Bouton::Autre),
                ..
            } if pid == PanneauId::Parametres => {
                if let Some(bs) = BoutonSourisAssign::depuis_hote(*bouton) {
                    if let Some(CibleApprentissage::Action(act)) = self.params_ui.apprentissage {
                        let d = Declencheur::souris(bs, Modificateurs::default());
                        let etiq = d.etiquette();
                        self.reglages.assignations.assigner_action(act, d);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                    }
                }
            }
            Evenement::Appui { x, y, bouton: Bouton::Droit } => {
                if pid == PanneauId::Parametres {
                    if let Some(CibleApprentissage::Action(act)) = self.params_ui.apprentissage {
                        let d = Declencheur::souris(BoutonSourisAssign::Droit, Modificateurs::default());
                        let etiq = d.etiquette();
                        self.reglages.assignations.assigner_action(act, d);
                        self.params_ui.apprentissage = None;
                        self.planifier_sauvegarde(false);
                        self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                        return;
                    }
                }
                if let Some(&(z_ent, _, _, _)) = self.geo_fille_entete.get(id) {
                    if z_ent.contient(*x, *y) {
                        if let Some(pc) = PanneauContenu::depuis_id(pid) {
                            self.menu_visu_fille.fermer();
                            self.menu_ctx_fille = MenuContextuel::PanneauDock {
                                ancre: [*x, *y],
                                panneau: pc,
                                est_detache: true,
                            };
                            return;
                        }
                    }
                }
                if pid == PanneauId::Visu {
                    self.menu_ctx_fille.fermer();
                    self.menu_visu_fille.ouvrir(*x, *y);
                } else if pid == PanneauId::Fx {
                    if let Some(rack_id) = clic_droit_panneau_fx(&self.geo_fille_fx, *x, *y) {
                        self.basculer_audio_rack(rack_id);
                    }
                }
            }
            Evenement::Appui { x, y, bouton: Bouton::Gauche } => {
                let (x, y) = (*x, *y);
                if pid == PanneauId::Visu && self.menu_visu_fille.ouvert {
                    let geo_m = self.geo_menu_visu_fille.clone();
                    let act = clic_menu_visu(&geo_m, x, y);
                    self.appliquer_action_menu_visu(act, true);
                    return;
                }
                let menu_ctx_pour_cette_fille = match self.menu_ctx_fille {
                    MenuContextuel::PanneauDock { panneau, .. } => {
                        PanneauContenu::depuis_id(pid) == Some(panneau)
                    }
                    MenuContextuel::PresetsEq { .. } => {
                        matches!(pid, PanneauId::Fx | PanneauId::RackEq)
                    }
                    _ => false,
                };
                if menu_ctx_pour_cette_fille {
                    let geo_c = self.geo_menu_ctx_fille.clone();
                    let act = clic_menu_contextuel(&geo_c, &self.menu_ctx_fille, x, y);
                    self.appliquer_action_menu_contextuel(act, true);
                    return;
                }
                if let Some(&(z_ent, z_epingle, z_ancrer, z_fermer)) = self.geo_fille_entete.get(id) {
                    if z_epingle.contient(x, y) {
                        self.reglages.basculer_epingle_fenetre(pid);
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if z_ancrer.contient(x, y) {
                        self.decorations.cacher();
                        if let Some(rack) = pid.vers_rack() {
                            self.reglages.racks_fx.definir_affichage(rack, AffichageRackFx::Visible);
                            if self.reglages.panneaux.fx == EtatPanneau::Masque {
                                self.reglages.panneaux.fx = EtatPanneau::Ancre;
                            }
                        } else {
                            self.reglages.panneaux.definir(pid, EtatPanneau::Ancre);
                        }
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if z_fermer.contient(x, y) {
                        self.decorations.cacher();
                        if let Some(rack) = pid.vers_rack() {
                            self.reglages.racks_fx.definir_affichage(rack, AffichageRackFx::Masque);
                        } else {
                            self.reglages.panneaux.definir(pid, EtatPanneau::Masque);
                        }
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if !z_ent.contient(x, y) {
                        self.decorations.clic_dehors();
                    }
                } else {
                    self.decorations.clic_dehors();
                }
                match pid {
                    PanneauId::Visu => {
                        if self.geo_fille_visu.zone_ecran.contient(x, y) {
                            let maintenant = Instant::now();
                            let double_clic = self
                                .dernier_clic_visu
                                .is_some_and(|t| maintenant.duration_since(t).as_millis() < 380);
                            self.dernier_clic_visu = Some(maintenant);
                            if double_clic {
                                self.dernier_clic_visu = None;
                                self.reglages.panneaux.visu = EtatPanneau::Ancre;
                                self.basculer_plein_ecran_visu();
                            }
                        }
                    }
                    PanneauId::Fx => {
                        let act_fx = clic_panneau_fx(
                            &self.geo_fille_fx,
                            &self.reglages.eq,
                            &self.reglages.effets,
                            x,
                            y,
                        );
                        let ancre_presets = self.geo_fille_fx.eq.bouton_presets;
                        self.appliquer_action_fx(act_fx, true, ancre_presets, y);
                    }
                    PanneauId::RackEq => {
                        let act = clic_rack_fx_seul(
                            &self.geo_fille_rack_eq,
                            RackFxId::Egaliseur,
                            &self.reglages.eq,
                            &self.reglages.effets,
                            x,
                            y,
                        );
                        let ancre_presets = self.geo_fille_rack_eq.eq.bouton_presets;
                        self.appliquer_action_fx(act, true, ancre_presets, y);
                    }
                    PanneauId::RackSpatial => {
                        let act = clic_rack_fx_seul(
                            &self.geo_fille_rack_spatial,
                            RackFxId::Spatial,
                            &self.reglages.eq,
                            &self.reglages.effets,
                            x,
                            y,
                        );
                        self.appliquer_action_fx(act, true, Zone::default(), y);
                    }
                    PanneauId::RackComp => {
                        let act = clic_rack_fx_seul(
                            &self.geo_fille_rack_comp,
                            RackFxId::Compresseur,
                            &self.reglages.eq,
                            &self.reglages.effets,
                            x,
                            y,
                        );
                        self.appliquer_action_fx(act, true, Zone::default(), y);
                    }
                    PanneauId::RackTonalite => {
                        let act = clic_rack_fx_seul(
                            &self.geo_fille_rack_tonalite,
                            RackFxId::Tonalite,
                            &self.reglages.eq,
                            &self.reglages.effets,
                            x,
                            y,
                        );
                        self.appliquer_action_fx(act, true, Zone::default(), y);
                    }
                    PanneauId::Playlist => {
                        let geo = self.geo_fille_playlist.clone();
                        let _ = self.traiter_clic_playlist(&geo, x, y);
                    }
                    PanneauId::Parametres => {
                        if self.params_ui.info_theme_ouvert.is_some() {
                            let geo_it = self.geo_fille_modale_info_theme.clone();
                            self.traiter_clic_modale_info_theme(&geo_it, x, y, false);
                            return;
                        }
                        let geo = self.geo_fille_params.clone();
                        if self.traiter_clic_parametres(&geo, x, y) {
                            if geo.barre_budget.contient(x, y) {
                                self.glisser_fille_budget = true;
                            } else if geo.barre_teinte.contient(x, y) {
                                self.glisser_fille_teinte = true;
                            } else if geo.barre_glow.l > 0.0 && geo.barre_glow.contient(x, y) {
                                self.glisser_fille_glow = true;
                            } else if geo.barre_grain_papier.l > 0.0
                                && geo.barre_grain_papier.contient(x, y)
                            {
                                self.glisser_fille_grain = true;
                            }
                        }
                    }
                }
            }
            Evenement::Molette { dy, x, y, .. } => match pid {
                PanneauId::Visu => {
                    if self.menu_visu_fille.ouvert
                        && self.geo_menu_visu_fille.zone_liste.contient(*x, *y)
                    {
                        self.menu_visu_fille.defilement += *dy;
                    }
                }
                PanneauId::Playlist => {
                    if self.geo_fille_playlist.zone_liste.contient(*x, *y) {
                        self.playlist_ui.defilement += *dy;
                    }
                }
                PanneauId::Fx => {
                    if let MenuContextuel::PresetsEq { defilement, .. } = &mut self.menu_ctx_fille {
                        if self.geo_menu_ctx_fille.zone_liste.contient(*x, *y) {
                            *defilement += *dy;
                            return;
                        }
                    }
                    if let Some(n) =
                        molette_egaliseur(&self.geo_fille_fx.eq, &self.reglages.eq, *x, *y, *dy)
                    {
                        self.reglages.nom_preset_eq = None;
                        self.reglages.eq = n.clone();
                        self.moteur.regler_eq(n);
                        self.planifier_sauvegarde(false);
                        return;
                    }
                    if let Some(n) = molette_rack_effets(
                        &self.geo_fille_fx.effets,
                        &self.reglages.effets,
                        *x,
                        *y,
                        *dy,
                    ) {
                        self.reglages.effets = n.clone();
                        self.moteur.regler_effets(n);
                        self.planifier_sauvegarde(false);
                    }
                }
                PanneauId::RackEq => {
                    if let MenuContextuel::PresetsEq { defilement, .. } = &mut self.menu_ctx_fille {
                        if self.geo_menu_ctx_fille.zone_liste.contient(*x, *y) {
                            *defilement += *dy;
                            return;
                        }
                    }
                    if let Some(n) = molette_egaliseur(
                        &self.geo_fille_rack_eq.eq,
                        &self.reglages.eq,
                        *x,
                        *y,
                        *dy,
                    ) {
                        self.reglages.nom_preset_eq = None;
                        self.reglages.eq = n.clone();
                        self.moteur.regler_eq(n);
                        self.planifier_sauvegarde(false);
                    }
                }
                PanneauId::RackSpatial => {
                    if let Some(n) = molette_rack_effets(
                        &self.geo_fille_rack_spatial.effets,
                        &self.reglages.effets,
                        *x,
                        *y,
                        *dy,
                    ) {
                        self.reglages.effets = n.clone();
                        self.moteur.regler_effets(n);
                        self.planifier_sauvegarde(false);
                    }
                }
                PanneauId::RackComp => {
                    if let Some(n) = molette_rack_effets(
                        &self.geo_fille_rack_comp.effets,
                        &self.reglages.effets,
                        *x,
                        *y,
                        *dy,
                    ) {
                        self.reglages.effets = n.clone();
                        self.moteur.regler_effets(n);
                        self.planifier_sauvegarde(false);
                    }
                }
                PanneauId::Parametres => {
                    if self.params_ui.info_theme_ouvert.is_some() {
                        return;
                    }
                    if self.geo_fille_params.zone_liste_apparence.contient(*x, *y) {
                        self.params_ui.defilement_apparence += *dy;
                    } else if self.geo_fille_params.zone_liste_systeme.contient(*x, *y) {
                        self.params_ui.defilement_systeme += *dy;
                    } else if self.geo_fille_params.zone_liste_controles.contient(*x, *y) {
                        self.params_ui.defilement_controles += *dy;
                    }
                }
                _ => {}
            },
            Evenement::Touche { nommee, texte, mods } => {
                let t_deco = self.inst_demarrage.elapsed().as_secs_f64();
                if *nommee == Some(Nommee::Echap) && self.decorations.echap(t_deco) {
                    return;
                }
                // La touche de modification (Alt / AltGr) arrive aussi en frappe sans nom ni texte : l'ignorer
                if nommee.is_some() || texte.is_some() {
                    self.decorations.autre_touche(mods.alt);
                }
                if pid == PanneauId::Parametres {
                    if let Some(cible) = self.params_ui.apprentissage {
                        if *nommee == Some(Nommee::Echap) {
                            self.params_ui.apprentissage = None;
                            return;
                        }
                        if let CibleApprentissage::Action(act) = cible {
                            let touche_opt = nommee
                                .and_then(canonique_nommee)
                                .map(str::to_string)
                                .or_else(|| texte.as_deref().and_then(canonique_texte));
                            if let Some(t_can) = touche_opt {
                                let d = Declencheur::clavier_mods(&t_can, *mods);
                                let etiq = d.etiquette();
                                self.reglages.assignations.assigner_action(act, d);
                                self.params_ui.apprentissage = None;
                                self.planifier_sauvegarde(false);
                                self.notifier_statut(format!("{} → {etiq}", act.libelle()));
                            }
                        }
                        return;
                    }
                    if self.params_ui.champ_depot_actif_systeme {
                        if self.gerer_clavier_champ_depot(*nommee, texte.as_deref(), *mods, false) {
                            return;
                        }
                    }
                    if *nommee == Some(Nommee::Echap) {
                        if self.params_ui.info_theme_ouvert.is_some() {
                            self.params_ui.info_theme_ouvert = None;
                            return;
                        }
                        self.reglages.panneaux.parametres = EtatPanneau::Masque;
                        self.planifier_sauvegarde(false);
                        return;
                    }
                }
                if !(pid == PanneauId::Fx || pid == PanneauId::RackEq) {
                    return;
                }
                if *nommee == Some(Nommee::Echap) && self.menu_ctx_fille.est_ouvert() {
                    self.menu_ctx_fille.fermer();
                    return;
                }
                if let MenuContextuel::PresetsEq {
                    saisie_nom,
                    champ_actif: true,
                    ..
                } = &mut self.menu_ctx_fille
                {
                    if *nommee == Some(Nommee::Entree) {
                        self.appliquer_action_menu_contextuel(
                            ActionMenuContextuel::SauverPresetEqPerso,
                            true,
                        );
                    } else if *nommee == Some(Nommee::Retour) {
                        saisie_nom.pop();
                    } else if !mods.ctrl && !mods.alt {
                        let texte_eff = texte
                            .as_deref()
                            .or((*nommee == Some(Nommee::Espace)).then_some(" "));
                        if let Some(t) = texte_eff {
                            if saisie_nom.chars().count() < 28 {
                                saisie_nom.push_str(t);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn zone_fille(&self, id: &str, q: [f32; 2]) -> ZoneFenetre {
        // Quand l'OS affiche ses décorations natives (Windows, KDE classique…), il gère lui-même
        // le déplacement par la barre de titre et le redimensionnement par les bords.
        if fenetre_decoree() {
            return ZoneFenetre::Cliente;
        }
        let sur_bouton_entete = self
            .geo_fille_entete
            .get(id)
            .is_some_and(|&(_, z_epingle, z_ancrer, z_fermer)| {
                z_epingle.contient(q[0], q[1])
                    || z_ancrer.contient(q[0], q[1])
                    || z_fermer.contient(q[0], q[1])
            });
        if !sur_bouton_entete {
            if let Some(bord) = self.bord_redimensionnement_fille(id, q[0], q[1]) {
                return ZoneFenetre::Bord(bord);
            }
        }
        if let Some(&(z_ent, z_epingle, z_ancrer, z_fermer)) = self.geo_fille_entete.get(id) {
            if z_ent.contient(q[0], q[1])
                && !z_epingle.contient(q[0], q[1])
                && !z_ancrer.contient(q[0], q[1])
                && !z_fermer.contient(q[0], q[1])
            {
                return ZoneFenetre::Titre;
            }
        }
        ZoneFenetre::Cliente
    }

    fn curseur_fille(&self, id: &str) -> Curseur {
        let Some(&[x, y]) = self.survol_fille.get(id) else {
            return Curseur::Defaut;
        };
        if let Some(&(_, z_epingle, z_ancrer, z_fermer)) = self.geo_fille_entete.get(id) {
            if z_epingle.contient(x, y) || z_ancrer.contient(x, y) || z_fermer.contient(x, y) {
                return Curseur::Main;
            }
        }
        if let Some(bord) = self.bord_redimensionnement_fille(id, x, y) {
            return match bord {
                Bord::Haut | Bord::Bas => Curseur::RedimV,
                Bord::Gauche | Bord::Droite => Curseur::RedimH,
                Bord::HautGauche | Bord::BasDroite => Curseur::RedimDiagonale,
                Bord::HautDroite | Bord::BasGauche => Curseur::RedimContreDiagonale,
            };
        }
        Curseur::Defaut
    }

    fn position_fille(&mut self, id: &str, x: f32, y: f32) {
        let taille_defaut = if id == ID_FENETRE_THEMES {
            [680.0, 560.0]
        } else if id == ID_FENETRE_DECOS {
            [660.0, 560.0]
        } else if id == ID_FENETRE_EN_LIGNE {
            [680.0, 560.0]
        } else if id == ID_FENETRE_EXPORT {
            [560.0, 440.0]
        } else if id == ID_FENETRE_APROPOS {
            [560.0, 470.0]
        } else {
            PanneauId::depuis_id_fille(id)
                .map(PanneauId::taille_defaut)
                .unwrap_or([540.0, 420.0])
        };
        if self
            .reglages
            .memoriser_position_fille(id, x, y, taille_defaut)
        {
            self.planifier_sauvegarde(false);
        }
    }

    fn fermer_fille(&mut self, id: &str) {
        if id == ID_FENETRE_THEMES {
            self.params_ui.modale_themes_ouverte = false;
            self.fenetre_themes_info = None;
            return;
        }
        if id == ID_FENETRE_DECOS {
            self.params_ui.modale_decos_ouverte = false;
            return;
        }
        if id == ID_FENETRE_EN_LIGNE {
            self.params_ui.modale_en_ligne_ouverte = false;
            self.params_ui.champ_depot_actif_fenetre = false;
            return;
        }
        if id == ID_FENETRE_EXPORT {
            self.traiter_action_export(ActionModaleExport::Fermer);
            return;
        }
        if id == ID_FENETRE_APROPOS {
            self.modale_aide = false;
            return;
        }
        if let Some(pid) = PanneauId::depuis_id_fille(id) {
            // Paramètres est toujours une fenêtre séparée : la fermer la masque (jamais réancrée dans le lecteur)
            if pid == PanneauId::Parametres {
                self.reglages.panneaux.parametres = EtatPanneau::Masque;
                self.params_ui.info_theme_ouvert = None;
                self.params_ui.champ_depot_actif_systeme = false;
                self.params_ui.apprentissage = None;
            } else if let Some(rack) = pid.vers_rack() {
                self.reglages.racks_fx.definir_affichage(rack, AffichageRackFx::Visible);
                if self.reglages.panneaux.fx == EtatPanneau::Masque {
                    self.reglages.panneaux.fx = EtatPanneau::Ancre;
                }
            } else {
                self.reglages.panneaux.definir(pid, EtatPanneau::Ancre);
            }
            self.planifier_sauvegarde(false);
        }
    }
}

/// Lance le sélecteur de fichiers (Fichiers en priorité, repli système) pour ouvrir des pistes ou un dossier.
fn lancer_dialogue_systeme(dossier: bool, depart: Option<&std::path::Path>) -> Vec<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let depart = depart
        .filter(|p| p.is_dir())
        .map(PathBuf::from)
        .or_else(dirs::audio_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = if dossier {
        DemandeDialogue::nouvelle(ModeDialogue::Dossier)
            .titre("Ajouter un dossier audio ou vidéo")
            .libelle_valider("Ajouter ce dossier")
            .dossier_initial(depart)
    } else {
        DemandeDialogue::nouvelle(ModeDialogue::OuvrirPlusieurs)
            .titre("Ouvrir des fichiers audio (ou piste son de vidéo)")
            .libelle_valider("Ouvrir")
            .dossier_initial(depart)
            .filtres(vec![
                FiltreDialogue::nouveau(
                    "Audio, pistes son vidéo et playlists",
                    &[
                        "*.flac", "*.mp3", "*.ogg", "*.opus", "*.wav", "*.m4a", "*.aac", "*.aiff",
                        "*.aif", "*.alac", "*.wma", "*.mka", "*.mp4", "*.m4v", "*.mkv", "*.webm",
                        "*.mov", "*.avi", "*.ogv", "*.wmv", "*.flv", "*.mpg", "*.mpeg", "*.ts",
                        "*.m2ts", "*.mts", "*.vob", "*.3gp", "*.asf", "*.mxf", "*.playlist",
                        "*.m3u", "*.m3u8", "*.pls",
                    ],
                ),
                FiltreDialogue::nouveau(
                    "Vidéo (piste audio)",
                    &[
                        "*.mp4", "*.m4v", "*.mkv", "*.webm", "*.mov", "*.avi", "*.ogv", "*.wmv",
                        "*.flv", "*.mpg", "*.mpeg", "*.ts", "*.m2ts", "*.mts", "*.vob", "*.3gp",
                        "*.asf", "*.mxf",
                    ],
                ),
                FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
            ])
    };

    choisir(&demande).chemins
}

/// Ouvre Fichiers (ou le repli système) pour charger une collection `.playlist` (ou `.m3u8` / `.m3u` / `.pls`).
fn lancer_dialogue_ouvrir_playlist(depart: Option<&std::path::Path>) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dir = depart
        .map(PathBuf::from)
        .or_else(dirs::audio_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Ouvrir)
        .titre("Ouvrir une playlist")
        .libelle_valider("Ouvrir")
        .dossier_initial(dir)
        .filtres(vec![
            FiltreDialogue::nouveau("Playlists Binamp", &["*.playlist", "*.m3u8", "*.m3u", "*.pls"]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre Fichiers (ou le repli système) pour enregistrer la collection courante en `.playlist` (ou `.m3u8`).
fn lancer_dialogue_sauver_playlist(
    depart: Option<&std::path::Path>,
    nom_defaut: &str,
) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let (dossier, nom_initial) = match depart {
        Some(p) if p.is_dir() => (p.to_path_buf(), nom_defaut.to_string()),
        Some(p) => (
            p.parent()
                .map(PathBuf::from)
                .or_else(dirs::audio_dir)
                .or_else(dirs::home_dir)
                .unwrap_or_else(|| PathBuf::from(".")),
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| nom_defaut.to_string()),
        ),
        None => (
            dirs::audio_dir()
                .or_else(dirs::home_dir)
                .unwrap_or_else(|| PathBuf::from(".")),
            nom_defaut.to_string(),
        ),
    };

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Enregistrer)
        .titre("Enregistrer la playlist")
        .libelle_valider("Enregistrer")
        .dossier_initial(dossier)
        .nom_initial(nom_initial)
        .filtres(vec![
            FiltreDialogue::nouveau("Playlist Binamp", &["*.playlist"]),
            FiltreDialogue::nouveau("Playlist M3U8", &["*.m3u8"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour enregistrer une piste convertie (ou extraite d'une vidéo).
fn lancer_dialogue_export_fichier(
    depart: Option<&std::path::Path>,
    nom_defaut: &str,
    format: FormatExportAudio,
) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dossier = depart
        .map(PathBuf::from)
        .or_else(dirs::audio_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let motif = format!("*.{}", format.extension());
    let libelle = format!("Audio {}", format.etiquette());

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Enregistrer)
        .titre("Enregistrer l'audio sous")
        .libelle_valider("Exporter")
        .dossier_initial(dossier)
        .nom_initial(nom_defaut)
        .filtres(vec![
            FiltreDialogue::nouveau(&libelle, &[motif.as_str()]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour choisir le dossier cible de conversion de toute la playlist.
fn lancer_dialogue_export_dossier(depart: Option<&std::path::Path>) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, ModeDialogue};

    let dossier = depart
        .map(PathBuf::from)
        .or_else(dirs::audio_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Dossier)
        .titre("Choisir le dossier de sortie pour la playlist")
        .libelle_valider("Exporter ici")
        .dossier_initial(dossier);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour importer un thème échangeable `.binamptheme`.
fn lancer_dialogue_importer_theme(depart: Option<&std::path::Path>) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dossier = depart
        .filter(|p| p.is_dir())
        .map(PathBuf::from)
        .or_else(|| dossier_themes().filter(|d| d.is_dir()))
        .or_else(dirs::download_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Ouvrir)
        .titre("Importer un thème Binamp (.binamptheme)")
        .libelle_valider("Importer")
        .dossier_initial(dossier)
        .filtres(vec![
            FiltreDialogue::nouveau("Thème Binamp", &["*.binamptheme"]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour exporter le thème actuel au format `.binamptheme`.
fn lancer_dialogue_exporter_theme(
    depart: Option<&std::path::Path>,
    nom_defaut: &str,
) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dossier = depart
        .filter(|p| p.is_dir())
        .map(PathBuf::from)
        .or_else(|| dossier_themes().filter(|d| d.is_dir()))
        .or_else(dirs::desktop_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Enregistrer)
        .titre("Exporter le thème au format .binamptheme")
        .libelle_valider("Exporter")
        .dossier_initial(dossier)
        .nom_initial(nom_defaut)
        .filtres(vec![
            FiltreDialogue::nouveau("Thème Binamp", &["*.binamptheme"]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour importer une décoration échangeable `.binampdeco`.
fn lancer_dialogue_importer_deco(depart: Option<&std::path::Path>) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dossier = depart
        .filter(|p| p.is_dir())
        .map(PathBuf::from)
        .or_else(|| dossier_decos().filter(|d| d.is_dir()))
        .or_else(dirs::download_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Ouvrir)
        .titre("Importer une décoration Binamp (.binampdeco)")
        .libelle_valider("Importer")
        .dossier_initial(dossier)
        .filtres(vec![
            FiltreDialogue::nouveau("Décoration Binamp", &["*.binampdeco"]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour exporter la décoration actuelle au format `.binampdeco`.
fn lancer_dialogue_exporter_deco(
    depart: Option<&std::path::Path>,
    nom_defaut: &str,
) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dossier = depart
        .filter(|p| p.is_dir())
        .map(PathBuf::from)
        .or_else(|| dossier_decos().filter(|d| d.is_dir()))
        .or_else(dirs::desktop_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Enregistrer)
        .titre("Exporter la décoration au format .binampdeco")
        .libelle_valider("Exporter")
        .dossier_initial(dossier)
        .nom_initial(nom_defaut)
        .filtres(vec![
            FiltreDialogue::nouveau("Décoration Binamp", &["*.binampdeco"]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour importer une visualisation échangeable `.binampvisu`.
fn lancer_dialogue_importer_visu(depart: Option<&std::path::Path>) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dossier = depart
        .filter(|p| p.is_dir())
        .map(PathBuf::from)
        .or_else(|| dossier_visus().filter(|d| d.is_dir()))
        .or_else(dirs::download_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Ouvrir)
        .titre("Importer une visualisation Binamp (.binampvisu)")
        .libelle_valider("Importer")
        .dossier_initial(dossier)
        .filtres(vec![
            FiltreDialogue::nouveau("Visualisation Binamp", &["*.binampvisu"]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

/// Ouvre le sélecteur pour exporter la visualisation actuelle au format `.binampvisu`.
fn lancer_dialogue_exporter_visu(
    depart: Option<&std::path::Path>,
    nom_defaut: &str,
) -> Option<PathBuf> {
    use hote::selecteur_fichiers::{choisir, DemandeDialogue, FiltreDialogue, ModeDialogue};

    let dossier = depart
        .filter(|p| p.is_dir())
        .map(PathBuf::from)
        .or_else(|| dossier_visus().filter(|d| d.is_dir()))
        .or_else(dirs::desktop_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let demande = DemandeDialogue::nouvelle(ModeDialogue::Enregistrer)
        .titre("Exporter la visualisation au format .binampvisu")
        .libelle_valider("Exporter")
        .dossier_initial(dossier)
        .nom_initial(nom_defaut)
        .filtres(vec![
            FiltreDialogue::nouveau("Visualisation Binamp", &["*.binampvisu"]),
            FiltreDialogue::nouveau("Tous les fichiers", &["*"]),
        ]);

    choisir(&demande).premier().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use binamp_audio::PrereglageEq;
    use hote::compter_images;
    use std::time::Duration;

    static VERROU_GPU_TEST: Mutex<()> = Mutex::new(());

    fn construire_app_test() -> Option<BinampApp> {
        let _garde = VERROU_GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let fabrique = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            opts.mode_demo = true;
            opts.detacher_initial = vec![PanneauId::Fx, PanneauId::Playlist];
            BinampApp::nouvelle(toile, opts)
        };
        match compter_images(fabrique, 960, 620, 1.0, 0.05, 60.0, &[]) {
            Ok((app, _)) => Some(app),
            Err(e) => {
                eprintln!("sans adaptateur GPU pour test hors écran : {e}");
                None
            }
        }
    }

    #[test]
    fn preset_eq_depuis_fille_motorise_faders_sans_toucher_corps() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        // Mettre l'EQ à plat d'abord pour garantir un vrai déplacement vers Rock
        let plat = PrereglageEq::Plat.reglage_pour_mode(app.reglages.eq.mode_bandes);
        app.reglages.eq = plat.clone();
        app.moteur.regler_eq(plat);
        app.anim_faders_eq = None;
        app.demo = false;

        // Simuler la sélection du preset Rock depuis la fenêtre fille FX (sans jamais toucher la mère)
        app.appliquer_action_menu_contextuel(
            ActionMenuContextuel::ChargerPresetEqIntegre(PrereglageEq::Rock),
            true,
        );
        assert!(app.anim_faders_eq.is_some(), "la motorisation EQ doit démarrer");
        assert!(
            app.prochaine_image().is_some(),
            "prochaine_image doit rester armé pendant la motorisation EQ même hors lecture"
        );

        let attendu = PrereglageEq::Rock.reglage_pour_mode(app.reglages.eq.mode_bandes);
        // Premier pas immédiat côté fille (sans attendre de toucher le corps)
        let _ = app.avancer_etat_partage(None);
        assert!(
            app.reglages
                .eq
                .gains_actifs()
                .iter()
                .any(|g| g.abs() > 0.01),
            "les faders doivent commencer à bouger dès la première image fille"
        );

        // Avancer ~0,6 s par pas de 20 ms uniquement côté fille
        for _ in 0..35 {
            app.derniere_avancee_etat = Instant::now() - Duration::from_millis(20);
            let _ = app.avancer_etat_partage(None);
        }
        assert!(
            app.anim_faders_eq.is_none(),
            "la motorisation EQ doit se terminer proprement"
        );
        for (a, b) in app
            .reglages
            .eq
            .gains_actifs()
            .iter()
            .zip(attendu.gains_actifs().iter())
        {
            assert!(
                (a - b).abs() < 1e-3,
                "fader attendu {b} dB, obtenu {a} dB"
            );
        }
    }

    #[test]
    fn focus_fille_ne_stoppe_pas_les_animations_du_corps_ni_des_effets() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        assert_eq!(app.reglages.panneaux.visu, EtatPanneau::Ancre);
        assert_eq!(app.reglages.panneaux.fx, EtatPanneau::Detache);
        assert_eq!(app.reglages.panneaux.playlist, EtatPanneau::Detache);

        // Perte de focus de la mère quand la souris passe sur Effets ou Playlist détachés
        app.focus(false);
        assert!(
            app.prochaine_image().is_some(),
            "les animations doivent continuer quand la mère perd le focus au profit d'une fille"
        );

        // Retour de focus sur la fille
        app.focus(true);
        assert!(app.prochaine_image().is_some());

        // Quand tout est caché (mère ET filles), le rendu s'arrête bien
        app.visible(false);
        assert!(app.prochaine_image().is_none());
        // Dès qu'une partie redevient visible, les animations reprennent
        app.visible(true);
        assert!(app.prochaine_image().is_some());
    }

    #[test]
    fn fenetre_catalogue_themes_souvre_et_se_ferme_comme_fille() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_THEMES));
        app.params_ui.modale_themes_ouverte = true;
        assert!(app.filles().iter().any(|f| f.id == ID_FENETRE_THEMES));
        app.fermer_fille(ID_FENETRE_THEMES);
        assert!(!app.params_ui.modale_themes_ouverte);
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_THEMES));
    }

    #[test]
    fn fenetre_catalogue_decos_souvre_et_se_ferme_comme_fille() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_DECOS));
        app.params_ui.modale_decos_ouverte = true;
        assert!(app.filles().iter().any(|f| f.id == ID_FENETRE_DECOS));
        app.fermer_fille(ID_FENETRE_DECOS);
        assert!(!app.params_ui.modale_decos_ouverte);
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_DECOS));
    }

    #[test]
    fn fenetre_catalogue_en_ligne_et_champ_depot_github() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_EN_LIGNE));
        assert_eq!(app.reglages.depot_modules_github, DEPOT_MODULES_OFFICIEL);

        // En mode hors-ligne, l'ouverture est refusée et aucune requête n'est lancée
        app.reglages.reseau_autorise = false;
        app.ouvrir_catalogue_en_ligne(FiltreCatalogueEnLigne::Theme);
        assert!(!app.params_ui.modale_en_ligne_ouverte);

        // Avec le réseau autorisé, la fenêtre fille se déclare et se ferme proprement
        app.reglages.reseau_autorise = true;
        app.params_ui.modale_en_ligne_ouverte = true;
        assert!(app.filles().iter().any(|f| f.id == ID_FENETRE_EN_LIGNE));

        // Édition du dépôt GitHub dans Paramètres › Système
        app.params_ui.champ_depot_actif_systeme = true;
        assert!(app.gerer_clavier_champ_depot(None, Some("a"), Modificateurs::CTRL, false));
        assert!(app.params_ui.champ_depot_texte.is_empty());
        assert!(app.gerer_clavier_champ_depot(
            None,
            Some("alice/packs-binamp"),
            Modificateurs::default(),
            false
        ));
        assert!(app.gerer_clavier_champ_depot(
            Some(Nommee::Entree),
            None,
            Modificateurs::default(),
            false
        ));
        assert_eq!(app.reglages.depot_modules_github, "alice/packs-binamp");
        assert!(!app.params_ui.champ_depot_actif_systeme);

        app.fermer_fille(ID_FENETRE_EN_LIGNE);
        assert!(!app.params_ui.modale_en_ligne_ouverte);
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_EN_LIGNE));
    }

    #[test]
    fn fenetre_parametres_flotte_en_fille_et_mode_reduit_sans_bouton_barre_haute() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        // Plus aucun bouton « LÉGER » dans la barre supérieure
        assert_eq!(app.geo_haut.leger.l, 0.0);

        // Ouvrir Paramètres l'ouvre toujours comme vraie fenêtre séparée flottant sur le bureau
        assert_eq!(app.reglages.panneaux.parametres, EtatPanneau::Masque);
        assert!(!app.filles().iter().any(|f| f.id == PanneauId::Parametres.id_fille()));
        app.reglages.panneaux.basculer_visibilite(PanneauId::Parametres);
        assert_eq!(app.reglages.panneaux.parametres, EtatPanneau::Detache);
        assert!(app.filles().iter().any(|f| f.id == PanneauId::Parametres.id_fille()));

        // Fermer la fenêtre Paramètres la masque (sans la réancrer dans la fenêtre mère)
        app.fermer_fille(PanneauId::Parametres.id_fille());
        assert_eq!(app.reglages.panneaux.parametres, EtatPanneau::Masque);
        assert!(!app.filles().iter().any(|f| f.id == PanneauId::Parametres.id_fille()));
    }

    #[test]
    fn premiere_ouverture_corps_seul_et_taille_auto_sans_zone_vide() {
        let _garde = VERROU_GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let fabrique = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            // Sans mode_demo : simule exactement une première installation / première ouverture
            BinampApp::nouvelle(toile, opts)
        };
        let Ok((mut app, _)) = compter_images(fabrique, 860, 266, 1.0, 0.05, 60.0, &[]) else {
            return;
        };
        assert_eq!(app.reglages.panneaux.visu, EtatPanneau::Masque);
        assert_eq!(app.reglages.panneaux.fx, EtatPanneau::Masque);
        assert_eq!(app.reglages.panneaux.playlist, EtatPanneau::Masque);
        assert_eq!(app.taille_fenetre, [860.0, 266.0]);

        // Vider toute demande résiduelle puis ajouter la Playlist → doit agrandir la hauteur
        let _ = hote::prendre_demande_fenetre();
        app.reglages.panneaux.playlist = EtatPanneau::Ancre;
        app.synchroniser_taille_auto(860.0, 266.0);
        match hote::prendre_demande_fenetre() {
            Some(DemandeFenetre::Taille(w, h)) => {
                assert_eq!(w, 860);
                assert!(h > 500, "hauteur agrandie attendue avec Playlist, obtenu {h}");
            }
            autre => panic!("DemandeFenetre::Taille attendue à l'ajout de Playlist, obtenu {autre:?}"),
        }

        // Retirer la Playlist → doit replier immédiatement la fenêtre au corps seul (266 px)
        app.reglages.panneaux.playlist = EtatPanneau::Masque;
        app.synchroniser_taille_auto(860.0, 590.0);
        assert_eq!(
            hote::prendre_demande_fenetre(),
            Some(DemandeFenetre::Taille(860, 266)),
            "le retrait de toutes les vues doit replier la fenêtre sur le corps seul sans zone vide"
        );
    }

    #[test]
    fn fenetres_export_et_apropos_souvrent_et_se_ferment_comme_filles() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_EXPORT));
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_APROPOS));

        app.ouvrir_modale_export(Some(PorteeExport::PisteCourante));
        assert!(app.filles().iter().any(|f| f.id == ID_FENETRE_EXPORT));
        app.fermer_fille(ID_FENETRE_EXPORT);
        assert!(!app.modale_export.ouverte);
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_EXPORT));

        app.modale_aide = true;
        assert!(app.filles().iter().any(|f| f.id == ID_FENETRE_APROPOS));
        app.fermer_fille(ID_FENETRE_APROPOS);
        assert!(!app.modale_aide);
        assert!(!app.filles().iter().any(|f| f.id == ID_FENETRE_APROPOS));
    }

    #[test]
    fn theme_hifi_bouton_play_est_plus_gros_que_les_autres() {
        let _garde = VERROU_GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let fabrique = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            opts.mode_demo = true;
            opts.style_theme_initial = Some(StyleTheme::Hifi);
            BinampApp::nouvelle(toile, opts)
        };
        let Ok((app, _)) = compter_images(fabrique, 960, 620, 1.0, 0.05, 60.0, &[]) else {
            return;
        };
        let g = &app.geo_transport;
        assert!(
            g.lecture.l > g.precedent.l * 1.25 && g.lecture.h > g.precedent.h * 1.25,
            "bouton Play Hi-Fi ({:.1}×{:.1}) doit être nettement plus gros que Précédent ({:.1}×{:.1})",
            g.lecture.l,
            g.lecture.h,
            g.precedent.l,
            g.precedent.h
        );
        assert!(g.lecture.l > g.stop.l * 1.25 && g.lecture.l > g.suivant.l * 1.25);
        // Pas de chevauchement avec Précédent, Stop ni le knob PAN en dessous
        assert!(g.precedent.droite() < g.lecture.x, "Précédent ne doit pas chevaucher Play");
        assert!(g.lecture.droite() < g.stop.x, "Play ne doit pas chevaucher Stop");
        assert!(
            g.lecture.bas() < g.barre_balance.y,
            "Play ({:.1}) ne doit pas chevaucher le knob PAN ({:.1})",
            g.lecture.bas(),
            g.barre_balance.y
        );
    }

    #[test]
    fn theme_kinetik_constellation_oeil_play_et_volume_vertical() {
        let _garde = VERROU_GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let fabrique = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            opts.mode_demo = true;
            opts.style_theme_initial = Some(StyleTheme::Kinetik);
            opts.palette_kinetik_initiale = Some(PaletteKinetik::NeonShibuya);
            BinampApp::nouvelle(toile, opts)
        };
        let Ok((app, _)) = compter_images(fabrique, 1280, 780, 1.0, 0.05, 60.0, &[]) else {
            return;
        };
        let g = &app.geo_transport;
        let av = g.anneau_volume.expect("anneau circulaire Volume attendu en Kinétik");
        let ab = g.anneau_balance.expect("anneau circulaire Pan attendu en Kinétik");
        let ao = g.anneau_onde.expect("forme d'onde concentrique attendue en Kinétik");
        // Décoration et les 3 anneaux doivent être concentriques autour du centre
        assert!((g.disque.centre[0] - ao.centre[0]).abs() < 1.0);
        assert!((g.disque.centre[1] - ao.centre[1]).abs() < 1.0);
        assert!((av.centre[0] - ao.centre[0]).abs() < 1.0);
        assert!((ab.centre[0] - ao.centre[0]).abs() < 1.0);
        assert!(ao.rayon_ext < av.rayon_int, "l'onde concentrique est à l'intérieur des anneaux Volume/Pan");
        // Gros logos sur les deux ailes de part et d'autre du noyau concentrique
        assert!(g.lecture.droite() < ao.centre[0], "Play est dans l'aile gauche");
        assert!(g.suivant.x > ao.centre[0], "Suivant est dans l'aile droite");
        assert!(g.bouton_ouvrir.x > ao.centre[0], "Ouvrir est dans l'aile droite");
    }

    #[test]
    fn gpu_reconstruit_recree_textures_sans_interrompre_etat_ni_panneaux() {
        let _garde = VERROU_GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());

        struct EnveloppeGpu {
            app: BinampApp,
            images: usize,
            reconstruit: bool,
            spectro_avant: bool,
            spectro_juste_apres: bool,
            pochette_recreee: bool,
            metal_recree: bool,
        }

        impl Application for EnveloppeGpu {
            fn image(
                &mut self,
                toile: &mut Toile,
                img: &mut Image,
                taille: Taille,
                dt: f32,
            ) -> bool {
                self.images += 1;
                if self.images == 2 && !self.reconstruit {
                    self.spectro_avant = self.app.visu_mere.spectro.a_texture_gpu();
                    self.app.gpu_reconstruit(toile);
                    self.reconstruit = true;
                    self.spectro_juste_apres = self.app.visu_mere.spectro.a_texture_gpu();
                    self.pochette_recreee = self.app.texture_pochette.is_some()
                        && self.app.texture_pochette_carree.is_some();
                    self.metal_recree = self.app.textures_metal.is_some();
                }
                let suite = self.app.image(toile, img, taille, dt);
                suite || self.images < 3
            }
        }

        let fabrique = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            opts.mode_demo = true;
            opts.style_theme_initial = Some(StyleTheme::Hifi);
            opts.mode_visu_initial = Some(ModeVisualiseur::Spectrogramme);
            opts.detacher_initial = vec![PanneauId::Fx, PanneauId::Playlist];
            let mut app = BinampApp::nouvelle(toile, opts);
            app.reglages.volume = 0.62;
            EnveloppeGpu {
                app,
                images: 0,
                reconstruit: false,
                spectro_avant: false,
                spectro_juste_apres: true,
                pochette_recreee: false,
                metal_recree: false,
            }
        };

        let Ok((env, _)) = compter_images(fabrique, 960, 620, 1.0, 0.12, 60.0, &[]) else {
            return;
        };

        assert!(env.reconstruit, "gpu_reconstruit doit avoir été exécuté");
        assert!(env.spectro_avant, "la texture spectrogramme devait exister avant perte GPU");
        assert!(
            !env.spectro_juste_apres,
            "gpu_reconstruit doit oublier la texture périmée du spectrogramme"
        );
        assert!(
            env.app.visu_mere.spectro.a_texture_gpu(),
            "le spectrogramme doit recréer sa texture GPU aux images suivantes"
        );
        assert!(env.pochette_recreee, "les textures de pochette doivent être recréées");
        assert!(env.metal_recree, "les textures Hi-Fi doivent être recréées");
        // État applicatif, volume, playlist et disposition des panneaux préservés
        assert!((env.app.reglages.volume - 0.62).abs() < 1e-4);
        assert!(!env.app.playlist.est_vide());
        assert_eq!(env.app.reglages.panneaux.visu, EtatPanneau::Ancre);
        assert_eq!(env.app.reglages.panneaux.fx, EtatPanneau::Detache);
        assert_eq!(env.app.reglages.panneaux.playlist, EtatPanneau::Detache);
    }

    #[test]
    fn arbre_acces_valide_json_et_actions_transport_volume_recherche() {
        use hote::acces::{arbre_vers_json, verifier_arbre};
        use hote::accesskit::{Action, ActionData, ActionRequest, Role, TreeId};

        let Some(mut app) = construire_app_test() else {
            return;
        };
        app.demo = false;
        app.reglages.volume = 0.50;
        let taille = Taille {
            largeur: 960.0,
            hauteur: 620.0,
            densite: 1.0,
        };

        let arbre = app.arbre_acces(taille);
        let anomalies = verifier_arbre(&arbre);
        assert!(
            anomalies.is_empty(),
            "l'arbre AccessKit ne doit contenir aucune anomalie : {anomalies:?}"
        );

        let json = arbre_vers_json(&arbre);
        assert!(!json.trim().is_empty(), "le JSON AccessKit ne doit pas être vide");
        let valeur: serde_json::Value =
            serde_json::from_str(&json).expect("arbre_vers_json doit produire un JSON valide");
        assert!(valeur["nombre_noeuds"].as_u64().unwrap_or(0) >= 12);

        // Vérifier présence des curseurs Volume et Position (Role::Slider + numeric_value)
        let noeud_vol = arbre
            .nodes
            .iter()
            .find(|(id, _)| *id == ID_VOLUME)
            .map(|(_, n)| n)
            .expect("nœud Volume attendu");
        assert_eq!(noeud_vol.role(), Role::Slider);
        assert_eq!(noeud_vol.numeric_value(), Some(50.0));

        let noeud_pos = arbre
            .nodes
            .iter()
            .find(|(id, _)| *id == ID_POSITION)
            .map(|(_, n)| n)
            .expect("nœud Position attendu");
        assert_eq!(noeud_pos.role(), Role::Slider);
        assert!(noeud_pos.numeric_value().is_some());

        // Focus sur la recherche
        app.action_acces(ActionRequest {
            action: Action::Focus,
            target_tree: TreeId::ROOT,
            target_node: ID_RECHERCHE,
            data: None,
        });
        assert!(app.playlist_ui.filtre_actif);
        let arbre_focus = app.arbre_acces(taille);
        assert_eq!(arbre_focus.focus, ID_RECHERCHE);
        assert!(verifier_arbre(&arbre_focus).is_empty());

        // SetValue sur la recherche
        app.action_acces(ActionRequest {
            action: Action::SetValue,
            target_tree: TreeId::ROOT,
            target_node: ID_RECHERCHE,
            data: Some(ActionData::Value("nocturne".into())),
        });
        assert_eq!(app.playlist_ui.filtre, "nocturne");

        // Increment / Decrement sur le Volume
        app.action_acces(ActionRequest {
            action: Action::Increment,
            target_tree: TreeId::ROOT,
            target_node: ID_VOLUME,
            data: None,
        });
        assert!((app.reglages.volume - 0.55).abs() < 1e-4);

        app.action_acces(ActionRequest {
            action: Action::Decrement,
            target_tree: TreeId::ROOT,
            target_node: ID_VOLUME,
            data: None,
        });
        assert!((app.reglages.volume - 0.50).abs() < 1e-4);

        // Click sur Lecture/Pause et Aléatoire
        app.playlist.index_courant = None;
        app.action_acces(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: ID_BTN_PLAY_PAUSE,
            data: None,
        });
        assert_eq!(
            app.playlist.index_courant,
            Some(0),
            "Click sur Lecture/Pause doit lancer la piste courante"
        );

        let alea_avant = app.playlist.aleatoire;
        app.action_acces(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: ID_BTN_ALEATOIRE,
            data: None,
        });
        assert_eq!(app.playlist.aleatoire, !alea_avant);
    }

    #[test]
    fn nommee_espace_bascule_lecture_hors_saisie_et_reste_texte_dans_filtre() {
        let Some(mut app) = construire_app_test() else {
            return;
        };
        app.demo = false;

        // 1. Dans le filtre de playlist : Nommee::Espace (même sans texte) écrit un espace sans lancer PlayPause
        app.playlist.index_courant = None;
        app.playlist_ui.filtre = "bach".into();
        app.playlist_ui.filtre_actif = true;
        app.evenement(&Evenement::Touche {
            nommee: Some(Nommee::Espace),
            texte: None,
            mods: Modificateurs::default(),
        });
        assert_eq!(app.playlist_ui.filtre, "bach ");
        assert_eq!(
            app.playlist.index_courant, None,
            "Espace dans le filtre ne doit pas déclencher Lecture/Pause"
        );

        // 2. Hors champ de saisie : Nommee::Espace (sans texte) déclenche PlayPause
        app.playlist_ui.filtre_actif = false;
        app.evenement(&Evenement::Touche {
            nommee: Some(Nommee::Espace),
            texte: None,
            mods: Modificateurs::default(),
        });
        assert_eq!(
            app.playlist.index_courant,
            Some(0),
            "Nommee::Espace hors saisie doit déclencher Lecture/Pause"
        );

        // 3. Nommee::Espace + texte: Some(" ") ne doit pas exécuter l'action deux fois
        let alea_avant = app.playlist.aleatoire;
        app.reglages.assignations.assigner_action(
            ActionRaccourci::Aleatoire,
            Declencheur::clavier(" "),
        );
        app.evenement(&Evenement::Touche {
            nommee: Some(Nommee::Espace),
            texte: Some(" ".into()),
            mods: Modificateurs::default(),
        });
        assert_eq!(
            app.playlist.aleatoire, !alea_avant,
            "Nommee::Espace + texte espace doit déclencher l'action exactement une fois"
        );
    }

    #[test]
    fn theme_nothing_portrait_disque_rouge_et_taille_auto() {
        let _garde = VERROU_GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        // 1. Taille idéale en portrait pour Nothing corps seul et passage automatique portrait <-> paysage
        let mut r = ReglagesBinamp::default();
        r.appliquer_style_theme(StyleTheme::Nothing);
        assert!(r.style_theme.est_portrait());
        let [w_port, h_port] = r.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            false,
            false,
        );
        assert!(
            h_port > w_port && (w_port - 410.0).abs() < 2.0,
            "Nothing corps seul doit être en format portrait 410×h (obtenu {w_port}×{h_port})"
        );
        // Avec une vue ancrée, Nothing bascule en 2 colonnes (corps portrait à gauche + vues à droite)
        r.panneaux.playlist = EtatPanneau::Ancre;
        let [w_avec_vues, h_avec_vues] = r.taille_fenetre_ideale(
            ReglagesBinamp::LARGEUR_1COL_DEFAUT,
            ReglagesBinamp::LARGEUR_2COL_DEFAUT,
            false,
            false,
        );
        assert!(
            w_avec_vues >= 860.0 && h_avec_vues >= h_port,
            "Nothing avec vues ancrées doit placer les vues à droite du lecteur portrait ({w_avec_vues}×{h_avec_vues})"
        );

        // 2. Rendu hors écran complet en Nothing portrait (corps seul 410×650)
        let fabrique = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            opts.mode_demo = true;
            opts.style_theme_initial = Some(StyleTheme::Nothing);
            let mut app = BinampApp::nouvelle(toile, opts);
            app.reglages.panneaux.visu = EtatPanneau::Masque;
            app.reglages.panneaux.fx = EtatPanneau::Masque;
            app.reglages.panneaux.playlist = EtatPanneau::Masque;
            app.reglages.panneaux.parametres = EtatPanneau::Masque;
            app
        };
        let Ok((mut app, _)) = compter_images(fabrique, 410, 650, 1.0, 0.05, 60.0, &[]) else {
            return;
        };

        assert!(
            app.geo_transport.disque.rayon >= 50.0,
            "le disque rouge Nothing doit être bien dimensionné en portrait (rayon={})",
            app.geo_transport.disque.rayon
        );
        assert!(
            app.geo_transport.lecture.l >= 44.0
                && app.geo_transport.forme_onde.l >= 280.0
                && app.geo_transport.barre_volume.l >= 100.0
                && app.geo_transport.barre_balance.l >= 100.0,
            "toutes les zones interactives du transport portrait Nothing doivent être valides"
        );
        // Vérifier que les boutons de la barre supérieure ne se chevauchent pas à 410 px de large
        assert!(
            app.geo_haut.playlist.droite() <= app.geo_haut.params.x,
            "la barre supérieure compacte à 410 px ne doit présenter aucun chevauchement ({:?} vs {:?})",
            app.geo_haut.playlist,
            app.geo_haut.params
        );

        // 3. Basculer de Nothing (portrait) vers Classique (paysage) redimensionne automatiquement
        let _ = hote::prendre_demande_fenetre();
        app.reglages.appliquer_style_theme(StyleTheme::Classique);
        app.rafraichir_theme();
        app.synchroniser_taille_auto(410.0, 650.0);
        match hote::prendre_demande_fenetre() {
            Some(DemandeFenetre::Taille(w, h)) => {
                assert!(w > h, "le retour en thème Classique doit repasser en paysage ({w}×{h})");
            }
            autre => panic!("DemandeFenetre::Taille attendue au retour paysage, obtenu {autre:?}"),
        }
    }

    #[test]
    fn theme_golden_hifi_champagne_chrome_eq_et_double_volume() {
        let _garde = VERROU_GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        // 1. Paquet officiel JSON valide et dispos complètes Golden Hi-Fi
        let brut = include_str!("../../../themes/golden-hifi.binamptheme");
        let fichier = FichierTheme::depuis_json(brut).expect("golden-hifi.binamptheme valide");
        assert_eq!(fichier.style, StyleTheme::GoldenHifi);
        assert_eq!(fichier.nom, "Golden Hi-Fi");
        let modules = fichier.modules.as_ref().expect("modules Golden Hi-Fi");
        assert_eq!(
            modules.compresseur,
            Some(binamp_visuel::DispositionCompresseur::GoldenHifi)
        );
        assert_eq!(
            modules.stereo,
            Some(binamp_visuel::DispositionStereo::GoldenHifi)
        );
        assert_eq!(
            modules.tonalite,
            Some(binamp_visuel::DispositionTonalite::GoldenHifi)
        );
        assert_eq!(
            modules.visualisation,
            Some(binamp_visuel::DispositionVisu::GoldenHifi)
        );

        // 2. Rendu hors écran Sombre (Or Champagne) avec tous les racks FX et la Visualisation Golden Hi-Fi
        let fabrique_sombre = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            opts.mode_demo = true;
            opts.forcer_sombre = true;
            opts.style_theme_initial = Some(StyleTheme::GoldenHifi);
            let mut app = BinampApp::nouvelle(toile, opts);
            for id in RackFxId::TOUS {
                app.reglages.racks_fx.definir_affichage(id, AffichageRackFx::Visible);
            }
            app.reglages.effets.compresseur.actif = true;
            app.reglages.effets.spatial.actif = true;
            app
        };
        let Ok((app_s, _)) = compter_images(fabrique_sombre, 1440, 920, 1.0, 0.05, 60.0, &[]) else {
            return;
        };
        assert_eq!(
            app_s.theme.disposition_compresseur(),
            binamp_visuel::DispositionCompresseur::GoldenHifi
        );
        assert_eq!(
            app_s.theme.disposition_stereo(),
            binamp_visuel::DispositionStereo::GoldenHifi
        );
        assert_eq!(
            app_s.theme.disposition_tonalite(),
            binamp_visuel::DispositionTonalite::GoldenHifi
        );
        assert_eq!(
            app_s.theme.disposition_visu(),
            binamp_visuel::DispositionVisu::GoldenHifi
        );
        assert!(
            app_s.textures_metal.and_then(|j| j.sprites.golden).is_some(),
            "les sprites PBR Golden Hi-Fi doivent être générés en mode Sombre"
        );
        assert!(
            app_s.geo_transport.volume_rotatif
                && app_s.geo_transport.barre_volume.l >= 60.0
                && app_s.geo_transport.barre_volume_secondaire.h >= 30.0
                && app_s.geo_transport.lecture.l >= 30.0
                && app_s.geo_transport.forme_onde.l >= 100.0,
            "toutes les commandes Or Champagne (gros knob, fader volume, transport, piste) doivent être valides"
        );
        assert!(
            app_s.geo_fx.effets.comp_presets.iter().all(|(z, _)| z.l >= 20.0 && z.h >= 12.0),
            "les 6 presets du Compresseur Golden Hi-Fi doivent être cliquables"
        );
        assert!(
            app_s.geo_fx.effets.curseurs.len() >= 10,
            "les 7 contrôles Compresseur + 3 contrôles Imagerie Stéréo Golden Hi-Fi doivent être actifs (obtenu {})",
            app_s.geo_fx.effets.curseurs.len()
        );
        assert!(
            app_s.geo_fx.tonalite.bouton_raz.l >= 20.0 && app_s.geo_fx.tonalite.bouton_raz.h >= 10.0,
            "le bouton RAZ du rack Tonalité Golden Hi-Fi doit être positionné"
        );
        assert!(
            app_s.geo_visu.zone_ecran.l >= 80.0 && app_s.geo_visu.zone_ecran.h >= 60.0,
            "la zone d'écran du cadre Visualisation Golden Hi-Fi doit être valide"
        );

        // 3. Rendu hors écran Clair (Chrome & Or) avec tous les racks FX et Visualisation
        let fabrique_clair = |toile: &mut Toile, _| {
            let mut opts = OptionsApp::default();
            opts.sans_services = true;
            opts.mode_demo = true;
            opts.forcer_clair = true;
            opts.style_theme_initial = Some(StyleTheme::GoldenHifi);
            let mut app = BinampApp::nouvelle(toile, opts);
            for id in RackFxId::TOUS {
                app.reglages.racks_fx.definir_affichage(id, AffichageRackFx::Visible);
            }
            app.reglages.effets.compresseur.actif = true;
            app.reglages.effets.spatial.actif = true;
            app
        };
        let Ok((app_c, _)) = compter_images(fabrique_clair, 1440, 920, 1.0, 0.05, 60.0, &[]) else {
            return;
        };
        assert!(
            !app_c.geo_transport.volume_rotatif
                && app_c.geo_transport.barre_volume.l >= 80.0
                && app_c.geo_transport.forme_onde.l >= 200.0,
            "les commandes Chrome & Or (piste TRACK POSITION, cartouche VOLUME horizontal) doivent être valides"
        );
        assert!(
            app_c.geo_fx.effets.curseurs.len() >= 10
                && app_c.geo_fx.tonalite.bouton_raz.l >= 20.0
                && app_c.geo_visu.zone_ecran.l >= 80.0,
            "les racks FX et la Visualisation Golden Hi-Fi doivent aussi être valides en mode Clair"
        );
    }
}
