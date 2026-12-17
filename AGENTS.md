# Binamp : consignes techniques

**Binamp** est un lecteur de musique desktop natif écrit en Rust (licence `0BSD`, dépôt `https://github.com/8run0d/Binamp`), inspiré de Winamp : démarrage instantané, modulaire, à panneaux masquables et détachables, variante légère, racks FX studio, export/conversion audio et mises à jour optionnelles via GitHub Releases.

## Lire d'abord
1. `LisezMoi.md` (présentation, fonctionnalités, raccourcis).
2. `LICENSE` (licence `0BSD`).

## La carte
- `crates/binamp-audio/` : cœur audio temps réel 4 fils sans UI (Symphonia, Media Foundation sous Windows, `ffmpeg` pour les pistes audio des vidéos, anneau circulaire fixe bit-perfect + Hermite 4 points, DSP `f64` anti-clic égaliseur 5/10/20B + compresseur studio + imagerie stéréo, analyseur spectral + détecteur de tonalité YIN/Krumhansl-Schmuckler, export/conversion audio multi-formats avec suivi de progression et annulation).
- `crates/binamp-biblio/` : playlists (`.playlist`, `.m3u`, `.m3u8`, `.pls`), file d'attente, aléatoire/répétition, métadonnées `lofty`, extraction de pochettes, miniatures et boucles vidéo.
- `crates/binamp-visuel/` : composants graphiques, 6 univers visuels (`Classique`, `Papier`, `Hi-Fi`, `Golden Hi-Fi` dans `golden_hifi.rs`, `Kinétik` dans `kinetik.rs`, `Nothing` en mode portrait dans `nothing.rs`), budget graphique 3 crans, 6 modes de décoration (`Disque`, `Cassette`, `Lecteur vertical`, `Image fixe`, `Full Thème`, `Aucune`), 13 visualisations + 6 palettes, 4 racks FX studio 19", transport, barre légère, chargeur de paquets ZIP v3 `paquet.rs` et format `.binampfx` dans `fx_fichier.rs`.
- `crates/binamp/` : application desktop (`hote::Application`, fenêtres filles détachables avec mémoire multi-écrans validée contre les écrans actifs, taille auto sans zone vide, menu système sur le logo `BINAMP`, fenêtres natives dédiées *Catalogue des thèmes*, *Catalogue des décorations*, *Catalogue en ligne GitHub*, *Enregistrer sous / Convertir* et *À propos*, mémoire du dernier dossier ouvert, IPC, MPRIS2 sous Linux, mode léger, mises à jour optionnelles GitHub dans `maj.rs`, catalogue de modules GitHub configurable dans `catalogue_en_ligne.rs`, captures hors écran `--capture`).
- `crates/binamp-installeur/` : installeur autonome Windows Win32 (`Binamp-Setup.exe`) avec métadonnées PE `VERSIONINFO`, choix des packs (Thèmes, Décos, Visus, FX + `--minimal`) et mode mise à jour `--maj` (qui actualise aussi les packs déjà installés).
- `themes/`, `decos/`, `visus/`, `fx/` et `catalogue.json` : packs officiels embarqués hors-ligne dans l'installeur (dont `golden-hifi.binamptheme`, `kinetik.binamptheme` et `nothing.binamptheme`, JSON v1/v2 ou paquets ZIP v3 ; spécification dans `docs/packs-v3.md`) et index généré par `outils/generer-catalogue.py`.
- `outils/` : lanceur Linux `binamp`, générateur d'index `generer-catalogue.py`, script de build Windows `construire-installeur-windows.ps1`, icônes et fichiers `.desktop`.

## Les règles
- **Jamais bloquer le fil audio temps réel** : la visualisation lit uniquement des instantanés ; aucun verrou long côté audio.
- **Démarrage instantané** : aucune requête réseau au lancement ; lecture immédiate sur ouverture de fichier ; vérification des mises à jour strictement différée en arrière-plan et entièrement désactivable (mode hors-ligne total).
- **Ce qui ne se voit pas ne travaille pas** : rendu suspendu quand la fenêtre est cachée, la lecture audio continue en fond.
- **Tests GPU sérialisés** : dans `crates/binamp/src/app.rs`, les tests de rendu hors écran partagent le verrou `VERROU_GPU_TEST` pour éviter les accès Vulkan concurrents.
- **Vérification visuelle hors écran** : tester les changements d'interface avec `--capture` sans ouvrir de fenêtre.
- **Documentation** : seul `AGENTS.md` est suivi à la racine (pas de `CLAUDE.md`) ; `README.md` est généré depuis `LisezMoi.md`.
- **Compilation isolée** : compiler dans `target/` local avec `CARGO_BUILD_JOBS=4`.
- **Dates, secrets, commits** : dates `JJ/MM/AAAA`, unités SI, aucun secret ni chemin local personnel, commits français factuels sans signature.

## Commandes utiles
- Tests : `CARGO_BUILD_JOBS=4 cargo test --workspace`
- Capture hors écran : `cargo run --release -p binamp -- --capture .archives/apercu.png --demo`
- Mode léger hors écran : `cargo run --release -p binamp -- --capture .archives/leger.png --demo --leger`
- Installation locale Linux : `outils/binamp --installer`
- Build installeur Windows : `powershell -ExecutionPolicy Bypass -File outils\construire-installeur-windows.ps1`

## Condensé
- Lecteur de musique desktop natif en Rust (licence `0BSD`, `8run0d/Binamp`), version `0.2.9` : `binamp-audio` (lecture multi-formats + pistes son vidéo + DSP studio + analyse pré-volume + export/conversion annutable), `binamp-biblio` (playlists + tags + pochettes/miniatures vidéo), `binamp-visuel` (6 thèmes dont `Golden Hi-Fi` or champagne & chrome-or, `Nothing` en mode portrait, `Kinétik` concentrique et `Hi-Fi` OLED + 6 décorations dont `Full Thème` + 13 visualisations + 4 racks FX studio 19" + paquets ZIP v3), `binamp` (desktop modulable multi-écrans + fenêtre Paramètres flottante dédiée + mode réduit dans Paramètres + journal de démarrage et rapport d'erreur automatique sur le Bureau + boîte d'erreur Windows + taille auto sans zone vide + menu logo `BINAMP` + catalogues Thèmes/Décos + catalogue en ligne GitHub configurable + MAJ GitHub optionnelles), `binamp-installeur` (setup Windows 100 % Win32 natif `asInvoker` sans aucun utilitaire shell externe, choix des packs / `--minimal`, ménage incrémental anti-`DELETE_PENDING`, élévation UAC ciblée `--nettoyer-admin` à la demande, désinstalleur autonome et `--maj`).
- Tests workspace : 89 sur 89 verts ; mis à jour le 17/12/2026.
