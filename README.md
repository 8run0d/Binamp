<p align="center">
  <img src="./outils/binamp.svg" alt="Binamp" width="92" />
</p>

<h1 align="center">Binamp</h1>

<p align="center">
  <strong>Lecteur de musique desktop natif, rapide et modulable, dans l'esprit de Winamp.</strong><br />
  Démarrage instantané · Zéro compte · Zéro télémétrie · 100 % hors-ligne par défaut
</p>

<p align="center">
  <a href="https://github.com/8run0d/Binamp/releases"><img src="https://img.shields.io/badge/Télécharger-Windows%20Setup-FACC15?style=for-the-badge&logo=windows&logoColor=111" alt="Télécharger Windows" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/Licence-0BSD-22262E?style=for-the-badge" alt="Licence 0BSD" /></a>
  <a href="./themes"><img src="https://img.shields.io/badge/Thèmes-.binamptheme-EE5225?style=for-the-badge" alt="Thèmes échangeables" /></a>
</p>

<p align="center">
  <img src="./docs/medias/binamp-demo.gif" alt="Démonstration animée de Binamp — thèmes Binamp Classique et Papier" width="880" />
</p>

Double-cliquez sur un morceau, la lecture démarre instantanément. Pas de compte, pas de télémétrie, pas de requête réseau au lancement : Binamp reste un lecteur de musique léger et réactif, pensé pour écouter, travailler un morceau au ralenti, sculpter le son avec un rack FX studio et piloter le tout au clavier, à la souris ou au contrôleur MIDI.

---

## Deux univers visuels & thèmes échangeables (`.binamptheme`)

<table>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/medias/binamp-classique.png" alt="Thème Binamp Classique" />
      <br /><strong>Binamp Classique</strong> — angles droits, châssis techniques et lueur d'accent
    </td>
    <td align="center" width="50%">
      <img src="./docs/medias/binamp-papier.png" alt="Thème Papier et curseur de vitesse" />
      <br /><strong>Papier</strong> — papier chaud, coins organiques, encre mate & curseur de vitesse
    </td>
  </tr>
</table>

- **Thèmes partageables `.binamptheme`** : créez, modifiez et échangez vos propres thèmes via de simples fichiers JSON `.binamptheme` (import/export dans `Paramètres → Apparence` ou par simple glisser-déposer dans la fenêtre).
- Les deux thèmes de référence sont fournis dans [`themes/`](./themes/) : [`binamp-classique.binamptheme`](./themes/binamp-classique.binamptheme) et [`papier.binamptheme`](./themes/papier.binamptheme).
- Chaque thème dispose de son climat **sombre** et **clair**, d'une palette dédiée, d'un sélecteur de couleur d'accent libre et d'un budget graphique réglable (`Sobre` 30 ips, `Équilibré` 60 ips, `Riche` 120 ips). Le rendu se met en pause dès que la fenêtre est masquée.

<p align="center">
  <img src="./docs/medias/binamp-leger.png" alt="Mode Léger compact" width="680" /><br />
  <sub><strong>Mode Léger</strong> : un mini-lecteur compact en une barre pour garder la musique sous la main.</sub>
</p>

---

## Téléchargement

- **Windows** : téléchargez `Binamp-Setup.exe` dans les [Releases GitHub](https://github.com/8run0d/Binamp/releases) (installeur autonome sans dépendance DLL ni droit administrateur ; désinstallation propre depuis les Paramètres Windows).
- **Mises à jour** : entièrement optionnelles, vérifiées via GitHub Releases en arrière-plan différé (jamais au démarrage). Un voyant discret sur `PARAMS` signale une nouvelle version ; vous pouvez à tout moment ignorer les mises à jour ou couper tout accès réseau (`Hors-ligne`) dans `Paramètres → Système`.

---

## Fonctionnalités

### Lecture audio & vitesse de lecture
- **Formats audio** : `FLAC`, `MP3`, `WAV`, `OGG`, `OPUS`, `M4A / AAC`, `AIFF`, `ALAC`, `WMA`, `MKA`.
- **Piste audio des fichiers vidéo** : lecture directe des conteneurs courants (`MP4`, `MKV`, `MOV`, `AVI`, `WebM`, `TS`…), avec réduction stéréo multicanal 5.1 / 7.1.
- **Vitesse de lecture (`0.25×` à `2.0×`)** : maintenez un **clic long sur le bouton Play** (ou clic droit sur Play, ou raccourci clavier `W` / `[` / `]`) pour déployer le curseur de ralenti / avance rapide avec crans instantanés (`0.5×`, `0.75×`, `1×`, `1.25×`, `1.5×`, `2×`). Lecture bit-perfect à `1.0×`, interpolation cubique Hermite lissée en vitesse variable.
- Moteur audio temps réel découplé, transitions anti-clic douces, disque rotatif interactif et 5 modes de barre de navigation.

### Rack FX studio modulaire
Le bouton `+` permet d'ajouter uniquement les appareils souhaités — chacun activable, zoomable plein panneau ou détachable dans une fenêtre indépendante et redimensionnable :
- **Égaliseur** : console graphique 5, 10 ou 20 bandes avec courbe spectrale, préréglages intégrés et préréglages personnels.
- **Compresseur** : commandes classiques de studio (`Seuil`, `Ratio`, `Attaque`, `Relâchement`, `Knee`, `Gain`, `Mix`), courbe de transfert dynamique, VU-mètre de réduction de gain et préréglages (`Neutre`, `Vulf`, `Voix`, `Bus`, `Punch`, `Limiteur`).
- **Imagerie Stéréo** : 3 commandes unifiées (`Largeur`, `Mono Graves`, `Espace`), goniomètre Lissajous et corrélateur de phase temps réel.
- **Tonalité** : estimation en direct de la tonalité globale du morceau et détection de la note fondamentale à l'instant *t*, avec accordeur LED et chromagramme 12 demi-tons.

### Raccourcis éditables : Clavier, Souris & Contrôleur MIDI

<p align="center">
  <img src="./docs/medias/binamp-controles-midi.png" alt="Onglet Contrôles & MIDI de Binamp" width="760" />
</p>

- **Tout est réassignable en un clic (`APPRENDRE`)** : touches clavier, combinaisons, boutons de souris (y compris boutons latéraux **MB4 / MB5**, molette et boutons spéciaux de souris multi-boutons) et touches/pads MIDI.
- **MIDI Learn continu (CC & PitchBend)** : branchez un contrôleur MIDI à chaud (Linux RawMIDI & Windows WinMM natif, zéro pilote additionnel) et assignez vos potards et faders au **Volume**, **Balance (Pan)**, **Vitesse de lecture**, **Position dans la piste**, **Préampli EQ**, **Compresseur** ou **Imagerie Stéréo**.

### Visualisations, Playlists, Tags & Conversion audio
- **13 visualisations** temps réel réactives au son (`Décibel 2D`, `Constellation`, `Orbite Pulsar`, `Cosmos Bulle`, `Flux Particules`, `Grille 3D`, `Polygones`, `Sinusoïdes`, `Sismographe`, `Relief`, `Spectrogramme`, `FFT 64`, `Oscilloscope`), **6 palettes**, mode **Showcase** et plein écran au double-clic.
- **Playlists & Tags** : format ouvert `.playlist`, import/export `.m3u` / `.m3u8` / `.pls`, file d'attente prioritaire, filtre instantané, édition des métadonnées et pochettes (`Infos & Tags`, clic sur le titre ou `I` / `T`).
- **Enregistrer sous / Convertir** (`Ctrl+Maj+S` ou `ENREG. SOUS / CONV.`) : convertit une piste ou toute la playlist vers `WAV` 16/24 bits (natif) ou `FLAC`, `MP3 320k`, `OGG`, `OPUS`, `M4A` (via `ffmpeg`), ou extrait la piste audio d'une vidéo, avec ou sans application du Rack FX.
- **Panneaux détachables & multi-écrans** : détachez Visualisation, Rack FX, un rack FX individuel ou la Playlist en fenêtres libres redimensionnables.

---

## Structure du code

Workspace Rust en cinq crates :
- `crates/binamp-audio` : moteur audio temps réel, décodeurs, DSP, vitesse variable, analyse spectrale/tonale et export audio.
- `crates/binamp-biblio` : playlists, file d'attente, métadonnées et pochettes.
- `crates/binamp-visuel` : composants graphiques, thèmes `.binamptheme`, visualisations et racks FX.
- `crates/binamp` : application desktop, raccourcis clavier/souris, entrée MIDI native, IPC, MPRIS2 et mises à jour optionnelles.
- `crates/binamp-installeur` : installeur autonome Windows (Win32) et mode mise à jour `--maj`.

*Note de compilation :* l'interface graphique s'appuie sur le moteur de rendu natif **BVue** (`toile`, `hote`).

---

## Licence

Publié sous licence **0BSD** (BSD Zero Clause License) — voir [LICENSE](./LICENSE).

> *« C'est libre et ouvert, vous ne me devez rien, je ne vous dois rien, vous pouvez toucher à ce que vous voulez et modifier ce que vous voulez. Bisous. »* — Bruno Del Piero
