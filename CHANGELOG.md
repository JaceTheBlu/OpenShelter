# Changelog

Toutes les évolutions notables du projet. Format inspiré de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versionnement sémantique.

Chaque PR ajoute une ligne dans « Non publié », dans la bonne catégorie : Ajouté, Modifié, Corrigé, Supprimé, Données, Format (changement de `schema_version` ou de `save_version`).

## [Non publié]

### Ajouté
- Documentation initiale : CLAUDE.md, vision, architecture, conventions, format des packs, règles de jeu, plan de développement, matrice de parité, qualité, performance, décisions, glossaire, questions ouvertes, prompts de passation.
- Workspace Cargo (`openshelter-core`, `openshelter-cli`, `openshelter-godot`), Rust 1.100.1 figé dans `rust-toolchain.toml`, profil release, `.gitignore`, `.gitattributes`, `LICENSE` provisoire (T0.01).
- `rustfmt.toml`, `clippy.toml` (types et méthodes interdits pour le déterminisme), lints du core, `deny.toml` (licences, sources, avis de sécurité), `tools/check.sh` (T0.02).
- CI GitHub Actions, partie Rust (`.github/workflows/ci.yml`) : formatage, clippy, `cargo deny`, schémas et packs (dès qu'ils existent), tests, documentation, avec cache de compilation (T0.03).
- Types de base du core : `Milli`, `Ms`, `Bp` (opérations saturantes, `scale_bp`, lecture des décimaux depuis le texte), `ContentId`, erreurs `DecimalError` et `IdError`, `constants::TICK` (T0.04).
- `SimRng` : générateur ChaCha8 déterministe, état sérialisable (graine et position), `range`, `roll_bp`, `pick`, `pick_weighted`, valeurs de référence figées (T0.05).
- `openshelter-cli` (clap) avec la sous-commande `forbidden` : recherche des termes interdits de `tools/forbidden_terms.txt` dans le contenu et les noms des fichiers, hors documentation ; étape ajoutée à `tools/check.sh` et à la CI (T0.06).
- Structures `Raw*` du format des packs (`crates/core/src/data/raw.rs`, champs inconnus refusés, décimaux gardés sous forme de texte), sous-commande `openshelter-cli schema` (et `--check`), schémas JSON générés dans `schemas/` (T0.07).
- Chargement des packs (`data::load_packs`) : lecture, tri par dépendances, conversion en définitions (`Milli`, `Ms`, `Bp`, identifiants complétés), validation croisée avec erreurs regroupées (`DataError`), avertissements de traduction, `Registry` immuable ; sous-commande `openshelter-cli validate` ; fixtures `valid_*` et `invalid_*` (une par règle) (T0.08).
- `GameState` (temps, identifiants croissants, stocks, hash FNV-1a de la sérialisation JSON canonique), `Simulation` (`new_game`, `advance` par pas de 100 ms, `apply`, `drain_events`, `state`), `Command` et `SimEvent` sérialisés avec `type` en `snake_case`, `CommandError::code()`, systèmes (`TickContext`, système `time`), utilitaires de test (fonction `test-support`) (T0.09).
- Sous-commande `openshelter-cli simulate` (résumé de l'état après N heures), `tools/make_placeholders.py` (sprites placeholders générés depuis les données du pack, bibliothèque standard Python uniquement), pack de test `test_minimal`, test de déterminisme sur 1 heure (T0.10).
- Projet Godot 4.8 (`godot/`, warnings de typage en erreur), pont GDExtension `SimulationBridge` (godot-rust 0.5.6) avec `load_packs`, `new_game`, `advance`, `apply`, `drain_events`, `get_snapshot`, panics rattrapés à chaque méthode, `tools/build.sh`, `tools/test_godot.sh` (import headless et tests GUT 9.7.1), test de fumée du pont, gdtoolkit 4.8.0 (`requirements-dev.txt`, `gdlintrc`, `gdformatrc`) ; `check.sh` lance les étapes Godot (variable `GODOT`) (T0.11).
- CI complète : compilation du pont en release sur Linux, Windows et macOS (artefacts gardés 7 jours), lint GDScript, import headless du projet et tests GUT avec le Godot de `.godot-version` (T0.12).
- Scène principale (`godot/main.tscn`, `main.gd`) : chargement des packs au lancement, écran d'erreurs de données (`ui/data_error_screen`), sinon partie avancée à chaque frame avec le temps de jeu affiché ; bus de signaux `GameEvents` (autoload) ; textes de l'interface en et fr (`godot/localization/ui.csv`) ; test GUT de la scène (T0.13).

### Données
- Pack `base` de la phase 1 (`packs/base/`) : manifeste et `rules`, 4 ressources, 7 aptitudes, 6 salles et 3 incidents selon `docs/GAME_RULES.md` § 5 et § 6, noms (58 prénoms par liste, 105 noms de famille), localisation fr/en, sprites placeholders (T0.10).

### Modifié
- `openshelter-cli forbidden` ignore aussi `godot/.godot/` (généré) et le texte de licence `godot/addons/gut/fonts/OFL.txt` (T0.11).
- Architecture : simulation en Rust (`openshelter-core`) et affichage en Godot 4 via GDExtension (godot-rust), à la place du tout GDScript. Conventions, qualité, performance, décisions (ADR-001, 008, 010, 011) et phase 0 du plan de dev mis à jour.
