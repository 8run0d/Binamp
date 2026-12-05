# Binamp

Lecteur de musique desktop natif, rapide et modulable, dans l'esprit de Winamp.

Double-cliquez sur un morceau, la lecture démarre instantanément. Pas de compte, pas de télémétrie, pas de requête réseau au lancement : Binamp reste un lecteur de musique léger et réactif, utilisable 100 % hors-ligne.

## Téléchargement

- **Windows** : téléchargez `Binamp-Setup.exe` dans les [Releases GitHub](https://github.com/8run0d/Binamp/releases) (installeur autonome sans dépendance DLL ni droit administrateur ; désinstallation propre depuis les Paramètres Windows).
- **Mises à jour** : entièrement optionnelles, vérifiées via GitHub Releases en arrière-plan différé (jamais au démarrage). Un simple voyant lumineux discret sur `PARAMS` signale une nouvelle version ; vous pouvez à tout moment ignorer les mises à jour ou couper tout accès réseau (`Hors-ligne`) dans les Paramètres.

## Fonctionnalités

### Lecture audio
- Formats audio : **FLAC, MP3, WAV, OGG, OPUS, M4A / AAC, AIFF, ALAC, WMA, MKA**.
- Lecture directe de la **piste audio des fichiers vidéo** courants (`MP4`, `MKV`, `MOV`, `AVI`, `WebM`, `TS`…), avec réduction stéréo multicanal 5.1 / 7.1.
- Moteur audio temps réel découplé, lecture bit-perfect, transitions anti-clic douces, **disque rotatif interactif** (avance/retour au glisser, retenue douce) et 5 modes de barre de navigation.

### Rack FX studio modulaire
Le panneau FX s'ouvre vide pour ne pas encombrer l'écran : un bouton `+` permet d'ajouter uniquement les appareils souhaités (chacun activable, zoomable plein panneau ou détachable en fenêtre séparée) :
- **Égaliseur** : console graphique 5, 10 ou 20 bandes avec courbe spectrale, préréglages intégrés et préréglages personnels.
- **Compresseur** : commandes classiques de studio (`Seuil`, `Ratio`, `Attaque`, `Relâchement`, `Knee`, `Gain`, `Mix`), courbe de transfert dynamique, VU-mètre de réduction de gain et préréglages (`Neutre`, `Vulf`, `Voix`, `Bus`, `Punch`, `Limiteur`).
- **Imagerie Stéréo** : 3 commandes unifiées (`Largeur`, `Mono Graves`, `Espace`), goniomètre Lissajous et corrélateur de phase temps réel.
- **Tonalité** : estimation en direct de la tonalité globale du morceau et détection de la note fondamentale à l'instant *t*, avec accordeur LED et chromagramme 12 demi-tons.

### Visualisations
- **13 visualisations** temps réel réactives au son (`Décibel 2D`, `Constellation`, `Orbite Pulsar`, `Cosmos Bulle`, `Flux Particules`, `Grille 3D`, `Polygones`, `Sinusoïdes`, `Sismographe`, `Relief`, `Spectrogramme`, `FFT 64`, `Oscilloscope`).
- **6 palettes**, mode **Showcase** avec favoris et plein écran au double-clic.

### Playlists, tags et conversion audio
- Gestion complète de playlists (format ouvert `.playlist`, import/export `.m3u` / `.m3u8` / `.pls`), file d'attente prioritaire, filtre instantané, lecture aléatoire et répétition.
- Consultation et édition des métadonnées et pochettes (`Infos & Tags`, clic sur le titre ou `I` / `T`).
- **Enregistrer sous / Convertir** (`Ctrl+Maj+S` ou bouton `ENREG. SOUS / CONV.` en bas de la playlist) : convertit une piste ou toute la playlist vers `WAV` 16/24 bits (natif) ou `FLAC`, `MP3 320k`, `OGG`, `OPUS`, `M4A` (via `ffmpeg`), ou extrait la piste audio d'une vidéo, avec ou sans application du Rack FX.

### Interface modulable
- Panneaux **Visualisation**, **FX** et **Playlist** affichables, masquables ou détachables en fenêtres indépendantes.
- **Mode Léger** : mini-lecteur compact en une barre.
- Thèmes **sombre** et **clair**, couleur d'accent libre, intensité de lueur et budget graphique réglable (`Sobre` 30 ips, `Équilibré` 60 ips, `Riche` 120 ips). Rendu mis en pause dès que la fenêtre est masquée.

## Raccourcis clavier

| Touche | Action |
| --- | --- |
| `Espace` | Lecture / Pause |
| `←` / `→` | Reculer / Avancer de 5 secondes |
| `↑` / `↓` | Volume ±5 % |
| `N` / `P` | Piste suivante / précédente |
| `M` · `S` · `R` | Muet · Aléatoire · Répétition |
| `V` / `Maj+V` · `C` | Visualisation suivante/précédente · Palette suivante |
| `L` | Basculer Mode Léger / Complet |
| `1` · `2` · `3` · `4` | Afficher / masquer Visualisation, Rack FX, Playlist, Paramètres |
| `I` / `T` | Infos & Tags de la piste courante |
| `Ctrl+O` · `Ctrl+F` | Ouvrir des fichiers · Filtrer la playlist |
| `Ctrl+S` · `Ctrl+Maj+S` | Enregistrer la playlist · Convertir / extraire l'audio |
| `Q` · `Alt+↑/↓` · `Suppr` | Mettre en file · Déplacer la piste · Retirer |
| `?` · `Échap` | Aide des raccourcis · Fermer la modale active |

## Structure du code

Workspace Rust en cinq crates :
- `crates/binamp-audio` : moteur audio temps réel, décodeurs, DSP, analyse spectrale/tonale et export audio.
- `crates/binamp-biblio` : playlists, file d'attente, métadonnées et pochettes.
- `crates/binamp-visuel` : composants graphiques, visualisations et racks FX.
- `crates/binamp` : application desktop, raccourcis, IPC, MPRIS2 et mises à jour optionnelles.
- `crates/binamp-installeur` : installeur autonome Windows (Win32) et mode mise à jour `--maj`.

*Note de compilation :* l'interface graphique s'appuie sur le moteur de rendu natif **BVue** (`toile`, `hote`), qui sera publié séparément ultérieurement. En attendant, les exécutables Windows prêts à l'emploi sont disponibles dans les [Releases](https://github.com/8run0d/Binamp/releases).

## Licence

Publié sous licence **0BSD** (BSD Zero Clause License) — voir [LICENSE](./LICENSE).

> *« C'est libre et ouvert, vous ne me devez rien, je ne vous dois rien, vous pouvez toucher à ce que vous voulez et modifier ce que vous voulez. Bisous. »* — Bruno Del Piero
