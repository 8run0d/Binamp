# Journal de Binamp, décembre 2026

Les entrées les plus récentes sont en tête. La présentation vitrine et l'état des fonctionnalités sont dans
[`LisezMoi.md`](../../LisezMoi.md).

## 10/12/2026 — Alignement moteur BVue 0.4.0 (`--version`, robustesse GPU, AccessKit et touches `F1..F12`)

- **Câblage moteur `BVue 0.4.0`** (`3b38182`, branche publique `52055ac` poussée sur `github/main`) :
  - drapeau `--version` affichant la version de Binamp et celle du moteur (`hote::version_moteur()`) ;
  - prise en charge de `Application::gpu_reconstruit` pour reconstruire les caches GPU et redessiner sans redémarrer après perte de périphérique ;
  - accessibilité AccessKit (`crates/binamp/src/acces.rs`, contrôlée par `verifier_arbre` à 0 anomalie) ;
  - alignement des raccourcis sur `Nommee::Espace` et les touches `F1..F12`, et rendu texte calibré par défaut (`ContrasteTexte::recommande()`).
- **Vérifications** : `cargo test -p binamp` vert (40 sur 40 tests, 0 avertissement) et installation Linux en mode release vérifiée (`binamp 0.2.2 — BVue 0.4.0`).

## 07/12/2026 — version 0.2.2, thème Kinétik, menu logo et audit de l'installeur Windows

- **Paquets ZIP v3 et Paramètres en 3 volets** (`52533a7` à `9f1ff97`) : format autonome ZIP v3 pour les packs
  `.binamptheme`, `.binampdeco`, `.binampvisu` et `.binampfx` (spécification dans [`docs/packs-v3.md`](../packs-v3.md)) ;
  réglages réorganisés en trois onglets (*Apparence*, *Contrôles*, *Système* avec sous-menu *Codecs*), carrousel
  d'aperçu des thèmes et fenêtre native dédiée *Catalogue des thèmes* avec fiche d'informations locale.
- **Décorations, thème Hi-Fi et mode Full Thème** (`14a1669` à `65f7e56`, `4c4336f`) : 6 modes de décoration
  accessibles partout (`Disque`, `Cassette`, `Lecteur vertical`, `Image fixe`, `Full Thème`, `Aucune` avec réallocation
  d'espace), façade OLED Hi-Fi avec VU-mètre/onde au choix et pochette pixelisée, bouton `Play` agrandi sur Hi-Fi,
  jaquette nette déformée sous les matériaux en *Full Thème*, et mémoire validée des positions multi-écrans des
  fenêtres détachées.
- **Miniatures et boucles vidéo** (`1c097c9`) : extraction automatique d'une image réelle de la vidéo en miniature,
  avec petites boucles animées pilotées par le budget graphique (`Sobre` : image fixe, `Équilibré` : 8 ips, `Riche` :
  12 ips).
- **Menu système `BINAMP` et fenêtres natives dédiées** (`dbe6e55`, `4c4336f`) : clic sur le logo `BINAMP` en haut à
  gauche (indépendant des décorations système) ouvrant le menu d'application ; fenêtres dédiées *Enregistrer sous /
  Convertir* (8 formats, extraction directe audio des vidéos, suivi temps réel pour gros fichiers et annulation
  immédiate avec nettoyage du fichier partiel) et *À propos* ; mémorisation persistée du dernier dossier ouvert ou
  importé (`dernier_dossier_ouvert`).
- **Nouveau thème *Kinétik*** (`541f4e3`, `24d626b`) : 4ᵉ univers visuel combinant esthétique géométrique animée et
  cubisme utilitaire, décliné en 3 sous-palettes (*Pop Galerie*, *Néon Shibuya*, *Cubiste Gouache*, Jour/Nuit et
  *Full Thème*). Décoration au centre exact, forme d'onde concentrique 360°, sliders circulaires concentriques
  `Volume` (arc gauche) et `Pan` (arc droit), VU-mètres isométriques en piles de briques 3D, gros logos stylisés sans
  conteneur et micro-mécanismes animés (conduits à billes, leviers, roues-croix, rails-navettes, cubes isométriques)
  cadencés par le budget graphique et mis en pause lorsque la fenêtre est masquée. Pack `themes/kinetik.binamptheme`
  embarqué dans l'installeur.
- **Documentation et dépôt** (`1699d79`, `b7036e3`) : `LisezMoi.md`, `README.md` et captures vitrine actualisés ;
  retrait de `CLAUDE.md` du dépôt, seul `AGENTS.md` est conservé.
- **Installeur Windows `Binamp-Setup.exe`** (`38d7606`, `a7fc14e`) : ajout des métadonnées PE `VS_VERSION_INFO`
  (`0.2.2.0`) et version dynamique dans le manifeste (`crates/binamp-installeur/build.rs`) ; lors d'une mise à jour
  `--maj`, actualisation automatique des catégories de packs déjà installées (`crates/binamp-installeur/src/install.rs`).
- **Vérifications et publication** : `cargo test --workspace` vert (64 sur 64 tests, 0 avertissement ; sérialisation
  des tests GPU via `VERROU_GPU_TEST`), installation Linux en mode release vérifiée, installeur Windows éprouvé
  (`--test-ui`, installation complète 14 packs, exécution `--demo --theme kinetik --capture`, installation `--minimal`),
  branche publique alignée et poussée sur `github/main` (`30222b3`).
- **Publication** : Release GitHub `v0.2.2` publiée avec `Binamp-Setup.exe` et les notes de version.
- **À suivre** :
  - Signature Authenticode Windows (SmartScreen) : une candidature SignPath Foundation exige une compilation complète
    sur GitHub Actions à partir de sources publiques, ce qui suppose la disponibilité publique du moteur graphique
    sous-jacent (`BVue` : `toile`, `hote`), ou le recours à un certificat de signature externe.
