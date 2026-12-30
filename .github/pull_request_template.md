## Tâche

<!-- Identifiant et titre, ex. T1.07 — Cycle de production et collecte -->

## Ce qui change

<!-- 3 à 6 lignes : quoi et pourquoi -->

## Tests

<!-- Tests ajoutés ou modifiés, et ce qu'ils vérifient -->

## Définition de « terminé » (docs/QUALITY.md § 1)

- [ ] Critères d'acceptation couverts par des tests
- [ ] `./tools/check.sh` passe
- [ ] Zéro warning (`cargo clippy -D warnings`, GDScript)
- [ ] Conventions respectées (nommage, typage, docstrings)
- [ ] Séparation core / pont / Godot respectée (aucune règle hors de `crates/core`)
- [ ] Pas de `unwrap`/`expect`/`panic` hors tests, pas de flottant ni de `HashMap` dans le core
- [ ] Aucune nouvelle dépendance (ou ADR approuvé), `Cargo.lock` inchangé sinon
- [ ] Aucun contenu en dur, aucun terme interdit
- [ ] Documentation mise à jour (CLAUDE.md § 6), dont « État actuel »
- [ ] CHANGELOG.md complété
- [ ] Migration de sauvegarde si le format change
- [ ] Benchmarks relancés si un système de pas est touché

## Questions ouvertes

<!-- Entrées ajoutées dans docs/QUESTIONS.md, ou « aucune » -->
