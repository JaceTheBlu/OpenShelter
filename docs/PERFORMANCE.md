# Performance

## 1. Principe

**Mesurer d'abord, optimiser ensuite.** Aucune optimisation sans un benchmark qui montre le problème et le gain. La priorité reste, dans l'ordre : **correct, lisible, rapide.** Rust donne déjà une bonne base : la plupart du temps, le code simple suffit. Un code plus rapide mais plus difficile à lire n'est accepté que si un budget ci-dessous est dépassé sans lui.

## 2. Configuration de référence

- **Abri de référence** (`crates/core/benches/fixtures/reference_save.json`, créé en T1.27) : 200 résidents, 60 salles (dont 20 fusionnées en 3 modules), 24 étages, 2 incidents actifs.
  Il est généré par `crates/core/tests/reference_save.rs` (graine fixe) avec une copie du pack `base` dont seules `starting_population` et `starting_population_capacity` passent à 200 : la sauvegarde se charge donc avec le vrai pack `base`. Contenu : un monte-charge par étage, sur les étages 0 à 19 une salle de 3 modules (7 dortoirs niveau 3, 5 générateurs, 4 cuisines, 4 stations d'eau) et une salle d'un module, sur les étages 20 à 23 cinq salles d'un module ; les 200 résidents affectés, une minute de jeu écoulée, un incendie et des rats. Depuis T2.17 : 8 des salles d'un module des étages 20 à 23 sont les sept salles d'entraînement et la radio ; depuis T3.13, les trois autres salles d'un module de l'étage 23 sont les trois ateliers, chacun avec une fabrication de rang 0 en cours, les adultes ont tous une arme, une tenue et (depuis T5.20) un animal, 5 robots (3 placés, 2 dehors) et la saison d'hiver et l'inventaire (12 places) est plein de débris ; la partie commence avec 180 résidents puis passe 2 h 38 hors ligne, ce qui donne des couples (13), des enfants (9), des grossesses (4) et des arrivées par la radio, tous issus de la simulation ; les arrivées au-delà de 200 sont expulsées, les adultes sont tous affectés (les enfants ne peuvent pas l'être). Régénération après un changement du format, du pack `base` ou des règles : `OPENSHELTER_BLESS=1 cargo test -p openshelter-core --test reference_save`.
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
| Taille de la bibliothèque du pont (release, Android) | < 15 Mo | CI (job `android`, arm64-v8a, 15 000 000 octets) |

Un benchmark `criterion` échoue si la médiane dépasse le budget PC (budget ÷ 5) : `./tools/bench.sh` lance `cargo bench -p openshelter-core --benches` puis lit les médianes (`target/criterion/<nom>/new/estimates.json`) ; job CI `bench`, bloquant. Les benchmarks se lancent en profil `release`. `bench_frame` mesure la partie core de la frame (`advance` d'un pas + `drain_events`) ; `get_snapshot()` relève du pont (T1.17).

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

## 9. Mesures

PC de développement (machine virtuelle partagée, 4 cœurs ; mesures bruitées, jusqu'à ±30 % d'un lancement à l'autre), abri de référence, médianes `criterion` de `./tools/bench.sh` en T1.27 :

| Benchmark | Médiane | Budget PC | Part du budget |
|---|---|---|---|
| `tick` | 6 µs | 100 µs | 6 % |
| `frame` (core) | 6 µs | 400 µs | 2 % |
| `offline_24h` | 17,7 ms | 20 ms | 88 % |
| `load_packs` | 0,15 ms | 40 ms | < 1 % |
| `save_serialize` | 0,10 ms | 4 ms | 2 % |
| `save_load` | 0,93 ms | 10 ms | 9 % |

**Rattrapage de 24 h (T1.27).** Avant optimisation : environ 95 ms (1 709 millions d'instructions, callgrind), budget dépassé de près de 5 fois. Après : environ 18 ms (325 millions d'instructions). Chaque étape a été vérifiée exacte : même hash de l'état et même rapport après 24 h puis une heure de jeu, tous les tests inchangés. Dans l'ordre :

1. collectes d'un pas grossier groupées (`collect::take_output`) : un seul stockage et un seul événement pour les `n` cycles finis pendant le pas, un tirage de bonus par cycle comme avant (une par une si la salle produit la monnaie) ; 1 709 → 812 millions d'instructions ;
2. résidents d'une salle lus une fois par pas pour le cycle et la chance de bonus (`Crew`), aptitude principale des salles lue une fois par pas de moral, malus de l'abri calculé une fois ;
3. aptitudes des résidents en `Vec` trié (`AptitudeValues`, § 4.7) au lieu d'une `BTreeMap`, même JSON ; meilleure aptitude trouvée par un seul parcours des deux listes triées ;
4. identifiants partagés avec le registre (`Registry::share_ids`, `GameState::share_ids` au chargement) : comparaison par pointeur (`ContentId::is_same`) avant le texte ; `ContentId` compare d'abord ses 8 premiers octets (clé `u64`) ;
5. expérience hors ligne gardée par salle et donnée à la fin du rattrapage (personne ne change de salle, rien ne la lit pendant) ; `StorageFull` non émis hors ligne (le rapport ne le lit pas) ; résidents relus pour retirer les morts seulement s'il y en a ; une seule recherche du stock par stockage.

Répartition restante (instructions) : production 50 % (dont résidents des salles 21 %, collectes 14 %), moral 20 %, santé 5 %, consommation 5 %. Piste suivante si le budget se resserre : garder les sommes d'aptitudes des salles pendant tout le rattrapage (elles ne changent qu'à une mort).

**Rattrapage de 24 h avec la phase 2 (T2.13b).** Sur l'abri de référence avec les règles de la phase 2 (couples, errants, expérience), le rattrapage coûtait 472 millions d'instructions (362 millions avant la phase 2, sur l'abri de référence d'alors). Après T2.13b : 386 millions (− 18 %), avec le même hash et les mêmes rapports (comparés sur l'abri de référence, puis avec radio, salles d'entraînement et infirmerie, sur plusieurs rattrapages de suite). Changements : meilleure aptitude décidée sur les seules valeurs du résident (identifiants comparés seulement pour une valeur plus haute) ; moral calculé et appliqué en un seul parcours ; bonus des radios additionné pendant la lecture des salles ; salles d'habitation et d'entraînement choisies avec une seule recherche par salle ; candidats d'un rapprochement lus une fois ; lecture d'une aptitude mise en ligne (`#[inline]`).

La piste « garder les sommes d'aptitudes des salles pendant le rattrapage » a été essayée et écartée : − 3 % seulement (le moral des résidents est relu à chaque pas), pour un cache à invalider à chaque mort et à chaque point d'entraînement.

Temps : la machine était trop chargée pour un chiffre stable. `./tools/bench.sh offline` : 27,2 ms avant, 22,6 ms après lors des mesures les plus calmes ; en alternant les deux binaires plus tard, 39 à 44 ms avant contre 30 à 34 ms après. **Le budget PC de 20 ms n'est pas tenu sur cette machine** (le budget mobile de 100 ms garde une large marge) : à remesurer en T2.17 sur une machine au repos. Répartition restante (instructions, environ) : production 40 %, moral 26 %, familles 12 %, santé 10 %.

**Phase 2 : abri de référence avec entraînement, radio, couples et enfants (T2.17).** `./tools/bench.sh`, avant (abri de référence précédent) et après, même machine virtuelle partagée (charge de 1 à 3, mesures bruitées) :

| Benchmark | Avant | Après | Budget PC |
|---|---|---|---|
| `tick` | 16 µs | 14 µs | 100 µs |
| `frame` (core) | 16 µs | 12 µs | 400 µs |
| `offline_24h` | 24 à 35 ms | 33 à 42 ms | 20 ms (**dépassé**) |
| `load_packs` | 0,30 ms | 0,38 ms | 40 ms |
| `save_serialize` | 0,16 ms | 0,18 ms | 4 ms |
| `save_load` | 1,9 ms | 1,2 ms | 10 ms |

Instructions de `catch_up(24 h)` (callgrind, stable) : 387 millions avant, 447 millions après (+ 15 %). `offline_24h` dépasse le budget PC sur cette machine avant comme après (le budget mobile de 100 ms garde de la marge, à vérifier sur l'appareil de référence) : tâche `perf` T2.17b, à faire avant T2.18.

**Phase 3 (T3.13).** Machine virtuelle à 4 cœurs, charge moyenne entre 0,6 et 1,8 pendant les mesures. « Avant » : code et abri de référence d'avant la phase 3 ; « après » : toute la phase 3 et le nouvel abri de référence. Médianes `criterion` :

| Benchmark | Avant | Après | Budget PC |
|---|---|---|---|
| `tick` | 20,1 µs | 14,0 µs | 100 µs |
| `offline_24h` | 35,1 ms | 33,2 ms | 20 ms |
| `frame` (core) | — | 13,0 µs | 400 µs |
| `load_packs` | — | 0,71 ms | 40 ms |
| `save_serialize` | — | 0,17 ms | 4 ms |
| `save_load` | — | 1,6 ms | 10 ms |

La différence avant / après reste dans le bruit de la machine : la phase 3 n'apporte pas de coût mesurable. `offline_24h` dépasse son budget PC sur cette machine, déjà avant la phase 3 (voir T2.13b) : à remesurer sur une machine au repos.

**T2.17b : rattrapage de 24 h sous le budget.** Machine virtuelle à 4 cœurs, charge 1,2. Abri de référence de la phase 3 :

| `offline_24h` | Avant | Après | Budget PC |
|---|---|---|---|
| Instructions de `catch_up(24 h)` (callgrind) | 604 millions | 159 millions | — |
| Médiane `criterion` (`./tools/bench.sh offline`) | 33,7 ms | 10,0 ms | 20 ms (50 %) |

Résultats inchangés : les états et les rapports des deux binaires ont été comparés octet pour octet (abri de référence sur plusieurs rattrapages de durées non alignées, 20 parties neuves, 150 abris secoués par des commandes au hasard avec pénuries), et un test (`systems/steady.rs`) compare le rattrapage à un rattrapage qui relit tout à chaque pas. Ce qui coûtait, et ce qui a changé (`systems/steady.rs`, hors ligne seulement) :

1. les aptitudes effectives (avec l'équipement, plus d'un quart des instructions) étaient relues pour chaque résident à chaque pas, par la production et le moral : les sommes par salle et la « meilleure aptitude » de chaque résident sont gardées jusqu'à un événement qui les change (mort, arrivée, croissance, point d'entraînement) ;
2. ce que le contenu dit de chaque salle (cycle, production, énergie, catégorie) était cherché dans le registre par cinq systèmes à chaque pas : lu une fois par rattrapage (`RoomFacts`) ;
3. trois systèmes ne font rien quand rien ne peut changer : le moral quand chacun est à sa cible (et tant que le malus, le bonus des radios et les couples sont les mêmes), la santé sans dégât quand personne ne peut regagner de santé, les familles avant la prochaine échéance (lien, naissance, croissance).

Un nouveau système hors ligne qui change le moral, la santé, les membres d'une salle ou leurs aptitudes doit le signaler par un événement écouté par `Steady::observe`, sinon le test d'équivalence échoue (ou ne le couvre pas : l'ajouter à l'abri qu'il secoue).

**Phase 4 (T4.17).** L'abri de référence ajoute un bureau de niveau 3, 3 équipes en combat et 20 explorateurs, dont 10 dehors depuis plus de 12 h. Machine virtuelle à 4 cœurs, charge 1 :

| Benchmark | Médiane | Budget PC | Part du budget |
|---|---|---|---|
| `tick` (3 combats de quête) | 14,2 µs | 100 µs | 14 % |
| `frame` (core) | 14,3 µs | 400 µs | 4 % |
| `offline_24h` | 19,1 ms | 20 ms | 96 % |
| `offline_outside` (24 h de 20 explorateurs) | 11,9 ms | 20 ms | 59 % |
| `load_packs` | 1,1 ms | 40 ms | 3 % |
| `save_serialize` | 0,40 ms | 4 ms | 10 % |
| `save_load` | 2,9 ms | 10 ms | 29 % |

Instructions de `catch_up(24 h)` (callgrind) : 157 millions sur l'abri de référence de la phase 3 (inchangé), 257 millions sur celui de la phase 4. L'extérieur coûte environ 100 millions (28 800 tours joués un à un, avec leurs tirages et leur journal) ; la marge sur le budget est faible. Une première mesure donnait 478 millions : le journal plein décalait ses 100 entrées à chaque ajout (`VecDeque` depuis), et le rang des entrées de butin était recherché à chaque tirage (calculé au chargement depuis).

**Phase 5 (T5.20).** L'abri de référence ajoute un animal à chaque adulte (ceux des explorateurs compris), 5 robots de service (3 sur des étages, 2 en exploration), les 3 objectifs quotidiens et la saison d'hiver. Machine virtuelle à 4 cœurs, charge 1 :

| Benchmark | Médiane | Budget PC | Part du budget |
|---|---|---|---|
| `tick` | 16,0 µs | 100 µs | 16 % |
| `frame` (core) | 15,2 µs | 400 µs | 4 % |
| `offline_24h` | 19,8 ms | 20 ms | 99 % |
| `offline_outside` | 12,0 ms | 20 ms | 60 % |
| `load_packs` | 1,5 ms | 40 ms | 4 % |
| `save_serialize` | 0,43 ms | 4 ms | 11 % |
| `save_load` | 3,1 ms | 10 ms | 31 % |

Instructions de `catch_up(24 h)` (callgrind) : 273 millions sur l'abri de la phase 5 ; sur l'abri de la phase 4 rechargé, 266 millions contre 248 avec le code d'avant la phase 5 (+ 7 %, surtout les compteurs). Une première mesure donnait 298 millions (`offline_24h` 21,5 ms, hors budget). Corrigé sans changer les résultats : les collectes et les tours dehors d'un pas sont additionnés avant d'entrer dans les compteurs, et les succès hors ligne sont vérifiés une fois, à la fin du rattrapage (les compteurs ne font que monter et rien ne lit les succès entre-temps). La marge restante est de 1 % : tout ajout au rattrapage demandera une optimisation, et le budget mobile de 100 ms reste à vérifier sur l'appareil de référence.

**R.01 : marge du rattrapage (préparation de la sortie).** Machine virtuelle à 4 cœurs, charge 1, même abri de référence (phase 5) :

| `offline_24h` | Avant | Après | Budget PC |
|---|---|---|---|
| Instructions de `catch_up(24 h)` (callgrind) | 272 millions | 204 millions (− 25 %) | — |
| Médiane `criterion` (`./tools/bench.sh offline_24h`) | 20,3 ms (101 %) | 15,6 ms (78 %) | 20 ms |

Résultats inchangés : les hashes d'état et de générateur et les rapports de l'ancien et du nouveau code sont identiques sur 448 rattrapages (abri de référence et parties neuves, commandes au hasard entre deux rattrapages), en plus du test d'équivalence de `systems/steady.rs` et des fixtures. Ce qui a changé :

1. calculs en 64 bits quand le produit tient (`share_of_hour`, `scale_bp`, animaux, progression d'un cycle), le 128 bits restant le repli ; `SimRng` ne calcule la zone de rejet que près du haut de l'intervalle ;
2. hors ligne, gardé d'un pas à l'autre : salles bloquées par un incident, durée par point d'entraînement, logements sans couple possible, aptitudes lues par les explorateurs ; un point d'entraînement n'oublie que ce qui concerne le résident et sa salle ;
3. entraînement : la durée exacte (une division) n'est calculée qu'à partir de la durée à moral maximal ;
4. choix d'un ennemi ou d'un événement sans tableau intermédiaire ; identifiants des ressources partagés avec le registre (`Registry::share_ids`).

Toute valeur gardée dans `Steady` doit être oubliée par `Steady::observe` quand elle change. La marge est de 22 % ; le budget mobile de 100 ms reste à vérifier sur l'appareil de référence.

**R.12 : naissance en attente.** Au plafond de population, une naissance attend de la place en permanence : le rattrapage relisait alors la famille à chaque pas (`offline_24h` : 16,6 ms, 83 %, contre 15,5 ms avant R.12). Il garde désormais qu'une naissance attend et ne relit qu'à la prochaine échéance ou dès qu'une place se libère : 13,8 ms (69 %). Résultats identiques (test d'équivalence de `systems/family.rs`).

**R.57 — art des salles** (abri de référence, Godot 4.8 sous `xvfb`, rendu logiciel, 1280 × 720, salles de niveaux 1 à 3) : appels de dessin identiques de jour, avant et après (2 879 en vue normale, 3 729 éloigné) ; de nuit, la veilleuse des dortoirs en ajoute 35 à 49 (environ 1 %). Les sprites gardent leur taille (mémoire inchangée). Le temps par image du rendu logiciel (55 à 93 ms, avant comme après) est trop bruité pour comparer.

**R.02 — requêtes par image et ouverture des listes** (abri de référence, Godot 4.8 sans affichage, pont en release, appel d'ouverture ; machine de développement, chiffres bruités) :

| Mesure | Avant | Après |
|---|---|---|
| « Qui prend ? » (tenue), premiers appels | 16 à 24 ms | 10 à 13 ms (un appel isolé à 19 ms) |
| Image qui suit cette ouverture | 45 à 59 ms | 24 à 38 ms |
| Inventaire, ouverture | 7 à 13 ms | 6 à 15 ms |

- Objectifs : l'instantané n'envoie `objectives` que si les emplacements, leurs compteurs ou le mode ont changé ; les écrans Objectifs et Robots ne redemandent plus rien à chaque image (changement, sinon une fois par seconde de jeu).
- `CardList` : une carte coûte surtout à son entrée dans l'arbre (mise en forme du texte). La liste est donc ouverte avant d'être remplie, et après la première carte d'une image les suivantes ne sont construites que tant que 4 ms ne sont pas dépensées.

**R.07 : pics d'image à l'ouverture** (abri de référence, Godot 4.8 sans affichage, pont en release, machine de développement à charge faible, processus neuf, ouverture répétée 8 fois, 3 processus). « Clic » est la durée de l'image de l'ouverture : l'appel puis la mise en page et le dessin ; « ensuite » est la plus longue des 14 images suivantes (attente d'image sans affichage comprise, environ 7 ms au repos). « Objets pour ce résident » est mesurée avec les quelque 180 tenues de l'abri comptées comme rangées.

| Écran | Clic avant | Clic après | Ensuite avant | Ensuite après |
|---|---|---|---|---|
| « Qui prend ? » | 12 à 16 ms | 7 ms | 12 ms | 11 ms |
| Inventaire | 9 à 14 ms | 6 à 9 ms | 7 ms | 7 ms |
| Objets pour ce résident | environ 730 ms | 7 ms | 7 ms | 11 ms |

Les 24 à 38 ms relevées en R.02 pour « Qui prend ? » n'ont pas été retrouvées sur cette machine au repos avant tout changement. Ce qui a changé :

1. l'image qui ouvre l'inventaire ou un choix d'équipement ne construit aucune carte (`CardList.hold`) : elles suivent, 4 ms par image (l'écran apparaît en fondu, la différence ne se voit pas) ;
2. « objets pour ce résident » construisait une carte et posait une requête `equip_preview` pour chaque objet rangé, en une seule image : elle passe par `CardList` (50 cartes, quelques-unes par image) ;
3. les textes à la ligne d'une carte partent d'une largeur minimale (`ItemFormat.WRAP_WIDTH`) : à largeur nulle, ils étaient d'abord découpés lettre par lettre (environ un tiers du coût d'une carte).

Pas de réserve de cartes ni de préchauffage : inutiles sous la cible. À vérifier sur un appareil et avec affichage (le rendu n'est pas compté ici).

**Déplacements des résidents (R.16).** Affichage seul, abri de référence (174 résidents à l'écran, 61 salles, un seul puits), mesure sans rendu sur la machine de développement. Calcul du chemin : environ 0,2 ms par résident, une fois au départ. Coût d'une image (`Journeys.advance`) :

| Résidents en route | Moyenne | Pire image |
|---|---|---|
| 10 | 10 µs | 40 µs |
| 50 | 37 µs | 116 µs |
| 174 (tous à la fois) | 92 µs | 545 µs |

Les nœuds des résidents sont réutilisés ; seuls ceux qui sont en route sont touchés ; au-delà de 4, tout le monde accélère. À vérifier sur un appareil (le rendu n'est pas compté ici).

**R.22 : mesure fiable et marge après la vague de parité.** `./tools/bench_instructions.sh [SAUVEGARDE]` compte les instructions d'un seul `catch_up(24 h)` (callgrind, exemple `crates/core/examples/offline_instructions.rs`) : d'un lancement à l'autre le chiffre ne bouge pas, alors que le temps varie de plus de 50 % sur la machine de développement (13 à 22 ms pour le même binaire).

| `catch_up(24 h)`, abri de référence | 0fe0ff7 (avant la parité) | 35a7797 (après la parité) | R.22 |
|---|---|---|---|
| Instructions | 177 millions | 179 millions (+ 1 %) | **153 millions** (valeur de référence) |
| Médiane `criterion`, 6 passages alternés avec 0fe0ff7 | 16,2 à 20,8 ms (médiane 17,9) | — | 12,6 à 19,6 ms (médiane 14,9, 75 % du budget) |

La vague de parité n'avait presque rien ajouté (la sauvegarde de 0fe0ff7 coûte 179 millions d'instructions avec le code d'après). La marge vient d'ailleurs, sans changer les résultats (états et rapports identiques sur 720 rattrapages de graines, de stocks d'énergie et de soins emportés différents, plus les tests d'équivalence de `systems/steady.rs`) :

1. exploration : la monnaie des tours dus entre dans le sac en une fois, et un tour ne relit le résident que quand sa santé ou ses soins peuvent changer ;
2. consommation hors ligne : besoin d'énergie et présence d'une salle désactivée gardés d'un pas à l'autre (`Steady::power`, oublié quand la consommation désactive ou réactive) ;
3. production, moral, radios et salles d'entraînement hors ligne : seules les salles concernées sont cherchées.

**Effets et lumières (R.49 à R.51).** Affichage, abri de référence, rendu logiciel (Xvfb, OpenGL, 4 cœurs, sans GPU : les temps ne disent rien du budget de 60 images/s, qui reste à vérifier sur l'appareil). Moyennes de 240 images, avant → après : temps d'une image environ 37 → 39 ms (dans le bruit de la machine), appels de dessin 1 175 → 1 213 au zoom 1 et 2 121 → 2 259 au zoom 0,35, nœuds 1 690 → 2 040 (deux halos par module de salle, une texture et un matériau partagés). Les particules restent bornées : émetteurs réutilisés (4 de paillettes, 4 de poussière, 4 de fumée), 32 icônes en vol au plus.
