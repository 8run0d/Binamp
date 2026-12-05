# Binamp : pour les IA

Valable pour tout agent (`CLAUDE.md` renvoie ici) ; règles communes dans le dépôt de documentation de l'écosystème.
**Binamp** est le lecteur audio desktop natif BVue (hommage à Winamp), publié sous licence `0BSD` sur
`https://github.com/8run0d/Binamp`, modulaire, à vues masquables et détachables, avec variante légère,
export/conversion audio et mises à jour optionnelles via GitHub Releases.

## Lire d'abord
1. `LisezMoi.md` (état court daté, travail disponible, questions à trancher).
2. `LICENSE` (licence `0BSD`).

## La carte
- `crates/binamp-audio/` : cœur audio temps réel 4 fils sans UI (Symphonia fichier `BufReader` 64 Kio + mémoire sans disque avec `effacer_octets` / `stop_et_effacer`, anneau circulaire fixe bit-perfect + Hermite 4 points, DSP Biquad `f64` sans dénormaux court-circuité à plat, callback asynchrone zéro-copie `libpulse.so.0` / `PipeWire RT` avec `PA_STREAM_ADJUST_LATENCY` et compteur d'underflows, analyseur spectral isolé 60 Hz max avec `beat_pulse`, worker forme d'onde unique annulable, `enveloppe_fichier` / `enveloppe_octets`).
- `crates/binamp-biblio/` : playlists (`.m3u`, `.m3u8`, `.pls`), file d'attente, aléatoire/répétition, métadonnées `lofty`, persistance `~/.config/binamp/playlist.json`.
- `crates/binamp-visuel/` : composants BVue réutilisables (châssis biseauté + grips perforés ergonomiques, thème paramétrable accent rouge par défaut, budget graphique 3 crans, disque rotatif multi-échelles, module Visualisation autonome à lumière optique sèche avec 10 visualisations inspirées d'Eiko et 6 palettes dans `visu/`, forme d'onde interactive, vumètres, égaliseur 10 bandes avec cache de courbe, transport complet, barre légère et façade `apercu_audio::ApercuAudio` pour Fichiers et Eiko).
- `crates/binamp/` : application desktop BVue (`hote::Application` avec fenêtres filles détachables, IPC socket Unix, MPRIS2 D-Bus, mode léger, `--capture`).
- `outils/` : lanceur `binamp`, icône `binamp.svg`, entrée `binamp.desktop`.

## Les règles
- **Jamais bloquer le fil audio temps réel** : la visualisation lit uniquement des instantanés ; aucun verrou long côté audio.
- **Thème minimalisme militaire par défaut** : boutons et cadres pleins à angles droits (rayon 0, V10.33), accent paramétrable rouge vif par défaut, couleurs montrées en pastilles (jamais de code hexadécimal, V10.30).
- **Ce qui ne se voit pas ne travaille pas** : rendu suspendu quand la fenêtre est cachée, la lecture audio continue en fond.
- **Jamais de fenêtre ouverte à l'écran** sans demande : vérifier visuellement via `--capture` hors écran.
- **Compilation isolée** : compiler dans `APP/Binamp/target` (ne pas écrire dans `APP/BVue/target`), avec `CARGO_BUILD_JOBS=4`.
- **Dépôt neuf** : ne jamais pousser vers un distant sans l'accord explicite de Bruno.
- **Dates, secrets, commits, porte** : dates JJ/MM/AAAA, unités SI, aucun secret, commits français sans signature ni `Co-Authored-By`, `README.md` généré à partir de `LisezMoi.md`.
- **Démarrage instantané** : aucune requête réseau au lancement ; vérification des mises à jour strictement différée en arrière-plan et désactivable (mode hors-ligne total).

## Les commandes
- Tests : `CARGO_BUILD_JOBS=4 cargo test --workspace`
- Capture hors écran : `cargo run --release -p binamp -- --capture .archives/apercu.png --demo`
- Mode léger hors écran : `cargo run --release -p binamp -- --capture .archives/leger.png --demo --leger`
- Installation locale : `outils/binamp --installer` (installe dans `~/.local/share/binamp/bin/binamp`, relié depuis `~/bin/binamp`).

## Condensé
- Lecteur audio desktop natif BVue (licence `0BSD`, dépôt public `8run0d/Binamp`) : `binamp-audio` (Symphonia/Media Foundation/ffmpeg, DSP EQ + Compresseur + Imagerie Stéréo, analyse FFT + Tonalité YIN/Krumhansl-Schmuckler, export audio), `binamp-biblio` (playlists `.playlist`/M3U8 + tags `lofty`), `binamp-visuel` (13 visualisations + 6 palettes + 4 racks FX studio 19" + disque CD + `ApercuAudio`), `binamp` (desktop BVue + fenêtres filles + mode léger + IPC + MPRIS2 + MAJ GitHub optionnelles), `binamp-installeur` (installeur autonome Win32 avec mode `--maj`).
- Jalons : J1 lecteur desktop BVue (en service et publié) → J2 variante TUI + aperçu audio Fichiers → J3 module VAM (mixeur + routage PipeWire / Windows).
- Mis à jour le 05/12/2026.
