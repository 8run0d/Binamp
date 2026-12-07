//! Extraction, mise en cache disque et masquage circulaire CD des pochettes d'album.

use crate::metadonnees::est_fichier_video;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};
use lofty::file::TaggedFileExt;
use lofty::picture::PictureType;
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey};
use std::fs;
use std::path::{Path, PathBuf};

/// Dimension fixe (en pixels) des pochettes mises en cache et rendues sur le disque.
pub const TAILLE_POCHETTE: u32 = 256;

/// Pochette prête à être envoyée sur le GPU :
/// - `rgba` : version circulaire avec trou central (pour le plateau CD du thème Classique) ;
/// - `rgba_carre` : version carrée pleine 256×256 (pour la jaquette de la cassette du thème Papier).
#[derive(Clone, Debug)]
pub struct PochetteDisque {
    pub largeur: u32,
    pub hauteur: u32,
    pub rgba: Vec<u8>,
    pub rgba_carre: Vec<u8>,
    pub chemin_cache: PathBuf,
}

/// Petite boucle vidéo carrée 256×256 RGBA (lecture aller-retour ping-pong sans couture)
/// extraite en arrière-plan pour les fichiers vidéo selon le budget graphique actif.
#[derive(Clone, Debug)]
pub struct BoucleVideo {
    pub largeur: u32,
    pub hauteur: u32,
    pub ips: f32,
    /// Frames carrées `largeur × hauteur × 4` (RGBA8) prêtes pour l'envoi GPU.
    pub frames_carre: Vec<Vec<u8>>,
}

impl BoucleVideo {
    /// Retourne l'indice de frame courant en lecture ping-pong (`0 → N-1 → 0`) pour éviter
    /// toute coupure visuelle au bouclage.
    #[inline]
    pub fn index_frame_pingpong(&self, temps_sec: f32) -> usize {
        let n = self.frames_carre.len();
        if n <= 1 {
            return 0;
        }
        let periode = 2 * (n - 1);
        let pas = (temps_sec.max(0.0) * self.ips.max(1.0)).floor() as usize;
        let m = pas % periode;
        if m < n {
            m
        } else {
            periode - m
        }
    }
}

/// Construit une copie avec masque circulaire CD anti-aliasé depuis un tampon carré RGBA8.
pub fn appliquer_masque_disque_cd(rgba_carre: &[u8], largeur: u32, hauteur: u32) -> Vec<u8> {
    let mut out = rgba_carre.to_vec();
    appliquer_masque_cd(&mut out, largeur, hauteur);
    out
}

/// Extrait en un seul appel `ffmpeg` une petite boucle vidéo carrée 256×256 RGBA
/// (`nb_frames` images à `ips` images/s) depuis un passage représentatif de la vidéo.
pub fn extraire_boucle_video(
    chemin_video: &Path,
    duree_sec: f64,
    nb_frames: usize,
    ips: f32,
) -> Option<BoucleVideo> {
    if !est_fichier_video(chemin_video) || nb_frames < 2 || ips <= 0.5 {
        return None;
    }
    let ffmpeg = trouver_ffmpeg_local()?;
    let n_cible = nb_frames.clamp(2, 48);
    let ips_eff = ips.clamp(2.0, 24.0);
    let octets_par_frame = (TAILLE_POCHETTE * TAILLE_POCHETTE * 4) as usize;
    let filtre = format!(
        "fps={ips_eff:.2},scale={d}:{d}:force_original_aspect_ratio=increase,crop={d}:{d}",
        d = TAILLE_POCHETTE
    );

    // Choisir un instant représentatif hors écran noir d'intro, puis replier pour les vidéos courtes
    let depart_principal = if duree_sec > 12.0 {
        (duree_sec * 0.20).clamp(4.0, 25.0)
    } else if duree_sec > 3.5 {
        1.0
    } else {
        0.0
    };
    let mut departs = vec![depart_principal];
    if depart_principal > 1.5 {
        departs.push(1.0);
    }
    if depart_principal > 0.1 {
        departs.push(0.0);
    }

    for ss in departs {
        let ss_str = format!("{ss:.2}");
        let nb_str = n_cible.to_string();
        let mut cmd = std::process::Command::new(&ffmpeg);
        cmd.args(["-nostdin", "-hide_banner", "-loglevel", "error"]);
        if ss > 0.05 {
            cmd.args(["-ss", &ss_str]);
        }
        cmd.arg("-i")
            .arg(chemin_video)
            .args([
                "-an",
                "-sn",
                "-dn",
                "-vf",
                &filtre,
                "-frames:v",
                &nb_str,
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "pipe:1",
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let Ok(out) = cmd.output() else {
            continue;
        };
        if !out.status.success() || out.stdout.len() < octets_par_frame * 2 {
            continue;
        }
        let nb_reelles = (out.stdout.len() / octets_par_frame).min(n_cible);
        if nb_reelles < 2 {
            continue;
        }
        let mut frames_carre = Vec::with_capacity(nb_reelles);
        for i in 0..nb_reelles {
            let deb = i * octets_par_frame;
            frames_carre.push(out.stdout[deb..deb + octets_par_frame].to_vec());
        }
        // Si toutes les frames sont quasiment noires (fondu long), tenter le repli suivant
        let moy_lum = luminance_moyenne_rgba(&frames_carre[frames_carre.len() / 2]);
        if moy_lum < 6.0 && ss > 0.1 {
            continue;
        }
        return Some(BoucleVideo {
            largeur: TAILLE_POCHETTE,
            hauteur: TAILLE_POCHETTE,
            ips: ips_eff,
            frames_carre,
        });
    }
    None
}

fn luminance_moyenne_rgba(rgba: &[u8]) -> f32 {
    if rgba.len() < 4 {
        return 0.0;
    }
    let mut somme = 0.0_f64;
    let mut n = 0_u64;
    // Sous-échantillonnage rapide 1 pixel sur 16
    for chunk in rgba.chunks_exact(64) {
        somme += 0.299 * chunk[0] as f64 + 0.587 * chunk[1] as f64 + 0.114 * chunk[2] as f64;
        n += 1;
    }
    if n == 0 {
        0.0
    } else {
        (somme / n as f64) as f32
    }
}

/// Dossier local de cache des pochettes carré 256×256 au format PNG.
pub fn dossier_cache_pochettes() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("binamp").join("pochettes"))
}

/// Charge la pochette associée à un fichier audio (depuis le cache disque, les tags embarqués
/// ou une image de dossier), la met en cache en PNG carré 256×256 et applique en mémoire
/// un masque circulaire CD anti-aliasé avec trou central.
pub fn charger_pochette_disque(chemin_audio: &Path) -> Option<PochetteDisque> {
    let fichier_tague = Probe::open(chemin_audio)
        .ok()
        .and_then(|p| p.guess_file_type().ok())
        .and_then(|p| p.read().ok());

    let cle = calculer_cle_cache(chemin_audio, fichier_tague.as_ref());
    let chemin_cache = dossier_cache_pochettes().map(|d| d.join(format!("{cle}.png")));

    let mut rgba = if let Some(ref chemin) = chemin_cache {
        if chemin.is_file() {
            charger_png_cache(chemin)
        } else {
            None
        }
    } else {
        None
    };

    let est_video = est_fichier_video(chemin_audio);
    if rgba.is_none() {
        let octets_source = if est_video {
            // Pour une vidéo, toujours privilégier une vraie frame extraite de la vidéo
            // (jamais une image générique qui traînerait dans le dossier parent).
            extraire_image_ffmpeg(chemin_audio)
                .or_else(|| fichier_tague.as_ref().and_then(extraire_image_embarquee))
                .or_else(|| chercher_image_dossier(chemin_audio))?
        } else {
            fichier_tague
                .as_ref()
                .and_then(extraire_image_embarquee)
                .or_else(|| chercher_image_dossier(chemin_audio))
                .or_else(|| extraire_image_ffmpeg(chemin_audio))?
        };

        let img = image::load_from_memory(&octets_source).ok()?;
        let carree = preparer_carre_256(&img)?;

        if let Some(ref chemin) = chemin_cache {
            if let Some(parent) = chemin.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = carree.save_with_format(chemin, ImageFormat::Png);
        }

        rgba = Some(carree.to_rgba8().into_raw());
    }

    let rgba_carre = rgba?;
    if rgba_carre.len() != (TAILLE_POCHETTE * TAILLE_POCHETTE * 4) as usize {
        return None;
    }
    let mut pixels = rgba_carre.clone();
    appliquer_masque_cd(&mut pixels, TAILLE_POCHETTE, TAILLE_POCHETTE);

    Some(PochetteDisque {
        largeur: TAILLE_POCHETTE,
        hauteur: TAILLE_POCHETTE,
        rgba: pixels,
        rgba_carre,
        chemin_cache: chemin_cache.unwrap_or_default(),
    })
}

/// Génère en mémoire une pochette graphique minimaliste 256×256 circulaire (dégradé radial,
/// secteurs géométriques et anneaux discrets) pour prévisualiser le rendu pochette en mode démo.
pub fn generer_pochette_demo() -> PochetteDisque {
    let l = TAILLE_POCHETTE;
    let h = TAILLE_POCHETTE;
    let mut rgba = vec![0u8; (l * h * 4) as usize];
    let cx = l as f32 * 0.5;
    let cy = h as f32 * 0.5;
    let inv_taille = 1.0 / l as f32;

    for y in 0..h {
        let dy = (y as f32 + 0.5) - cy;
        for x in 0..l {
            let dx = (x as f32 + 0.5) - cx;
            let dist = (dx * dx + dy * dy).sqrt();
            let r_norm = (dist * inv_taille).clamp(0.0, 0.5) * 2.0;
            let angle = dy.atan2(dx);

            // Base géométrique sombre ardoise/pétrole avec dégradé radial doux
            let mut r = 24.0 + (1.0 - r_norm) * 22.0;
            let mut g = 30.0 + (1.0 - r_norm) * 28.0;
            let mut b = 40.0 + (1.0 - r_norm) * 34.0;

            // Secteur diagonal asymétrique pour rendre la rotation immédiatement lisible
            let diag = (dx * 0.78 + dy * 0.62) * inv_taille;
            if diag > 0.04 {
                let k = ((diag - 0.04) / 0.36).clamp(0.0, 1.0);
                let lisse = k * k * (3.0 - 2.0 * k);
                r += lisse * 78.0;
                g += lisse * 42.0;
                b += lisse * 18.0;
            } else if diag < -0.14 {
                let k = ((-0.14 - diag) / 0.28).clamp(0.0, 1.0);
                let lisse = k * k * (3.0 - 2.0 * k);
                r += lisse * 12.0;
                g += lisse * 34.0;
                b += lisse * 44.0;
            }

            // Onde angulaire très subtile façon reflet pressage électronique
            let reflet = (angle * 2.0 - 0.7).cos() * 0.5 + 0.5;
            let intensite_reflet = reflet.powi(3) * (1.0 - (r_norm - 0.62).abs() * 1.4).max(0.0);
            r += intensite_reflet * 20.0;
            g += intensite_reflet * 22.0;
            b += intensite_reflet * 26.0;

            // Anneaux concentriques discrets style vinyle / graphique suisse
            for &anneau in &[0.36_f32, 0.54, 0.72, 0.86] {
                let d_an = (r_norm - anneau).abs();
                if d_an < 0.009 {
                    let k = 1.0 - d_an / 0.009;
                    r += k * 28.0;
                    g += k * 28.0;
                    b += k * 30.0;
                }
            }

            // Arc graphique géométrique sur un quadrant
            if (0.58..0.67).contains(&r_norm) && (-1.15..-0.18).contains(&angle) {
                r = r * 0.45 + 128.0;
                g = g * 0.45 + 68.0;
                b = b * 0.45 + 32.0;
            }

            // Fine couronne intérieure sobre autour du moyeu
            if r_norm < 0.33 {
                let t = ((0.33 - r_norm) / 0.03).clamp(0.0, 1.0);
                r = r * (1.0 - t * 0.35) + 14.0 * (t * 0.35);
                g = g * (1.0 - t * 0.35) + 16.0 * (t * 0.35);
                b = b * (1.0 - t * 0.35) + 20.0 * (t * 0.35);
            }

            let idx = ((y * l + x) * 4) as usize;
            rgba[idx] = r.clamp(0.0, 255.0).round() as u8;
            rgba[idx + 1] = g.clamp(0.0, 255.0).round() as u8;
            rgba[idx + 2] = b.clamp(0.0, 255.0).round() as u8;
            rgba[idx + 3] = 255;
        }
    }

    let rgba_carre = rgba.clone();
    appliquer_masque_cd(&mut rgba, l, h);

    PochetteDisque {
        largeur: l,
        hauteur: h,
        rgba,
        rgba_carre,
        chemin_cache: PathBuf::new(),
    }
}

/// Calcule la clé de cache FNV-1a 64 bits en hexadécimal : partagée par album lorsqu'un tag
/// d'album est présent, sinon dérivée du chemin canonique du fichier audio.
fn calculer_cle_cache(chemin_audio: &Path, fichier: Option<&lofty::file::TaggedFile>) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;

    let mut album_trouve = String::new();
    let mut artiste_trouve = String::new();

    if let Some(f) = fichier {
        if let Some(tag) = f.primary_tag().or_else(|| f.first_tag()) {
            if let Some(a) = tag.album() {
                album_trouve = a.trim().to_string();
            }
            if let Some(aa) = tag.get_string(&ItemKey::AlbumArtist) {
                let s = aa.trim();
                if !s.is_empty() {
                    artiste_trouve = s.to_string();
                }
            }
            if artiste_trouve.is_empty() {
                if let Some(ar) = tag.artist() {
                    artiste_trouve = ar.trim().to_string();
                }
            }
        }
    }

    if est_fichier_video(chemin_audio) {
        let canon = fs::canonicalize(chemin_audio).unwrap_or_else(|_| chemin_audio.to_path_buf());
        fnv1a_alimenter(&mut hash, b"video_frame_v2\0");
        fnv1a_alimenter(&mut hash, canon.to_string_lossy().as_bytes());
        return format!("{hash:016x}");
    }

    if !album_trouve.is_empty() {
        let artiste_ou_parent = if !artiste_trouve.is_empty() {
            artiste_trouve
        } else {
            chemin_audio
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .trim()
                .to_string()
        };
        fnv1a_alimenter(&mut hash, b"album\0");
        fnv1a_alimenter(&mut hash, artiste_ou_parent.to_lowercase().as_bytes());
        fnv1a_alimenter(&mut hash, b"\0");
        fnv1a_alimenter(&mut hash, album_trouve.to_lowercase().as_bytes());
    } else {
        let canon = fs::canonicalize(chemin_audio).unwrap_or_else(|_| chemin_audio.to_path_buf());
        fnv1a_alimenter(&mut hash, b"fichier\0");
        fnv1a_alimenter(&mut hash, canon.to_string_lossy().as_bytes());
    }

    format!("{hash:016x}")
}

#[inline]
fn fnv1a_alimenter(hash: &mut u64, octets: &[u8]) {
    for &b in octets {
        *hash ^= b as u64;
        *hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
}

/// Charge un PNG existant depuis le cache et renvoie ses pixels RGBA 256×256.
fn charger_png_cache(chemin: &Path) -> Option<Vec<u8>> {
    let octets = fs::read(chemin).ok()?;
    let img = image::load_from_memory(&octets).ok()?;
    if img.width() == TAILLE_POCHETTE && img.height() == TAILLE_POCHETTE {
        Some(img.to_rgba8().into_raw())
    } else {
        preparer_carre_256(&img).map(|c| c.to_rgba8().into_raw())
    }
}

/// Extrait l'image embarquée prioritaire (`CoverFront`, sinon première image disponible).
fn extraire_image_embarquee(fichier: &lofty::file::TaggedFile) -> Option<Vec<u8>> {
    if let Some(tag) = fichier.primary_tag().or_else(|| fichier.first_tag()) {
        if let Some(pic) = choisir_image_tag(tag) {
            return Some(pic);
        }
    }
    for tag in fichier.tags() {
        if let Some(pic) = choisir_image_tag(tag) {
            return Some(pic);
        }
    }
    None
}

fn choisir_image_tag(tag: &lofty::tag::Tag) -> Option<Vec<u8>> {
    let images = tag.pictures();
    if images.is_empty() {
        return None;
    }
    if let Some(front) = images
        .iter()
        .find(|p| p.pic_type() == PictureType::CoverFront)
    {
        return Some(front.data().to_vec());
    }
    images.first().map(|p| p.data().to_vec())
}

/// Recherche un fichier image de pochette dans le dossier parent du fichier audio/vidéo :
/// 1. même nom de base que la piste (`ma_piste.jpg`, `video.webp`…) ;
/// 2. noms standards (`cover`, `folder`, `front`, `album`, `artwork`, `disc`, `jacket`, `poster`, `thumb`, `pochette`) ;
/// 3. repli : première image non triviale du dossier (utile pour les dossiers d'album avec pochette nommée librement).
fn chercher_image_dossier(chemin_audio: &Path) -> Option<Vec<u8>> {
    const NOMS_PRIORITAIRES: [&str; 11] = [
        "cover",
        "folder",
        "front",
        "album",
        "artwork",
        "disc",
        "jacket",
        "poster",
        "thumbnail",
        "thumb",
        "pochette",
    ];
    const EXTENSIONS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

    let parent = chemin_audio.parent()?;
    let stem_piste = chemin_audio
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());
    let entrees = fs::read_dir(parent).ok()?;

    let mut meilleur: Option<(usize, PathBuf)> = None;
    let mut autres_images: Vec<PathBuf> = Vec::new();

    for entree in entrees.flatten() {
        let chemin = entree.path();
        if !chemin.is_file() {
            continue;
        }
        let ext = match chemin.extension().and_then(|e| e.to_str()) {
            Some(e) => e.to_ascii_lowercase(),
            None => continue,
        };
        if !EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        let stem = match chemin.file_stem().and_then(|s| s.to_str()) {
            Some(s) => s.to_ascii_lowercase(),
            None => continue,
        };
        // Rang 0 : image homonyme de la piste/vidéo
        if stem_piste.as_deref() == Some(stem.as_str()) {
            return fs::read(chemin).ok();
        }
        if let Some(rang) = NOMS_PRIORITAIRES.iter().position(|&nom| nom == stem) {
            let rang_p = rang + 1;
            let remplacer = match meilleur {
                None => true,
                Some((meilleur_rang, _)) => rang_p < meilleur_rang,
            };
            if remplacer {
                meilleur = Some((rang_p, chemin));
            }
        } else if chemin.metadata().map(|m| m.len() >= 1024).unwrap_or(false) {
            autres_images.push(chemin);
        }
    }

    if let Some((_, chemin_image)) = meilleur {
        return fs::read(chemin_image).ok();
    }
    if !autres_images.is_empty() {
        autres_images.sort();
        return fs::read(&autres_images[0]).ok();
    }
    None
}

/// Extrait via `ffmpeg` (s'il est installé) une image embarquée ou une miniature représentative
/// d'un conteneur vidéo / média (MP4, MKV, WebM, MOV, AVI, M4A, Opus…).
fn extraire_image_ffmpeg(chemin_audio: &Path) -> Option<Vec<u8>> {
    const EXTS_MEDIA: &[&str] = &[
        "mp4", "m4v", "mkv", "webm", "mov", "avi", "ogv", "wmv", "flv", "mpg", "mpeg", "ts",
        "m2ts", "mts", "3gp", "m4a", "opus", "ogg",
    ];
    let ext = chemin_audio
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())?;
    if !EXTS_MEDIA.contains(&ext.as_str()) {
        return None;
    }
    let ffmpeg = trouver_ffmpeg_local()?;

    // Pour une vidéo : choisir une vraie frame représentative via le filtre `thumbnail` (évite les fondus noirs)
    // avec repli progressif sur 1 s puis 0 s pour les clips courts.
    let est_video = est_fichier_video(chemin_audio);
    let filtre_video = format!(
        "thumbnail=24,scale={d}:{d}:force_original_aspect_ratio=increase,crop={d}:{d}",
        d = TAILLE_POCHETTE
    );
    let essais_ss: &[Option<&str>] = if est_video {
        &[Some("00:00:04"), Some("00:00:01"), None]
    } else {
        &[Some("00:00:01"), None]
    };
    for ss_opt in essais_ss {
        let mut cmd = std::process::Command::new(&ffmpeg);
        cmd.args(["-nostdin", "-hide_banner", "-loglevel", "error"]);
        if let Some(ss) = ss_opt {
            cmd.args(["-ss", ss]);
        }
        cmd.arg("-i").arg(chemin_audio).args(["-an", "-sn", "-dn"]);
        if est_video && ss_opt.is_some() {
            cmd.args(["-vf", &filtre_video]);
        }
        cmd.args([
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "pipe:1",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        if let Ok(out) = cmd.output() {
            if out.status.success() && out.stdout.len() > 64 {
                return Some(out.stdout);
            }
        }
    }
    None
}

fn trouver_ffmpeg_local() -> Option<PathBuf> {
    #[cfg(windows)]
    let bin = "ffmpeg.exe";
    #[cfg(not(windows))]
    let bin = "ffmpeg";

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let cand = dir.join(bin);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let cand = dir.join(bin);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let winget = PathBuf::from(&local)
                .join("Microsoft")
                .join("WinGet")
                .join("Links")
                .join(bin);
            if winget.is_file() {
                return Some(winget);
            }
        }
        for d in [
            r"C:\ffmpeg\bin",
            r"C:\Program Files\ffmpeg\bin",
            r"C:\ProgramData\chocolatey\bin",
        ] {
            let cand = Path::new(d).join(bin);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

/// Recadre au centre en carré puis redimensionne en 256×256 avec `FilterType::Triangle`.
fn preparer_carre_256(img: &DynamicImage) -> Option<DynamicImage> {
    let l = img.width();
    let h = img.height();
    if l == 0 || h == 0 {
        return None;
    }
    let cote = l.min(h);
    let x0 = (l - cote) / 2;
    let y0 = (h - cote) / 2;
    let carree = img.crop_imm(x0, y0, cote, cote);
    if cote == TAILLE_POCHETTE {
        Some(carree)
    } else {
        Some(carree.resize_exact(TAILLE_POCHETTE, TAILLE_POCHETTE, FilterType::Triangle))
    }
}

/// Applique en place le masque circulaire CD anti-aliasé sur un tampon RGBA8 :
/// alpha nul au-delà du rayon 0,495 (transition douce 1,8 px) et dans le trou central
/// sous le rayon 0,115 (transition douce 1,5 px).
fn appliquer_masque_cd(rgba: &mut [u8], largeur: u32, hauteur: u32) {
    let cx = largeur as f32 * 0.5;
    let cy = hauteur as f32 * 0.5;
    let dim = largeur.min(hauteur) as f32;
    let r_ext = 0.495 * dim;
    let r_trou = 0.115 * dim;
    const TRANSITION_EXT: f32 = 1.8;
    const TRANSITION_TROU: f32 = 1.5;

    for y in 0..hauteur {
        let dy = (y as f32 + 0.5) - cy;
        for x in 0..largeur {
            let dx = (x as f32 + 0.5) - cx;
            let dist = (dx * dx + dy * dy).sqrt();

            let alpha_ext = if dist >= r_ext {
                0.0
            } else if dist <= r_ext - TRANSITION_EXT {
                1.0
            } else {
                let t = ((r_ext - dist) / TRANSITION_EXT).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };

            let alpha_trou = if dist <= r_trou {
                0.0
            } else if dist >= r_trou + TRANSITION_TROU {
                1.0
            } else {
                let t = ((dist - r_trou) / TRANSITION_TROU).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };

            let masque = alpha_ext * alpha_trou;
            if masque < 1.0 {
                let idx = ((y * largeur + x) * 4) as usize;
                let a = rgba[idx + 3] as f32 * masque;
                rgba[idx + 3] = a.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pochette_demo_fournit_disque_et_jaquette_carree() {
        let p = generer_pochette_demo();
        assert_eq!(p.largeur, TAILLE_POCHETTE);
        assert_eq!(p.hauteur, TAILLE_POCHETTE);
        assert_eq!(p.rgba.len(), (TAILLE_POCHETTE * TAILLE_POCHETTE * 4) as usize);
        assert_eq!(p.rgba_carre.len(), p.rgba.len());
        // Coin supérieur gauche : transparent sur le disque CD, opaque sur la jaquette carrée
        assert_eq!(p.rgba[3], 0);
        assert_eq!(p.rgba_carre[3], 255);
    }

    #[test]
    fn recherche_image_dossier_trouve_homonyme_puis_cover() {
        let dir = std::env::temp_dir().join(format!("binamp-test-poch-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let piste = dir.join("mon_clip.mp4");
        let _ = fs::write(&piste, b"fake");
        let cover = dir.join("cover.png");
        let _ = fs::write(&cover, b"COVER_BYTES");
        assert_eq!(chercher_image_dossier(&piste).as_deref(), Some(&b"COVER_BYTES"[..]));

        let homonyme = dir.join("mon_clip.jpg");
        let _ = fs::write(&homonyme, b"HOMO_BYTES");
        assert_eq!(chercher_image_dossier(&piste).as_deref(), Some(&b"HOMO_BYTES"[..]));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extraction_frame_et_boucle_video_ffmpeg() {
        let Some(ffmpeg) = trouver_ffmpeg_local() else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("binamp-test-video-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let mp4 = dir.join("clip_anim.mp4");
        // Génère un clip MP4 animé de 3 s (mire colorée testsrc2)
        let st = std::process::Command::new(&ffmpeg)
            .args([
                "-y",
                "-nostdin",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=duration=3:size=320x240:rate=15",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&mp4)
            .status();
        if !st.is_ok_and(|s| s.success()) {
            let _ = fs::remove_dir_all(&dir);
            return;
        }

        // Même si un cover.png factice existe dans le dossier, la vidéo doit extraire SA propre frame
        let _ = fs::write(dir.join("cover.png"), b"not-a-valid-png");
        let poch = charger_pochette_disque(&mp4).expect("miniature extraite de la vidéo");
        assert_eq!(poch.largeur, TAILLE_POCHETTE);
        assert_eq!(poch.hauteur, TAILLE_POCHETTE);
        assert!(luminance_moyenne_rgba(&poch.rgba_carre) > 20.0);

        let boucle = extraire_boucle_video(&mp4, 3.0, 12, 8.0).expect("boucle vidéo extraite");
        assert!(boucle.frames_carre.len() >= 6);
        assert_ne!(boucle.frames_carre[0], boucle.frames_carre[boucle.frames_carre.len() - 1]);
        // Vérification ping-pong : aller puis retour fluide
        let n = boucle.frames_carre.len();
        assert_eq!(boucle.index_frame_pingpong(0.0), 0);
        assert_eq!(boucle.index_frame_pingpong((n - 1) as f32 / boucle.ips + 0.001), n - 1);
        assert_eq!(boucle.index_frame_pingpong(n as f32 / boucle.ips + 0.001), n - 2);

        let _ = fs::remove_file(&poch.chemin_cache);
        let _ = fs::remove_dir_all(&dir);
    }
}
