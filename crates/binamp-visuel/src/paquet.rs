//! Conteneur de paquets déclaratifs Binamp v3 (archives ZIP + manifeste JSON + médias)
//! partagé par les quatre familles d'extensions :
//! - `.binamptheme` (thèmes complets),
//! - `.binampdeco` (décorations / platines),
//! - `.binampvisu` (visualisations illustrées / animées),
//! - `.binampfx` (habillages et préréglages de racks FX).
//!
//! Tout fichier reste 100 % rétrocompatible avec le format JSON pur :
//! - s'il commence par la signature ZIP (`PK\x03\x04`), il est lu comme un paquet v3
//!   contenant son manifeste JSON (`theme.json` / `deco.json` / `visu.json` / `fx.json`)
//!   et ses médias (`images/`, `polices/`) ;
//! - sinon, il est lu directement comme un manifeste JSON sans média embarqué.

use crate::dessin::Zone;
use binamp_audio::TrameAnalyse;
use crc32fast::Hasher as Crc32Hasher;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use toile::{Couleur, FormatTexture, Image, Lecture, Texture, Toile, Vignette};

/// Signature d'entrée locale d'une archive ZIP standard.
const SIG_LOCALE: [u8; 4] = [0x50, 0x4B, 0x03, 0x04];
/// Signature d'entrée du répertoire central ZIP.
const SIG_CENTRALE: [u8; 4] = [0x50, 0x4B, 0x01, 0x02];
/// Signature de fin de répertoire central ZIP (EOCD).
const SIG_EOCD: [u8; 4] = [0x50, 0x4B, 0x05, 0x06];

/// Plafonds de sécurité pour protéger la mémoire lors du chargement d'un paquet tiers.
const MAX_ENTREES_ZIP: usize = 256;
const MAX_TAILLE_ENTREE_OCTETS: usize = 16 * 1024 * 1024;
const MAX_TAILLE_TOTALE_OCTETS: usize = 64 * 1024 * 1024;
const MAX_DIM_IMAGE_PX: u32 = 4096;

/// Indique si les octets commencent par un en-tête d'archive ZIP.
#[inline]
pub fn est_archive_zip(octets: &[u8]) -> bool {
    octets.len() >= 4 && octets[0..4] == SIG_LOCALE
}

/// Normalise un chemin interne d'archive ZIP et rejette toute tentative de traversée de dossier.
fn normaliser_chemin_interne(brut: &str) -> Result<String, String> {
    let nettoye = brut.replace('\\', "/");
    let nettoye = nettoye.trim_start_matches("./");
    if nettoye.is_empty() || nettoye.starts_with('/') || nettoye.contains(':') {
        return Err(format!("Chemin interne d'archive invalide : {brut}"));
    }
    let mut parts = Vec::new();
    for seg in nettoye.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err(format!("Traversée de dossier interdite dans l'archive : {brut}"));
        }
        parts.push(seg);
    }
    if parts.is_empty() {
        return Err(format!("Chemin interne vide : {brut}"));
    }
    Ok(parts.join("/"))
}

#[inline]
fn lire_u16(b: &[u8], i: usize) -> Option<u16> {
    let s = b.get(i..i + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

#[inline]
fn lire_u32(b: &[u8], i: usize) -> Option<u32> {
    let s = b.get(i..i + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Lit toutes les entrées (méthode Store `0` ou Deflate `8`) d'une archive ZIP standard.
pub fn lire_zip(octets: &[u8]) -> Result<HashMap<String, Vec<u8>>, String> {
    if octets.len() < 22 {
        return Err("Archive ZIP trop courte.".into());
    }
    // Recherche de l'EOCD depuis la fin (en tenant compte d'un commentaire éventuel jusqu'à 65535 o)
    let debut_recherche = octets.len().saturating_sub(22 + 65535);
    let mut pos_eocd = None;
    let mut p = octets.len() - 22;
    loop {
        if octets[p..p + 4] == SIG_EOCD {
            let len_comm = lire_u16(octets, p + 20).unwrap_or(0) as usize;
            if p + 22 + len_comm == octets.len() {
                pos_eocd = Some(p);
                break;
            }
        }
        if p == debut_recherche {
            break;
        }
        p -= 1;
    }
    let eocd = pos_eocd.ok_or_else(|| "Fin de répertoire central ZIP introuvable.".to_string())?;
    let nb_entrees = lire_u16(octets, eocd + 10).ok_or("EOCD tronqué")? as usize;
    let taille_cd = lire_u32(octets, eocd + 12).ok_or("EOCD tronqué")? as usize;
    let offset_cd = lire_u32(octets, eocd + 16).ok_or("EOCD tronqué")? as usize;

    if nb_entrees > MAX_ENTREES_ZIP {
        return Err(format!("Trop d'entrées dans le paquet ({nb_entrees} > {MAX_ENTREES_ZIP})."));
    }
    if offset_cd.saturating_add(taille_cd) > octets.len() {
        return Err("Répertoire central ZIP hors limites.".into());
    }

    let mut result = HashMap::with_capacity(nb_entrees);
    let mut total_decomp = 0usize;
    let mut cur = offset_cd;

    for _ in 0..nb_entrees {
        if cur + 46 > octets.len() || octets[cur..cur + 4] != SIG_CENTRALE {
            return Err("Entrée de répertoire central ZIP invalide.".into());
        }
        let methode = lire_u16(octets, cur + 10).ok_or("CD tronqué")?;
        let crc_attendu = lire_u32(octets, cur + 16).ok_or("CD tronqué")?;
        let taille_comp = lire_u32(octets, cur + 20).ok_or("CD tronqué")? as usize;
        let taille_orig = lire_u32(octets, cur + 24).ok_or("CD tronqué")? as usize;
        let len_nom = lire_u16(octets, cur + 28).ok_or("CD tronqué")? as usize;
        let len_extra = lire_u16(octets, cur + 30).ok_or("CD tronqué")? as usize;
        let len_comm = lire_u16(octets, cur + 32).ok_or("CD tronqué")? as usize;
        let offset_local = lire_u32(octets, cur + 42).ok_or("CD tronqué")? as usize;

        let fin_nom = cur + 46 + len_nom;
        let fin_cd = fin_nom + len_extra + len_comm;
        if fin_cd > octets.len() {
            return Err("Entrée centrale ZIP tronquée.".into());
        }
        let nom_brut = std::str::from_utf8(&octets[cur + 46..fin_nom])
            .map_err(|_| "Nom de fichier non UTF-8 dans l'archive ZIP.")?;
        cur = fin_cd;

        // Ignorer les répertoires explicites
        if nom_brut.ends_with('/') || nom_brut.ends_with('\\') {
            continue;
        }
        let nom = normaliser_chemin_interne(nom_brut)?;

        if taille_orig > MAX_TAILLE_ENTREE_OCTETS {
            return Err(format!("Fichier {nom} trop volumineux dans le paquet ({taille_orig} o)."));
        }
        total_decomp = total_decomp.saturating_add(taille_orig);
        if total_decomp > MAX_TAILLE_TOTALE_OCTETS {
            return Err("Taille totale décompressée du paquet supérieure au plafond autorisé.".into());
        }

        if offset_local + 30 > octets.len() || octets[offset_local..offset_local + 4] != SIG_LOCALE {
            return Err(format!("En-tête local ZIP invalide pour {nom}."));
        }
        let l_nom = lire_u16(octets, offset_local + 26).ok_or("En-tête local tronqué")? as usize;
        let l_extra = lire_u16(octets, offset_local + 28).ok_or("En-tête local tronqué")? as usize;
        let debut_data = offset_local + 30 + l_nom + l_extra;
        let fin_data = debut_data.saturating_add(taille_comp);
        if fin_data > octets.len() {
            return Err(format!("Données compressées tronquées pour {nom}."));
        }
        let donnees_comp = &octets[debut_data..fin_data];

        let contenu = match methode {
            0 => donnees_comp.to_vec(),
            8 => {
                let mut dec = DeflateDecoder::new(donnees_comp);
                let mut out = Vec::with_capacity(taille_orig.min(1024 * 1024));
                let mut limite = dec.by_ref().take((MAX_TAILLE_ENTREE_OCTETS + 1) as u64);
                limite
                    .read_to_end(&mut out)
                    .map_err(|e| format!("Décompression Deflate échouée pour {nom} : {e}"))?;
                if out.len() > MAX_TAILLE_ENTREE_OCTETS {
                    return Err(format!("Fichier décompressé {nom} dépasse la limite autorisée."));
                }
                out
            }
            autre => {
                return Err(format!("Méthode ZIP non prise en charge ({autre}) pour {nom}."));
            }
        };

        let mut hasher = Crc32Hasher::new();
        hasher.update(&contenu);
        let crc_lu = hasher.finalize();
        if crc_lu != crc_attendu {
            return Err(format!("Somme CRC-32 invalide pour {nom}."));
        }

        result.insert(nom, contenu);
    }

    Ok(result)
}

/// Écrit une archive ZIP standard (Store pour images déjà compressées PNG/WebP/JPG, Deflate pour texte/JSON).
pub fn ecrire_zip(entrees: &[(&str, &[u8])]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut cd = Vec::new();
    let mut nb: u16 = 0;

    for &(chemin_brut, donnees) in entrees {
        let nom = normaliser_chemin_interne(chemin_brut)?;
        let nom_bytes = nom.as_bytes();
        let offset_local = out.len() as u32;

        let mut hasher = Crc32Hasher::new();
        hasher.update(donnees);
        let crc = hasher.finalize();

        let deja_compresse = nom.ends_with(".png")
            || nom.ends_with(".webp")
            || nom.ends_with(".jpg")
            || nom.ends_with(".jpeg");

        let (methode, payload): (u16, Vec<u8>) = if deja_compresse || donnees.len() < 64 {
            (0, donnees.to_vec())
        } else {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(donnees)
                .map_err(|e| format!("Compression Deflate impossible pour {nom} : {e}"))?;
            let comp = enc
                .finish()
                .map_err(|e| format!("Finalisation Deflate impossible pour {nom} : {e}"))?;
            if comp.len() < donnees.len() {
                (8, comp)
            } else {
                (0, donnees.to_vec())
            }
        };

        let taille_comp = payload.len() as u32;
        let taille_orig = donnees.len() as u32;

        // En-tête local
        out.extend_from_slice(&SIG_LOCALE);
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // flag UTF-8
        out.extend_from_slice(&methode.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&taille_comp.to_le_bytes());
        out.extend_from_slice(&taille_orig.to_le_bytes());
        out.extend_from_slice(&(nom_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(nom_bytes);
        out.extend_from_slice(&payload);

        // Entrée répertoire central
        cd.extend_from_slice(&SIG_CENTRALE);
        cd.extend_from_slice(&20u16.to_le_bytes()); // version made by
        cd.extend_from_slice(&20u16.to_le_bytes()); // version needed
        cd.extend_from_slice(&0x0800u16.to_le_bytes()); // flag UTF-8
        cd.extend_from_slice(&methode.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&taille_comp.to_le_bytes());
        cd.extend_from_slice(&taille_orig.to_le_bytes());
        cd.extend_from_slice(&(nom_bytes.len() as u16).to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes()); // extra len
        cd.extend_from_slice(&0u16.to_le_bytes()); // comment len
        cd.extend_from_slice(&0u16.to_le_bytes()); // disk number
        cd.extend_from_slice(&0u16.to_le_bytes()); // internal attr
        cd.extend_from_slice(&0u32.to_le_bytes()); // external attr
        cd.extend_from_slice(&offset_local.to_le_bytes());
        cd.extend_from_slice(nom_bytes);

        nb = nb.checked_add(1).ok_or("Trop d'entrées dans l'archive ZIP")?;
    }

    let offset_cd = out.len() as u32;
    let taille_cd = cd.len() as u32;
    out.extend_from_slice(&cd);

    // Fin du répertoire central (EOCD)
    out.extend_from_slice(&SIG_EOCD);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&nb.to_le_bytes());
    out.extend_from_slice(&nb.to_le_bytes());
    out.extend_from_slice(&taille_cd.to_le_bytes());
    out.extend_from_slice(&offset_cd.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    Ok(out)
}

/// Ressources binaires extraites d'un paquet ZIP v3 (images, polices…), indexées par chemin interne.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RessourcesPaquet {
    pub fichiers: HashMap<String, Vec<u8>>,
}

impl RessourcesPaquet {
    pub fn vide() -> Self {
        Self::default()
    }

    pub fn est_vide(&self) -> bool {
        self.fichiers.is_empty()
    }

    pub fn obtenir(&self, chemin: &str) -> Option<&[u8]> {
        let cle = normaliser_chemin_interne(chemin).ok()?;
        self.fichiers.get(&cle).map(Vec::as_slice)
    }
}

/// Extrait le manifeste JSON et les ressources binaires d'un paquet (ZIP v3 ou JSON brut).
pub fn deballer_paquet(
    octets: &[u8],
    noms_manifeste: &[&str],
) -> Result<(String, RessourcesPaquet), String> {
    if est_archive_zip(octets) {
        let mut fichiers = lire_zip(octets)?;
        let cle_manifeste = noms_manifeste
            .iter()
            .find(|&&nom| fichiers.contains_key(nom))
            .copied()
            .or_else(|| {
                fichiers
                    .keys()
                    .find(|k| !k.contains('/') && k.ends_with(".json"))
                    .map(String::as_str)
            })
            .map(str::to_string)
            .ok_or_else(|| {
                format!(
                    "Manifeste JSON introuvable dans le paquet ZIP (attendu : {}).",
                    noms_manifeste.join(" ou ")
                )
            })?;
        let raw = fichiers
            .remove(&cle_manifeste)
            .ok_or("Manifeste absent")?;
        let json = String::from_utf8(raw)
            .map_err(|_| format!("Le manifeste {cle_manifeste} n'est pas un UTF-8 valide."))?;
        Ok((json, RessourcesPaquet { fichiers }))
    } else {
        let json = std::str::from_utf8(octets)
            .map_err(|_| "Le fichier n'est ni un paquet ZIP ni un JSON UTF-8 valide.")?
            .to_string();
        Ok((json, RessourcesPaquet::vide()))
    }
}

/// Mode d'ajustement d'une image de fond dans sa zone cible.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeAjustementImage {
    /// Remplit toute la zone en conservant les proportions (recadrage centré).
    #[default]
    Couvrir,
    /// Affiche l'image entière en conservant les proportions.
    Contenir,
    /// Étire l'image exactement sur la zone.
    Etirer,
    /// Répète la texture en mosaïque sans déformation.
    Tuile,
}

/// Plan de superposition d'un calque illustré ou animé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanCalque {
    #[default]
    ArrierePlan,
    AvantPlan,
}

/// Ancrage responsive d'un calque dans la fenêtre ou le panneau.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AncrageCalque {
    Centre,
    HautGauche,
    HautDroite,
    BasGauche,
    #[default]
    BasDroite,
    BasCentre,
    Plein,
}

/// Source qui pilote l'avancement des images d'une planche de sprites (*sprite sheet*).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PiloteAnimation {
    /// Boucle temporelle continue (respiration, clignement, ambiance).
    #[default]
    Temps,
    /// Tourne uniquement pendant la lecture audio (figé à l'image 0 en pause).
    Lecture,
    /// Suit l'énergie des graves (0..1 → image 0..N-1).
    Basses,
    /// Suit le niveau RMS global (0..1 → image 0..N-1).
    Niveau,
    /// Suit la crête instantanée (0..1 → image 0..N-1).
    Crete,
}

/// Image de fond déclarative d'un thème, d'une décoration, d'une visu ou d'un rack FX.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FondImage {
    pub chemin: String,
    pub mode: ModeAjustementImage,
    pub opacite: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teinte: Option<String>,
}

impl Default for FondImage {
    fn default() -> Self {
        Self {
            chemin: String::new(),
            mode: ModeAjustementImage::Couvrir,
            opacite: 1.0,
            teinte: None,
        }
    }
}

/// Bordure de panneau redimensionnable en 9 tranches (*9-slice*) : 4 coins fixes, 4 bords étirés, centre étiré.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CadreNeufTranches {
    pub chemin: String,
    /// Marges `[gauche, haut, droite, bas]` en pixels de l'image source.
    pub marges: [u32; 4],
    /// Facteur d'échelle à l'écran (1.0 = 1:1 en pixels CSS).
    pub echelle: f32,
    pub opacite: f32,
}

impl Default for CadreNeufTranches {
    fn default() -> Self {
        Self {
            chemin: String::new(),
            marges: [16, 16, 16, 16],
            echelle: 1.0,
            opacite: 1.0,
        }
    }
}

/// Paramètres de découpe d'une planche de sprites animée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlancheSprites {
    pub colonnes: u32,
    pub lignes: u32,
    pub nb_images: u32,
    pub ips: f32,
    pub pilote: PiloteAnimation,
}

impl Default for PlancheSprites {
    fn default() -> Self {
        Self {
            colonnes: 4,
            lignes: 1,
            nb_images: 4,
            ips: 8.0,
            pilote: PiloteAnimation::Temps,
        }
    }
}

/// Modulation temps réel d'un calque au rythme de l'audio (pulsation, rebond, éclat).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReactiviteAudioCalque {
    /// Facteur d'agrandissement supplémentaire sur le beat / graves (ex. 0.08 = +8 %).
    pub echelle_beat: f32,
    /// Variation d'opacité ajoutée sur le niveau audio (ex. 0.25).
    pub opacite_beat: f32,
    /// Rebond vertical en pixels sur les graves (négatif = saute vers le haut).
    pub decalage_y_beat: f32,
}

/// Calque illustré ou animé (personnage, mascotte, logo, reflet, décor) posé sur un panneau ou la fenêtre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalqueMedia {
    pub chemin: String,
    pub plan: PlanCalque,
    pub ancrage: AncrageCalque,
    /// Taille relative `[largeur, hauteur]` (0..1) par rapport à la zone ; si `None`, utilise `taille_px` ou taille source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taille_rel: Option<[f32; 2]>,
    /// Taille explicite en pixels CSS `[largeur, hauteur]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taille_px: Option<[f32; 2]>,
    /// Décalage en pixels CSS depuis le point d'ancrage.
    pub decalage_px: [f32; 2],
    pub opacite: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite: Option<PlancheSprites>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactif_audio: Option<ReactiviteAudioCalque>,
}

impl Default for CalqueMedia {
    fn default() -> Self {
        Self {
            chemin: String::new(),
            plan: PlanCalque::AvantPlan,
            ancrage: AncrageCalque::BasDroite,
            taille_rel: None,
            taille_px: None,
            decalage_px: [0.0, 0.0],
            opacite: 1.0,
            sprite: None,
            reactif_audio: None,
        }
    }
}

/// Sprite de commande nommée (bouton multi-états ou potentiomètre/VU-mètre *filmstrip* N frames).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpriteControle {
    pub chemin: String,
    /// Nombre d'images empilées (ex. 4 pour normal/survol/appuyé/actif, ou 64/128 pour un knob filmstrip).
    pub nb_images: u32,
    /// Vrai si la planche est empilée verticalement (format standard KnobMan / VST), faux si horizontale.
    pub vertical: bool,
}

impl Default for SpriteControle {
    fn default() -> Self {
        Self {
            chemin: String::new(),
            nb_images: 1,
            vertical: true,
        }
    }
}

/// Bloc média déclaratif optionnel commun aux 4 familles de paquets Binamp v3.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediasPaquet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fond: Option<FondImage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cadre_9slice: Option<CadreNeufTranches>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub calques: Vec<CalqueMedia>,
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub sprites: HashMap<String, SpriteControle>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub polices: Vec<String>,
}

impl MediasPaquet {
    pub fn est_vide(&self) -> bool {
        self.fond.is_none()
            && self.cadre_9slice.is_none()
            && self.calques.is_empty()
            && self.sprites.is_empty()
            && self.polices.is_empty()
    }

    /// Indique si au moins un calque demande une animation continue (hors simple lecture).
    pub fn a_animation_continue(&self) -> bool {
        self.calques.iter().any(|c| {
            c.sprite
                .as_ref()
                .is_some_and(|s| s.nb_images > 1 && s.pilote == PiloteAnimation::Temps)
        })
    }

    /// Indique si au moins un calque réagit à la lecture ou à l'audio en direct.
    pub fn a_animation_audio(&self) -> bool {
        self.calques.iter().any(|c| {
            c.reactif_audio.is_some()
                || c.sprite
                    .as_ref()
                    .is_some_and(|s| s.nb_images > 1 && s.pilote != PiloteAnimation::Temps)
        })
    }
}

/// Texture GPU décodée avec ses dimensions source en pixels.
#[derive(Clone, Copy, Debug)]
pub struct TextureMedia {
    pub texture: Texture,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Banque GPU des textures chargées pour un paquet v3 actif (thème, déco, visu ou FX).
#[derive(Default)]
pub struct BanqueMediasGpu {
    pub clef: String,
    pub textures: HashMap<String, TextureMedia>,
}

impl BanqueMediasGpu {
    /// Libère proprement toutes les textures GPU actuellement détenues par cette banque.
    pub fn vider(&mut self, toile: &mut Toile) {
        for (_, tm) in self.textures.drain() {
            toile.liberer_texture(tm.texture);
        }
        self.clef.clear();
    }

    /// Oublie les handles GPU périmés après reconstruction du contexte graphique, sans libérer sur la nouvelle toile.
    pub fn oublier_gpu(&mut self) {
        self.textures.clear();
        self.clef.clear();
    }

    /// Charge toutes les images référencées par `medias` depuis `ressources` dans la toile GPU.
    pub fn charger(
        &mut self,
        toile: &mut Toile,
        clef: impl Into<String>,
        medias: &MediasPaquet,
        ressources: &RessourcesPaquet,
    ) {
        let clef = clef.into();
        if self.clef == clef && !self.textures.is_empty() {
            return;
        }
        self.vider(toile);
        self.clef = clef;

        let mut chemins: Vec<&str> = Vec::new();
        if let Some(ref f) = medias.fond {
            if !f.chemin.is_empty() {
                chemins.push(f.chemin.as_str());
            }
        }
        if let Some(ref c) = medias.cadre_9slice {
            if !c.chemin.is_empty() {
                chemins.push(c.chemin.as_str());
            }
        }
        for calque in &medias.calques {
            if !calque.chemin.is_empty() {
                chemins.push(calque.chemin.as_str());
            }
        }
        for sp in medias.sprites.values() {
            if !sp.chemin.is_empty() {
                chemins.push(sp.chemin.as_str());
            }
        }

        for chemin in chemins {
            let Ok(norm) = normaliser_chemin_interne(chemin) else {
                continue;
            };
            if self.textures.contains_key(&norm) {
                continue;
            }
            let Some(octets) = ressources.fichiers.get(&norm) else {
                continue;
            };
            if let Ok((w, h, rgba)) = decoder_image_rgba(octets) {
                let tex = toile.creer_texture(w, h, FormatTexture::Couleur, true);
                toile.ecrire_texture(tex, [0, 0, w, h], &rgba);
                self.textures.insert(
                    norm,
                    TextureMedia {
                        texture: tex,
                        largeur: w,
                        hauteur: h,
                    },
                );
            }
        }
    }

    pub fn obtenir(&self, chemin: &str) -> Option<TextureMedia> {
        let norm = normaliser_chemin_interne(chemin).ok()?;
        self.textures.get(&norm).copied()
    }
}

/// Décode un buffer PNG, WebP ou JPEG en pixels RGBA8 prémultipliés/droits, bornés à `MAX_DIM_IMAGE_PX`.
pub fn decoder_image_rgba(octets: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let img = image::load_from_memory(octets)
        .map_err(|e| format!("Décodage image impossible : {e}"))?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 || w > MAX_DIM_IMAGE_PX || h > MAX_DIM_IMAGE_PX {
        return Err(format!("Dimensions d'image hors limites : {w}×{h}"));
    }
    let rgba = img.to_rgba8();
    Ok((w, h, rgba.into_raw()))
}

fn couleur_teinte(teinte: Option<&str>, opacite: f32) -> Couleur {
    let base = teinte.map(Couleur::hex).unwrap_or(Couleur([255, 255, 255, 255]));
    let a = ((base.0[3] as f32) * opacite.clamp(0.0, 1.0)).round() as u8;
    Couleur([base.0[0], base.0[1], base.0[2], a])
}

/// Calcule les rectangles destination et coordonnées UV d'une image de fond selon son mode d'ajustement.
pub fn calcul_rect_et_uv_fond(
    zone: Zone,
    tex_w: f32,
    tex_h: f32,
    mode: ModeAjustementImage,
) -> (Zone, [f32; 4]) {
    if zone.l <= 0.0 || zone.h <= 0.0 || tex_w <= 0.0 || tex_h <= 0.0 {
        return (zone, [0.0, 0.0, 1.0, 1.0]);
    }
    let ratio_z = zone.l / zone.h;
    let ratio_t = tex_w / tex_h;
    match mode {
        ModeAjustementImage::Etirer => (zone, [0.0, 0.0, 1.0, 1.0]),
        ModeAjustementImage::Couvrir => {
            if ratio_z > ratio_t {
                let vh = ratio_t / ratio_z;
                let v0 = (1.0 - vh) * 0.5;
                (zone, [0.0, v0, 1.0, v0 + vh])
            } else {
                let uw = ratio_z / ratio_t;
                let u0 = (1.0 - uw) * 0.5;
                (zone, [u0, 0.0, u0 + uw, 1.0])
            }
        }
        ModeAjustementImage::Contenir => {
            let (dl, dh) = if ratio_z > ratio_t {
                (zone.h * ratio_t, zone.h)
            } else {
                (zone.l, zone.l / ratio_t)
            };
            let dx = zone.x + (zone.l - dl) * 0.5;
            let dy = zone.y + (zone.h - dh) * 0.5;
            (Zone::new(dx, dy, dl, dh), [0.0, 0.0, 1.0, 1.0])
        }
        ModeAjustementImage::Tuile => (zone, [0.0, 0.0, 1.0, 1.0]),
    }
}

/// Peint le fond illustré d'un paquet sur `zone`.
pub fn peindre_fond_media(
    image: &mut Image,
    rep: u32,
    zone: Zone,
    banque: &BanqueMediasGpu,
    fond: &FondImage,
) {
    let Some(tm) = banque.obtenir(&fond.chemin) else {
        return;
    };
    if zone.l <= 0.0 || zone.h <= 0.0 || fond.opacite <= 0.005 {
        return;
    }
    let teinte = couleur_teinte(fond.teinte.as_deref(), fond.opacite);
    if fond.mode == ModeAjustementImage::Tuile {
        let tw = (tm.largeur as f32).max(16.0);
        let th = (tm.hauteur as f32).max(16.0);
        let mut y = zone.y;
        while y < zone.bas() {
            let h_rest = (zone.bas() - y).min(th);
            let v1 = h_rest / th;
            let mut x = zone.x;
            while x < zone.droite() {
                let w_rest = (zone.droite() - x).min(tw);
                let u1 = w_rest / tw;
                image.vignette(
                    tm.texture,
                    Vignette {
                        rect: [x, y, w_rest, h_rest],
                        uv: [0.0, 0.0, u1, v1],
                        teinte,
                        repere: rep,
                        lecture: Lecture::Image as u32,
                    },
                );
                x += tw;
            }
            y += th;
        }
        return;
    }

    let (dest, uv) = calcul_rect_et_uv_fond(zone, tm.largeur as f32, tm.hauteur as f32, fond.mode);
    image.vignette(
        tm.texture,
        Vignette {
            rect: [dest.x, dest.y, dest.l, dest.h],
            uv,
            teinte,
            repere: rep,
            lecture: Lecture::Image as u32,
        },
    );
}

/// Calcule les 9 quads `(rect_dest, uv)` d'un panneau 9-slice sans déformation des coins.
pub fn calcul_neuf_tranches(
    zone: Zone,
    tex_w: f32,
    tex_h: f32,
    marges: [u32; 4],
    echelle: f32,
) -> Vec<([f32; 4], [f32; 4])> {
    if zone.l <= 0.0 || zone.h <= 0.0 || tex_w <= 1.0 || tex_h <= 1.0 {
        return Vec::new();
    }
    let ech = echelle.clamp(0.1, 4.0);
    let [mg, mh, md, mb] = [
        (marges[0] as f32).min(tex_w * 0.49),
        (marges[1] as f32).min(tex_h * 0.49),
        (marges[2] as f32).min(tex_w * 0.49),
        (marges[3] as f32).min(tex_h * 0.49),
    ];
    let dg = (mg * ech).min(zone.l * 0.5);
    let dd = (md * ech).min(zone.l * 0.5);
    let dh = (mh * ech).min(zone.h * 0.5);
    let db = (mb * ech).min(zone.h * 0.5);

    let xs = [zone.x, zone.x + dg, (zone.droite() - dd).max(zone.x + dg), zone.droite()];
    let ys = [zone.y, zone.y + dh, (zone.bas() - db).max(zone.y + dh), zone.bas()];
    let us = [0.0, mg / tex_w, (tex_w - md) / tex_w, 1.0];
    let vs = [0.0, mh / tex_h, (tex_h - mb) / tex_h, 1.0];

    let mut quads = Vec::with_capacity(9);
    for iy in 0..3 {
        let rh = ys[iy + 1] - ys[iy];
        if rh <= 0.01 {
            continue;
        }
        for ix in 0..3 {
            let rw = xs[ix + 1] - xs[ix];
            if rw <= 0.01 {
                continue;
            }
            quads.push((
                [xs[ix], ys[iy], rw, rh],
                [us[ix], vs[iy], us[ix + 1], vs[iy + 1]],
            ));
        }
    }
    quads
}

/// Peint un cadre redimensionnable 9-slice sur `zone`.
pub fn peindre_neuf_tranches(
    image: &mut Image,
    rep: u32,
    zone: Zone,
    banque: &BanqueMediasGpu,
    cadre: &CadreNeufTranches,
) {
    let Some(tm) = banque.obtenir(&cadre.chemin) else {
        return;
    };
    if cadre.opacite <= 0.005 {
        return;
    }
    let teinte = couleur_teinte(None, cadre.opacite);
    for (rect, uv) in calcul_neuf_tranches(
        zone,
        tm.largeur as f32,
        tm.hauteur as f32,
        cadre.marges,
        cadre.echelle,
    ) {
        image.vignette(
            tm.texture,
            Vignette {
                rect,
                uv,
                teinte,
                repere: rep,
                lecture: Lecture::Image as u32,
            },
        );
    }
}

/// Calcule les UV de l'image `index` dans une planche de sprites `(colonnes × lignes)`.
pub fn uv_planche_sprites(colonnes: u32, lignes: u32, index: u32) -> [f32; 4] {
    let cols = colonnes.max(1);
    let ligs = lignes.max(1);
    let idx = index % (cols * ligs);
    let cx = idx % cols;
    let cy = idx / cols;
    let u0 = cx as f32 / cols as f32;
    let u1 = (cx + 1) as f32 / cols as f32;
    let v0 = cy as f32 / ligs as f32;
    let v1 = (cy + 1) as f32 / ligs as f32;
    [u0, v0, u1, v1]
}

/// Calcule l'indice de frame courante d'une planche de sprites selon son pilote.
pub fn indice_frame_sprite(
    sprite: &PlancheSprites,
    temps_sec: f32,
    en_lecture: bool,
    trame: Option<&TrameAnalyse>,
) -> u32 {
    let n = sprite.nb_images.max(1);
    if n == 1 {
        return 0;
    }
    let niveau_trame = |t: &TrameAnalyse| -> f32 { ((t.rms_g + t.rms_d) * 0.5).clamp(0.0, 1.0) };
    let crete_trame = |t: &TrameAnalyse| -> f32 { t.crete_g.max(t.crete_d).clamp(0.0, 1.0) };
    let basses_trame = |t: &TrameAnalyse| -> f32 {
        let sum: f32 = t.bandes.iter().take(6).copied().sum();
        (sum / 6.0).clamp(0.0, 1.0)
    };
    match sprite.pilote {
        PiloteAnimation::Temps => {
            let ips = sprite.ips.max(0.1);
            ((temps_sec.max(0.0) * ips).floor() as u32) % n
        }
        PiloteAnimation::Lecture => {
            if !en_lecture {
                0
            } else {
                let ips = sprite.ips.max(0.1);
                ((temps_sec.max(0.0) * ips).floor() as u32) % n
            }
        }
        PiloteAnimation::Basses => {
            let v = trame.map(basses_trame).unwrap_or(0.0);
            ((v * (n as f32 - 0.001)).floor() as u32).min(n - 1)
        }
        PiloteAnimation::Niveau => {
            let v = trame.map(niveau_trame).unwrap_or(0.0);
            ((v * (n as f32 - 0.001)).floor() as u32).min(n - 1)
        }
        PiloteAnimation::Crete => {
            let v = trame.map(crete_trame).unwrap_or(0.0);
            ((v * (n as f32 - 0.001)).floor() as u32).min(n - 1)
        }
    }
}

/// Peint tous les calques illustrés/animés d'un `plan` donné (`ArrierePlan` ou `AvantPlan`) dans `zone`.
pub fn peindre_calques_media(
    image: &mut Image,
    rep: u32,
    zone: Zone,
    banque: &BanqueMediasGpu,
    medias: &MediasPaquet,
    plan: PlanCalque,
    temps_sec: f32,
    en_lecture: bool,
    trame: Option<&TrameAnalyse>,
) {
    let basses = trame
        .map(|t| (t.bandes.iter().take(6).copied().sum::<f32>() / 6.0).clamp(0.0, 1.0))
        .unwrap_or(0.0);
    let niveau = trame
        .map(|t| ((t.rms_g + t.rms_d) * 0.5).clamp(0.0, 1.0))
        .unwrap_or(0.0);

    for calque in &medias.calques {
        if calque.plan != plan {
            continue;
        }
        let Some(tm) = banque.obtenir(&calque.chemin) else {
            continue;
        };
        let (uv, frame_w, frame_h) = if let Some(ref sp) = calque.sprite {
            let idx = indice_frame_sprite(sp, temps_sec, en_lecture, trame);
            let cols = sp.colonnes.max(1);
            let ligs = sp.lignes.max(1);
            (
                uv_planche_sprites(cols, ligs, idx),
                (tm.largeur as f32 / cols as f32).max(1.0),
                (tm.hauteur as f32 / ligs as f32).max(1.0),
            )
        } else {
            ([0.0, 0.0, 1.0, 1.0], tm.largeur as f32, tm.hauteur as f32)
        };

        let (mut dl, mut dh) = if calque.ancrage == AncrageCalque::Plein {
            (zone.l, zone.h)
        } else if let Some([rl, rh]) = calque.taille_rel {
            let l = if rl > 0.0 { zone.l * rl } else { frame_w };
            let h = if rh > 0.0 {
                zone.h * rh
            } else {
                l * (frame_h / frame_w)
            };
            (l, h)
        } else if let Some([pl, ph]) = calque.taille_px {
            (pl.max(1.0), ph.max(1.0))
        } else {
            (frame_w, frame_h)
        };

        let mut dy_audio = 0.0;
        let mut op = calque.opacite;
        if let Some(ref ra) = calque.reactif_audio {
            let ech = 1.0 + ra.echelle_beat * basses;
            dl *= ech;
            dh *= ech;
            dy_audio = ra.decalage_y_beat * basses;
            op = (op + ra.opacite_beat * niveau).clamp(0.0, 1.0);
        }
        if op <= 0.005 || dl <= 0.5 || dh <= 0.5 {
            continue;
        }

        let (bx, by) = match calque.ancrage {
            AncrageCalque::Plein => (zone.x, zone.y),
            AncrageCalque::Centre => (zone.x + (zone.l - dl) * 0.5, zone.y + (zone.h - dh) * 0.5),
            AncrageCalque::HautGauche => (zone.x, zone.y),
            AncrageCalque::HautDroite => (zone.droite() - dl, zone.y),
            AncrageCalque::BasGauche => (zone.x, zone.bas() - dh),
            AncrageCalque::BasDroite => (zone.droite() - dl, zone.bas() - dh),
            AncrageCalque::BasCentre => (zone.x + (zone.l - dl) * 0.5, zone.bas() - dh),
        };
        let x = bx + calque.decalage_px[0];
        let y = by + calque.decalage_px[1] + dy_audio;

        image.vignette(
            tm.texture,
            Vignette {
                rect: [x, y, dl, dh],
                uv,
                teinte: couleur_teinte(None, op),
                repere: rep,
                lecture: Lecture::Image as u32,
            },
        );
    }
}

/// Peint un potentiomètre ou VU-mètre *filmstrip* (N frames empilées) selon une valeur normalisée `0.0..=1.0`.
pub fn peindre_filmstrip(
    image: &mut Image,
    rep: u32,
    zone: Zone,
    banque: &BanqueMediasGpu,
    sprite: &SpriteControle,
    valeur_norm: f32,
) -> bool {
    let Some(tm) = banque.obtenir(&sprite.chemin) else {
        return false;
    };
    let n = sprite.nb_images.max(1);
    let idx = ((valeur_norm.clamp(0.0, 1.0) * (n as f32 - 0.001)).floor() as u32).min(n - 1);
    let uv = if sprite.vertical {
        uv_planche_sprites(1, n, idx)
    } else {
        uv_planche_sprites(n, 1, idx)
    };
    image.vignette(
        tm.texture,
        Vignette {
            rect: [zone.x, zone.y, zone.l, zone.h],
            uv,
            teinte: Couleur([255, 255, 255, 255]),
            repere: rep,
            lecture: Lecture::Image as u32,
        },
    );
    true
}

/// Peint un bouton nommé depuis sa planche d'états (0 = normal, 1 = survol, 2 = appuyé, 3 = actif).
pub fn peindre_bouton_sprite(
    image: &mut Image,
    rep: u32,
    zone: Zone,
    banque: &BanqueMediasGpu,
    sprite: &SpriteControle,
    etat_index: u32,
) -> bool {
    let n = sprite.nb_images.max(1);
    let norm = if n <= 1 {
        0.0
    } else {
        (etat_index.min(n - 1) as f32) / (n as f32 - 0.5)
    };
    peindre_filmstrip(image, rep, zone, banque, sprite, norm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_store_et_deflate_aller_retour_avec_crc() {
        let json = br#"{"version":3,"nom":"Pack Test","description":"Une longue description repetee repetee repetee repetee"}"#;
        let fake_png = [0x89u8, b'P', b'N', b'G', 1, 2, 3, 4, 5, 6];
        let zip = ecrire_zip(&[("theme.json", json), ("images/fond.png", &fake_png)])
            .expect("écriture ZIP");
        assert!(est_archive_zip(&zip));

        let (manifeste, res) = deballer_paquet(&zip, &["theme.json"]).expect("lecture ZIP");
        assert_eq!(manifeste.as_bytes(), json);
        assert_eq!(res.obtenir("images/fond.png"), Some(fake_png.as_slice()));
    }

    #[test]
    fn zip_rejette_traversee_dossier() {
        let err = ecrire_zip(&[("../secret.txt", b"non")]);
        assert!(err.is_err());
    }

    #[test]
    fn neuf_tranches_conserve_dimensions_coins() {
        let quads = calcul_neuf_tranches(Zone::new(10.0, 20.0, 200.0, 100.0), 64.0, 64.0, [12, 10, 12, 10], 1.0);
        assert_eq!(quads.len(), 9);
        // Coin haut-gauche : exactement 12 × 10 px
        assert_eq!(quads[0].0, [10.0, 20.0, 12.0, 10.0]);
        // Centre : 200 - 24 = 176 par 100 - 20 = 80
        assert_eq!(quads[4].0, [22.0, 30.0, 176.0, 80.0]);
        // Coin bas-droite : 12 × 10 px
        assert_eq!(quads[8].0, [198.0, 110.0, 12.0, 10.0]);
    }

    #[test]
    fn sprite_sheet_et_pilote_audio_calculent_les_bonnes_uv() {
        let sp = PlancheSprites {
            colonnes: 4,
            lignes: 2,
            nb_images: 8,
            ips: 10.0,
            pilote: PiloteAnimation::Temps,
        };
        assert_eq!(indice_frame_sprite(&sp, 0.25, false, None), 2);
        assert_eq!(uv_planche_sprites(4, 2, 5), [0.25, 0.5, 0.5, 1.0]);

        let sp_beat = PlancheSprites {
            colonnes: 4,
            lignes: 1,
            nb_images: 4,
            ips: 8.0,
            pilote: PiloteAnimation::Basses,
        };
        let mut trame = TrameAnalyse::default();
        trame.bandes[0..6].fill(0.95);
        assert_eq!(indice_frame_sprite(&sp_beat, 0.0, true, Some(&trame)), 3);
    }
}
