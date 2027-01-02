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

### Passe qualité (T1.40 à T1.46)
Demandée par le porteur du projet : amener l'interface au niveau d'un jeu publiable. Critères communs des tâches d'interface (aucune règle de jeu dans `godot/`, textes via `tr()` en fr et en, souris et tactile, pas de nouvelle dépendance), tests GUT pour chacune. Les sons et les icônes sont des assets originaux générés par programme (CC0).

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T1.40 | Infrastructure de test : échec sur un script de test cassé | T1.26 | done |
| T1.41 | Thème graphique unique, icônes lisibles | T1.40 | done |
| T1.42 | Animations | T1.41 | done |
| T1.43 | Effets (particules, alertes, mode économie) | T1.42 | done |
| T1.44 | Sons et musique | T1.43 | done |
| T1.45 | Menus : écran titre, pause, crédits, confirmation | T1.44 | done |
| T1.46 | Options | T1.45 | done |

- **T1.40 — Infrastructure de test.** `tools/test_godot.sh` échoue si un script de test GUT ne se compile pas, n'est pas chargé par GUT ou si une erreur de script est affichée ; `tools/test_godot_selftest.sh` le prouve avec des fichiers de test cassés dans un dossier temporaire.
- **T1.41 — Thème.** Un `Theme` unique appliqué à toute l'interface (couleurs, boutons, panneaux à bords arrondis et ombres, cibles tactiles d'au moins 44 px), icônes de ressources lisibles.
- **T1.42 — Animations.** Transitions d'écrans, construction et amélioration des salles, résidents (rebond, posture de travail, réaction au lâcher), compteurs animés et chiffre flottant à la collecte, barres lissées (`docs/PERFORMANCE.md` § 6).
- **T1.43 — Effets.** Particules des incidents (incendie, rats, pillards), salle sans énergie, collecte, salle prête, alerte de pénurie ; réduits en mode économie d'énergie.
- **T1.44 — Sons et musique.** Générés par `tools/make_sounds.py`, joués par l'autoload `Audio` (bus Musique et Effets, nombre limité de sons simultanés) sur les événements existants.
- **T1.45 — Menus.** Écran titre (Continuer, Nouvelle partie avec confirmation, Options, Crédits, Quitter sur PC), menu pause, crédits, dialogue de confirmation réutilisable.
- **T1.46 — Options.** Volumes, langue à chaud, taille du texte (3 niveaux), vibrations (Android), économie d'énergie (30 images/s, effets réduits), plein écran (PC) ; `user://settings.cfg`.

- **Réalisé T1.40 :** `test_godot.sh` cherche dans la sortie de l'import et de GUT les erreurs de script et les scripts ignorés, et vérifie que chaque fichier `test_*.gd` a été exécuté ; auto-test `test_godot_selftest.sh` (erreur de syntaxe, erreur de type, erreur à l'exécution), lancé par `check.sh` et la CI.
- **Réalisé T1.41 :** `UiTheme` (thème unique construit par code, fusionné dans le thème par défaut du moteur : panneaux arrondis et ombrés, boutons principaux et de danger, jauges, listes, curseurs, police du moteur), `UiStyle` réduit à la palette et aux fabriques ; plaque de nom des salles, ciel et sol dessinés, monte-charge avec cabine ; icônes de ressources, badges d'incidents et intérieurs de salles originaux dessinés par `tools/art.py` (appelé par `make_placeholders.py`) ; test `test_theme.gd`.
- **Réalisé T1.42 :** transition d'ouverture et de fermeture des écrans (`ScreenManager`), `BuildEffect` (échafaudage puis éclair) à la construction, à l'amélioration et à la fusion, résidents redessinés (marche avec rebond, coups de marteau dans une salle qui produit, saut au lâcher), barre de cycle lissée, compteur qui monte avec un léger grossissement lors d'un gain, nombres flottants à la collecte (`EffectsLayer`, pool) ; rien n'est animé hors écran ; `Motion.reduced` coupe les mouvements décoratifs ; test `test_animations.gd`.
- **Réalisé T1.43 :** `Particles` (particules CPU, texture faite par code), `IncidentEffect` (flammes et fumée, rats qui courent, impacts des combats, teinte pulsée, figé hors écran), `IncidentStyle` + `effects/incident_styles.json` (Q-060), étincelles des salles sans énergie (`RoomAmbience`), repère de production prête qui bat, scintillement à la collecte (pool), cadre rouge clignotant des ressources en pénurie, vues d'incidents réutilisées ; mode réduit : un tiers des particules, sans fumée ni pulsation ; test `test_effects.gd`.
- **Réalisé T1.44 :** `tools/make_sounds.py` (21 sons et boucles d'incidents, musique de 80 s, WAV 16 bits mono, graine fixe) dans `godot/audio/` ; autoload `Audio` (bus Music et Effects, 8 voix, pas de répétition d'un son en moins de 60 ms, boucles d'incidents, clic de tous les boutons, sons des événements de simulation et des refus) ; les packs gardent leur champ `sound` (prioritaire), aucun pack n'est modifié ; test `test_audio.gd`.
- **Réalisé T1.45 :** `TitleScreen` (Continuer si une sauvegarde existe, Nouvelle partie avec confirmation, Crédits, Quitter sur PC ; décor dessiné avec des salles des packs), ouvert par `boot.tscn` (scène lancée par le projet : `main.tscn` avec `show_title`) ; `CreditsScreen` (liste traduite équivalente à `CREDITS.md`, licence du moteur) ; menu pause avec « Écran titre » ; `ConfirmDialog` réutilisé ; retour Android traité par le `ScreenManager` (`quit_on_go_back` désactivé) ; une sauvegarde illisible laisse le titre affiché avec le message ; test `test_menus.gd`.
- **Réalisé T1.46 :** autoload `Options` (`platform/options.gd`, `user://settings.cfg` chargé au démarrage) et `OptionsScreen` (depuis l'écran titre et le menu pause) : volumes musique et effets (bus), langue appliquée à chaud, trois tailles de texte, vibrations (Android, permission `VIBRATE`), économie d'énergie (30 images/s, animations et particules réduites), plein écran (PC) ; interrupteurs redessinés dans le thème, colonnes de la liste des résidents proportionnelles au texte ; test `test_options.gd`.

**Fin de phase 1 :** toutes les lignes « Phase 1 » de `docs/PARITY.md` sont `done`. Tag `v0.1.0`.

---

### Finitions d'interface (T1.50 à T1.56)

Retours d'usage après la phase 3. Mêmes critères communs que la passe qualité : aucune règle de jeu dans `godot/`, textes via `tr()` en fr et en, souris et tactile, pas de nouvelle dépendance, tests GUT pour chacune.

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T1.50 | Inventaire : objets identiques empilés, listes longues | T3.11 | done |
| T1.51 | « Qui prend cet objet ? » : requête groupée, 20 meilleurs | T1.50 | done |
| T1.52 | Icônes des recettes de thèmes | T3.12 | done |
| T1.53 | Lisibilité de l'atelier | T3.12 | done |
| T1.54 | Glisser-déposer d'un objet sur un résident | T1.50 | done |
| T1.55 | Passe anglais sur tous les écrans | T1.54 | done |
| T1.56 | Passe tactile et petit écran, 30 images/s à l'inactivité | T1.55 | done |

- **T1.50 — Inventaire.** Les objets de même définition forment une carte « ×N » dont les actions portent sur un exemplaire ; seules les cartes qui changent sont reconstruites ; au-delà de 50 cartes, les suivantes sont construites à l'approche de la fin de la liste ; mesure sur l'abri de référence (388 objets) : ouverture et mise à jour en moins de 16 ms.
- **T1.51 — Qui prend cet objet ?** Une requête groupée du pont (la requête `equip_preview` du core appelée en boucle côté Rust) au lieu d'une requête par résident ; tri par gain décroissant ; les 20 meilleurs, puis « Voir tout ».
- **T1.52 — Icônes des thèmes.** Une icône originale par thème, générée par `tools/art.py`, montrée dans l'atelier et la liste des plans.
- **T1.53 — Atelier.** Coûts et ingrédients « possédés / requis » (vert si assez, rouge sinon), libellés clairs, bouton « Fabriquer » grisé avec la raison.
- **T1.54 — Glisser-déposer.** Un objet de l'inventaire glissé sur un résident de l'abri ou sur sa fiche l'équipe, avec l'aperçu du gain ; le bouton reste.
- **T1.55 — Passe anglais.** Capture de chaque écran en anglais ; aucun texte coupé, non traduit ou en dur.
- **T1.56 — Tactile et petit écran.** Cibles de 44 px au moins, défilement au doigt dans toutes les listes, rien qui demande le survol, 1280×720 et 2400×1080, 30 images/s après 30 s sans entrée (`docs/PERFORMANCE.md` § 6).

## Phase 2 — La vie de l'abri

Objectif : les résidents progressent, se reproduisent, arrivent de l'extérieur, se soignent et peuvent être réanimés. Règles : `docs/GAME_RULES.md` § 9 ; formats : `docs/DATA_FORMAT.md` § 12.

Règles communes de la phase : les tâches core n'ajoutent que des champs facultatifs aux packs (pas de `schema_version` 3) ; un champ ajouté à `GameState` porte la valeur par défaut de `GAME_RULES.md` § 9.13 (`#[serde(default)]`), `save_version` passe à 2 dans T2.13 seulement ; chaque nouvelle commande est ajoutée à `tests/prop_invariants.rs` et chaque nouvelle variante de `Command`, `SimEvent` ou `CommandError` aux tests de conversion du pont dans T2.14 ; les fixtures `test_minimal` (et `test_unmergeable`) reçoivent le contenu de test nécessaire (identifiants `test:*`).

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T2.00 | Spécifier les règles de la phase 2 (`GAME_RULES.md` § 9) [CONCEPTION] | phase 1 | done |
| T2.01 | Format des données de la phase 2 (`rarities.json`, `training`, `recruitment`, objets de `rules`) | T2.00, T1.29 | done |
| T2.02 | Expérience, niveaux, santé par niveau | T2.01 | done |
| T2.03 | Rareté et génération selon la source | T2.01 | done |
| T2.04 | Salles d'entraînement | T2.02 | done |
| T2.05 | Étapes de la vie, parenté, rapprochement et lien | T2.03 | done |
| T2.06 | Grossesse, naissance, enfance | T2.05 | done |
| T2.07 | Radio : recrutement et bonus de moral | T2.03 | done |
| T2.08 | Résidents errants | T2.07 | done |
| T2.09 | Trousses de soin et anti-rad | T2.02 | done |
| T2.10 | Tombés, réanimation, retrait des corps | T2.02 | done |
| T2.11 | Expulsion et renommage | T2.06, T2.10 | done |
| T2.12 | Pack `base` de la phase 2 | T2.04, T2.07, T2.09 | done |
| T2.13 | Migration de sauvegarde (`save_version` 1 → 2) | T2.02 à T2.11 | done |
| T2.13b | Performance hors ligne | T2.12, T2.13 | done |
| T2.14 | Pont phase 2 (commandes, événements, instantané, requêtes) | T2.13 | done |
| T2.15 | Interface : fiche du résident (niveau, rareté, soins, renommer, expulser) | T2.14 | done |
| T2.16 | Interface : entraînement, couples, enfants, radio, arrivées, tombés | T2.14 | done |
| T2.17 | Benchmarks de la phase 2 | T2.12, T2.13 | done |
| T2.17b | Performance : `offline_24h` sous le budget PC (20 ms) avec l'abri de référence de la phase 2 | T2.17 | done |
| T2.18 | Playtest et équilibrage de la phase 2 [CONCEPTION] | T2.15, T2.16, T2.17, T2.17b | todo |

### T2.01 — Format des données de la phase 2
- **Fichiers :** `data/raw.rs`, `data/raw/rules.rs`, `data/defs.rs`, `data/convert*.rs`, `data/validate*.rs`, `data/registry.rs`, `schemas/` (régénérés), fixtures `crates/core/tests/fixtures/packs/valid_phase2/` et `invalid_*` (une par nouvelle règle), `test_minimal` (raretés, une salle d'entraînement `test:gym`, une radio `test:radio`, objets de `rules`).
- **Acceptation :** structures `RawRarities`, `RawTraining`, `RawRecruitment`, `RawProgression`, `RawFamily`, `RawRecruitmentRules`, `RawHealing`, `RawRevive` ; définitions converties (secondes → `Ms`, fractions → `Bp`, quantités → `Milli`) ; toutes les règles de validation de `DATA_FORMAT.md` § 12 avec une variante de `DataErrorKind` chacune et une fixture invalide chacune ; `Registry::rarities()`, `rarity(&id)`, `default_rarity()` ; `seuil(n)` précalculé dans la définition de `progression` (tableau de `max_level` valeurs) ; le pack `base` actuel se charge sans changement.
- **Réalisé :** structures `Raw*` et définitions de la phase 2, `Registry::rarities()`, `rarity`, `default_rarity`, seuils précalculés (`ProgressionDef::threshold`), une variante d'erreur et une fixture par règle (`tests/loader_phase2.rs`), avertissement `FamilyWithoutHousing`, `schemas/rarities.schema.json`. `test_minimal` et `test_unmergeable` reçoivent raretés, `test:gym`, `test:radio`, ressources `medkit` et `antirad` et les objets de `rules`. La dépendance envers T1.29 (playtest reporté) a été levée par le porteur du projet.

### T2.02 — Expérience, niveaux, santé par niveau
- **Fichiers :** `systems/progression.rs` (nouveau, `grant_xp`, `xp_threshold`), `model/resident.rs` (`health_gained`, `max_health`), `systems/health.rs`, `commands/collect.rs`, `commands/rush.rs`, `systems/combat.rs`, `offline.rs`, `queries/display.rs` + tests.
- **Acceptation :** `GAME_RULES.md` § 9.1 ; tests de `seuil(2)`, `seuil(3)`, `seuil(10)`, `seuil(50)` du § 9.1 ; plusieurs niveaux en un gain ; rien au niveau maximal ni pour un enfant (l'étape existe à partir de T2.05 : le test est ajouté par T2.05) ; gain de santé avec l'endurance effective du moment (calcul à la main en milli-points) et soin complet ; toutes les lectures de `base_max_health` comme plafond passent par `Resident::max_health` ; l'expérience hors ligne passe par `grant_xp` ; événement `ResidentLeveledUp` ; requête `xp_progress(resident)` (seuils du niveau courant et du suivant) ; sans `rules.progression`, comportement de la phase 1 (test).
- **Réalisé :** `systems::progression::grant_xp` (et `grant_room_xp`) remplace `GameState::give_xp` chez tous les appelants, hors ligne compris ; `Resident::health_gained` et `max_health` ; événement `ResidentLeveledUp` ; requête `xp_progress`. Le champ ajouté n'est pas écrit tant qu'il vaut 0 (Q-070).

### T2.03 — Rareté et génération selon la source
- **Fichiers :** `systems/resident_factory.rs` (`arrive`, `ArrivalSource`), `model/resident.rs` (`rarity`) + tests.
- **Acceptation :** § 9.2 et § 9.0 (« arrivée ») ; ordre des tirages (rareté puis § 3.2) ; la population de départ ne tire pas de rareté : le hash d'une nouvelle partie de `test_minimal` est inchangé (test qui compare à la valeur de la phase 1) ; arrivée refusée sans place ; population maximale atteinte mise à jour ; événement `ResidentArrived` ; requête `resident_rarity` (rareté par défaut pour `None`) ; sans `rarities.json`, aptitudes de 1 à 3.
- **Réalisé :** `resident_factory::arrive` et `pick_rarity` (tirage par rang croissant), `ArrivalSource` (défini dans `model/resident.rs`, public pour les événements), `Resident::rarity`, événement `ResidentArrived`, requête `resident_rarity`. La population de départ garde `None` (Q-070).

### T2.04 — Salles d'entraînement
- **Fichiers :** `systems/training.rs` (nouveau, emplacement 7), `model/resident.rs` (`training_elapsed`), `commands/assign_resident.rs` (remise à 0) + tests.
- **Acceptation :** § 9.3 ; durée calculée à la main avec moral 50 et 100 et niveau de salle 1 et 3 ; pas de progression dans une salle désactivée ou en incident ; remise à 0 en quittant la salle, gardée à l'amélioration et à la fusion ; arrêt à `base_max` ; événement `AptitudeTrained` ; progression hors ligne égale à celle d'un jeu continu pour une salle sans aléatoire (test sur 2 h) ; requête `training_status(resident)` (aptitude, valeur, temps restant).
- **Réalisé :** `systems/training.rs` (après `health`, aussi hors ligne), `Resident::training_elapsed` (remis à 0 par `GameState::assign` quand la salle change), événement `AptitudeTrained`, requête `training_status` (temps restant `None` au maximum ou salle à l'arrêt).

### T2.05 — Étapes de la vie, parenté, rapprochement et lien
- **Fichiers :** `systems/family.rs` (nouveau, emplacement 6, après `health`), `model/resident.rs` (`stage`, `parents`, `bond`), `state.rs` (`courtships`), `systems/morale.rs`, `systems/combat.rs`, `systems/health.rs` + tests.
- **Acceptation :** § 9.4 jusqu'au lien (sans grossesse) ; choix déterministe du couple (identifiants les plus petits, apparentés exclus : tests mère-fils, frère-sœur, demi-frère) ; vitesse calculée à la main (charme 2 + 2 : 227 300 ms, arrondi au pas de 100 ms) ; pause en incident et sans énergie ; effacement quand un des deux part ; + 10 de moral pendant le lien ; enfants exclus du combat, plancher de santé à 1 point ; `AssignResident` d'un enfant refusé (`resident_is_child`) ; événement `CoupleFormed`.
- **Réalisé :** `model/family.rs` (`Stage`, `Bond`, `Courtship`), `systems/family.rs` (liens et rapprochements, après `health`), `Resident::parents`, `GameState::courtships`, + 10 de moral pendant le lien, enfants exclus du combat, de l'entraînement et de l'expérience, plancher de santé, `resident_is_child`, événement `CoupleFormed`. Le texte `error.resident_is_child` de l'interface reste à ajouter (T2.14). Voir Q-071.

### T2.06 — Grossesse, naissance, enfance
- **Fichiers :** `systems/family.rs`, `model/resident.rs` (`pregnancy`), `systems/resident_factory.rs` + tests.
- **Acceptation :** grossesse seulement si `occupation < population_capacity` ; naissance à l'échéance, différée sans place ; tirages de l'enfant dans l'ordre de § 9.4 (nom de la mère) ; rareté selon le parent de plus haut rang (test avec un père expulsé avant la naissance : `father_rarity` gardée) ; croissance à `grows_at` ; résidente enceinte hors combat et plancher de santé ; tout avance hors ligne (test : rapprochement, grossesse et naissance pendant un rattrapage de 6 h) ; `OfflineReport::arrivals` ; événements `PregnancyStarted`, `ResidentArrived { source: birth }`, `ResidentGrewUp` ; des naissances font apparaître des `RoomUnlocked` (test de bout en bout).
- **Réalisé :** `Pregnancy`, naissances (différées sans place) et croissance dans `systems/family.rs` ; `arrive` reçoit le nom de famille de l'enfant ; `OfflineReport::arrivals` ; `GameState::occupancy` ; événements `PregnancyStarted`, `ResidentGrewUp`. Le pont n'expose pas encore `arrivals` (T2.14). `bench_offline` : même médiane qu'avant la vague sur la même machine.

### T2.07 — Radio : recrutement et bonus de moral
- **Fichiers :** `systems/production.rs` (cycle des salles `recruitment`), `systems/recruitment.rs` (nouveau, emplacement 6, après `family`), `systems/morale.rs`, `commands/collect.rs` (`not_collectable`), `commands/rush.rs` + tests.
- **Acceptation :** § 9.5 ; cycle avec la formule de § 4.1 (valeur à la main) ; radio `ready` sans place qui recrute dès qu'une place se libère ; rareté tirée dans `radio_rarity` ; bonus de moral plafonné (test avec deux radios) et nul pour une radio vide ou désactivée ; `Collect` et `Rush` refusés ; recrutement hors ligne.
- **Réalisé :** le cycle des radios avance dans `systems/production.rs` ; `systems/recruitment.rs` (après `family`) fait arriver les recrues ; bonus de moral des radios dans `systems/morale.rs` ; `Collect` sur une radio : erreur `not_collectable` ; `cycle_status` et `cycle_preview` couvrent les radios. Voir Q-080.

### T2.08 — Résidents errants
- **Fichiers :** `systems/recruitment.rs`, `systems/mod.rs` (`periods_crossed`) + tests.
- **Acceptation :** § 9.6 et contrôles périodiques de § 9.0 ; `periods_crossed` testé avec des pas de 100 ms et de 60 s (même nombre de contrôles) ; pas de contrôle pendant la grâce ni pendant un raid ; pas d'arrivée ni de tirage sans place ; hors ligne compris.
- **Note :** le tirage `roll_bp` n'a lieu que si la place et l'absence de raid le permettent (aucun tirage sinon), comme pour les incidents (Q-015).
- **Réalisé :** `systems::periods_crossed` et `recruitment::wanderers` (contrôles après le délai de grâce, sans tirage sans place ni pendant un raid). Les tests de phase 1 qui comptent les résidents sur plusieurs heures retirent `rules.recruitment` (`Simulation::without_wanderers`), sans changer leurs valeurs attendues.

### T2.09 — Trousses de soin et anti-rad
- **Fichiers :** `commands/use_medkit.rs`, `commands/use_antirad.rs` + tests.
- **Acceptation :** § 9.7 et table de § 9.11 (erreurs dans l'ordre) ; valeurs à la main (santé max 135,5, soin 40 % = 54,2) ; plafonds ; événements ; requêtes `medkit_preview` et `antirad_preview` pour l'interface.
- **Réalisé :** commandes `UseMedkit` et `UseAntirad` (`commands/use_medkit.rs`, `use_antirad.rs`), événements `MedkitUsed` et `AntiradUsed`, erreurs `not_injured`, `not_irradiated`, `not_enough_resource` ; sans `rules.healing`, `HealingUnavailable` (code `unknown_resource`) ; requêtes `medkit_preview` et `antirad_preview`. `resident_away` arrive avec la phase 4.

### T2.10 — Tombés, réanimation, retrait des corps
- **Fichiers :** `model/fallen.rs` (nouveau), `state.rs` (`fallen`), `systems/health.rs` (`remove_dead`), `commands/revive_resident.rs`, `commands/dismiss_fallen.rs`, `commands/destroy_room.rs`, `offline.rs` + tests.
- **Acceptation :** § 9.8 ; un résident à 0 passe dans `fallen` avec sa place ; population, consommation et moral l'ignorent ; coût à la main (niveau 1 et 50) ; refus sans place (`population_full`) et sans monnaie ; corps rendus au sas quand leur salle est détruite ; sans `rules.revive`, mort définitive comme en phase 1 (test) ; `OfflineReport::deaths` inchangé ; requête `revive_cost(resident)`.
- **Réalisé :** `model/fallen.rs` et `GameState::fallen` ; `health::remove_dead` fait tomber les résidents si `rules.revive` existe (`GameState::fall`) ; commandes `ReviveResident` et `DismissFallen`, événements `ResidentRevived` et `FallenDismissed`, erreurs `not_fallen` et `population_full` ; requête `revive_cost` ; une salle détruite rend ses tombés au sas, une salle absorbée par une fusion les transmet à la salle conservée. Voir Q-081.

### T2.11 — Expulsion et renommage
- **Fichiers :** `commands/evict_resident.rs`, `commands/rename_resident.rs` + tests.
- **Acceptation :** § 9.9 ; refus pour un enfant et une résidente enceinte ; lien du partenaire et rapprochement effacés ; validation des noms (vide, 25 caractères, caractère de contrôle, accents permis) ; événements.
- **Réalisé :** commandes `EvictResident` et `RenameResident` (`constants::MAX_NAME_CHARS` = 24), événements `ResidentEvicted` et `ResidentRenamed`, erreurs `cannot_evict` et `invalid_name`. Le refus `resident_away` arrive avec la phase 4.

### T2.12 — Pack `base` de la phase 2
- **Fichiers :** `packs/base/pack.json`, `rarities.json`, `resources.json`, `rooms/*.json` (treize salles), `rooms/storage.json`, `localization/{fr,en}.json`, `assets/` (placeholders régénérés).
- **Acceptation :** valeurs de `GAME_RULES.md` § 9.12 au caractère près ; `openshelter-cli validate packs` sans avertissement ; textes originaux en `fr` et `en` ; `forbidden` passe ; `simulate --hours 24 --seed 42` termine sans erreur.
- **Réalisé :** raretés, objets de `rules`, ressources `base:medkit` et `base:antirad`, treize salles de § 9.12, bonus d'entrepôt pour les deux nouvelles ressources (champ facultatif `storage_bonus.extra_amounts`, Q-082), textes `fr` et `en`, dessins des salles et icônes dans `tools/art.py`, tests `tests/base_pack.rs`, abri de référence régénéré. La version du pack reste 0.1.0 (Q-017).

### T2.13 — Migration de sauvegarde (1 → 2)
- **Fichiers :** `save/mod.rs` (`SAVE_VERSION` 2), `save/migrations.rs`, `crates/core/tests/save_roundtrip.rs`, `crates/core/tests/fixtures/saves/v2_test_minimal.json`.
- **Acceptation :** `migrate_v1_to_v2` ajoute les champs de `GAME_RULES.md` § 9.13 ; la fixture `v1_test_minimal.json` se charge et donne le même hash que la partie de phase 1 rejouée puis complétée des défauts ; fixture v2 (avec un tombé, une grossesse, un enfant, un rapprochement) ; les `#[serde(default)]` provisoires sont retirés (chargement strict) ; abri de référence régénéré.
- **Réalisé :** `SAVE_VERSION` 2, `save/migrations.rs::migrate_v1_to_v2`, `#[serde(default)]` provisoires retirés (les champs `Option` absents restent lus comme vides, comme `room`), fixtures `v1_test_minimal.json` (inchangée, migrée) et `v2_test_minimal.json`, abri de référence régénéré. L'empreinte d'une nouvelle partie change avec le format ; le test de T2.03 la compare désormais sur le texte sans les nouveaux champs. Q-070 répondue.

### T2.13b — Performance hors ligne
- **Fichiers :** `systems/morale.rs`, `systems/family.rs`, `systems/training.rs`, `model/resident.rs`, `docs/PERFORMANCE.md` § 9.
- **Acceptation :** même hash après 24 h, tests inchangés, mesures avant et après documentées.
- **Réalisé :** − 18 % d'instructions (472 → 386 millions) ; le budget PC de 20 ms reste dépassé sur la machine de mesure, chargée (détail dans `PERFORMANCE.md` § 9).

### T2.14 — Pont phase 2
- **Fichiers :** `crates/godot/src/{convert,snapshot,tracker,queries,definitions}.rs`, `godot/tests/test_bridge_methods.gd`, `docs/ARCHITECTURE.md` § 6.
- **Acceptation :** chaque nouvelle commande et chaque nouvel événement converti et testé ; instantané : niveau, expérience et seuils, rareté, santé max, étape, grossesse, lien, entraînement des résidents, tombés (avec leur place), rapprochements ; définitions : raretés, `training`, `recruitment`, `rules` de la phase 2 ; requêtes de T2.02 à T2.10 exposées par `query` ; formats documentés.
- **Réalisé :** `residents.rs` (résidents et tombés), `fallen` dans l'instantané, `courtship` des salles, `trainees` du détail, `arrivals` du rapport hors ligne, requêtes `medkit_preview`, `antirad_preview`, `revive_cost`, `xp_progress`, `resident_rarity`, `training_status`, définitions de la phase 2, textes `error.<code>`, test de conversion de chaque `CommandError`. L'avance d'un entraînement ou d'un rapprochement, qui change à chaque pas, ne fait pas renvoyer un résident ou une salle.

### T2.15 — Interface : fiche du résident
- **Fichiers :** `godot/ui/resident_sheet/*`, `godot/ui/resident_list/*`, `godot/localization/ui.csv`, `godot/tests/test_resident_sheet.gd`.
- **Acceptation :** critères communs des tâches d'interface (T1.18 à T1.26) ; fiche : niveau et barre d'expérience, rareté (couleur), aptitudes effectives, santé et radiation, boutons trousse et anti-rad (aperçu de l'effet), renommer, expulser (confirmation) ; colonne et tri par niveau et rareté dans la liste.
- **Réalisé :** `ui/resident_sheet.gd` (`ResidentSheet`), `ui/rename_dialog.gd`, `ui/time_format.gd` (fichiers à plat comme le reste de `ui/`) ; la fiche s'ouvre depuis la liste et en touchant un résident dans la vue ; « Changer de salle » y ouvre l'`AssignDialog` de T1.31 (la sélection dans la liste ne l'ouvre plus directement) ; boutons de soin désactivés sans effet ou sans stock, expulsion désactivée pour un enfant ou une résidente enceinte ; liste : colonne « Rareté » triable par rang, nom dans la couleur de la rareté. Tests : `tests/test_resident_sheet.gd`.

### T2.16 — Interface : vie de l'abri
- **Fichiers :** `godot/shelter/*`, `godot/ui/*`, `godot/tests/test_family_and_training.gd`.
- **Acceptation :** critères communs ; progression de l'entraînement dans le panneau de salle ; couples (cœur au-dessus de la salle), grossesse, enfants (sprite réduit) ; radio (cycle et bonus de moral) ; notification des arrivées, naissances, passages de niveau ; corps des tombés dans leur salle, avec réanimer (coût) et retirer.
- **Réalisé :** `ui/room_life_section.gd` (entraînement, couple, radio, tombés dans le panneau de salle, qui défile), `shelter/room_marks.gd` (cœur, radio en attente d'une place), `shelter/fallen_layer.gd`, enfants réduits et grossesse dans `ResidentView`, `ui/arrival_screen.gd` et `ui/arrival_announcer.gd`, messages, textes flottants (`shelter/event_text.gd`) et cinq sons nouveaux, arrivées dans le rapport hors ligne ; une radio prête n'est plus collectée au toucher ; barre de ressources resserrée. Tests : `tests/test_family_and_training.gd`. Choix d'affichage notés en Q-090.

### T2.17 — Benchmarks de la phase 2
- **Fichiers :** `crates/core/tests/reference_save.rs`, `crates/core/benches/*`, `docs/PERFORMANCE.md`.
- **Acceptation :** l'abri de référence gagne des salles d'entraînement, une radio, des couples et des enfants ; tous les budgets de `docs/PERFORMANCE.md` § 3 tiennent (en particulier `bench_offline`, déjà à 90 % : mesure avant et après dans la PR) ; tout dépassement est une tâche `perf` dédiée avant T2.18.
- **Réalisé :** abri de référence de la phase 2 (`tests/reference_save.rs`, fixture régénérée), mesures avant et après dans `docs/PERFORMANCE.md` § 9. Tous les budgets tiennent sauf `bench_offline` (déjà dépassé avant sur la machine de mesure) : tâche T2.17b.

### T2.17b — Performance : rattrapage de 24 h
- **Fichiers :** `crates/core/src/*`, `docs/PERFORMANCE.md`.
- **Acceptation :** `./tools/bench.sh offline` sous 20 ms sur une machine au repos avec l'abri de référence de la phase 2, résultats de la simulation inchangés (mêmes hash et rapports) ; si le budget n'est pas atteignable, mesure sur l'appareil de référence et décision notée.
- **Réalisé :** `systems/steady.rs` (valeurs gardées pendant un rattrapage) ; 604 → 159 millions d'instructions et 33,7 → 10,0 ms sur l'abri de référence de la phase 3, résultats identiques (`PERFORMANCE.md` § 9).

### T2.18 — Playtest [CONCEPTION]
- **Acceptation :** 3 sessions d'au moins 1 heure sur une partie avancée (population 30) ; valeurs ajustées et reportées dans `GAME_RULES.md` § 9.12.

Tag de fin : `v0.2.0`.

## Phase 3 — L'équipement

Objectif : les résidents s'équipent d'armes et de tenues, l'abri recycle et fabrique. Règles : `docs/GAME_RULES.md` § 10 ; formats : `docs/DATA_FORMAT.md` § 13. Mêmes règles communes que la phase 2 (champs facultatifs, `save_version` 3 dans T3.09 seulement, commandes dans `prop_invariants.rs`, `test_minimal` complété).

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T3.00 | Spécifier les règles et les formats (`items/`, `recipes/`, `themes/`) [CONCEPTION] | phase 2 | done |
| T3.01 | Format des données de la phase 3 | T3.00, T2.18 | done |
| T3.02 | Objets et inventaire (capacité, recevoir, rendre) | T3.01 | done |
| T3.03 | Équiper : tenues sur les aptitudes, armes au combat | T3.02 | done |
| T3.04 | Ferraille et recyclage | T3.02 | done |
| T3.05 | Ateliers et fabrication | T3.04 | done |
| T3.06 | Plans | T3.05 | done |
| T3.07 | Thèmes de salles | T3.05 | done |
| T3.08 | Pack `base` de la phase 3 | T3.03, T3.06, T3.07 | done |
| T3.09 | Migration de sauvegarde (`save_version` 2 → 3) | T3.02 à T3.07 | done |
| T3.10 | Pont phase 3 | T3.09 | done |
| T3.11 | Interface : inventaire et équipement | T3.10 | done |
| T3.12 | Interface : ateliers, plans, thèmes | T3.10 | done |
| T3.13 | Benchmarks de la phase 3 | T3.08, T3.09 | done |
| T3.14 | Playtest et équilibrage de la phase 3 [CONCEPTION] | T3.11, T3.12, T3.13 | todo |

### T3.01 — Format des données de la phase 3
- **Fichiers :** `data/raw.rs` (`RawItem`, `RawRecipe`, `RawTheme`, `RawCrafting`, `RawEquipmentRules`), `data/defs.rs`, `data/convert*.rs`, `data/validate*.rs`, `data/registry.rs`, `data/loader.rs` (dossiers `items/`, `recipes/`, `themes/`), `schemas/` (`item`, `recipe`, `theme`), fixtures valides et invalides, `test_minimal` (une arme, une tenue, deux débris, un atelier `test:workshop`, deux recettes dont une avec plan, un thème).
- **Acceptation :** toutes les règles de `DATA_FORMAT.md` § 13 avec une variante de `DataErrorKind` et une fixture invalide chacune ; `Registry::items()`, `item()`, `recipes()`, `recipe()`, `themes()`, `theme()` ; le pack `base` de la phase 2 se charge sans changement.

### T3.02 — Objets et inventaire
- **Fichiers :** `model/item.rs` (`Item`, `ItemId` dans `ids.rs`), `systems/inventory.rs` (`receive`, `give_back`, capacité), `state.rs` (`items`), `state/cache.rs` (`inventory_capacity`) + tests.
- **Acceptation :** § 10.1 et § 10.2 ; capacité recalculée à la construction, l'amélioration, la fusion et la destruction ; recyclage automatique quand l'inventaire est plein (ferraille plafonnée) ; rendre au-delà de la capacité ; événements `ItemReceived`, `ItemScrapped { reason: inventory_full }` ; requêtes `inventory()` (objets rangés), `inventory_capacity()` ; commande de test `TestGiveItem { def }` (fonction `test-support`).

### T3.03 — Équiper
- **Fichiers :** `commands/equip_item.rs`, `commands/unequip_item.rs`, `model/resident.rs` (`weapon`, `outfit`), `queries.rs` (`effective_aptitude`), `systems/combat.rs`, `commands/evict_resident.rs`, `commands/dismiss_fallen.rs` + tests.
- **Acceptation :** § 10.3 et la table de § 10.9 ; échange avec rendu de l'ancien objet ; bonus plafonné à `bonus_max` (test avec deux bonus de 3 et 4 sur la même aptitude : + 5) ; effet immédiat sur la durée d'un cycle (valeur à la main) et sur le gain de santé du passage de niveau ; `dps_resident` à la main avec une arme 5 – 9 (1 000 + 100 × 3 + 14 × 500 = 8 300 milli-points) ; équipement rendu à l'expulsion et au retrait d'un corps, gardé par un tombé et un résident réanimé.

### T3.04 — Ferraille et recyclage
- **Fichiers :** `commands/scrap_item.rs` + tests.
- **Acceptation :** § 10.4 ; ferraille plafonnée avec `StorageFull` ; refus d'un objet équipé.

### T3.05 — Ateliers et fabrication
- **Fichiers :** `systems/crafting.rs` (emplacement 3, après `production`), `model/craft.rs`, `commands/start_craft.rs`, `commands/cancel_craft.rs`, `commands/collect.rs`, `commands/merge.rs`, `commands/destroy_room.rs`, `offline.rs` + tests.
- **Acceptation :** § 10.5 et la table de § 10.9 (erreurs dans l'ordre) ; durée à la main (atelier de 2 résidents d'aptitude 4, moral 75) ; mise à l'échelle quand les résidents changent ; pauses ; collecte refusée inventaire plein ; expérience `xp_per_craft` ; annulation qui rend coût et ingrédients ; pas de fusion ni de destruction avec un chantier ; chantiers hors ligne et `OfflineReport::crafts_ready` ; requêtes `craft_options(room)` (recettes, possible ou cause du refus) et `craft_status(room)`.

### T3.06 — Plans
- **Fichiers :** `systems/crafting.rs` (`grant_plan`), `state.rs` (`known_plans`), `commands/test_grant_plan.rs` (fonction `test-support`) + tests.
- **Acceptation :** § 10.6 ; recette à plan refusée (`plan_unknown`) puis acceptée après `TestGrantPlan` ; doublon converti en ferraille ; événements.

### T3.07 — Thèmes de salles
- **Fichiers :** `commands/set_room_theme.rs`, `model/room.rs` (`theme`), `state.rs` (`themes_owned`) + tests.
- **Acceptation :** § 10.7 ; possession par la collecte d'un chantier de thème ; refus pour un thème non possédé ou une salle non concernée ; thème gardé par la salle conservée à la fusion ; aucun effet sur les règles (hash identique à une partie sans thème, au champ `theme` près).

### T3.08 — Pack `base` de la phase 3
- **Fichiers :** `packs/base/{pack.json,resources.json}`, `items/`, `recipes/`, `themes/`, `rooms/{weapon_workshop,outfit_workshop,theme_workshop,storage}.json`, `localization/`, `assets/` (placeholders, `tools/make_placeholders.py` étendu aux objets et thèmes).
- **Acceptation :** valeurs de `GAME_RULES.md` § 10.11 au caractère près ; `validate` sans avertissement ; textes originaux ; `forbidden` passe.

### T3.09 — Migration de sauvegarde (2 → 3)
- **Fichiers :** `save/mod.rs` (`SAVE_VERSION` 3), `save/migrations.rs`, `tests/save_roundtrip.rs`, `tests/fixtures/saves/v3_test_minimal.json`.
- **Acceptation :** `migrate_v2_to_v3` (champs de § 10.10) ; la fixture v2 se charge (et, par la chaîne de migrations, la fixture v1) ; fixture v3 avec des objets équipés, un chantier et un thème ; défauts provisoires retirés ; abri de référence régénéré.

### T3.10 — Pont phase 3
- **Fichiers :** `crates/godot/src/*`, `godot/tests/test_bridge_methods.gd`, `docs/ARCHITECTURE.md` § 6.
- **Acceptation :** commandes et événements convertis et testés ; instantané : inventaire (objets rangés, capacité), équipement des résidents, chantiers, plans connus, thèmes possédés, thème des salles ; définitions : objets, recettes, thèmes, `crafting`, `inventory_bonus` ; requêtes de T3.02 à T3.07.
- **Réalisé :** instantané (`items`/`removed_items`, places, plans, thèmes, `theme` et `craft` des salles, `craft_progress`, `weapon`/`outfit` des résidents), requêtes `inventory`, `inventory_capacity`, `craft_options`, `craft_status`, `equip_preview` (nouvelle fonction d'affichage `queries::equip_preview`, pour la comparaison avant / après de T3.11), définitions `items`, `recipes`, `themes`, `crafting`, `inventory_bonus`, `rules.equipment`, `crafts_ready` au rapport d'absence et à l'écran de retour ; `test_equipment` fusionné dans `test_minimal` (Q-100) ; tests : `crates/godot/src/equipment_tests.rs`, `test_bridge_methods.gd`.

### T3.11 — Interface : inventaire et équipement
- **Fichiers :** `godot/ui/inventory/*`, `godot/ui/resident_sheet/*`, `godot/tests/test_inventory.gd`.
- **Acceptation :** critères communs des tâches d'interface ; inventaire filtré par genre et rareté, capacité affichée ; équiper par glisser-déposer ou bouton depuis la fiche ; comparaison des aptitudes avant / après ; recycler avec confirmation.
- **Réalisé :** `godot/ui/inventory/` (`InventoryScreen`, bouton « Inventaire » du bandeau, `EquipDialog` avec aptitudes avant / après par `equip_preview`, `EquipmentSection` sur la fiche, bonus affichés « 5 (+3) »), arme dessinée dans la main du résident, sons, textes flottants et notifications des événements de la phase 3, `game/item_defs.gd`. Équiper se fait par bouton (depuis la fiche ou l'inventaire), sans glisser-déposer. Test `godot/tests/test_inventory.gd`.

### T3.12 — Interface : ateliers, plans, thèmes
- **Fichiers :** `godot/ui/workshop/*`, `godot/shelter/room_view.gd`, `godot/tests/test_workshop.gd`.
- **Acceptation :** critères communs ; liste des recettes de l'atelier (coût, ingrédients possédés, cause du refus) ; progression et collecte ; annulation ; liste des plans connus ; choix du thème d'une salle et sprites de thème.
- **Réalisé :** `godot/ui/workshop/` (`WorkshopScreen`, `PlansScreen`, `ThemeScreen`), boutons « Atelier » et « Décor » du panneau de salle, état du chantier dans le panneau, sprite du thème et repère de fabrication prête sur la salle (clic : collecte), barre d'avancement du chantier. Test `godot/tests/test_workshop.gd`.

### T3.13 — Benchmarks de la phase 3
- **Fichiers :** `crates/core/tests/reference_save.rs`, `crates/core/benches/*`, `docs/PERFORMANCE.md`.
- **Acceptation :** l'abri de référence a 200 résidents équipés, 3 ateliers en fabrication et un inventaire plein ; budgets tenus (mesure avant et après de `bench_tick` et `bench_offline` dans la PR).

### T3.14 — Playtest [CONCEPTION]
- **Acceptation :** 3 sessions d'au moins 1 heure ; valeurs ajustées et reportées dans `GAME_RULES.md` § 10.11.

Tag de fin : `v0.3.0`.

## Phase 4 — L'extérieur

Objectif : les résidents explorent seuls, partent en quête en équipe et rapportent du butin. Règles : `docs/GAME_RULES.md` § 11 ; formats : `docs/DATA_FORMAT.md` § 14. Mêmes règles communes que la phase 2 (`save_version` 4 dans T4.13 seulement). Tout tirage passe par `SimRng` ; chaque tâche core a un test hors ligne (rattrapage) en plus des tests en jeu.

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T4.00 | Spécifier exploration, quêtes, combat, formats [CONCEPTION] | phase 3 | done |
| T4.01 | Format : ennemis, tables de butin, exploration, journal | T4.00, T3.14 | done |
| T4.02 | Format : lieux, quêtes, bureau, `max_count`, `rules` de l'extérieur | T4.01 | done |
| T4.03 | Tirage des tables de butin | T4.01 | done |
| T4.04 | Exploration : départ, tours, combat d'exploration, chute | T4.03 | done |
| T4.05 | Exploration : rappel, retour, arrivée, rapport hors ligne | T4.04 | done |
| T4.06 | Journal d'exploration (modèles de phrases) | T4.04 | done |
| T4.07 | Bureau du responsable, `max_count`, disponibilité des quêtes | T4.02 | done |
| T4.08 | Équipes de quête : départ, trajets, salles, dialogues, récompenses, abandon | T4.07, T4.03 | done |
| T4.09 | Combat de quête et coup critique | T4.08 | done |
| T4.10 | Accélérateur | T4.05, T4.08 | done |
| T4.11 | Pack `base` de la phase 4 | T4.06, T4.09 | done |
| T4.12 | Réanimation dehors et équipes décimées | T4.05, T4.09 | done |
| T4.13 | Migration de sauvegarde (`save_version` 3 → 4) | T4.03 à T4.12 | done |
| T4.14 | Pont phase 4 | T4.13 | done |
| T4.15 | Interface : exploration et journal | T4.14 | done |
| T4.16 | Interface : carte, quêtes, combat de quête | T4.14 | done |
| T4.17 | Benchmarks de la phase 4 | T4.11, T4.13 | done |
| T4.18 | Playtest et équilibrage de la phase 4 [CONCEPTION] | T4.15, T4.16, T4.17 | todo |

### T4.01 — Format : ennemis, tables de butin, exploration, journal
- **Fichiers :** `data/raw.rs` (`RawEnemy`, `RawLootTable`, `RawLootEntry`, `RawExploration`, `RawJournal`), `data/defs.rs`, `data/convert*.rs`, `data/validate*.rs` (cycles et profondeur des tables, marqueurs des textes), `data/loader.rs`, `data/registry.rs`, `schemas/`, fixtures valides et invalides, `test_minimal` (deux ennemis, trois tables, une exploration courte, un journal).
- **Acceptation :** règles de `DATA_FORMAT.md` § 14.1 à 14.4 (une variante de `DataErrorKind` et une fixture invalide par règle) ; durées décimales converties en `Ms` depuis le texte ; le pack `base` de la phase 3 se charge.

### T4.02 — Format : lieux, quêtes, bureau, `rules` de l'extérieur
- **Fichiers :** mêmes modules que T4.01 (`RawLocation`, `RawQuest`, `RawQuestRoom`, `RawDialogue`, `RawQuestOffice`, `max_count`, `RawOutside`, `RawQuests`, `RawAccelerator`), fixtures, `test_minimal` (un lieu, deux quêtes dont une avec dialogue, un bureau `test:office`).
- **Acceptation :** règles de § 14.5 et § 14.6 ; `residents_per_module` 0 accepté ; exactement une option par défaut ; cycles de `requires.quests` refusés.

### T4.03 — Tirage des tables de butin
- **Fichiers :** `systems/loot.rs` (`roll(table, fortune) -> LootResult`, `deliver`), tests.
- **Acceptation :** `GAME_RULES.md` § 11.2 ; poids ajustés calculés à la main (fortune 5, rang 1, poids 4 : `4 × 115 / 100 = 4`) ; ordre des tirages documenté et figé par un test (graine fixe, suite de résultats) ; tables imbriquées ; `deliver` reçoit les objets (inventaire, § 10.2), les plans (`grant_plan`) et les ressources (plafonnées) ; commande de test `TestRollLoot { table }`.

### T4.04 — Exploration : départ, tours, combat, chute
- **Fichiers :** `systems/exploration.rs` (emplacement 10), `model/expedition.rs`, `model/resident.rs` (`away`), `commands/start_exploration.rs`, `systems/consumption.rs`, `systems/morale.rs`, `systems/health.rs` + tests.
- **Acceptation :** § 11.0, 11.3 (tours dus par pas, en jeu et hors ligne identiques à pas égaux), 11.3.1 et 11.3.2 ; radiation à la main (endurance 5 : 571 milli-points) ; combat calculé par segments égal à la simulation seconde par seconde (test de propriété sur 256 combats) ; soins automatiques ; chute avec butin gardé ; les explorateurs ne consomment pas et ne régénèrent pas ; table de § 11.10 pour `StartExploration`.

### T4.05 — Exploration : rappel, retour, arrivée
- **Fichiers :** `systems/exploration.rs`, `commands/recall_explorer.rs`, `commands/clear_expedition_report.rs`, `offline.rs` + tests.
- **Acceptation :** § 11.4 ; durée du retour à la main (2 h 0 min 30 s dehors : retour de 3 615 000 ms) ; arrivée avec butin reçu (inventaire plein : recyclage), soins rendus au stock, rapport gardé ; `OfflineReport::explorers_returned` et `explorers_fallen` ; snapshot `insta` du rapport d'une nuit (8 h) avec un explorateur rappelé avant de partir.

### T4.06 — Journal
- **Fichiers :** `model/journal.rs`, `systems/exploration.rs` + tests.
- **Acceptation :** § 11.6 ; une entrée par genre dans un scénario fixe ; variante tirée à la création ; paramètres ; plafond et `dropped` ; requête `expedition_journal(resident)` ; aucun texte produit par le core.

### T4.07 — Bureau du responsable et disponibilité
- **Fichiers :** `commands/build_room.rs` (`room_limit_reached`), `queries/quests.rs` (`available_quests`, `quest_slots`), `state.rs` (`quests_done`) + tests.
- **Acceptation :** § 11.7 (bureau, disponibilité) ; `max_count` ; disponibilité selon la population maximale atteinte, le niveau du bureau, les quêtes faites et la répétition (test à `repeat_after_hours` − 1 pas et à l'échéance).

### T4.08 — Équipes de quête
- **Fichiers :** `systems/quests.rs` (emplacement 11), `model/quest_team.rs`, `commands/{start_quest,quest_choose,abandon_quest,quest_use_medkit}.rs` + tests.
- **Acceptation :** § 11.7 sans le combat (une quête sans ennemis de bout en bout) ; trajets, marche, dialogue avec choix, échéance et option par défaut, chance du test à la main (aptitude 6, difficulté 8 : 3 000) ; effets ; récompenses à l'arrivée ; abandon ; erreurs de § 11.10 dans l'ordre ; quête hors ligne de bout en bout.

### T4.09 — Combat de quête et coup critique
- **Fichiers :** `systems/quest_combat.rs`, `commands/{quest_target,quest_critical}.rs`, `queries/quests.rs` (`critical_window`) + tests.
- **Acceptation :** § 11.8 ; intervalles et dégâts à la main ; ordre des attaques à égalité ; cible choisie et par défaut ; expérience de victoire ; jauge et `CriticalReady` ; multiplicateur de l'exemple de § 11.8 (× 2,25) et coup parfait ; pas de critique hors ligne, soins automatiques hors ligne seulement ; combat identique à pas de 100 ms et de 60 s quand aucune commande n'arrive.

### T4.10 — Accélérateur
- **Fichiers :** `commands/use_accelerator.rs` + tests.
- **Acceptation :** § 11.9 ; coût à la main (31 min restantes : 2) ; chaque cible (retour, trajet, marche, chantier) ; refus pendant un combat ou un dialogue (`nothing_to_accelerate`).

### T4.11 — Pack `base` de la phase 4
- **Fichiers :** `packs/base/{pack.json,resources.json,exploration.json,journal.json}`, `enemies/`, `loot_tables/`, `locations/`, `quests/`, `rooms/warden_office.json`, `localization/`, `assets/` (placeholders).
- **Acceptation :** valeurs de `GAME_RULES.md` § 11.12 au caractère près ; textes du journal originaux (3 variantes par genre et par événement, `fr` et `en`) ; `validate` sans avertissement ; `forbidden` passe ; `simulate --hours 24` avec un explorateur (option `--explorers <n>` de la CLI ajoutée ici).

### T4.12 — Réanimation dehors et équipes décimées
- **Fichiers :** `commands/revive_resident.rs`, `commands/dismiss_fallen.rs`, `systems/exploration.rs`, `systems/quests.rs` + tests.
- **Acceptation :** § 11.0, 11.3.2, 11.7 (équipe décimée, membre réanimé qui rejoint l'équipe ou rentre seul) ; corps des membres tombés rendus au sas à l'arrivée de l'équipe.

### T4.13 — Migration de sauvegarde (3 → 4)
- **Fichiers :** `save/mod.rs` (`SAVE_VERSION` 4), `save/migrations.rs`, `tests/save_roundtrip.rs`, `tests/fixtures/saves/v4_test_minimal.json`.
- **Acceptation :** `migrate_v3_to_v4` (§ 11.11) ; chaîne v1 → v4 testée ; fixture v4 avec un explorateur en tours, un en retour, une équipe en combat (jauge, cible) et un dialogue en attente ; défauts provisoires retirés.

### T4.14 — Pont phase 4
- **Fichiers :** `crates/godot/src/*`, `godot/tests/test_bridge_methods.gd`, `docs/ARCHITECTURE.md` § 6.
- **Acceptation :** commandes (la cible de `UseAccelerator` comprise) et événements convertis et testés ; instantané : expéditions (phase, échéance, soins, nombre d'entrées de journal), équipes (phase, salle, combat : santés, prochaines attaques, jauges, `crit_ready_at`), quêtes faites ; requêtes `available_quests`, `expedition_journal`, `critical_window`, `accelerator_cost` ; définitions : ennemis, lieux, quêtes, journal.
- **Réalisé :** `crates/godot/src/outside.rs` (expéditions, équipes, butin, journal, rapport) ; `expeditions`, `teams`, `quests_done`, `away` des résidents et des tombés dans l'instantané (complet et incrémental) ; neuf requêtes (dont `departure_check` et `recall_duration`, ajoutées au core : `queries/outside.rs`) ; définitions des ennemis, lieux et quêtes. Les entrées du journal passent par la requête (l'instantané les compte seulement) ; les textes du journal sont ceux des packs, déjà donnés par `texts`.

### T4.15 — Interface : exploration et journal
- **Fichiers :** `godot/ui/exploration/*`, `godot/tests/test_exploration_ui.gd`.
- **Acceptation :** critères communs des tâches d'interface ; envoyer un résident (choix des soins emportés), liste des explorateurs (temps dehors, santé, radiation, butin), journal formaté depuis les modèles (`tr` et marqueurs), rappel, retour avec bilan ; accélérer le retour (coût affiché).
- **Réalisé :** `ui/exploration/` (bouton « Explorateurs » du HUD, dialogue de départ, choix du résident, liste, journal, butin au retour) ; glisser un résident au-dessus du sol ouvre le départ ; les résidents dehors ne sont plus dessinés ; tombés dehors réanimables depuis leur carte ; résumé hors ligne complété ; sons `depart` et `homecoming`. Le temps de jeu passe sous la barre des ressources (elle s'allonge avec l'accélérateur).

### T4.16 — Interface : carte, quêtes, combat
- **Fichiers :** `godot/ui/map/*`, `godot/ui/quest_combat/*`, `godot/tests/test_quests_ui.gd`.
- **Acceptation :** critères communs ; carte des lieux et quêtes disponibles ; composition de l'équipe ; suivi du trajet ; dialogue avec options ; combat : santés, cible au toucher, soins, indicateur de critique dessiné depuis `critical_window` (mi-cycle = parfait) ; abandon.
- **Réalisé :** `ui/map/` (carte, quêtes, équipe) et `ui/quest_combat/` (écran de quête, indicateur, annonce de fin) ; accès par le bureau et par un bouton « Quêtes » du HUD ; les cartes d'arrivée et de butin d'exploration attendent la fermeture de l'écran de quête. Corrigés au passage : le pont refusait (en s'arrêtant) un tableau GDScript typé dans une commande ; le message de porte détruite provoquait une erreur de format ; le bureau n'affiche plus de section de résidents. Survie des explorateurs : Q-140.

### T4.17 — Benchmarks de la phase 4
- **Fichiers :** `crates/core/tests/reference_save.rs`, `crates/core/benches/*`, `docs/PERFORMANCE.md`.
- **Acceptation :** l'abri de référence a 20 explorateurs (dont 10 dehors depuis 12 h) et 3 équipes en quête ; nouveau benchmark `bench_offline_outside` (24 h de 20 explorateurs) dans le budget du rattrapage ; `bench_tick` avec 3 combats de quête ; mesures dans la PR.

### T4.18 — Playtest [CONCEPTION]
- **Acceptation :** 3 sessions d'au moins 1 heure, dont une nuit hors ligne avec des explorateurs ; valeurs ajustées et reportées dans `GAME_RULES.md` § 11.12.

Tag de fin : `v0.4.0`.

## Phase 5 — Les compléments

Objectif : toutes les mécaniques restantes de la parité. Règles : `docs/GAME_RULES.md` § 12 ; formats : `docs/DATA_FORMAT.md` § 15. Mêmes règles communes que la phase 2 (`save_version` 5 dans T5.15 seulement). Aucune mécanique ne vend quoi que ce soit : tout se gagne en jeu (`docs/VISION.md`). Le core ne lit jamais l'horloge : la date vient de Godot (`SetCalendarDate`).

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| T5.00 | Spécifier les compléments [CONCEPTION] | phase 4 | done |
| T5.01 | Format : animaux, robots, caisses, entrées de butin, porte | T5.00, T4.18 | done |
| T5.02 | Format : objectifs, modes, saisons, visiteur | T5.01 | done |
| T5.03 | Animaux | T5.01 | done |
| T5.04 | Robots : placement, collecte, incidents, réparation | T5.01 | done |
| T5.05 | Robots : exploration | T5.04 | done |
| T5.06 | Caisses | T5.01 | done |
| T5.07 | Compteurs et objectifs quotidiens | T5.02, T5.06 | done |
| T5.08 | Succès | T5.07 | done |
| T5.09 | Modes de jeu et mode Survie | T5.02 | done |
| T5.10 | Visiteur rare | T5.02, T5.06 | done |
| T5.11 | Améliorations de la porte | T5.01 | done |
| T5.12 | Calendrier et saisons | T5.07 | done |
| T5.13 | Prévision des notifications (core) | T5.05 | done |
| T5.14 | Pack `base` de la phase 5 | T5.03 à T5.12 | done |
| T5.15 | Migration de sauvegarde (`save_version` 4 → 5) | T5.03 à T5.13 | done |
| T5.16 | Pont phase 5 | T5.15 | done |
| T5.17 | Interface : animaux, robots, caisses | T5.16 | done |
| T5.18 | Interface : objectifs, succès, visiteur, saisons, porte, choix du mode | T5.16 | done |
| T5.19 | Notifications du système (mobile) | T5.16, ADR-013 `accepted` | done (R.35 ; jamais essayé sur un appareil) |
| T5.20 | Benchmarks de la phase 5 | T5.14, T5.15 | done |
| T5.21 | Playtest et équilibrage de la phase 5 [CONCEPTION] | T5.17, T5.18, T5.20 | todo |
| T5.22 | Audit de parité complet [CONCEPTION] | T5.21 | done (R.13, sur le code, sans attendre T5.21 ; rien n'est encore `verified` en jeu) |

### T5.01 — Format : animaux, robots, caisses, butin, porte
- **Fichiers :** `data/raw.rs` (`RawPet`, `RawRobot`, `RawCrate`, entrées `resident`, `robot`, `crate` des tables, `rewards.crates`, `RawDoor`, `RawRobotsRules`, `RawCratesRules`), `data/defs.rs`, `data/convert*.rs`, `data/validate*.rs`, `data/loader.rs`, `data/registry.rs`, `schemas/`, fixtures, `test_minimal` (un animal, un robot, une caisse, `door` du sas).
- **Acceptation :** règles de `DATA_FORMAT.md` § 15.1 à 15.3 et `door` de § 15.7 ; caisses qui se contiennent refusées ; le pack `base` de la phase 4 se charge.

### T5.02 — Format : objectifs, modes, saisons, visiteur
- **Fichiers :** mêmes modules (`RawObjective`, `RawModes`, `RawSeason`, `RawObjectivesRules`, `RawVisitor`), `ids` des compteurs (`StatKey`, analyse de `stat`), fixtures, `test_minimal` (deux objectifs quotidiens, un succès, deux modes, une saison qui passe le nouvel an).
- **Acceptation :** règles de § 15.4 à 15.7 ; `stat` analysé en genre et identifiant (genres inconnus et identifiants refusés) ; `MM-DD` validé.

### T5.03 — Animaux
- **Fichiers :** `model/item.rs` (`bonus`), `model/resident.rs` (`pet`), `commands/equip_item.rs`, `systems/pets.rs` (fonctions d'effet, sans `tick`) et chaque point d'application de la table de `GAME_RULES.md` § 12.1 (`progression`, `production`, `crafting`, `training`, `combat`, `exploration`, `quest_combat`, `health`, `family`) + tests.
- **Acceptation :** valeur tirée à la réception ; un test par ligne de la table de § 12.1 avec la valeur à la main (exemple : cycle de 30 000 ms, deux résidents dont un avec `production_speed` 0,10 : `v_moyen` 500, `30 000 × 10 000 / 10 500 = 28 572` ms vers le haut) ; `Pregnancy::father_pet_bonus`.

### T5.04 — Robots : placement, collecte, incidents, réparation
- **Fichiers :** `model/robot.rs` (`RobotId` dans `ids.rs`), `systems/robots.rs` (emplacement 3 et 9), `commands/{place_robot,repair_robot}.rs`, `systems/combat.rs` + tests.
- **Acceptation :** § 12.2 (placement, un par étage, collecte périodique de la salle prête la plus à gauche, aucune collecte hors ligne, combat avec et sans résident, robot cassé, réparation) ; limite `max_count` et conversion en piles ; commande de test `TestGiveRobot { def }`.

### T5.05 — Robots : exploration
- **Fichiers :** `systems/robots.rs` (emplacement 10), `commands/{send_robot,recall_robot}.rs` + tests.
- **Acceptation :** tours de piles, retour automatique à `max_hours`, rappel, arrivée ; hors ligne identique à pas égaux ; `RobotReturned`.

### T5.06 — Caisses
- **Fichiers :** `systems/crates.rs` (`receive_crate`), `systems/loot.rs` (nouvelles entrées), `commands/open_crate.rs`, `state.rs` (`crates`) + tests.
- **Acceptation :** § 12.3 ; garantie de rang (test qui force la dernière carte) ; résident sans place converti ; robot au-delà de la limite converti ; caisse dans une caisse ajoutée sans ouverture ; ordre des tirages figé par un test ; commande de test `TestGiveCrate { crate }`.

### T5.07 — Compteurs et objectifs quotidiens
- **Fichiers :** `systems/objectives.rs` (emplacement 12 : `stats`, `objectives`), `model/objective.rs`, `simulation.rs` (lecture des événements des commandes), `systems/mod.rs` (début des événements du pas dans `TickContext`), `commands/{claim_objective,reroll_objective}.rs`, nouvel événement `ExplorationRoundPlayed` + tests.
- **Acceptation :** chaque ligne de la table des compteurs de § 12.4 (un test par genre) ; compteurs mis à jour par une commande et par un pas, et hors ligne ; tirage des emplacements (filtres, pas de doublon, cible au pas) ; récompense et nouveau tirage ; délai du nouveau tirage ; emplacements vides remplis au premier pas d'une sauvegarde migrée.

### T5.08 — Succès
- **Fichiers :** `systems/objectives.rs` (`achievements`) + tests.
- **Acceptation :** obtention unique, récompense, `AchievementUnlocked` ; succès atteint hors ligne obtenu pendant le rattrapage.

### T5.09 — Modes de jeu et mode Survie
- **Fichiers :** `simulation.rs` (`NewGameOptions`), `state.rs` (`mode`), `systems/modes.rs` (accès aux modificateurs) et les points d'application de § 12.5 + tests.
- **Acceptation :** un test par modificateur (valeurs à la main : incident 0,15 × 1,5 = 2 250 `Bp`) ; mort définitive en Survie ; mode gardé par la sauvegarde ; `new_game` sans option : mode par défaut (hash inchangé pour `test_minimal` sans `modes.json`).

### T5.10 — Visiteur rare
- **Fichiers :** `systems/visitor.rs` (emplacement 12), `commands/catch_visitor.rs` + tests.
- **Acceptation :** § 12.6 ; chance à la main ; pas hors ligne, ni pendant un raid ou la grâce ; départ à l'échéance ; récompense avec mode et saison.

### T5.11 — Améliorations de la porte
- **Fichiers :** `commands/upgrade_room.rs`, `systems/raids.rs` + tests.
- **Acceptation :** § 12.7 ; amélioration du sas permise avec `door`, refusée sans (`not_upgradable`, test de la phase 1 gardé) et pendant un raid ; santé de la porte selon le niveau.

### T5.12 — Calendrier et saisons
- **Fichiers :** `commands/set_calendar_date.rs`, `systems/seasons.rs` (`is_active`, occurrence), `state.rs` (`calendar`, `season_gifts`, `active_seasons`) + tests.
- **Acceptation :** § 12.8 ; validation des dates (29 février des années bissextiles) ; saison qui passe le nouvel an (occurrence du 3 janvier = année précédente) ; cadeau une fois par occurrence ; thèmes possédés ; objectifs de saison dans le tirage ; aucune lecture d'horloge dans le core (`clippy.toml` le garantit déjà).

### T5.13 — Prévision des notifications
- **Fichiers :** `queries/notifications.rs` + tests.
- **Acceptation :** § 12.9 ; un test par genre ; aucune modification de l'état (hash avant et après).

### T5.14 — Pack `base` de la phase 5
- **Fichiers :** `packs/base/{pack.json,modes.json}`, `items/` (animaux), `robots/`, `crates/`, `loot_tables/` (tables de caisse), `objectives/`, `seasons/`, `themes/lanterns.json`, `rooms/entrance.json`, `localization/`, `assets/`.
- **Acceptation :** valeurs de `GAME_RULES.md` § 12.13 au caractère près ; textes originaux, aucun nom de fête réelle protégé ni terme de `CLAUDE.md` § 2 ; `validate` sans avertissement ; `forbidden` passe.

### T5.15 — Migration de sauvegarde (4 → 5)
- **Fichiers :** `save/mod.rs` (`SAVE_VERSION` 5), `save/migrations.rs`, `tests/save_roundtrip.rs`, `tests/fixtures/saves/v5_test_minimal.json`.
- **Acceptation :** `migrate_v4_to_v5` (§ 12.12) ; chaîne v1 → v5 ; fixture v5 avec un robot sur un étage, un autre dehors, des caisses, des objectifs en cours, un visiteur, une date et une saison active ; défauts provisoires retirés.

### T5.16 — Pont phase 5
- **Fichiers :** `crates/godot/src/*`, `godot/tests/test_bridge_methods.gd`, `docs/ARCHITECTURE.md` § 6.
- **Acceptation :** commandes et événements convertis et testés ; `new_game(seed, mode)` ; instantané : robots, caisses, objectifs (progrès, cible), succès, visiteur, saisons actives et `decor`, mode ; requête `notification_forecast` ; définitions : animaux, robots, caisses, objectifs, modes, saisons.

### T5.17 — Interface : animaux, robots, caisses
- **Fichiers :** `godot/ui/pets/*`, `godot/ui/robots/*`, `godot/ui/crates/*`, `godot/tests/test_phase5_items.gd`.
- **Acceptation :** critères communs des tâches d'interface ; animal à côté de son résident ; robots sur leur étage, envoi et rappel ; ouverture de caisse carte par carte (animation, résultats du core) ; aucun bouton d'achat nulle part.

### T5.18 — Interface : objectifs, succès, visiteur, saisons, porte, mode
- **Fichiers :** `godot/ui/objectives/*`, `godot/ui/new_game/*`, `godot/shelter/*`, `godot/platform/calendar.gd` (date locale envoyée au core), `godot/tests/test_phase5_ui.gd`.
- **Acceptation :** critères communs ; objectifs et succès ; visiteur cliquable dans sa salle ; décorations de saison selon `decor` ; amélioration de la porte dans le panneau du sas ; choix du mode à la nouvelle partie, un seul emplacement de sauvegarde en Survie ; `SetCalendarDate` au lancement, après un rattrapage et au changement de jour.

### T5.19 — Notifications du système
- **Fichiers :** `godot/platform/notifications.gd`, greffon selon ADR-013, `godot/tests/test_notifications.gd`.
- **Acceptation :** ne démarre qu'avec ADR-013 `accepted` ; notifications programmées depuis `notification_forecast` au passage en arrière-plan et annulées au retour ; réglages par genre ; permission Android demandée une fois ; sans effet sur PC.

### T5.20 — Benchmarks de la phase 5
- **Fichiers :** `crates/core/tests/reference_save.rs`, `crates/core/benches/*`, `docs/PERFORMANCE.md`.
- **Acceptation :** abri de référence avec animaux, 5 robots, objectifs et saison active ; tous les budgets tenus ; mesures dans la PR.

### T5.21 — Playtest [CONCEPTION]
- **Acceptation :** 3 sessions d'au moins 1 heure, dont une en Survie ; valeurs ajustées et reportées dans `GAME_RULES.md` § 12.13.

### T5.22 — Audit de parité [CONCEPTION]
- **Acceptation :** chaque ligne de `docs/PARITY.md` vérifiée en jeu face à Fallout Shelter et passée à `verified`, ou une tâche ouverte pour l'écart ; mécaniques manquantes ajoutées à `PARITY.md`.

**Fin de la parité :** toutes les lignes de `docs/PARITY.md` sont `verified`. Tag `v1.0.0`.

---

## Préparation de la sortie

Objectif : le jeu des phases 1 à 5 est prêt à être distribué. Aucune nouvelle règle de jeu.

| ID | Tâche | Dépend de | Statut |
|---|---|---|---|
| R.01 | Marge du rattrapage hors ligne : `offline_24h` à 80 % du budget PC au plus, mêmes résultats | T5.20 | done (15,6 ms, 78 %) |
| R.02 | Requêtes par image : objectifs et robots recalculés sur changement ; « Qui prend ? » et première ouverture de l'inventaire sous 16 ms | T5.17, T5.18 | done |
| R.03 | Format des nombres selon la langue (virgule décimale en français) | T5.18 | done |
| R.04 | Cibles tactiles de 48 px au moins à l'échelle de référence | T1.56, T5.18 | done |
| R.05 | Tutoriel d'accueil, sautable, avançant sur les événements de la simulation | R.03, R.04 | done |
| R.06 | Stabilité des sauvegardes : écriture atomique, copie de secours, fichier corrompu | T5.15 | done |
| R.07 | Pics d'image à l'ouverture : l'image qui suit « Qui prend ? », l'inventaire et « objets pour ce résident » sous 16 ms (PC) | R.02 | done |
| R.08 | Tailles de texte grande et très grande : aucun débordement ni texte coupé sur les écrans et dialogues, en fr et en ; test | R.04 | done |
| R.09 | Builds bureau : export Linux x86_64 vérifié (`tools/export_desktop.sh`), préréglage et cible Windows préparés | R.06 | done |
| R.10 | Équilibrage sur parties longues (1, 3, 7, 30 jours, joueur automatique) : rapport `docs/BALANCE.md`, réglages proposés | R.01 | done |
| R.11 | Mentions et licences tierces : `THIRD_PARTY_NOTICES.md` généré, affiché dans les Crédits | R.08 | done |
| R.12 | Équilibrage : décisions de Q-181 à Q-185 (cycles, plafond de population, piles, déblocages), mesures avant et après dans `docs/BALANCE.md` | R.10 | done |
| R.13 | Audit de parité (T5.22) : statut réel et preuve de chaque ligne de `docs/PARITY.md`, liste des manques | R.12 | done |
| R.14 | Playtest : sexes visibles (silhouettes, symbole) et couples du dortoir (progression, lien, grossesses, raison quand rien ne se passe) | R.13 | done |
| R.15 | Playtest : menu de construction en carrousel au bas de l'écran, salles débloquées d'abord, explication et « Construire » au-dessus | R.14 | done |
| R.16 | Playtest : les résidents marchent d'une salle à l'autre et prennent le monte-charge (cabine animée), option « Animations réduites » | R.15 | done |
| R.17 | Parité : vente d'objets (P-208), `sell_item`, valeur par rareté, bouton « Vendre » | R.16 | done |
| R.18 | Parité : quêtes du jour (rotation par le calendrier) et au moins 15 quêtes de plus (P-305, P-310) ; `save_version` 6 | R.17 | done |
| R.19 | Parité : menaces variées : second type de pillards, nuisibles du bord et des profondeurs (P-019, P-026, P-027) | R.18 | done |
| R.20 | Parité : résidents légendaires nommés, uniques (P-309) | R.19 | done |
| R.21 | Parité : salle à deux ressources (P-114) | R.20 | done |
| R.22 | Rattrapage hors ligne : mesure en instructions (`tools/bench_instructions.sh`), au plus 0fe0ff7 + 5 %, temps médian à 80 % du budget PC au plus, mêmes résultats | R.21 | done (153 millions d'instructions, − 15 % ; environ 15 ms, 75 %) |
| R.23 | Carte des quêtes lisible : étiquettes sans chevauchement, icônes plus grandes, défilement, cibles de 48 px ; test en fr et en | R.22 | done |
| R.24 | Contrôle visuel des nouveautés de R.17 à R.21 en fr et en, textes normaux et très grands ; débordements corrigés | R.23 | done |
| R.25 | Parité : nom de l'abri (P-116), saisi à la nouvelle partie, montré et modifiable depuis le menu ; `save_version` 7 | R.24 | done |
| R.26 | Parité : apparence des résidents (P-115) dans l'état, salon de coiffure, écran avec aperçu | R.25 | done |
| R.27 | Quêtes hebdomadaires (Q-211, option 2), au moins 6 dans le pack, écran des quêtes et carte | R.26 | done |
| R.28 | Très grands textes : cartes de l'inventaire et panneau du jardin hydroponique | R.27 | done |
| R.29 | Mortalité en `sessions` : au plus 15 morts de médiane au jour 30, aucune graine au-delà de 40, par les données du pack ou le joueur automatique | R.28 | done (10 de médiane, 7 à 19) |
| R.30 | Panneau du salon de coiffure : ce que fait la salle, prix d'un changement, résidents concernés ; test | R.29 | done |
| R.31 | Carte des quêtes : badge « Semaine » sans chevauchement avec les lieux et les noms ; test | R.30 | done |
| R.32 | Très grands textes : revue de chaque écran à cartes ou listes (fr et en), textes coupés, chevauchements et boutons de moins de 48 px corrigés | R.31 | done |
| R.33 | Avertir avant une expédition ou une quête risquée : requête du core, seuils dans les données du pack, confirmation quand le risque est élevé | R.32 | done |
| R.34 | Licence (ADR-005, Q-001) : textes GPL-3.0-or-later et CC-BY-SA 4.0, mentions et écran Crédits | R.29 | done |
| R.35 | Notifications locales Android (T5.19, ADR-013 option 1) : greffon du dépôt, `platform/notifications.gd`, options | R.34 | done |
| R.36 | APK installable dès Android 9 (API 28) et sur les émulateurs x86_64 (BlueStacks) ; permission des notifications selon la version d'Android (Q-250) | R.35 | done |
| R.37 | Temps de jeu masqué par défaut, option « Afficher le temps de jeu » ; rien ne se décale mal sans lui ni avec lui | R.36 | done |
| R.38 | Tutoriel, étape 5 : un résident se présente tout de suite à la porte (commande du core, une fois par partie) | R.37 | done |
| R.39 | Défauts connus : messages en mode construction, raison du choix d'explorateur, liste des résidents en très grand texte, panneau du bureau | R.38 | done |
| R.40 | Contrôle final de R.37 à R.39 : captures fr et en, tailles normale et très grande ; `CHANGELOG.md` et état de `CLAUDE.md` | R.39 | done |
| R.41 | Le sas débouche physiquement dehors (affichage seulement) ; départs, retours, visiteurs, arrivants et pillards passent par la sortie | R.40 | done |
| R.42 | Barre des ressources groupée par type (`hud_groups` des packs) ; alerte à 0 pour les seules ressources de l'abri ; sas jamais caché par la barre | R.41 | done |
| R.43 | Captures fr et en, tailles normale et très grande, zoom éloigné ; `CHANGELOG.md` et état de `CLAUDE.md` | R.42 | done |
| R.44 | Aperçu d'une amélioration avant de payer : requête du core `upgrade_preview`, dialogue « maintenant → après » avec l'art du niveau suivant, confirmation | R.41 | done |
| R.45 | Contrôle visuel de R.44 : captures fr et en, tailles normale et très grande (production, dortoir, entrepôt) ; défauts corrigés | R.44 | done |
| R.46 | Personnages : silhouettes (tête, torse, bras, jambes, chaussures, contour), coiffures et barbe lisibles, yeux qui clignent, visage selon le moral, ombre au sol, figure simplifiée de loin ; test | R.41 | done |
| R.47 | Animations : marche réglée sur la distance, demi-tour, attentes variées (regarder, s'étirer, bâiller, discuter), un geste par genre de salle, sommeil au dortoir la nuit, cabine, porté et reposé ; test et mesure à 200 résidents | R.46 | done |
| R.48 | Contrôle visuel de R.46 et R.47 : planches de contact de chaque animation (zooms normal et éloigné), captures fr en tailles normale et très grande ; défauts corrigés ; `CHANGELOG.md` et état de `CLAUDE.md` | R.47 | done |
| R.49 | Effets (affichage seulement) : icônes d'une collecte volant vers la barre du haut, braises, fumée après un incendie, poussière des travaux, lampe d'urgence, secousse de la caméra, halo d'une production prête ; nombres bornés ; option « Réduire les effets et les secousses » | R.45 | done |
| R.50 | Lumière et ambiance : halos chauds ou froids par salle, salles sans énergie qui clignotent, jour et nuit en surface (horloge d'affichage tirée du temps de jeu, Q-300), lampadaires ; alerte de pénurie rétablie pour un pack sans groupe qui alerte | R.49 | done |
| R.51 | Contrôle visuel de R.49 et R.50 : planches d'images, captures fr normale et très grande, mesure des images ; `CHANGELOG.md` | R.50 | done |
| R.52 | Retours de revue sur les personnages : arme montrée seulement quand elle sert, une seule horloge d'affichage, dormeurs sur les lits peints, écart entre résidents et file d'attente, `work_gesture` des salles (serre, hydroponie), portraits non coupés ; tests | R.48, R.51 | done |
| R.53 | Contrôle visuel de R.52 : planches du sommeil, de la sortie armée, de l'arrosage et de la foule du sas, captures fr normale et très grande ; `CHANGELOG.md` | R.52 | done |
| R.54 | Interface plus vivante (affichage seulement) : compteur de la barre qui monte à l'arrivée des icônes, transitions d'ouverture et de fermeture, boutons (enfoncement, sons confirmer et annuler), messages qui glissent, jauges et chiffres des fiches animés ; tout est immédiat avec « Réduire les effets » | R.49 | done |
| R.55 | Contrôle visuel de R.54 : planches d'images (panneau, dialogue et fond assombri, bouton, messages, collecte), captures fr et en en tailles normale et très grande ; défaut corrigé (un message neuf croisait les précédents) ; `CHANGELOG.md` | R.54 | done |
| R.56 | Art des salles par niveau (bricolé, réparé, bien équipé), salles réunies dessinées comme une seule pièce avec une annexe au milieu ; dortoir en veilleuse la nuit ; test | R.51 | done |
| R.57 | Contrôle visuel de R.56 : planches par salle (niveaux 1 à 3, une et trois largeurs), aperçu d'amélioration, captures fr de jour et de nuit ; mesure des images ; `CHANGELOG.md` | R.56 | done |
| R.58 | Combats lisibles (affichage seulement) : les résidents d'une salle en incident font face et frappent (arme ou poings, seau contre le feu), les menaces ont leurs poses, coups et recul, chiffres de dégâts, barres de vie, coups des pillards sur la porte puis entrée et passage de salle en salle, chute et relèvement, cri de victoire ; tests | R.52 | done |
| R.59 | Contrôle visuel de R.58 sur des raids et incidents réellement simulés : planches d'images, captures fr normale et très grande, coût avec 22 combattants ; `CHANGELOG.md` | R.58 | done |
| R.60 | Démarrage et titre : image de démarrage au mot-symbole du projet, écran titre animé (ruines de 1987 au crépuscule, coupe d'un petit abri habité, poussière), version, fondu vers la partie ; immobile avec « Réduire les effets » | R.57 | done |
| R.61 | Identité sonore : thème du titre, ambiance de l'abri et musique de combat originaux et reproductibles (`tools/make_music.py`), fondus enchaînés titre, abri, combat sur le bus de la musique ; test | R.60 | done |
| R.62 | Préparation du magasin : icône adaptative lisible à 48 px, `store/` (icône 512, image 1024 × 500, huit captures fr et en du jeu réel, descriptions, notes de version), nom et version des exports vérifiés | R.60 | done |
| R.63 | Revue des panneaux et fenêtres : aperçu d'amélioration en grand, messages au-dessus des écrans, vignettes de construction, listes vides, icônes des montants, alignements ; tests | R.54 | done |
| R.64 | Contrôle visuel de R.63 : captures de chaque écran en fr et en, tailles normale et très grande, planches avant/après ; `CHANGELOG.md` | R.63 | done |
| R.65 | Guide du modding pour un non-développeur (`docs/MODDING.md` et sa traduction) : tutoriel, erreurs, installation, limites, référence des fichiers | R.57 | done |
| R.66 | Packs d'exemple `examples/mods/` et tests qui les valident avec `base` et comparent le tutoriel à leurs fichiers | R.65 | done |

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
