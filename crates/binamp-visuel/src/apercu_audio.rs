//! Façade légère d'aperçu audio pour « Fichiers » (GFB) et Eiko.
//!
//! Respecte « ce qui ne se voit pas ne travaille pas » : aucun fil audio n'est lancé avant le
//! premier clic sur Lecture. Prend en charge à la fois les fichiers du disque et les octets en
//! mémoire (Coffre ouvert, sans écriture sur disque et avec effacement mémoire au changement ou à
//! l'arrêt).

use crate::dessin::{bouton_texte, cadre, ligne, texte, texte_droite, tronquer, Zone};
use crate::theme::{BudgetGraphique, ModeTheme, ThemeBinamp};
use crate::visu::jauges::{peindre_forme_onde_piste, peindre_mini_spectre};
use binamp_audio::{
    calculer_forme_onde_fichier, calculer_forme_onde_octets, EtatLecture, FormeOndePiste,
    MoteurAudio,
};
use binamp_biblio::{formater_duree, scanner_metadonnees, MetadonneesCompletes};
use hote::{Bouton, Curseur, Evenement};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use toile::{Couleur, Image, Toile};

/// Style injectable par l'application hôte (Fichiers / Eiko).
#[derive(Clone, Debug)]
pub struct StyleApercu {
    pub fond: Couleur,
    pub volet: Couleur,
    pub filet: Couleur,
    pub encre: Couleur,
    pub gris: Couleur,
    pub accent: Couleur,
    pub sur_accent: Couleur,
    pub rayon: f32,
    pub police: String,
}

impl Default for StyleApercu {
    fn default() -> Self {
        Self {
            fond: Couleur([12, 13, 16, 255]),
            volet: Couleur([16, 18, 22, 255]),
            filet: Couleur([38, 42, 50, 255]),
            encre: Couleur([236, 238, 242, 255]),
            gris: Couleur([142, 148, 160, 255]),
            accent: Couleur([250, 204, 21, 255]),
            sur_accent: Couleur([248, 248, 248, 255]),
            rayon: 0.0,
            police: "Hanken Grotesk, Noto Sans, sans-serif".into(),
        }
    }
}

/// Action demandée par l'utilisateur envers l'application hôte (ex. Fichiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionApercu {
    Aucune,
    OuvrirBinamp,
    AjouterBinamp,
}

enum SourceApercu {
    Aucune,
    Fichier(PathBuf),
    Memoire {
        nom: String,
        octets: Vec<u8>,
        ext: String,
    },
}

impl SourceApercu {
    fn effacer(&mut self) {
        if let SourceApercu::Memoire { octets, .. } = self {
            for b in octets.iter_mut() {
                unsafe {
                    std::ptr::write_volatile(b, 0);
                }
            }
            octets.clear();
            octets.shrink_to_fit();
        }
        *self = SourceApercu::Aucune;
    }

    fn est_memoire(&self) -> bool {
        matches!(self, SourceApercu::Memoire { .. })
    }
}

#[derive(Clone, Debug, Default)]
struct GeometrieApercu {
    bouton_lecture: Zone,
    forme_onde: Zone,
    bouton_ouvrir: Zone,
    bouton_ajouter: Zone,
}

/// Composant autonome d'aperçu et d'écoute rapide audio pour Fichiers (GFB) et Eiko.
pub struct ApercuAudio {
    id_courant: Option<usize>,
    source: SourceApercu,
    moteur: Option<MoteurAudio>,
    charge_dans_moteur: bool,
    forme_onde: Arc<Mutex<FormeOndePiste>>,
    meta: Arc<Mutex<Option<MetadonneesCompletes>>>,
    generation: Arc<AtomicU64>,
    survol: Option<[f32; 2]>,
    glisser_onde: bool,
    geo: GeometrieApercu,
    derniere_action: ActionApercu,
}

impl ApercuAudio {
    /// Crée un aperçu inactif : aucun fil audio n'est lancé avant le premier appui sur Lecture.
    pub fn new() -> Self {
        Self {
            id_courant: None,
            source: SourceApercu::Aucune,
            moteur: None,
            charge_dans_moteur: false,
            forme_onde: Arc::new(Mutex::new(FormeOndePiste::default())),
            meta: Arc::new(Mutex::new(None)),
            generation: Arc::new(AtomicU64::new(0)),
            survol: None,
            glisser_onde: false,
            geo: GeometrieApercu::default(),
            derniere_action: ActionApercu::Aucune,
        }
    }

    /// Prépare l'aperçu d'un fichier du disque (ne relance rien si `id` est déjà chargé).
    pub fn charger_fichier(&mut self, id: usize, chemin: PathBuf) {
        if self.id_courant == Some(id) {
            return;
        }
        self.arreter();
        self.id_courant = Some(id);
        self.source = SourceApercu::Fichier(chemin.clone());

        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let fo_arc = Arc::clone(&self.forme_onde);
        let meta_arc = Arc::clone(&self.meta);
        let gen_arc = Arc::clone(&self.generation);

        let _ = thread::Builder::new()
            .name("binamp-apercu".into())
            .spawn(move || {
                if let Ok(m) = scanner_metadonnees(&chemin) {
                    if gen_arc.load(Ordering::SeqCst) == gen {
                        if let Ok(mut g) = meta_arc.lock() {
                            *g = Some(m);
                        }
                    }
                }
                if let Ok(fo) = calculer_forme_onde_fichier(&chemin, 192) {
                    if gen_arc.load(Ordering::SeqCst) == gen {
                        if let Ok(mut g) = fo_arc.lock() {
                            *g = fo;
                        }
                    }
                }
            });
    }

    /// Prépare l'aperçu d'un audio lu en mémoire (Coffre ouvert : aucune écriture disque).
    pub fn charger_octets(&mut self, id: usize, nom: String, octets: Vec<u8>) {
        if self.id_courant == Some(id) {
            return;
        }
        self.arreter();
        self.id_courant = Some(id);
        let ext = nom
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_else(|| "wav".into());

        let copie_calcul = octets.clone();
        let ext_calcul = ext.clone();
        self.source = SourceApercu::Memoire { nom, octets, ext };

        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let fo_arc = Arc::clone(&self.forme_onde);
        let gen_arc = Arc::clone(&self.generation);

        let _ = thread::Builder::new()
            .name("binamp-apercu-mem".into())
            .spawn(move || {
                if let Ok(fo) = calculer_forme_onde_octets(copie_calcul, &ext_calcul, 192) {
                    if gen_arc.load(Ordering::SeqCst) == gen {
                        if let Ok(mut g) = fo_arc.lock() {
                            *g = fo;
                        }
                    }
                }
            });
    }

    /// Arrête la lecture et efface immédiatement les tampons mémoire (à appeler au changement de
    /// sélection, à la fermeture de fenêtre ou à la fermeture d'un coffre).
    pub fn arreter(&mut self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Some(ref m) = self.moteur {
            m.stop_et_effacer();
        }
        self.charge_dans_moteur = false;
        self.id_courant = None;
        self.source.effacer();
        self.glisser_onde = false;
        if let Ok(mut g) = self.forme_onde.lock() {
            *g = FormeOndePiste::default();
        }
        if let Ok(mut g) = self.meta.lock() {
            *g = None;
        }
    }

    /// Consomme la dernière action demandée envers l'application hôte (`OuvrirBinamp` / `AjouterBinamp`).
    pub fn prendre_action(&mut self) -> ActionApercu {
        let a = self.derniere_action;
        self.derniere_action = ActionApercu::Aucune;
        a
    }

    /// Chemin du fichier courant si la source est sur disque (jamais en mode Coffre/mémoire).
    pub fn chemin_courant(&self) -> Option<&PathBuf> {
        match &self.source {
            SourceApercu::Fichier(p) => Some(p),
            _ => None,
        }
    }

    fn basculer_lecture(&mut self) {
        if self.moteur.is_none() {
            self.moteur = Some(MoteurAudio::demarrer(false, None));
        }
        let Some(ref m) = self.moteur else {
            return;
        };
        if !self.charge_dans_moteur {
            match &self.source {
                SourceApercu::Fichier(p) => {
                    m.charger(p, true);
                    self.charge_dans_moteur = true;
                }
                SourceApercu::Memoire { nom, octets, ext } => {
                    m.charger_octets(nom.clone(), octets.clone(), ext, true);
                    self.charge_dans_moteur = true;
                }
                SourceApercu::Aucune => {}
            }
        } else {
            m.basculer_lecture();
        }
    }

    /// Traite un événement BVue ; retourne `true` si l'aperçu l'a consommé.
    pub fn evenement(&mut self, e: &Evenement) -> bool {
        match e {
            Evenement::Pointeur { x, y } => {
                self.survol = Some([*x, *y]);
                if self.glisser_onde && self.geo.forme_onde.l > 1.0 {
                    let part = ((*x - self.geo.forme_onde.x) / self.geo.forme_onde.l).clamp(0.0, 1.0) as f64;
                    let duree = self.duree_connue();
                    if duree > 0.1 {
                        if let Some(ref m) = self.moteur {
                            m.aller_a(part * duree);
                        }
                    }
                    return true;
                }
                false
            }
            Evenement::Quitte => {
                self.survol = None;
                false
            }
            Evenement::Relache { bouton: Bouton::Gauche, .. } => {
                let pris = self.glisser_onde;
                self.glisser_onde = false;
                pris
            }
            Evenement::Appui { x, y, bouton: Bouton::Gauche } => {
                let (x, y) = (*x, *y);
                if self.geo.bouton_lecture.contient(x, y) {
                    self.basculer_lecture();
                    return true;
                }
                if self.geo.forme_onde.contient(x, y) {
                    if !self.charge_dans_moteur {
                        self.basculer_lecture();
                    }
                    let part = ((x - self.geo.forme_onde.x) / self.geo.forme_onde.l).clamp(0.0, 1.0) as f64;
                    let duree = self.duree_connue();
                    if duree > 0.1 {
                        if let Some(ref m) = self.moteur {
                            m.aller_a(part * duree);
                        }
                    }
                    self.glisser_onde = true;
                    return true;
                }
                if !self.source.est_memoire() {
                    if self.geo.bouton_ouvrir.contient(x, y) {
                        self.derniere_action = ActionApercu::OuvrirBinamp;
                        return true;
                    }
                    if self.geo.bouton_ajouter.contient(x, y) {
                        self.derniere_action = ActionApercu::AjouterBinamp;
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    pub fn curseur(&self, x: f32, y: f32) -> Option<Curseur> {
        if self.geo.bouton_lecture.contient(x, y)
            || self.geo.forme_onde.contient(x, y)
            || (!self.source.est_memoire()
                && (self.geo.bouton_ouvrir.contient(x, y) || self.geo.bouton_ajouter.contient(x, y)))
        {
            Some(Curseur::Main)
        } else {
            None
        }
    }

    fn duree_connue(&self) -> f64 {
        if let Some(ref m) = self.moteur {
            let d = m.etat().infos.duree_sec;
            if d > 0.1 {
                return d;
            }
        }
        self.meta
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|m| m.duree_sec))
            .unwrap_or(0.0)
    }

    /// Peint l'aperçu audio dans `rect` (`[x, y, l, h]`) selon le thème de l'hôte.
    /// Retourne `true` si la boucle doit demander l'image suivante (lecture en cours ou calcul).
    #[allow(clippy::too_many_arguments)]
    pub fn peindre(
        &mut self,
        toile: &mut Toile,
        image: &mut Image,
        avant: u32,
        d: f32,
        rect_zone: [f32; 4],
        style: &StyleApercu,
        _part: f32,
    ) -> bool {
        let z = Zone::new(rect_zone[0], rect_zone[1], rect_zone[2], rect_zone[3]);
        if z.l < 80.0 || z.h < 60.0 {
            return false;
        }

        let theme = theme_depuis_style(style);
        cadre(image, avant, z, style.volet, style.filet, 1.0);
        let inner = z.retrait(10.0);

        let etat_moteur = self.moteur.as_ref().map(|m| m.etat()).unwrap_or_default();
        let en_lecture = etat_moteur.etat == EtatLecture::EnLecture;
        let trame = self.moteur.as_ref().map(|m| m.analyse()).unwrap_or_default();
        let forme = self.forme_onde.lock().map(|g| g.clone()).unwrap_or_default();
        let meta = self.meta.lock().ok().and_then(|g| g.clone());

        // Titre + artiste + fiche technique
        let titre = meta
            .as_ref()
            .map(|m| m.titre.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| match &self.source {
                SourceApercu::Fichier(p) => p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Audio")
                    .to_string(),
                SourceApercu::Memoire { nom, .. } => nom.clone(),
                SourceApercu::Aucune => "Audio".into(),
            });

        let max_c = ((inner.l / 7.8) as usize).max(12);
        texte(
            toile,
            image,
            avant,
            &tronquer(&titre, max_c),
            &style.police,
            13.5,
            700.0,
            inner.x,
            inner.y,
            style.encre,
            d,
        );

        let sous = if let Some(ref m) = meta {
            let freq = m
                .frequence_hz
                .map(|f| format!("{:.1} kHz", f as f32 / 1000.0))
                .unwrap_or_default();
            if !m.artiste.is_empty() {
                format!("{}  ·  {} {}", m.artiste, m.format_reconnu, freq)
            } else {
                format!("{} {}", m.format_reconnu, freq)
            }
        } else if self.source.est_memoire() {
            "COFFRE · LECTURE EN MÉMOIRE".into()
        } else {
            "ANALYSE…".into()
        };
        texte(
            toile,
            image,
            avant,
            &tronquer(&sous, (max_c as f32 * 1.15) as usize),
            &theme.police_mono,
            9.0,
            500.0,
            inner.x,
            inner.y + 18.0,
            style.gris,
            d,
        );

        // Forme d'onde interactive au centre
        let y_onde = inner.y + 36.0;
        let h_onde = (inner.h - 92.0).clamp(36.0, 96.0);
        let z_onde = Zone::new(inner.x, y_onde, inner.l, h_onde);
        let duree = self.duree_connue();
        let prog = if duree > 0.1 {
            (etat_moteur.position_sec / duree).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let survol_part = self.survol.and_then(|[px, py]| {
            if z_onde.contient(px, py) {
                Some(((px - z_onde.x) / z_onde.l).clamp(0.0, 1.0))
            } else {
                None
            }
        });
        peindre_forme_onde_piste(image, avant, &theme, z_onde, &forme, prog, survol_part);
        self.geo.forme_onde = z_onde;

        // Barre de commande + micro-spectre temps réel + temps + boutons Binamp
        let y_cmd = z_onde.bas() + 8.0;
        let bh = 26.0;
        let sur = |zone: Zone| self.survol.is_some_and(|[px, py]| zone.contient(px, py));

        self.geo.bouton_lecture = Zone::new(inner.x, y_cmd, 62.0, bh);
        bouton_texte(
            toile,
            image,
            avant,
            &theme,
            self.geo.bouton_lecture,
            if en_lecture { "PAUSE" } else { "LIRE" },
            en_lecture,
            sur(self.geo.bouton_lecture),
            true,
            9.5,
            d,
        );

        let temps = format!(
            "{} / {}",
            formater_duree(etat_moteur.position_sec),
            formater_duree(duree)
        );
        texte_droite(
            toile,
            image,
            avant,
            &temps,
            &theme.police_mono,
            9.5,
            600.0,
            Zone::new(inner.x, y_cmd, inner.l, bh),
            0.0,
            style.encre,
            d,
        );

        if en_lecture && inner.l >= 220.0 {
            let z_mini = Zone::new(
                self.geo.bouton_lecture.droite() + 8.0,
                y_cmd + 2.0,
                (inner.l - 160.0).clamp(40.0, 96.0),
                bh - 4.0,
            );
            peindre_mini_spectre(image, avant, &theme, z_mini, &trame);
        }

        // Ligne inférieure : boutons Binamp (uniquement hors Coffre)
        self.geo.bouton_ouvrir = Zone::default();
        self.geo.bouton_ajouter = Zone::default();
        let y_bas = y_cmd + bh + 8.0;
        if !self.source.est_memoire() && y_bas + 22.0 <= inner.bas() {
            ligne(image, avant, inner.x, y_bas - 4.0, inner.droite(), y_bas - 4.0, style.filet, 1.0);
            let w_btn = ((inner.l - 6.0) * 0.5).clamp(72.0, 128.0);
            self.geo.bouton_ouvrir = Zone::new(inner.x, y_bas, w_btn, 22.0);
            self.geo.bouton_ajouter = Zone::new(self.geo.bouton_ouvrir.droite() + 6.0, y_bas, w_btn, 22.0);
            bouton_texte(
                toile,
                image,
                avant,
                &theme,
                self.geo.bouton_ouvrir,
                "BINAMP",
                false,
                sur(self.geo.bouton_ouvrir),
                true,
                9.0,
                d,
            );
            bouton_texte(
                toile,
                image,
                avant,
                &theme,
                self.geo.bouton_ajouter,
                "+ FILE",
                false,
                sur(self.geo.bouton_ajouter),
                true,
                9.0,
                d,
            );
        }

        en_lecture || (!forme.prete && self.id_courant.is_some())
    }
}

impl Default for ApercuAudio {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ApercuAudio {
    fn drop(&mut self) {
        self.arreter();
    }
}

fn theme_depuis_style(s: &StyleApercu) -> ThemeBinamp {
    let luma = 0.299 * s.fond.0[0] as f32 + 0.587 * s.fond.0[1] as f32 + 0.114 * s.fond.0[2] as f32;
    let mode = if luma > 128.0 {
        ModeTheme::Clair
    } else {
        ModeTheme::Sombre
    };
    let acc = [s.accent.0[0], s.accent.0[1], s.accent.0[2]];
    let mut t = ThemeBinamp::construire(mode, BudgetGraphique::Equilibre, acc, acc);
    t.fond = s.fond;
    t.surface = s.volet;
    t.bord = s.filet;
    t.texte = s.encre;
    t.texte_secondaire = s.gris;
    t.bouton_texte_survol = s.sur_accent;
    t.police_sans = s.police.clone();
    t
}
