#!/usr/bin/env python3
"""Génère catalogue.json à la racine du dépôt Binamp depuis themes/, decos/, visus/ et fx/.

Usage :
    python3 outils/generer-catalogue.py
    python3 outils/generer-catalogue.py --depot utilisateur/mon-depot --branche main
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import pathlib
import sys
import zipfile

CATEGORIES = [
    ("theme", "themes", ".binamptheme", "theme.json"),
    ("deco", "decos", ".binampdeco", "deco.json"),
    ("visu", "visus", ".binampvisu", "visu.json"),
    ("fx", "fx", ".binampfx", "fx.json"),
]


def lire_manifeste(chemin: pathlib.Path, nom_manifeste_zip: str) -> tuple[dict, str]:
    octets = chemin.read_bytes()
    if octets.startswith(b"PK\x03\x04"):
        with zipfile.ZipFile(chemin, "r") as zf:
            if nom_manifeste_zip in zf.namelist():
                brut = zf.read(nom_manifeste_zip)
            else:
                candidats = [n for n in zf.namelist() if n.endswith(".json") and "/" not in n]
                if not candidats:
                    raise ValueError(f"aucun manifeste JSON dans {chemin.name}")
                brut = zf.read(candidats[0])
        return json.loads(brut.decode("utf-8")), "zip"
    return json.loads(octets.decode("utf-8")), "json"


def extraire_version(manifeste: dict, categorie: str) -> str:
    for cle in (f"version_{categorie}", "version_pack", "version_theme"):
        val = manifeste.get(cle)
        if isinstance(val, str) and val.strip():
            return val.strip()
    return "1.0"


def construire_catalogue(racine: pathlib.Path, depot: str, branche: str) -> dict:
    modules: list[dict] = []
    for categorie, dossier, ext, manifeste_zip in CATEGORIES:
        repertoire = racine / dossier
        if not repertoire.is_dir():
            continue
        for fichier in sorted(repertoire.iterdir(), key=lambda p: p.name.lower()):
            if not fichier.is_file() or fichier.suffix.lower() != ext:
                continue
            try:
                manifeste, fmt = lire_manifeste(fichier, manifeste_zip)
            except Exception as err:
                print(f"Avertissement : {fichier} ignoré ({err})", file=sys.stderr)
                continue

            octets = fichier.read_bytes()
            sha256 = hashlib.sha256(octets).hexdigest()
            nom = str(manifeste.get("nom") or fichier.stem).strip()
            auteur = str(manifeste.get("auteur") or "Communauté").strip()
            description = str(manifeste.get("description") or "").strip()
            date_pack = str(manifeste.get("date") or "").strip()
            etiquettes = manifeste.get("etiquettes")
            if not isinstance(etiquettes, list):
                etiquettes = []
            else:
                etiquettes = [str(t).strip() for t in etiquettes if str(t).strip()]

            entree: dict = {
                "categorie": categorie,
                "nom": nom,
                "fichier": fichier.name,
                "chemin": f"{dossier}/{fichier.name}",
                "auteur": auteur,
                "version": extraire_version(manifeste, categorie),
                "description": description,
                "format": fmt,
                "taille_octets": len(octets),
                "sha256": sha256,
            }
            if date_pack:
                entree["date"] = date_pack
            if etiquettes:
                entree["etiquettes"] = etiquettes
            modules.append(entree)

    return {
        "version": 1,
        "depot": depot,
        "branche": branche,
        "genere_le": dt.date.today().strftime("%d/%m/%Y"),
        "modules": modules,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Génère catalogue.json pour Binamp.")
    parser.add_argument("--depot", default="8run0d/Binamp", help="Dépôt GitHub (ex. 8run0d/Binamp)")
    parser.add_argument("--branche", default="main", help="Branche GitHub (défaut : main)")
    parser.add_argument(
        "--racine",
        default=str(pathlib.Path(__file__).resolve().parent.parent),
        help="Racine du dépôt",
    )
    parser.add_argument("--sortie", default=None, help="Fichier de sortie (défaut : <racine>/catalogue.json)")
    args = parser.parse_args()

    racine = pathlib.Path(args.racine).resolve()
    sortie = pathlib.Path(args.sortie) if args.sortie else racine / "catalogue.json"
    catalogue = construire_catalogue(racine, args.depot, args.branche)
    sortie.write_text(json.dumps(catalogue, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{sortie} généré ({len(catalogue['modules'])} modules).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
