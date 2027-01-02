# OpenShelter

Moteur open source et moddable de jeu de gestion d'abri souterrain, en vue en coupe.

- **Objectif de la version 1.0 :** parité de gameplay avec Fallout Shelter, avec un contenu 100 % original.
- **Ensuite :** API de modding complète, puis un pack de base « Europe 1987 » (survie après une guerre nucléaire).
- **Technologie :** simulation en Rust (sans moteur, testable seule), affichage en Godot 4 via GDExtension (godot-rust), contenu en JSON.

## Pour commencer

| Vous êtes… | Lisez |
|---|---|
| Un agent IA | `CLAUDE.md` (obligatoire, en premier) |
| Un contributeur | `CLAUDE.md`, puis `docs/CONVENTIONS.md` et `docs/ROADMAP.md` |
| Un curieux | `docs/VISION.md` |

## Construire le jeu pour ordinateur

Il faut la version de Godot de `.godot-version` avec ses modèles d'export, et la variable `GODOT` si l'exécutable n'est pas dans le `PATH` sous le nom `godot`.

- **Linux (x86_64) :** `./tools/export_desktop.sh linux`. Le jeu est écrit dans `build/linux/` (exécutable, `.pck` et bibliothèque du pont : les trois sont à distribuer ensemble), puis démarré sans affichage pour vérifier qu'il charge ses packs.
- **Windows (x86_64), depuis Windows** (Git Bash, outils de compilation C++ de Visual Studio) : `./tools/export_desktop.sh windows`.
- **Windows depuis Linux :** il faut en plus la cible Rust `x86_64-pc-windows-gnu` (`rustup target add x86_64-pc-windows-gnu`), MinGW-w64 (paquet `gcc-mingw-w64-x86-64` sous Debian et Ubuntu) et le modèle d'export `windows_release_x86_64.exe` ; même commande. Le jeu produit n'est pas démarré. Le script dit ce qui manque et n'installe rien. Cette voie n'a pas encore été essayée.

Les exports ne sont pas signés.

## Modding

Ajouter une salle, une ressource, un objet ou une quête se fait avec des fichiers JSON et des images, sans toucher au code : voir le [guide du modding](docs/MODDING.md) ([in English](docs/MODDING.en.md)) et les exemples de `examples/mods/`.

## Documentation

| Document | Contenu |
|---|---|
| `CLAUDE.md` | Règles de travail, déroulé d'une tâche, commandes, état actuel |
| `docs/VISION.md` | Vision, périmètre, règles de propriété intellectuelle |
| `docs/ARCHITECTURE.md` | Structure du code, séparation moteur/affichage, simulation |
| `docs/CONVENTIONS.md` | Style de code, nommage, commits, branches |
| `docs/MODDING.md` | Guide du modding (traduit dans `docs/MODDING.en.md`) |
| `docs/DATA_FORMAT.md` | Format des packs JSON |
| `docs/GAME_RULES.md` | Règles de jeu et formules (nos valeurs) |
| `docs/ROADMAP.md` | Plan de développement découpé en tâches |
| `docs/PARITY.md` | Matrice de parité avec Fallout Shelter |
| `docs/QUALITY.md` | Tests, CI, revue, définition de « terminé » |
| `docs/PERFORMANCE.md` | Budgets de performance et règles d'optimisation |
| `docs/DECISIONS.md` | Décisions techniques (ADR) |
| `docs/GLOSSARY.md` | Vocabulaire FR / identifiants EN |
| `docs/QUESTIONS.md` | Questions ouvertes sur les règles |
| `docs/AGENT_PROMPT.md` | Prompts prêts à copier pour confier une tâche à un agent IA |

## Licences

Licences libres à copyleft (`docs/DECISIONS.md`, ADR-005) :
- code : GPL-3.0-or-later (`LICENSE`) ;
- contenu du pack de base : CC-BY-SA 4.0 (`packs/base/LICENSE`) ;
- assets : leur propre licence, listée dans `CREDITS.md` ;
- composants tiers : `THIRD_PARTY_NOTICES.md`.

OpenShelter n'est ni affilié à, ni approuvé par Bethesda Softworks. Fallout Shelter est une marque de ses propriétaires.
