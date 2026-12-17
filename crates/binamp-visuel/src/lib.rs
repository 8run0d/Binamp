//! `binamp-visuel` — composants graphiques natifs BVue de la brique audio.
//!
//! Fournit le thème minimalisme militaire paramétrable, le disque rotatif interactif multi-échelles,
//! dix visualisations audio avec six palettes chromatiques, le module Visualisation autonome,
//! l'égaliseur 10 bandes, les commandes de lecture (mode complet et mode léger) et la façade
//! d'aperçu audio `ApercuAudio` réutilisable par Fichiers (GFB) et Eiko.

/// Identifiant d'application badgeant les modules visuels partagés par Binamp (V03.30).
pub const MODULE_VISU_BADGE: &str = "Binamp";
/// Version d'interface du module de visualisations partageable.
pub const MODULE_VISU_VERSION: u32 = 1;

pub mod apercu_audio;
pub mod carte_perforee;
pub mod cassette;
pub mod deco;
pub mod dessin;
pub mod disque;
pub mod effets;
pub mod eq;
pub mod fx_fichier;
pub mod golden_hifi;
pub mod hifi_pbr;
pub mod kinetik;
pub mod lecteur_vertical;
pub mod metal;
pub mod nothing;
pub mod papier;
pub mod paquet;
pub mod rack_fx;
pub mod theme;
pub mod tonalite;
pub mod transport;
pub mod visu;

pub use apercu_audio::{ActionApercu, ApercuAudio, StyleApercu};
pub use carte_perforee::{
    peindre_carte_perforee, peindre_miniature_carte_perforee, EtatCartePerforee,
    GeometrieCartePerforee, StyleCartePerforee,
};
pub use cassette::{peindre_cassette, GeometrieCassette, StyleCassette};
pub use deco::{
    FichierDeco, PaletteDecoPerso, StyleLecteurVertical, TypeDecoration, EXTENSION_DECO,
    VERSION_SCHEMA_DECO,
};
pub use dessin::{
    adoucir_jaquette_fond, bouton_texte, cadre, cadre_arrondi, cadre_materiel, cadre_theme,
    coins_visee, enregistrer_polices, entete_modale, entete_panneau, grip_perfore, ligne,
    lueur_rect, ombre_portee, ombre_portee_theme, onglet_minimal, peindre_fond_jaquette_full_theme,
    peindre_logo_binamp, poignet_redim_perfore, rect, rect_arrondi, rect_theme, texte,
    texte_centre, texte_droite, tronquer, Zone,
};
pub use disque::{
    peindre_disque, peindre_disque_avec_titre, peindre_disque_complet, EtatDisque, GeometrieDisque,
    OptionsDisque, StyleDisque, VITESSE_ANGULAIRE_BASE,
};
pub use effets::{
    clic_rack_effets, glisser_potard_effet, molette_rack_effets, peindre_corps_compresseur,
    peindre_corps_spatial, valeur_norm_effet, CurseurEffetActif, GeometrieEffets,
};
pub use eq::{
    clic_egaliseur, glisser_egaliseur, molette_egaliseur, peindre_egaliseur,
    peindre_egaliseur_interne, ActionEq, CurseurEqActif, GeometrieEq,
};
pub use fx_fichier::{CiblePackFx, FichierFx, EXTENSION_FX, VERSION_SCHEMA_FX};
pub use golden_hifi::{
    mettre_a_jour_sprites_golden_hifi, peindre_barre_legere_golden_hifi,
    peindre_cadre_playlist_golden_hifi, peindre_compresseur_golden_hifi,
    peindre_egaliseur_golden_hifi, peindre_spatial_golden_hifi, peindre_tonalite_golden_hifi,
    peindre_transport_golden_hifi, JeuSpritesGoldenHifi,
};
pub use hifi_pbr::{
    largeur_texte_dot_matrix, mettre_a_jour_sprites_hifi, peindre_sprite, peindre_sprite_teinte,
    peindre_texte_dot_matrix, JeuSpritesHifi, SourceJaquette,
};
pub use kinetik::AnneauCirculaire;
pub use nothing::{
    largeur_texte_ndot, peindre_barre_legere_nothing, peindre_fond_nothing,
    peindre_icone_pixel_nothing, peindre_lecteur_rouge_nothing, peindre_ligne_pointillee_nothing,
    peindre_texte_ndot, peindre_texte_ndot_centre, peindre_texte_ndot_droite,
    peindre_transport_nothing, IconePixelNothing,
};
pub use lecteur_vertical::{peindre_lecteur_vertical, GeometrieLecteurVertical};
pub use metal::{
    finaliser_cadre_tele_uhd, finaliser_cadre_visu_golden_hifi, mettre_a_jour_textures_metal,
    peindre_brossage_plaque_hifi, peindre_corps_bouton_hifi, peindre_ecran_verre_hifi,
    peindre_finition_plaque_hifi, peindre_fond_alu, peindre_fond_alu_alpha, peindre_vis_hifi,
    preparer_cadre_tele_uhd, preparer_cadre_visu_golden_hifi, JeuTexturesMetal, TAILLE_TUILE_METAL,
};
pub use papier::{
    mettre_a_jour_textures_papier, peindre_grain_ecriture_papier, peindre_lumiere_papier,
    peindre_papier_millimetre, peindre_pate_papier, peindre_pate_papier_alpha,
    peindre_postit_photo, peindre_reglure_calepin, peindre_relief_papier, JeuTexturesPapier,
    NiveauPapier, TextureEcriture, TAILLE_TUILE_PAPIER,
};
pub use paquet::{
    calcul_neuf_tranches, calcul_rect_et_uv_fond, deballer_paquet, decoder_image_rgba, ecrire_zip,
    est_archive_zip, indice_frame_sprite, lire_zip, peindre_bouton_sprite, peindre_calques_media,
    peindre_filmstrip, peindre_fond_media, peindre_neuf_tranches, uv_planche_sprites,
    AncrageCalque, BanqueMediasGpu, CadreNeufTranches, CalqueMedia, FondImage, MediasPaquet,
    ModeAjustementImage, PiloteAnimation, PlanCalque, PlancheSprites, ReactiviteAudioCalque,
    RessourcesPaquet, SpriteControle, TextureMedia,
};
pub use rack_fx::{
    clic_droit_panneau_fx, clic_panneau_fx, clic_rack_fx_seul, peindre_panneau_fx,
    peindre_rack_fx_seul, ActionPanneauFx, AffichageRackFx, EtatRacksFx, GeometrieEnteteRack,
    GeometriePanneauFx, GeometrieRackSeul, RackFxId,
};
pub use theme::{
    contraste_wcag, luminance_relative, melanger, AccentPreset, AccentThemePerso, BudgetGraphique,
    CommandeTransport, DispositionCompresseur, DispositionEq, DispositionPlaylist,
    DispositionStereo, DispositionTonalite, DispositionTransport, DispositionTransportPerso,
    DispositionVisu, FichierTheme, ModeTheme, ModuleSkin, ModulesTheme, PaletteClimatTheme,
    PaletteKinetik, PalettePiste, StyleTheme, ThemeBinamp, ACCENTS_GOLDEN_HIFI, ACCENTS_HIFI,
    ACCENTS_KINETIK, ACCENTS_NOTHING, ACCENTS_PAPIER, ACCENTS_PROPOSES, EXTENSION_THEME,
    INDEX_ACCENT_DEFAUT, VERSION_SCHEMA_THEME,
};
pub use tonalite::{peindre_corps_tonalite, GeometrieTonalite};
pub use transport::{
    echantillonner_pochette_oled_16x16, peindre_barre_legere, peindre_popover_vitesse,
    peindre_transport, vitesse_depuis_x, DonneesTransport, GeometrieLegere,
    GeometriePopoverVitesse, GeometrieTransport,
};
pub use visu::{
    peindre_barre_navigation, peindre_forme_onde_piste, peindre_mini_spectre, peindre_module_visu,
    peindre_visualiseur, peindre_vumetres, peindre_vumetres_verticaux, CategorieVisu,
    ConfigShowcase, CouleursVisu, CouleursVisuPerso, EtatVisualiseur, FichierVisu, GeometrieVisu,
    ModeFormeOnde, ModeRotationVisu, ModeVisualiseur, PaletteVisu, SpectrogrammeGpu,
    EXTENSION_VISU, VERSION_SCHEMA_VISU,
};
