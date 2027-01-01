# Équilibrage sur parties longues (R.10, R.12)

Mesures du 2027-01-01 après les réglages de R.12, pack `base`, mode normal, dix graines (1 à 10), 1, 3, 7 et 30 jours de temps de jeu. Reproduire : `./tools/balance.sh [DOSSIER]` (environ 25 min sur 4 cœurs), ou une partie : `cargo run --release -p openshelter-cli -- simulate --player sessions --days 7 --seed 1` (une ligne CSV par heure, puis les totaux).

## Méthode

Le joueur automatique (`crates/cli/src/autoplay.rs`) n'envoie que des commandes de joueur, sans règle à part. Toutes les 10 s de présence il collecte, encaisse objectifs et caisses, réanime (ou renonce), envoie du monde sur les incidents, soigne, construit ce qui manque (production jusqu'à 1,6 fois la consommation, dortoirs, entrepôts, une salle de chaque autre type utile), sinon améliore, affecte chaque adulte libre à la salle la plus utile où il est le meilleur, forme des couples, explore (3 explorateurs au plus, de niveau 10 au moins, avec 15 trousses et 15 anti-rad, rappel après 4 h ou sous 60 % de santé), lance des quêtes (équipe complète du niveau conseillé, 10 niveaux de plus par échec) et équipe les plus expérimentés.

Deux profils : `continuous` (toujours là) et `sessions` (trois séances de 20 minutes par jour, progression hors ligne entre elles).

Limites, à garder en tête en lisant les chiffres :

- Le joueur n'accélère pas, ne fabrique pas, n'entraîne pas, ne change pas de thème et ne détruit pas de salle.
- Il cesse de construire des dortoirs au plafond de population des règles (200).
- Il ne bâtit que les salles de production de base : les salles avancées (centrale, purificateur, serre), la fabrication et les thèmes, qui dépensent des piles, ne sont pas mesurés.
- Il ne joue qu'en mode Normal.
- Les constructions, améliorations, incidents et objectifs ne sont comptés qu'en présence (hors ligne il n'y en a pas, ou ils ne sont pas rapportés).
- « Sans nouveauté » : temps de présence sans construction, amélioration, déblocage, arrivée, retour d'explorateur, quête réussie ni objectif encaissé ; « temps mort » : part de la présence au-delà de 10 minutes sans rien de cela.
- Les médianes sont suivies de l'étendue entre parenthèses.

## Réglages appliqués (R.12)

| Question | Réglage |
|---|---|
| Q-181 | cycles de base des six salles d'énergie, d'eau et de nourriture × 10 (générateur 300/280/260 s, cuisine et station d'eau 320/300/280 s, centrale 400/380/360 s, purificateur et serre 420/400/380 s) ; consommation inchangée |
| Q-182 | `rules.max_population` : 200 |
| Q-183 | coûts d'amélioration × 5 (toutes les salles) ; piles bonus `[2, 3, 5]` dans les trois salles de base (les salles avancées gardent `[15, 22, 30]`, Q-190) |
| Q-184 | déblocages étalés jusqu'à 95 habitants (9, 13, 16, 19, 22, 26, 30, 34, 38, 43, 48, 53, 58, 63, 69, 76, 84, 95) |
| Q-185 | rien (parité) |

## Avant et après

Médianes des dix graines, avant (R.10, avec le seul correctif de Q-180) puis après (R.12).

| Mesure | Profil | Avant | Après |
|---|---|---|---|
| Population au jour 1 / 3 / 7 | `continuous` | 18 / 202 / 202 | 26 / 200 / 200 |
| Population au jour 1 / 3 / 7 | `sessions` | 12 / 39 / 200 | 12 / 36 / 133 |
| Salles au jour 30 | `continuous` / `sessions` | 39 / 37 | 63 / 61 |
| Stocks d'énergie, d'eau, de nourriture à l'heure 720 | `continuous` | 1599 / 1596 / 1596 | 1796 / 1793 / 1797 |
| Temps avec une ressource vitale à 0 (%) | les deux | 0 | 0 en médiane (`sessions` : 5 % au plus au jour 1, eau) |
| Construction voulue impayable au jour 3 / 7 / 30 (%) | `continuous` | 22 / 10 / 2 | 34 / 14 / 3 |
| Construction voulue impayable au jour 3 / 7 / 30 (%) | `sessions` | 5 / 10 / 3 | 24 / 18 / 5 |
| Piles à la fin, jour 7 | `continuous` / `sessions` | 65 583 / 4 935 | 2 679 / 4 038 |
| Piles à la fin, jour 30 | `continuous` / `sessions` | 520 974 / 255 306 | 120 520 / 8 904 |
| Améliorations au jour 7 / 30 | `continuous` | 49 / 49 | 38 / 82 |
| Temps mort au jour 30 (%) | `continuous` / `sessions` | 84 / 74 | 82 / 51 |
| Plus long temps sans nouveauté au jour 30 (min) | `sessions` | 1214 | 58 |
| Morts au jour 30 | `continuous` / `sessions` | 23 / 10 | 16 / 30 |

## Constats

1. **Aucune graine bloquée.** Les quarante parties de 30 jours atteignent 200 habitants ; aucune ne finit sans énergie.
2. **Les ressources vitales demandent de la place et du monde, sans pénurie durable.** Le joueur automatique bâtit de quoi produire 1,6 fois la consommation au cycle de base : il faut une vingtaine de modules de production pour 200 habitants, au lieu de quelques-uns. Les stocks finissent pleins chez un joueur qui tient cette marge.
3. **Les piles ont un emploi jusqu'à la troisième ou quatrième semaine.** En `continuous`, le stock reste sous 7 000 jusqu'à l'heure 504, puis monte à 120 000 au jour 30 : toutes les améliorations sont alors faites. En `sessions`, moins de 12 000 au jour 30. Le joueur automatique ne bâtit pas les salles avancées ni ne fabrique, qui sont d'autres dépenses.
4. **Les déblocages suivent la population** (18 en tout, le dernier à 95 habitants). La population, elle, monte toujours vite quand le joueur est là (200 au jour 2 ou 3) : les déblocages sont répartis sur les habitants, pas sur les jours.
5. **Moments morts** : encore élevés en `continuous` (82 % au jour 30, la présence continue n'est pas le rythme visé) ; en `sessions`, de 74 % à 51 % au jour 30.
6. **Début de partie plus lent** : la première récolte demande 4 à 5 minutes au lieu de 30 secondes. Le tutoriel le dit à l'étape de la récolte et reste sautable.
7. **Mortalité** : plus de morts en `sessions` qu'avant (30 contre 10 au jour 30, surtout dans les quêtes et en absence), moins en `continuous`.

## Après la parité (R.17 à R.21)

Même protocole, relancé après la vente d'objets, les quêtes du jour, les nouvelles menaces, les résidents légendaires et le jardin hydroponique. Aucun réglage changé.

| Mesure (médianes, jour 30) | Profil | R.12 | Après R.21 |
|---|---|---|---|
| Piles à la fin | `continuous` / `sessions` | 120 520 / 8 904 | 138 834 / 8 381 |
| Quêtes réussies | `continuous` / `sessions` | 66 / 45 | 135 / 84 |
| Morts au total | `continuous` / `sessions` | 16 / 30 | 25 / 38 |
| Population | les deux | 200 | 200 |

Les quêtes du jour doublent les quêtes réussies et ajoutent des morts en quête ; les piles changent peu. L'étendue des morts en `sessions` monte (15 à 108) : à surveiller au playtest (T5.21). Le joueur automatique ne vend pas d'objets et ne bâtit pas le jardin hydroponique sans raison de ressource.

Les « Constats » plus haut datent de R.12 ; les tableaux en fin de document sont ceux d'après R.29.

## Mortalité (R.29)

**Cause.** En `sessions`, presque tous les morts (toutes les morts sauf une sur dix graines) sont des explorateurs tombés pendant une absence. Le joueur automatique les envoyait avec 5 trousses et 5 anti-rad, quel que soit leur niveau ; le rappel (après 4 h ou sous 60 % de santé) ne peut pas se faire hors ligne, et ils restaient près de 8 h dehors. Les quêtes, les menaces et la faim n'y sont presque pour rien. En `continuous`, les morts sont surtout en présence et peu dues aux explorateurs.

**Correction**, dans le joueur automatique seulement (aucune règle ni donnée du pack) : un explorateur a au moins le niveau 10 et emporte 15 trousses et 15 anti-rad, le maximum.

Essais sur les dix graines, `sessions`, jour 30 :

| Essai | Morts (médiane, étendue) | Piles (médiane) |
|---|---|---|
| avant (5 trousses) | 36 (14 à 119) | 6 824 |
| 15 trousses | 14 (9 à 108) | 5 386 |
| 10 trousses, niveau 10 | 18 (8 à 43) | 6 996 |
| 15 trousses, niveau 10 (retenu) | 10 (7 à 19) | 5 494 |
| rappel de tous avant chaque absence | 0 (0 à 10) | 2 114 |

Le rappel systématique n'est pas retenu : les explorations ne dureraient plus que le temps d'une séance.

| Mesure (jour 30) | Profil | Avant R.29 | Après |
|---|---|---|---|
| Morts au total (médiane, étendue) | `sessions` | 36 (14 à 119) | 10 (7 à 19) |
| Morts au total (médiane, étendue) | `continuous` | 25 (19 à 50) | 26 (22 à 31) |
| Piles à la fin (médiane) | `continuous` / `sessions` | 143 321 / 6 824 | 137 395 / 5 494 |
| Quêtes réussies (médiane) | `continuous` / `sessions` | 144 / 85 | 168 / 86 |

Pour une personne qui joue, le risque reste réel : un explorateur laissé dehors une nuit avec peu de trousses tombe souvent (playtest T5.21).

## Tableaux

### Profil `continuous` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 28 (11 à 92) | 200 | 200 | 200 |
| Piles à la fin | 592 (45 à 1276) | 1296 (21 à 2218) | 2828 (859 à 6537) | 137395 (117844 à 181854) |
| Salles à la fin | 13 (5 à 32) | 62 (56 à 66) | 62 (59 à 66) | 62 (59 à 66) |
| Morts en présence, toutes causes | 0 | 0 (0 à 3) | 0 (0 à 3) | 26 (22 à 31) |
| dont explorateurs (en présence) | 0 | 0 (0 à 3) | 0 (0 à 3) | 0 (0 à 3) |
| Morts au total, absences comprises | 0 | 0 (0 à 3) | 0 (0 à 3) | 26 (22 à 31) |
| Incidents | 23 (16 à 31) | 72 (61 à 93) | 176 (155 à 194) | 778 (767 à 827) |
| Arrivées | 22 (5 à 86) | 194 (194 à 195) | 194 (194 à 196) | 204 (202 à 208) |
| Constructions | 13 (4 à 35) | 74 (66 à 76) | 75 (73 à 76) | 75 (73 à 76) |
| Améliorations | 2 (1 à 4) | 6 (3 à 8) | 38 (35 à 39) | 80 |
| Quêtes réussies | 8 (0 à 11) | 22 (18 à 23) | 47 (43 à 50) | 168 (117 à 199) |
| Objectifs encaissés | 6 (3 à 13) | 24 (8 à 43) | 26 (8 à 43) | 26 (8 à 43) |
| Production perdue, stock plein (fois) | 1396 (1125 à 2009) | 14908 (10332 à 17226) | 51306 (47399 à 54637) | 289042 (280661 à 295993) |
| Temps sans nourriture (%) | 0 | 0 | 0 | 0 |
| Temps sans eau (%) | 0 | 0 | 0 | 0 |
| Temps sans énergie (%) | 0 | 0 | 0 | 0 |
| Construction voulue impayable (%) | 0 (0 à 2) | 36 (24 à 46) | 15 (10 à 20) | 3 (2 à 4) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 253 (138 à 439) | 253 (138 à 439) | 253 (175 à 439) | 282 (233 à 439) |
| Temps mort, présence (%) | 78 (51 à 92) | 62 (55 à 66) | 72 (69 à 74) | 82 (80 à 82) |

### Profil `sessions` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 13 (8 à 17) | 41 (26 à 56) | 165 (124 à 200) | 200 |
| Piles à la fin | 1237 (590 à 1571) | 1314 (634 à 4727) | 3984 (2780 à 5351) | 5494 (2300 à 10929) |
| Salles à la fin | 5 (5 à 6) | 17 (11 à 23) | 50 (40 à 63) | 62 (59 à 64) |
| Morts en présence, toutes causes | 0 (0 à 1) | 0 (0 à 1) | 0 (0 à 1) | 0 (0 à 1) |
| dont explorateurs (en présence) | 0 | 0 | 0 | 0 |
| Morts au total, absences comprises | 0 (0 à 1) | 8 (6 à 10) | 10 (7 à 19) | 10 (7 à 19) |
| Incidents | 0 (0 à 2) | 2 (0 à 6) | 6 (3 à 9) | 25 (22 à 33) |
| Arrivées | 7 (2 à 11) | 41 (24 à 59) | 168 (133 à 201) | 202 (198 à 210) |
| Constructions | 4 (4 à 6) | 18 (11 à 22) | 56 (45 à 70) | 71 (68 à 72) |
| Améliorations | 0 | 0 | 8 (5 à 11) | 66 (64 à 68) |
| Quêtes réussies | 0 | 5 (0 à 6) | 17 (8 à 18) | 86 (77 à 87) |
| Objectifs encaissés | 3 (0 à 5) | 10 (3 à 15) | 23 (6 à 37) | 25 (14 à 40) |
| Production perdue, stock plein (fois) | 28 (24 à 32) | 136 (113 à 145) | 628 (460 à 785) | 8616 (8056 à 9814) |
| Temps sans nourriture (%) | 0 | 0 | 0 | 0 |
| Temps sans eau (%) | 0 (0 à 5) | 0 (0 à 1) | 0 | 0 |
| Temps sans énergie (%) | 0 | 0 (0 à 1) | 0 | 0 |
| Construction voulue impayable (%) | 0 | 0 (0 à 43) | 1 (0 à 37) | 0 (0 à 9) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 19 (19 à 39) | 20 (19 à 59) | 20 (19 à 59) | 39 (39 à 59) |
| Temps mort, présence (%) | 49 (44 à 66) | 34 (21 à 62) | 14 (9 à 38) | 51 (49 à 55) |

### Profil `continuous` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 99 | 99 | 99 | 1102 | 0 | 4 | 0 | 66 | 2 |
| 6 | 8 | 14 | 99 | 98 | 98 | 1831 | 0 | 5 | 0 | 66 | 3 |
| 12 | 12 | 14 | 99 | 98 | 98 | 1346 | 0 | 5 | 0 | 67 | 4 |
| 24 | 28 | 32 | 186 | 186 | 186 | 592 | 24 | 13 | 0 | 68 | 4 |
| 48 | 173 | 173 | 486 | 486 | 485 | 332 | 49 | 50 | 0 | 70 | 3 |
| 72 | 200 | 200 | 974 | 970 | 968 | 1296 | 102 | 62 | 0 | 70 | 5 |
| 168 | 200 | 200 | 1220 | 1222 | 1222 | 2828 | 136 | 62 | 0 | 71 | 7 |
| 336 | 200 | 200 | 1421 | 1420 | 1420 | 3180 | 148 | 62 | 2 | 71 | 9 |
| 504 | 200 | 200 | 1647 | 1646 | 1642 | 5162 | 178 | 62 | 17 | 72 | 10 |
| 720 | 200 | 200 | 1794 | 1790 | 1794 | 137395 | 190 | 62 | 26 | 72 | 11 |

### Profil `sessions` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 6 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 12 | 8 | 8 | 99 | 99 | 99 | 813 | 0 | 4 | 0 | 63 | 4 |
| 24 | 13 | 14 | 99 | 98 | 98 | 1237 | 0 | 5 | 0 | 62 | 4 |
| 48 | 23 | 26 | 148 | 146 | 122 | 1080 | 20 | 10 | 2 | 60 | 5 |
| 72 | 41 | 41 | 196 | 195 | 195 | 1314 | 25 | 17 | 8 | 64 | 4 |
| 168 | 165 | 165 | 670 | 667 | 667 | 3984 | 74 | 50 | 10 | 68 | 4 |
| 336 | 200 | 200 | 1071 | 1065 | 1065 | 3557 | 119 | 62 | 10 | 68 | 8 |
| 504 | 200 | 200 | 1144 | 1140 | 1140 | 7528 | 128 | 62 | 10 | 70 | 9 |
| 720 | 200 | 200 | 1316 | 1315 | 1315 | 5494 | 142 | 62 | 10 | 68 | 10 |
