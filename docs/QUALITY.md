# Contrôle qualité

## 1. Définition de « terminé »

Une tâche est `done` seulement si **toutes** ces cases sont vraies :

- [ ] Tous les critères d'acceptation de la tâche (`docs/ROADMAP.md`) sont couverts par au moins un test.
- [ ] `./tools/check.sh` passe en local et la CI est verte.
- [ ] Zéro warning : `cargo clippy -D warnings`, `cargo doc`, GDScript.
- [ ] Code conforme à `docs/CONVENTIONS.md` (nommage, unités, erreurs, taille des fonctions, docs `///`).
- [ ] Aucune règle de jeu hors de `crates/core` ; aucune dépendance à Godot dans le core.
- [ ] Pas de `unwrap`/`expect`/`panic`/`unsafe` hors tests, pas de flottant, pas de `HashMap`/`HashSet` dans le core.
- [ ] Aucun contenu en dur : tout passe par les packs.
- [ ] Aucun mot interdit (`CLAUDE.md` § 2).
- [ ] Aucune dépendance ajoutée hors ADR-011.
- [ ] Documentation mise à jour selon `CLAUDE.md` § 6.
- [ ] `CHANGELOG.md` complété (section « Non publié »).
- [ ] Si `GameState` change : `save_version` + 1, migration et test de migration.
- [ ] Si le format des packs change : schémas régénérés, `docs/DATA_FORMAT.md` à jour.
- [ ] Si la tâche touche à un système appelé à chaque pas : benchmarks relancés, budgets respectés (`docs/PERFORMANCE.md`).

## 2. Stratégie de test

| Type | Où | Ce qu'on teste | Quand |
|---|---|---|---|
| Unitaire | `mod tests` dans chaque fichier du core | Une fonction ou un système isolé, sur un `GameState` construit à partir d'une fixture | Chaque tâche |
| Scénario | `crates/core/tests/scenario_*.rs` | Plusieurs systèmes sur une durée simulée (2 h de jeu, un incendie, une pénurie) | Chaque fin de groupe de tâches |
| Propriété | `crates/core/tests/prop_*.rs` (`proptest`) | Invariants sur des suites de commandes aléatoires : stocks jamais négatifs ni au-dessus de la capacité, résidents jamais dans deux salles, aucune commande ne fait paniquer | Dès T1.08, enrichi à chaque phase |
| Déterminisme | `crates/core/tests/determinism.rs` | Même graine + mêmes commandes = même hash | Enrichi à chaque phase |
| Données | `openshelter-cli validate packs` + tests du loader | Tous les packs du dépôt sont valides ; chaque règle de validation a une fixture invalide | À chaque CI |
| Sauvegarde | `crates/core/tests/save_*.rs` | Aller-retour, migration depuis chaque ancienne version (fixtures dans `tests/fixtures/saves/`), version future refusée | Chaque changement de `GameState` |
| Pont | `crates/godot` (tests Rust des conversions) + `godot/tests/` (GUT) | Conversion des commandes et événements, aucune commande mal formée ne plante | Chaque changement du pont |
| Performance | `crates/core/benches/` (criterion) | Budgets de `docs/PERFORMANCE.md` | Chaque tâche qui touche un système de pas |
| Interface | manuel | Checklist § 5 | Chaque tâche d'interface |

### Règles pour écrire les tests
- Un test vérifie un comportement, avec un nom qui le décrit (`fire_spreads_to_adjacent_room_after_delay`).
- Les valeurs attendues sont **calculées à la main** dans un commentaire, en entiers (`docs/GAME_RULES.md` § 0), pas recopiées depuis le résultat du code.
- Les tests du core utilisent les fixtures de `crates/core/tests/fixtures/packs/`, jamais `packs/base/`.
- Chaque bug corrigé reçoit un test qui échouait avant le correctif.
- Interdit : tests qui dépendent de l'heure réelle, de l'ordre d'exécution, du réseau ou d'un fichier hors du dépôt.
- Interdit : `#[ignore]`, commenter ou supprimer un test, élargir une assertion pour faire passer la CI.

### Couverture
- Core : chaque fonction publique a au moins un test ; chaque variante de `CommandError` a un test qui la déclenche ; chaque variante de `SimEvent` a un test qui la produit.
- Couverture de lignes mesurée par `cargo llvm-cov` (informatif), objectif ≥ 85 % sur `crates/core`.
- `godot/` : pas d'objectif chiffré ; vérification manuelle par la checklist.

## 3. Intégration continue

Étapes, dans l'ordre (un échec arrête la suite) :
1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo deny check` (licences, sources, avis de sécurité)
4. `openshelter-cli forbidden` (termes interdits)
5. `openshelter-cli schema --check` (schémas à jour)
6. `openshelter-cli validate packs`
7. `cargo test --workspace`
8. `cargo doc --workspace --no-deps` sans warning
9. Build du pont (`./tools/build.sh release`) sur Linux, Windows et macOS
10. `gdformat --check godot`, `gdlint godot`
11. Import du projet Godot en headless et tests GUT
12. Benchmarks (`./tools/bench.sh` : `cargo bench` puis échec si une médiane dépasse le budget PC de `docs/PERFORMANCE.md` § 3 ; bloquants depuis T1.27, hors de `tools/check.sh` car ils durent quelques minutes)
13. Android (T1.28) : pont compilé avec `cargo-ndk` (`./tools/build.sh android release`), taille de la bibliothèque dans le budget de `docs/PERFORMANCE.md` § 3, packs copiés dans le projet (`./tools/stage_packs.sh`), export Gradle de l'APK debug (bibliothèque et packs vérifiés dans l'APK) ; démarrage sur émulateur seulement quand la CI est lancée à la main (hors de `tools/check.sh` : il faut le SDK et le NDK Android)

Un job `desktop` (R.09), après `bridge`, exporte le jeu sous Linux et sous Windows avec `tools/export_desktop.sh`, le démarre et garde le résultat 7 jours.

Le cache de compilation (`Swatinem/rust-cache` ou équivalent) est activé pour garder la CI sous 10 minutes.
Dans `.github/workflows/ci.yml`, les étapes sont réparties en cinq jobs enchaînés (`needs`) : `rust` (1 à 8, Ubuntu), `bridge` (9, Linux, Windows et macOS ; bibliothèques conservées 7 jours en artefacts), `godot` (10 et 11, Ubuntu ; Godot de `.godot-version` téléchargé depuis les releases GitHub officielles, empreinte SHA-512 vérifiée, mis en cache) `bench` (12, Ubuntu, après `rust`) et `android` (13, Ubuntu, après `bridge` ; détail : `docs/ARCHITECTURE.md` § 8).
La branche `main` est protégée : fusion uniquement par PR, CI verte obligatoire.

## 4. Revue de code

Chaque PR est relue (par un humain ou un modèle plus performant que celui qui l'a écrite) avec cette grille :

**Correction**
- [ ] Le code fait ce que disent les critères d'acceptation, ni plus ni moins.
- [ ] Les formules correspondent à `docs/GAME_RULES.md`, y compris l'ordre des opérations et les arrondis (§ 0).
- [ ] Les cas limites sont gérés : zéro résident, stock vide, stock plein, salle de 3 modules, dernier étage, grille pleine.
- [ ] Aucune division par zéro, aucun débordement possible sur des valeurs issues des données.

**Architecture**
- [ ] Séparation core / pont / Godot respectée.
- [ ] Un système ne garde pas d'état entre deux pas.
- [ ] Aléatoire uniquement via `SimRng`, temps uniquement via `delta`.
- [ ] Pas de duplication : une règle est codée à un seul endroit.
- [ ] Pas de référence stockée dans une structure ; identifiants partout.

**Lisibilité**
- [ ] Noms explicites, suffixes respectés, unités typées.
- [ ] `///` sur ce qui est public, référence à la section de `GAME_RULES` pour les formules.
- [ ] Pas de `clone()` de collection pour contourner le borrow checker.
- [ ] Pas de code mort, pas de `TODO` sans référence à une tâche ou à une question.

**Documentation**
- [ ] Les documents listés dans `CLAUDE.md` § 6 sont à jour.

Un relecteur qui trouve une règle de jeu ambiguë ouvre une entrée dans `docs/QUESTIONS.md` au lieu de trancher dans la revue.

## 5. Checklist manuelle des tâches d'interface

- [ ] Fonctionne à la souris et au toucher (émulation tactile de Godot activée).
- [ ] Lisible en 1280×720 et en 2400×1080 (téléphone paysage).
- [ ] Tous les textes passent par `tr()` ; essai en `fr` et en `en`.
- [ ] Aucun texte coupé dans les deux langues.
- [ ] Les boutons font au moins 48 px de côté à l'échelle 1.
- [ ] Contraste du texte d'au moins 4,5:1.
- [ ] Pas de chute sous 60 images/s sur l'abri de référence (200 résidents).
- [ ] Une erreur de commande affiche le texte `error.<code>` traduit, jamais un code brut.

## 6. Signaler un bug

Créer une issue avec : version (commit), plateforme, étapes pour reproduire, résultat attendu, résultat obtenu, sauvegarde jointe si possible. Une sauvegarde peut être rejouée sans affichage : `openshelter-cli simulate --save <fichier> --hours 1`. Le correctif suit le déroulé normal d'une tâche avec une branche `fix/<slug>`.

## 7. Versions

- Versionnement sémantique. Phase N terminée = `v0.N.0`. Parité complète = `v1.0.0`.
- Avant chaque tag : `CHANGELOG.md` à jour, scénario complet de 2 h joué par un humain sans blocage, sauvegarde de la version précédente chargée avec succès, builds Windows, Linux, macOS et Android produits par la CI.
