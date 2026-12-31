# Conventions

Ce document est normatif. En cas de doute, il prime sur les habitudes. Toute exception doit être justifiée en commentaire et dans la PR.

## 1. Langues

| Élément | Langue |
|---|---|
| Code, identifiants, noms de fichiers | anglais |
| Commentaires et doc du code (`///`, `//!`, `##`) | anglais |
| Messages de commit, titres de PR | anglais |
| Documentation `docs/`, `CLAUDE.md` | français |
| Textes du jeu | via clés de localisation, fichiers `fr.json` et `en.json` |

La documentation en français n'utilise pas l'écriture inclusive (pas de point médian).

## 2. Nommage

### 2.1 Rust (suit les Rust API Guidelines)

| Élément | Convention | Exemple |
|---|---|---|
| Crate | `kebab-case`, préfixe `openshelter-` | `openshelter-core` |
| Module, fichier | `snake_case` | `production.rs` |
| Type (struct, enum, trait) | `PascalCase` | `RoomDef`, `CommandError` |
| Variante d'enum | `PascalCase` | `Command::BuildRoom` |
| Fonction, méthode, variable | `snake_case` | `fn cycle_duration()` |
| Constante, static | `SCREAMING_SNAKE_CASE` | `const TICK: Ms = Ms(100);` |
| Booléen | `is_`, `has_`, `can_` | `is_on_fire` |
| Conversion | `as_` (bon marché), `to_` (coûteux), `into_` (consomme) | `to_save()` |
| Accesseur | pas de préfixe `get_` | `state.rooms()`, pas `get_rooms()` |
| Constructeur | `new`, `with_…`, `from_…` | `SimRng::from_seed(42)` |

### 2.2 Suffixes et noms imposés

| Nom | Pour |
|---|---|
| `*Def` | définition immuable issue des données (`RoomDef`) |
| `Raw*` | structure de désérialisation brute d'un fichier de pack (`RawRoom`) |
| `*Error` | enum d'erreur (`CommandError`, `DataError`) |
| `*Id` | identifiant typé (`RoomId`, `ResidentId`, `ContentId`) |
| `systems::<nom>::tick` | point d'entrée d'un système |
| `commands::<nom>::{validate, execute}` | une commande |
| `*View` (GDScript) | nœud d'affichage lié à un objet de la simulation (`RoomView`) |
| `*Screen` (GDScript) | écran complet de l'UI (`ResidentListScreen`) |
| `*Panel` (GDScript) | panneau d'UI réutilisable (`RoomInfoPanel`) |

### 2.3 GDScript (suit le guide de style officiel Godot)

| Élément | Convention | Exemple |
|---|---|---|
| Fichier | `snake_case.gd` | `room_view.gd` |
| Classe | `PascalCase` + `class_name` | `class_name RoomView` |
| Fonction, variable | `snake_case`, privé avec `_` | `_pending_events` |
| Constante | `UPPER_SNAKE_CASE` | `const MAX_ZOOM: float = 3.0` |
| Signal | verbe au passé | `signal room_selected(room_id: int)` |
| Scène | même nom que son script | `room_view.tscn` + `room_view.gd` |
| Nœud dans une scène | `PascalCase` | `ResourceBar` |

### 2.4 Identifiants de contenu (données)

- Format : `pack_id:thing_id`, tout en `snake_case` ASCII, sans accent.
- `pack_id` : 3 à 32 caractères, `[a-z][a-z0-9_]*`. Le pack provisoire est `base`.
- Exemples : `base:generator`, `base:food`, `base:fire`, `base:vigor`.
- Dans un même pack, un fichier peut omettre le préfixe : `"generator"` est lu comme `base:generator`. Les références vers un autre pack sont toujours complètes.
- En Rust, un identifiant de contenu est un `ContentId` (`Arc<str>` encapsulé), jamais une `String` nue.
- Identifiants d'instances dans une partie : entiers croissants (`RoomId(u32)`, `ResidentId(u32)`), jamais réutilisés, générés par `GameState::next_id()`.

### 2.5 Clés de localisation

- Format : `domaine.objet.champ` en `snake_case`.
- Exemples : `room.generator.name`, `ui.build_menu.title`, `error.not_adjacent`.
- Les clés de contenu sont déclarées dans le pack ; les clés de l'interface dans `godot/localization/ui.csv` (une ligne par clé, colonnes `keys,en,fr`). Après un changement de ce fichier, l'import de Godot régénère `ui.en.translation` et `ui.fr.translation`, versionnés avec lui.
- Chaque code d'erreur de commande (`CommandError::code()`) a une clé `error.<code>`.

## 3. Style Rust

### 3.1 Outils et lints
- Formatage : `rustfmt` avec `rustfmt.toml` du dépôt (`max_width = 100`). Le code non formaté échoue en CI.
- Lint : `cargo clippy --workspace --all-targets -- -D warnings`.
- En tête de `lib.rs` de `openshelter-core` :

```rust
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
#![deny(clippy::float_arithmetic, clippy::indexing_slicing, clippy::print_stdout)]
```

- `clippy.toml` interdit, dans le core :
  - les types `std::collections::HashMap`, `std::collections::HashSet`, `std::time::Instant`, `std::time::SystemTime` ;
  - les méthodes `rand::thread_rng`, `rand::random`.
- Le `clippy.toml` racine s'applique à **tout le workspace** (core, CLI, pont) : clippy ne lit qu'un seul fichier de configuration par crate. Il déclare aussi les identifiants admis sans backticks dans la doc (`doc-valid-idents`) et autorise `unwrap`, `expect`, `panic!` et l'indexation directe dans les tests (`allow-*-in-tests`).
- Le core interdit aussi `eprintln!` et `dbg!` (`clippy::print_stderr`, `clippy::dbg_macro`), voir § 3.9.
- Vérification des interdits de `clippy.toml` (faite à la main en T0.02) : ajouter temporairement dans `crates/core/src/lib.rs` une fonction qui utilise `std::collections::HashMap` ou `std::time::Instant`, ou, avec une dépendance `rand` temporaire, `rand::thread_rng()` / `rand::random()` ; `cargo clippy -p openshelter-core -- -D warnings` doit échouer (`use of a disallowed type/method`). Annuler ensuite les changements, `Cargo.lock` compris.
- Les lints `pedantic` peuvent être désactivés **un par un**, au niveau du crate, avec un commentaire qui explique pourquoi (ex. `module_name_repetitions`).
- Dans les tests (`#[cfg(test)]`), `unwrap()` et l'indexation directe sont autorisés.

### 3.2 Taille et forme
- Fonctions de **50 lignes maximum**. Au-delà, découper.
- Pas plus de **3 niveaux d'imbrication** dans une fonction. Utiliser `?`, `let … else`, les retours anticipés.
- Fichiers de 400 lignes maximum hors tests ; au-delà, découper en sous-modules.
- Pas de nombre magique : constante nommée ou valeur des données.
- Pas de code mort ni de code commenté. Pas de `todo!()` ni `unimplemented!()` dans `main`.
- Pas de macro maison (`macro_rules!`) ni de macro procédurale sans ADR : elles rendent le code opaque pour les agents.
- Pas de trait générique « pour plus tard » : une abstraction n'est créée qu'au deuxième usage réel.

### 3.3 Types et unités
- Newtypes pour les grandeurs : `Milli(i64)`, `Ms(u64)`, `Bp(u32)`, définis dans `units.rs` avec les seules opérations qui ont un sens (`Milli + Milli`, `Milli * i64`, `Ms + Ms`, `Milli.scale_bp(Bp)`…).
- Le champ interne (`.0`) n'est lu qu'à l'intérieur de `units.rs`. Ailleurs : méthodes (`whole_units()`, `as_millis()`).
- Arithmétique : `saturating_*` pour les stocks et compteurs, `checked_*` quand un débordement est une erreur.
- Divisions entières : arrondi selon `docs/GAME_RULES.md` § 0, diviseur nul vérifié.
- Pas de `as` entre entiers : `try_from` / `from` (`clippy::cast_*` le signale).

### 3.4 Erreurs
- Chaque crate a ses enums d'erreur dans `error.rs`, dérivées avec `thiserror`.
- Une variante par cause, avec les données utiles (`NotEnoughCurrency { needed: Milli, available: Milli }`).
- `CommandError::code()` renvoie un code `snake_case` stable, utilisé par l'UI. Changer un code est une rupture (CHANGELOG).
- `openshelter-cli` peut utiliser `anyhow` dans son `main`. Le core, jamais.
- Les erreurs de données sont **collectées** (`Vec<DataError>`), pas renvoyées à la première.

### 3.5 Exemple de système conforme

```rust
//! Clamps every resource stock to the shelter's storage capacity.

use crate::{events::SimEvent, systems::TickContext};

/// Runs the storage system for one tick. Implements GAME_RULES § 2.3.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    for (resource, stock) in &mut ctx.state.stocks {
        let capacity = ctx.state.cache.storage_capacity(resource);
        if *stock <= capacity {
            continue;
        }
        *stock = capacity;
        ctx.events.push(SimEvent::StorageFull { resource: resource.clone() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{fixture_sim, units};

    #[test]
    fn stock_above_capacity_is_clamped_and_reported() {
        let mut sim = fixture_sim("test_minimal");
        sim.set_stock("test:food", units(150)); // capacity is 100 in the fixture
        sim.run_system(tick);
        assert_eq!(sim.stock("test:food"), units(100));
        assert!(sim.has_event(|e| matches!(e, SimEvent::StorageFull { .. })));
    }
}
```

### 3.6 Emprunts et propriété (éviter les pièges)
- L'état est **possédé** par `GameState`, en collections indexées par identifiant (`BTreeMap<RoomId, Room>`). On ne stocke **jamais de référence** (`&Room`) dans une structure : on stocke l'identifiant.
- Pour modifier un élément pendant qu'on en lit un autre : lire d'abord ce qu'il faut dans des variables locales (identifiants, petites valeurs `Copy`), puis modifier. Deux passes plutôt que deux emprunts simultanés.
- Interdits sans ADR : `Rc<RefCell<…>>`, `Arc<Mutex<…>>` dans le core, `Box::leak`.
- `clone()` est permis pour des identifiants et petites valeurs ; cloner une collection entière pour contourner le borrow checker veut dire qu'il faut restructurer.
- Durées de vie explicites : seulement quand le compilateur les demande.

### 3.7 Visibilité
- Par défaut tout est privé. `pub(crate)` pour ce qui est partagé dans le core. `pub` uniquement pour l'API de `docs/ARCHITECTURE.md` § 3.1 et les types qu'elle expose.
- Champs publics seulement pour les définitions (`*Def`, lues via `&`) et les événements.

### 3.8 Documentation du code
- Chaque module commence par `//!` (une phrase : ce que fait le module).
- Chaque élément `pub` ou `pub(crate)` non trivial a `///`, avec la référence de la règle quand il implémente une formule : `/// Implements GAME_RULES § 4.1.`
- Les invariants sont écrits `// INVARIANT: …` juste avant le code qui en dépend.

### 3.9 Journalisation
- Le core n'écrit rien sur la sortie standard (`println!`, `dbg!`, `eprintln!` interdits).
- Débogage via la crate `log` (`log::debug!`…), dont la sortie est branchée côté CLI et pont.

## 4. Style GDScript

- Formatage `gdformat`, lint `gdlint` (gdtoolkit, version figée dans `requirements-dev.txt`, configuration dans `gdformatrc` et `gdlintrc` à la racine). Lignes de 100 caractères. Tabulations. Les addons tiers (`godot/addons/`) et `godot/.godot/` sont exclus : un addon est gardé tel qu'il est publié.
- **Typage statique partout** ; warnings `untyped_declaration`, `inferred_declaration` et `unsafe_*` réglés sur Error.
- Une classe par fichier ; ordre : `class_name`, `extends`, docstring `##`, signaux, enums, constantes, `@export`, variables publiques, privées, `_ready`, méthodes publiques, privées.
- Fonctions de 40 lignes maximum.
- Aucune règle de jeu : un calcul nécessaire à l'UI est demandé au pont (`query()`).
- Pas de `print()` : `push_warning()`, `push_error()`.

## 5. Données JSON

- Encodage UTF-8, indentation de 2 espaces, pas de virgule finale.
- Clés en `snake_case`.
- Un fichier par salle et par incident ; les petites listes (ressources, aptitudes) dans un fichier unique.
- Toute clé est décrite dans `docs/DATA_FORMAT.md` et correspond aux structures `Raw*` (le schéma est régénéré, jamais édité à la main).
- Décimaux : 3 chiffres après la virgule au plus pour une quantité, 4 pour une fraction.

## 6. Tests

### 6.1 Rust
- Tests unitaires dans le même fichier, module `#[cfg(test)] mod tests`.
- Tests d'intégration (plusieurs systèmes, scénarios, déterminisme, sauvegardes) dans `crates/core/tests/`.
- Nom : phrase décrivant le comportement, en `snake_case`, sans préfixe `test_` (`fire_spreads_to_adjacent_room_after_delay`).
- Structure : préparer, agir, vérifier. Une idée par test.
- Utilitaires dans `crates/core/src/test_support.rs` (feature `test-support`) : simulation à partir d'une fixture, raccourcis d'unités, recherche d'événements. Le core se déclare lui-même en dépendance de développement avec cette fonction (`[dev-dependencies] openshelter-core = { path = ".", features = ["test-support"] }`), pour que ses tests d'intégration y aient accès ; un autre crate l'active de la même façon dans ses `[dev-dependencies]`. Ce qui n'existe que pour les tests (commande `TestAdjustStock`…) est marqué `#[cfg(any(test, feature = "test-support"))]`.
- Une fixture est un dossier de packs (un sous-dossier par pack) : `fixture_registry("valid_single")`, `fixture_sim("valid_single")` (graine `FIXTURE_SEED` = 42).
- Fixtures : petits packs dans `crates/core/tests/fixtures/packs/`, jamais `packs/base/` (qui change avec l'équilibrage).
- Graine fixe dans chaque test qui utilise l'aléatoire.
- Tests de propriété avec `proptest` pour les invariants (stocks jamais négatifs ni au-dessus de la capacité, déterminisme, aller-retour de sauvegarde).
- Pont (`crates/godot`) : chaque variante de `Command` et de `SimEvent` a un cas dans les tests de conversion de `convert.rs` (les `match` exhaustifs `command_type` et `event_type` des tests ne compilent pas tant qu'une nouvelle variante n'y est pas ajoutée) ; chaque méthode exposée a un test GUT (`godot/tests/test_bridge_methods.gd`).
- Snapshots `insta` autorisés pour les sorties volumineuses (rapport hors ligne, sérialisation) ; tout changement de snapshot est relu dans la PR.

### 6.2 Benchmarks
- `criterion` (ADR-011), un fichier par budget de `docs/PERFORMANCE.md` § 3 dans `crates/core/benches/` (`bench_tick.rs`…, `harness = false`), utilitaires communs dans `benches/common/mod.rs`. Ils tournent sur l'abri de référence (`benches/fixtures/reference_save.json`) avec le pack `base` : seule exception à la règle des fixtures ci-dessus, car le budget porte sur le vrai contenu.
- `./tools/bench.sh [filtre]` lance les benchmarks et échoue si une médiane dépasse le budget PC ; un nouveau benchmark y ajoute son nom et son budget.
- L'abri de référence est généré par `crates/core/tests/reference_save.rs`, qui échoue s'il n'est plus à jour : `OPENSHELTER_BLESS=1 cargo test -p openshelter-core --test reference_save` le régénère (changement à relire dans la PR, comme un snapshot).
- Une optimisation garde exactement les résultats (même hash de l'état sur l'abri de référence) et donne sa mesure avant et après (`docs/PERFORMANCE.md` § 9).

### 6.3 Godot
- GUT, tests de fumée seulement (`godot/tests/`) : la scène principale se charge, le pont répond, une commande passe, l'instantané a la forme attendue.
- Fichiers `godot/tests/test_*.gd`, classe qui étend `GutTest`. Lancés par `./tools/test_godot.sh` (headless). Avec les warnings `unsafe_*` en erreur, une valeur lue dans un `Dictionary` est d'abord rangée dans une variable typée avant d'être passée à une assertion.
- Les fichiers `.uid` et `.import` produits par Godot sont versionnés.

## 7. Git

### 7.1 Branches
- `main` : toujours stable, CI verte.
- Une branche par tâche : `task/<ID>-<slug>` (ex. `task/T1.07-production-cycle`).
- Correctif hors ROADMAP : `fix/<slug>`.

### 7.2 Commits

Format Conventional Commits, en anglais :

```
<type>(<scope>): <résumé à l'impératif, 72 caractères max>

<corps facultatif : pourquoi, pas comment>

Task: T1.07
```

Types : `feat`, `fix`, `refactor`, `test`, `docs`, `data`, `perf`, `chore`, `ci`, `build`.
Scopes : `core`, `cli`, `bridge`, `godot`, `data`, `save`, `tools`, `docs`, ou le nom d'un système (`production`, `incidents`…).

Exemple : `feat(production): add rush with failure chance`

### 7.3 Pull requests
- Une PR par tâche, titre = `[T1.07] Production cycle`.
- Le template `.github/pull_request_template.md` est rempli entièrement.
- `Cargo.lock` est versionné ; toute modification hors ajout de dépendance approuvé est refusée.
- Pas de fusion avec la CI rouge.

## 8. Assets

- Formats : PNG pour les sprites, OGG (ou WAV, pour les sons générés : pas d'encodeur OGG sans dépendance) pour les sons, WOFF2 ou TTF pour les polices.
- Nommage : `snake_case`, préfixe par catégorie (`room_generator_l1.png`, `sfx_fire_start.ogg`).
- Chaque asset est listé dans `CREDITS.md` avec auteur, licence et source.
- Placeholders : `python3 tools/make_placeholders.py [dossier_du_pack]` génère, à partir des données du pack, un rectangle de couleur unie avec son nom pour chaque sprite de salle, icône et effet d'incident (bibliothèque standard Python uniquement, sortie reproductible, CC0).
- Licences acceptées : CC0, CC-BY, CC-BY-SA, OFL (polices). Rien d'autre.
