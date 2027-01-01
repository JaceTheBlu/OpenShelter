#!/usr/bin/env python3
"""Third-party notices (docs/ROADMAP.md R.11), from what the build really uses.

Writes THIRD_PARTY_NOTICES.md (everything) and godot/legal/notices.txt (what the Credits
screen shows beside what the engine says about itself).

Sources: `cargo metadata` and the licence files of the crates in the Cargo
registry, the running Godot ($GODOT, else `godot`), tools/licenses/ for the licences whose
crates ship no file. Nothing is downloaded beyond what cargo needs to build. Run after a change of Cargo.lock or of Godot.

Usage: tools/make_notices.py [--check]  (--check: fails if the files are not up to date,
without the part written by Godot)
"""

import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARKDOWN = ROOT / "THIRD_PARTY_NOTICES.md"
IN_GAME = ROOT / "godot" / "legal" / "notices.txt"
# The crate compiled into the game; its normal dependencies are shipped.
SHIPPED_ROOT = "openshelter-godot"
# Of the licences a crate offers, the first of this list is the one used.
PREFERRED = ("MIT", "Apache-2.0", "MPL-2.0")
ENGINE_MARK = "## Composants du moteur Godot"


def metadata():
    out = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return json.loads(out)


def closure(nodes, start):
    """The packages reached from `start` by normal dependencies."""
    seen = set()
    todo = [start]
    while todo:
        package = todo.pop()
        if package not in seen:
            seen.add(package)
            for dep in nodes[package]["deps"]:
                if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                    todo.append(dep["pkg"])
    return seen


def crates():
    """Third-party crates as (shipped, others), each sorted by name and version."""
    data = metadata()
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    root = next(i for i, p in packages.items() if p["name"] == SHIPPED_ROOT)
    shipped = closure(nodes, root)
    split = ([], [])
    for ident, package in packages.items():
        if package["source"] is not None:
            split[0 if ident in shipped else 1].append(package)
    for group in split:
        group.sort(key=lambda p: (p["name"], p["version"]))
    return split


def licence_files(package):
    """(licence identifier, text) of the texts that apply to a shipped crate."""
    folder = Path(package["manifest_path"]).parent
    files = {
        path.name.upper(): path
        for path in sorted(folder.iterdir())
        if path.is_file() and path.name.upper().startswith(("LICEN", "COPYRIGHT", "NOTICE", "UNLIC"))
    }
    expression = package["license"]
    # "A OR B" offers a choice; "(A OR B) AND C" also requires C.
    required = re.findall(r"AND\s+([A-Za-z0-9.-]+)", expression)
    offered = re.split(r"\s+OR\s+|/", re.split(r"\s+AND\s+", expression)[0].strip("() "))
    chosen = next((name for name in PREFERRED if name in offered), offered[0])
    texts = []
    for identifier in [chosen, *required]:
        marks = {
            "MIT": ("LICENSE-MIT", "LICENSE"),
            "Apache-2.0": ("LICENSE-APACHE", "LICENSE"),
            "Unicode-3.0": ("LICENSE-UNICODE",),
        }.get(identifier, ("LICENSE",))
        path = next((files[name] for name in marks if name in files), None)
        if path is None:
            path = ROOT / "tools" / "licenses" / f"{identifier}.txt"
        if not path.is_file():
            sys.exit(f"no text of {identifier} for {package['name']}: add tools/licenses/{identifier}.txt")
        texts.append((identifier, path.read_text(encoding="utf-8", errors="replace").strip()))
    return texts


def grouped_texts(shipped):
    """Each different text once, with the crates it applies to."""
    groups = {}
    for package in shipped:
        for identifier, text in licence_files(package):
            key = " ".join(text.split())
            group = groups.setdefault(key, (identifier, text, []))
            group[2].append(f"{package['name']} {package['version']}")
    return sorted(groups.values(), key=lambda group: (group[0], group[2]))


def crate_line(package):
    source = package.get("repository") or f"https://crates.io/crates/{package['name']}"
    return f"{package['name']} {package['version']} | {package['license']} | {source}"


def game_part(shipped):
    """The notices of what the game ships besides the engine, as plain text."""
    lines = ["RUST LIBRARIES", ""]
    lines += [crate_line(package) for package in shipped]
    lines += [
        "",
        "The godot* libraries (godot-rust, MPL 2.0) are used unmodified; their source code is at",
        "https://github.com/godot-rust/gdext. Where a library offers several licences, the game",
        "uses the one whose text follows.",
        "",
        "The Rust standard library (MIT or Apache 2.0, https://github.com/rust-lang/rust) is",
        "linked into the game.",
        "",
        "ANDROID",
        "",
        "The Android package also holds the libraries of the Godot export template: AndroidX",
        "(fragment, core-splashscreen, documentfile and their dependencies) and the Kotlin standard",
        "library, under the Apache License 2.0 (https://www.apache.org/licenses/LICENSE-2.0).",
        "",
        "LICENCE TEXTS OF THE RUST LIBRARIES",
    ]
    for identifier, text, names in grouped_texts(shipped):
        lines += ["", f"--- {identifier}: {', '.join(names)}", "", text]
    # The GPL asks that who gets the game gets its licence: the Credits screen shows it.
    lines += ["", "LICENCE OF OPENSHELTER (GPL-3.0-or-later)", ""]
    lines.append((ROOT / "LICENSE").read_text(encoding="utf-8").rstrip())
    return "\n".join(line.rstrip() for line in "\n".join(lines).split("\n")) + "\n"


def engine_part():
    """What the running Godot says about its components, in Markdown."""
    godot = os.environ.get("GODOT", "godot")
    with tempfile.TemporaryDirectory() as folder:
        out = Path(folder) / "engine.json"
        subprocess.run(
            [godot, "--headless", "--path", str(ROOT / "godot"), "--script",
             str(ROOT / "tools" / "dump_engine_licenses.gd"), "--", str(out)],
            check=True,
            capture_output=True,
        )
        data = json.loads(out.read_text(encoding="utf-8"))
    lines = [ENGINE_MARK, "", f"D'après Godot {data['version']}.", "", "```text", data["license"].strip(), "```", ""]
    lines += ["| Composant | Licences | Droits d'auteur |", "|---|---|---|"]
    for component in data["components"]:
        licences = sorted({part["license"] for part in component["parts"]})
        holders = [holder for part in component["parts"] for holder in part["copyright"]]
        lines.append(f"| {component['name']} | {', '.join(licences)} | {'; '.join(holders)} |".replace("\n", " "))
    lines.append("")
    for name, text in sorted(data["texts"].items()):
        lines += [f"### Licence du moteur : {name}", "", "```text", text.strip(), "```", ""]
    return "\n".join(line.rstrip() for line in "\n".join(lines).split("\n"))


def markdown(shipped, others):
    lines = [
        "# Mentions des composants tiers",
        "",
        "Fichier généré par `tools/make_notices.py` : ne pas le modifier à la main.",
        "",
        "Ces mentions portent sur les composants des autres. Le code du projet est sous GPL-3.0-or-later (`LICENSE`), le contenu du pack de base sous CC-BY-SA 4.0 (`packs/base/LICENSE`).",
        "",
        "Les images, sons et musiques du jeu sont des créations du projet (CC0 1.0, `CREDITS.md`), produites par `tools/art.py`, `tools/make_placeholders.py` et `tools/make_sounds.py` avec Python et sa bibliothèque standard seule : aucun échantillon ni dessin tiers. La police est celle du moteur (voir ses composants).",
        "",
        "## Livré avec le jeu",
        "",
        "```text",
        game_part(shipped).rstrip(),
        "```",
        "",
        "## Construction, tests et outils (non livrés)",
        "",
        "| Composant | Licence | Usage |",
        "|---|---|---|",
        "| GUT 9.7.1 (`godot/addons/gut/`) | MIT (`godot/addons/gut/LICENSE.md`) | tests Godot, exclu des exports |",
        "| Polices de GUT : Anonymous Pro, Courier Prime, Lobster Two | OFL 1.1 (`godot/addons/gut/fonts/OFL.txt`) | idem |",
        "| Python 3 et sa bibliothèque standard | PSF | génération des images et des sons |",
    ]
    for package in others:
        lines.append(f"| {package['name']} {package['version']} | {package['license']} | compilation, tests ou `openshelter-cli` |")
    return "\n".join(lines) + "\n\n"


def main():
    check = sys.argv[1:] == ["--check"]
    if sys.argv[1:] and not check:
        sys.exit("usage: tools/make_notices.py [--check]")
    shipped, others = crates()
    head = markdown(shipped, others)
    in_game = game_part(shipped)
    if check:
        written = MARKDOWN.read_text(encoding="utf-8") if MARKDOWN.is_file() else ""
        game = IN_GAME.read_text(encoding="utf-8") if IN_GAME.is_file() else ""
        if not written.startswith(head + ENGINE_MARK) or game != in_game:
            sys.exit("third-party notices are not up to date: run tools/make_notices.py")
        print("Third-party notices are up to date.")
        return
    MARKDOWN.write_text(head + engine_part().rstrip() + "\n", encoding="utf-8")
    IN_GAME.parent.mkdir(exist_ok=True)
    IN_GAME.write_text(in_game, encoding="utf-8")
    print(f"{MARKDOWN.name} and {IN_GAME.relative_to(ROOT)} written.")


if __name__ == "__main__":
    main()
