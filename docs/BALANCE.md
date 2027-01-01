# Équilibrage sur parties longues (R.10)

Mesures du 2027-01-01, pack `base`, mode normal, dix graines (1 à 10), 1, 3, 7 et 30 jours de temps de jeu. Reproduire : `./tools/balance.sh [DOSSIER]` (environ 25 min sur 4 cœurs), ou une partie : `cargo run --release -p openshelter-cli -- simulate --player sessions --days 7 --seed 1` (une ligne CSV par heure, puis les totaux).

## Méthode

Le joueur automatique (`crates/cli/src/autoplay.rs`) n'envoie que des commandes de joueur, sans règle à part. Toutes les 10 s de présence il collecte, encaisse objectifs et caisses, réanime (ou renonce), envoie du monde sur les incidents, soigne, construit ce qui manque (production jusqu'à 1,6 fois la consommation, dortoirs, entrepôts, une salle de chaque autre type utile), sinon améliore, affecte chaque adulte libre à la salle la plus utile où il est le meilleur, forme des couples, explore (3 explorateurs au plus, rappel après 4 h ou sous 60 % de santé), lance des quêtes (équipe complète du niveau conseillé, 10 niveaux de plus par échec) et équipe les plus expérimentés.

Deux profils : `continuous` (toujours là) et `sessions` (trois séances de 20 minutes par jour, progression hors ligne entre elles).

Limites, à garder en tête en lisant les chiffres :

- Le joueur n'accélère pas, ne fabrique pas, n'entraîne pas, ne change pas de thème et ne détruit pas de salle.
- Il cesse de construire des dortoirs vers 200 places (taille de l'abri de référence) : **le jeu, lui, n'a pas de plafond** (628 habitants en 30 jours sans cette retenue, une graine, profil `sessions`).
- Les constructions, améliorations, incidents et objectifs ne sont comptés qu'en présence (hors ligne il n'y en a pas, ou ils ne sont pas rapportés).
- « Sans nouveauté » : temps de présence sans construction, amélioration, déblocage, arrivée, retour d'explorateur, quête réussie ni objectif encaissé ; « temps mort » : part de la présence au-delà de 10 minutes sans rien de cela.
- Les médianes sont suivies de l'étendue entre parenthèses.

## Constats

1. **Blocage corrigé : plus d'énergie, plus jamais d'énergie.** Quand le stock tombait à 0 alors qu'aucun générateur ne tournait à cet instant (tous pleins ou touchés), la règle désactivait tout, générateurs compris. Un générateur désactivé ne finit pas son cycle : l'énergie ne revenait jamais, puis nourriture et eau tombaient à 0 et l'abri mourait. Avant correction, 3 graines sur 10 du profil `sessions` finissaient ainsi (énergie à 0 pendant 87 à 96 % du temps, 3 à 7 habitants au jour 30). Les salles d'énergie ne sont plus désactivées (`GAME_RULES.md` § 2.4, Q-180). Seul réglage appliqué.
2. **Les ressources vitales ne sont jamais un goulot.** Un module de cuisine sans bonus donne environ 1 000 unités par heure (9 toutes les 32 s) pour 3 consommées par habitant et par heure : il suffit à plus de 300 personnes. Après correction, le temps à 0 est nul en médiane, les stocks restent au plafond et la production est perdue en permanence (Q-181).
3. **La population explose puis plafonne sur la retenue du joueur.** De quelques dizaines à 200 entre le jour 1 et le jour 2 (`continuous`), entre le jour 3 et le jour 7 (`sessions`) (Q-182).
4. **Les piles s'accumulent sans emploi.** Elles ne manquent qu'entre les jours 2 et 7 (construction voulue impayable 5 à 28 % du temps en médiane). Ensuite l'abri est complet : environ 500 000 piles au jour 30 en `continuous` (près de 20 000 par jour), 250 000 en `sessions` (Q-183).
5. **Moments morts.** En `continuous`, 60 à 85 % de la présence se passe au-delà de 10 minutes sans nouveauté, dès le premier jour. En `sessions`, 16 % au jour 7 (le meilleur moment) puis 74 % au jour 30 : après le jour 7, l'abri n'a presque plus rien à construire (Q-184).
6. **Mortalité faible.** Quelques dizaines de morts au plus en 30 jours avec un joueur prudent ; incidents environ 26 par jour de présence continue, un par jour en trois séances. Un joueur imprudent (équipes sans niveau ni trousse, renvoyées après chaque échec) perdait en revanche des centaines d'habitants dans les quêtes.
7. **La radiation ne part qu'avec un anti-rad** : la santé « pleine » d'un habitant irradié reste sous son maximum, ce qui vaut à vie pour les explorateurs. Et un habitant tombé ne peut pas être réanimé quand l'abri est plein, ce qui garde son expédition ouverte jusqu'à ce que le joueur renonce (Q-185).

## Propositions (non appliquées)

Chiffres de départ à vérifier en relançant le script ; détail dans `docs/QUESTIONS.md`.

| Question | Réglage proposé |
|---|---|
| Q-181 | cycles de production de base ×10 (générateur 300/280/260 s, cuisine et eau 320/300/280 s), consommation inchangée |
| Q-182 | plafond de population à 200 |
| Q-183 | coûts d'amélioration ×5 et piles bonus à la collecte `[2, 3, 5]` au lieu de `[5, 8, 12]` |
| Q-184 | étaler les déblocages jusqu'à 200 habitants (seuil le plus haut aujourd'hui : 50) |
| Q-185 | radiation qui baisse de 1 par heure dans un abri sans pénurie d'eau |

## Tableaux

### Profil `continuous` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 18 (15 à 77) | 202 (200 à 204) | 202 (200 à 204) | 202 (200 à 204) |
| Piles à la fin | 807 (30 à 1289) | 1293 (796 à 1770) | 65583 (48015 à 74432) | 520974 (502105 à 587663) |
| Salles à la fin | 10 (7 à 20) | 39 (38 à 43) | 39 (38 à 43) | 39 (38 à 43) |
| Morts en présence, toutes causes | 0 (0 à 5) | 4 (2 à 9) | 20 (2 à 24) | 23 (2 à 28) |
| dont explorateurs (en présence) | 0 (0 à 2) | 0 (0 à 3) | 0 (0 à 3) | 0 (0 à 3) |
| Morts au total, absences comprises | 0 (0 à 5) | 4 (2 à 9) | 20 (2 à 24) | 23 (2 à 28) |
| Incidents | 28 (18 à 34) | 74 (67 à 83) | 180 (173 à 207) | 790 (762 à 830) |
| Arrivées | 12 (9 à 71) | 198 (196 à 202) | 207 (196 à 211) | 208 (196 à 213) |
| Constructions | 8 (6 à 22) | 52 (49 à 56) | 52 (49 à 56) | 52 (49 à 56) |
| Améliorations | 14 (10 à 20) | 43 (33 à 48) | 49 (48 à 53) | 49 (48 à 53) |
| Quêtes réussies | 4 (3 à 6) | 11 (8 à 12) | 14 (9 à 24) | 68 (9 à 88) |
| Objectifs encaissés | 4 (0 à 11) | 23 (11 à 37) | 27 (11 à 55) | 27 (11 à 55) |
| Production perdue, stock plein (fois) | 10442 (9250 à 10891) | 36155 (33746 à 42033) | 89620 (82704 à 97428) | 388285 (374422 à 413869) |
| Temps sans nourriture (%) | 0 | 0 | 0 | 0 |
| Temps sans eau (%) | 0 | 0 | 0 | 0 |
| Temps sans énergie (%) | 0 | 0 | 0 | 0 |
| Construction voulue impayable (%) | 0 (0 à 3) | 22 (14 à 32) | 10 (6 à 14) | 2 (1 à 3) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 142 (85 à 204) | 144 (129 à 204) | 214 (194 à 269) | 278 (249 à 299) |
| Temps mort, présence (%) | 78 (60 à 82) | 60 (58 à 64) | 75 (72 à 76) | 84 (84 à 85) |

### Profil `sessions` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 12 (10 à 15) | 39 (31 à 64) | 200 (184 à 204) | 200 (200 à 204) |
| Piles à la fin | 1378 (755 à 1611) | 4035 (1984 à 6495) | 4935 (1460 à 8112) | 255306 (235296 à 350013) |
| Salles à la fin | 5 (5 à 6) | 14 (12 à 16) | 36 (32 à 39) | 37 (36 à 39) |
| Morts en présence, toutes causes | 0 (0 à 2) | 0 (0 à 3) | 0 (0 à 14) | 0 (0 à 14) |
| dont explorateurs (en présence) | 0 | 0 | 0 | 0 |
| Morts au total, absences comprises | 1 (1 à 3) | 6 (4 à 12) | 7 (4 à 23) | 10 (4 à 26) |
| Incidents | 1 (0 à 2) | 2 (1 à 4) | 5 (4 à 8) | 26 (21 à 32) |
| Arrivées | 8 (5 à 10) | 36 (30 à 59) | 198 (180 à 211) | 202 (194 à 214) |
| Constructions | 4 (4 à 5) | 14 (12 à 17) | 44 (38 à 52) | 46 (44 à 54) |
| Améliorations | 2 (0 à 4) | 10 (2 à 17) | 52 (42 à 65) | 66 (62 à 72) |
| Quêtes réussies | 0 (0 à 1) | 4 (3 à 5) | 12 (10 à 12) | 47 (44 à 48) |
| Objectifs encaissés | 2 (0 à 6) | 6 (2 à 9) | 15 (6 à 27) | 20 (7 à 43) |
| Production perdue, stock plein (fois) | 341 (280 à 396) | 1082 (990 à 1133) | 2736 (2410 à 3214) | 13970 (13023 à 17364) |
| Temps sans nourriture (%) | 0 (0 à 2) | 0 | 0 | 0 |
| Temps sans eau (%) | 0 | 0 | 0 | 0 |
| Temps sans énergie (%) | 0 | 0 | 0 | 0 |
| Construction voulue impayable (%) | 0 | 5 (0 à 43) | 10 (0 à 18) | 3 (0 à 5) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 19 (19 à 39) | 19 (19 à 39) | 19 (19 à 39) | 1214 (195 à 1329) |
| Temps mort, présence (%) | 44 (21 à 66) | 34 (22 à 43) | 16 (11 à 19) | 74 (66 à 79) |

### Profil `continuous` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 99 | 99 | 99 | 728 | 0 | 4 | 0 | 66 | 5 |
| 6 | 9 | 16 | 99 | 99 | 99 | 982 | 0 | 5 | 0 | 67 | 8 |
| 12 | 11 | 16 | 99 | 99 | 99 | 1012 | 2 | 5 | 0 | 66 | 10 |
| 24 | 18 | 21 | 199 | 199 | 199 | 807 | 28 | 10 | 0 | 67 | 12 |
| 48 | 194 | 194 | 749 | 746 | 747 | 433 | 84 | 36 | 4 | 71 | 4 |
| 72 | 202 | 202 | 1412 | 1410 | 1410 | 1293 | 150 | 39 | 4 | 71 | 5 |
| 168 | 202 | 202 | 1599 | 1596 | 1596 | 65583 | 170 | 39 | 20 | 72 | 6 |
| 336 | 202 | 202 | 1599 | 1597 | 1598 | 205969 | 170 | 39 | 23 | 72 | 8 |
| 504 | 202 | 202 | 1599 | 1596 | 1597 | 343377 | 170 | 39 | 23 | 72 | 8 |
| 720 | 202 | 202 | 1599 | 1598 | 1596 | 520974 | 170 | 39 | 23 | 72 | 9 |

### Profil `sessions` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 6 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 12 | 8 | 8 | 99 | 99 | 99 | 1174 | 0 | 4 | 0 | 60 | 11 |
| 24 | 12 | 14 | 99 | 99 | 99 | 1378 | 0 | 5 | 1 | 60 | 11 |
| 48 | 20 | 24 | 149 | 148 | 148 | 1910 | 20 | 10 | 4 | 62 | 12 |
| 72 | 39 | 39 | 236 | 235 | 235 | 4035 | 31 | 14 | 6 | 62 | 9 |
| 168 | 200 | 200 | 1322 | 1314 | 1314 | 4935 | 143 | 36 | 7 | 67 | 4 |
| 336 | 200 | 200 | 1697 | 1640 | 1690 | 68384 | 180 | 37 | 10 | 68 | 5 |
| 504 | 200 | 200 | 1697 | 1690 | 1690 | 151590 | 175 | 37 | 10 | 68 | 5 |
| 720 | 200 | 200 | 1697 | 1690 | 1690 | 255306 | 180 | 37 | 10 | 68 | 5 |

Dans les courbes, chaque ligne donne le dernier relevé à cette heure ou avant (une absence saute des heures).
