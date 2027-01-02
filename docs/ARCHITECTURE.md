# Architecture

## 1. Vue d'ensemble

```
┌──────────────────────────────────────────────────────────────┐
│ godot/  Projet Godot : scènes, UI, rendu, entrées, audio     │
│         GDScript typé. Aucune règle de jeu.                  │
│   lit des instantanés ──────┐        envoie des commandes    │
└─────────────────────────────│────────────────────│───────────┘
                              ▼                    ▼
┌──────────────────────────────────────────────────────────────┐
│ crates/godot  openshelter-godot (GDExtension, godot-rust)    │
│   Pont fin : traduit Dictionary <-> types Rust. Aucune règle.│
└─────────────────────────────│────────────────────────────────┘
                              ▼
┌──────────────────────────────────────────────────────────────┐
│ crates/core  openshelter-core (Rust pur, déterministe)       │
│   Simulation ── GameState ── systems ── SimRng ── Registry   │
└─────────────────────────────▲────────────────────────────────┘
                              │ chargement et validation
┌─────────────────────────────┴────────────────────────────────┐
│ packs/  JSON + assets          schemas/ générés depuis Rust  │
└──────────────────────────────────────────────────────────────┘
        crates/cli  openshelter-cli : valide les packs, génère
        les schémas, simule sans affichage, cherche les termes interdits
```

Trois règles structurent tout le projet :
1. **`openshelter-core` ne dépend pas de Godot.** Il compile et se teste avec `cargo test`, sans moteur, sans fenêtre.
2. **Godot ne contient aucune règle de jeu.** Il envoie des commandes et affiche ce que la simulation renvoie.
3. **Le contenu vient des packs.** Le code manipule des identifiants (`base:generator`), jamais des noms en dur.

## 2. Arborescence

```
openshelter/
├── CLAUDE.md                     règles pour les agents
├── README.md, CHANGELOG.md, CREDITS.md, LICENSE
├── Cargo.toml                    workspace Cargo
├── Cargo.lock                    versionné
├── rust-toolchain.toml           version exacte de Rust
├── clippy.toml                   types interdits (HashMap…), seuils
├── rustfmt.toml
├── deny.toml                     licences et sources autorisées (cargo-deny)
├── .godot-version                version exacte de Godot
├── gdlintrc, gdformatrc          configuration de gdtoolkit (addons exclus)
├── requirements-dev.txt          outils Python figés (gdtoolkit)
├── crates/
│   ├── core/                     openshelter-core (bibliothèque)
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs            exports publics, attributs de lint
│   │   │   ├── simulation.rs     point d'entrée : advance(), apply(), drain_events()
│   │   │   ├── state.rs          GameState : tout l'état sauvegardable
│   │   │   │   └── cache.rs      Cache non sauvegardé (grille, capacités, distances)
│   │   │   ├── rng.rs            SimRng (ChaCha8, état sérialisable)
│   │   │   ├── units.rs          types Milli, Ms, Bp et leurs opérations
│   │   │   ├── ids.rs            ContentId, RoomId, ResidentId…
│   │   │   ├── constants.rs      constantes techniques (pas de gameplay)
│   │   │   ├── events.rs         enum SimEvent
│   │   │   ├── error.rs          CommandError, DataError, SaveError (thiserror)
│   │   │   ├── test_support.rs   utilitaires de test (fonction Cargo `test-support`)
│   │   │   ├── commands/         enum Command + un module par commande
│   │   │   ├── model/            Room, Resident, Grid, Incident…
│   │   │   ├── systems/          un module par système de règles
│   │   │   ├── data/
│   │   │   │   ├── mod.rs        load_packs() : enchaîne les étapes ci-dessous
│   │   │   │   ├── raw.rs        structures serde = format JSON des packs
│   │   │   │   ├── defs.rs       définitions validées (RoomDef…)
│   │   │   │   ├── loader.rs     lecture des packs sur le disque (seul accès disque du core)
│   │   │   │   ├── order.rs      tri des packs par dépendances
│   │   │   │   ├── convert.rs    conversion raw -> defs (unités, identifiants)
│   │   │   │   ├── validate.rs   règles de validation croisées
│   │   │   │   └── registry.rs   contenu chargé, accès par identifiant
│   │   │   └── save/
│   │   │       ├── codec.rs      GameState <-> JSON
│   │   │       └── migrations.rs montée de version des sauvegardes
│   │   ├── tests/                tests d'intégration (scénarios, déterminisme)
│   │   │   └── fixtures/packs/   petits packs de test
│   │   └── benches/              benchmarks criterion (budgets : tools/bench.sh)
│   │       ├── common/mod.rs     registre base, abri de référence, réglages criterion
│   │       └── fixtures/         reference_save.json (généré par tests/reference_save.rs)
│   ├── cli/                      openshelter-cli (binaire)
│   │   └── src/main.rs           sous-commandes : validate, schema, simulate, forbidden
│   └── godot/                    openshelter-godot (cdylib GDExtension)
│       └── src/
│           ├── lib.rs            point d'entrée de l'extension
│           ├── bridge.rs         classe SimulationBridge exposée à Godot
│           ├── session.rs        état du pont et appels au core, sans type Godot
│           ├── snapshot.rs       forme JSON de la partie (salles, incidents, stocks)
│           ├── residents.rs      forme JSON des résidents et des tombés
│           ├── tracker.rs        instantané incrémental (comparaison avec le dernier envoi)
│           ├── queries.rs        méthode query : requêtes du core par nom (queries/life.rs : phase 2)
│           ├── definitions.rs    forme JSON des définitions des packs (definitions/life.rs : phase 2)
│           └── convert.rs        conversions Dictionary <-> types core
├── godot/                        projet Godot
│   ├── project.godot
│   ├── openshelter.gdextension   chemins vers les bibliothèques compilées
│   ├── addons/gut/               GUT, version figée (ADR-010), non modifié
│   ├── main.tscn / main.gd       possède le SimulationBridge, boucle principale
│   ├── game_events.gd            bus de signaux (autoload GameEvents)
│   ├── shelter_view/             rendu de l'abri
│   ├── ui/                       écrans, panneaux, menus
│   ├── camera/, audio/
│   ├── platform/                 sauvegarde disque, notifications, temps réel
│   ├── localization/             textes de l'interface
│   └── tests/                    tests GUT de fumée (affichage)
├── packs/
│   └── base/                     contenu provisoire neutre
├── schemas/                      JSON Schema générés (ne pas éditer à la main)
├── tools/                        check.sh, test.sh, build.sh, bench.sh
└── docs/
```

Un nouveau crate ou un nouveau dossier de premier niveau exige un ADR.

## 3. La simulation (`openshelter-core`)

### 3.1 API publique

```rust
pub struct Simulation { /* registry, state, rng, events, accumulator */ }

impl Simulation {
    pub fn new_game(registry: Arc<Registry>, seed: u64, options: NewGameOptions) -> Result<Self, DataError>;
    pub fn from_save(registry: Arc<Registry>, save: SaveFile) -> Result<Self, SaveError>;
    pub fn advance(&mut self, delta: Ms);                         // fait avancer le temps
    pub fn apply(&mut self, command: Command) -> Result<(), CommandError>;
    pub fn drain_events(&mut self) -> Vec<SimEvent>;             // récupère et vide les événements
    pub fn state(&self) -> &GameState;                           // lecture seule
    pub fn catch_up(&mut self, offline: Ms) -> OfflineReport;    // progression hors ligne
    pub fn to_save(&self) -> SaveFile;
}
```

Le pont Godot n'appelle **que** ces méthodes (et les fonctions de requête de § 3.10). Les systèmes ne sont pas publics hors du crate.

État d'implémentation (T0.09) : `new_game`, `advance`, `apply`, `drain_events` et `state` existent, ainsi que les accesseurs en lecture `registry()` et `rng()`. `from_save` et `to_save` (avec `SaveFile` et `SaveError`) existent depuis T1.15, `catch_up` (avec `OfflineReport`) depuis T1.16. `new_game` crée un `GameState` avec le temps à 0, les stocks de `rules.starting_stock` et `rules.starting_cells` dans la ressource `rules.currency` ; il ne peut pas encore échouer (le `Result` est gardé pour les tâches suivantes). Le reste de temps de `advance` (moins d'un pas) est gardé dans `Simulation`, hors de `GameState`.

### 3.2 Le pas de simulation
- Pas fixe de **100 ms** (`constants::TICK`).
- `advance(delta)` accumule le temps, exécute autant de pas que nécessaire, garde le reste.
- Godot appelle `advance()` depuis `_process()`, avec le temps réel écoulé converti en millisecondes entières.
- Vitesse du jeu (pause, x2 pour le débogage) : appliquée côté Godot, en multipliant `delta`.

### 3.3 Ordre des systèmes à chaque pas

Ordre **fixe**. Le changer est une décision (ADR).

1. `time` — horloge du jeu
2. `construction` — chantiers en cours (phases futures)
3. `production` — cycles de production
4. `consumption` — consommation par les résidents et les salles
5. `storage` — plafonnement des stocks
6. `residents` — moral, santé, radiation, enfants
7. `training` — progression des aptitudes
8. `incidents` — apparition, propagation, résolution
9. `combat` — dégâts dans les salles en combat
10. `exploration` — résidents dehors
11. `quests` — équipes en quête
12. `objectives` — objectifs quotidiens
13. `unlocks` — déblocages par population

Systèmes implémentés, dans cet ordre : `time`, `production` (`systems/production.rs`, T1.07), `consumption` et `storage` (`systems/consumption.rs`, `systems/storage.rs`, T1.08), `morale` puis `health` (`systems/morale.rs`, T1.09, et `systems/health.rs`, T1.10, à la place « residents »), `incidents` et `combat` (`systems/incidents.rs`, `systems/combat.rs`, T1.12), `unlocks` (`systems/unlocks.rs`, T1.14). Les taux horaires (consommation, plus tard santé) sont répartis par `systems::share_of_hour(taux, maintenant, période)` = `taux × maintenant / 1 h − taux × (maintenant − période) / 1 h`, chacun arrondi vers le bas : la somme sur des périodes consécutives donne le taux exact, sans état ni arrondi cumulé.

Systèmes des phases 2 à 5 (`docs/GAME_RULES.md` § 9 à 12). Ils se rangent **dans** les emplacements ci-dessus, sans changer l'ordre existant ; à l'intérieur d'un emplacement, l'ordre donné ici est fixe :

| Emplacement | Phase | Sous-étapes, dans l'ordre | Hors ligne |
|---|---|---|---|
| 3 `production` | 2 | `production` (cycles des salles de production et des radios) | oui |
| 3 `production` | 3 | `crafting` (chantiers des ateliers), après `production` | oui |
| 6 `residents` | 2 | `morale`, `health` (planchers de santé des enfants et des résidentes enceintes), `family` (fin des liens, naissances, croissance, rapprochements), `recruitment` (radios prêtes, errants) | oui |
| 7 `training` | 2 | `training` | oui |
| 10 `exploration` | 4 | `exploration` (arrivées, puis tours dus, expéditions par résident) | oui |
| 11 `quests` | 4 | `quests` (transitions des équipes), `quest_combat` (attaques dues) | oui |
| 3 `production` | 5 | `robots` (collecte), après `crafting` | non |
| 9 `combat` | 5 | robots, après les résidents | non |
| 10 `exploration` | 5 | robots en exploration, après les expéditions | oui |
| 12 `objectives` | 5 | `stats`, `objectives`, `achievements`, `visitor` | oui, sauf `visitor` ; `achievements` une seule fois, à la fin du rattrapage |

Données de la phase 2 (T2.01) : `data/raw/life.rs`, `data/convert/rarities.rs`, `data/convert/rules/life.rs`, `data/validate/life.rs` ; définitions `RarityDef`, `TrainingDef`, `RoomRecruitmentDef`, `ProgressionDef` (seuils `seuil(n)` précalculés), `FamilyDef`, `RecruitmentRulesDef`, `HealingDef`, `ReviveDef` ; le registre garde les raretés par rang croissant.

Données de la phase 3 (T3.01) : `data/raw/equipment.rs`, `data/convert/equipment.rs`, `data/validate/equipment.rs`, `data/defs/equipment.rs` (`ItemDef`, `RecipeDef`, `ThemeDef`, `CraftingDef`, `EquipmentRulesDef`) ; dossiers `items/`, `recipes/`, `themes/` du pack.

Données de la phase 4 (T4.01) : `data/raw/outside.rs`, `data/convert/outside.rs`, `data/validate/outside.rs`, `data/defs/outside.rs` (`EnemyDef`, `LootTableDef`, `ExplorationDef`, `JournalDef`, `JournalKind`) ; dossiers `enemies/`, `loot_tables/`, fichiers `exploration.json` et `journal.json` ; le registre les expose par `enemy`, `loot_table`, `exploration`, `journal`. (T4.02) `data/raw/quests.rs`, `data/convert/quests.rs`, `data/validate/quests.rs`, `data/defs/quests.rs` (`LocationDef`, `QuestDef`, `QuestOfficeDef`, `OutsideRulesDef`, `QuestRulesDef`, `AcceleratorDef`) ; dossiers `locations/` et `quests/` ; champs de salle `max_count` et `quest_office`.

Inventaire (T3.02) : `model/item.rs` (`Item`, `ItemId`), `GameState::items`, `systems/inventory.rs` (`receive`, `give_back`, appelé hors de la boucle des systèmes), capacité en cache ; requêtes `inventory`, `inventory_capacity` ; événements `ItemReceived`, `ItemScrapped` ; commande de test `TestGiveItem`.

Équipement (T3.03) : `Resident::weapon` et `outfit` (identifiants d'objets ; un objet rangé est un objet qu'aucun résident ni tombé ne porte), commandes `EquipItem` et `UnequipItem`. Les bonus et les dégâts sont dérivés des objets dans `Resident::gear`, jamais sauvegardés, recalculés à l'équipement et par `rebuild_cache` ; `effective_aptitude` et le combat les lisent sans le registre des objets.

Ateliers (T3.05) : `model/craft.rs`, `GameState::crafts` (un par salle), `systems/crafting.rs` (après `production`, mêmes pauses et même formule de durée), commandes `StartCraft`, `CancelCraft` et `Collect` ; plans et thèmes possédés dans `known_plans` et `themes_owned` ; requêtes `craft_options` et `craft_status` ; `OfflineReport::crafts_ready`.

Expérience (T2.02) : `systems/progression.rs` n'a pas de `tick` ; tout gain passe par `grant_xp`, qui monte les niveaux, ajoute la santé à `Resident::health_gained` et émet `ResidentLeveledUp`. Requête `xp_progress`. Les champs d'état de la phase 2 sont tous écrits depuis `save_version` 2 (T2.13).

Arrivées (T2.03) : `resident_factory::arrive(source, rarity)` est le seul moyen d'ajouter un résident en cours de partie (place vérifiée avant tout tirage) ; `pick_rarity` tire une rareté par rang croissant. Requête `resident_rarity`.

Entraînement (T2.04) : `systems/training.rs` s'exécute après `health` (et avant les incidents), en jeu comme hors ligne ; `training::lesson` donne ce qu'une salle enseigne et si elle est active, utilisé aussi par la requête `training_status`.

Couples (T2.05) : `model/family.rs` (`Stage`, `Bond`, `Courtship`), `systems/family.rs` après `health` (liens échus, rapprochements rompus, puis un pas de rapprochement par dortoir actif, sans tirage) ; `GameState::courtships` par salle. Un résident protégé (enfant) est ignoré par le combat et garde au moins 1 point de santé ; `grant_xp` et l'entraînement n'agissent que sur les adultes.

Grossesses et enfants (T2.06) : `systems/family.rs` fait, dans l'ordre, les liens échus, les naissances (`resident_factory::arrive`, mères par identifiant), la croissance puis les rapprochements. `OfflineReport::arrivals` compte les `ResidentArrived` de chaque source.

Radio (T2.07) : `systems/production.rs` avance aussi le cycle des salles `recruitment` (sans collecte) ; `systems/recruitment.rs`, après `family`, fait arriver une recrue par radio prête et non en pause ; `morale::radio_bonus` est ajouté à la cible de moral de tous.

Errants (T2.08) : `recruitment` contrôle les errants aux multiples de `wanderer_check_interval` après `incident_grace` (`systems::periods_crossed`), sans tirage sans place ni pendant un raid.

Soins (T2.09) : `commands/use_medkit.rs` et `use_antirad.rs` retirent une unité du stock (`GameState::take`) ; les aperçus `medkit_preview` et `antirad_preview` utilisent le même calcul que les commandes.

Tombés (T2.10) : `health::remove_dead` appelle `GameState::fall` (le résident entier passe dans `GameState::fallen`, hors de la population) quand `rules.revive` existe ; les commandes `revive_resident` et `dismiss_fallen` l'en sortent.

Expulsion et renommage (T2.11) : `commands/evict_resident.rs` (refuse les enfants et les résidentes enceintes) et `rename_resident.rs` (noms sans espaces autour, 1 à 24 caractères, sans caractère de contrôle).

Nouveaux modules de la phase 2 : `systems/progression.rs` (`grant_xp`, seuils, pas de `tick`), `systems/family.rs`, `systems/recruitment.rs`, `systems/training.rs`, `model/fallen.rs`, `commands/{use_medkit,use_antirad,revive_resident,dismiss_fallen,evict_resident,rename_resident}.rs` ; `systems::periods_crossed(now, step, period)` (contrôles périodiques, `GAME_RULES.md` § 9.0).

Nouveaux modules de la phase 3 : `model/item.rs` (`Item`, `ItemId`), `model/craft.rs`, `systems/inventory.rs` (`receive`, `give_back`, capacité en cache), `systems/crafting.rs` (`tick`, `grant_plan`), `commands/{equip_item,unequip_item,scrap_item,start_craft,cancel_craft,set_room_theme}.rs` ; données `items/`, `recipes/`, `themes/`.

Butin (T4.03) : `model/loot.rs` (`Loot`, `LootBag`), `systems/loot.rs` (`roll`, `deliver`, appelé hors de la boucle des systèmes ; ordre des tirages : entrée, puis quantité, objet de la rareté ou table imbriquée) ; commande de test `TestRollLoot`.

Exploration (T4.04) : `model/expedition.rs` (`Away`, `Expedition`, `ExpeditionPhase`), `GameState::expeditions`, `Resident::away`, `Fallen::place` (`FallenPlace` : salle, `outside`, `quest`), `systems/exploration.rs` (place 10 de l'ordre des systèmes, aussi hors ligne ; combat calculé par segments entre deux trousses, comparé à la suite d'échanges par un test de propriété), `commands/start_exploration.rs`. Un résident dehors est ignoré par la consommation, la santé et le moral.

Retour (T4.05) : commandes `recall_explorer` et `clear_expedition_report` ; `OfflineReport::explorers_returned` et `explorers_fallen` ; `TickContext::offline_gains` (ce qui entre dans les stocks depuis l'extérieur hors ligne, pour le calcul de `consumed`).

Journal (T4.06) : `model/journal.rs` (`Journal`, `JournalEntry`, `EntryKind`, `JournalParams`), `systems/journal.rs` (écriture ; la variante est tirée à la création), requête `expedition_journal`. Le texte d'une entrée est `tr(entry.text_key(registry))` avec les valeurs de `params`.

Bureau (T4.07) : `queries/quests.rs` (`quest_slots`, `available_quests`, `is_quest_available`, `quest_record`), `model/quest.rs` (`QuestRecord`), `GameState::quests_done` ; `BuildRoom` refuse au-delà de `max_count` (`room_limit_reached`).

Équipes (T4.08) : `model/quest_team.rs` (`QuestTeam`, `QuestPhase`, `QuestCombat`, `QuestOutcome`), `GameState::quest_teams`, `systems/quests.rs` (place 11, aussi hors ligne ; chaque échéance démarre la phase suivante à son propre instant), commandes `start_quest`, `quest_choose`, `abandon_quest`, `quest_use_medkit` ; `OfflineReport::quests`.

Combat de quête (T4.09) : `systems/quest_combat.rs` joue chaque attaque à son instant (appelé par `quests`), commandes `quest_target` et `quest_critical`, requête `critical_window`.

Accélérateur (T4.10) : `commands/use_accelerator.rs` (`AcceleratorTarget`), requête `accelerator_cost`.

Réanimation dehors (T4.12) : `revive_resident` passe par `exploration::come_home` ou `quests::rejoin` ; une équipe décimée laisse une expédition `fallen` sans butin à chacun de ses tombés.

Performance (T4.17) : `Journal` est une file (`VecDeque`, même JSON) ; le registre calcule au chargement le rang de chaque entrée de butin (`LootEntry::rank`).

Nouveaux modules de la phase 4 : `model/expedition.rs`, `model/journal.rs`, `model/quest_team.rs` (`TeamId` dans `ids.rs`), `systems/loot.rs` (`roll`, `deliver`), `systems/exploration.rs`, `systems/quests.rs`, `systems/quest_combat.rs`, `queries/quests.rs`, `commands/{start_exploration,recall_explorer,clear_expedition_report,start_quest,quest_choose,quest_target,quest_use_medkit,quest_critical,abandon_quest,use_accelerator}.rs` ; données `enemies/`, `loot_tables/`, `locations/`, `quests/`, `exploration.json`, `journal.json`. Le core ne produit aucun texte : le journal garde des clés de localisation et des paramètres.

Nouveaux modules de la phase 5 : `model/robot.rs` (`RobotId`), `model/objective.rs`, `systems/{pets,robots,crates,objectives,modes,visitor,seasons}.rs`, `queries/notifications.rs`, `commands/{place_robot,send_robot,recall_robot,repair_robot,open_crate,claim_objective,reroll_objective,catch_visitor,set_calendar_date}.rs` ; `Simulation::new_game(registry, seed, NewGameOptions)` (mode de jeu) ; `TickContext` garde l'indice du premier événement du pas (compteurs). La date du calendrier est une commande (`SetCalendarDate`) : le core n'a toujours aucune horloge.

Commandes de la phase 5 :

| Commande | Erreurs (dans l'ordre des vérifications) | Événements |
|---|---|---|
| `PlaceRobot { robot, floor }` (`floor: null` : rangé) | `unknown_robot`, `robot_broken`, `robot_away`, `out_of_grid`, `floor_taken` | `RobotPlaced` |
| `SendRobot { robot }` | `unknown_robot`, `robot_broken`, `robot_away`, `exploration_disabled` | `RobotSent` |
| `RecallRobot { robot }` | `unknown_robot`, `already_returning`, `not_exploring` | `RobotRecalled` |
| `RepairRobot { robot }` | `unknown_robot`, `not_broken`, `not_enough_currency` | `RobotRepaired` |
| `OpenCrate { crate }` | `unknown_crate`, `no_crate` | `CrateOpened`, puis ce que donnent les cartes |
| `ClaimObjective { slot }` | `unknown_slot`, `objective_not_complete` | `ObjectiveClaimed`, puis la récompense |
| `RerollObjective { slot }` | `unknown_slot`, `reroll_not_ready` | — |
| `CatchVisitor { room }` | `no_visitor`, `wrong_room` | `VisitorCaught` |
| `SetCalendarDate { year, month, day }` | `invalid_date` | `SeasonStarted`, `SeasonEnded` |

Chaque système est un module avec une fonction libre :

```rust
pub(crate) fn tick(ctx: &mut TickContext<'_>);

pub(crate) struct TickContext<'a> {
    pub state: &'a mut GameState,
    pub registry: &'a Registry,
    pub rng: &'a mut SimRng,
    pub events: &'a mut Vec<SimEvent>,
}
```

Un système **ne garde aucun état propre** (pas de `static`, pas de champ caché). Tout l'état est dans `GameState`.

### 3.4 Commandes

```rust
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    BuildRoom { def: ContentId, floor: u8, column: u8 },
    BuildElevator { floor: u8, column: u8 },
    UpgradeRoom { room: RoomId },
    DestroyRoom { room: RoomId },
    AssignResident { resident: ResidentId, room: Option<RoomId> },
    SwapResident { resident: ResidentId, room: RoomId },
    Collect { room: RoomId },
    Rush { room: RoomId },
    // … une variante par action joueur
}
```

Chaque variante a son module dans `commands/` avec deux fonctions :

```rust
pub(crate) fn validate(state: &GameState, registry: &Registry, /* champs */) -> Result<(), CommandError>; // ne modifie rien
pub(crate) fn execute(ctx: &mut TickContext<'_>, /* champs */);                                         // suppose validate() OK
```

`Simulation::apply()` appelle `validate()` puis `execute()`. Une commande refusée ne modifie **rien**.

Dans le code, `commands::validate(&Command, &GameState, &Registry)` et `commands::execute(Command, &mut TickContext)` aiguillent vers le module de la variante. `Command::TestAdjustStock { resource, amount }` (`"type": "test_adjust_stock"`), avec l'événement `SimEvent::TestStockAdjusted` et l'erreur `CommandError::UnknownResource` (`unknown_resource`), n'est compilée qu'avec la fonction Cargo `test-support` (ou en test) : elle sert aux tests (stocks arbitraires). De même, `Command::TestStartIncident { room, incident }` (`"type": "test_start_incident"`) démarre un incident comme le ferait l'échec d'une accélération (erreurs `unknown_room`, `unknown_incident` (test seulement), `incident_in_progress` ; événement `IncidentStarted`).

Commandes de jeu implémentées :

| Commande | Module | Erreurs (dans l'ordre des vérifications) | Événements |
|---|---|---|---|
| `BuildRoom { def, floor, column }` | `build_room.rs` | `unknown_room_type`, `not_buildable` (sas), `room_locked`, `out_of_grid`, `cell_occupied`, `not_adjacent`, `not_enough_currency` | `RoomBuilt { room }` |
| (fusion, `merge.rs`) | appelée après `BuildRoom` (et `UpgradeRoom`) | — | `RoomMerged { room, absorbed }` |
| `UpgradeRoom { room }` | `upgrade_room.rs` | `unknown_room`, `not_upgradable` (sas, § 5.x), `max_level`, `not_enough_currency` | `RoomUpgraded { room, level }`, puis `RoomMerged` éventuel |
| `DestroyRoom { room }` | `destroy_room.rs` | `unknown_room`, `not_destructible`, `incident_in_progress`, `room_not_empty`, `would_disconnect` | `RoomDestroyed { room, refund }` |
| `AssignResident { resident, room }` | `assign_resident.rs` | `unknown_resident`, `unknown_room`, `room_full` (capacité `residents_per_module × modules`, la place du résident lui-même comptant comme libre ; pas de limite dans une salle où un incident est en cours, § 6.2) | `ResidentAssigned { resident, room }` (`room: null` : retour au sas) |
| `SwapResident { resident, room }` (T1.32) | `swap_resident.rs` (`plan` calcule l'échange sans rien modifier ; `validate` et la requête `swap_preview` l'appellent, `execute` le refait puis l'applique) | `unknown_resident`, `unknown_room`, `same_room`, `room_not_full` (place libre ou incident en cours : une affectation suffit), `room_full` (toujours pas de place une fois le moins compatible parti, ou salle sans résident) ; règle : GAME_RULES § 3.3 « Échange » | `ResidentsSwapped { resident, room, evicted, evicted_to }` (`evicted_to: null` : sas) |
| `BuildElevator { floor, column }` | `build_elevator.rs` | `out_of_grid`, `cell_occupied`, `not_adjacent`, `not_enough_currency` | `ElevatorBuilt { elevator }` |
| `Rush { room }` | `rush.rs` | `unknown_room`, `not_rushable` (pas de production ou table `rush_incidents` vide), `incident_in_progress`, `not_producing` (pas `producing`, ou salle désactivée) | réussite : `RushSucceeded { room, cells }` puis `RoomReady { room }` ; échec : `RushFailed { room, incident }` puis `IncidentStarted { room, incident }` |
| `Collect { room }` | `collect.rs` | `unknown_room`, `not_ready` (la salle n'est pas à l'état `ready`) | `ProductionCollected { room, resource, amount, bonus }` (`amount` : quantité ajoutée au stock), puis `StorageFull { resource }` si une partie est perdue |
`CommandError` est un enum (`thiserror`) avec une variante par cause (`CellOccupied`, `NotAdjacent`, `NotEnoughCurrency`, `RoomLocked`…). Chaque variante a un code stable en `snake_case` (méthode `code() -> &'static str`), traduit côté Godot (`error.<code>`).

### 3.5 Événements

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SimEvent {
    RoomBuilt { room: RoomId },
    RoomMerged { room: RoomId, absorbed: RoomId },
    IncidentStarted { room: RoomId, incident: ContentId },
    // …
}
```

Noms au passé. Le pont les convertit en `Dictionary` (`{"type": "room_built", "room": 12}`).

### 3.6 Aléatoire
- `SimRng` encapsule un `rand_chacha::ChaCha8Rng` (graine et position sérialisables). **C'est le seul générateur autorisé** dans le core ; `rand::thread_rng()`, `rand::random()` et toute source d'entropie système sont interdits (`clippy.toml`, `disallowed-methods`).
- Méthodes : `SimRng::from_seed(u64)`, `range(min, max_exclusive) -> i64`, `roll_bp(chance: Bp) -> bool` (chance en points de base, 0 à 10 000), `pick<T>(&[T]) -> Option<&T>`, `pick_weighted(&[u32]) -> Option<usize>`.
- Détails fixés en T0.05 : `range` tire sans biais (rejet sur `next_u64`) et renvoie `min` sans consommer de tirage si l'intervalle est vide ; `roll_bp` consomme toujours exactement un tirage ; `pick` et `pick_weighted` renvoient `None` pour une liste vide ou des poids tous nuls (pas de panic) ; un poids nul n'est jamais tiré.
- État sérialisé : `{ "seed": u64, "word_pos": u128 }` (position dans le flux ChaCha8, en mots de 32 bits). Les 5 premiers tirages de la graine 42 sont figés dans un test : les changer (algorithme, version de `rand_chacha`) casse les sauvegardes et les rejeux, et demande un ADR.

### 3.7 Nombres et types
- Quantités de ressources : `Milli(i64)` (1 unité = 1 000).
- Durées et instants : `Ms(u64)`.
- Probabilités et facteurs : `Bp(u32)`, points de base (10 000 = 100 %).
- Les formules de `docs/GAME_RULES.md` sont écrites avec des décimaux pour la lisibilité ; elles sont **implémentées en arithmétique entière** selon les règles d'arrondi de `docs/GAME_RULES.md` § 0.
- **Aucun `f32`/`f64` dans le core.** Les flottants sont tolérés uniquement dans le pont (affichage) et dans Godot.
- Les opérations qui peuvent déborder utilisent `saturating_*` ou `checked_*` ; `overflow-checks = true` aussi en release.
- Newtypes : on ne mélange jamais un `Ms` et un `Milli`. Pas de `.0` en dehors de `units.rs`.
- API de `units.rs` (T0.04) : le champ interne est privé, on construit avec `Milli::from_millis` / `from_units`, `Ms::from_millis` / `from_seconds`, `Bp::from_bp` (fonctions `const` : `const TICK: Ms = Ms::from_millis(100);`) et on lit avec `as_millis()`, `whole_units()`, `as_bp()`. Opérateurs `+`, `-`, `* entier` saturants ; `checked_add` / `checked_sub` quand un débordement est une erreur. `scale_bp` arrondit vers le bas ; `Ms::scale_bp_ceil` arrondit vers le haut (durées de cycle, le minimum de 1 000 ms est appliqué par l'appelant) ; `Bp::mul_bp` multiplie deux facteurs (vers le bas).
- Lecture des décimaux depuis le texte : `Milli::parse_units` (3 décimales, négatif accepté), `Ms::parse_seconds` (3 décimales, négatif refusé), `Bp::parse_fraction` (4 décimales, négatif refusé). Syntaxe acceptée : `-` facultatif, chiffres, puis éventuellement `.` et des chiffres ; exposant, `+`, espaces et parties vides refusés (`DecimalError`).
- Identifiants de contenu (`ids.rs`) : `ContentId::parse("base:generator")` (forme complète), `ContentId::parse_in_pack("generator", "base")` (préfixe complété) ; erreurs `IdError`. Sérialisé comme une chaîne.

### 3.8 Collections et déterminisme
- **`std::collections::HashMap` et `HashSet` sont interdits dans le core** (ordre d'itération variable). Utiliser `BTreeMap`, `BTreeSet` ou `Vec`. Règle appliquée par `clippy.toml` (`disallowed-types`).
- Aucun thread, aucun `rayon`, aucune horloge système (`std::time::Instant`, `SystemTime`) dans le core.
- Test de déterminisme : même graine + mêmes commandes = même `GameState::hash()` (hash stable, calculé sur la sérialisation JSON canonique).
- `GameState::hash()` : FNV-1a 64 bits des octets de `serde_json::to_writer(&state)`. Les champs sont sérialisés dans l'ordre de la structure et les collections sont des `BTreeMap`, donc le JSON est canonique. Changer la forme de `GameState` change les hash (et demande une migration, § 5).

### 3.9 Progression hors ligne
`catch_up(offline)` :
1. plafonne à `rules.max_offline_hours` ;
2. avance en **mode grossier** : pas de 60 s, sans incidents ni combats ;
3. renvoie un `OfflineReport` (ressources gagnées et perdues, événements notables) affiché par Godot.

État d'implémentation (T1.16) :
- `Simulation::catch_up(offline) -> OfflineReport` (`offline.rs`). Durée simulée : `offline` plafonné à `rules.max_offline` ; pas de 100 ms jusqu'à un instant multiple de 60 s, puis pas grossiers de 60 s (`constants::OFFLINE_STEP`), puis pas de 100 ms pour le reste ; moins de 100 ms restant est gardé pour le prochain `advance`.
- `TickContext` porte `step` (durée du pas) et `offline`. Le temps, la consommation (`share_of_hour` sur `step`) et la santé (période `max(step, HEALTH_PERIOD)`) suivent la durée du pas ; le moral tourne aux instants multiples de 60 s, donc une fois par pas grossier. Hors ligne, les systèmes `incidents` (pillards compris) et `combat` ne tournent pas : les incidents en cours sont figés (ils bloquent toujours la production de leur salle). Pas de commande, donc pas d'accélération.
- Collecte automatique (`systems/production.rs`) : hors ligne, chaque cycle terminé est collecté (bonus de monnaie, expérience, plafond de stockage compris), plusieurs fois par pas si le cycle est court ; le temps au-delà d'un cycle compte pour le suivant ; une salle `ready` au départ est collectée au premier pas. Depuis T1.27 (budget de `bench_offline`), les `n` cycles finis pendant un pas passent par `commands::collect::take_output` en une fois (même règle que `Collect`, mêmes tirages, un seul événement), et leur expérience est gardée par salle dans `TickContext::offline_xp` puis donnée à la fin du rattrapage.
- `systems/steady.rs` (T2.17b) : `catch_up` garde d'un pas à l'autre ce que le contenu dit de chaque salle (`RoomFacts`), les sommes d'aptitudes par salle et le fait que moral, santé et familles n'ont rien à faire ; `Steady::observe` oublie ce que les événements d'un pas changent. `TickContext::steady` vaut `None` en jeu. Un test compare avec un rattrapage qui relit tout à chaque pas (`docs/PERFORMANCE.md` § 9).
- `OfflineReport { duration, produced, consumed, deaths, arrivals }` (`Serialize` ; `arrivals` compte les `ResidentArrived` par source, T2.06) : `produced` somme les `ProductionCollected` (quantité stockée et monnaie bonus) ; `consumed` = stock avant + produit − stock après (ressources non nulles seulement) ; `deaths` liste les résidents disparus (`OfflineDeath { resident, first_name, last_name }`). Les événements des pas hors ligne ne sont pas gardés ; ceux non lus avant l'appel le sont. Voir Q-018.
- Tests : `offline.rs` (valeurs à la main, snapshot `insta` du rapport dans `src/snapshots/`), `tests/determinism.rs`, `tests/prop_invariants.rs` ; budget mesuré par le benchmark `bench_offline` sur l'abri de référence (T1.27, `docs/PERFORMANCE.md` § 9). La méthode `catch_up` du pont existe depuis T1.17.

### 3.10 Requêtes pour l'interface
Les calculs dont l'UI a besoin (coût d'une construction, emplacements valides, risque d'accélération, temps restant) sont des **fonctions de requête** du core, dans `simulation.rs` ou `queries.rs`, en lecture seule. L'UI ne recalcule jamais une règle.

`queries.rs` (fonctions publiques sur `&GameState` et `&Registry`) : `build_cost(state, registry, def)` (coût de la prochaine salle du type, § 1.4), `elevator_cost(registry)`, `upgrade_cost(state, registry, room)` (coût du niveau suivant × modules, `None` au niveau 3), `destroy_refund(state, registry, room)`, `upgrade_preview(state, registry, room)` (chiffres de la salle maintenant et au niveau suivant, prix et refus éventuel : l'amélioration est jouée sur une copie de l'état par la commande elle-même, fusion comprise), `effective_aptitude(state, registry, resident, aptitude)`, `room_capacity(state, registry, room)`, `rush_heat(state, registry, room)` (accélérations de moins de `rush_heat_window`), `rush_fail_chance(state, registry, room) -> Option<Bp>` et `rush_fail_percent` (risque arrondi au pourcent le plus proche, moitié vers le haut, pour l'affichage), `is_room_unlocked(state, registry, def)` (§ 7), `room_placements(state)` et `elevator_placements(state)` (cellules où une salle d'un module, par sa cellule de gauche, ou un monte-charge peut être placé selon les règles de placement de § 1.2 ; le coût et le déblocage ne sont pas vérifiés, l'UI les affiche à part). Les commandes utilisent les mêmes fonctions de placement (une règle à un seul endroit).

`queries/display.rs` (T1.17b, requêtes qui ne servent qu'à l'affichage, réexportées par `queries`) : `is_room_buildable(registry, def)` (tout type sauf le sas, aussi utilisé par `BuildRoom`), `room_build_options(state, registry, def)` et `elevator_build_options(state, registry)` (`BuildOptions { cost, unlocked, affordable, cells }` : `cells` = cellules où la commande serait acceptée maintenant, par `validate` de la commande), `resident_max_health` (`base_max_health − radiation`, `systems::health::effective_max_health`), `incident_max_health` (`health × modules` de la salle, du sas pour les pillards, `systems::incidents::start_health`), `door_max_health` (`rules.door_health`), `collect_preview` (`CollectPreview { resource, amount, bonus, bonus_chance }`, `collect::bonus_chance`), `cycle_status` (`CycleStatus` : `running`, `ready`, `no_resident`, `unpowered`, `incident`, par `systems::production::pause`, dans cet ordre), `cycle_preview(state, registry, room, resident)` (durée du cycle si le résident rejoignait la salle, `production::cycle_with`, capacité non vérifiée) ; `aptitude_fit(state, registry, resident, room)` (T1.30, `AptitudeFit { aptitude, value, best }` : aptitude principale du type de salle, valeur effective du résident, `best` par `systems::morale::is_best_aptitude`, la condition du + 20 du moral) ; `assignment_options(state, registry, resident)` (T1.31, `Vec<AssignmentOption { room, fit, residents, capacity }>` : salles où `AssignResident` serait acceptée maintenant, par `assign_resident::validate`, sauf la salle du résident ; plus forte valeur d'abord, salles sans aptitude en dernier, puis meilleure aptitude, puis identifiant) ; `swap_preview(state, registry, resident, room)` (T1.32, `SwapPreview { evicted, destination }` : l'échange que ferait `SwapResident`, par `swap_resident::plan`, `None` si la commande serait refusée).

Fusion (`commands/merge.rs`, § 1.3) : après une construction ou une amélioration, la salle fusionne avec sa voisine de gauche, puis avec celle de droite, si elles ont le même type, le même niveau, un type `mergeable` et 3 modules au plus ensemble. La salle d'identifiant le plus petit (la plus ancienne) est conservée : elle prend la colonne de gauche, la somme des modules et les résidents des deux ; l'autre disparaît (voir Q-008).

Destruction (`commands/destroy_room.rs`) : la connexité est vérifiée par un parcours en largeur des occupants de la grille depuis le sas, sans la salle à détruire. Une salle est reliée à ce qui la touche sur son étage ; un monte-charge aussi aux monte-charges juste au-dessus et au-dessous (pas à une salle qui couvre sa colonne à l'étage voisin). Remboursement : `refund_percent` × coût actuel d'un module du type × modules, arrondi à l'unité inférieure (Q-009).

### 3.11 Modèle de la partie (`model/`, `state.rs`)

- `GameState` contient, en plus du temps, du compteur d'identifiants et des stocks : `rooms: BTreeMap<RoomId, Room>` (sas compris) et `elevators: BTreeMap<ElevatorId, Elevator>`, ainsi que `max_population_reached` (population maximale atteinte, § 7 de `GAME_RULES.md`, comparée à `unlock_population`). Les identifiants d'instances (`RoomId`, `ElevatorId`, `ResidentId`, `ids.rs`) sont des `u32` sérialisés comme des entiers, tirés d'un seul compteur (`next_id`).
- `Room` (`model/room.rs`) : `id`, `def` (identifiant du type), `floor`, `column` (colonne la plus à gauche), `modules` (1 à 3, `MODULE_COLUMNS` = 3 colonnes chacun, `MAX_MODULES` = 3), `level` (1 à 3), `state` (`RoomState` : `idle`, aucun cycle en cours ; `producing { elapsed, cycle }`, cycle en cours ; `ready`, production en attente de collecte), `powered` (faux pendant une pénurie d'énergie, `is_powered()`), `rushes` (instants des accélérations récentes, `rushes()`), `residents` (`BTreeSet<ResidentId>`). Lecture par accesseurs (`width()` = colonnes occupées).
- `Elevator` (`model/elevator.rs`) : `id`, `floor`, `column` ; occupe une cellule.
- `Grid` (`model/grid.rs`) : taille lue dans `rules` (`grid_columns`, `grid_floors`) et index `Cell -> Occupant` (`Occupant::Room` ou `Occupant::Elevator`). Elle est dans `GameState::cache` (`#[serde(skip)]`, non sauvegardé), reconstruite par `GameState::rebuild_cache(&Registry)` après chaque changement de salles et au chargement.
- `new_game` place le sas (le type de salle de catégorie `entrance`, `Registry::entrance()`) sur les colonnes 0 à 2 de l'étage 0 (identifiant 1) et un monte-charge en colonne 3 de l'étage 0 (identifiant 2). Le chargeur refuse une grille trop petite pour les contenir (`DataErrorKind::GridTooSmall`).
- `Resident` (`model/resident.rs`) : `id`, `first_name`, `last_name`, `sex` (`Sex::Female` / `Male`), `level`, `xp`, `aptitudes` (valeur de base par identifiant : `AptitudeValues`, `Vec` trié sauvegardé comme un objet JSON, T1.27), `morale` (0 à 100), `health` et `radiation` (milli-points), `room` (`None` : dans le sas). `GameState::residents: BTreeMap<ResidentId, Resident>` ; la salle garde aussi l'ensemble de ses résidents (`Room::residents`), les deux sont modifiés ensemble par l'affectation. Les identifiants de contenu lus à chaque pas (aptitudes des résidents, types des salles et des incidents, ressources des stocks, aptitudes des salles et des règles) sont la copie du registre (`Registry::share_ids`, `GameState::share_ids` dans `from_save`) : `ContentId::is_same` les compare par pointeur. `effective_aptitude(aptitude, bounds)` = base bornée à `[base_min, base_max]` + bonus d'équipement borné à `bonus_max` (0 avant la phase 3).
- Génération (`systems/resident_factory.rs`, § 3.2) : `new_game` crée `rules.starting_population` résidents après le sas et le monte-charge. Tirages dans cet ordre : sexe (`pick` sur `[Female, Male]`), prénom dans la liste du sexe, nom, puis chaque aptitude dans l'ordre des identifiants, uniforme entre 1 et 3 (bornée par `aptitudes.json`). Niveau 1, moral 50, santé `base_max_health`, radiation 0. Une liste de noms vide donne un nom vide.
- Cache : `population_capacity` = `starting_population_capacity` + Σ `population_bonus(niveau) × modules` des salles, recalculé avec la grille à chaque changement de salle.
- Cache : `storage_capacity` = pour chaque ressource limitée (`base_capacity` non nul), `base_capacity` + Σ `storage_bonus.amount(niveau) × modules` des salles qui la stockent ; une ressource absente est illimitée (`GameState::storage_capacity(ressource) -> Option<Milli>`).
- Cache : `generator_distance` = distance de chaque salle à la plus proche salle qui produit `rules.power_resource`, en cellules parcourues (`Grid::distances_from`, parcours en largeur : cellule occupée voisine sur l'étage, ou monte-charge juste au-dessus ou au-dessous d'un monte-charge) ; absente si la salle n'en atteint aucune (`GameState::generator_distance(salle)`).
- Consommation (`systems/consumption.rs`, § 2.3 et 2.4) : à chaque pas, nourriture et eau (`*_per_resident_per_hour × population`) et énergie (Σ `power_per_hour(niveau) × modules` des salles actives) sont retirées des stocks, jamais en dessous de 0. Si le stock d'énergie est à 0 : tant que la consommation dépasse la production (Σ `output × modules × 1 h / cycle` des salles d'énergie actives dont le cycle avance : avec résidents, pas `ready`), la salle active qui consomme de l'énergie la plus éloignée d'un générateur (sans générateur atteignable : la plus éloignée ; à égalité, l'identifiant le plus grand) est désactivée (`RoomDisabled { room }`). Si le stock dépasse 5 % de la capacité (`RESTORE_THRESHOLD`), toutes les salles désactivées sont réactivées, la plus proche d'abord (`RoomEnabled { room }`). Une salle désactivée ne produit plus (cycle en pause) et ne consomme plus. Voir Q-012.
- Moral (`systems/morale.rs`, § 3.4) : une fois par minute de jeu (`constants::MORALE_PERIOD`, aux instants multiples de 60 s), le moral de chaque résident avance d'un point vers sa cible : 50, + 20 si l'aptitude principale de sa salle est sa meilleure aptitude effective (égalité comprise), + 10 s'il est affecté à une salle (le sas compris, Q-010), − 20 si le stock de nourriture ou d'eau est à 0, − 10 si un incident est en cours dans l'abri, borné entre 0 et 100. Le facteur de moral (`Resident::morale_factor`) est lu par la production.
- Santé (`systems/health.rs`, § 2.4 et 3.5) : une fois par seconde de jeu (`constants::HEALTH_PERIOD`), avec les parts d'une seconde des taux horaires (`share_of_hour`) : si l'eau est à 0, chaque résident gagne `dehydration_rad_per_hour` de radiation (au plus `base_max_health`) ; si la nourriture est à 0, chaque résident perd `starvation_damage_per_hour` ; sinon, un résident affecté à une salle (le sas compris) sans incident regagne `regen_per_hour`. La santé est ensuite bornée entre 0 et `base_max_health − radiation`. Un résident à 0 meurt : il est retiré de sa salle et de l'abri (`GameState::remove_resident`), événement `ResidentDied { resident }` ; la population maximale atteinte ne baisse pas. Voir Q-013.
- Accélération (`commands/rush.rs`, § 4.4) : risque = `rush_base_fail + chaleur × rush_heat_fail − Σ fortune × rush_fortune_reduction / résidents` (terme de fortune arrondi vers le bas, 0 sans résident), borné à 500…9 500 `Bp`. La chaleur compte les instants de `Room::rushes` à moins de `rush_heat_window` (600 s) de maintenant ; chaque accélération, réussie ou non, y est ajoutée (les plus anciennes sont retirées à ce moment). Un tirage `roll_bp(risque)` vrai est un échec : un incident est tiré dans `rush_incidents` (`pick_weighted`), annoncé (`RushFailed`) et démarré dans la salle (origine `rush`) ; le cycle est gardé (en pause si l'incident bloque la production). Réussite : salle `ready`, `xp_per_rush` à chaque résident présent, `rush_success_cells × niveau` piles. Voir Q-014.
- Incidents (`model/incident.rs`, `systems/incidents.rs`, § 6.1 et 6.2) : `GameState::incidents: BTreeMap<RoomId, Incident>`, au plus un par salle ; `Incident` : `def`, `origin` (`IncidentOrigin` : `random` ou `rush`, gardée par l'extension), `health` (milli-points, `health × modules` au départ), `started` (instant de départ dans la salle), `spread` (déjà étendu). Requêtes `incidents()`, `incident(salle)`, `has_incident(salle)`. Le système `incidents`, à chaque pas : (1) tirage aléatoire aux instants multiples de `incident_check_interval` strictement après `incident_grace`, seulement si aucun incident d'origine `random` n'est actif : `roll_bp(incident_chance)`, puis une salle tirée (`pick`) parmi les salles occupées sans incident dont la table `random_incidents`, filtrée (incidents de type `room`, `min_population` ≤ population), n'est pas vide, puis le type (`pick_weighted`) ; événement `IncidentStarted { room, incident }` ; (2) extension : un incident qui n'est pas résolu `spread_after` après son départ s'étend, une seule fois, à chaque salle qui touche sa salle sur l'étage et n'a pas d'incident (nouvel incident à pleine santé, avec ses propres délais), événement `IncidentSpread { room, from, incident }`. Une salle en incident ne fusionne pas. Voir Q-015.
- Pillards (`systems/raids.rs`, § 6.1 et 6.3, appelé par les systèmes `incidents` et `combat`) : un incident de type `invader` a l'origine `raid` et un `Raid` (`door` : santé restante de la porte, `visited` : salles déjà visitées). Tirage aux instants multiples de `raid_check_interval` strictement après `incident_grace`, si aucun raid n'est en cours, si la population atteint `raid_min_population` et si le sas n'a pas d'incident : `roll_bp(raid_chance)`, puis un type `invader` permis par la population (`pick`), démarré au sas avec la porte à `door_health` (`IncidentStarted`). Tant que la porte tient, les pillards lui infligent `damage_per_second` par seconde et personne ne combat ; à 0, `DoorDestroyed { room }`, le combat commence dans le sas. Dans une salle de production, ils volent `steal_per_second` unités par seconde de `steal_resource` (la monnaie si absent), au plus le stock (`CurrencyStolen { room, amount }`, ou `ResourceStolen { room, resource, amount }` pour une autre ressource). Les nuisibles par position (`spawn`) sont tirés par `systems/infestation.rs` (§ 13.3). Après `move_after` passé dans une salle sans résident, ils passent à la salle non visitée et sans incident la plus proche du sas (en cellules parcourues, à égalité l'identifiant le plus petit), `RaidersMoved { room, from, incident }` ; s'il n'y en a plus, ils restent. Leur santé (`health × modules` du sas) est gardée d'une salle à l'autre. Voir Q-016.
- Combat (`systems/combat.rs`, § 6.2) : une fois par seconde (`constants::COMBAT_PERIOD`), dans chaque salle en incident, les résidents présents frappent d'abord (Σ `1 000 + 100 × aptitude_resolve_effective` milli-points) ; à 0, l'incident est résolu, chaque résident présent gagne `xp_reward`, événement `IncidentResolved { room, incident }` ; sinon chaque résident perd `damage_per_second`. Les morts sont retirés aussitôt (`health::remove_dead`, `ResidentDied`). Un incident `blocks_production` met en pause le cycle de sa salle (`production::is_blocked_by_incident`, aussi pris en compte dans la production d'énergie de la pénurie).
- Déblocages (`systems/unlocks.rs`, § 7) : un type de salle est débloqué quand `max_population_reached` atteint son `unlock_population` (`queries::is_room_unlocked`, utilisé aussi par `BuildRoom`). `GameState::announced_population` est la population la plus haute dont les déblocages ont été annoncés : `new_game` la met à la population de départ (les salles débloquées au départ ne sont pas annoncées) ; à chaque pas, si `max_population_reached` la dépasse, un événement `RoomUnlocked { def }` est produit pour chaque type dont le seuil est franchi (ordre des identifiants), puis elle est mise à jour.
- Stockage (`systems/storage.rs`, § 2.2) : un stock au-dessus de sa capacité (entrepôt détruit…) y est ramené, événement `StorageFull { resource }`.
- Production (`systems/production.rs`, `GAME_RULES.md` § 4.1) : à chaque pas, une salle de production (définition avec `production`) active qui a au moins un résident avance son cycle de 100 ms ; sans résident, le cycle est en pause (sa progression est gardée). La durée du cycle est recalculée à chaque pas à partir des résidents présents (somme des aptitudes principales effectives, moyenne des facteurs de moral `Resident::morale_factor()` = 5 000 + 50 × moral en `Bp`) ; si elle change, `elapsed` est mis à l'échelle (`elapsed × nouveau / ancien`, arrondi vers le bas). Calcul entier : `aptitudes × aptitude_weight × moral / 10 000` (vers le bas), puis `base × 100 / (100 + …)` arrondi vers le haut, au moins `constants::MIN_CYCLE` (1 000 ms). Fin du cycle : état `ready`, événement `RoomReady { room }`. Une salle `idle` démarre son premier cycle quand elle a un résident.
- Collecte (`commands/collect.rs`, § 4.2 et 4.3) : `output(niveau) × modules` ajouté au stock dans la limite de la capacité (`GameState::store`, le reste est perdu) ; un tirage `roll_bp` (toujours fait) de chance `Σ fortune effective × 100 / résidents présents` (vers le bas, 0 sans résident) donne `bonus_cells(niveau)` piles ; chaque résident présent gagne `xp_per_collect` ; la salle repart à `producing` avec `elapsed` 0. L'aptitude de fortune est `rules.fortune_aptitude` (aucune : fortune 0, voir Q-011).
- Requêtes en lecture sur `GameState` : `residents()`, `resident(id)`, `population()`, `population_capacity()`, `max_population_reached()`, `rooms()`, `room(id)`, `elevators()`, `elevator(id)`, `grid()`, `is_cell_free(column, floor)`, `room_at(column, floor)`, `neighbors(room)` (occupants des cellules juste à gauche puis juste à droite de la salle, sur son étage).

## 4. Les données

### 4.1 Chargement
1. `loader` lit `packs/*/pack.json`, trie les packs par dépendances.
2. Chaque fichier est désérialisé en structures `raw` (`serde`, `#[serde(deny_unknown_fields)]`).
3. `raw` est converti en définitions `defs` : unités → `Milli`, secondes → `Ms`, fractions → `Bp`, identifiants complétés avec le préfixe du pack.
4. `validate` vérifie les références croisées et les règles de `docs/DATA_FORMAT.md`.
5. Le tout est rangé dans un `Registry` immuable, partagé par `Arc`.

Toutes les erreurs sont **collectées** (`Vec<DataError>` avec fichier, chemin du champ, message) avant d'abandonner. Le jeu ne démarre jamais avec des données invalides.

Point d'entrée : `data::load_packs(&Path) -> Result<LoadedPacks, Vec<DataError>>`. `LoadedPacks` contient le `Registry` et les avertissements (`Vec<DataWarning>`, traductions manquantes hors `en`). `DataError { file, field, kind }` : `file` est relatif au dossier des packs (séparateurs `/`), `field` est le chemin du champ (`-` pour le fichier entier), `kind` est un `DataErrorKind` (une variante par règle de `docs/DATA_FORMAT.md` § 11).

`Registry` (immuable, construit seulement par le chargeur) : `packs()` (ordre de chargement ; `PackDef::dir` est le dossier du pack relatif au dossier des packs, d'où partent ses chemins d'assets), `rules()`, `resource(&id)` / `resources()`, `aptitude(&id)` / `aptitudes()`, `aptitude_bounds()`, `room(&id)` / `rooms()`, `incident(&id)` / `incidents()`, `names()`, `text(langue, clé)` (repli sur `en`), `texts(langue)` (tous les textes d'une langue, sans repli, par clé), `languages()`. Les itérations suivent l'ordre des identifiants. Les définitions (`defs.rs`) gardent les chemins d'assets relatifs à leur pack ; les tableaux « par niveau » sont des `ByLevel<T>` lus par `get(niveau)` (1 à 3).

Conversions : unités → `Milli` (× 1 000), secondes → `Ms`, heures (`max_offline_hours`) → `Ms`, pourcentages (`refund_percent`) → `Bp` (× 100), fractions → `Bp`. Santé, dégâts et radiation sont en milli-points (`Milli`).

Les décimaux du JSON (ex. `0.15`) sont convertis en entiers **au chargement** à partir du texte (pas de passage par `f64` qui arrondirait différemment selon la plateforme) : on utilise `serde_json` avec la fonction `arbitrary_precision` et un parseur décimal dans `units.rs`. Dans les structures `raw`, un tel nombre est un `RawDecimal`, qui garde le texte exact du JSON ; les champs entiers sont des `u32`. Plus de 3 décimales pour une quantité, ou plus de 4 pour une fraction, est une erreur.

### 4.2 Schémas
Les JSON Schema de `schemas/` sont **générés** depuis les structures `raw` avec `schemars` (`openshelter-cli schema`, qui écrit ce que renvoie `data::raw::schemas()`, un fichier par type de fichier de pack). Ils servent aux moddeurs et aux éditeurs de texte. La CI vérifie que les schémas versionnés correspondent au code (`openshelter-cli schema --check`). On ne les édite jamais à la main.

### 4.3 Définitions et instances
- **Définition** (`RoomDef`) : immuable, dans le `Registry`.
- **Instance** (`Room`) : un exemplaire dans `GameState`, avec l'identifiant de sa définition et son propre état. Une instance ne copie jamais les valeurs de sa définition.

## 5. Sauvegarde
- `SaveFile { save_version, packs: Vec<PackRef>, rng, state }`, sérialisé en JSON par `serde`.
- Écriture sur disque côté Godot (`godot/platform/save_storage.gd`, dossier `user://saves/`), atomique (fichier temporaire puis renommage) avec copie de secours. Le core ne touche pas au disque pour les sauvegardes.
- Sauvegarde automatique : toutes les 60 s de jeu et à la mise en arrière-plan.
- Changement de format = `save_version` + 1, migration dans `save/migrations.rs` (transformation de `serde_json::Value`, une fonction par version), test de migration avec un fichier de sauvegarde de l'ancienne version versionné dans `crates/core/tests/fixtures/saves/`.

Politique des versions pendant la parité (décidée par T2.00) : `save_version` augmente **une fois par phase** (2 à la fin de la phase 2, 3, 4, 5 ensuite), dans la tâche de migration de la phase. Pendant la phase, les tâches qui ajoutent un champ à `GameState` lui donnent la valeur par défaut neutre écrite dans `GAME_RULES.md` (§ 9.13, 10.10, 11.11, 12.12), avec `#[serde(default)]` provisoire ; la tâche de migration écrit la fonction `migrate_v<n>_to_v<n+1>` (qui ajoute ces valeurs), la fixture de l'ancienne version et retire les défauts provisoires. Aucune version intermédiaire n'est publiée, donc aucune sauvegarde intermédiaire n'est à migrer.

État d'implémentation (T1.15) :
- `save::SAVE_VERSION = 8` depuis R.38 (`GAME_RULES.md` § 14.5). `Simulation::to_save()` donne le `SaveFile` (packs chargés dans l'ordre de chargement, `PackRef { id, version }` avec la version en texte `MAJOR.MINOR.PATCH`) ; `save::to_json` / `save::from_json` font le texte JSON. `from_json` lit d'abord `save_version` : absent ou non entier → `invalid_save`, supérieur à `SAVE_VERSION` → `save_from_future_version`, 0 ou sans migration → `unsupported_save_version` ; puis les migrations (`save/migrations.rs` : `migrate_v1_to_v2`, `migrate_v2_to_v3`, `migrate_v3_to_v4`, `migrate_v4_to_v5`, `migrate_v5_to_v6`, `migrate_v6_to_v7`, `migrate_v7_to_v8`) ; puis la désérialisation stricte (`deny_unknown_fields`).
- `Simulation::from_save(registry, save)` : chaque pack de la sauvegarde doit être chargé (`save_pack_missing`) et dans la même version exacte (`save_pack_version_mismatch`) ; un pack chargé absent de la sauvegarde est accepté. Le cache est reconstruit (`rebuild_cache`). Ne sont pas sauvegardés : le temps pas encore simulé (moins d'un pas, l'accumulateur de `advance`) et les événements non lus. Voir Q-017.
- Erreurs : `SaveError` (`invalid_save`, `save_from_future_version`, `unsupported_save_version`, `save_pack_missing`, `save_pack_version_mismatch`), dans `error.rs`.
- Fixture : `crates/core/tests/fixtures/saves/v1_test_minimal.json` (partie de `test_minimal` à 312,3 s, avec des rats et des pillards), chargée par `tests/save_roundtrip.rs` ; l'aller-retour est aussi un test de propriété (`tests/prop_invariants.rs`).
- Version 2 (T2.13) : `migrate_v1_to_v2` ajoute aux résidents `health_gained`, `rarity`, `training_elapsed`, `stage`, `parents`, `bond`, `pregnancy`, et à l'état `courtships` et `fallen`, avec les valeurs de `GAME_RULES.md` § 9.13 (un champ déjà présent est gardé). Fixture `v2_test_minimal.json` : un tombé, une grossesse, un enfant et un rapprochement.
- Version 3 (T3.09) : `migrate_v2_to_v3` ajoute à l'état `items`, `crafts`, `known_plans` et `themes_owned`, aux résidents (aussi ceux gardés par un tombé) `weapon` et `outfit`, et aux salles `theme`, avec les valeurs de `GAME_RULES.md` § 10.10. Fixture `v3_test_minimal.json` (contre le pack `test_equipment`, Q-100) : un chantier, un thème appliqué, des résidents équipés dont un tombé, un plan connu et un objet rangé.
- Version 4 (T4.13) : `migrate_v3_to_v4` ajoute à l'état `expeditions`, `quest_teams` et `quests_done` (vides), et `away: null` aux résidents (aussi ceux gardés par un tombé). Fixture `v4_test_minimal.json` : un explorateur en tours, un en retour, une équipe en combat (jauge, cible) et une autre devant un dialogue.
- Godot : `godot/platform/save_storage.gd` (`SaveStorage.write_save(path, text)`, `read_save(path)`, `has_save(path)`) écrit dans `<path>.tmp`, renomme l'ancienne sauvegarde en `<path>.bak`, puis renomme le temporaire ; la lecture reprend la copie de secours si le fichier principal manque ou est vide. Un fichier qui ne se charge pas (tronqué, abîmé) ne fait pas planter le jeu : l'écran titre propose la copie de secours (`restore_backup`), le fichier abîmé étant gardé en `<path>.corrupt` (R.06). Le dossier `user://saves/` et la sauvegarde automatique arrivent avec l'interface (T1.17 et suivantes).

## 6. Le pont Godot (`openshelter-godot`)

- Construit avec le crate `godot` (godot-rust / gdext), version figée (ADR-010).
- Expose **une seule classe** à Godot : `SimulationBridge` (hérite de `RefCounted`).
- Méthodes exposées (toutes en types Godot simples) :

| Méthode | Rôle |
|---|---|
| `load_packs(path: String) -> Array` | Charge les packs, renvoie la liste des erreurs (vide si OK) |
| `new_game(seed: int, mode: String, name: String) -> bool` | Nouvelle partie dans le mode (`""` : mode par défaut) pour l'abri `name` (`""` : un nom des packs) ; `false` (partie en cours gardée) si elle ne peut pas commencer |
| `load_save(json: String) -> Dictionary` | `{ "ok": bool, "error": String }` |
| `save() -> String` | JSON de sauvegarde |
| `advance(delta_ms: int) -> void` | |
| `apply(command: Dictionary) -> Dictionary` | `{ "ok": true }` ou `{ "ok": false, "error": "not_adjacent" }` |
| `drain_events() -> Array` | Tableau de `Dictionary` |
| `catch_up(offline_ms: int) -> Dictionary` | Rapport hors ligne (`duration_ms`, `produced`, `consumed`, `deaths`, `arrivals` par source) |
| `get_snapshot() -> Dictionary` | Instantané complet pour l'affichage (salles, monte-charges, résidents, incidents, stocks) |
| `get_changes() -> Dictionary` | Instantané incrémental : ce qui a changé depuis le dernier `get_snapshot` ou `get_changes` |
| `get_room(room_id: int) -> Dictionary` | Détail d'une salle |
| `query(name: String, args: Dictionary) -> Dictionary` | Fonctions de requête de § 3.10 |
| `get_definitions() -> Dictionary` | Définitions utiles à l'UI (salles constructibles, coûts, clés de texte, sprites) |

- Format des commandes : `{"type": "build_room", "def": "base:generator", "floor": 2, "column": 4}`. C'est la sérialisation `serde` de `Command` : le pont convertit le `Dictionary` en JSON puis le désérialise, ce qui évite d'écrire une conversion par commande.
- Une commande mal formée renvoie `{"ok": false, "error": "malformed_command"}`, jamais un plantage. **Aucun `panic!` ne doit traverser le pont** : chaque méthode exposée est protégée.
- Le pont ne contient **aucune règle de jeu**.
- Quantités converties pour l'affichage : `Milli` → `float` en unités, `Ms` → `int` en millisecondes.

État d'implémentation (T0.11, complété en T1.17) :
- Toutes les méthodes du tableau sont exposées. `save` renvoie `""` sans partie, `load_save` garde la partie en cours en cas d'échec.
- Organisation : `session.rs` (`Session`, Rust pur, sans type Godot, testé par `cargo test`) fait les appels au core ; `snapshot.rs`, `residents.rs`, `outside.rs` (phase 4), `tracker.rs`, `queries.rs` et `definitions.rs` construisent les arbres `serde_json::Value` (Rust pur, testés par `cargo test`) ; `bridge.rs` (`SimulationBridge`) ne fait que convertir les valeurs Godot et appeler la `Session` ; `convert.rs` contient les conversions core ↔ JSON (testées en Rust) et JSON ↔ `Variant` (testées par GUT, `godot/tests/test_bridge_smoke.gd` et `test_bridge_methods.gd`, un test par méthode).
- Les `Dictionary` sont construits depuis un arbre `serde_json::Value`, jamais depuis du texte JSON (`docs/PERFORMANCE.md` § 5). Clés toujours des `String` ; les listes d'entités sont des `Array` triés par identifiant (pas de `Dictionary` à clés entières).
- Chaque méthode passe par `session::guarded` (`std::panic::catch_unwind`) : un panic devient l'erreur `internal_error` et la partie en cours est abandonnée (elle peut être à moitié modifiée) ; les packs chargés sont gardés.
- `load_packs(path)` reçoit un chemin du système de fichiers (`ProjectSettings.globalize_path()` côté Godot) ; chaque erreur est un `Dictionary` `{"file", "field", "message"}` ; les avertissements (traductions manquantes) vont dans la sortie Godot (`push_warning`). Charger des packs termine la partie en cours ; un échec ne laisse aucun contenu chargé.
- `new_game(seed, mode, name)` : les 64 bits de l'`int` Godot sont la graine (tout entier est valide). `advance(delta_ms)` et `catch_up(offline_ms)` refusent une durée négative. Les méthodes sans valeur de retour, et celles qui renvoient un `Dictionary` vide en cas d'échec (`get_snapshot`, `get_changes`, `get_room`, `catch_up`, `get_definitions`), signalent l'erreur par `push_error` ; `get_room` d'une salle inconnue renvoie `{}` sans erreur.
- Codes d'erreur propres au pont (en plus de ceux de `CommandError::code()` et de `SaveError::code()`) : `no_packs`, `no_game`, `malformed_command`, `unknown_query`, `invalid_argument`, `internal_error`.
- `apply` convertit le `Dictionary` en arbre `serde_json::Value` (sans texte JSON) puis en `Command` ; clés texte uniquement, `float` non fini refusé ; un `float` n'est pas accepté là où la commande attend un entier ; champ inconnu refusé. Pour `assign_resident`, `room` absent vaut `null`.
- `drain_events()` : les événements gardent leur forme `serde` ; une quantité `Milli` d'un événement y reste un entier de milli-unités (la conversion en unités n'est faite que dans les instantanés, les requêtes et les définitions).

Conventions des valeurs : quantités (stocks, coûts, santé, radiation, dégâts) en `float` d'unités ; durées et instants en `int` de millisecondes (clés `*_ms`) ; probabilités en `int` de points de base (10 000 = 100 %) ; identifiants de contenu en `String` (`"test:generator"`) ; identifiants d'instances en `int` ; valeur absente : `null`.

**Instantané** (`get_snapshot()` et `get_changes()`, même format) :

```
{
  "time_ms": int,                         temps de jeu
  "stocks": {"<ressource>": float},       stocks présents dans l'état
  "capacities": {"<ressource>": float},   capacité des ressources limitées (absente : illimitée)
  "population": int, "population_capacity": int, "max_population_reached": int,
  "rooms": [Salle], "removed_rooms": [int],
  "elevators": [MonteCharge], "removed_elevators": [int],
  "residents": [Résident], "removed_residents": [int],
  "incidents": [Incident], "removed_incidents": [int],   (incidents : identifiant de leur salle)
  "fallen": [Tombé], "removed_fallen": [int],             (phase 2)
  "items": [Objet], "removed_items": [int],               (phase 3)
  "shelter_name": String,                                 vide : abri sans nom (R.25)
  "inventory_count": int, "inventory_capacity": int,      objets rangés et places
  "known_plans": [String], "themes_owned": [String],      recettes et thèmes (identifiants)
  "craft_progress": [{"room": int, "elapsed_ms": int, "cycle_ms": int}]  chaque atelier en chantier
                    (cycle_ms : 0 avant le premier pas),
  "progress": [{"room": int, "elapsed_ms": int, "cycle_ms": int}]  chaque salle "producing"
  "expeditions": [Expédition], "removed_expeditions": [int],  (phase 4 ; identifiant : le résident)
  "teams": [Équipe], "removed_teams": [int],               (phase 4)
  "quests_done": [String],                                 quêtes réussies au moins une fois
  "robots": [Robot], "removed_robots": [int],              (phase 5, comme les lignes suivantes)
  "mode": String | null,                                   mode de la partie (queries::current_mode)
  "crates": {"<caisse>": int},                             caisses possédées
  "objectives": [{"slot", "objective": String | null, "progress", "target", "complete",
                  "reward": {"<ressource>": float}}],        récompense dans ce mode ;
                                                           absent si rien n'a changé
  "achievements": [String],                                succès obtenus
  "visitor": {"room": int, "leaves_ms": int} | null,
  "calendar": {"year", "month", "day"} | null,             dernière date envoyée
  "active_seasons": [String], "decor": [String]            saisons actives et leurs décorations
}
Robot      = {"id", "def", "health": float, "place" ("idle" | "floor" | "exploring" | "returning" |
              "broken"), "floor": int | null, "started_ms", "arrives_ms" (retour), "rounds": int |
              null, "cells": float | null (piles ramassées)}
Expédition = {"resident", "phase" ("outbound" | "returning" | "returned" | "fallen"),
              "started_ms", "arrives_ms": int | null (retour), "rounds", "medkits", "antirads",
              "loot": Butin, "journal_count", "journal_dropped"} (les entrées : requête
              expedition_journal ; santé et radiation : le Résident, ou le Tombé)
Équipe     = {"id", "quest", "members": [int] (ordre des places, tombés compris), "medkits",
              "loot": Butin, "phase" ("outbound" | "dialogue" | "combat" | "walking" |
              "returning"), "room": int | null (salle de quête), "deadline_ms": int | null,
              "outcome": "completed" | "abandoned" | null, "combat": null | {"since_ms",
              "target": int | null, "foes": [{"enemy", "health": float, "next_ms"}],
              "fighters": [{"resident", "next_ms", "gauge": int (points de base),
              "ready_ms": int | null, "armed": int | null (multiplicateur, points de base)}]}}
Butin      = {"resources": {"<ressource>": float}, "items": [String], "plans": [String]}
Salle      = {"id", "def", "floor", "column" (colonne de gauche), "modules", "width" (colonnes),
              "level", "state" ("idle" | "producing" | "ready"), "powered" (false : désactivée
              par une pénurie), "residents": [int], "capacity": int | null, "incident": "<type>" | null,
              "cycle_status": "running" | "ready" | "no_resident" | "unpowered" | "incident" | null
              (null sans production ni recrutement, queries::cycle_status),
              "courtship": {"female": int, "male": int} | null,
              "theme": "<thème>" | null, "craft": {"recipe", "ready"} | null}
Objet      = {"id", "def", "equipped_by": int | null (résident, tombé compris ; null : rangé),
              "bonus": int | null (valeur d'un animal, en points de base)}
MonteCharge = {"id", "floor", "column"}
Résident   = {"id", "first_name", "last_name", "sex" ("female" | "male"), "level",
              "legend": "<résident légendaire>" | null (§ 13.4), "xp",
              "xp_current", "xp_next" (seuils du niveau courant et du suivant, queries::xp_progress ;
              null sans niveaux, "xp_next" null au dernier), "rarity": "<rareté>" | null (celle par
              défaut s'il n'en a pas ; null sans rarities.json), "morale" (0-100), "health": float,
              "radiation": float, "max_health": float (maximum effectif, radiation déduite),
              "full_health": float (maximum avant radiation), "room": int | null (sas),
              "stage": "adult" | "child", "grows_at_ms": int | null,
              "pregnancy": {"father": int, "due_ms": int} | null,
              "bond": {"partner": int, "until_ms": int} | null, "parents": [mère, père] | null,
              "training": {"aptitude", "value"} | null (dans une salle d'entraînement),
              "weapon": int | null, "outfit": int | null, "pet": int | null (objets équipés),
              "away": null | "exploring" | "quest" (phase 4), "team": int | null,
              "aptitudes": {"<aptitude>": int} (valeurs effectives), "base_aptitudes": {"<aptitude>": int}}
Tombé      = {"id", "first_name", "last_name", "sex", "level", "legend", "rarity",
              "place": int | null (salle où il est tombé ; null : le sas, ou dehors si "away"
              n'est pas null), "away": null | "outside" | "quest", "team": int | null, "fell_at_ms",
              "revive_cost": float | null}
Incident   = {"room", "def", "origin" ("random" | "rush" | "raid"), "health": float,
              "max_health": float (santé au départ), "started_ms", "spread": bool,
              "at_door": bool (pillards devant la porte),
              "raid": null | {"door": float (santé de la porte), "door_max": float,
                              "inside": bool, "visited": [int]}}
```

- `get_snapshot()` renvoie tout (listes `removed_*` vides) ; à appeler au début d'une partie ou après un chargement. `get_changes()` ne renvoie, dans `rooms`, `elevators`, `residents`, `incidents`, `fallen` et `items`, que les entités nouvelles ou changées depuis le dernier appel de l'une des deux méthodes, et dans `removed_*` celles qui ont disparu ; les champs d'en-tête, `progress` et `craft_progress` sont toujours complets (taille fixe ou proportionnelle aux salles en production). Une nouvelle partie, un chargement de sauvegarde ou de packs remettent le suivi à zéro : le `get_changes()` suivant renvoie tout.
- Le suivi (`tracker.rs`) garde la dernière valeur envoyée de chaque entité et la compare aux valeurs du core avant toute conversion : une entité inchangée ne coûte aucune allocation. La progression du cycle n'entre pas dans la comparaison des salles (elle change à chaque pas) : elle est envoyée dans `progress`. Un résident change dès que sa santé, son moral, son expérience ou sa salle change (l'avance d'un entraînement, qui change à chaque pas, ne compte pas : elle est dans `trainees` du détail de la salle ; de même l'avance d'un rapprochement n'est pas envoyée) ; un incident dès que sa santé (ou celle de la porte) change.

**Détail d'une salle** (`get_room(id)`) : les champs de `Salle`, plus `"elapsed_ms"`, `"cycle_ms"` (`null` hors production), `"upgrade_cost": float | null` (`null` au niveau 3), `"destroy_refund": float | null`, `"rush_heat": int`, `"rush_fail_percent": int | null` (`null` sans production), `"generator_distance": int | null` (`null` sans générateur atteignable), `"incident_detail": Incident | null`, `"collect": {"resource", "amount": float, "bonus": float, "bonus_chance": int, "extra": [{"resource", "amount": float}]} | null` (prochaine collecte, `null` sans production), `"craft": {"recipe", "elapsed_ms", "cycle_ms", "ready"} | null` (remplace le `craft` court), `"trainees": [{"resident", "aptitude", "value", "elapsed_ms", "remaining_ms": int | null}]` (vide hors salle d'entraînement ; `remaining_ms` null au maximum ou salle arrêtée), `"door": {"health": float, "next": float | null} | null` (sas avec porte : santé au prochain raid et après amélioration), `"salon": {"cost": float, "next": float | null} | null` (salon de coiffure : prix d'un changement à ce niveau et au suivant, `queries::salon_prices`), `"couples": {"courtship": {"female", "male", "percent", "remaining_ms": int | null} | null, "bonds": [{"female", "male", "remaining_ms"}], "pregnancies": [{"mother", "remaining_ms"}], "blocker": "unpowered" | "incident" | "empty" | "alone" | "same_sex" | "taken" | "related" | null, "place_limit": "shelter_full" | "population_limit" | null} | null` (dortoir avec `rules.family`, `queries::couple_status` ; `remaining_ms` du rapprochement null en pause, d'une grossesse 0 quand la naissance attend une place).

**Phase 5, requêtes** : `objectives` (comme le champ de l'instantané), `objective_reroll_delay` (`int` en millisecondes, 0 : permis ; `queries::reroll_delay`), `achievements` (`[{"id", "progress", "target", "obtained", "reward"}]`), `robot_status` (`robot` : `{"max_health", "repair_cost", "explores", "floors": [int], "store", "send", "recall", "repair": code d'erreur | null, "returns_in_ms": int | null} | null` ; chaque code est celui que la commande répondrait maintenant, `queries::robot_status`), `notification_forecast` (`[{"delay_ms", "kind", "subject": int | null}]`, pour T5.19).

**Phase 5, définitions** : `items` portent `"pet": {"bonus", "min", "max"} | null` (points de base) et `"sprite"` (marche d'un animal) ; `rooms` portent `"door": [float] | null` (santé par niveau) ; `robots` (`id`, `pack`, `name_key`, `rarity`, `health`, `collect_interval_ms`, `combat_dps`, `repair_cost`, `explore: {"cells_min", "cells_max", "max_ms"} | null`, `sprite`), `crates` (`id`, `pack`, `name_key`, `icon`, `cards`), `objectives` (`id`, `pack`, `kind` `"daily"` | `"achievement"`, `text_key` avec `{target}`, `stat`, `season`, `reward: {"resources", "crates", "loot"}`), `modes` (`id`, `name_key`, `description_key`), `default_mode`, `seasons` (`id`, `name_key`, `decor`).

**Parité (R.18 et R.20), définitions** : les `quests` portent `"daily": bool` et leurs `rewards` aussi `"crates": {"<caisse>": int}` et `"legends": ["<résident>"]` ; `legends` (`id`, `pack`, `first_name`, `last_name`, `sex`, `description_key`). Les sacs de butin portent `"legends": ["<résident>" | null]`, et une carte de caisse peut être `{"type": "legend", "legend": "<résident>" | null}`.

**Requêtes** (`query(name, args)`) : renvoie `{"ok": true, "value": …}` ou `{"ok": false, "error": "<code>"}`. Arguments exacts (manquant, en trop ou de mauvais type : `invalid_argument`) ; une valeur que le core ne connaît pas (salle inconnue…) donne `"value": null`. `elevator_cost`, `text`, `texts`, `is_room_buildable`, `default_shelter_name` et `is_valid_shelter_name` n'ont besoin que des packs ; les autres d'une partie (`no_game`).

| Nom | Arguments | Valeur (fonction du core) |
|---|---|---|
| `build_cost` | `def` | `float \| null` (`queries::build_cost`) |
| `is_room_unlocked` | `def` | `bool \| null` (`queries::is_room_unlocked`) |
| `salon_cost` | — | prix d'un changement d'apparence au salon de coiffure alimenté le moins cher, ou `null` (§ 14.2). Les définitions des quêtes donnent `daily` et `weekly` ; elles donnent aussi `appearance` et le champ `salon` des salles ; l'instantané d'un résident donne `look` : les indices, la forme (`style`) et les couleurs (`hair`, `outfit`) |
| `default_shelter_name` | `seed` | `String` (`queries::default_shelter_name`, § 14.1) |
| `is_valid_shelter_name` | `name` | `bool` (`queries::is_valid_shelter_name`) |
| `elevator_cost` | — | `float` (`queries::elevator_cost`) |
| `upgrade_cost` | `room` | `float \| null` (`queries::upgrade_cost`) |
| `destroy_refund` | `room` | `float \| null` (`queries::destroy_refund`) |
| `upgrade_preview` | `room` | `{"level", "next_level", "modules", "next_modules", "cost": float, "error": String \| null, "stats": [{"stat", "resource": String \| null, "now", "next", "change": "better" \| "worse" \| "same"}]} \| null` (`queries::upgrade_preview`, R.44 ; `null` au dernier niveau ; `stat` : `width`, `places`, `output`, `bonus_cells`, `cycle` et `training_time` (ms), `population_places`, `storage`, `inventory_places`, `radio_morale`, `quest_teams`, `door_health`, `salon_price`, `craft_rarity` (identifiant), `power_need`) |
| `room_capacity` | `room` | `int \| null` (`queries::room_capacity`) |
| `effective_aptitude` | `resident`, `aptitude` | `int \| null` (`queries::effective_aptitude`) |
| `rush_heat` | `room` | `int` (`queries::rush_heat`) |
| `rush_fail_chance` | `room` | `int` en points de base `\| null` (`queries::rush_fail_chance`) |
| `rush_fail_percent` | `room` | `int \| null` (`queries::rush_fail_percent`) |
| `room_placements` | — | `[{"column", "floor"}]` (`queries::room_placements`) |
| `elevator_placements` | — | `[{"column", "floor"}]` (`queries::elevator_placements`) |
| `storage_capacity` | `resource` | `float \| null` (`null` : illimitée, `GameState::storage_capacity`) |
| `generator_distance` | `room` | `int \| null` (`GameState::generator_distance`) |
| `text` | `language`, `key` | `String \| null` (`Registry::text`, repli sur `en`) |
| `texts` | `language` | `{"<clé>": String}` (`Registry::texts`, sans repli ; vide pour une langue inconnue) |
| `is_room_buildable` | `def` | `bool \| null` (`queries::is_room_buildable`) |
| `room_build_options` | `def` | `{"cost": float, "unlocked": bool, "affordable": bool, "cells": [{"column", "floor"}]} \| null` (`queries::room_build_options`) |
| `elevator_build_options` | — | même forme (`queries::elevator_build_options`) |
| `resident_max_health` | `resident` | `float \| null` (`queries::resident_max_health`) |
| `incident_max_health` | `room` | `float \| null` (`queries::incident_max_health`) |
| `collect_preview` | `room` | `{"resource", "amount", "bonus", "bonus_chance"} \| null` (`queries::collect_preview`) |
| `cycle_status` | `room` | `String \| null` (`queries::cycle_status`) |
| `cycle_preview` | `room`, `resident` | `int` en millisecondes `\| null` (`queries::cycle_preview`) |
| `aptitude_fit` | `resident`, `room` | `{"aptitude": String \| null, "value": int \| null, "best": bool} \| null` (`queries::aptitude_fit` : aptitude principale de la salle, valeur effective du résident, meilleure aptitude du résident, ex aequo compris ; `null` pour un résident ou une salle inconnus) |
| `assignment_options` | `resident` | `[{"room": int, "aptitude", "value", "best" (comme `aptitude_fit`), "residents": int, "capacity": int}]` (`queries::assignment_options`, dans son ordre ; vide pour un résident inconnu) |
| `medkit_preview` | `resident` | `float \| null` : santé qu'une trousse rendrait, 0 en pleine santé (`queries::medkit_preview`, stock non vérifié) |
| `antirad_preview` | `resident` | `float \| null` : radiation qu'un anti-rad retirerait (`queries::antirad_preview`) |
| `revive_cost` | `resident` | `float \| null` (`queries::revive_cost`, tombés seulement) |
| `xp_progress` | `resident` | `{"level", "xp", "current", "next": int \| null} \| null` (`queries::xp_progress`) |
| `resident_rarity` | `resident` | `String \| null` (`queries::resident_rarity`) |
| `training_status` | `resident` | `{"aptitude", "value", "remaining_ms": int \| null} \| null` (`queries::training_status`) |
| `inventory` | — | `[Objet]` : les objets rangés (`queries::inventory`) |
| `inventory_capacity` | — | `int` (`queries::inventory_capacity`) |
| `craft_options` | `room` | `[{"recipe", "error": "<code>" \| null}]` : les recettes de l'atelier et le refus qu'aurait `start_craft` (`queries::craft_options` ; vide hors atelier) |
| `craft_status` | `room` | `{"recipe", "elapsed_ms", "cycle_ms", "ready"} \| null` (`queries::craft_status`) |
| `equip_preview` | `resident`, `item` | `{"<aptitude>": int} \| null` : aptitudes effectives avec l'objet équipé (`queries::equip_preview` ; `null` pour un objet non équipable) |
| `equip_candidates` | `item` | `[{"resident": int, "aptitudes": {"<aptitude>": int}}]` : `queries::equip_preview` de chaque résident, en une seule demande, dans l'ordre des identifiants (vide pour un objet non équipable ou inconnu) |
| `available_quests` | — | `[String]` (`queries::available_quests`) |
| `is_quest_available` | `quest` | `bool` (`queries::is_quest_available`) |
| `quest_slots` | — | `int` : équipes en même temps (`queries::quest_slots`) |
| `quest_record` | `quest` | `{"successes", "last_success_ms"} \| null` (`queries::quest_record`) |
| `expedition_journal` | `resident` | `{"dropped", "entries": [{"round", "key": String \| null, "resident", "hours", "enemy"?, "item"?, "resource"?, "amount"?: float}]} \| null` (`queries::expedition_journal`, `JournalEntry::text_key` ; `enemy`, `item`, `resource` sont des clés de nom) |
| `critical_window` | `team`, `resident` | `{"ready_ms", "cycle_ms", "perfect_ms"} \| null` (`queries::critical_window`) |
| `accelerator_cost` | `target` (`{"expedition": id}`, `{"team": id}`, `{"craft": salle}`) | `int \| null` (`queries::accelerator_cost`) |
| `departure_check` | `resident` | `{"explore": "<code>" \| null, "quest": "<code>" \| null}` (`queries::departure_check`) |
| `exploration_refusal` | — | code du refus qui vaut pour tout l'abri (exploration absente, limite d'explorateurs atteinte), ou `null` (`queries::exploration_refusal`, R.39) |
| `expedition_risk` | `resident`, `medkits`, `antirads` | `{"level": "safe" \| "warning" \| "high", "factors": [{"reason", "resident": int \| null, "value", "needed"}]}` ou `null` sans `rules.risk` (`queries::expedition_risk`) ; `reason` : `low_level`, `low_health`, `few_medkits`, `few_antirads`, `unarmed`, `short_team` |
| `quest_risk` | `quest`, `team` (liste d'identifiants), `medkits` | même forme ; `null` aussi tant que l'équipe est vide (`queries::quest_risk`) |
| `recall_duration` | `resident` | `int` en millisecondes `\| null` : retour si rappelé maintenant (`queries::recall_duration`) |
| `swap_preview` | `resident`, `room` | `{"evicted": int, "destination": int \| null} \| null` (`queries::swap_preview` : qui quitterait la salle pleine et où il irait, `null` : sas ; `null` si `swap_resident` serait refusée) |

**Définitions** (`get_definitions()`) : `{"packs": [{"id", "dir", "version", "name_key", "description_key"}], "rules": {"currency", "food_resource", "water_resource", "power_resource", "fortune_aptitude", "base_max_health", "elevator_cost", "door_health", "max_offline_ms", "grid_columns", "grid_floors", "module_columns", "max_modules", "max_level" (des salles), "max_name_chars", "progression": {"max_level", "health_aptitude"} | null, "family": {"courtship_aptitude", "pregnancy_ms", "childhood_ms"} | null, "recruitment": {"radio_morale_cap"} | null, "healing": {"medkit_resource", "antirad_resource", "medkit_heal_bp", "antirad_remove_bp"} | null, "revive": {"cost_base", "cost_per_level"} | null}, "resources": [{"id", "pack", "name_key", "icon", "base_capacity": float | null, "shown_in_hud", "hud_group": "<groupe>" | null, "hud_order"}], "hud_groups": [{"id", "pack", "name_key", "order", "alert_on_empty", "prominent"}] (dans l'ordre de la barre), "aptitudes": [{"id", "pack", "name_key", "short_key", "icon"}], "aptitude_bounds": {"base_min", "base_max", "bonus_max"} | null, "items": [TypeDObjet], "recipes": [Recette], "themes": [Thème], "rarities": [{"id", "pack", "name_key", "rank", "color", "aptitude_min", "aptitude_max"}], "default_rarity": "<rareté>" | null, "rooms": [TypeDeSalle], "incidents": [TypeDIncident], "languages": [String]}`. Un type de salle reprend les champs de `docs/DATA_FORMAT.md` (`category` en texte, `work_gesture` en texte ou `null`, `buildable` : `queries::is_room_buildable`, tableaux par niveau en listes de 3 valeurs, `base_cycle_ms` en millisecondes, `sprites` : liste par niveau d'une liste par largeur), un type d'incident aussi (`spread_after_ms`, `move_after_ms`). Phase 2 : un type de salle a aussi `"training": {"time_per_point_ms": [3]} | null` et `"recruitment": {"base_cycle_ms": [3], "aptitude_weight", "morale_bonus": [3]} | null`, et son `storage_bonus` a `"extra_amounts": {"<ressource>": [3]}`. Phase 3 : `rules.equipment` (`{"scrap_resource", "inventory_base_capacity", "xp_per_craft", "plan_duplicate_scrap"} | null`), un type de salle a aussi `"crafting": {"kinds", "max_rank": [3], "aptitude_weight"} | null` et `"inventory_bonus": [3] | null` ; `TypeDObjet` = `{"id", "pack", "name_key", "description_key", "kind" ("weapon" | "outfit" | "junk"), "rarity", "scrap_value", "icon", "damage": [min, max] | null, "aptitude_bonus": {} | null, "sprite": String | null}` ; `Recette` = `{"id", "pack", "kind" ("weapon" | "outfit" | "theme"), "result", "cost": {}, "ingredients": [{"item", "count"}], "base_time_ms", "requires_plan"}` ; `Thème` = `{"id", "pack", "name_key", "rarity", "rooms": {"<type de salle>": sprites par niveau et largeur}}`. Les chemins d'assets restent relatifs à leur pack (`pack` = préfixe de l'identifiant).

**Rapport d'absence** (`catch_up`) : `{"duration_ms", "produced", "consumed", "deaths", "arrivals", "crafts_ready": [int], "explorers_returned": [{"resident", "cells": float, "items": [String]}], "explorers_fallen": [int], "quests": [{"quest", "result" ("completed" | "abandoned" | "failed")}]}` (`crafts_ready` : ateliers dont le chantier attend la collecte).

**Définitions de la phase 4** : `"exploration": {"round_ms"} | null`, `"enemies": [{"id", "pack", "name_key", "health": int, "damage": [min, max], "attack_interval_ms", "sprite"}]`, `"locations": [{"id", "pack", "name_key", "map": [x, y], "travel_ms", "icon"}]`, `"quests": [{"id", "pack", "name_key", "description_key", "location", "team_size", "recommended_level", "requires": {"population", "office_level", "quests"}, "repeat_after_ms": int | null, "rooms": [{"dialogue": null | {"text_key", "options": [{"text_key", "default", "check": null | {"aptitude", "difficulty"}}]}, "enemies": [{"enemy", "count"}], "loot": "<table>" | null}], "rewards": {"resources", "xp", "items", "plans", "loot"}}]` ; un type de salle a aussi `"max_count": int | null` et `"quest_office": {"slots": [3]} | null` ; `rules` a aussi `"outside": {"max_explorers", "max_carried"} | null`, `"quests": {"max_carried", "dialogue_timeout_ms", "crit_cycle_ms"} | null`, `"accelerator": {"resource", "per_unit_ms"} | null`.

**Manques pour l'interface** : la liste établie en T1.17 (salle constructible, emplacements valides avec coût et déblocage, santé maximale d'un résident et d'un incident, production à la collecte et chance de bonus, cycle en pause, durée de cycle prévue, dossier du pack, clés de texte) est couverte depuis T1.17b (requêtes ci-dessus, `PackDef::dir`, champs ajoutés à l'instantané et aux définitions). Toute nouvelle donnée calculée dont l'UI a besoin suit le même chemin : fonction du core, puis requête ou champ du pont.

## 7. L'affichage (`godot/`)
- `main.gd` possède le `SimulationBridge`. Il est le seul à l'appeler ; il diffuse les événements par un bus de signaux (`game_events.gd`, autoload).
- Les vues lisent l'instantané ou réagissent aux événements, sans garder de copie de l'état : le seul miroir est `SnapshotStore` (dernière version de chaque entité, nécessaire puisque `get_changes()` n'envoie que ce qui change), possédé par `main.gd`.
- Une `RoomView` est liée à un identifiant de salle, pas à un objet.
- Toute chaîne visible passe par `tr()`.
- Les écrans (`ui/`) sont ouverts par un `ScreenManager`.
- État d'implémentation (T0.13) :
  - `main.tscn` / `main.gd` (classe `Main`) : au démarrage, `load_packs` sur `packs_path` (propriété exportée, défaut `res://../packs`, le dossier `packs/` du dépôt) ; en cas d'erreur, `ui/data_error_screen.tscn` (`DataErrorScreen`) liste chaque erreur (`fichier: champ: message`, messages du core non traduits) et la boucle ne tourne pas ; sinon `new_game` avec une graine tirée par `RandomNumberGenerator.randomize()` (le menu de partie arrive en T1.26), puis à chaque frame `advance()` avec le temps réel converti en millisecondes entières (la fraction de milliseconde est gardée pour la frame suivante), `drain_events()` et l'affichage du temps de jeu (`HH:MM:SS`, clé `ui.main.game_time`) ;
  - depuis T1.17 : `get_snapshot()` une fois au début de la partie (signal `GameEvents.snapshot_received`), puis à chaque frame `advance()`, `drain_events()` et `get_changes()` (signal `GameEvents.changes_received`), dans cet ordre (`docs/PERFORMANCE.md` § 5) ; le temps de jeu est lu dans l'instantané reçu ;
  - `game_events.gd` (autoload `GameEvents`) : signaux `packs_load_failed(errors)`, `game_started`, `snapshot_received(snapshot)`, `changes_received(changes)`, `sim_event_received(event)`, émis seulement par `main.gd` ;
  - textes de l'interface : `godot/localization/ui.csv` (colonnes `keys,en,fr`), importé par Godot en `ui.en.translation` et `ui.fr.translation` (versionnés, déclarés dans `project.godot`).
  - depuis T1.18 : `main.gd` charge le contenu (`game/content.gd`, `Content` : définitions indexées, textures lues sur le disque dans le dossier du pack (`Image.load_from_file`, cache), textes des packs ajoutés au `TranslationServer` par la requête `texts`), tient `store` (`game/snapshot_store.gd`, `SnapshotStore`, mis à jour avant l'émission de `snapshot_received` et `changes_received`) et offre aux vues `send_command` (refus : signal `GameEvents.command_failed(code)`), `ask` (requête, `null` en cas d'échec) et `room_detail` ; propriété `game_seed` (négative : tirée au hasard) ; scène : `World` (`Shelter` : `ShelterView`, caméra), `Hud` (`CanvasLayer`) ; `ShelterView` (`shelter/`) dessine la grille (cellule de 64 × 128 px, un module = sprite de 192 × 128), une `RoomView` par salle (sprite du niveau et de la largeur, nom traduit, résidents/capacité, barre de cycle depuis `progress`, repère de production prête, ombre si désactivée ; rectangle uni sans sprite) et une `ElevatorView` par monte-charge, créées, modifiées ou retirées selon `rooms`/`removed_rooms` de chaque instantané ; un clic sur une salle (`room_clicked`) collecte une salle prête, sinon émet `GameEvents.room_selected` ;
  - depuis T1.19 : `ShelterCamera` (`shelter/shelter_camera.gd`, caméra de `World`) : glisser pour déplacer, molette, geste d'agrandissement ou pincement à deux doigts pour zoomer (0,35 à 2), vue bornée à `ShelterView.view_bounds()` (grille, ciel, marge) ; un appui sans déplacement de plus de 12 px est un clic (`clicked`, transmis à `ShelterView.click_at`) ; un appui accepté par `grab_started` est une prise (T1.24) ; un seul doigt arrive par l'émulation souris de Godot ; mise à l'échelle `canvas_items`/`expand` (`project.godot`) ;
  - depuis T1.20 : `ResidentLayer` (`shelter/resident_layer.gd`, nœud `World/Shelter/Residents`) montre chaque résident dans sa salle (sans salle : le sas) par une `ResidentView` prise dans un pool et rendue à la disparition du résident (jamais libérée) ; mise à jour juste après les salles (signal `ShelterView.rooms_updated(changes, full)`), seulement pour les résidents qui changent de salle et quand des salles changent ; la marche d'un bout à l'autre de la salle est un effet d'affichage (générateur local, sans effet sur la partie), arrêté hors écran (`VisibleOnScreenNotifier2D`) ;
  - depuis R.46 et R.47 : la figure est dessinée par `ResidentPainter` à partir d'une `ResidentPose` (positions des membres), les objets de travail par `ResidentProps` ; `ResidentActions` donne les animations, leurs images, le geste de chaque type de salle (`work_gesture` du pack, sinon lu dans sa définition et les règles) ; `ResidentView` ne se redessine que quand l'image change, et plus simplement sous le zoom 0,6 ;
  - depuis T1.21 : `Hud/ResourceBar` (`ui/resource_bar.gd`) : stock/capacité et jauge de chaque ressource `shown_in_hud` (monnaie sans capacité : stock seul), population/capacité ; depuis R.42, un cadre par groupe des packs (`hud_groups`, `docs/DATA_FORMAT.md` § 3), la population à droite ; une ressource limitée à 0 d'un groupe `alert_on_empty` clignote en rouge ; si la barre dépasse l'écran, elle passe à la disposition plus serrée suivante (`LAYOUTS`) ; `ShelterCamera.top_inset` laisse toujours voir le sas sous la barre ; textes réécrits seulement s'ils changent ; `ui/ui_style.gd` (`UiStyle`) regroupe le style des panneaux, boutons (48 px au moins) et couleurs ;
  - depuis T1.22 : `Hud/BuildMenu` (`ui/build_menu.gd`) : une entrée par type `buildable` et le monte-charge, avec coût, déblocage et moyens lus par `room_build_options` / `elevator_build_options` (relus à l'ouverture et quand des salles changent) ; choisir une entrée montre les cellules valides (`PlacementLayer`, `World/Shelter/Placement`), un clic sur l'une envoie `build_room` ou `build_elevator` ; `Hud/NotificationFeed` (`ui/notification_feed.gd`) montre les commandes refusées par leur texte `error.<code>` (toutes les clés dans `ui.csv`), qui s'effacent après 4 s ;
  - depuis T1.23 : `Screens/ScreenManager` (`ui/screen_manager.gd`, `CanvasLayer` 10) ouvre et ferme les écrans en pile (`open(screen, modal)`, `close`, `find(type)`, fond assombri pour un écran modal), l'action `ui_cancel` ferme l'écran du dessus ou émet `back_on_empty` ; l'écran d'erreurs de données y est ouvert ; `RoomPanel` (`ui/room_panel.gd`, ouvert sur `GameEvents.room_selected`) montre `get_room` (état du cycle `ui.cycle.<statut>`, production et bonus, incident, résidents avec l'aptitude de la salle, places) et les boutons collecter, améliorer (coût), accélérer (risque `rush_fail_percent`), détruire (remboursement, après `ConfirmDialog`) ; il se relit quand sa salle est dans un instantané et se ferme quand elle disparaît ;
  - depuis T1.24 : glisser-déposer d'un résident par les `Callable` de saisie de `ShelterCamera` (`ResidentLayer.begin_drag`, `drag_to`, `end_drag`) : lâché sur une autre salle, il envoie `assign_resident` ; refus ou lâcher hors salle : le résident revient dans sa salle et l'erreur traduite s'affiche ; `ResidentList` (`ui/resident_list.gd`, bouton `Hud/ResidentsButton`, écran modal) : `Tree` triable par colonne (nom, niveau, aptitudes, moral, santé, salle), lue dans `SnapshotStore`, reconstruite au plus deux fois par seconde quand des résidents changent ;
  - depuis T1.25 : `World/Shelter/Incidents` (`IncidentLayer`, sous les résidents) : un `IncidentView` par salle en incident, mis à jour par `incidents` et `removed_incidents` des instantanés : sprite `effect` du type (teinte clignotante s'il manque), barre de santé `health / max_health`, et pour des pillards devant la porte barre de la porte `raid.door / raid.door_max` ; crochet sonore : `IncidentView.player` (`AudioStreamPlayer2D`) joue en boucle l'asset `sound` du type (`Content.sound`, `.ogg` ou `.wav`), aucun pack n'a de son pour l'instant (Q-006, point 6), donc rien ne joue ; `NotificationFeed` montre aussi les événements `incident_started`, `incident_spread`, `raiders_moved`, `incident_resolved`, `door_destroyed`, `resident_died`, `room_unlocked`, `storage_full`, `room_disabled` (`ui.notify.<type>`), sans répéter un message encore affiché ;
  - depuis T1.26 : sauvegarde par `main.gd` dans `save_path` (`user://saves/shelter.json` ; vide : ni lecture ni écriture, pour les tests), enveloppe `{"envelope": 1, "saved_at", "game"}` écrite par `SaveStorage` : toutes les 60 s de temps de jeu, à la mise en arrière-plan (`NOTIFICATION_APPLICATION_PAUSED`, perte du focus), à la fermeture et depuis le menu pause ; au démarrage, une sauvegarde est chargée et l'absence rattrapée (`catch_up`), de même au retour d'arrière-plan sur mobile ; dès 60 s d'absence, `OfflineReportScreen` (`ui/offline_report_screen.gd`) montre la durée, les ressources produites et consommées et les morts du rapport ; `PauseMenu` (`ui/pause_menu.gd`, bouton `Hud/PauseButton` ou « retour » sans écran ouvert) : reprendre, sauvegarder, quitter, la simulation n'avance pas tant qu'il est ouvert (Q-040) ;
  - depuis T1.30 : `Main.aptitude_fit(resident, room)` (requête `aptitude_fit`) ; `ui/fit_format.gd` (`FitFormat`) écrit l'abréviation de l'aptitude et la valeur (« VIG 4 », suivi de « (meilleure) »), en vert si c'est la meilleure aptitude du résident, en ambre sinon ; le panneau de salle montre l'aptitude de la salle et la valeur de chaque résident ; `ResidentList` met en évidence l'aptitude utilisée par la salle de chaque résident (fond et couleur) et a une colonne « Poste » triable ; pendant un glisser, `ResidentLayer` encadre la salle survolée avec le même badge (`RoomView.set_drop_hint`) et remplit la carte `DragCard` (nœud du `Hud`, en bas au centre de l'écran) ; `Content` indexe les aptitudes (`aptitude_def`, `aptitude_short`, `room_aptitude`) ;
  - depuis T1.31 : sélectionner une ligne de `ResidentList` ouvre `AssignDialog` (`ui/assign_dialog.gd`, écran modal) : un bouton par salle de `assignment_options` (nom, étage, places, compatibilité colorée), « Désaffecter » si le résident a une salle ; un choix envoie `assign_resident` ;
  - depuis T1.32 : lâché sur une salle pleine, un résident est échangé (`swap_resident`) si `swap_preview` nomme un résident à évincer, sinon `assign_resident` ; pendant le survol, la carte `DragCard` dit qui partirait et où (`SwapFormat`, `ui/swap_format.gd`) ; `AssignDialog` propose aussi les salles pleines où un échange est possible ;
  - depuis T1.33 : le HUD n'a plus que la barre de ressources (avec la population), le temps de jeu, les notifications et une rangée de boutons `Hud/Buttons` (Construire, Résidents, Menu) ; le menu de construction est un mode : `BuildMenu` (nœud `Hud/BuildMenu`, sans panneau) ouvre `BuildScreen` (`ui/build_screen.gd`, écran non modal du `ScreenManager` ; depuis R.15 : `BuildCarousel`, un `TouchScroll` horizontal à glisser, inertie, molette et flèches, avec une `BuildCard` par type `buildable` et le monte-charge, vignette dessinée comme dans l'abri ; les salles débloquées d'abord, par catégorie, coût de base et identifiant, puis les autres par population de déblocage ; au-dessus, description, coût, production, aptitude, largeur, places, raison du refus et « Construire » ; un clic sur une salle de l'abri est ignoré pendant ce temps) ; « Construire » ferme l'écran, montre les emplacements valides et ouvre `PlacementBar` (`ui/placement_bar.gd`, écran non modal en bas : « Annuler ») ; « retour » sur la barre ramène au carrousel, sur le carrousel termine le mode ; le tutoriel (au-dessus des écrans, dans `Screens`) encadre « Construire » ; les boutons du HUD sont cachés pendant le mode (signal `BuildMenu.mode_changed`) ;
  - depuis T1.34 : un clic (ou un toucher) sur une salle qui n'est pas prête ouvre son panneau et anime la caméra (`ShelterCamera.focus_on`, tween de 0,3 s sur la position et le zoom, bornes respectées) pour centrer la salle dans la partie de l'écran laissée libre par le HUD et le panneau, à 70 % au plus de cette zone (zoom borné à 0,35…2) ; la vue d'avant est gardée jusqu'à la fermeture du dernier panneau de salle (`ShelterCamera.restore`, signal `ScreenManager.screen_closed`, vérifié en différé pour qu'un changement de salle ne la perde pas) ; appuyer sur l'écran arrête l'animation ; une salle prête est collectée sans zoom ;
  - depuis T1.41 : `ui/ui_theme.gd` (`UiTheme`) construit le `Theme` unique et `apply(tree, text_scale)` le fusionne dans `ThemeDB.get_default_theme()` (seul thème qui atteint aussi les contrôles placés sous un `CanvasLayer` ou un `Node2D`) ; les vues ne posent que des variations de type (`UiStyle.TITLE`, `MUTED`, `PILL`, `PRIMARY`, `DANGER`) et aucun style ni taille de police sur l'interface.
  - depuis R.16 : un résident qui change de salle marche jusqu'à sa place (affichage seul, le core l'affecte tout de suite) : `ShelterPaths` calcule une fois le chemin sur les salles et monte-charges des instantanés (suites de cellules contiguës d'un étage, reliées par les puits), `Journeys` (`World/Shelter/Journeys`) le fait parcourir (`Journey`), dessine et anime la cabine de chaque puits (`ElevatorCar`) ; arrivée et retour depuis le dehors par la porte du sas, départ par la même porte ; sans chemin ou avec les animations réduites (`reduced_motion` ou `power_saving`), fondu court ; un résident en route reste sélectionnable, et un dépôt le fait partir de l'endroit où il a été pris ;
  - depuis R.41 : le sas débouche dehors. À gauche de la grille (x < 0), le sol est au niveau du sol du sas (`ShelterView.OUTSIDE_GROUND`), marchable sur `OUTSIDE_COLUMNS` colonnes (ajoutées aux chemins par `Journeys`), et la caméra peut le montrer (`OUTSIDE_WIDTH`) ; `AirlockExit` (`World/Shelter/Airlock`) dessine la falaise, la porte et le chemin, et les pillards devant le volet baissé tant qu'un incident est `at_door` ;
  - depuis T1.42 : animations d'affichage seulement (`Motion` : durées et drapeau `reduced`) : `ScreenManager` fait apparaître et disparaître les écrans (l'écran fermé quitte la pile tout de suite, ne prend plus d'entrée et est libéré après le fondu), `BuildEffect` sur une `RoomView`, `ResidentView` redessine seulement quand sa pose change, `EffectsLayer` (`World/Shelter/Effects`) joue les effets courts des événements de simulation (pool), `ResourceBar` compte les gains.
  - depuis T1.43 : effets d'affichage : `Particles` (émetteurs `CPUParticles2D`, niveau de détail selon `Motion.reduced`), `IncidentEffect` (enfant de `IncidentView`, style donné par `IncidentStyle`, lu dans `effects/incident_styles.json` puis selon `kind`, Q-060 ; inclus dans les exports), `RoomAmbience` (enfant de `RoomView`), pools des vues d'incidents et des émetteurs de scintillement ; hors écran, rien n'émet ni ne se redessine (`VisibleOnScreenEnabler2D`).
  - depuis T1.44 : `audio/audio.gd` (autoload `Audio`) joue les sons de l'interface (`godot/audio/*.wav`, générés) : sons des événements (`EVENT_SOUNDS`), des refus et des boutons, musique en boucle, et les boucles d'incidents que lui donne `IncidentLayer` selon le style d'effet (le `sound` d'un pack, joué par `IncidentView.player`, reste prioritaire).
  - depuis T1.45 : `boot.tscn` (scène principale du projet) instancie `main.tscn` avec `show_title` : `Main` affiche `TitleScreen` et ne charge ni ne démarre de partie avant le choix (la simulation n'avance pas) ; les écrans restent ceux du `ScreenManager`, un écran marqué `STICKY` ne se ferme pas avec « retour » ; le bouton retour d'Android (`NOTIFICATION_WM_GO_BACK_REQUEST`, `quit_on_go_back=false`) ferme l'écran du dessus, ouvre la pause, ou quitte depuis le titre.
  - depuis T1.46 : autoload `Options` (affichage et son seulement, jamais le jeu) : `user://settings.cfg` (`ConfigFile`), valeurs par défaut pour ce qui manque ou n'a pas le bon type, application immédiate (bus audio, `TranslationServer`, `UiTheme.apply(tree, échelle)`, `Engine.max_fps`, `Motion.reduced`, `Particles.apply_detail`, fenêtre) ; au changement de langue ou d'économie d'énergie, `Main` renvoie un instantané complet aux vues.
  - depuis T2.15 : `ResidentSheet` (`ui/resident_sheet.gd`, écran modal) montre un résident (rareté, niveau, expérience, aptitudes effectives, santé, radiation, enfant ou grossesse) ; les effets de la trousse et de l'anti-rad viennent de `medkit_preview` et `antirad_preview` ; elle envoie `use_medkit`, `use_antirad`, `evict_resident` (après `ConfirmDialog`), ouvre `AssignDialog` et `RenameDialog` (`rename_resident`) ; elle s'ouvre depuis `ResidentList` et par un toucher sans glisser sur un résident (`ShelterCamera.grab_tapped`) ; `Content` indexe les raretés (`rarity_def`, `rarity_color`) ; `TimeFormat` écrit les durées de jeu ;
  - depuis T2.16 : `RoomLifeSection` (`ui/room_life_section.gd`, dans `RoomPanel`, relue deux fois par seconde tant qu'un entraînement ou une radio y avance) montre les entraînements (`trainees` de `get_room`), les couples du dortoir (`couples`, R.14), la radio (prochain appel, bonus de moral par module au niveau de la salle, plafond) et les tombés de la salle (ceux sans salle : le sas) avec `revive_resident` et `dismiss_fallen` (confirmé) ; une salle avec `recruitment` n'est jamais collectée ; `RoomView` porte `RoomMarks` (cœurs qui montent, attente d'une place) ; les deux résidents d'un rapprochement se rejoignent au milieu du dortoir (`ResidentView.meet`), la silhouette dépend du sexe et `SexIcon` dessine les symboles (R.14) ; `FallenLayer` (`World/Shelter/Fallen`) dessine les corps ; `ArrivalAnnouncer` ouvre `ArrivalScreen` (non modal) quand l'instantané contenant les arrivés est reçu (les événements arrivent avant lui) ; `EventText` et `EffectsLayer` affichent les événements des résidents ;
- GDScript entièrement typé (warnings `untyped_declaration`, `inferred_declaration`, `unsafe_*` en erreur dans `project.godot` ; les addons en sont exclus par Godot).
  - depuis T3.11 : `ui/inventory/` : `ListScreen` (base des écrans en liste : titre, fermeture, rangées fixes, liste défilante), `InventoryScreen` (bouton `Hud/Buttons/InventoryButton`, caché sans objets dans les packs), `EquipDialog` (objets d'un emplacement ou résidents pour un objet, `equip_preview`), `EquipmentSection` de `ResidentSheet`, `ItemFormat` ; `Content.equipment` (`game/item_defs.gd`) lit les définitions de la phase 3 ; `SnapshotStore.items` et `crafts`.
  - depuis T1.50 : `CardList` (`ui/inventory/card_list.gd`, liste de `ListScreen`) garde une carte par clé, ne la reconstruit que si sa signature change et construit 50 cartes au plus (les suivantes à l'approche de la fin), 6 par image au plus ; les icônes des thèmes sont dans `godot/icons/themes/<pack>/<thème>.png` (`Content.icon`, à défaut le milieu du décor de la première salle) ; le glisser d'un objet part de son icône (`ItemDragHandle`) et est suivi par `ItemDrag` (sous `Screens`, `equip_preview`, `ScreenManager.see_through` pendant le glisser, dépôt sur la fiche ouverte sous l'inventaire ou sur un résident de l'abri) ; les listes sont des `TouchScroll` (défilement au doigt : leurs descendants laissent passer le glissement, sauf curseurs, champs et poignées d'objet) ; `Options` passe à 30 images/s après 30 s sans entrée sur mobile ; l'atelier affiche coûts et ingrédients par `AmountRow` (« possédés / requis », mis à jour sur place) ; l'inventaire empile les objets par définition, `WearersDialog` retire un exemplaire porté.
  - depuis T3.12 : `ui/workshop/` : `WorkshopScreen` (ouvert depuis `RoomPanel`, `craft_options`, `craft_status` via l'instantané), `PlansScreen`, `ThemeScreen` (aperçu par `Content.room_texture(…, thème)`) ; `RoomView` dessine le décor de la salle et le repère d'un chantier prêt, que `main.gd` collecte au clic.
  - depuis T4.15 : `ui/exploration/` : `ExplorersScreen` (bouton `Hud/Buttons/OutsideButton`, caché si les packs n'ont pas de règles `outside`) et ses `ExpeditionCard` (valeurs réécrites deux fois par seconde : `recall_duration`, `accelerator_cost`), `ExplorerPicker` (`departure_check`, `exploration_refusal`), `SendDialog` (`expedition_risk`, `start_exploration`, avec `CareStepper` et `RiskFormat` ; confirmation si le risque est élevé), `JournalScreen` (`expedition_journal`, phrases des packs remplies par `OutsideFormat`), `LootScreen` et `ReturnAnnouncer` (ouvre le butin à l'événement `explorer_returned`) ; `Content.outside` (`game/outside_defs.gd`) lit les définitions de la phase 4 ; `SnapshotStore.expeditions` et `teams` ; un résident `away` n'est pas dessiné ; lâché au-dessus du sol, un résident glissé ouvre `SendDialog`.
  - depuis T4.16 : `ui/map/` : `QuestMapScreen` (ouvert par `RoomPanel` du bureau ou `Hud/Buttons/QuestButton`, montré dès qu'un bureau existe), `MapView` (positions `map` des lieux ; `MapLayout` place chaque nom à côté de son repère sans rien couvrir et agrandit la carte, qui défile, quand la vue est trop petite, R.23), `TeamScreen` (`departure_check`, `quest_risk`, `start_quest`), `QuestFormat` ; `ui/quest_combat/` : `QuestScreen` (phases, `FoeCard` à toucher pour `quest_target`, `FighterCard` avec `quest_use_medkit`, `quest_critical` et réanimation, options de dialogue, `accelerator_cost`, abandon), `CritIndicator` (dessiné depuis `critical_window`, anneau sur la cible à mi-cycle), `QuestAnnouncer` (bilan de fin dans un `LootScreen`). Les animations comparent la santé et la prochaine attaque d'un instantané au suivant : aucune règle dans l'affichage.
  - depuis T5.17 : `ui/extras_hud.gd` (`ExtrasHud`, boutons « Robots » et « Caisses (n) » du HUD, montrés quand l'abri en possède), `ui/robots/` (`RobotsScreen`, `RobotFloorDialog` : actions acceptées par la requête `robot_status`), `ui/crates/` (`CratesScreen`, `CrateReveal` : les cartes de l'événement `crate_opened` retournées une à une, `LootFormat`), `ui/pets/pet_format.gd` ; l'emplacement `pet` rejoint la fiche, l'inventaire (un type par carte : le meilleur animal rangé est équipé d'abord, le plus faible relâché d'abord) et `ResidentView` ; `shelter/robot_layer.gd` dessine les robots sur leur étage ; la carte d'arrivée attend la fermeture des cartes d'une caisse. Aucun écran n'a de bouton d'achat.
  - depuis T5.18 : `ui/objectives/` (`ObjectivesScreen`, objectifs du jour et succès, récompense donnée par le core ; bouton `Hud/ObjectivesButton` avec le nombre de récompenses à prendre), `ui/new_game/mode_screen.gd` (`ModeScreen`, écran d'une nouvelle partie : nom de l'abri et mode, R.25), `ui/shelter_name_dialog.gd` (renommer l'abri depuis le menu de pause), `ui/appearance_dialog.gd` (`AppearanceDialog`, salon de coiffure avec aperçu, ouvert depuis la fiche ou le panneau du salon, commande `set_appearance`, R.26), `platform/calendar.gd` (`CalendarClock` : `set_calendar_date` au début d'une partie, après un rattrapage et au changement de jour ; les tests fixent la date par `tests/pre_run.gd`), `shelter/visitor_layer.gd` (toucher : `catch_visitor`), `shelter/season_decor.gd` (clés `decor`), santé de la porte dans `RoomPanel`.
  - depuis T5.19 : `platform/notifications.gd` (`Notifications`, créé par `main.gd`) : à `NOTIFICATION_APPLICATION_PAUSED`, programme les notifications de `notification_forecast` par le singleton Android `OpenShelterNotifications` ; au retour et au lancement, les annule toutes ; sans le greffon, ne fait rien. Options `notifications` et `notify_<genre>` (montrées seulement avec le greffon). En mode Survie rien ne change côté affichage : un seul fichier de sauvegarde, aucun chargement manuel.
  - depuis R.03 à R.05 : `ui/number_format.gd` (`NumberFormat`, seule façon d'écrire un nombre pour le joueur), `ui/tutorial/tutorial.gd` (`Tutorial`, `Hud` : étapes qui avancent sur les `SimEvent`, état `tutorial_done` / `tutorial_replay` dans `user://settings.cfg`) ;
  - depuis R.49 et R.50 (affichage seulement) : `CollectBurst` (icônes en vol, dans un `CanvasLayer` d'`EffectsLayer`, `ResourceBar.icon_position` et `pop`), `ShelterCamera.shake`, `RoomAmbience` (halos, clignotement, lueur de production prête ; teintes dans `effects/room_lights.json`), `SurfaceSky` (derrière le dessin de `ShelterView`) et `SurfaceLights` (lampadaires, voile de nuit), horloge d'affichage tirée de `time_ms` (`DisplayClock`, Q-300) ; `Motion.calm()` réunit animations réduites, économie d'énergie et l'option `reduce_effects`. Aléatoire local seulement.
  - depuis R.52 (affichage seulement) : `DisplayClock` est la seule horloge d'affichage (ciel et dortoir, Q-291) ; `BedSpots` lit `effects/room_beds.json`, la place des lits peints, par niveau et largeur, que `tools/room_art.py` écrit depuis ses dessins (`--check`, Q-310) ; l'arme ne se voit qu'en sortie, au retour, pendant un incident et sur un portrait (Q-311) ; `ResidentLayer` écarte peu à peu les résidents à l'arrêt et range une foule sur deux rangs, `Journeys` aligne ceux qui attendent une cabine.
  - depuis R.49 et R.50 (affichage seulement) : `CollectBurst` (icônes en vol, dans un `CanvasLayer` d'`EffectsLayer`, `ResourceBar.icon_position` et `pop`), `ShelterCamera.shake`, `RoomAmbience` (halos, clignotement, lueur de production prête ; teintes dans `effects/room_lights.json`), `SurfaceSky` (derrière le dessin de `ShelterView`) et `SurfaceLights` (lampadaires, voile de nuit), horloge d'affichage tirée de `time_ms` (Q-300) ; `Motion.calm()` réunit animations réduites, économie d'énergie et l'option `reduce_effects`. Aléatoire local seulement.
  - depuis R.54 (affichage seulement) : `EffectsLayer` retient le compteur (`ResourceBar.hold`) et chaque icône arrivée l'avance (`land`), un plafond de 2,5 s évitant un compteur bloqué ; `ScreenManager` anime ouverture et fermeture (méta `SLIDE` pour un panneau latéral, qui glisse par ses marges), tout est immédiat avec `Motion.calm()` ; `ButtonJuice` (attaché par `Audio`) enfonce les boutons, le son vient de `Audio.sound_of` (méta `sound`, sinon « annuler », « confirmer » pour un bouton principal, sinon clic) ; `Motion.gauge_to` et `Motion.write` animent jauges et textes des fiches.
  - depuis R.56 : la nuit de `SurfaceSky.night_at`, par pas de 1/20, est donnée par `ShelterView` à chaque `RoomView.set_night` ; `RoomAmbience` assombrit à une veilleuse les salles que nomme `night` de `effects/room_lights.json` (catégorie `housing`, ou une salle par son identifiant), les autres gardent leurs lampes ; sans énergie, le clignotement l'emporte.
  - depuis R.58 (affichage seulement) : `CombatLayer` (`shelter/combat_layer.gd`, `World/Shelter/Combat`) met en scène les salles en incident après les résidents : `FoeSquad` (les menaces d'une salle, dessinées par `FoePainter`, en pool ; leur nombre debout suit la santé de l'incident, Q-340), places et côté des camps (Q-341), coups et blessures déduits des baisses de santé de l'instantané, barres de vie et chiffres (aucun chiffre avec « Réduire les effets ») ; `AirlockExit` dessine les coups sur la porte, sa santé et la porte arrachée ; `FallenLayer` fait tomber les corps.

## 8. Compilation et plateformes
- `tools/build.sh [debug|release]` compile `openshelter-godot` ; `godot/openshelter.gdextension` pointe vers `../target/<profil>/` (`linux`, `windows`, `macos`, profils `debug` et `release`). L'éditeur et les tests headless chargent la bibliothèque `debug`.
- `tools/test_godot.sh` importe le projet en headless (`--import`), puis lance les tests GUT de `godot/tests/` ; il vérifie la version de Godot (`.godot-version`) et qu'au moins un test a réussi. Exécutable : variable `GODOT`, sinon `godot` dans le `PATH`.
- Bureau (Windows, Linux, macOS) : compilation native. Export (R.09) : `tools/export_desktop.sh linux|windows` compile le pont en release, copie les packs, exporte le préréglage `Linux` ou `Windows` dans `build/`, puis, sur le même système, démarre le jeu avec l'argument `--smoke-test` (`godot/platform/smoke_test.gd` : packs chargés, quelques images d'une partie non sauvegardée, code de sortie) dans un dossier utilisateur neuf. Depuis Linux, Windows se compile avec `x86_64-pc-windows-gnu` et MinGW-w64 (non essayé). Le job CI `desktop` fait l'export sous Linux et sous Windows (jamais lancé). macOS : pas de préréglage.
- Android (T1.28) : APK 64 bits (`arm64-v8a` et `x86_64`) uniquement, Android 9 minimum (API 28, Q-250), cible API 36 (celle de Godot 4.8) :
  - `tools/build.sh android [debug|release]` compile le pont avec `cargo-ndk` (NDK trouvé par `ANDROID_NDK_HOME`) vers `target/<triple>/<profil>/` ; ABI choisies par `ANDROID_ABIS` (noms Android séparés par des espaces, défaut `arm64-v8a x86_64`), niveau d'API par `ANDROID_API` (défaut 28, le SDK minimum de l'APK) ; `godot/openshelter.gdextension` a les entrées `android.<profil>.arm64`, `arm32` et `x86_64` ;
  - `armeabi-v7a` (`armv7-linux-androideabi`) **ne compile pas** avec `godot` 0.5.6 : l'assertion de taille et d'alignement de `RustVariant` (alignement 8) contre `OpaqueVariant` (alignement 4 sur les cibles 32 bits) échoue dans `godot-core` (`src/builtin/variant/rust_variant.rs`) ; corriger demande une autre version de godot-rust (ADR-010). L'APK est de toute façon 64 bits seulement ;
  - greffon de notifications (ADR-013) : `tools/build.sh android` appelle ensuite `tools/build_android_plugin.sh` (`ANDROID_HOME` ; Gradle 8.13 ou plus, `$GRADLE` sinon `gradle`), qui écrit l'AAR dans `godot/addons/openshelter_notifications/bin/` ; l'export Android échoue sans lui ;
  - packs (ADR-012) : `tools/stage_packs.sh` copie `packs/` dans `godot/packs/` (ignoré par git) avec son empreinte `packs_hash.txt` et des `.import` à l'importeur `keep` ; les préréglages d'export l'incluent (`include_filter="packs/*"`) ; au lancement d'un jeu exporté, `PackInstaller` (`godot/platform/pack_installer.gd`) recopie `res://packs` dans `user://packs` si ce dossier manque ou a une autre empreinte, et `main.gd` passe au pont `ProjectSettings.globalize_path("user://packs")` ; dans l'éditeur et depuis les sources, `res://../packs` ;
  - `godot/export_presets.cfg` : préréglages `Android` (arm64-v8a), `Android (emulator, x86_64)`, `Linux` (x86_64) et `Windows` (x86_64) ; nom « OpenShelter », paquet `org.openshelter.game`, orientation paysage (`display/window/handheld/orientation`), icône placeholder `godot/icons/` ; **build Gradle** (`gradle_build/use_gradle_build`) : sans lui, Godot refuse de changer le SDK minimum (24 dans le modèle d'export) ; il faut installer le modèle de build dans `godot/android/` (ignoré par git) avec `--install-android-build-template` sur la ligne de commande de l'export, et Gradle télécharge ses dépendances (`services.gradle.org`, Maven Central, `dl.google.com`) ;
  - aucun secret : la clé est générée là où l'export tourne (`keytool`) et donnée par les variables `GODOT_ANDROID_KEYSTORE_DEBUG_PATH`, `_USER` et `_PASSWORD` (ou `_RELEASE_*` pour `--export-release` ; l'APK de test de T1.28 est un APK release signé avec une clé de débogage locale) ; l'export Android exige `rendering/textures/vram_compression/import_etc2_astc` (activé dans `project.godot`), les paquets SDK `platform-tools`, `build-tools;36.1.0` et `platforms;android-36`, un JDK (17 ou plus) et les modèles d'export de `.godot-version` ;
  - export complet, depuis la racine : `./tools/build.sh android release`, `./tools/build.sh debug` (l'import du projet charge la bibliothèque de bureau), `./tools/stage_packs.sh`, `godot --headless --path godot --import`, puis `godot --headless --path godot --install-android-build-template --export-release "Android" "$PWD/build/android/openshelter.apk"` (SDK et JDK dans les réglages de l'éditeur, `export/android/android_sdk_path` et `java_sdk_path`) ;
  - mesures de T1.28 : bibliothèque du pont (release, arm64, non strippée) 5 597 416 octets (budget 15 000 000) ; APK release 77,5 Mo (dont 65 Mo pour `libgodot_android.so`) ;
  - job CI `android` (après `bridge`) : paquets SDK et NDK (`ndk;27.2.12479018`) installés par le `sdkmanager` du runner, `cargo-ndk` 4.1.2, pont en release (contrôle du budget de taille de `docs/PERFORMANCE.md` § 3) et en debug, Godot et ses modèles d'export Android (releases GitHub officielles, SHA-512 vérifié, mis en cache), copie des packs, export Gradle de l'APK debug gardé 7 jours ; lancé à la main (`workflow_dispatch`), il démarre aussi l'APK x86_64 sur un émulateur Android 14 (capture d'écran et logcat en artefact) ;
  - **reste à vérifier :** le démarrage de l'APK sur un appareil ou un émulateur (pas de KVM dans l'environnement de l'agent) ; le job CI n'a pas encore tourné.
- Web : hors périmètre de la 1.0 (possible plus tard via WebAssembly).
- iOS : hors périmètre de la 1.0.

## 9. Glossaire technique

| Terme | Sens |
|---|---|
| Crate | Paquet Rust (bibliothèque ou binaire) |
| Workspace | Ensemble des crates du dépôt, compilés ensemble |
| GDExtension | Mécanisme de Godot pour charger du code natif |
| Pont | `openshelter-godot`, la couche entre Godot et le core |
| Pack | Dossier de contenu dans `packs/` |
| Définition (`*Def`) | Objet immuable décrivant un type de contenu |
| Instance | Exemplaire d'une définition dans une partie |
| Pas (tick) | Avance élémentaire de 100 ms |
| Instantané (snapshot) | Copie en lecture de l'état, envoyée à Godot |
| Points de base (`Bp`) | 1/10 000 ; 10 000 Bp = 100 % |
