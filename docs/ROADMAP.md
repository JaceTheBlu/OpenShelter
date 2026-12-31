# Plan de développement

## Comment utiliser ce document

- Chaque tâche a un identifiant `T<phase>.<numéro>`, des dépendances, les fichiers concernés et des **critères d'acceptation** vérifiables.
- Une tâche ne démarre que si toutes ses dépendances sont `done`.
- Statuts : `todo`, `in_progress`, `done`, `blocked` (avec la raison).
- Les tâches marquées **[CONCEPTION]** demandent un humain ou un modèle de conception expérimenté : elles écrivent la spécification, pas le code. Les autres sont des tâches d'implémentation, faites pour un agent qui suit `CLAUDE.md` à la lettre.
- Une tâche trop grosse (plus de 400 lignes de code hors tests et données) est découpée en `T1.06a`, `T1.06b`…, et le découpage est noté ici.
- Quand une tâche est terminée : statut `done`, et mise à jour de `CLAUDE.md` § 9.

Critères communs à **toutes** les tâches d'implémentation, non répétés ensuite (voir `docs/QUALITY.md`, définition de « terminé ») :
`./tools/check.sh` passe ; nouveaux tests présents et verts ; zéro warning clippy ; documentation mise à jour selon `CLAUDE.md` § 6 ; aucun mot interdit.

---

## Phase 0 — Fondations

Objectif : un dépôt où l'on peut écrire du Rust testé, charger un pack, faire tourner une simulation vide et l'afficher dans Godot.

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T0.01 | Initialiser le workspace Cargo | — | done |
| T0.02 | Lints, formatage, `cargo-deny` | T0.01 | done |
| T0.03 | CI GitHub Actions (partie Rust) | T0.02 | done |
| T0.04 | Types de base : unités, identifiants, erreurs, constantes | T0.02 | done |
| T0.05 | `SimRng` déterministe | T0.04 | done |
| T0.06 | CLI : squelette et termes interdits | T0.03 | done |
| T0.07 | Format des packs : structures `Raw*` et génération des schémas | T0.04 | done |
| T0.08 | Chargement, conversion, validation, `Registry` | T0.07 | done |
| T0.09 | `GameState`, `Simulation` vide, boucle de pas, `Command`, `SimEvent` | T0.05, T0.08 | done |
| T0.10 | Pack `base` minimal, pack de test, test de déterminisme | T0.09 | done |
| T0.11 | Projet Godot et pont GDExtension | T0.09 | done |
| T0.12 | CI complète (pont multi-plateforme, Godot, GUT) | T0.11, T0.06 | done |
| T0.13 | Scène principale, écran d'erreurs de données | T0.11, T0.10 | done |

### T0.01 — Workspace Cargo
- **Fichiers :** `Cargo.toml` (workspace, `resolver = "2"`, `[workspace.package]`, `[workspace.lints]`, profils), `rust-toolchain.toml`, `crates/core`, `crates/cli`, `crates/godot` (squelettes vides qui compilent), `.gitignore` (`target/`, `godot/.godot/`), `.gitattributes`, `LICENSE` (placeholder selon ADR-005).
- **Acceptation :**
  - `cargo build --workspace` et `cargo test --workspace` passent.
  - `rust-toolchain.toml` fixe une version stable exacte (ex. `1.xx.0`), avec `rustfmt` et `clippy` ; ADR-001 mis à jour avec cette version.
  - Profil release conforme à `docs/PERFORMANCE.md` § 4.8.
  - `crates/core` ne dépend d'aucun autre crate du workspace ; `crates/cli` et `crates/godot` dépendent de `core`.

### T0.02 — Lints et outils
- **Fichiers :** `rustfmt.toml`, `clippy.toml`, attributs en tête de `crates/core/src/lib.rs` (`docs/CONVENTIONS.md` § 3.1), `deny.toml`, `tools/check.sh` (partie Rust).
- **Acceptation :**
  - Un test de compilation négatif montre que `HashMap` et `rand::thread_rng` dans le core font échouer clippy (vérifié une fois à la main, procédure notée dans la PR).
  - `cargo deny check` passe et refuse les licences hors liste.
  - `./tools/check.sh` exécute `fmt --check`, clippy, tests, deny.

### T0.03 — CI Rust
- **Fichiers :** `.github/workflows/ci.yml`.
- **Acceptation :** à chaque push et PR, sur Ubuntu : étapes 1 à 8 de `docs/QUALITY.md` § 3 (celles qui existent) ; cache de compilation ; durée < 10 min.

### T0.04 — Types de base
- **Fichiers :** `crates/core/src/units.rs`, `ids.rs`, `error.rs`, `constants.rs` + tests.
- **Acceptation :**
  - `Milli`, `Ms`, `Bp` avec `serde`, `Ord`, `Copy`, les opérations listées dans `docs/CONVENTIONS.md` § 3.3, toutes saturantes ou vérifiées.
  - `Milli::scale_bp(Bp)` et `Ms::scale_bp(Bp)` arrondis selon `docs/GAME_RULES.md` § 0, avec tests sur des valeurs calculées à la main.
  - Parseur décimal depuis le texte : `"0.15"` → `Bp(1500)`, `"2.5"` → `Milli(2500)`, refus de `"0.12345"` pour un `Bp`, refus des nombres négatifs là où ils n'ont pas de sens ; tests de chaque cas.
  - `ContentId` : parse `pack:thing`, complète un identifiant sans préfixe, refuse les formats invalides.
  - `constants::TICK == Ms(100)`.

### T0.05 — `SimRng`
- **Fichiers :** `crates/core/src/rng.rs` + tests.
- **Acceptation :** méthodes de `docs/ARCHITECTURE.md` § 3.6 ; sérialisation de l'état (graine + position du flux) ; deux instances avec la même graine produisent les mêmes 10 000 tirages ; après désérialisation, la suite reprend à l'identique ; `pick_weighted` respecte les poids sur 100 000 tirages (écart < 1 %) ; `roll_bp(Bp(0))` toujours faux, `roll_bp(Bp(10_000))` toujours vrai. Une valeur de référence figée (les 5 premiers tirages de la graine 42) détecte tout changement de l'algorithme.

### T0.06 — CLI et termes interdits
- **Fichiers :** `crates/cli/src/main.rs` (sous-commandes avec `clap`), `crates/cli/src/forbidden.rs`, `tools/forbidden_terms.txt` + tests.
- **Acceptation :** `openshelter-cli forbidden` cherche (insensible à la casse, mot entier quand pertinent) chaque terme de `CLAUDE.md` § 2 dans tout le dépôt sauf `CLAUDE.md`, `README.md`, `docs/`, `tools/forbidden_terms.txt`, `target/` et `.git/` : code, données, schémas, tests, noms de fichiers, textes de localisation. Code de sortie non nul et liste `fichier:ligne` si un terme est trouvé. Un test l'exerce sur un dossier temporaire. Étape ajoutée à `check.sh` et à la CI.

### T0.07 — Structures `Raw*` et schémas
- **Fichiers :** `crates/core/src/data/raw.rs`, `crates/cli/src/schema.rs`, `schemas/*.schema.json` (générés).
- **Acceptation :** une structure par type de fichier de `docs/DATA_FORMAT.md` (pack, ressources, aptitudes, salle, incident, noms, localisation), `deny_unknown_fields`, `schemars::JsonSchema` ; `openshelter-cli schema` écrit les schémas ; `openshelter-cli schema --check` échoue si un schéma n'est pas à jour ; les exemples complets de `docs/DATA_FORMAT.md` se désérialisent (un test par exemple).

### T0.08 — Chargement des packs
- **Fichiers :** `crates/core/src/data/loader.rs`, `defs.rs`, `validate.rs`, `registry.rs`, `crates/cli/src/validate.rs` + tests et fixtures (`crates/core/tests/fixtures/packs/valid_*`, `invalid_*`).
- **Acceptation :**
  - Chargement d'un dossier de packs, tri par dépendances (cycle = erreur), conversion `Raw*` → `*Def` (unités → `Milli`, secondes → `Ms`, fractions → `Bp`), résolution des identifiants sans préfixe.
  - Toutes les règles de validation de `docs/DATA_FORMAT.md`, une fixture invalide et un test par règle.
  - Erreurs regroupées (`Vec<DataError>` avec fichier, chemin du champ, message), sans arrêt au premier problème.
  - `Registry` immuable : `room(&ContentId) -> Option<&RoomDef>`, `rooms()` en ordre stable, etc.
  - `openshelter-cli validate <dossier>` affiche les erreurs et renvoie un code non nul s'il y en a.

### T0.09 — État et simulation
- **Fichiers :** `crates/core/src/state.rs`, `simulation.rs`, `commands/mod.rs`, `events.rs`, `systems/mod.rs` (`TickContext`, ordre des systèmes), `systems/time.rs`, `test_support.rs` + tests.
- **Acceptation :** API de `docs/ARCHITECTURE.md` § 3.1 ; `advance(Ms(250))` exécute 2 pas et garde 50 ms ; `GameState::next_id()` croissant ; une commande invalide ne modifie pas l'état (test qui compare le hash avant et après) ; `GameState::hash()` stable (hash d'une sérialisation JSON canonique) ; `Command` et `SimEvent` sérialisables avec `type` en `snake_case`.

### T0.10 — Packs de départ et déterminisme
- **Fichiers :** `packs/base/` (manifeste, ressources, aptitudes, salles et incidents de la phase 1 selon `docs/GAME_RULES.md` § 5 et § 6, noms, localisation fr/en), `tools/make_placeholders.py` + sprites placeholders, `crates/core/tests/fixtures/packs/test_minimal/`, `crates/core/tests/determinism.rs`.
- **Acceptation :**
  - Les deux packs passent `openshelter-cli validate`.
  - Sprites placeholders : rectangles de couleur unie avec le nom, générés par script, listés dans `CREDITS.md` (CC0, contributeurs OpenShelter).
  - Test de déterminisme : deux simulations avec la même graine, le même pack et la même liste de commandes horodatées ont le même hash après 1 heure simulée. Ce test est enrichi à chaque phase.
  - `openshelter-cli simulate --hours 1 --seed 42` affiche un résumé de l'état.

### T0.11 — Projet Godot et pont
- **Fichiers :** `godot/project.godot`, `.godot-version`, `godot/openshelter.gdextension`, `crates/godot/src/{lib.rs, bridge.rs, convert.rs}`, `tools/build.sh`, `godot/addons/gut/` (version figée), `tools/test_godot.sh`, `godot/tests/test_bridge_smoke.gd`, `gdlintrc`, `requirements-dev.txt` (gdtoolkit).
- **Réalisé :** en plus, `crates/godot/src/session.rs` (partie du pont sans type Godot, testable par `cargo test`) et `gdformatrc` (exclusion des addons).
- **Acceptation :**
  - Version de Godot et version exacte du crate `godot` figées et notées dans ADR-001 et ADR-010.
  - Warnings GDScript `untyped_declaration`, `inferred_declaration`, `unsafe_*` réglés sur Error.
  - `SimulationBridge` expose `load_packs`, `new_game`, `advance`, `apply`, `drain_events`, `get_snapshot` (les autres méthodes de `docs/ARCHITECTURE.md` § 6 arrivent avec leurs tâches).
  - Chaque méthode exposée attrape les panics (`std::panic::catch_unwind`) et renvoie une erreur ; un test Rust le vérifie avec une commande mal formée.
  - Test GUT : charger le pack de test, créer une partie, avancer de 1 s, recevoir au moins l'instantané attendu.

### T0.12 — CI complète
- **Acceptation :** étapes 9 à 11 de `docs/QUALITY.md` § 3 ; le pont est compilé sur Linux, Windows et macOS ; Godot headless installé à la version de `.godot-version` ; artefacts de build conservés 7 jours.
- **Réalisé :** trois jobs enchaînés dans `.github/workflows/ci.yml` : `rust` (étapes 1 à 8), `bridge` (étape 9, matrice Linux, Windows, macOS, bibliothèque `release` gardée 7 jours), `godot` (étapes 10 et 11 sur Linux : gdtoolkit de `requirements-dev.txt`, build officiel de Godot téléchargé depuis les releases GitHub, empreinte SHA-512 vérifiée, mis en cache). Seule la syntaxe YAML a été validée hors GitHub.

### T0.13 — Scène principale
- **Fichiers :** `godot/main.tscn`, `godot/main.gd`, `godot/game_events.gd` (autoload), `godot/ui/data_error_screen.tscn/.gd`.
- **Acceptation :** au lancement, chargement des packs ; en cas d'erreur, écran listant les erreurs ; sinon, une scène vide qui appelle `advance()` à chaque frame et affiche le temps de jeu écoulé.
- **Réalisé :** en plus, `godot/localization/ui.csv` (textes de l'interface en et fr) et le test GUT `godot/tests/test_main_scene.gd`.

---

## Phase 1 — Le cœur

Objectif : un jeu jouable. On construit, on affecte des résidents, on produit, on gère les pénuries et les incidents, on sauvegarde.

Chemins : les systèmes sont dans `crates/core/src/systems/<nom>.rs`, les commandes dans `crates/core/src/commands/<nom>.rs`, le modèle dans `crates/core/src/model/`, l'interface dans `godot/`.

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T1.01 | Modèle de la grille et des salles | T0.09 | done |
| T1.02 | Construire une salle et un monte-charge | T1.01, T0.10 | done |
| T1.03 | Fusion des salles | T1.02 | done |
| T1.04 | Améliorer et détruire une salle | T1.03 | done |
| T1.05 | Modèle des résidents et génération | T0.09, T0.10 | done |
| T1.06 | Affectation des résidents | T1.02, T1.05 | done |
| T1.07 | Cycle de production et collecte | T1.06 | done |
| T1.08 | Consommation, stockage, pénuries + premiers tests de propriété | T1.07 | done |
| T1.09 | Moral | T1.08 | done |
| T1.10 | Santé, radiation, mort (sans réanimation) | T1.08 | done |
| T1.11 | Accélération de production | T1.07 | done |
| T1.12 | Incidents de salle (feu, rats) | T1.10, T1.11 | done |
| T1.13 | Pillards | T1.12 | done |
| T1.14 | Déblocages par population | T1.02 | done |
| T1.15 | Sauvegarde et chargement | T1.13, T1.14 | done |
| T1.16 | Progression hors ligne | T1.15 | done |
| T1.17 | Pont : méthodes complètes et instantané incrémental | T1.16, T0.11 | done |
| T1.17b | Requêtes manquantes pour l'interface | T1.17 | done |
| T1.18 | Vue de l'abri (rendu des salles) | T1.17b, T0.13 | done |
| T1.19 | Caméra (déplacement, zoom) | T1.18 | done |
| T1.20 | Rendu et déplacement des résidents | T1.18 | done |
| T1.21 | Barre de ressources | T1.18 | done |
| T1.22 | Menu de construction | T1.18 | done |
| T1.23 | Panneau de salle (infos, améliorer, accélérer, détruire) | T1.22 | done |
| T1.24 | Glisser-déposer des résidents et liste des résidents | T1.20 | done |
| T1.25 | Affichage des incidents et notifications | T1.20 | done |
| T1.26 | Écran de rapport hors ligne, sauvegarde auto, menu pause | T1.21 | done |
| T1.27 | Benchmarks de la phase 1 | T1.16 | done |
| T1.28 | Build Android | T1.17 | blocked |
| T1.29 | Playtest et équilibrage de la phase 1 [CONCEPTION] | T1.26 | todo |
| T1.30 | Aptitudes compatibles visibles (retour de playtest) | T1.24 | done |
| T1.31 | Réaffecter depuis la liste des résidents (retour de playtest) | T1.30 | done |
| T1.32 | Échange par glisser-déposer (retour de playtest) | T1.31 | done |
| T1.33 | Menu de construction séparé (retour de playtest) | T1.22 | done |
| T1.34 | Clic sur une salle : zoom et infos (retour de playtest) | T1.23 | done |

### T1.01 — Grille et salles
- **Fichiers :** `model/grid.rs`, `model/room.rs`, `model/elevator.rs` + tests.
- **Acceptation :** grille de `grid_columns × grid_floors` ; occupation des cellules (index par cellule) ; `Room` (id, def, étage, colonne de départ, modules, niveau, état, résidents) ; sas et premier monte-charge créés par `new_game` ; requêtes `is_cell_free`, `room_at(column, floor)`, `neighbors(room)`.

### T1.02 — Construire
- **Fichiers :** `commands/build_room.rs`, `commands/build_elevator.rs`, `queries.rs` (emplacements valides, coût) + tests.
- **Acceptation :** toutes les règles de `GAME_RULES.md` § 1.2 et le coût § 1.4 ; une variante de `CommandError` par cause (`CellOccupied`, `NotAdjacent`, `NotEnoughCurrency`, `RoomLocked`, `OutOfGrid`) ; événements `RoomBuilt`, `ElevatorBuilt` ; requête « emplacements valides » pour l'UI.

### T1.03 — Fusion
- **Acceptation :** règles de § 1.3, y compris la fusion déclenchée par une amélioration ; tests pour 1+1, 2+1, 1+1+1 (salle construite au milieu), refus au-delà de 3 modules, refus si `mergeable: false`, refus si niveaux différents ; les résidents sont conservés ; événement `RoomMerged`.
- **Note :** la commande d'amélioration arrive en T1.04 ; T1.03 teste la fusion après un changement de niveau en modifiant l'état directement, T1.04 ajoute le test de bout en bout.

### T1.04 — Améliorer et détruire
- **Acceptation :** coût par module (§ 1.4) ; niveau max 3 ; destruction avec remboursement, refusée si résidents, incident ou si elle coupe l'abri en deux (parcours en largeur, test dédié).
- **Note :** les incidents n'existent qu'à partir de T1.12 : le refus « incident en cours » (avec sa variante de `CommandError` et son test) est ajouté par T1.12.

### T1.05 — Résidents
- **Fichiers :** `model/resident.rs`, `systems/resident_factory.rs` + tests.
- **Acceptation :** génération selon § 3.2 avec `SimRng` ; population de départ ; capacité de population (base + dortoirs, en cache) ; `effective_aptitude(id)` (base + bonus, bornée).

### T1.06 — Affectation
- **Fichiers :** `commands/assign_resident.rs` + tests.
- **Acceptation :** capacité respectée (sauf incident en cours, § 6.2) ; désaffectation (`room: None`) ; événement `ResidentAssigned`.
- **Note :** l'exception « incident en cours » est reportée à T1.12 (les incidents n'existent pas encore).

### T1.07 — Production
- **Fichiers :** `systems/production.rs`, `commands/collect.rs` + tests.
- **Acceptation :** formule § 4.1 en arithmétique entière (§ 0), test avec valeurs calculées à la main ; état `Ready` ; collecte § 4.3 (stock, piles bonus, XP) ; progression conservée en proportion quand les résidents changent.

- **Réalisé :** états `idle`, `producing { elapsed, cycle }`, `ready` ; commande `Collect` (erreur `not_ready`), événements `RoomReady`, `ProductionCollected`, `StorageFull` ; capacité de stockage en cache (base + entrepôts), utilisée par la collecte ; facteur de moral (`Resident::morale_factor`) déjà utilisé par la formule du cycle ; nouveau champ facultatif `rules.fortune_aptitude` (Q-011).

### T1.08 — Consommation et pénuries
- **Fichiers :** `systems/consumption.rs`, `systems/storage.rs`, `crates/core/tests/prop_invariants.rs` + tests.
- **Acceptation :** § 2.2 à 2.4 ; ordre de désactivation par distance au générateur (abri de test à 3 étages) ; réactivation au-dessus de 5 % ; test de propriété : sur 256 suites aléatoires de 200 commandes et 1 h de jeu, aucun stock négatif ni au-dessus de la capacité, aucun panic.

- **Réalisé :** systèmes `consumption` et `storage`, champ `Room::powered`, distance au générateur en cache, événements `RoomDisabled` et `RoomEnabled`, `crates/core/tests/prop_invariants.rs` (`proptest`, sans les fonctions `fork` et `timeout`) ; détails de la pénurie dans Q-012.
- **Note :** la perte de santé (nourriture à 0) et la radiation (eau à 0) de § 2.4 demandent la santé des résidents : elles sont faites en T1.10.

### T1.09 — Moral
- **Acceptation :** cible § 3.4, évolution de 1 point par minute vers la cible ; facteur de moral en `Bp` utilisé par la production.

- **Réalisé :** `systems/morale.rs` (une fois par minute, `constants::MORALE_PERIOD`) ; le facteur de moral existe depuis T1.07.
- **Note :** le malus « incident en cours dans l'abri » (− 10) est ajouté par T1.12, avec les incidents.

### T1.10 — Santé et radiation
- **Acceptation :** § 3.5 ; dégâts de faim, radiation de déshydratation, régénération ; mort à 0 avec événement et retrait de l'abri.

- **Réalisé :** `systems/health.rs` (une fois par seconde, `constants::HEALTH_PERIOD`), faim et soif de § 2.4 comprises, événement `ResidentDied` ; régénération pendant la faim : voir Q-013.
- **Note :** l'arrêt de la régénération dans une salle en incident est ajouté par T1.12.

### T1.11 — Accélération
- **Fichiers :** `commands/rush.rs` + tests.
- **Acceptation :** formule § 4.4 en `Bp` ; chaleur sur 10 minutes glissantes ; réussite et échec ; requête `rush_fail_chance(room) -> Bp` pour l'UI.

- **Réalisé :** commande `Rush` (erreurs `not_rushable`, `not_producing`), événements `RushSucceeded` et `RushFailed`, `Room::rushes` (chaleur), requêtes `rush_heat`, `rush_fail_chance`, `rush_fail_percent` ; détails dans Q-014.
- **Note :** un échec annonce l'incident tiré (`RushFailed`) ; le démarrage de cet incident dans la salle, et le refus d'accélérer pendant un incident, sont ajoutés par T1.12.

### T1.12 — Incidents de salle
- **Fichiers :** `systems/incidents.rs`, `systems/combat.rs`, `model/incident.rs` + tests.
- **Acceptation :** § 6.1 et 6.2 pour `kind: room` ; extension aux salles adjacentes ; délai de grâce ; un seul incident aléatoire à la fois ; XP à la résolution ; destruction refusée pendant un incident (reporté de T1.04) ; affectation au-delà de la capacité pendant un incident (reporté de T1.06) ; incident démarré par l'échec d'une accélération et accélération refusée pendant un incident (reporté de T1.11) ; malus de moral et arrêt de la régénération pendant un incident (reportés de T1.09 et T1.10).

- **Réalisé :** `model/incident.rs` (`Incident`, `IncidentOrigin`), `GameState::incidents` (un par salle), systèmes `incidents` (tirage aléatoire, extension) et `combat` (une fois par seconde), erreur `incident_in_progress` (destruction et accélération), événements `IncidentStarted`, `IncidentSpread`, `IncidentResolved` ; commande de test `TestStartIncident` ; choix non spécifiés dans Q-015.

### T1.13 — Pillards
- **Acceptation :** § 6.3 ; porte avec santé ; déplacement de salle en salle ; vol de piles ; tests d'un raid repoussé et d'un raid non repoussé.
- **Réalisé :** `systems/raids.rs` (tirage, porte, vol, déplacement), `model::Raid`, origine `raid`, événements `DoorDestroyed`, `RaidersMoved`, `CurrencyStolen` ; `rules.raid_steal_per_second` supprimé (§ 5.x), donc `schema_version` 2 ; `xp_reward` des rats et des pillards ajouté à `test_minimal` (et `test_unmergeable`) comme dans `base` ; choix non spécifiés dans Q-016.

### T1.14 — Déblocages
- **Fichiers :** `systems/unlocks.rs` + tests.
- **Acceptation :** § 7 ; population maximale atteinte stockée dans l'état ; événement `RoomUnlocked`.
- **Réalisé :** système `unlocks` (dernier du pas), `GameState::announced_population` (seuils déjà annoncés), requête `queries::is_room_unlocked` (aussi utilisée par `BuildRoom`). En phase 1, la population ne fait que baisser : aucun déblocage n'arrive en jeu avant les naissances et la radio de la phase 2.

### T1.15 — Sauvegarde
- **Fichiers :** `save/codec.rs`, `save/migrations.rs`, `godot/platform/save_storage.gd`, `crates/core/tests/save_roundtrip.rs`, `crates/core/tests/fixtures/saves/v1_*.json`.
- **Acceptation :** aller-retour → même hash (aussi en test de propriété) ; cache reconstruit au chargement ; refus explicite d'une version future ; packs manquants ou de version différente signalés ; écriture atomique et copie de secours côté Godot.
- **Réalisé :** module `save` (`SaveFile`, `SAVE_VERSION` 1, codec, migrations vides), `Simulation::to_save` / `from_save`, `SaveError` ; fixture `v1_test_minimal.json` ; pont : `save` et `load_save` seulement (le reste en T1.17) ; `SaveStorage` (GDScript) testé par GUT. Version de pack différente refusée (Q-017).

### T1.16 — Hors ligne
- **Acceptation :** § 8 ; `OfflineReport` ; snapshot `insta` du rapport sur un scénario fixe ; 24 h simulées dans le budget de `docs/PERFORMANCE.md`.
- **Réalisé :** `Simulation::catch_up`, `offline.rs` (`OfflineReport`, `OfflineDeath`), pas variable dans `TickContext`, collecte automatique ; `insta` ajouté en dépendance de développement (ADR-011) ; budget vérifié par `tests/offline_budget.rs` en release (environ 3 ms pour 24 h sur l'abri de test, budget PC 20 ms), remplacé par `bench_offline` en T1.27. Méthode `catch_up` du pont laissée à T1.17. Choix non spécifiés dans Q-018.

### T1.17 — Pont complet
- **Fichiers :** `crates/godot/src/*`.
- **Acceptation :** toutes les méthodes de `docs/ARCHITECTURE.md` § 6 ; instantané incrémental (`docs/PERFORMANCE.md` § 5) ; tests Rust des conversions pour chaque `Command` et chaque `SimEvent` ; test GUT de chaque méthode.
- **Réalisé :** `catch_up`, `get_changes` (instantané incrémental par comparaison avec le dernier envoi, `tracker.rs`), `get_room`, `query` (15 requêtes), `get_definitions` ; `get_snapshot` complet (salles, monte-charges, résidents, incidents et raid, stocks et capacités, population, progression). Formats dans `docs/ARCHITECTURE.md` § 6. `main.gd` appelle `get_changes()` à chaque frame. Requêtes que l'interface demandera mais que le core n'a pas encore : liste « Manques pour l'interface » de `docs/ARCHITECTURE.md` § 6, à ajouter au core par les tâches d'interface concernées (T1.20 à T1.25).

### T1.17b — Requêtes manquantes pour l'interface
- **Fichiers :** `crates/core/src/queries/display.rs`, `crates/godot/src/{queries,snapshot,definitions}.rs`, `godot/tests/test_bridge_display_queries.gd`.
- **Acceptation :** chaque manque de la liste « Manques pour l'interface » de `docs/ARCHITECTURE.md` § 6 qui sert l'UI est une fonction du core (règle à un seul endroit, réutilisée par la commande ou le système concerné) exposée par `query` ou `get_definitions` ; tests Rust et GUT.
- **Réalisé :** requêtes `is_room_buildable`, `room_build_options`, `elevator_build_options` (coût, déblocage, moyens, cellules où la commande passe), `resident_max_health`, `incident_max_health` (et `door_max_health`), `collect_preview` (quantité, piles bonus et leur chance), `cycle_status` (en cours, prête, en pause et pourquoi), `cycle_preview` (durée du cycle avec un résident de plus), `texts` (textes d'une langue) ; `PackDef::dir` (dossier du pack) ; instantané : `cycle_status` des salles, `max_health` des résidents et des incidents, `door_max` des raids ; `get_room` : `collect` ; `get_definitions` : `dir` des packs, `buildable` des salles, `rules.door_health`.

### T1.18 à T1.26 — Interface
Critères communs : aucune règle de jeu dans `godot/` (uniquement des appels au pont), tous les textes via `tr()`, utilisable à la souris et au toucher, checklist `docs/QUALITY.md` § 5.
- **T1.18** : chaque salle est dessinée à sa position avec le sprite de son niveau et de sa largeur ; mise à jour sur `room_built`, `room_merged`, `room_upgraded`, `room_destroyed`.
- **T1.19** : déplacement par glisser, zoom à la molette et au pincement, bornes de la grille.
- **T1.20** : résidents dessinés dans leur salle, qui marchent d'un bout à l'autre ; pool d'objets.
- **T1.21** : ressources avec stock et capacité ; alerte visuelle en pénurie.
- **T1.22** : salles débloquées avec coût ; aperçu des emplacements valides (requête du pont) ; construction au clic ; erreurs traduites.
- **T1.23** : infos de la salle, résidents, production, boutons améliorer, accélérer (risque affiché via requête), détruire (avec confirmation).
- **T1.24** : glisser un résident d'une salle à l'autre ; liste triable (nom, niveau, aptitudes, moral, santé).
- **T1.25** : effet visuel et sonore par incident ; notifications (incident, mort, déblocage, stockage plein).
- **T1.26** : rapport au retour ; sauvegarde auto toutes les 60 s et à la mise en arrière-plan ; menu pause (reprendre, sauvegarder, quitter).

- **Réalisé T1.18 :** `ShelterView`, `RoomView`, `ElevatorView` (`godot/shelter/`), `Content` et `SnapshotStore` (`godot/game/`) ; mise à jour par les instantanés incrémentaux (salles construites, fusionnées, améliorées, détruites) ; clic sur une salle prête : collecte ; test `test_shelter_view.gd`.

- **Réalisé T1.19 :** `ShelterCamera` (glisser, molette, pincement, geste d'agrandissement, bornes de la grille, clic sans glisser) ; mise à l'échelle `canvas_items` ; test `test_shelter_camera.gd`.

- **Réalisé T1.20 :** `ResidentLayer` et `ResidentView` (pool, marche d'un bout à l'autre de la salle, pause hors écran) ; test `test_resident_layer.gd`.

- **Réalisé T1.21 :** `ResourceBar` (stock, capacité, jauge, population, alerte de pénurie), `UiStyle` ; test `test_resource_bar.gd`.

- **Réalisé T1.22 :** `BuildMenu`, `PlacementLayer`, `NotificationFeed` (erreurs traduites, clés `error.<code>` de toutes les erreurs du core et du pont) ; test `test_build_menu.gd`.

- **Réalisé T1.23 :** `ScreenManager`, `RoomPanel`, `ConfirmDialog` ; test `test_room_panel.gd`.

- **Réalisé T1.24 :** Glisser-déposer (`ResidentLayer.begin_drag/drag_to/end_drag`, retour en cas de refus), `ResidentList` triable ; P-014 passe à `done` ; test `test_resident_drag_and_list.gd`.

- **Réalisé T1.25 :** `IncidentLayer`, `IncidentView` (effet, santé, porte, crochet sonore sans asset), notifications des événements ; test `test_incidents_display.gd` (incident provoqué par un échec d'accélération : les commandes de test du core ne sont pas dans l'extension).

- **Réalisé T1.26 :** Sauvegarde auto (60 s de jeu, arrière-plan, fermeture), chargement et rattrapage au démarrage, `OfflineReportScreen`, `PauseMenu` ; choix provisoires dans Q-040 ; test `test_save_and_pause.gd`.

### T1.27 — Benchmarks
- **Fichiers :** `crates/core/benches/*.rs`, `crates/core/benches/fixtures/reference_save.json`.
- **Acceptation :** chaque budget de `docs/PERFORMANCE.md` § 3 vérifiable automatiquement a son benchmark ; étape CI bloquante.
- **Réalisé :** abri de référence généré par `crates/core/tests/reference_save.rs` (copie du pack `base` avec 200 résidents au départ ; régénération : `OPENSHELTER_BLESS=1 cargo test -p openshelter-core --test reference_save`) ; benchmarks `criterion` `bench_tick`, `bench_frame` (côté core : `advance` + `drain_events`, l'instantané relève du pont, T1.17), `bench_offline`, `bench_load`, `bench_save` ; `tools/bench.sh` échoue si une médiane dépasse le budget PC ; job CI `bench` bloquant. Le rattrapage de 24 h dépassait son budget (environ 95 ms pour 20 ms) : optimisé à environ 18 ms sans changer aucun résultat (détail dans `docs/PERFORMANCE.md` § 9). `tests/offline_budget.rs` supprimé (remplacé par `bench_offline`).

### T1.28 — Android
- **Acceptation :** compilation du pont pour `aarch64-linux-android` et `armv7-linux-androideabi` (`cargo-ndk`) ; export Godot Android en CI ; l'APK démarre sur un émulateur et affiche l'abri ; taille de la bibliothèque dans le budget.
- **Réalisé :** SDK et NDK installés hors du dépôt (mêmes versions que le job CI) ; pont lié avec le NDK pour `aarch64-linux-android` (API 34), 5 597 416 octets en release (budget 15 000 000) ; APK release de 77,5 Mo signé avec une clé de débogage locale, exporté par le build Gradle de Godot 4.8 : `arm64-v8a` seulement, `minSdkVersion` 34 (Android 14), `targetSdkVersion` 36, paquet `org.openshelter.game`, nom « OpenShelter », paysage, icône placeholder, `lib/arm64-v8a/libopenshelter_godot.so` et les 77 fichiers du pack `base` présents (vérifié avec `aapt dump badging`, `apksigner verify` et `unzip -l`) ; packs d'un jeu exporté selon ADR-012 (`accepted`) : `tools/stage_packs.sh`, `PackInstaller`, test GUT ; un export Linux du même projet copie les packs dans `user://packs` et affiche l'abri avec ses sprites (capture par le Movie Maker de Godot sous Xvfb).
- **Blocage :** le démarrage de l'APK sur un émulateur ou un appareil n'est pas vérifié (pas de KVM dans l'environnement de l'agent : pas d'émulateur) : installer l'APK à la main sur un téléphone arm64 sous Android 14 ou plus, ou lancer le job CI `android` à la main (`workflow_dispatch`, émulateur x86_64) ; le job CI n'a pas encore tourné. `armv7-linux-androideabi` ne compile pas avec `godot` 0.5.6 (ARCHITECTURE § 8, nouvelle version de godot-rust nécessaire, ADR-010) ; l'APK demandé par le porteur du projet est 64 bits seulement.

### T1.29 — Playtest [CONCEPTION]
- **Acceptation :** 3 sessions d'au moins 1 heure ; valeurs du pack `base` ajustées ; changements reportés dans `docs/GAME_RULES.md` § 5 et § 6.

### Retours de playtest (T1.30 à T1.34)
Demandés par le porteur du projet après l'essai de l'APK de T1.28. Critères communs de T1.18 à T1.26 (aucune règle de jeu dans `godot/`, textes via `tr()` en fr et en, souris et tactile).
- **T1.30 — Aptitudes compatibles visibles.** Partout où un résident est montré en lien avec une salle (panneau de salle, liste des résidents, carte du résident pendant un glisser-déposer, salle survolée pendant le glisser) : aptitude utilisée par la salle et valeur effective du résident, mises en évidence (abréviation + valeur, couleur). Dans la liste, l'aptitude de la salle actuelle du résident est mise en évidence et on peut trier par aptitude.
- **T1.31 — Réaffecter depuis la liste des résidents.** Sélectionner un résident ouvre le choix d'une salle de destination (salles où l'affectation est possible, places libres, aptitude de la salle et valeur du résident, triées par meilleure compatibilité) et « Désaffecter » ; envoie les commandes existantes.
- **T1.32 — Échange par glisser-déposer.** Déposer un résident sur une salle pleine l'échange avec le résident le moins compatible de la salle (règle : `docs/GAME_RULES.md` § 3.3) ; commande atomique du core, validée avant toute modification, avec ses erreurs, son événement et ses tests ; requête qui indique qui serait évincé, affichée pendant le survol ; exposée par le pont ; tests Rust et GUT.
- **T1.33 — Menu de construction séparé.** Un bouton « Construire » ouvre un mode construction (écran du `ScreenManager`) : salles par catégorie avec coût, déblocage et aptitude ; choisir un type montre les emplacements valides ; Échap / retour quitte le mode. L'interface globale reste épurée (ressources, population, boutons Construire / Résidents / Menu).
- **T1.34 — Clic sur une salle : zoom et infos.** Cliquer ou toucher une salle centre et zoome la caméra sur elle (tween court) et ouvre son panneau à côté, sans la masquer ; fermer le panneau ramène au zoom précédent.

- **Réalisé T1.30 :** requête du core `queries::aptitude_fit` (aptitude principale de la salle, valeur effective du résident, meilleure aptitude au sens du moral, GAME_RULES § 3.4) et requête `aptitude_fit` du pont ; `FitFormat` (abréviation + valeur, vert si meilleure aptitude, ambre sinon) ; panneau de salle (ligne « Aptitude » et valeur de chaque résident), liste des résidents (aptitude de la salle mise en évidence, colonne « Poste » triable, légende), carte du résident pendant le glisser (`DragCard`, en bas au centre) et badge de la salle survolée (`RoomView.set_drop_hint`) ; tests Rust et GUT.

- **Réalisé T1.31 :** requête du core `queries::assignment_options` (salles où `AssignResident` passerait maintenant, sauf la salle du résident, avec résidents, capacité et compatibilité ; meilleure valeur d'abord, une salle sans aptitude en dernier, puis meilleure aptitude, puis identifiant) et requête `assignment_options` du pont ; `AssignDialog` ouvert par la sélection d'une ligne de `ResidentList` (une salle par bouton, « Désaffecter », « Annuler ») ; tests Rust et GUT.

- **Réalisé T1.32 :** règle dans `docs/GAME_RULES.md` § 3.3 (« Échange ») ; commande `SwapResident` (`commands/swap_resident.rs`, erreurs `same_room` et `room_not_full` en plus de `unknown_resident`, `unknown_room`, `room_full`, événement `ResidentsSwapped`), requête `queries::swap_preview` et requête du pont, conversions et test de propriété ; lâcher sur une salle pleine échange, la carte du glisser nomme le résident évincé et sa destination, `AssignDialog` propose les échanges ; départage des ex aequo par le plus petit identifiant seulement (l'ordre d'affectation n'est pas dans l'état, Q-050) ; tests Rust (valeurs à la main) et GUT.

- **Réalisé T1.33 :** HUD épuré (ressources et population, temps de jeu, boutons Construire / Résidents / Menu en bas à gauche) ; `BuildScreen` (tiroir à gauche, salles par catégorie avec coût, aptitude et déblocage, puis le monte-charge), `PlacementBar` (emplacement à choisir, « Autre salle », « Annuler »), `BuildMenu` réduit au mode construction ; Échap / retour quitte le mode ; test `test_build_menu.gd` complété.

- **Réalisé T1.34 :** `ShelterCamera.focus_on` / `restore` (tween de 0,3 s, zone libre à gauche du panneau, sous la barre de ressources et au-dessus des boutons) ; `Main` anime la caméra au clic ou au toucher sur une salle et revient à la vue d'avant à la fermeture du panneau ; une salle prête reste collectée au clic, sans zoom ni panneau (comportement de T1.18) ; tests GUT dans `test_room_panel.gd`.

**Fin de phase 1 :** toutes les lignes « Phase 1 » de `docs/PARITY.md` sont `done`. Tag `v0.1.0`.

---

## Phase 2 — La vie de l'abri

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T2.00 | Spécifier les règles de la phase 2 (`GAME_RULES.md` § 9) [CONCEPTION] | phase 1 | todo |
| T2.01 | Expérience et niveaux, santé par niveau | T2.00 | todo |
| T2.02 | Rareté des résidents | T2.00 | todo |
| T2.03 | Salles d'entraînement | T2.01 | todo |
| T2.04 | Couples, grossesse, enfants | T2.02 | todo |
| T2.05 | Radio : recrutement et bonus de moral | T2.02 | todo |
| T2.06 | Résidents errants au sas | T2.02 | todo |
| T2.07 | Infirmerie, laboratoire, trousses de soin et anti-rad | T2.01 | todo |
| T2.08 | Réanimation | T2.07 | todo |
| T2.09 | Expulsion d'un résident | T2.01 | todo |
| T2.10 | Interface phase 2 (fiche résident, entraînement, couples, radio) | T2.01 à T2.09 | todo |
| T2.11 | Migration de sauvegarde (`save_version` 1 → 2) | T2.01 à T2.09 | todo |
| T2.12 | Playtest et équilibrage [CONCEPTION] | T2.10 | todo |

Tag de fin : `v0.2.0`.

## Phase 3 — L'équipement

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T3.00 | Spécifier les règles et les formats (`items/`, `recipes/`) [CONCEPTION] | phase 2 | todo |
| T3.01 | Objets, inventaire, capacité | T3.00 | todo |
| T3.02 | Équiper armes et tenues, effets sur les aptitudes et le combat | T3.01 | todo |
| T3.03 | Ferraille et recyclage | T3.01 | todo |
| T3.04 | Ateliers et fabrication | T3.03 | todo |
| T3.05 | Plans | T3.04 | todo |
| T3.06 | Thèmes de salles (atelier de thèmes) | T3.04 | todo |
| T3.07 | Interface phase 3 (inventaire, ateliers) | T3.01 à T3.06 | todo |
| T3.08 | Migration de sauvegarde, playtest [CONCEPTION] | T3.07 | todo |

Tag de fin : `v0.3.0`.

## Phase 4 — L'extérieur

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T4.00 | Spécifier exploration, quêtes, combat, formats [CONCEPTION] | phase 3 | todo |
| T4.01 | Exploration : départ, déroulé, rencontres, retour | T4.00 | todo |
| T4.02 | Journal d'exploration (modèles de phrases) | T4.01 | todo |
| T4.03 | Tables de butin | T4.01 | todo |
| T4.04 | Bureau du responsable et déblocage des quêtes | T4.00 | todo |
| T4.05 | Carte et lieux de quête, déplacement des équipes | T4.04 | todo |
| T4.06 | Combat de quête et coup critique | T4.05 | todo |
| T4.07 | Accélérateur (terminer une attente) | T4.01 | todo |
| T4.08 | Interface phase 4 (exploration, carte, combat) | T4.01 à T4.07 | todo |
| T4.09 | Migration, playtest [CONCEPTION] | T4.08 | todo |

Tag de fin : `v0.4.0`.

## Phase 5 — Les compléments

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T5.00 | Spécifier les compléments [CONCEPTION] | phase 4 | todo |
| T5.01 | Animaux | T5.00 | todo |
| T5.02 | Robots de service | T5.00 | todo |
| T5.03 | Caisses de ravitaillement | T5.00 | todo |
| T5.04 | Objectifs quotidiens et succès | T5.00 | todo |
| T5.05 | Mode Survie | T5.00 | todo |
| T5.06 | Visiteur rare | T5.00 | todo |
| T5.07 | Améliorations de la porte | T5.00 | todo |
| T5.08 | Events saisonniers | T5.00 | todo |
| T5.09 | Notifications système (mobile) | T5.00 | todo |
| T5.10 | Interface phase 5 | T5.01 à T5.09 | todo |
| T5.11 | Audit de parité complet [CONCEPTION] | T5.10 | todo |

**Fin de la parité :** toutes les lignes de `docs/PARITY.md` sont `verified`. Tag `v1.0.0`.

---

## Étape 2 — Modding (esquisse, à planifier après la 1.0)
- Stabiliser et documenter l'API des packs (version 2 du format).
- Plusieurs packs de `rules` combinables, surcharges de contenu.
- Scripts Lua (sandbox, API limitée, via `mlua` sous ADR) pour events et règles, exécutés par le core avec un budget d'instructions pour rester déterministe.
- Gestionnaire de mods en jeu, compatibilité des versions.
- Documentation et exemples pour les moddeurs.

## Étape 3 — Pack « Europe 1987 » (esquisse)
- Direction artistique, univers, textes, sons.
- Remplacement complet du pack provisoire.
- Ressources et menaces spécifiques (filtres, retombées, hiver nucléaire).
