//! Modale flottante « Enregistrer sous / Convertir audio » :
//! convertit la piste courante ou toute la playlist dans un autre format (FLAC, WAV 16/24 bits,
//! MP3 320k, OGG, OPUS, M4A) ou extrait proprement la piste audio d'un fichier vidéo,
//! avec option d'application du Rack FX et barre de progression en tâche de fond.

use binamp_audio::FormatExportAudio;
use binamp_visuel::{
    bouton_texte, cadre, cadre_theme, entete_modale, ligne, ombre_portee_theme, onglet_minimal,
    rect, texte, texte_centre, ModeTheme, StyleTheme, ThemeBinamp, Zone,
};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use toile::{Couleur, Image, Toile};

/// Portée de l'export audio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PorteeExport {
    #[default]
    PisteCourante,
    PlaylistComplete,
}

/// Avancement temps réel de la tâche d'export en arrière-plan.
#[derive(Clone, Debug, Default)]
pub struct ProgresExport {
    pub en_cours: bool,
    pub index_piste: usize,
    pub total_pistes: usize,
    pub nom_piste: String,
    pub progression_piste: f32,
    pub message_fin: Option<String>,
    pub erreur: Option<String>,
}

/// État persistant de la modale Export / Conversion.
pub struct EtatModaleExport {
    pub ouverte: bool,
    pub portee: PorteeExport,
    pub format: FormatExportAudio,
    pub appliquer_fx: bool,
    pub progres: Arc<Mutex<ProgresExport>>,
    pub annule: Arc<AtomicBool>,
}

impl Default for EtatModaleExport {
    fn default() -> Self {
        let format = if FormatExportAudio::Flac.disponible() {
            FormatExportAudio::Flac
        } else {
            FormatExportAudio::Wav16
        };
        Self {
            ouverte: false,
            portee: PorteeExport::PisteCourante,
            format,
            appliquer_fx: false,
            progres: Arc::new(Mutex::new(ProgresExport::default())),
            annule: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Géométrie interactive de la modale Export.
#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleExport {
    pub boite: Zone,
    pub fermer: Zone,
    pub bouton_piste: Zone,
    pub bouton_playlist: Zone,
    pub formats: Vec<(Zone, FormatExportAudio)>,
    pub bouton_fx_source: Zone,
    pub bouton_fx_appliquer: Zone,
    pub bouton_lancer: Zone,
    pub bouton_annuler: Zone,
}

/// Action déclenchée par un clic dans la modale Export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionModaleExport {
    Aucune,
    Fermer,
    ChoisirPortee(PorteeExport),
    ChoisirFormat(FormatExportAudio),
    ChoisirFx(bool),
    Lancer,
    AnnulerExport,
}

#[allow(clippy::too_many_arguments)]
pub fn peindre_modale_export(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    etat: &EtatModaleExport,
    nom_piste_courante: Option<&str>,
    nb_pistes_playlist: usize,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleExport {
    let mut geo = GeometrieModaleExport::default();
    let clair = theme.mode == ModeTheme::Clair;
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));

    rect(
        img,
        rep,
        ecran,
        Couleur([0, 0, 0, if clair { 44 } else { 112 }]),
    );

    let mw = 510.0_f32.min((ecran.l - 32.0).max(280.0));
    let mh = 310.0_f32.min((ecran.h - 32.0).max(240.0));
    let boite = Zone::new((ecran.l - mw) * 0.5, (ecran.h - mh) * 0.5, mw, mh);
    geo.boite = boite;

    ombre_portee_theme(img, rep, theme, boite);
    cadre_theme(img, rep, theme, boite, theme.surface, theme.bord_fort, 1.2, theme.rayon_panneau);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, Zone::new(boite.x, boite.y, boite.l, 2.0), theme.accent);
    }

    let z_ent = Zone::new(boite.x, boite.y + 2.0, boite.l, 28.0);
    geo.fermer = entete_modale(
        toile,
        img,
        rep,
        theme,
        z_ent,
        "EX",
        "[ ENREGISTRER SOUS · CONVERTIR / EXTRAIRE AUDIO ]",
        survol,
        densite,
    );

    let ri = Zone::new(boite.x + 14.0, z_ent.bas() + 12.0, boite.l - 28.0, boite.bas() - z_ent.bas() - 24.0);
    let mut cy = ri.y;
    let prog = etat.progres.lock().map(|g| g.clone()).unwrap_or_default();

    // 1. Portée : Piste courante vs Toute la playlist
    texte(
        toile,
        img,
        rep,
        "[ SOURCE À EXPORTER ]",
        &theme.police_mono,
        9.0,
        700.0,
        ri.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 16.0;
    let bw_p = (ri.l - 8.0) * 0.5;
    geo.bouton_piste = Zone::new(ri.x, cy, bw_p, 24.0);
    geo.bouton_playlist = Zone::new(ri.x + bw_p + 8.0, cy, bw_p, 24.0);
    let lbl_piste = match nom_piste_courante {
        Some(n) if !n.is_empty() => format!("PISTE COURANTE"),
        _ => "PISTE COURANTE (AUCUNE)".to_string(),
    };
    let lbl_pl = format!("TOUTE LA PLAYLIST ({nb_pistes_playlist})");
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_piste,
        &lbl_piste,
        etat.portee == PorteeExport::PisteCourante,
        sur(geo.bouton_piste),
        !prog.en_cours,
        9.0,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_playlist,
        &lbl_pl,
        etat.portee == PorteeExport::PlaylistComplete,
        sur(geo.bouton_playlist),
        !prog.en_cours,
        9.0,
        densite,
    );
    cy += 34.0;

    // 2. Format de sortie
    texte(
        toile,
        img,
        rep,
        "[ FORMAT DE SORTIE ]",
        &theme.police_mono,
        9.0,
        700.0,
        ri.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 16.0;
    let nb_f = FormatExportAudio::TOUS.len();
    let gap_f = 4.0;
    let bw_f = ((ri.l - (nb_f as f32 - 1.0) * gap_f) / nb_f as f32).max(38.0);
    for (i, fmt) in FormatExportAudio::TOUS.into_iter().enumerate() {
        let zf = Zone::new(ri.x + i as f32 * (bw_f + gap_f), cy, bw_f, 24.0);
        let dispo = fmt.disponible();
        onglet_minimal(
            toile,
            img,
            rep,
            theme,
            zf,
            fmt.etiquette(),
            etat.format == fmt,
            !prog.en_cours && dispo && sur(zf),
            densite,
        );
        if !dispo {
            rect(img, rep, zf, theme.surface.alpha(0.55));
        }
        geo.formats.push((zf, fmt));
    }
    cy += 28.0;
    let desc_fmt = if etat.format.disponible() {
        etat.format.description().to_string()
    } else {
        format!(
            "{} — ffmpeg introuvable sur ce poste (choisissez WAV 16/24 bits)",
            etat.format.description()
        )
    };
    texte(
        toile,
        img,
        rep,
        &desc_fmt,
        &theme.police_sans,
        9.0,
        500.0,
        ri.x,
        cy,
        theme.texte_secondaire,
        densite,
    );
    cy += 22.0;

    // 3. Traitement Rack FX
    texte(
        toile,
        img,
        rep,
        "[ TRAITEMENT RACK FX ]",
        &theme.police_mono,
        9.0,
        700.0,
        ri.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 16.0;
    geo.bouton_fx_source = Zone::new(ri.x, cy, bw_p, 24.0);
    geo.bouton_fx_appliquer = Zone::new(ri.x + bw_p + 8.0, cy, bw_p, 24.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_fx_source,
        "AUDIO SOURCE (BRUT)",
        !etat.appliquer_fx,
        sur(geo.bouton_fx_source),
        !prog.en_cours,
        9.0,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_fx_appliquer,
        "APPLIQUER EQ / FX",
        etat.appliquer_fx,
        sur(geo.bouton_fx_appliquer),
        !prog.en_cours,
        9.0,
        densite,
    );
    cy += 34.0;

    ligne(img, rep, ri.x, cy, ri.droite(), cy, theme.bord, 1.0);
    cy += 10.0;

    // 4. Progression ou boutons d'action
    if prog.en_cours {
        let total = prog.total_pistes.max(1);
        let global = ((prog.index_piste as f32 + prog.progression_piste.clamp(0.0, 1.0)) / total as f32)
            .clamp(0.0, 1.0);
        let txt_p = format!(
            "EXPORT {}/{} · {} ({:.0}%)",
            (prog.index_piste + 1).min(total),
            total,
            prog.nom_piste,
            global * 100.0
        );
        texte(
            toile,
            img,
            rep,
            &txt_p,
            &theme.police_mono,
            9.0,
            600.0,
            ri.x,
            cy,
            theme.texte,
            densite,
        );
        cy += 16.0;
        let z_bar = Zone::new(ri.x, cy, ri.l, 16.0);
        cadre(img, rep, z_bar, theme.surface_ecran, theme.bord, 1.0);
        let ib = z_bar.retrait(2.0);
        rect(img, rep, Zone::new(ib.x, ib.y, ib.l * global, ib.h), theme.accent);
        cy += 24.0;

        geo.bouton_annuler = Zone::new(ri.droite() - 120.0, cy, 120.0, 26.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_annuler,
            "ANNULER",
            false,
            sur(geo.bouton_annuler),
            true,
            9.5,
            densite,
        );
    } else {
        if let Some(ref err) = prog.erreur {
            texte(
                toile,
                img,
                rep,
                err,
                &theme.police_sans,
                9.0,
                600.0,
                ri.x,
                cy,
                Couleur([238, 76, 76, 255]),
                densite,
            );
            cy += 18.0;
        } else if let Some(ref ok) = prog.message_fin {
            texte(
                toile,
                img,
                rep,
                ok,
                &theme.police_mono,
                9.0,
                600.0,
                ri.x,
                cy,
                theme.accent,
                densite,
            );
            cy += 18.0;
        }

        let peut_lancer = etat.format.disponible()
            && match etat.portee {
                PorteeExport::PisteCourante => nom_piste_courante.is_some(),
                PorteeExport::PlaylistComplete => nb_pistes_playlist > 0,
            };
        let lbl_go = match etat.portee {
            PorteeExport::PisteCourante => "CHOISIR LE FICHIER ET EXPORTER",
            PorteeExport::PlaylistComplete => "CHOISIR LE DOSSIER ET EXPORTER",
        };
        geo.bouton_lancer = Zone::new(ri.x, ri.bas() - 28.0, ri.l, 28.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_lancer,
            lbl_go,
            peut_lancer,
            peut_lancer && sur(geo.bouton_lancer),
            peut_lancer,
            9.5,
            densite,
        );
        let _ = cy;
    }

    if !prog.en_cours && prog.erreur.is_none() && prog.message_fin.is_none() {
        let info_bas = match (etat.portee, nom_piste_courante) {
            (PorteeExport::PisteCourante, Some(nom)) => format!("Piste : {nom}"),
            (PorteeExport::PlaylistComplete, _) => {
                format!("Convertit {nb_pistes_playlist} piste(s) dans un dossier cible.")
            }
            _ => "Sélectionnez ou chargez une piste pour l'exporter.".to_string(),
        };
        texte_centre(
            toile,
            img,
            rep,
            &info_bas,
            &theme.police_sans,
            9.0,
            500.0,
            Zone::new(ri.x, ri.bas() - 52.0, ri.l, 18.0),
            theme.texte_discret,
            densite,
        );
    }

    geo
}

pub fn clic_modale_export(geo: &GeometrieModaleExport, x: f32, y: f32) -> ActionModaleExport {
    if geo.fermer.contient(x, y) || !geo.boite.contient(x, y) {
        return ActionModaleExport::Fermer;
    }
    if geo.bouton_annuler.l > 0.0 && geo.bouton_annuler.contient(x, y) {
        return ActionModaleExport::AnnulerExport;
    }
    if geo.bouton_piste.l > 0.0 && geo.bouton_piste.contient(x, y) {
        return ActionModaleExport::ChoisirPortee(PorteeExport::PisteCourante);
    }
    if geo.bouton_playlist.l > 0.0 && geo.bouton_playlist.contient(x, y) {
        return ActionModaleExport::ChoisirPortee(PorteeExport::PlaylistComplete);
    }
    for &(zf, fmt) in &geo.formats {
        if zf.l > 0.0 && zf.contient(x, y) && fmt.disponible() {
            return ActionModaleExport::ChoisirFormat(fmt);
        }
    }
    if geo.bouton_fx_source.l > 0.0 && geo.bouton_fx_source.contient(x, y) {
        return ActionModaleExport::ChoisirFx(false);
    }
    if geo.bouton_fx_appliquer.l > 0.0 && geo.bouton_fx_appliquer.contient(x, y) {
        return ActionModaleExport::ChoisirFx(true);
    }
    if geo.bouton_lancer.l > 0.0 && geo.bouton_lancer.contient(x, y) {
        return ActionModaleExport::Lancer;
    }
    ActionModaleExport::Aucune
}
