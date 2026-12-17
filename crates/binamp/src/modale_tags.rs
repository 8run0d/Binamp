//! Modales superposées avec ombre portée : Fiche & Éditeur de tags média, et Aide raccourcis.

use binamp_audio::InfosFlux;
use binamp_biblio::{
    ecrire_tags, formater_duree, scanner_metadonnees, EditionTags, MetadonneesCompletes, Piste,
};
use binamp_visuel::{
    bouton_texte, cadre, cadre_theme, ligne, ombre_portee_theme, peindre_logo_binamp, rect, texte,
    tronquer, ModeTheme, StyleTheme, ThemeBinamp, Zone,
};
use std::path::PathBuf;
use toile::{Couleur, Image, Toile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChampTag {
    Titre,
    Artiste,
    Album,
    Genre,
    Annee,
}

impl ChampTag {
    pub const TOUS: [ChampTag; 5] = [
        Self::Titre,
        Self::Artiste,
        Self::Album,
        Self::Genre,
        Self::Annee,
    ];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::Titre => "TITRE",
            Self::Artiste => "ARTISTE",
            Self::Album => "ALBUM",
            Self::Genre => "GENRE",
            Self::Annee => "ANNÉE",
        }
    }

    pub fn suivant(self) -> Self {
        match self {
            Self::Titre => Self::Artiste,
            Self::Artiste => Self::Album,
            Self::Album => Self::Genre,
            Self::Genre => Self::Annee,
            Self::Annee => Self::Titre,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EtatModaleTags {
    pub ouverte: bool,
    pub chemin: Option<PathBuf>,
    pub index_piste: Option<usize>,
    pub meta: MetadonneesCompletes,
    pub taille_octets: Option<u64>,
    pub bits_par_echantillon: Option<u32>,
    pub titre: String,
    pub artiste: String,
    pub album: String,
    pub genre: String,
    pub annee: String,
    pub champ_actif: Option<ChampTag>,
    pub statut: Option<String>,
    pub modifie: bool,
}

impl EtatModaleTags {
    pub fn ouvrir_pour_piste(
        &mut self,
        index: usize,
        piste: &Piste,
        infos_flux: Option<&InfosFlux>,
        demo: bool,
    ) {
        self.ouverte = true;
        self.index_piste = Some(index);
        self.chemin = Some(piste.chemin.clone());
        self.champ_actif = Some(ChampTag::Titre);
        self.statut = None;
        self.modifie = false;
        self.taille_octets = if demo {
            Some(37_280_000)
        } else {
            std::fs::metadata(&piste.chemin).ok().map(|m| m.len())
        };
        self.bits_par_echantillon = if demo {
            Some(24)
        } else {
            infos_flux.and_then(|i| i.bits_par_echantillon)
        };

        let mut meta = if demo {
            MetadonneesCompletes {
                titre: piste.titre.clone(),
                artiste: piste.artiste.clone(),
                album: piste.album.clone(),
                genre: "Électroacoustique".into(),
                compositeur: "Atelier Modulaire".into(),
                annee: piste.annee,
                duree_sec: piste.duree_sec,
                frequence_hz: Some(48_000),
                debit_kbps: Some(1536),
                canaux: Some(2),
                format_reconnu: piste.format.clone(),
                isrc: Some("FR-Z01-26-00440".into()),
                musicbrainz_piste_id: Some("mbid-9a7c-440-demo".into()),
                a_pochette: true,
                empreinte_media: "8f4c19a2d04e71b3".into(),
                ..Default::default()
            }
        } else {
            scanner_metadonnees(&piste.chemin).unwrap_or_else(|_| MetadonneesCompletes {
                titre: piste.titre.clone(),
                artiste: piste.artiste.clone(),
                album: piste.album.clone(),
                annee: piste.annee,
                duree_sec: piste.duree_sec,
                format_reconnu: piste.format.clone(),
                ..Default::default()
            })
        };
        if let Some(flux) = infos_flux {
            if meta.frequence_hz.is_none() && flux.frequence_hz > 0 {
                meta.frequence_hz = Some(flux.frequence_hz);
            }
            if meta.debit_kbps.is_none() {
                meta.debit_kbps = flux.debit_kbps;
            }
            if meta.canaux.is_none() && flux.canaux > 0 {
                meta.canaux = Some(flux.canaux as u8);
            }
            if meta.duree_sec <= 0.1 && flux.duree_sec > 0.1 {
                meta.duree_sec = flux.duree_sec;
            }
        }

        self.titre = meta.titre.clone();
        self.artiste = meta.artiste.clone();
        self.album = meta.album.clone();
        self.genre = meta.genre.clone();
        self.annee = meta.annee.map(|a| a.to_string()).unwrap_or_default();
        self.meta = meta;
    }

    pub fn valeur_champ_mut(&mut self, champ: ChampTag) -> &mut String {
        match champ {
            ChampTag::Titre => &mut self.titre,
            ChampTag::Artiste => &mut self.artiste,
            ChampTag::Album => &mut self.album,
            ChampTag::Genre => &mut self.genre,
            ChampTag::Annee => &mut self.annee,
        }
    }

    pub fn valeur_champ(&self, champ: ChampTag) -> &str {
        match champ {
            ChampTag::Titre => &self.titre,
            ChampTag::Artiste => &self.artiste,
            ChampTag::Album => &self.album,
            ChampTag::Genre => &self.genre,
            ChampTag::Annee => &self.annee,
        }
    }

    pub fn enregistrer(&mut self, demo: bool) -> Result<(), String> {
        if demo {
            self.modifie = false;
            self.statut = Some("Tags mis à jour (mode démonstration)".into());
            return Ok(());
        }
        let Some(ref chemin) = self.chemin else {
            return Err("aucun fichier".into());
        };
        let modif = EditionTags {
            titre: Some(self.titre.trim().to_string()),
            artiste: Some(self.artiste.trim().to_string()),
            album: Some(self.album.trim().to_string()),
            genre: Some(self.genre.trim().to_string()),
            compositeur: None,
            annee: self.annee.trim().parse::<u32>().ok(),
            numero_piste: None,
        };
        ecrire_tags(chemin, &modif)?;
        self.modifie = false;
        self.statut = Some("Tags écrits dans le fichier".into());
        Ok(())
    }
}

#[derive(Clone, Debug, Default)]
pub struct GeometrieModaleTags {
    pub boite: Zone,
    pub fermer: Zone,
    pub enregistrer: Zone,
    pub champs: Vec<(Zone, ChampTag)>,
}

/// Peint la modale Fiche & Tags par-dessus la fenêtre avec voile doux et ombre portée.
#[allow(clippy::too_many_arguments)]
pub fn peindre_modale_tags(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    etat: &EtatModaleTags,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> GeometrieModaleTags {
    let mut geo = GeometrieModaleTags::default();
    let clair = theme.mode == ModeTheme::Clair;

    // Léger voile d'arrière-plan pour marquer immédiatement la hiérarchie de plans
    rect(
        img,
        rep,
        ecran,
        Couleur([0, 0, 0, if clair { 55 } else { 118 }]),
    );

    let mw = 580.0_f32.min(ecran.l - 48.0);
    let mh = 456.0_f32.min(ecran.h - 48.0);
    let boite = Zone::new(
        (ecran.l - mw) * 0.5,
        (ecran.h - mh) * 0.5,
        mw,
        mh,
    );
    geo.boite = boite;

    ombre_portee_theme(img, rep, theme, boite);
    cadre_theme(img, rep, theme, boite, theme.surface, theme.bord_fort, 1.2, theme.rayon_panneau);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, Zone::new(boite.x, boite.y, boite.l, 2.0), theme.accent);
    }

    let sur = |z: Zone| survol.is_some_and(|[px, py]| z.contient(px, py));

    // En-tête modale
    let ent = Zone::new(boite.x, boite.y + 2.0, boite.l, 32.0);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, ent, theme.surface_haute);
    }
    ligne(
        img,
        rep,
        ent.x + if theme.style == StyleTheme::Papier { 12.0 } else { 0.0 },
        ent.bas(),
        ent.droite() - if theme.style == StyleTheme::Papier { 12.0 } else { 0.0 },
        ent.bas(),
        theme.bord,
        1.0,
    );
    texte(
        toile,
        img,
        rep,
        "[ INFOS & TAGS MÉDIA ]",
        &theme.police_mono,
        11.0,
        700.0,
        ent.x + 14.0,
        ent.y + 9.0,
        theme.texte,
        densite,
    );
    geo.fermer = Zone::new(ent.droite() - 30.0, ent.y + 5.0, 24.0, 22.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.fermer,
        "×",
        false,
        sur(geo.fermer),
        true,
        12.0,
        densite,
    );

    let inner = Zone::new(boite.x + 16.0, ent.bas() + 14.0, boite.l - 32.0, boite.h - 52.0);
    let fond_champ = if clair { theme.fond } else { theme.surface_ecran };

    // Champs éditables
    let mut cy = inner.y;
    for &champ in &ChampTag::TOUS {
        texte(
            toile,
            img,
            rep,
            champ.libelle(),
            &theme.police_mono,
            9.5,
            600.0,
            inner.x,
            cy + 6.0,
            theme.texte_secondaire,
            densite,
        );
        let zc = Zone::new(inner.x + 86.0, cy, inner.l - 86.0, 26.0);
        let actif = etat.champ_actif == Some(champ);
        cadre(
            img,
            rep,
            zc,
            fond_champ,
            if actif { theme.accent } else { theme.bord },
            1.0,
        );
        let val = etat.valeur_champ(champ);
        let max_c = ((zc.l - 16.0) / 7.2) as usize;
        let w = texte(
            toile,
            img,
            rep,
            &tronquer(val, max_c.max(8)),
            &theme.police_sans,
            12.5,
            500.0,
            zc.x + 8.0,
            zc.y + 5.0,
            theme.texte,
            densite,
        );
        if actif {
            rect(
                img,
                rep,
                Zone::new((zc.x + 9.0 + w).min(zc.droite() - 6.0), zc.y + 5.0, 2.0, 16.0),
                theme.accent_vif,
            );
        }
        geo.champs.push((zc, champ));
        cy += 34.0;
    }

    // Section technique en lecture seule (reconnaissance média, IDs, empreinte)
    cy += 6.0;
    ligne(img, rep, inner.x, cy, inner.droite(), cy, theme.bord, 1.0);
    cy += 10.0;
    texte(
        toile,
        img,
        rep,
        "[ FICHE TECHNIQUE & IDENTIFIANTS ]",
        &theme.police_mono,
        9.5,
        700.0,
        inner.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 18.0;

    let freq = etat
        .meta
        .frequence_hz
        .map(|f| format!("{:.1} kHz", f as f32 / 1000.0))
        .unwrap_or_else(|| "—".into());
    let bits = etat
        .bits_par_echantillon
        .map(|b| format!("{b} bits"))
        .unwrap_or_else(|| "—".into());
    let debit = etat
        .meta
        .debit_kbps
        .map(|k| format!("{k} kbps"))
        .unwrap_or_else(|| "—".into());
    let canaux = match etat.meta.canaux {
        Some(1) => "Mono".to_string(),
        Some(2) => "Stéréo".to_string(),
        Some(n) => format!("{n} canaux"),
        None => "—".to_string(),
    };
    let duree = if etat.meta.duree_sec > 0.01 {
        formater_duree(etat.meta.duree_sec)
    } else {
        "—".into()
    };
    let taille_str = etat
        .taille_octets
        .map(formater_taille_si)
        .unwrap_or_else(|| "—".into());

    let l1 = format!(
        "AUDIO : {}  ·  {}  ·  {}  ·  {}  ·  {}",
        etat.meta.format_reconnu, freq, bits, debit, canaux
    );
    let l2 = format!(
        "DURÉE : {}  ·  TAILLE : {}  ·  POCHETTE : {}",
        duree,
        taille_str,
        if etat.meta.a_pochette { "OUI" } else { "NON" }
    );
    let l3 = format!(
        "ISRC : {}  ·  EMPREINTE : {}",
        etat.meta.isrc.as_deref().unwrap_or("—"),
        if etat.meta.empreinte_media.is_empty() {
            "—"
        } else {
            &etat.meta.empreinte_media
        }
    );
    let l4 = format!(
        "MUSICBRAINZ : {}",
        etat.meta.musicbrainz_piste_id.as_deref().unwrap_or("—")
    );
    let chemin_str = etat
        .chemin
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "—".into());

    for (i, l) in [l1, l2, l3, l4, format!("FICHIER : {}", tronquer(&chemin_str, 64))]
        .iter()
        .enumerate()
    {
        texte(
            toile,
            img,
            rep,
            l,
            &theme.police_mono,
            9.5,
            500.0,
            inner.x,
            cy + i as f32 * 17.0,
            theme.texte_secondaire,
            densite,
        );
    }

    // Pied : statut + bouton enregistrer
    let y_bas = boite.bas() - 40.0;
    if let Some(ref st) = etat.statut {
        texte(
            toile,
            img,
            rep,
            st,
            &theme.police_mono,
            9.5,
            600.0,
            inner.x,
            y_bas + 7.0,
            theme.accent,
            densite,
        );
    }
    geo.enregistrer = Zone::new(inner.droite() - 156.0, y_bas, 156.0, 26.0);
    bouton_texte(
        toile,
        img,
        rep,
        theme,
        geo.enregistrer,
        "ENREGISTRER TAGS",
        etat.modifie,
        sur(geo.enregistrer),
        true,
        9.5,
        densite,
    );

    geo
}

/// Peint le contenu complet de la fenêtre dédiée « À propos de Binamp » (identité, version,
/// état du moteur audio/ffmpeg et fiche complète des raccourcis clavier & gestes).
#[allow(clippy::too_many_arguments)]
pub fn peindre_fenetre_apropos(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    zone: Zone,
    ffmpeg_present: bool,
    backend_audio: &str,
    densite: f32,
) {
    let ri = zone.retrait(16.0);
    if ri.l < 220.0 || ri.h < 200.0 {
        return;
    }

    // Carte d'identité Binamp (logo, version, sous-titre, état moteur & ffmpeg)
    let z_id = Zone::new(ri.x, ri.y, ri.l, 74.0);
    cadre_theme(
        img,
        rep,
        theme,
        z_id,
        theme.surface_ecran.alpha(if theme.full_theme_actif() { 0.78 } else { 1.0 }),
        theme.bord_fort,
        1.0,
        theme.rayon_bouton.min(10.0),
    );
    peindre_logo_binamp(img, rep, theme, Zone::new(z_id.x + 14.0, z_id.y + 15.0, 44.0, 32.0));
    let x_txt = z_id.x + 70.0;
    texte(
        toile,
        img,
        rep,
        &format!("BINAMP  v{}", env!("CARGO_PKG_VERSION")),
        &theme.police_mono,
        14.0,
        700.0,
        x_txt,
        z_id.y + 11.0,
        theme.texte,
        densite,
    );
    texte(
        toile,
        img,
        rep,
        "Lecteur audio & convertisseur natif GPU (BVue) · Thèmes, racks FX et visualisations",
        &theme.police_sans,
        9.6,
        500.0,
        x_txt,
        z_id.y + 32.0,
        theme.texte_secondaire,
        densite,
    );
    let statut_moteur = format!(
        "Sortie : {}  ·  Convertisseur : {}",
        if backend_audio.is_empty() { "Native" } else { backend_audio },
        if ffmpeg_present {
            "WAV natif + ffmpeg (FLAC, AIFF, MP3, OGG, OPUS, M4A & vidéo)"
        } else {
            "WAV 16/24 bits natif (installez ffmpeg pour FLAC/MP3/vidéo)"
        }
    );
    texte(
        toile,
        img,
        rep,
        &tronquer(&statut_moteur, 78),
        &theme.police_mono,
        8.2,
        500.0,
        x_txt,
        z_id.y + 51.0,
        theme.accent,
        densite,
    );

    let mut cy = z_id.bas() + 14.0;
    texte(
        toile,
        img,
        rep,
        "[ RACCOURCIS CLAVIER & GESTES ]",
        &theme.police_mono,
        9.2,
        700.0,
        ri.x,
        cy,
        theme.accent,
        densite,
    );
    cy += 18.0;

    let lignes_aide = [
        ("LOGO BINAMP", "Ouvrir le menu d'application (Enregistrer sous, Paramètres, À propos)"),
        ("DISQUE / BOBINES", "Glisser : avancer / reculer · Retenir : pause douce · Clic droit : Décoration"),
        ("ESPACE · ← / →", "Lecture / Pause · Reculer / Avancer de 5 secondes"),
        ("↑ / ↓ · N / P", "Volume ±5 % · Piste suivante / précédente"),
        ("M · S · R", "Muet · Aléatoire · Répétition (Off / Liste / Piste)"),
        ("V · C · L", "Visualisation suivante · Palette · Mode réduit / complet"),
        ("CLIC DROIT / 2×CLIC", "Options Visualisation (Showcase, favoris) · Plein écran"),
        ("1 · 2 · 3 · 4", "Afficher / masquer Visu, Rack FX, Playlist, Paramètres"),
        ("CTRL+O · CTRL+S", "Ouvrir fichiers · Enregistrer .playlist"),
        ("CTRL+MAJ+S", "Enregistrer sous / Convertir audio ou extraire l'audio d'une vidéo"),
        ("CTRL+F · Q · SUPPR", "Filtrer la playlist · Mettre en file · Retirer piste"),
        ("CLIC TITRE · I / T", "Ouvrir Infos & Tags média · Double-clic fader EQ = 0 dB"),
        ("ÉCHAP", "Fermer menu contextuel ou modale active"),
    ];

    for (touche, desc) in lignes_aide {
        if cy + 16.0 > ri.bas() {
            break;
        }
        texte(
            toile,
            img,
            rep,
            touche,
            &theme.police_mono,
            8.8,
            700.0,
            ri.x,
            cy,
            theme.accent,
            densite,
        );
        texte(
            toile,
            img,
            rep,
            desc,
            &theme.police_sans,
            10.2,
            500.0,
            ri.x + 136.0,
            cy - 1.0,
            theme.texte_secondaire,
            densite,
        );
        cy += 22.0;
    }
}

/// Peint la modale d'aide raccourcis clavier (`?`) avec ombre portée.
#[allow(dead_code, clippy::too_many_arguments)]
pub fn peindre_modale_aide(
    toile: &mut Toile,
    img: &mut Image,
    rep: u32,
    theme: &ThemeBinamp,
    ecran: Zone,
    survol: Option<[f32; 2]>,
    densite: f32,
) -> (Zone, Zone) {
    let clair = theme.mode == ModeTheme::Clair;
    rect(
        img,
        rep,
        ecran,
        Couleur([0, 0, 0, if clair { 55 } else { 118 }]),
    );

    let mw = 540.0_f32.min(ecran.l - 48.0);
    let mh = 392.0_f32.min(ecran.h - 48.0);
    let boite = Zone::new((ecran.l - mw) * 0.5, (ecran.h - mh) * 0.5, mw, mh);

    ombre_portee_theme(img, rep, theme, boite);
    cadre_theme(img, rep, theme, boite, theme.surface, theme.bord_fort, 1.2, theme.rayon_panneau);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, Zone::new(boite.x, boite.y, boite.l, 2.0), theme.accent);
    }

    let ent = Zone::new(boite.x, boite.y + 2.0, boite.l, 32.0);
    if theme.style != StyleTheme::Papier {
        rect(img, rep, ent, theme.surface_haute);
    }
    ligne(
        img,
        rep,
        ent.x + if theme.style == StyleTheme::Papier { 12.0 } else { 0.0 },
        ent.bas(),
        ent.droite() - if theme.style == StyleTheme::Papier { 12.0 } else { 0.0 },
        ent.bas(),
        theme.bord,
        1.0,
    );
    texte(
        toile,
        img,
        rep,
        "[ RACCOURCIS & GESTES — BINAMP ]",
        &theme.police_mono,
        11.0,
        700.0,
        ent.x + 14.0,
        ent.y + 9.0,
        theme.texte,
        densite,
    );
    let z_fermer = Zone::new(ent.droite() - 30.0, ent.y + 5.0, 24.0, 22.0);
    let s_fermer = survol.is_some_and(|[px, py]| z_fermer.contient(px, py));
    bouton_texte(toile, img, rep, theme, z_fermer, "×", false, s_fermer, true, 12.0, densite);

    let lignes_aide = [
        ("DISQUE", "Glisser horaire / anti-horaire : avancer / reculer · Retenir : pause douce"),
        ("ESPACE", "Lecture / Pause (enveloppe douce sans coupe nette)"),
        ("← / →", "Reculer / Avancer de 5 secondes"),
        ("↑ / ↓", "Volume +5 % / -5 % (ou molette sur volume / EQ)"),
        ("N / P", "Piste suivante / précédente"),
        ("M · S · R", "Muet · Aléatoire · Répétition (Off / Liste / Piste)"),
        ("V · C · L", "Visu suivante (fondu) · Palette · Mode réduit / complet"),
        ("CLIC DROIT / 2×CLIC", "Options Visualisation (Showcase, favoris) · Plein écran"),
        ("1 · 2 · 3 · 4", "Afficher / masquer Visu, Rack FX (EQ · Comp · Stéréo · Tonalité), Playlist, Paramètres"),
        ("CTRL+O · CTRL+S · CTRL+F", "Ouvrir fichiers · Enregistrer .playlist · Filtrer"),
        ("CTRL+MAJ+S", "Enregistrer sous / Convertir piste ou playlist (extraire audio vidéo)"),
        ("Q · ALT+↑/↓ · SUPPR", "Mettre en file · Déplacer piste · Retirer piste"),
        ("CLIC TITRE · I / T", "Ouvrir Infos & Tags média · Double-clic fader EQ = 0 dB"),
        ("ÉCHAP · ?", "Fermer toute modale · Ouvrir / fermer cette aide"),
    ];

    let mut cy = ent.bas() + 14.0;
    for (touche, desc) in lignes_aide {
        texte(
            toile,
            img,
            rep,
            touche,
            &theme.police_mono,
            9.5,
            700.0,
            boite.x + 16.0,
            cy,
            theme.accent,
            densite,
        );
        texte(
            toile,
            img,
            rep,
            desc,
            &theme.police_sans,
            11.5,
            500.0,
            boite.x + 152.0,
            cy - 1.0,
            theme.texte_secondaire,
            densite,
        );
        cy += 24.0;
    }

    (boite, z_fermer)
}

/// Formate une taille de fichier en unités normalisées (o, Kio, Mio, Gio).
fn formater_taille_si(octets: u64) -> String {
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
