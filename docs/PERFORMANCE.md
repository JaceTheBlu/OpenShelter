# Performance

## 1. Principe

**Mesurer d'abord, optimiser ensuite.** Aucune optimisation sans un benchmark qui montre le problème et le gain. La priorité reste, dans l'ordre : **correct, lisible, rapide.** Rust donne déjà une bonne base : la plupart du temps, le code simple suffit. Un code plus rapide mais plus difficile à lire n'est accepté que si un budget ci-dessous est dépassé sans lui.

## 2. Configuration de référence

- **Abri de référence** (`crates/core/benches/fixtures/reference_save.json`, créé en T1.27) : 200 résidents, 60 salles (dont 20 fusionnées en 3 modules), 24 étages, 2 incidents actifs.
- **Appareil de référence bas de gamme :** téléphone Android avec 4 Go de RAM et un processeur de milieu de gamme de 2021. Les mesures sur PC servent d'indication : on vise 5 fois moins que le budget sur PC.

## 3. Budgets

| Mesure | Budget (appareil de référence) | Vérifié par |
|---|---|---|
| Un pas de simulation (100 ms de jeu) sur l'abri de référence | < 0,5 ms | `bench_tick` |
| `advance()` + `drain_events()` + `get_snapshot()` sur une frame | < 2 ms | `bench_frame` |
| Rattrapage hors ligne de 24 h | < 100 ms | `bench_offline` |
| Chargement des packs | < 200 ms | `bench_load` |
| Sauvegarde (sérialisation) | < 20 ms | `bench_save` |
| Chargement d'une sauvegarde | < 50 ms | `bench_save` |
| Images par seconde, abri de référence | ≥ 60 (≥ 30 en mode économie d'énergie) | mesure manuelle |
| Mémoire totale du jeu | < 400 Mo | mesure manuelle |
| Démarrage jusqu'à l'abri affiché | < 3 s | mesure manuelle |
| Taille du téléchargement (pack de base provisoire) | < 100 Mo | CI |
| Taille de la bibliothèque du pont (release, Android) | < 15 Mo | CI |

Un benchmark `criterion` échoue si la médiane dépasse le budget PC (budget ÷ 5). Les benchmarks se lancent en profil `release`.

## 4. Règles pour la simulation (`crates/core`)

1. **Pas d'allocation dans les systèmes appelés à chaque pas** quand on peut l'éviter : réutiliser des `Vec` gardés dans un cache (`clear()` plutôt que `Vec::new()`), itérer plutôt que collecter.
2. **Pas de recherche linéaire répétée.** Si un système cherche « la salle à telle position » ou « les résidents de telle salle » à chaque pas, `GameState` maintient un index (`BTreeMap` par identifiant ou par cellule), mis à jour par les commandes.
3. **Calculs en cache invalidés par événement.** Capacité de stockage, capacité de population, distance des salles au générateur : recalculés quand une salle est construite, améliorée, fusionnée ou détruite, pas à chaque pas. Le cache est dans `GameState::cache`, **non sauvegardé** (`#[serde(skip)]`) et reconstruit au chargement.
4. **Travail espacé.** Le moral, les tirages d'incidents et la régénération tournent une fois par seconde de jeu (tous les 10 pas). La fréquence de chaque système est une constante documentée dans `constants.rs`.
5. **Entiers** dans l'état et les calculs (`docs/ARCHITECTURE.md` § 3.7), condition du déterminisme.
6. **Mode grossier hors ligne :** pas de 60 s, sans incidents ni combats (`docs/GAME_RULES.md` § 8).
7. **Itération ordonnée :** `BTreeMap` est un peu plus lent qu'une table de hachage mais garantit le déterminisme. Si un benchmark le montre comme goulot, la solution autorisée est un `Vec` indexé par identifiant, pas une `HashMap`.
8. **Profil release :** `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `overflow-checks = true`, `panic = "abort"` interdit (le pont doit attraper les panics).

## 5. Règles pour le pont (`crates/godot`)

1. **Un seul aller-retour par frame** autant que possible : `advance()`, puis `drain_events()`, puis l'instantané.
2. **Instantané incrémental :** `get_snapshot()` complet seulement au chargement ; ensuite, mise à jour à partir des événements et de requêtes ciblées (`get_room(id)`). Un instantané complet par frame est interdit au-delà de 50 salles.
3. Construire les `Dictionary` et `Array` sans passer par du texte JSON dans les chemins appelés à chaque frame (la conversion JSON est réservée aux commandes, peu fréquentes).

## 6. Règles pour l'affichage (`godot/`)

1. **Pool d'objets pour les résidents et les effets.** Les nœuds de résidents sont réutilisés, jamais créés et détruits à chaque changement de salle.
2. **Pas de `get_node()` ni de `$Chemin` dans `_process()`** : garder des références (`@onready`).
3. **Réagir aux événements plutôt que tout relire à chaque frame.** Exception : les barres de progression.
4. **Hors écran = pas d'animation** (`VisibleOnScreenNotifier2D`).
5. **Atlas de textures** pour les sprites de salles et de résidents.
6. **Textes :** ne réécrire un `Label` que si sa valeur a changé.
7. **Mobile :** 30 images/s après 30 s sans entrée du joueur ; boucle suspendue en arrière-plan (la progression hors ligne prend le relais).

## 7. Quand optimiser

- Un benchmark dépasse son budget → tâche `perf` dédiée, avec mesure avant/après (`criterion` compare automatiquement) dans la PR.
- Un ralentissement est constaté en jeu → profiler Godot (Débogueur > Profileur) pour l'affichage ; `cargo flamegraph` ou `samply` sur `openshelter-cli simulate` pour le core. Joindre la capture à l'issue.
- Ne pas optimiser « au cas où ». Ne pas réécrire un système entier sans ADR.

## 8. Ce qui est interdit au nom de la performance

- Briser la séparation core / pont / Godot.
- Introduire du non-déterminisme (threads, `rayon`, flottants, `HashMap`).
- `unsafe`, même « juste pour cet accès ».
- Dupliquer une règle de jeu pour l'avoir « en version rapide ».
- Ajouter une dépendance d'optimisation (allocateur, SIMD…) sans ADR.
