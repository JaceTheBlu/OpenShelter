# Équilibrage sur parties longues (R.10, R.12)

Mesures du 2027-01-01 après les réglages de R.12, pack `base`, mode normal, dix graines (1 à 10), 1, 3, 7 et 30 jours de temps de jeu. Reproduire : `./tools/balance.sh [DOSSIER]` (environ 25 min sur 4 cœurs), ou une partie : `cargo run --release -p openshelter-cli -- simulate --player sessions --days 7 --seed 1` (une ligne CSV par heure, puis les totaux).

## Méthode

Le joueur automatique (`crates/cli/src/autoplay.rs`) n'envoie que des commandes de joueur, sans règle à part. Toutes les 10 s de présence il collecte, encaisse objectifs et caisses, réanime (ou renonce), envoie du monde sur les incidents, soigne, construit ce qui manque (production jusqu'à 1,6 fois la consommation, dortoirs, entrepôts, une salle de chaque autre type utile), sinon améliore, affecte chaque adulte libre à la salle la plus utile où il est le meilleur, forme des couples, explore (3 explorateurs au plus, rappel après 4 h ou sous 60 % de santé), lance des quêtes (équipe complète du niveau conseillé, 10 niveaux de plus par échec) et équipe les plus expérimentés.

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

Les tableaux ci-dessous sont ceux d'après R.21 (les « Constats » plus haut datent de R.12).

## Tableaux

### Profil `continuous` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 30 (13 à 90) | 200 | 200 | 200 |
| Piles à la fin | 1138 (164 à 1807) | 1520 (342 à 2433) | 2634 (1036 à 4927) | 138834 (118551 à 179837) |
| Salles à la fin | 14 (5 à 31) | 61 (59 à 62) | 61 (59 à 62) | 61 (59 à 62) |
| Morts en présence, toutes causes | 2 (1 à 2) | 2 (1 à 4) | 3 (1 à 5) | 25 (18 à 31) |
| dont explorateurs (en présence) | 2 (0 à 2) | 2 (0 à 4) | 2 (0 à 4) | 2 (0 à 4) |
| Morts au total, absences comprises | 2 (1 à 2) | 2 (1 à 4) | 3 (1 à 5) | 25 (18 à 31) |
| Incidents | 22 (16 à 30) | 77 (66 à 91) | 180 (155 à 204) | 784 (742 à 816) |
| Arrivées | 24 (7 à 84) | 194 | 194 (194 à 197) | 206 (202 à 210) |
| Constructions | 14 (4 à 34) | 74 (73 à 75) | 74 (73 à 75) | 74 (73 à 75) |
| Améliorations | 4 (3 à 5) | 10 (5 à 13) | 41 (38 à 43) | 81 (80 à 82) |
| Quêtes réussies | 8 (0 à 9) | 20 (17 à 21) | 48 (40 à 52) | 135 (133 à 190) |
| Objectifs encaissés | 10 (3 à 20) | 26 (6 à 52) | 30 (6 à 52) | 30 (6 à 52) |
| Production perdue, stock plein (fois) | 1352 (1142 à 1885) | 16897 (11776 à 18171) | 54534 (49516 à 55822) | 298748 (291935 à 306237) |
| Temps sans nourriture (%) | 0 | 0 | 0 | 0 |
| Temps sans eau (%) | 0 | 0 | 0 | 0 |
| Temps sans énergie (%) | 0 | 0 | 0 | 0 |
| Construction voulue impayable (%) | 0 (0 à 1) | 27 (17 à 36) | 12 (7 à 15) | 2 (1 à 3) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 216 (113 à 439) | 216 (136 à 439) | 216 (157 à 439) | 286 (251 à 439) |
| Temps mort, présence (%) | 74 (48 à 88) | 58 (54 à 67) | 70 (68 à 75) | 82 (80 à 82) |

### Profil `sessions` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 12 (8 à 17) | 34 (32 à 50) | 144 (68 à 184) | 200 |
| Piles à la fin | 1161 (590 à 1519) | 1610 (94 à 3784) | 3808 (360 à 6010) | 8381 (1524 à 11228) |
| Salles à la fin | 5 (5 à 6) | 14 (12 à 19) | 43 (18 à 55) | 62 (59 à 66) |
| Morts en présence, toutes causes | 0 (0 à 1) | 0 (0 à 1) | 0 (0 à 1) | 0 (0 à 1) |
| dont explorateurs (en présence) | 0 | 0 | 0 | 0 |
| Morts au total, absences comprises | 1 (0 à 2) | 10 (8 à 16) | 20 (14 à 52) | 38 (15 à 108) |
| Incidents | 1 (0 à 4) | 2 (0 à 5) | 5 (2 à 12) | 24 (21 à 31) |
| Arrivées | 7 (2 à 12) | 38 (30 à 56) | 152 (113 à 191) | 230 (204 à 301) |
| Constructions | 4 (4 à 6) | 14 (13 à 20) | 50 (21 à 63) | 71 (69 à 75) |
| Améliorations | 0 | 0 | 6 (0 à 9) | 58 (44 à 64) |
| Quêtes réussies | 0 | 4 (0 à 5) | 16 (0 à 17) | 84 (48 à 86) |
| Objectifs encaissés | 3 (0 à 5) | 10 (3 à 14) | 16 (9 à 21) | 23 (13 à 33) |
| Production perdue, stock plein (fois) | 28 (24 à 31) | 137 (101 à 171) | 616 (526 à 792) | 8538 (6919 à 9960) |
| Temps sans nourriture (%) | 0 | 0 (0 à 13) | 0 (0 à 5) | 0 (0 à 1) |
| Temps sans eau (%) | 0 (0 à 5) | 0 (0 à 2) | 0 (0 à 1) | 0 |
| Temps sans énergie (%) | 0 | 0 | 0 | 0 |
| Construction voulue impayable (%) | 0 | 16 (0 à 65) | 10 (0 à 85) | 4 (0 à 47) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 19 (19 à 39) | 20 (19 à 59) | 20 (19 à 59) | 49 (39 à 79) |
| Temps mort, présence (%) | 49 (44 à 66) | 44 (20 à 57) | 18 (8 à 47) | 50 (46 à 56) |

### Profil `continuous` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 99 | 99 | 99 | 1102 | 0 | 4 | 0 | 66 | 2 |
| 6 | 8 | 14 | 99 | 98 | 98 | 1628 | 0 | 5 | 0 | 66 | 3 |
| 12 | 12 | 14 | 99 | 98 | 99 | 1736 | 1 | 5 | 0 | 66 | 4 |
| 24 | 30 | 36 | 198 | 198 | 198 | 1138 | 24 | 14 | 2 | 68 | 4 |
| 48 | 184 | 184 | 572 | 568 | 570 | 214 | 62 | 51 | 2 | 70 | 3 |
| 72 | 200 | 200 | 948 | 948 | 947 | 1520 | 102 | 61 | 2 | 70 | 5 |
| 168 | 200 | 200 | 1160 | 1159 | 1160 | 2634 | 129 | 61 | 3 | 71 | 7 |
| 336 | 200 | 200 | 1374 | 1370 | 1373 | 3709 | 148 | 61 | 4 | 70 | 9 |
| 504 | 200 | 200 | 1607 | 1610 | 1606 | 5316 | 172 | 61 | 19 | 72 | 9 |
| 720 | 200 | 200 | 1647 | 1646 | 1644 | 138834 | 175 | 61 | 25 | 72 | 11 |

### Profil `sessions` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 6 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 12 | 8 | 8 | 99 | 99 | 99 | 813 | 0 | 4 | 0 | 63 | 4 |
| 24 | 12 | 14 | 99 | 98 | 98 | 1161 | 0 | 5 | 1 | 60 | 4 |
| 48 | 20 | 23 | 148 | 146 | 147 | 637 | 20 | 8 | 4 | 64 | 4 |
| 72 | 34 | 35 | 149 | 148 | 148 | 1610 | 20 | 14 | 10 | 65 | 4 |
| 168 | 144 | 144 | 570 | 568 | 568 | 3808 | 64 | 43 | 20 | 64 | 4 |
| 336 | 200 | 200 | 1044 | 1035 | 1040 | 3385 | 114 | 62 | 36 | 69 | 8 |
| 504 | 200 | 200 | 1107 | 1102 | 1102 | 6037 | 125 | 62 | 37 | 70 | 9 |
| 720 | 200 | 200 | 1278 | 1278 | 1278 | 8381 | 139 | 62 | 38 | 70 | 10 |
