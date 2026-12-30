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

## Documentation

| Document | Contenu |
|---|---|
| `CLAUDE.md` | Règles de travail, déroulé d'une tâche, commandes, état actuel |
| `docs/VISION.md` | Vision, périmètre, règles de propriété intellectuelle |
| `docs/ARCHITECTURE.md` | Structure du code, séparation moteur/affichage, simulation |
| `docs/CONVENTIONS.md` | Style de code, nommage, commits, branches |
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

Provisoire, à confirmer (voir `docs/DECISIONS.md`, ADR-005) :
- code : GPL-3.0-or-later ;
- contenu du pack de base : CC-BY-SA 4.0.

OpenShelter n'est ni affilié à, ni approuvé par Bethesda Softworks. Fallout Shelter est une marque de ses propriétaires.
