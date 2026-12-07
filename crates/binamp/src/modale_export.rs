//! Fenêtre dédiée « Enregistrer sous / Convertir audio » :
//! convertit la piste courante, un fichier audio/vidéo du disque ou toute la playlist
//! vers n'importe quel format (FLAC, WAV 16/24 bits, AIFF, MP3 320k, OGG, OPUS, M4A)
//! avec extraction directe de l'audio pour les vidéos, traitement en flux des gros fichiers,
//! télémétrie temps réel (étape, progression, vitesse, ETA, taille) et annulation immédiate.

use binamp_audio::{EtapeExport, FormatExportAudio};
use binamp_biblio::formater_duree;
use binamp_visuel::{
    bouton_texte, cadre, cadre_theme, ligne, onglet_minimal, rect, texte, texte_centre,
    texte_droite, tronquer, StyleTheme, ThemeBinamp, Zone,
};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use toile::{Couleur, Image, Toile};

/// Portée de l'export / conversion audio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PorteeExport {
    #[default]
    PisteCourante,
    PlaylistComplete,
    FichierExterne,
}

/// Informations lisibles sur la source sélectionnée pour l'export.
#[derive(Clone, Debug, Default)]
pub struct InfosSourceExport {
    pub nom: String,
    pub est_video: bool,
    pub taille_octets: Option<u64>,
    pub duree_sec: f64,
}

/// Avancement temps réel détaillé de la tâche d'export en arrière-plan.
#[derive(Clone, Debug, Default)]
pub struct ProgresExport {
    pub en_cours: bool,
    pub annulation_demandee: bool,
    pub index_piste: usize,
    pub total_pistes: usize,
    pub nom_piste: String,
    pub etape: EtapeExport,
    pub progression_piste: Option<f32>,
    pub duree_traitee_sec: f64,
    pub duree_totale_sec: f64,
    pub octets_ecrits: u64,
    pub vitesse_x: f32,
    pub est_video: bool,
    pub message_fin: Option<String>,
    pub detail_fin: Option<String>,
    pub erreur: Option<String>,
}

/// État persistant de la fenêtre Enregistrer sous / Conversion.
pub struct EtatModaleExport {
    pub ouverte: bool,
    pub portee: PorteeExport,
    pub fichier_externe: Option<PathBuf>,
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
            fichier_externe: None,
            format,
            appliquer_fx: false,
            progres: Arc::new(Mutex::new(ProgresExport::default())),
            annule: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Géométrie interactive de la fenêtre Enregistrer sous / Conversion.
#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleExport {
    pub fermer: Zone,
    pub bouton_piste: Zone,
    pub bouton_playlist: Zone,
    pub bouton_fichier_externe: Zone,
    pub formats: Vec<(Zone, FormatExportAudio)>,
    pub bouton_fx_source: Zone,
    pub bouton_fx_appliquer: Zone,
    pub bouton_lancer: Zone,
    pub bouton_annuler: Zone,
}

/// Action déclenchée par un clic dans la fenêtre Export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionModaleExport {
    Aucune,
    Fermer,
    ChoisirPortee(PorteeExport),
    ParcourirFichierExterne,
    ChoisirFormat(FormatExportAudio),
    ChoisirFx(bool),
    Lancer,
    AnnulerExport,
}

/// Peint l'interface complète de la fenêtre dédiée « Enregistrer sous / Convertir » dans `zone`.
#[allow(clippy::too_many_arguments)]
pub fn peindre_fenetre_export(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    etat: &EtatModaleExport,
    source_active: Option<&InfosSourceExport>,
    nb_pistes_playlist: usize,
    temps_anim: f32,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleExport {
    let mut geo = GeometrieModaleExport::default();
    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));
    let ri = zone.retrait(14.0);
    if ri.l < 220.0 || ri.h < 220.0 {
        return geo;
    }

    let mut cy = ri.y;
    let prog = etat.progres.lock().map(|g| g.clone()).unwrap_or_default();

    // 1. Portée : Piste courante | Playlist complète | Autre fichier audio/vidéo
    texte(
        toile,
        img,
        rep,
        "[ SOURCE AUDIO / VIDÉO ]",
        &theme.police_mono,
        9.0,
        700.0,
        ri.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 15.0;
    let gap_s = 6.0;
    let w_ext = 128.0_f32.min(ri.l * 0.28);
    let w_deux = ((ri.l - w_ext - 2.0 * gap_s) * 0.5).max(80.0);
    geo.bouton_piste = Zone::new(ri.x, cy, w_deux, 24.0);
    geo.bouton_playlist = Zone::new(geo.bouton_piste.droite() + gap_s, cy, w_deux, 24.0);
    geo.bouton_fichier_externe = Zone::new(
        geo.bouton_playlist.droite() + gap_s,
        cy,
        (ri.droite() - (geo.bouton_playlist.droite() + gap_s)).max(76.0),
        24.0,
    );

    let lbl_pl = format!("PLAYLIST ({nb_pistes_playlist})");
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_piste,
        "PISTE COURANTE",
        etat.portee == PorteeExport::PisteCourante,
        sur(geo.bouton_piste),
        !prog.en_cours,
        8.6,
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
        8.6,
        densite,
    );
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.bouton_fichier_externe,
        "AUTRE FICHIER…",
        etat.portee == PorteeExport::FichierExterne,
        sur(geo.bouton_fichier_externe),
        !prog.en_cours,
        8.6,
        densite,
    );
    cy += 30.0;

    // Carte d'identité de la source (nom, badge VIDÉO → EXTRACTION AUDIO, taille & durée)
    let z_src = Zone::new(ri.x, cy, ri.l, 42.0);
    cadre_theme(
        img,
        rep,
        theme,
        z_src,
        theme.surface_ecran.alpha(if theme.full_theme_actif() { 0.78 } else { 1.0 }),
        theme.bord,
        1.0,
        theme.rayon_bouton.min(8.0),
    );
    let src_in = z_src.retrait(8.0);
    if etat.portee == PorteeExport::PlaylistComplete {
        texte(
            toile,
            img,
            rep,
            &format!("Export par lot : {nb_pistes_playlist} piste(s) de la playlist active"),
            &theme.police_sans,
            10.0,
            600.0,
            src_in.x,
            src_in.y + 1.0,
            theme.texte,
            densite,
        );
        texte(
            toile,
            img,
            rep,
            "Les vidéos présentes dans la playlist auront automatiquement leur piste audio extraite.",
            &theme.police_sans,
            8.8,
            500.0,
            src_in.x,
            src_in.y + 16.0,
            theme.texte_secondaire,
            densite,
        );
    } else if let Some(info) = source_active {
        let badge_txt = if info.est_video {
            "VIDÉO → AUDIO"
        } else {
            "AUDIO"
        };
        let w_badge = if info.est_video { 102.0 } else { 52.0 };
        let z_badge = Zone::new(src_in.droite() - w_badge, src_in.y + 1.0, w_badge, 17.0);
        rect(
            img,
            rep,
            z_badge,
            if info.est_video {
                theme.accent
            } else {
                theme.surface_haute
            },
        );
        texte_centre(
            toile,
            img,
            rep,
            badge_txt,
            &theme.police_mono,
            7.8,
            700.0,
            z_badge,
            if info.est_video {
                theme.bouton_texte_survol
            } else {
                theme.texte_secondaire
            },
            densite,
        );
        let max_c = ((src_in.l - w_badge - 10.0) / 6.2).max(16.0) as usize;
        texte(
            toile,
            img,
            rep,
            &tronquer(&info.nom, max_c),
            &theme.police_sans,
            10.2,
            600.0,
            src_in.x,
            src_in.y,
            theme.texte,
            densite,
        );
        let mut details = Vec::new();
        if let Some(t) = info.taille_octets {
            details.push(formater_taille_si(t));
            if t >= 150 * 1024 * 1024 {
                details.push("gros fichier · traitement en flux continu".into());
            }
        }
        if info.duree_sec > 0.1 {
            details.push(format!("durée {}", formater_duree(info.duree_sec)));
        }
        if info.est_video {
            details.push("piste son séparée directement".into());
        }
        let ligne_det = if details.is_empty() {
            "Prêt à convertir dans le format choisi.".into()
        } else {
            details.join(" · ")
        };
        texte(
            toile,
            img,
            rep,
            &ligne_det,
            &theme.police_sans,
            8.8,
            500.0,
            src_in.x,
            src_in.y + 16.0,
            theme.texte_secondaire,
            densite,
        );
    } else {
        texte(
            toile,
            img,
            rep,
            "Aucune piste sélectionnée — cliquez sur « AUTRE FICHIER… » pour choisir un média.",
            &theme.police_sans,
            9.5,
            500.0,
            src_in.x,
            src_in.y + 6.0,
            theme.texte_secondaire,
            densite,
        );
    }
    cy += 52.0;

    // 2. Format de sortie : 8 formats en grille 2×4 propre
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
    cy += 15.0;
    let gap_f = 5.0;
    let bw_f = ((ri.l - 3.0 * gap_f) / 4.0).floor();
    let bw_f_der = (ri.l - 3.0 * gap_f - 3.0 * bw_f).max(48.0);
    for (i, fmt) in FormatExportAudio::TOUS.into_iter().enumerate() {
        let col = i % 4;
        let lig = i / 4;
        let w_cur = if col == 3 { bw_f_der } else { bw_f };
        let zf = Zone::new(
            ri.x + col as f32 * (bw_f + gap_f),
            cy + lig as f32 * 27.0,
            w_cur,
            23.0,
        );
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
    cy += 55.0;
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
    cy += 20.0;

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
    cy += 15.0;
    let bw_p = (ri.l - 8.0) * 0.5;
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
        8.8,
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
        8.8,
        densite,
    );
    cy += 32.0;

    ligne(img, rep, ri.x, cy, ri.droite(), cy, theme.bord, 1.0);
    cy += 10.0;

    // 4. Retour utilisateur temps réel (progression, vitesse, ETA, taille, annulation) ou lancement
    if prog.en_cours {
        let total = prog.total_pistes.max(1);
        let etape_txt = if prog.annulation_demandee {
            "Annulation en cours et nettoyage du fichier partiel…".to_string()
        } else {
            prog.etape.etiquette(etat.format)
        };
        let titre_lot = if total > 1 {
            format!(
                "[{}/{}] {}",
                (prog.index_piste + 1).min(total),
                total,
                tronquer(&prog.nom_piste, 42)
            )
        } else {
            tronquer(&prog.nom_piste, 48)
        };
        texte(
            toile,
            img,
            rep,
            &etape_txt,
            &theme.police_mono,
            9.0,
            700.0,
            ri.x,
            cy,
            if prog.annulation_demandee {
                Couleur([242, 136, 72, 255])
            } else {
                theme.accent
            },
            densite,
        );
        if let Some(p_piste) = prog.progression_piste {
            let global = ((prog.index_piste as f32 + p_piste.clamp(0.0, 1.0)) / total as f32)
                .clamp(0.0, 1.0);
            texte_droite(
                toile,
                img,
                rep,
                &format!("{:.0} %", global * 100.0),
                &theme.police_mono,
                9.5,
                700.0,
                Zone::new(ri.x, cy - 1.0, ri.l, 14.0),
                0.0,
                theme.texte,
                densite,
            );
        }
        cy += 15.0;
        texte(
            toile,
            img,
            rep,
            &titre_lot,
            &theme.police_sans,
            9.2,
            500.0,
            ri.x,
            cy,
            theme.texte_secondaire,
            densite,
        );
        cy += 15.0;

        // Barre de progression (déterminée ou ruban animé si durée source inconnue)
        let z_bar = Zone::new(ri.x, cy, ri.l, 16.0);
        cadre(img, rep, z_bar, theme.surface_ecran, theme.bord_fort, 1.0);
        let ib = z_bar.retrait(2.0);
        if let Some(p_piste) = prog.progression_piste {
            let global = ((prog.index_piste as f32 + p_piste.clamp(0.0, 1.0)) / total as f32)
                .clamp(0.0, 1.0);
            rect(img, rep, Zone::new(ib.x, ib.y, ib.l * global, ib.h), theme.accent);
        } else {
            let w_seg = (ib.l * 0.28).max(24.0);
            let t = (temps_anim * 0.55).fract();
            let x_seg = ib.x + t * (ib.l - w_seg).max(0.0);
            rect(img, rep, Zone::new(x_seg, ib.y, w_seg, ib.h), theme.accent);
        }
        cy += 21.0;

        // Télémétrie détaillée : durée traitée / totale · vitesse × · ETA · taille écrite
        let mut stats = Vec::new();
        if prog.duree_traitee_sec > 0.05 {
            if prog.duree_totale_sec > 0.1 {
                stats.push(format!(
                    "{} / {}",
                    formater_duree(prog.duree_traitee_sec),
                    formater_duree(prog.duree_totale_sec)
                ));
            } else {
                stats.push(format!("{} traitées", formater_duree(prog.duree_traitee_sec)));
            }
        }
        if prog.vitesse_x > 0.2 {
            stats.push(format!("{:.1}×", prog.vitesse_x));
            if prog.duree_totale_sec > prog.duree_traitee_sec + 1.0 {
                let restant_sec =
                    (prog.duree_totale_sec - prog.duree_traitee_sec) / prog.vitesse_x as f64;
                if restant_sec.is_finite() && restant_sec >= 0.5 {
                    stats.push(format!("~{} restant", formater_duree(restant_sec)));
                }
            }
        }
        if prog.octets_ecrits > 0 {
            stats.push(formater_taille_si(prog.octets_ecrits));
        }
        let ligne_stats = if stats.is_empty() {
            "Initialisation du flux de décodage…".to_string()
        } else {
            stats.join("  ·  ")
        };
        texte(
            toile,
            img,
            rep,
            &ligne_stats,
            &theme.police_mono,
            8.5,
            500.0,
            ri.x,
            cy,
            theme.texte_secondaire,
            densite,
        );

        let y_btn = (ri.bas() - 28.0).max(cy + 18.0);
        geo.bouton_annuler = Zone::new(ri.x, y_btn, ri.l, 28.0);
        bouton_texte(
            toile,
            img,
            rep,
            theme,
            geo.bouton_annuler,
            if prog.annulation_demandee {
                "ANNULATION EN COURS…"
            } else {
                "ANNULER LE TRAITEMENT"
            },
            false,
            !prog.annulation_demandee && sur(geo.bouton_annuler),
            !prog.annulation_demandee,
            9.5,
            densite,
        );
    } else {
        if let Some(ref err) = prog.erreur {
            texte(
                toile,
                img,
                rep,
                &tronquer(err, 76),
                &theme.police_sans,
                9.2,
                600.0,
                ri.x,
                cy,
                Couleur([238, 86, 82, 255]),
                densite,
            );
        } else if let Some(ref ok) = prog.message_fin {
            texte(
                toile,
                img,
                rep,
                &tronquer(ok, 76),
                &theme.police_mono,
                9.2,
                700.0,
                ri.x,
                cy,
                theme.accent,
                densite,
            );
            if let Some(ref det) = prog.detail_fin {
                texte(
                    toile,
                    img,
                    rep,
                    &tronquer(det, 84),
                    &theme.police_sans,
                    8.8,
                    500.0,
                    ri.x,
                    cy + 16.0,
                    theme.texte_secondaire,
                    densite,
                );
            }
        } else {
            let note = if source_active.is_some_and(|s| s.est_video)
                && etat.portee != PorteeExport::PlaylistComplete
            {
                "La piste audio de la vidéo sera séparée et convertie en flux continu (annulable à tout moment)."
            } else {
                "Traitement en flux continu adapté aux gros fichiers, annulable à tout moment."
            };
            texte(
                toile,
                img,
                rep,
                note,
                &theme.police_sans,
                8.8,
                500.0,
                ri.x,
                cy,
                theme.texte_secondaire,
                densite,
            );
            let _ = cy;
        }

        let peut_lancer = etat.format.disponible()
            && match etat.portee {
                PorteeExport::PisteCourante | PorteeExport::FichierExterne => {
                    source_active.is_some()
                }
                PorteeExport::PlaylistComplete => nb_pistes_playlist > 0,
            };
        let lbl_go = match etat.portee {
            PorteeExport::PlaylistComplete => "CHOISIR LE DOSSIER ET EXPORTER LA PLAYLIST…",
            _ if source_active.is_some_and(|s| s.est_video) => {
                "EXTRAIRE L'AUDIO ET ENREGISTRER SOUS…"
            }
            _ => "ENREGISTRER SOUS / CONVERTIR…",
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
            9.4,
            densite,
        );
    }

    let _ = StyleTheme::Papier;
    geo
}

pub fn clic_modale_export(geo: &GeometrieModaleExport, x: f32, y: f32) -> ActionModaleExport {
    if geo.fermer.l > 0.0 && geo.fermer.contient(x, y) {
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
    if geo.bouton_fichier_externe.l > 0.0 && geo.bouton_fichier_externe.contient(x, y) {
        return ActionModaleExport::ParcourirFichierExterne;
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

/// Formate une taille de fichier en unités SI normalisées (o, Kio, Mio, Gio).
pub fn formater_taille_si(octets: u64) -> String {
    const KIO: f64 = 1024.0;
    const MIO: f64 = 1024.0 * 1024.0;
    const GIO: f64 = 1024.0 * 1024.0 * 1024.0;
    let v = octets as f64;
    if v >= GIO {
        format!("{:.2} Gio", v / GIO)
    } else if v >= MIO {
        format!("{:.1} Mio", v / MIO)
    } else if v >= KIO {
        format!("{:.1} Kio", v / KIO)
    } else {
        format!("{octets} o")
    }
}
