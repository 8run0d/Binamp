# Paquets Binamp v3 — Thèmes, Décorations, Visualisations et Racks FX

Depuis le 07/12/2026, les quatre formats d'extensions partageables de Binamp partagent un conteneur commun **rétrocompatible JSON / ZIP v3** :

| Famille | Extension | Manifeste ZIP | Dossier installé | Dossier utilisateur |
| --- | --- | --- | --- | --- |
| Thèmes | `.binamptheme` | `theme.json` | `<install>/packs/themes/` | `binamp/themes/` |
| Décorations | `.binampdeco` | `deco.json` | `<install>/packs/decos/` | `binamp/decos/` |
| Visualisations | `.binampvisu` | `visu.json` | `<install>/packs/visus/` | `binamp/visus/` |
| Racks FX | `.binampfx` | `fx.json` | `<install>/packs/fx/` | `binamp/fx/` |

Le dossier utilisateur (`~/.config/binamp/` sous Linux, `%APPDATA%\binamp\` sous Windows) est toujours prioritaire sur les packs installés et n'est jamais supprimé lors d'une désinstallation.

## 1. JSON pur ou archive ZIP v3
- Un fichier commençant par `{` est lu comme un manifeste JSON léger (v1/v2).
- Un fichier commençant par la signature ZIP (`PK`) est lu comme une archive ZIP standard contenant son manifeste JSON à la racine et ses médias dans `images/` (PNG, WebP ou JPEG, canal alpha pris en charge) et `polices/`.
- Aucun script ni code exécutable n'est lu dans un paquet ; les archives sont vérifiées par CRC-32, filtrées contre toute traversée de dossier (`..`), et plafonnées en taille (16 Mo par fichier, 64 Mo décompressés, 4096 × 4096 pixels par image).
- Un créateur n'est jamais obligé de tout redessiner : tout élément absent retombe automatiquement sur le socle intégré (*Binamp Classique*, *Papier* ou *Hi-Fi*).

## 2. Bloc déclaratif `medias`
Chaque manifeste (`theme.json`, `deco.json`, `visu.json`, `fx.json`) accepte un bloc optionnel `medias` :

```json
"medias": {
  "fond": {
    "chemin": "images/fond.png",
    "mode": "Couvrir",
    "opacite": 0.92
  },
  "cadre_9slice": {
    "chemin": "images/cadre-9slice.png",
    "marges": [16, 16, 16, 16],
    "echelle": 1.0,
    "opacite": 0.9
  },
  "calques": [
    {
      "chemin": "images/mascotte-sprites.png",
      "plan": "AvantPlan",
      "ancrage": "BasDroite",
      "taille_px": [96.0, 96.0],
      "decalage_px": [-14.0, -10.0],
      "opacite": 0.94,
      "sprite": {
        "colonnes": 4,
        "lignes": 1,
        "nb_images": 4,
        "ips": 4.0,
        "pilote": "Temps"
      },
      "reactif_audio": {
        "echelle_beat": 0.08,
        "opacite_beat": 0.06,
        "decalage_y_beat": -7.0
      }
    }
  ],
  "sprites": {
    "volume": {
      "chemin": "images/knob-volume.png",
      "nb_images": 64,
      "vertical": true
    }
  }
}
```

- **Modes de fond** : `Couvrir`, `Contenir`, `Etirer`, `Tuile`.
- **Cadres 9-slice** : `marges` en pixels source `[gauche, haut, droite, bas]` ; les 4 coins restent nets quelle que soit la taille de la fenêtre.
- **Plans et ancrages** : `ArrierePlan` / `AvantPlan` ; `Centre`, `HautGauche`, `HautDroite`, `BasGauche`, `BasDroite`, `BasCentre`, `Plein`.
- **Pilotes d'animation** : `Temps` (boucle continue), `Lecture` (animé en lecture seule), `Basses`, `Niveau`, `Crete`.
- **Filmstrips** : planches empilées verticalement (standard VST / KnobMan) ou horizontalement pour les potentiomètres, VU-mètres et boutons multi-états.

Un exemple complet prêt à ouvrir ou dézipper est fourni dans `themes/atelier-mascotte.binamptheme`.

## 3. Choix des packs dans l'installeur
L'installeur `Binamp-Setup.exe` embarque hors-ligne les quatre catégories officielles (`themes/`, `decos/`, `visus/`, `fx/`). À l'étape **Packs** :
- les quatre catégories sont cochées par défaut ;
- la case **Installation minimale** décoche les quatre catégories pour n'installer que le lecteur autonome (avec *Binamp Classique* et toutes les fonctions audio, visualisation et FX de base intégrés) ;
- en ligne de commande : `--minimal`, `--sans-themes`, `--sans-decos`, `--sans-visus`, `--sans-fx`.

## 4. Carrousel de thèmes dans Apparence et futur module Binamp Ardoise
Dans **Paramètres › Apparence**, un carrousel avec aperçu central recense sans doublon les socles intégrés, les packs installés et les thèmes importés par l'utilisateur, suivi immédiatement des commandes propres au thème actif. Il propose :
- le parcours direct par le carrousel (flèches, cartes latérales, indicateurs) ;
- l'importation d'un fichier `.binamptheme` (JSON ou paquet ZIP v3) ;
- la sous-modale **Gestion des thèmes installés** (liste stylisée, importation, actualisation, application et retrait des thèmes importés par l'utilisateur).

La création, l'édition visuelle et l'exportation de paquets `.binamptheme` seront assurées par **Binamp Ardoise**, un module complémentaire optionnel proposé à l'installation afin de garder le lecteur principal léger.

## 5. Catalogue en ligne, dépôts GitHub tiers et Pull Requests
Binamp intègre une fenêtre **Catalogue en ligne (GitHub)** accessible depuis **Paramètres › Système** et depuis les catalogues Thèmes / Décos (`EN LIGNE`), strictement à la demande (aucune requête au démarrage, bloqué si le mode Hors-ligne est actif) :

- **Source configurable** : par défaut `8run0d/Binamp`, modifiable vers n'importe quel dépôt GitHub (`utilisateur/depot`, `utilisateur/depot@branche` ou URL `https://github.com/...`).
- **Index `catalogue.json` + scan automatique** :
  - si `catalogue.json` existe à la racine du dépôt, Binamp lit ses métadonnées (`categorie`, `nom`, `fichier`, `chemin`, `auteur`, `version`, `description`, `format`, `taille_octets`, `sha256`) en une requête `raw.githubusercontent.com` et vérifie l'empreinte SHA-256 au téléchargement ;
  - sinon, Binamp interroge l'arbre GitHub (`git/trees?recursive=1`) pour repérer automatiquement tous les fichiers `.binamptheme`, `.binampdeco`, `.binampvisu` et `.binampfx`.
- **Génération de l'index** : `python3 outils/generer-catalogue.py` (option `--depot utilisateur/depot --branche main`) reconstruit `catalogue.json` avec les tailles et empreintes SHA-256 à jour.
- **Validation stricte** : chaque paquet téléchargé est plafonné à 16 Mo, validé par les parseurs JSON / ZIP v3 de Binamp (zéro code exécutable, zéro traversée de dossier) puis écrit dans le dossier utilisateur (`~/.config/binamp/` ou `%APPDATA%\binamp\`).
- **Soumettre un module par Pull Request** : ajouter le fichier dans `themes/`, `decos/`, `visus/` ou `fx/` en renseignant le champ `auteur` dans son manifeste, exécuter `python3 outils/generer-catalogue.py`, puis ouvrir une Pull Request. Les modules retenus sont crédités à leur auteur ; le mainteneur se réserve le droit d'accepter ou de refuser chaque proposition.
