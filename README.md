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
  <a href="./decos"><img src="https://img.shields.io/badge/Décos-.binampdeco-2B6CB0?style=for-the-badge" alt="Décorations échangeables" /></a>
  <a href="./visus"><img src="https://img.shields.io/badge/Visus-.binampvisu-16A34A?style=for-the-badge" alt="Visualisations échangeables" /></a>
  <a href="./fx"><img src="https://img.shields.io/badge/FX-.binampfx-9333EA?style=for-the-badge" alt="Packs FX échangeables" /></a>
</p>

<p align="center">
  <img src="./docs/medias/binamp-demo.gif" alt="Binamp Classique — lecture temps réel, visualisation et rack FX studio" width="900" />
</p>

Double-cliquez sur un morceau, la lecture démarre instantanément. Sans compte, sans télémétrie et sans requête réseau au lancement : un lecteur pur, équipé d'un rack FX studio, d'une vitesse de lecture variable, de panneaux réorganisables et d'un pilotage clavier, souris et MIDI natif.

---

## Six thèmes intégrés

Chaque thème conserve ses propres réglages (Sombre / Clair, accent, texture, palette, décoration parmi 6 modes dont *Full Thème*). Les packs sont partageables au format ouvert ZIP v3 ([`docs/packs-v3.md`](./docs/packs-v3.md)).

<table>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-golden-hifi-sombre.png" alt="Thème Golden Hi-Fi Sombre" />
      <br /><strong>Golden Hi-Fi · Sombre</strong>
    </td>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-golden-hifi-clair.png" alt="Thème Golden Hi-Fi Clair" />
      <br /><strong>Golden Hi-Fi · Clair</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-nothing-vues.png" alt="Thème Nothing en mode portrait avec vues ancrées" />
      <br /><strong>Nothing</strong> · <sub>Portrait natif &amp; vues ancrées (Sombre / Clair)</sub>
    </td>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-kinetik-pop.png" alt="Thème Kinétik Pop Galerie" />
      <br /><strong>Kinétik</strong> · <sub>Géométrique animé, 3 palettes Jour / Nuit</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-hifi-noir.png" alt="Thème Hi-Fi Noir Anodisé" />
      <br /><strong>Hi-Fi</strong> · <sub>Noir anodisé &amp; Argent satiné</sub>
    </td>
    <td align="center" width="50%">
      <img src="./docs/medias/theme-hifi-full.png" alt="Mode Full Thème appliqué à Hi-Fi" />
      <br /><strong>Mode Full Thème</strong> · <sub>Habillage issu de la pochette active</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="./docs/medias/binamp-papier-cassette.gif" alt="Thème Papier et cassette audio interactive" width="900" /><br />
  <strong>Papier</strong> · <sub>Texture coton (Jour / Nuit) &amp; cassette interactive</sub>
</p>

---

## Interface modulable

Ouverture sur le lecteur seul, redimensionnement automatique sans zone vide, panneaux (`VISU`, `FX`, `PLAYLIST`) réorganisables par glisser-déposer ou détachables en fenêtres indépendantes multi-écrans, Paramètres en fenêtre flottante dédiée et **Mode réduit**.

<table>
  <tr>
    <td align="center" width="60%">
      <img src="./docs/medias/forme-personnalisee.png" alt="Agencement libre des panneaux" />
      <br /><strong>Agencement libre</strong>
    </td>
    <td align="center" width="40%">
      <img src="./docs/medias/forme-portrait.png" alt="Mode portrait demi-écran" />
      <br /><strong>Demi-écran portrait</strong>
    </td>
  </tr>
</table>

<p align="center">
  <img src="./docs/medias/forme-mini-barre.png" alt="Mode Léger mini-barre compacte" width="700" /><br />
  <strong>Mode réduit</strong> · <sub>Mini-barre compacte (Paramètres › Système)</sub>
</p>

---

## Téléchargement

- **Windows** : téléchargez `Binamp-Setup.exe` dans les [Releases GitHub](https://github.com/8run0d/Binamp/releases) — installeur autonome sans droit administrateur, choix des packs (Thèmes, Décos, Visus, FX) ou installation `--minimal`, et mise à jour `--maj`.
- **Mises à jour** : optionnelles, vérifiées en arrière-plan différé (jamais au démarrage) et entièrement désactivables (`Hors-ligne`).

---

## Catalogue en ligne & contributions

- **Installer depuis l'application** : ouvrez **Paramètres › Système › Catalogue en ligne** (ou le bouton `EN LIGNE` dans les catalogues Thèmes / Décos) pour parcourir et installer en un clic les nouveaux thèmes (`.binamptheme`), décorations (`.binampdeco`), visualisations (`.binampvisu`) et packs FX (`.binampfx`) publiés sur ce dépôt, sans attendre de nouvelle release ni passer par un navigateur. Strictement à la demande (zéro requête au démarrage, bloqué en mode `Hors-ligne`).
- **Utiliser un autre dépôt GitHub** : saisissez n'importe quel dépôt (`utilisateur/depot`, `utilisateur/depot@branche` ou URL GitHub) dans **Paramètres › Système** ou en haut du Catalogue en ligne pour héberger et partager vos propres modules. Binamp lit [`catalogue.json`](./catalogue.json) en priorité (générable avec [`outils/generer-catalogue.py`](./outils/generer-catalogue.py)) et, s'il est absent, scanne automatiquement les packs `.binamp*` présents dans le dépôt.
- **Soumettre un module sur ce dépôt (Pull Request)** : vous pouvez proposer un thème, une décoration, une visualisation ou un pack FX via une **Pull Request** (fichier ajouté dans `themes/`, `decos/`, `visus/` ou `fx/` avec votre nom dans `auteur`, puis `python3 outils/generer-catalogue.py` ; spécification dans [`docs/packs-v3.md`](./docs/packs-v3.md)). Tout module retenu est publié en créditant son auteur dans le catalogue et dans l'application ; le mainteneur se réserve le droit d'accepter ou de refuser chaque proposition.

---

## Fonctionnalités

- **Lecture audio & vidéo** : `FLAC`, `MP3`, `WAV`, `OGG`, `OPUS`, `M4A/AAC`, `AIFF`, `ALAC`, `WMA`, `MKA` et pistes audio des vidéos (`MP4`, `MKV`, `MOV`, `AVI`, `WebM`, `TS`…) avec miniatures ; choix du décodeur (Symphonia, Media Foundation, `ffmpeg`).
- **Vitesse de lecture (`0.25×` à `2.0×`)** : bit-perfect à `1.0×`, interpolation Hermite en vitesse variable (clic long / clic droit sur Play ou `W` / `[` / `]`).
- **Rack FX studio** : Égaliseur 5 / 10 / 20 bandes, Compresseur (`Seuil`, `Ratio`, `Attaque`, `Relâchement`, `Knee`, `Gain`, `Mix`, préréglages), Imagerie Stéréo (`Largeur`, `Mono Graves`, `Espace`, goniomètre, corrélateur), Tonalité (détection globale et note en direct).
- **13 visualisations & 6 palettes** : analyse pré-volume indépendante du volume d'écoute, mode Showcase, plein écran au double-clic, préréglages `.binampvisu`.
- **Playlists, tags & conversion** : `.playlist`, import/export `.m3u` / `.m3u8` / `.pls`, file prioritaire, édition de tags et pochettes (`I` / `T`), conversion et extraction audio vidéo vers 8 formats (`FLAC`, `WAV` 16/24 bits, `AIFF`, `MP3`, `OGG`, `OPUS`, `M4A`) avec ou sans Rack FX (`Ctrl+Maj+S`).
- **Clavier, souris & MIDI Learn** : raccourcis réassignables (clavier, boutons souris MB4/MB5, notes MIDI) et contrôle continu MIDI natif (CC / PitchBend, branchement à chaud) sur le volume, la balance, la vitesse, la position et le Rack FX.
- **Formats ouverts & sobriété** : packs `.binamptheme`, `.binampdeco`, `.binampvisu`, `.binampfx` ; budget graphique 30 / 60 / 120 ips et pause automatique du rendu quand la fenêtre est masquée.

---

## Structure du code

Workspace Rust en cinq crates :
- `crates/binamp-audio` : moteur audio temps réel, décodeurs, DSP, vitesse variable, analyse spectrale/tonale et export audio.
- `crates/binamp-biblio` : playlists, file d'attente, métadonnées et pochettes.
- `crates/binamp-visuel` : composants graphiques, thèmes `.binamptheme`, décorations `.binampdeco`, visualisations `.binampvisu` et racks FX.
- `crates/binamp` : application desktop, agencement modulaire, raccourcis clavier/souris, entrée MIDI native, IPC, MPRIS2 et mises à jour optionnelles.
- `crates/binamp-installeur` : installeur autonome Windows (Win32) et mode mise à jour `--maj`.

*Note de compilation :* l'interface graphique s'appuie sur le moteur de rendu natif **BVue** (`toile`, `hote`).

---

## Licence

Publié sous licence **0BSD** (BSD Zero Clause License) — voir [LICENSE](./LICENSE).

> *« C'est libre et ouvert, vous ne me devez rien, je ne vous dois rien, vous pouvez toucher à ce que vous voulez et modifier ce que vous voulez. Bisous. »* — Bruno Del Piero
