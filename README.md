<!-- Copie generee de LisezMoi.md par brOS/scripts/lisezmoi, pour l'affichage de GitLab : ne pas modifier ici, modifier LisezMoi.md. -->

<p align="center">
  <img src="./outils/binamp.svg" alt="Binamp" width="92" />
</p>

<h1 align="center">Binamp</h1>

<p align="center">
  <strong>Lecteur de musique desktop natif, rapide et modulable, dans l'esprit de Winamp.</strong><br />
  Démarrage instantané · Panneaux libres & adaptatifs · Thèmes échangeables · Zéro compte · 100 % hors-ligne par défaut
</p>

<p align="center">
  <a href="https://github.com/8run0d/Binamp/releases"><img src="https://img.shields.io/badge/Télécharger-Windows%20Setup-FACC15?style=for-the-badge&logo=windows&logoColor=111" alt="Télécharger Windows" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/Licence-0BSD-22262E?style=for-the-badge" alt="Licence 0BSD" /></a>
  <a href="./themes"><img src="https://img.shields.io/badge/Thèmes-.binamptheme-EE5225?style=for-the-badge" alt="Thèmes échangeables" /></a>
</p>

<p align="center">
  <img src="./docs/medias/binamp-demo.gif" alt="Binamp Classique — lecture temps réel, disque rotatif, constellation et rack FX studio" width="900" />
</p>

Double-cliquez sur un morceau, la lecture démarre instantanément. Pas de compte, pas de télémétrie, pas de requête réseau au lancement : Binamp reste un lecteur de musique pur, pensé pour écouter, sculpter le son avec un rack FX studio, ralentir un passage à la volée, réorganiser chaque panneau à sa guise et tout piloter au clavier, à la souris ou au contrôleur MIDI.

---

## Deux univers visuels & réglages propres à chaque thème

Binamp embarque deux esthétiques radicalement distinctes — et conserve les **réglages d'apparence indépendamment pour chaque thème** (mode sombre/clair, couleur d'accent, texture ou lueur, disque ou cassette).

### Thème *Papier* : grain coton réaliste & cassette audio à 2 bobines interactives

<p align="center">
  <img src="./docs/medias/binamp-papier-cassette.gif" alt="Thème Papier — texture papier coton et cassette audio à 2 bobines interactives" width="900" />
</p>

- **Texture papier procédurale** : fond papier coton/vergé pressé à froid sous lumière rasante (mode Jour) ou cartonné ardoise mat (mode Nuit), avec intensité de grain réglable.
- **Cassette audio réaliste** : remplace le plateau CD par une cassette (3 modèles : *Type I Crème*, *Type II Chrome*, *Coque Fumée transparente*) dont les **deux bobines se remplissent et se vident proportionnellement** à la progression du morceau et tournent à des vitesses différentielles. Chaque bobine se manipule au doigt ou à la souris comme un petit disque (retenir, avancer, rembobiner).

### Galerie des thèmes

<table>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-classique-sombre.png" alt="Binamp Classique Sombre" />
      <br /><strong>Binamp Classique · Sombre</strong><br /><sub>Châssis biseautés, angles droits, disque rotatif avec halo et lueur d'accent</sub>
    </td>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-classique-clair.png" alt="Binamp Classique Clair" />
      <br /><strong>Binamp Classique · Clair</strong><br /><sub>Contraste technique de jour, 5 styles de disque (Pochette, Alu, Vinyle, Titane, Minimal)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-papier-jour.png" alt="Thème Papier Jour et Cassette Type I Crème" />
      <br /><strong>Papier · Jour · Cassette Crème</strong><br /><sub>Feuille coton/vergé, cartes bristol ombrées, encre chaude et cassette Type I</sub>
    </td>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-papier-nuit.png" alt="Thème Papier Nuit et Cassette Coque Fumée" />
      <br /><strong>Papier · Nuit · Coque Fumée</strong><br /><sub>Papier ardoise texturé, cassette translucide laissant voir les deux galettes de bande</sub>
    </td>
  </tr>
</table>

- **Thèmes partageables `.binamptheme`** : importez, exportez ou déposez simplement un fichier JSON `.binamptheme` dans la fenêtre pour échanger vos créations. Les thèmes officiels vivent dans [`themes/`](./themes/) (`binamp-classique.binamptheme` et `papier.binamptheme`).

---

## Modulaire : un lecteur, toutes les formes

Visualisation, Rack FX et Playlist ne sont jamais figés : **l'interface s'adapte automatiquement à la taille de la fenêtre** (aucun espace mort, jamais de playlist perdue en mode portrait) et se réorganise à la main :

- **Glisser-déposer** : saisissez l'en-tête d'un panneau (ou son onglet `VISU` / `FX` / `PLAYLIST` en haut) pour le placer au-dessus/en dessous d'un autre, le basculer dans la colonne de droite ou le sortir au bord de la fenêtre pour le détacher.
- **Clic droit sur un en-tête** (fenêtre principale ou détachée) : choisissez l'emplacement exact (*Monter*, *Descendre*, *Sous les contrôles haut/bas*, *À droite*, *Détacher*, *Masquer*).
- **Séparateur redimensionnable** entre la colonne principale et la colonne droite, et **fenêtres détachées redimensionnables** pour les configurations multi-écrans.

<table>
  <tr>
    <td align="center" width="55%">
      <img src="./docs/medias/forme-compacte.png" alt="Mode compact lecteur et playlist plein cadre" />
      <br /><strong>Lecteur pur (Visu & FX fermés)</strong><br /><sub>La playlist bascule automatiquement pleine largeur sous les contrôles, zéro vide</sub>
      <br /><br />
      <img src="./docs/medias/forme-personnalisee.png" alt="Disposition personnalisée : Playlist sous les contrôles et Rack FX à droite" />
      <br /><strong>Agencement libre</strong><br /><sub>Ex. : Playlist au-dessus de la Visualisation à gauche, 4 racks FX empilés à droite</sub>
    </td>
    <td align="center" width="45%">
      <img src="./docs/medias/forme-portrait.png" alt="Mode portrait demi-écran en thème Papier" />
      <br /><strong>Mode portrait demi-écran</strong><br /><sub>Bascule automatique en colonne unique lisible sur une moitié d'écran</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="./docs/medias/forme-mini-barre.png" alt="Mode Léger mini-barre compacte" width="700" /><br />
  <sub><strong>Mode Léger</strong> : une mini-barre compacte façon Winamp pour garder les commandes et le disque sous la main.</sub>
</p>

---

## Réglages par thème, raccourcis souris & MIDI Learn

<table>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/medias/parametres-papier.png" alt="Paramètres d'apparence propres au thème Papier" />
      <br /><strong>Apparence dédiée à chaque thème</strong><br /><sub>Texture papier & choix de cassette pour Papier ; lueur & style de disque pour Classique</sub>
    </td>
    <td align="center" width="50%">
      <img src="./docs/medias/parametres-controles.png" alt="Onglet Contrôles et MIDI Learn" />
      <br /><strong>Clavier, Souris & Contrôleur MIDI</strong><br /><sub>Apprentissage en un clic : touches, boutons spéciaux de souris (MB4/MB5) et CC/PitchBend MIDI</sub>
    </td>
  </tr>
</table>

---

## Téléchargement

- **Windows** : téléchargez `Binamp-Setup.exe` dans les [Releases GitHub](https://github.com/8run0d/Binamp/releases) (installeur autonome sans dépendance DLL ni droit administrateur ; désinstallation propre depuis les Paramètres Windows).
- **Mises à jour** : entièrement optionnelles, vérifiées via GitHub Releases en arrière-plan différé (jamais au démarrage). Un voyant discret sur `PARAMS` signale une nouvelle version ; vous pouvez à tout moment ignorer les mises à jour ou couper tout accès réseau (`Hors-ligne`) dans `Paramètres → Système`.

---

## Fonctionnalités

### Lecture audio & vitesse de lecture
- **Formats audio** : `FLAC`, `MP3`, `WAV`, `OGG`, `OPUS`, `M4A / AAC`, `AIFF`, `ALAC`, `WMA`, `MKA`.
- **Piste audio des fichiers vidéo** : lecture directe des conteneurs courants (`MP4`, `MKV`, `MOV`, `AVI`, `WebM`, `TS`…), avec réduction stéréo multicanal 5.1 / 7.1.
- **Vitesse de lecture (`0.25×` à `2.0×`)** : maintenez un **clic long sur le bouton Play** (ou clic droit sur Play, ou raccourci `W` / `[` / `]`) pour déployer le curseur de ralenti / avance rapide avec crans instantanés (`0.5×`, `0.75×`, `1×`, `1.25×`, `1.5×`, `2×`). Lecture bit-perfect à `1.0×`, interpolation cubique Hermite lissée en vitesse variable.
- Moteur audio temps réel découplé, transitions anti-clic douces, disque ou bobines de cassette manipulables avec inertie et 5 modes de barre de navigation.

### Rack FX studio modulaire
Le bouton `+` permet d'ajouter uniquement les appareils souhaités — chacun activable, zoomable plein panneau ou détachable dans une fenêtre indépendante et redimensionnable :
- **Égaliseur** : console graphique 5, 10 ou 20 bandes avec courbe spectrale, préréglages intégrés et préréglages personnels.
- **Compresseur** : commandes classiques de studio (`Seuil`, `Ratio`, `Attaque`, `Relâchement`, `Knee`, `Gain`, `Mix`), courbe de transfert dynamique, VU-mètre de réduction de gain et préréglages (`Neutre`, `Vulf`, `Voix`, `Bus`, `Punch`, `Limiteur`).
- **Imagerie Stéréo** : 3 commandes unifiées (`Largeur`, `Mono Graves`, `Espace`), goniomètre Lissajous et corrélateur de phase temps réel.
- **Tonalité** : estimation en direct de la tonalité globale du morceau et détection de la note fondamentale à l'instant *t*, avec accordeur LED et chromagramme 12 demi-tons.

### Raccourcis Clavier, Souris & MIDI natif
- **Tout est réassignable en un clic (`APPRENDRE`)** : clavier, boutons de souris (dont **MB4 / MB5**, molette et boutons spéciaux multi-boutons) et pads/notes MIDI.
- **MIDI Learn continu (CC & PitchBend)** : branchez un contrôleur MIDI à chaud (Linux RawMIDI & Windows WinMM natif, zéro pilote additionnel) pour piloter **Volume**, **Balance**, **Vitesse de lecture**, **Position**, **EQ**, **Compresseur** ou **Imagerie Stéréo**.

### Visualisations, Playlists, Tags & Conversion audio
- **13 visualisations** temps réel (`Décibel 2D`, `Constellation`, `Orbite Pulsar`, `Cosmos Bulle`, `Flux Particules`, `Grille 3D`, `Polygones`, `Sinusoïdes`, `Sismographe`, `Relief`, `Spectrogramme`, `FFT 64`, `Oscilloscope`), **6 palettes**, mode **Showcase** et plein écran au double-clic.
- **Playlists & Tags** : format ouvert `.playlist`, import/export `.m3u` / `.m3u8` / `.pls`, file d'attente prioritaire, filtre instantané, édition des métadonnées et pochettes (`Infos & Tags`, clic sur le titre ou `I` / `T`).
- **Enregistrer sous / Convertir** (`Ctrl+Maj+S` ou `ENREG. SOUS / CONV.`) : convertit une piste ou toute la playlist vers `WAV` 16/24 bits (natif) ou `FLAC`, `MP3 320k`, `OGG`, `OPUS`, `M4A` (via `ffmpeg`), ou extrait la piste audio d'une vidéo, avec ou sans application du Rack FX.
- **Budget graphique sobre** : `Sobre` (30 ips), `Équilibré` (60 ips) ou `Riche` (120 ips) ; pause automatique du rendu dès que la fenêtre est masquée.

---

## Structure du code

Workspace Rust en cinq crates :
- `crates/binamp-audio` : moteur audio temps réel, décodeurs, DSP, vitesse variable, analyse spectrale/tonale et export audio.
- `crates/binamp-biblio` : playlists, file d'attente, métadonnées et pochettes.
- `crates/binamp-visuel` : composants graphiques, thèmes `.binamptheme`, texture papier, cassette interactive, visualisations et racks FX.
- `crates/binamp` : application desktop, agencement modulaire, raccourcis clavier/souris, entrée MIDI native, IPC, MPRIS2 et mises à jour optionnelles.
- `crates/binamp-installeur` : installeur autonome Windows (Win32) et mode mise à jour `--maj`.

*Note de compilation :* l'interface graphique s'appuie sur le moteur de rendu natif **BVue** (`toile`, `hote`).

---

## Licence

Publié sous licence **0BSD** (BSD Zero Clause License) — voir [LICENSE](./LICENSE).

> *« C'est libre et ouvert, vous ne me devez rien, je ne vous dois rien, vous pouvez toucher à ce que vous voulez et modifier ce que vous voulez. Bisous. »* — Bruno Del Piero
