//! Gestionnaire de playlists (ordre, aléatoire, répétition, file d'attente, format ouvert
//! `.playlist` portable et import/export M3U8 / PLS).

use crate::metadonnees::{est_fichier_media, est_fichier_playlist, Piste};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Identifiant de format écrit dans les fichiers `.playlist`.
pub const FORMAT_FICHIER_PLAYLIST: &str = "binamp-playlist";
/// Version du schéma `.playlist`.
pub const VERSION_FICHIER_PLAYLIST: u32 = 1;

/// Entrée d'une piste dans un fichier `.playlist` ouvert (chemins absolu + relatif optionnel).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EntreeFichierPlaylist {
    pub chemin: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chemin_relatif: Option<PathBuf>,
    pub titre: String,
    #[serde(default)]
    pub artiste: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub duree_sec: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numero: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annee: Option<u32>,
    #[serde(default)]
    pub format: String,
}

/// Format ouvert `.playlist` (JSON lisible) pour enregistrer et partager des collections.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FichierPlaylist {
    pub format: String,
    pub version: u32,
    pub nom: String,
    pub pistes: Vec<EntreeFichierPlaylist>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeRepetition {
    #[default]
    Aucune,
    Liste,
    Piste,
}

impl ModeRepetition {
    pub fn suivant(self) -> Self {
        match self {
            Self::Aucune => Self::Liste,
            Self::Liste => Self::Piste,
            Self::Piste => Self::Aucune,
        }
    }

    pub fn etiquette(self) -> &'static str {
        match self {
            Self::Aucune => "REP: OFF",
            Self::Liste => "REP: LISTE",
            Self::Piste => "REP: PISTE",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Playlist {
    pub nom: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fichier_source: Option<PathBuf>,
    pub pistes: Vec<Piste>,
    pub index_courant: Option<usize>,
    pub aleatoire: bool,
    pub repetition: ModeRepetition,
    /// Indices de pistes prioritaires mises en file d'attente (« Jouer ensuite »).
    #[serde(skip)]
    pub file_attente: VecDeque<usize>,
    #[serde(skip)]
    graine_aleatoire: u64,
}

impl Playlist {
    pub fn nouvelle(nom: impl Into<String>) -> Self {
        Self {
            nom: nom.into(),
            fichier_source: None,
            pistes: Vec::new(),
            index_courant: None,
            aleatoire: false,
            repetition: ModeRepetition::Aucune,
            file_attente: VecDeque::new(),
            graine_aleatoire: 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn est_vide(&self) -> bool {
        self.pistes.is_empty()
    }

    pub fn len(&self) -> usize {
        self.pistes.len()
    }

    pub fn piste_courante(&self) -> Option<&Piste> {
        self.index_courant.and_then(|i| self.pistes.get(i))
    }

    /// Ajoute un fichier audio, une playlist (.m3u/.m3u8/.pls) ou un dossier (parcours récursif trié).
    /// Retourne le nombre de pistes ajoutées.
    pub fn ajouter_cible(&mut self, chemin: &Path) -> usize {
        if chemin.is_dir() {
            let mut fichiers = Vec::new();
            collecter_dossier(chemin, &mut fichiers, 6);
            fichiers.sort();
            let mut ajoutes = 0;
            for f in fichiers {
                self.pistes.push(Piste::depuis_chemin(&f));
                ajoutes += 1;
            }
            return ajoutes;
        }
        if est_fichier_playlist(chemin) {
            return self.importer_playlist(chemin);
        }
        if est_fichier_media(chemin) {
            self.pistes.push(Piste::depuis_chemin(chemin));
            return 1;
        }
        0
    }

    pub fn ajouter_piste(&mut self, piste: Piste) {
        self.pistes.push(piste);
    }

    pub fn retirer(&mut self, index: usize) {
        if index >= self.pistes.len() {
            return;
        }
        self.pistes.remove(index);
        self.file_attente.retain(|&i| i != index);
        for i in &mut self.file_attente {
            if *i > index {
                *i -= 1;
            }
        }
        match self.index_courant {
            Some(cur) if cur == index => {
                if self.pistes.is_empty() {
                    self.index_courant = None;
                } else {
                    self.index_courant = Some(cur.min(self.pistes.len() - 1));
                }
            }
            Some(cur) if cur > index => {
                self.index_courant = Some(cur - 1);
            }
            _ => {}
        }
    }

    pub fn deplacer(&mut self, de: usize, vers: usize) {
        if de >= self.pistes.len() || vers >= self.pistes.len() || de == vers {
            return;
        }
        let piste = self.pistes.remove(de);
        self.pistes.insert(vers, piste);
        if let Some(cur) = self.index_courant {
            self.index_courant = Some(if cur == de {
                vers
            } else if de < cur && cur <= vers {
                cur - 1
            } else if vers <= cur && cur < de {
                cur + 1
            } else {
                cur
            });
        }
    }

    pub fn vider(&mut self) {
        self.pistes.clear();
        self.index_courant = None;
        self.file_attente.clear();
        self.fichier_source = None;
        self.nom = "Principale".into();
    }

    pub fn mettre_en_file(&mut self, index: usize) {
        if index < self.pistes.len() {
            self.file_attente.push_back(index);
        }
    }

    pub fn choisir(&mut self, index: usize) -> Option<&Piste> {
        if index < self.pistes.len() {
            self.index_courant = Some(index);
            self.pistes.get(index)
        } else {
            None
        }
    }

    /// Avance à la piste suivante selon la file d'attente, le mode aléatoire et la répétition.
    pub fn suivante(&mut self, fin_naturelle: bool) -> Option<&Piste> {
        if self.pistes.is_empty() {
            self.index_courant = None;
            return None;
        }
        if fin_naturelle && self.repetition == ModeRepetition::Piste {
            return self.piste_courante();
        }
        while let Some(idx) = self.file_attente.pop_front() {
            if idx < self.pistes.len() {
                self.index_courant = Some(idx);
                return self.pistes.get(idx);
            }
        }
        if self.aleatoire && self.pistes.len() > 1 {
            let cur = self.index_courant.unwrap_or(0);
            let mut next = self.tirer_index(self.pistes.len());
            if next == cur {
                next = (next + 1) % self.pistes.len();
            }
            self.index_courant = Some(next);
            return self.pistes.get(next);
        }
        let next = match self.index_courant {
            None => 0,
            Some(cur) if cur + 1 < self.pistes.len() => cur + 1,
            Some(_) if self.repetition == ModeRepetition::Liste || !fin_naturelle => 0,
            Some(_) => return None,
        };
        self.index_courant = Some(next);
        self.pistes.get(next)
    }

    /// Recule à la piste précédente.
    pub fn precedente(&mut self) -> Option<&Piste> {
        if self.pistes.is_empty() {
            self.index_courant = None;
            return None;
        }
        let prev = match self.index_courant {
            None | Some(0) => self.pistes.len() - 1,
            Some(cur) => cur - 1,
        };
        self.index_courant = Some(prev);
        self.pistes.get(prev)
    }

    /// Retourne les indices des pistes correspondant à un filtre texte (insensible à la casse).
    pub fn filtrer(&self, requete: &str) -> Vec<usize> {
        let q = requete.trim().to_ascii_lowercase();
        if q.is_empty() {
            return (0..self.pistes.len()).collect();
        }
        self.pistes
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.titre.to_ascii_lowercase().contains(&q)
                    || p.artiste.to_ascii_lowercase().contains(&q)
                    || p.album.to_ascii_lowercase().contains(&q)
                    || p.format.to_ascii_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn duree_totale_sec(&self) -> f64 {
        self.pistes.iter().map(|p| p.duree_sec.max(0.0)).sum()
    }

    /// Importe un fichier `.playlist`, `.m3u`, `.m3u8` ou `.pls`.
    pub fn importer_playlist(&mut self, chemin: &Path) -> usize {
        let ext = chemin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        if ext == "playlist" {
            let etait_vide = self.pistes.is_empty();
            if let Ok(chargee) = Self::charger_fichier_playlist(chemin) {
                let n = chargee.pistes.len();
                self.pistes.extend(chargee.pistes);
                if etait_vide || self.nom.is_empty() || self.nom == "Principale" || self.nom == "Session" {
                    self.nom = chargee.nom;
                    self.fichier_source = chargee.fichier_source;
                }
                return n;
            }
            return 0;
        }

        let Ok(contenu) = fs::read_to_string(chemin) else {
            return 0;
        };
        let dossier = chemin.parent().unwrap_or_else(|| Path::new("."));

        let mut ajoutes = 0;
        if ext == "pls" {
            for ligne in contenu.lines() {
                let l = ligne.trim();
                if let Some((cle, val)) = l.split_once('=') {
                    if cle.to_ascii_lowercase().starts_with("file") {
                        let p = resoudre_chemin(dossier, val.trim());
                        if p.exists() {
                            self.pistes.push(Piste::depuis_chemin(&p));
                            ajoutes += 1;
                        }
                    }
                }
            }
        } else {
            for ligne in contenu.lines() {
                let l = ligne.trim();
                if l.is_empty() || l.starts_with('#') {
                    continue;
                }
                let p = resoudre_chemin(dossier, l);
                if p.exists() {
                    self.pistes.push(Piste::depuis_chemin(&p));
                    ajoutes += 1;
                }
            }
        }
        ajoutes
    }

    /// Enregistre la collection dans un fichier ouvert `.playlist` (JSON lisible, chemins absolus
    /// et relatifs pour rester portable en cas de déplacement du dossier).
    pub fn enregistrer_playlist(&self, chemin: &Path) -> std::io::Result<()> {
        if let Some(parent) = chemin.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let dossier = chemin.parent().unwrap_or_else(|| Path::new("."));
        let nom_fichier = chemin
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Collection")
            .to_string();
        let nom = if self.nom.is_empty() || self.nom == "Principale" || self.nom == "Session" {
            nom_fichier
        } else {
            self.nom.clone()
        };

        let entrees = self
            .pistes
            .iter()
            .map(|p| EntreeFichierPlaylist {
                chemin: p.chemin.clone(),
                chemin_relatif: chemin_relatif_depuis(dossier, &p.chemin),
                titre: p.titre.clone(),
                artiste: p.artiste.clone(),
                album: p.album.clone(),
                duree_sec: p.duree_sec,
                numero: p.numero,
                annee: p.annee,
                format: p.format.clone(),
            })
            .collect();

        let doc = FichierPlaylist {
            format: FORMAT_FICHIER_PLAYLIST.to_string(),
            version: VERSION_FICHIER_PLAYLIST,
            nom,
            pistes: entrees,
        };
        let json = serde_json::to_string_pretty(&doc)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(chemin, json)
    }

    /// Charge une collection depuis un fichier `.playlist` (résolution relative puis absolue,
    /// métadonnées restaurées immédiatement).
    pub fn charger_fichier_playlist(chemin: &Path) -> Result<Self, String> {
        let contenu = fs::read_to_string(chemin)
            .map_err(|e| format!("impossible de lire {} : {e}", chemin.display()))?;
        let doc: FichierPlaylist = serde_json::from_str(&contenu)
            .map_err(|e| format!("format .playlist invalide : {e}"))?;
        let dossier = chemin.parent().unwrap_or_else(|| Path::new("."));
        let nom = if doc.nom.trim().is_empty() {
            chemin
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Collection")
                .to_string()
        } else {
            doc.nom
        };

        let mut pl = Self::nouvelle(nom);
        pl.fichier_source = Some(chemin.to_path_buf());
        for entree in doc.pistes {
            let chemin_resolu = if let Some(ref rel) = entree.chemin_relatif {
                let candidat = dossier.join(rel);
                if candidat.exists() {
                    candidat
                } else if entree.chemin.exists() {
                    entree.chemin.clone()
                } else {
                    entree.chemin.clone()
                }
            } else {
                entree.chemin.clone()
            };
            let format = if entree.format.is_empty() {
                chemin_resolu
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_uppercase())
                    .unwrap_or_else(|| "AUDIO".into())
            } else {
                entree.format
            };
            let titre = if entree.titre.trim().is_empty() {
                chemin_resolu
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Piste sans nom")
                    .to_string()
            } else {
                entree.titre
            };
            pl.pistes.push(Piste {
                chemin: chemin_resolu,
                titre,
                artiste: entree.artiste,
                album: entree.album,
                duree_sec: entree.duree_sec,
                numero: entree.numero,
                annee: entree.annee,
                format,
            });
        }
        Ok(pl)
    }

    /// Exporte la playlist au format M3U8.
    pub fn exporter_m3u8(&self, chemin: &Path) -> std::io::Result<()> {
        let mut out = String::from("#EXTM3U\n");
        for p in &self.pistes {
            out.push_str(&format!(
                "#EXTINF:{},{}\n{}\n",
                p.duree_sec.round() as i64,
                p.libelle(),
                p.chemin.display()
            ));
        }
        fs::write(chemin, out)
    }

    /// Enregistre la playlist courante dans le dossier de configuration.
    pub fn sauvegarder_defaut(&self) -> std::io::Result<()> {
        let Some(chemin) = chemin_playlist_defaut() else {
            return Ok(());
        };
        if let Some(parent) = chemin.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).unwrap_or_default();
        fs::write(chemin, json)
    }

    /// Charge la playlist sauvegardée si elle existe.
    pub fn charger_defaut() -> Self {
        let Some(chemin) = chemin_playlist_defaut() else {
            return Self::nouvelle("Principale");
        };
        match fs::read_to_string(chemin)
            .ok()
            .and_then(|s| serde_json::from_str::<Playlist>(&s).ok())
        {
            Some(mut pl) => {
                if pl.nom.is_empty() {
                    pl.nom = "Principale".into();
                }
                pl.graine_aleatoire = 0x9E37_79B9_7F4A_7C15;
                pl
            }
            None => Self::nouvelle("Principale"),
        }
    }

    /// Fabrique une playlist fictive pour les captures hors écran sans fichier utilisateur.
    pub fn demonstration() -> Self {
        let mut pl = Self::nouvelle("SESSION DEMO");
        let entrees = [
            ("01 — Nocturne en ré mineur", "Ensemble Nord", "Chambre IV", 248.0, "FLAC"),
            ("02 — Signal 440", "Atelier Modulaire", "Télémétrie", 194.0, "FLAC"),
            ("03 — Prélude pour bande magnétique", "Claire V.", "Archives 1978", 312.0, "WAV"),
            ("04 — Étude spectrale n° 3", "K. Lindholm", "Études", 221.0, "OPUS"),
            ("05 — Ligne claire (live)", "Trio Méridien", "Studio B", 276.0, "FLAC"),
            ("06 — Cadence mécanique", "Unit 09", "Séquences", 183.0, "MP3"),
            ("07 — Finale en si bémol", "Quatuor A.", "Concert", 355.0, "FLAC"),
        ];
        for (i, (titre, artiste, album, duree, fmt)) in entrees.iter().enumerate() {
            pl.pistes.push(Piste {
                chemin: PathBuf::from(format!("/exemple/piste_{:02}.{}", i + 1, fmt.to_ascii_lowercase())),
                titre: (*titre).into(),
                artiste: (*artiste).into(),
                album: (*album).into(),
                duree_sec: *duree,
                numero: Some((i + 1) as u32),
                annee: Some(2026),
                format: (*fmt).into(),
            });
        }
        pl.index_courant = Some(1);
        pl
    }

    fn tirer_index(&mut self, borne: usize) -> usize {
        // Xorshift64 déterministe et sans dépendance externe
        let mut x = self.graine_aleatoire;
        if x == 0 {
            x = 0x9E37_79B9_7F4A_7C15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.graine_aleatoire = x;
        (x as usize) % borne.max(1)
    }
}

pub fn chemin_playlist_defaut() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("binamp").join("playlist.json"))
}

fn resoudre_chemin(dossier: &Path, brut: &str) -> PathBuf {
    let nettoye = brut.strip_prefix("file://").unwrap_or(brut);
    let p = PathBuf::from(nettoye);
    if p.is_absolute() {
        p
    } else {
        dossier.join(p)
    }
}

/// Calcule un chemin relatif portable entre `base` et `cible` (sans `..` excessifs).
fn chemin_relatif_depuis(base: &Path, cible: &Path) -> Option<PathBuf> {
    if !base.is_absolute() || !cible.is_absolute() {
        return None;
    }
    let comp_base: Vec<Component<'_>> = base.components().collect();
    let comp_cible: Vec<Component<'_>> = cible.components().collect();
    let mut commun = 0usize;
    while commun < comp_base.len()
        && commun < comp_cible.len()
        && comp_base[commun] == comp_cible[commun]
    {
        commun += 1;
    }
    if commun <= 1 {
        return None;
    }
    let remontees = comp_base.len() - commun;
    if remontees > 4 {
        return None;
    }
    let mut rel = PathBuf::new();
    for _ in 0..remontees {
        rel.push("..");
    }
    for c in &comp_cible[commun..] {
        rel.push(c.as_os_str());
    }
    Some(rel)
}

fn collecter_dossier(dossier: &Path, sortie: &mut Vec<PathBuf>, profondeur: usize) {
    if profondeur == 0 {
        return;
    }
    let Ok(entrees) = fs::read_dir(dossier) else {
        return;
    };
    for entree in entrees.flatten() {
        let p = entree.path();
        let nom = entree.file_name();
        if nom.to_string_lossy().starts_with('.') {
            continue;
        }
        if p.is_dir() {
            collecter_dossier(&p, sortie, profondeur - 1);
        } else if est_fichier_media(&p) {
            sortie.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_et_file_attente() {
        let mut pl = Playlist::demonstration();
        let attendu_4 = pl.pistes[4].titre.clone();
        let attendu_3 = pl.pistes[3].titre.clone();
        pl.choisir(0);
        pl.mettre_en_file(4);
        assert_eq!(pl.suivante(true).unwrap().titre, attendu_4);
        assert_eq!(pl.index_courant, Some(4));
        pl.repetition = ModeRepetition::Piste;
        assert_eq!(pl.suivante(true).unwrap().titre, attendu_4);
        assert_eq!(pl.precedente().unwrap().titre, attendu_3);
    }

    #[test]
    fn filtrage_insensible_a_la_casse() {
        let pl = Playlist::demonstration();
        let res = pl.filtrer("signal");
        assert_eq!(res, vec![1]);
    }

    #[test]
    fn enregistrement_et_chargement_format_playlist() {
        let dir = std::env::temp_dir().join("binamp_test_playlist");
        let _ = fs::create_dir_all(&dir);
        let piste_fictive = dir.join("morceau_01.flac");
        let _ = fs::write(&piste_fictive, b"fLaC");

        let mut pl = Playlist::nouvelle("Sélection Nuit");
        pl.ajouter_piste(Piste {
            chemin: piste_fictive.clone(),
            titre: "Nocturne 01".into(),
            artiste: "Atelier".into(),
            album: "Essais".into(),
            duree_sec: 185.5,
            numero: Some(1),
            annee: Some(2026),
            format: "FLAC".into(),
        });

        let fichier_pl = dir.join("nuit.playlist");
        pl.enregistrer_playlist(&fichier_pl).expect("écriture .playlist");
        assert!(est_fichier_playlist(&fichier_pl));

        let relue = Playlist::charger_fichier_playlist(&fichier_pl).expect("lecture .playlist");
        assert_eq!(relue.nom, "Sélection Nuit");
        assert_eq!(relue.len(), 1);
        assert_eq!(relue.pistes[0].titre, "Nocturne 01");
        assert_eq!(relue.pistes[0].chemin, piste_fictive);
        assert_eq!(relue.fichier_source.as_deref(), Some(fichier_pl.as_path()));

        let mut cible = Playlist::nouvelle("Principale");
        assert_eq!(cible.ajouter_cible(&fichier_pl), 1);
        assert_eq!(cible.nom, "Sélection Nuit");
        assert_eq!(cible.pistes[0].artiste, "Atelier");
    }
}
