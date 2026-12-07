# Binamp : consignes techniques

**Binamp** est un lecteur de musique desktop natif écrit en Rust (licence `0BSD`, dépôt `https://github.com/8run0d/Binamp`), inspiré de Winamp : démarrage instantané, modulaire, à panneaux masquables et détachables, variante légère, racks FX studio, export/conversion audio et mises à jour optionnelles via GitHub Releases.

## Lire d'abord
1. `LisezMoi.md` (présentation, fonctionnalités, raccourcis).
2. `LICENSE` (licence `0BSD`).

## La carte
- `crates/binamp-audio/` : cœur audio temps réel 4 fils sans UI (Symphonia, Media Foundation sous Windows, `ffmpeg` pour les pistes audio des vidéos, anneau circulaire fixe bit-perfect + Hermite 4 points, DSP `f64` anti-clic égaliseur 5/10/20B + compresseur studio + imagerie stéréo, analyseur spectral + détecteur de tonalité YIN/Krumhansl-Schmuckler, export/conversion audio).
- `crates/binamp-biblio/` : playlists (`.playlist`, `.m3u`, `.m3u8`, `.pls`), file d'attente, aléatoire/répétition, métadonnées `lofty`, extraction de pochettes.
- `crates/binamp-visuel/` : composants graphiques (thème sombre/clair, budget graphique 3 crans, disque rotatif, 13 visualisations + 6 palettes, 4 racks FX studio 19", transport, barre légère, chargeur de paquets ZIP v3 `paquet.rs` et format `.binampfx` dans `fx_fichier.rs`).
- `crates/binamp/` : application desktop (`hote::Application`, fenêtres filles détachables, IPC, MPRIS2 sous Linux, mode léger, modale d'export, mises à jour optionnelles GitHub dans `maj.rs`, captures hors écran `--capture`).
- `crates/binamp-installeur/` : installeur autonome Windows Win32 (`Binamp-Setup.exe`) avec choix des packs (Thèmes, Décos, Visus, FX + `--minimal`) et mode mise à jour `--maj`.
- `themes/`, `decos/`, `visus/`, `fx/` : packs officiels embarqués hors-ligne dans l'installeur (JSON v1/v2 ou paquets ZIP v3 ; spécification dans `docs/packs-v3.md`).
- `outils/` : lanceur Linux `binamp`, script de build Windows `construire-installeur-windows.ps1`, icônes et fichiers `.desktop`.

## Les règles
- **Jamais bloquer le fil audio temps réel** : la visualisation lit uniquement des instantanés ; aucun verrou long côté audio.
- **Démarrage instantané** : aucune requête réseau au lancement ; lecture immédiate sur ouverture de fichier ; vérification des mises à jour strictement différée en arrière-plan et entièrement désactivable (mode hors-ligne total).
- **Ce qui ne se voit pas ne travaille pas** : rendu suspendu quand la fenêtre est cachée, la lecture audio continue en fond.
- **Vérification visuelle hors écran** : tester les changements d'interface avec `--capture` sans ouvrir de fenêtre.
- **Compilation isolée** : compiler dans `target/` local avec `CARGO_BUILD_JOBS=4`.
- **Dates, secrets, commits** : dates `JJ/MM/AAAA`, unités SI, aucun secret ni chemin local personnel, commits français factuels sans signature.

## Commandes utiles
- Tests : `CARGO_BUILD_JOBS=4 cargo test --workspace`
- Capture hors écran : `cargo run --release -p binamp -- --capture .archives/apercu.png --demo`
- Mode léger hors écran : `cargo run --release -p binamp -- --capture .archives/leger.png --demo --leger`
- Installation locale Linux : `outils/binamp --installer`
- Build installeur Windows : `powershell -ExecutionPolicy Bypass -File outils\construire-installeur-windows.ps1`

## Condensé
- Lecteur de musique desktop natif en Rust (licence `0BSD`, `8run0d/Binamp`) : `binamp-audio` (lecture multi-formats + pistes son vidéo + DSP studio + analyse tonale + export audio), `binamp-biblio` (playlists + tags + pochettes), `binamp-visuel` (13 visualisations + 4 racks FX studio 19" + disque/cassette + paquets ZIP v3 `.binamptheme`/`.binampdeco`/`.binampvisu`/`.binampfx`), `binamp` (desktop modulable multi-écrans + mode léger + MAJ GitHub optionnelles), `binamp-installeur` (setup Windows autonome avec choix des packs / `--minimal` + `--maj`).
- Mis à jour le 07/12/2026.
