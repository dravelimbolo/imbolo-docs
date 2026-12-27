#!/usr/bin/env python3
"""Joue les leçons d'Imbolo dans l'ordre du programme, sur un projet neuf.

    scripts/verifier-commandes.py [--depuis LECON] [--jusqu-a LECON] [--garder DOSSIER]

INSTALLER=non garde la commande fw déjà présente. PRODUCTION=oui construit aussi l'image Docker.
--depuis reprend le projet gardé dans DOSSIER. CONTRIBUTING.md décrit les blocs.
"""

import argparse
import os
import re
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
import urllib.error
import urllib.request
from pathlib import Path

DEPOT = Path(__file__).resolve().parent.parent
ADRESSE = "http://127.0.0.1:3000/health"
BLOC = re.compile(
    r"^<!-- verifier(?: (?P<role>\w+))?\n(?P<cache>.*?)^-->$|^```(?P<infos>[^\n]*)\n(?P<code>.*?)^```$",
    re.MULTILINE | re.DOTALL,
)


def reglages() -> dict[str, str]:
    """Valeurs que le site écrit à la place des noms entre doubles accolades."""
    site = tomllib.loads((DEPOT / "site/Cargo.toml").read_text())
    return {
        "imbolo": tomllib.loads((DEPOT / "site.toml").read_text())["imbolo"],
        "version": site["dependencies"]["imbolo-runtime"].removeprefix("="),
    }


REGLAGES = reglages()
# Projet que chaque parcours construit, leçon après leçon.
PROJETS = {"imbolo": "ma-boutique", "notions": "bibliotheque"}


class Echec(Exception):
    """Une leçon ne tient pas ce qu'elle annonce."""


class Atelier:
    def __init__(self, dossier: Path) -> None:
        self.racine = dossier
        self.dossier = dossier
        self.serveur: subprocess.Popen | None = None
        self.commande = "fw serve"
        self.sortie = ""

    def jouer(self, code: str) -> None:
        """Exécute un bloc. Un `cd` vaut aussi pour les blocs suivants."""
        for nom, valeur in REGLAGES.items():
            code = code.replace(f"{{{{{nom}}}}}", valeur)
        lieu = self.racine / "lieu.txt"
        resultat = subprocess.run(
            ["bash", "-euo", "pipefail", "-c", f'{code}\npwd > "{lieu}"'],
            cwd=self.dossier, text=True, errors="replace", stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        )
        self.sortie = resultat.stdout
        print(self.sortie, flush=True)
        if resultat.returncode != 0:
            raise Echec(f"commande refusée (code {resultat.returncode}) :\n{code}")
        self.dossier = Path(lieu.read_text().strip())

    def ecrire(self, chemin: str, code: str) -> None:
        fichier = self.dossier / chemin
        fichier.parent.mkdir(parents=True, exist_ok=True)
        fichier.write_text(code)

    def modifier(self, chemin: str, code: str) -> None:
        """Remplace un passage, qui doit exister une seule fois."""
        fichier = self.dossier / chemin
        lignes = code.splitlines()
        avant = "".join(f"{ligne[1:]}\n" for ligne in lignes if not ligne.startswith("+"))
        apres = "".join(f"{ligne[1:]}\n" for ligne in lignes if not ligne.startswith("-"))
        texte = fichier.read_text()
        if texte.count(avant) != 1:
            raise Echec(f"{chemin} : passage trouvé {texte.count(avant)} fois :\n{avant}")
        fichier.write_text(texte.replace(avant, apres))

    def demarrer(self) -> None:
        """Lance l'application si elle est arrêtée, et attend sa première réponse."""
        if self.serveur:
            return
        journal = (self.racine / "serveur.txt").open("w")
        # Un groupe à part : arrêter fw arrête aussi l'application qu'il a lancée.
        self.serveur = subprocess.Popen(
            ["bash", "-c", self.commande], cwd=self.dossier,
            stdout=journal, stderr=subprocess.STDOUT, start_new_session=True,
        )
        for _ in range(600):
            try:
                urllib.request.urlopen(ADRESSE, timeout=2).close()
                return
            except (urllib.error.URLError, OSError):
                time.sleep(1)
            # fw serve attend une correction : personne ne la fera ici.
            if "En attente d'une correction" in (self.racine / "serveur.txt").read_text():
                break
        raise Echec(f"l'application ne répond pas :\n{(self.racine / 'serveur.txt').read_text()}")

    def arreter(self) -> None:
        if not self.serveur:
            return
        os.killpg(self.serveur.pid, signal.SIGTERM)
        self.serveur.wait(30)
        self.serveur = None
        time.sleep(1)

    def comparer(self, attendu: str) -> None:
        for ligne in attendu.splitlines():
            if ligne.strip() and ligne.strip() not in self.sortie:
                raise Echec(f"résultat annoncé mais absent : {ligne}\nreçu :\n{self.sortie}")

    def bloc(self, infos: str, code: str) -> None:
        langage, _, role = infos.partition(" ")
        role, _, chemin = role.partition(" ")
        match (langage, role):
            case ("bash", "requete"):
                self.demarrer()
                self.jouer(code)
            case ("text", "attendu"):
                self.comparer(code)
            case ("bash", "execute"):
                self.arreter()
                self.jouer(code)
            case ("bash", "serveur"):
                self.arreter()
                self.commande = code
                self.demarrer()
            case ("bash", "production"):
                self.arreter()
                # Construit une image complète : long, et réservé à la CI.
                if os.environ.get("PRODUCTION") == "oui":
                    self.jouer(code)
            case (_, "fichier"):
                self.arreter()
                self.ecrire(chemin, code)
            case (_, "modifier"):
                self.arreter()
                self.modifier(chemin, code)

    def lecon(self, chemin: Path) -> None:
        for trouve in BLOC.finditer(chemin.read_text()):
            if trouve["cache"] is None:
                self.bloc(trouve["infos"], trouve["code"])
            elif trouve["role"]:
                self.bloc(f"bash {trouve['role']}", trouve["cache"])
            else:
                self.bloc("bash requete", trouve["cache"])
        self.arreter()


def installer(atelier: Atelier) -> None:
    texte = (DEPOT / "contenu/commun/installer.md").read_text()
    for trouve in BLOC.finditer(texte):
        if trouve["infos"] == "bash installation":
            atelier.jouer(trouve["code"])


def lecons(dossier: str) -> list[Path]:
    """Leçons déjà écrites d'un parcours. Celui de la boutique commence par le premier programme Rust."""
    programme = tomllib.loads((DEPOT / "contenu/programme.toml").read_text())
    pages = [DEPOT / "contenu/rust/premier-programme.md"] if dossier == "imbolo" else []
    for parcours in programme["parcours"]:
        if parcours["dossier"] == dossier:
            for etape in parcours["etapes"]:
                noms = [lecon["page"] for lecon in etape["lecons"] if "page" in lecon]
                pages += [DEPOT / f"contenu/{dossier}/{nom}.md" for nom in noms]
    return pages


def main() -> int:
    lecteur = argparse.ArgumentParser(description=__doc__)
    lecteur.add_argument("--parcours", choices=PROJETS, default="imbolo")
    lecteur.add_argument("--depuis", metavar="LECON")
    lecteur.add_argument("--jusqu-a", metavar="LECON")
    lecteur.add_argument("--garder", metavar="DOSSIER", type=Path)
    choix = lecteur.parse_args()
    # Les commits des leçons n'ont pas besoin de l'identité de la machine.
    for role in ("AUTHOR", "COMMITTER"):
        os.environ.setdefault(f"GIT_{role}_NAME", "Lecture")
        os.environ.setdefault(f"GIT_{role}_EMAIL", "lecture@example.org")
    with tempfile.TemporaryDirectory() as temporaire:
        dossier = choix.garder or Path(temporaire)
        dossier.mkdir(parents=True, exist_ok=True)
        atelier = Atelier(dossier.resolve())
        try:
            if os.environ.get("INSTALLER", "oui") == "oui":
                installer(atelier)
            pages = lecons(choix.parcours)
            if choix.depuis:
                noms = [page.stem for page in pages]
                pages = pages[noms.index(choix.depuis):]
                atelier.dossier = atelier.racine / PROJETS[choix.parcours]
            for page in pages:
                debut = time.monotonic()
                print(f"\n##### {page.stem}", flush=True)
                atelier.lecon(page)
                if page.stem == "premier-programme":
                    atelier.dossier = atelier.racine
                print(f"##### {page.stem} : {time.monotonic() - debut:.0f} s", flush=True)
                if page.stem == choix.jusqu_a:
                    break
        except Echec as echec:
            print(f"ÉCHEC : {echec}", file=sys.stderr)
            return 1
        finally:
            atelier.arreter()
    print("Toutes les commandes des leçons fonctionnent.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
