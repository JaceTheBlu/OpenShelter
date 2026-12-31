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
- Modèle de la partie : grille (`Grid`, index des cellules occupées dans le cache non sauvegardé), salles (`Room`), monte-charges (`Elevator`), identifiants `RoomId`, `ElevatorId`, `ResidentId` ; `new_game` place le sas et le premier monte-charge ; requêtes `is_cell_free`, `room_at`, `neighbors` ; validation de la taille minimale de la grille (T1.01).
- Commandes `BuildRoom` et `BuildElevator` (placement, adjacence, coût croissant, déblocage), erreurs `unknown_room_type`, `not_buildable`, `room_locked`, `out_of_grid`, `cell_occupied`, `not_adjacent`, `not_enough_currency`, événements `RoomBuilt` et `ElevatorBuilt`, requêtes `queries::build_cost`, `elevator_cost`, `room_placements`, `elevator_placements`, population maximale atteinte dans l'état (T1.02).
- Fusion automatique des salles adjacentes du même type et du même niveau (jusqu'à 3 modules) après une construction, événement `RoomMerged`, fixture `test_unmergeable` (T1.03).
- Commandes `UpgradeRoom` (coût par module, niveau 3 au plus, sas non améliorable, fusion après amélioration) et `DestroyRoom` (remboursement, refus si résidents, si le type est indestructible ou si l'abri serait coupé en deux), erreurs `unknown_room`, `not_upgradable`, `max_level`, `not_destructible`, `room_not_empty`, `would_disconnect`, événements `RoomUpgraded` et `RoomDestroyed`, requêtes `queries::upgrade_cost` et `destroy_refund` (T1.04).
- Résidents (`Resident` : nom, sexe, niveau, expérience, aptitudes, moral, santé, radiation, salle), génération avec `SimRng` (`systems/resident_factory.rs`), population de départ créée par `new_game` dans le sas, capacité de population en cache (base + dortoirs), requête `queries::effective_aptitude` (T1.05).
- Commande `AssignResident` (affectation dans la limite de la capacité, désaffectation avec `room: null`), erreurs `unknown_resident` et `room_full`, événement `ResidentAssigned`, requête `queries::room_capacity` ; les résidents d'une salle absorbée par une fusion suivent la salle conservée (T1.06).
- Cycle de production (`systems/production.rs`) : durée selon les aptitudes et le moral des résidents, en entiers, progression gardée en proportion quand les résidents changent, pause sans résident, état `ready` et événement `RoomReady` ; commande `Collect` (stock plafonné, piles bonus selon la fortune, expérience), erreur `not_ready`, événements `ProductionCollected` et `StorageFull` ; capacité de stockage en cache (T1.07).
- Consommation de nourriture, d'eau et d'énergie répartie à chaque pas (`systems/consumption.rs`), pénurie d'énergie (salles désactivées par distance au générateur, réactivées au-dessus de 5 %, événements `RoomDisabled` et `RoomEnabled`), plafonnement des stocks (`systems/storage.rs`), premiers tests de propriété (`crates/core/tests/prop_invariants.rs`, dépendance de test `proptest`) (T1.08).
- Moral des résidents (`systems/morale.rs`) : cible selon l'affectation, la meilleure aptitude et les pénuries, évolution d'un point par minute de jeu, facteur de moral utilisé par la production (T1.09).
- Santé et radiation (`systems/health.rs`) : perte de santé pendant la faim, radiation pendant la soif (qui baisse la santé maximale), régénération des résidents affectés, mort à 0 avec l'événement `ResidentDied` et retrait de l'abri (T1.10).
- Commande `Rush` (accélération) : risque selon la chaleur des 10 dernières minutes et la fortune, borné à 5 %…95 %, réussite (salle prête, piles, expérience) ou échec (incident tiré dans la table de la salle), erreurs `not_rushable` et `not_producing`, événements `RushSucceeded` et `RushFailed`, requêtes `queries::rush_heat`, `rush_fail_chance` et `rush_fail_percent` (T1.11).
- Incidents de salle (incendie, rats) : tirage aléatoire après le délai de grâce (un seul d'origine aléatoire à la fois), démarrage à l'échec d'une accélération, extension aux salles voisines, combat une fois par seconde (dégâts selon l'aptitude, expérience à la résolution, morts), production en pause, malus de moral, pas de régénération dans la salle, affectation au-delà de la capacité, destruction et accélération refusées (`incident_in_progress`), événements `IncidentStarted`, `IncidentSpread`, `IncidentResolved`, commande de test `TestStartIncident` (T1.12).
- Pillards : tirage toutes les 30 minutes au-delà de la population minimale, porte du sas avec santé, combat, vol de monnaie dans les salles de production, passage de salle en salle, événements `DoorDestroyed`, `RaidersMoved` et `CurrencyStolen` (T1.13).
- Déblocages par population maximale atteinte (`systems/unlocks.rs`) : événement `RoomUnlocked` annoncé une fois par type, pas pour les salles débloquées au départ, requête `queries::is_room_unlocked` (T1.14).
- Sauvegarde et chargement : `Simulation::to_save` / `from_save`, texte JSON vérifié (version, packs), migrations, méthodes `save` et `load_save` du pont, écriture atomique avec copie de secours côté Godot (`platform/save_storage.gd`) (T1.15).
- Progression hors ligne : `Simulation::catch_up` plafonné à `max_offline_hours`, pas de 60 s, collectes automatiques, sans incident, pillards ni combat, rapport `OfflineReport` (produit, consommé, morts) (T1.16).
- Benchmarks `criterion` sur l'abri de référence (`crates/core/benches/`, fixture `reference_save.json` générée par `tests/reference_save.rs`) : pas, frame, rattrapage de 24 h, chargement des packs, sauvegarde et chargement ; `tools/bench.sh` (échec au-delà du budget PC) et job CI `bench` bloquant ; dépendance de développement `criterion` (ADR-011) (T1.27).

### Données
- `rules.fortune_aptitude` (facultatif) : aptitude de la chance, `"fortune"` dans le pack `base` et `test_minimal` (T1.07).
- Pack `base` de la phase 1 (`packs/base/`) : manifeste et `rules`, 4 ressources, 7 aptitudes, 6 salles et 3 incidents selon `docs/GAME_RULES.md` § 5 et § 6, noms (58 prénoms par liste, 105 noms de famille), localisation fr/en, sprites placeholders (T0.10).

### Supprimé
- `crates/core/tests/offline_budget.rs`, remplacé par le benchmark `bench_offline` (T1.27).
- `rules.raid_steal_per_second` : le vol des pillards est `steal_per_second` de leur incident (T1.13).

### Format
- `save_version` 1 : premier format de sauvegarde (`SaveFile { save_version, packs, rng, state }`) (T1.15).
- `schema_version` 2 : suppression de `rules.raid_steal_per_second` ; tous les packs du dépôt passent à la version 2 (T1.13).

### Modifié
- Rattrapage hors ligne de 24 h sur l'abri de référence environ 5 fois plus rapide (de 95 ms à 18 ms sur PC), résultats identiques : collectes d'un pas grossier groupées, expérience hors ligne donnée à la fin, aptitudes des résidents en `Vec` trié (`AptitudeValues`), identifiants partagés avec le registre, comparaison rapide des `ContentId` (T1.27).
- `openshelter-cli forbidden` ignore aussi `godot/.godot/` (généré) et le texte de licence `godot/addons/gut/fonts/OFL.txt` (T0.11).
- Architecture : simulation en Rust (`openshelter-core`) et affichage en Godot 4 via GDExtension (godot-rust), à la place du tout GDScript. Conventions, qualité, performance, décisions (ADR-001, 008, 010, 011) et phase 0 du plan de dev mis à jour.
