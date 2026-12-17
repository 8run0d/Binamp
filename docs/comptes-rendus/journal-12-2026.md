# Journal de Binamp, décembre 2026

Les entrées les plus récentes sont en tête. La présentation vitrine et l'état des fonctionnalités sont dans
[`LisezMoi.md`](../../LisezMoi.md).

## 17/12/2026 — Version `0.2.10` : refonte thème Papier (7 matières distinctes) et décoration Carte perforée en accordéon Z

- **Nouvelle décoration `TypeDecoration::CartePerforee`** (`crates/binamp-visuel/src/carte_perforee.rs`, `deco.rs`, `transport.rs`, `nothing.rs`, `menus_contextuels.rs`, `panneau_parametres.rs`, `reglages.rs`) :
  - bande musicale perforée vue de face avec 12 pistes de notes déterministes, trous d'entraînement latéraux, numéros de mesure et biseaux d'épaisseur carton ;
  - cinématique continue $C^1$ de dépliage en accordéon « Z » (pile de 5 tranches en bas, trapèzes perspectifs montagne/vallée avec ombrage directionnel au milieu, mise à plat puis entrée dans une fente suggérée en sortie de cadre en haut avec ombre en 5 strates et micro-peigne 12 touches réactif au spectre audio) ;
  - 3 finitions (`CartonIvoire`, `KraftAtelier`, `PapierNoirOr`), décoration par défaut du thème Papier.
- **Refonte complète du thème Papier** (`crates/binamp-visuel/src/papier.rs`, `theme.rs`, `dessin.rs`, `transport.rs`, `rack_fx.rs`, `panneau_playlist.rs`, `themes/papier.binamptheme`) :
  - suppression totale de tous les coins arrondis (`rayon_panneau = 0.0`, `rayon_bouton = 0.0`, feuilles massicotées à 90°, intercalaires et boutons tampons droits) ;
  - **7 textures de papier sans couture distinctes par zone de fond** : sous-main kraft vergé (marges), vélin coton fin (feuille dédiée du corps Transport), bristol vergé vertical (barre haute, pied, en-têtes, modales), papier dessin Canson grain fin (écran de visualisation), toilé gaufré lin (Rack FX, passe-partout visu et socle d'animation), papier cahier satiné (Playlist), papier technique pressé ultra-fin (forme d'onde, volume, balance, champ filtre) ;
  - ajout d'une micro-texture haute fréquence d'encre d'imprimerie et de crayon à papier (`peindre_grain_ecriture_papier`) ;
  - intégration de **deux vraies textures photographiques de Post-it** (`assets/postit-jaune.png`, `assets/postit-kraft.png`, détourées RGBA avec ombre réelle) pour l'encart Chrono et le bouton `+ Ajouter un rack FX` ;
  - playlist en vraie feuille de **calepin ligné** (réglures horizontales fines + double marge verticale carmin + surligneur droit), forme d'onde sur **papier millimétré** et volume en **règle graduée** ;
  - 92 sur 92 tests workspace verts, `catalogue.json` et captures vitrine (`docs/medias/theme-papier-jour.png` / `theme-papier-nuit.png`) mis à jour et contrôlés.

## 17/12/2026 — Version `0.2.9` : journal de démarrage et rapport de crash automatique sur le Bureau

- **Diagnostic utilisateur sans console (`crates/binamp/src/diagnostic.rs`, `main.rs`)** :
  - journalisation immédiate (flush à chaque jalon) dans `%APPDATA%\binamp\binamp.log` (version, OS/arch, relevé GPU BVue `hote::gpu::releve()` et erreurs `hote::gpu::erreurs()`, étapes de démarrage) ;
  - hook de panic global + capture des erreurs `hote::lancer` : dépose automatiquement **`binamp-rapport-erreur.txt` sur le Bureau** (avec pile d'appel et diagnostic GPU) et affiche une **boîte de dialogue Windows (`MessageBoxW`)** indiquant le motif exact et le chemin du rapport ;
  - détection d'un arrêt brutal du lancement précédent (pilote graphique ou antivirus) avec recopie automatique de la trace interrompue sur le Bureau ;
  - 89 sur 89 tests workspace verts, `Binamp-Setup.exe` + archive portable `v0.2.9` compilés sur `br0`.

## 17/12/2026 — Version `0.2.8` : installeur 100 % Win32 natif anti-faux-positifs + archive portable Windows

- **Diagnostic des échecs Windows sur poste tiers** :
  - `os error 161` (`ERROR_BAD_PATHNAME`) sur `packs\themes` et blocage ultérieur de `Binamp-Setup.exe` dans `Downloads` (« Windows ne parvient pas à accéder au périphérique, au chemin d'accès ou au fichier spécifié ») déclenchés par l'enchaînement heuristique antivirus (spawn de `taskkill`/`takeown`/`icacls`/`attrib`/`cmd.exe`, auto-copie de l'installeur avant extraction des packs, et suppression suivie immédiatement de recréation du dossier `packs/`).
- **Correctifs dans `crates/binamp-installeur/`** :
  - suppression totale de tous les utilitaires shell externes (`0` `cmd.exe`, `0` `powershell.exe`, `0` `taskkill.exe`, `0` `takeown.exe`, `0` `icacls.exe`, `0` `attrib.exe`) : tout passe désormais par les API Win32 natives (`SetFileAttributesW`, `MoveFileExW` `MOVEFILE_DELAY_UNTIL_REBOOT`, `IShellLinkW`, `ShellExecuteExW`) ;
  - création des dossiers `packs/` niveau par niveau avec retries tolérants (`creer_dossier_sur`), normalisation stricte du chemin cible (`normaliser_dossier_cible`), ménage incrémental des fichiers obsolètes sans jamais supprimer puis recréer `packs/`, et extraction des packs avant la copie de `desinstaller.exe` ;
  - messages d'erreur actionnables en cas de blocage antivirus (`os error 5/32/161`) ;
  - livraison conjointe d'une **archive portable Windows sans installeur** (`Binamp-v0.2.8-windows-x86_64-portable.zip` : `binamp.exe` + `packs/`).

## 17/12/2026 — Version `0.2.7` : Paramètres flottants, mode réduit et élévation UAC à la demande

- **Ergonomie (`c996de7` / GitHub `e87e55b`)** :
  - retrait du bouton `LÉGER` de la barre supérieure et ajout de la bascule `LECTEUR COMPLET` / `MODE RÉDUIT` dans `Paramètres › Système` (libellés alignés sur « Mode réduit ») ;
  - **Paramètres en vraie fenêtre séparée flottant sur le bureau** (`PanneauId::Parametres` toujours en `EtatPanneau::Detache`, `580×560`, bouton `ÉPINGLER` + `×`, glisser de tous les sliders, apprentissage clavier/souris et champ dépôt GitHub opérationnels dans la fenêtre fille, sans jamais redimensionner ni bloquer le lecteur).
- **Installeur & désinstalleur Windows (`crates/binamp-installeur/`)** :
  - le setup reste `asInvoker` au lancement (aucune fenêtre UAC à l'ouverture) ;
  - cocher **« Supprimer les anciens réglages (demande les droits administrateur) »** à l'étape 5 pose le bouclier UAC (`BCM_SETSHIELD`) sur le bouton **Installer** et explique pourquoi les droits sont demandés ;
  - au clic sur **Installer**, élévation ciblée (`ShellExecuteExW` + `runas`) via un sous-processus interne `--nettoyer-admin` (garde-fou strict sur dossiers Binamp uniquement, fermeture de `binamp.exe`, `attrib -R -S -H`, `takeown` EN/FR, `icacls` Administrateurs/Tout le monde, `rmdir /S /Q`) tout en gardant l'assistant principal sous le compte utilisateur normal (`%APPDATA%` / `%LOCALAPPDATA%` / `HKCU` préservés) ;
  - en cas de blocage Windows hors option cochée, proposition claire d'élever uniquement pour débloquer l'ancien dossier d'installation (réglages conservés), et raccourci Bureau non bloquant en cas d'Accès contrôlé aux dossiers ;
  - désinstalleur : proposition d'élévation ciblée si la suppression des anciens réglages est bloquée par Windows ;
  - 86 sur 86 tests workspace verts (0 avertissement).

## 17/12/2026 — Version `0.2.6` : fiabilisation de l'installeur Windows et ménage complet

- **Installeur & désinstalleur Windows (`crates/binamp-installeur/`)** :
  - création des raccourcis `.lnk` en COM natif Win32 (`IShellLinkW` + `IPersistFile`, `SHGetKnownFolderPath` pour Bureau / OneDrive et Menu Démarrer) — suppression totale de `powershell.exe -EncodedCommand` ;
  - remplacement atomique de `binamp.exe` (tolérant à une instance encore ouverte via `.old` + retries), vérification d'écriture préalable dans le dossier cible et vrai ménage du dossier `packs/` et des anciens raccourcis lors d'une réinstallation ;
  - option **« Supprimer les anciens réglages utilisateur détectés »** sur la page Options (affichée uniquement si `%APPDATA%\binamp` existe, décochée par défaut ; drapeau CLI `--reinitialiser-reglages` / `--clean`) ;
  - auto-détection du mode désinstallation quand l'exécutable est lancé directement sous le nom `desinstaller.exe` (ne relance plus l'installeur), suppression complète du dossier (`rmdir /S /Q`) et proposition de supprimer également les réglages utilisateur ;
  - assistant Win32 : `AdjustWindowRectExForDpi` (zone client `600×456` nette à tout DPI), anti-rebond sur `Suivant >` / `< Précédent`, navigation clavier `IsDialogMessageW`, compteur d'étapes `1/5..5/5` et pré-remplissage du dossier d'une installation existante.
- **Version `0.2.6`** : `Cargo.toml`, `Cargo.lock` et `AGENTS.md` alignés en `0.2.6`, 81 sur 81 tests verts, installeur Windows `Binamp-Setup.exe` (`0.2.6`) compilé et éprouvé sur `br0` (`e184672`, puis nettoyage tolérant `readonly`/verrous `b76128d`).
- **Ergonomie (17/12/2026)** :
  - retrait du bouton `LÉGER` de la barre supérieure et ajout de la bascule `LECTEUR COMPLET` / `MODE RÉDUIT` dans `Paramètres › Système` (libellés alignés sur « Mode réduit ») ;
  - **Paramètres en vraie fenêtre séparée flottant sur le bureau** (`PanneauId::Parametres` toujours en `EtatPanneau::Detache`, `580×560`, bouton `ÉPINGLER` + `×`, glisser de tous les sliders, apprentissage clavier/souris et champ dépôt GitHub opérationnels dans la fenêtre fille, sans jamais redimensionner ni bloquer le lecteur ; 83 sur 83 tests verts, 3 captures hors écran vérifiées).

## 16/12/2026 (soir) — Vitrine épurée et Catalogue en ligne GitHub configurable

- **Vitrine GitHub épurée** (`49e7181`, `public` `87eab5c`) : allègement de `LisezMoi.md` et `README.md` (11 visuels sans doublon, suppression des descriptions d'interface redondantes).
- **Catalogue en ligne de modules GitHub** (`crates/binamp/src/catalogue_en_ligne.rs`, `catalogue.json`, `outils/generer-catalogue.py`) :
  - index officiel `catalogue.json` (16 modules : Thèmes, Décos, Visus, FX) avec tailles et empreintes SHA-256 ;
  - fenêtre dédiée `catalogue-en-ligne` accessible depuis `Paramètres › Système` et via le bouton `EN LIGNE` dans les catalogues Thèmes / Décos, strictement à la demande (zéro requête au démarrage, désactivé en mode Hors-ligne) ;
  - dépôt GitHub configurable (`8run0d/Binamp` par défaut, ou tout `utilisateur/depot`, `utilisateur/depot@branche`, URL GitHub) : lecture prioritaire de `catalogue.json` puis repli automatique sur l'arbre GitHub (`git/trees?recursive=1`) pour les dépôts tiers sans index ;
  - téléchargement plafonné à 16 Mo, contrôle SHA-256 si fourni, validation JSON/ZIP v3 avant écriture dans le dossier utilisateur et bouton `APPLIQUER` immédiat ;
  - documentation du fonctionnement, des dépôts tiers et de la soumission par Pull Request (auteur crédité, sélection à la discrétion du mainteneur) dans `LisezMoi.md`, `README.md` et `docs/packs-v3.md`.
- **Vérifications** : `cargo test --workspace` vert (81 sur 81 tests, 0 avertissement), captures hors écran contrôlées.
- **Version `0.2.5` préparée pour la Release GitHub (17/12/2026)** : `Cargo.toml`, `Cargo.lock` et `AGENTS.md` alignés en `0.2.5`, tag `v0.2.5` poussé sur `github/main`, installeur Windows `Binamp-Setup.exe` (`0.2.5`) compilé sur `br0` et rangé dans `.archives/release-v0.2.5/`.

## 16/12/2026 — Version `0.2.4` et thème complet *Golden Hi-Fi*

- **Nouveau thème *Golden Hi-Fi*** (`37da1d2`, `55a9002`, `themes/golden-hifi.binamptheme`, `crates/binamp-visuel/src/golden_hifi.rs`) :
  - 6ᵉ univers visuel haute couture : façade aluminium or champagne brossé avec aile gauche cannelée, double filet doré et gros potentiomètre volume en mode Sombre ; chrome poli aux filets d'or et curseur de volume doré en mode Clair ;
  - habillage complet de toutes les vues et racks FX : Égaliseur 3D doré, Compresseur (2 gros knobs or, 4 petits moletés, colonne `RATIO` LED ambre, VU-mètre GR rétroéclairé), Imagerie Stéréo (goniomètre or/menthe, corrélateur 15 segments), Tonalité (afficheur verre noir biseauté, bouton `RAZ`, accordeur LED 15 segments, chromagramme 12 demi-tons), Playlist en verre fumé, cadre Visualisation à double chanfrein doré, barre légère et aperçus Paramètres ;
  - captures vitrine ajoutées (`docs/medias/theme-golden-hifi-sombre.png` et `theme-golden-hifi-clair.png`) dans `LisezMoi.md` et `README.md`.
- **Version `0.2.4` préparée pour la Release GitHub** : `Cargo.toml`, `Cargo.lock` et `AGENTS.md` alignés en `0.2.4`, 77 sur 77 tests workspace verts, installation Linux release et reconstruction de l'installeur Windows `Binamp-Setup.exe` (`0.2.4`) sur `br0` (pack `golden-hifi.binamptheme` inclus + init DX12 accélérée `BVue 0.4.0`).

## 10/12/2026 (matin) — Découplage pré-volume, catalogue des décorations, taille auto et thème *Nothing* en portrait

- **Visualisations et formes d'onde indépendantes du volume d'écoute** (`a3a6ed8`) :
  - séparation du flux d'analyse pré-volume / post-FX dans `binamp-audio` (`dsp.rs`, `analyse.rs`, `moteur.rs`), avec courbe dynamique monotone `courbe_dynamique_onde` dans `binamp-visuel` (`jauges.rs`, `transport.rs`, `visu/mod.rs`) ;
  - le VU-mètre vertical de sortie en bord droit du corps (thèmes Classique / Papier) et le mini VU-mètre sortie de *Nothing* restent liés au volume de sortie et aux pics de saturation (`sortie_*`).
- **Catalogue des décorations & taille automatique sans zone vide** (`b3ab885`, avec `BVue` `8a7e235` `DemandeFenetre::Taille`) :
  - remplacement de l'accumulation de boutons dans `Paramètres → Apparence` par un carrousel d'aperçus des décorations et une fenêtre native dédiée *Catalogue des décorations* (`catalogue-decos`) ;
  - première installation / première ouverture sur le corps seul (`860×266` en paysage, `410×650` en portrait), sans zone vide dessous, et adaptation automatique de la taille de fenêtre à chaque ajout, retrait, détachement de vue ou changement d'orientation.
- **Nouveau thème *Nothing* en mode portrait** (`5620a1d`, `themes/nothing.binamptheme`, `crates/binamp-visuel/src/nothing.rs`) :
  - 5ᵉ univers visuel inspiré de Nothing OS : grand lecteur circulaire rouge tournant avec couronne 48 LED de progression, police matricielle **NDot** 5×7, banque d'icônes pixel 7×7, forme d'onde et curseurs Volume / Pan en matrices de points LED, châssis industriel (micro-grille, vis, séparateurs pointillés) en Sombre OLED et Clair gris mat, et barre légère dédiée ;
  - orientation portrait native (`410×650` corps seul, colonne portrait fixe à gauche + vues empilées à droite dès qu'une vue est ancrée), barre supérieure compacte sous `540 px` sans chevauchement et option CLI `--theme nothing`.
- **Vérifications** : `cargo test --workspace` vert (76 sur 76 tests, 0 avertissement), captures hors écran vérifiées et installation locale release effectuée (`~/.local/share/binamp/bin/binamp`).
- **Version `0.2.3` préparée pour la Release** (`main` `f37a11a`, équivalent `public` `76b7ec4`, tag `v0.2.3` poussé sur `github/main`) : `Binamp-Setup.exe` compilé sur `br0` (8,02 Mo, SHA-256 `05d0c970…99575a9c5`, `binamp 0.2.3 — BVue 0.4.0`, capture Windows du thème *Nothing* contrôlée) ; installeur, `SHA256SUMS.txt` et notes de version rangés hors git dans `.archives/release-v0.2.3/`. Reste : créer la Release GitHub et y téléverser l'installeur (geste de Bruno).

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
