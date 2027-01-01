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

## Tableaux

### Profil `continuous` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 26 (13 à 100) | 200 | 200 | 200 |
| Piles à la fin | 1216 (246 à 2195) | 1617 (767 à 2540) | 2679 (995 à 5357) | 120520 (86939 à 153043) |
| Salles à la fin | 12 (6 à 35) | 63 (60 à 64) | 63 (61 à 65) | 63 (61 à 65) |
| Morts en présence, toutes causes | 2 (0 à 3) | 2 (0 à 5) | 2 (0 à 5) | 16 (9 à 21) |
| dont explorateurs (en présence) | 2 (0 à 3) | 2 (0 à 5) | 2 (0 à 5) | 2 (0 à 5) |
| Morts au total, absences comprises | 2 (0 à 3) | 2 (0 à 5) | 2 (0 à 5) | 16 (9 à 21) |
| Incidents | 22 (17 à 30) | 72 (65 à 87) | 183 (158 à 199) | 795 (729 à 840) |
| Arrivées | 20 (7 à 94) | 194 (194 à 195) | 194 (194 à 195) | 206 (199 à 208) |
| Constructions | 12 (6 à 37) | 76 (71 à 79) | 76 (72 à 79) | 76 (72 à 79) |
| Améliorations | 3 (3 à 5) | 6 (5 à 9) | 38 (37 à 42) | 82 (82 à 84) |
| Quêtes réussies | 3 (0 à 3) | 9 (7 à 9) | 20 (18 à 21) | 66 (63 à 87) |
| Objectifs encaissés | 9 (2 à 15) | 20 (12 à 38) | 20 (12 à 48) | 20 (12 à 48) |
| Production perdue, stock plein (fois) | 1344 (1142 à 1853) | 16188 (12071 à 18838) | 55132 (50728 à 57716) | 302973 (291911 à 318609) |
| Temps sans nourriture (%) | 0 | 0 | 0 | 0 |
| Temps sans eau (%) | 0 | 0 | 0 | 0 |
| Temps sans énergie (%) | 0 | 0 | 0 | 0 |
| Construction voulue impayable (%) | 0 (0 à 5) | 34 (23 à 40) | 14 (10 à 17) | 3 (2 à 4) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 216 (113 à 439) | 216 (127 à 439) | 216 (172 à 439) | 279 (237 à 439) |
| Temps mort, présence (%) | 77 (47 à 88) | 59 (56 à 63) | 72 (68 à 74) | 82 (81 à 84) |

### Profil `sessions` : fin de partie

| Mesure | 1 j | 3 j | 7 j | 30 j |
|---|---|---|---|---|
| Population à la fin | 12 (8 à 17) | 36 (29 à 56) | 133 (112 à 184) | 200 |
| Piles à la fin | 1161 (590 à 1519) | 982 (124 à 2874) | 4038 (579 à 5402) | 8904 (2983 à 11176) |
| Salles à la fin | 5 (5 à 6) | 14 (12 à 23) | 42 (35 à 58) | 61 (60 à 65) |
| Morts en présence, toutes causes | 0 (0 à 1) | 0 (0 à 1) | 0 (0 à 1) | 0 (0 à 1) |
| dont explorateurs (en présence) | 0 | 0 | 0 | 0 |
| Morts au total, absences comprises | 1 (0 à 2) | 10 (7 à 16) | 22 (15 à 29) | 30 (20 à 48) |
| Incidents | 1 (0 à 4) | 2 (0 à 4) | 7 (3 à 7) | 28 (20 à 34) |
| Arrivées | 7 (2 à 12) | 42 (28 à 57) | 154 (126 à 197) | 221 (210 à 238) |
| Constructions | 4 (4 à 6) | 15 (13 à 22) | 48 (39 à 65) | 72 (69 à 73) |
| Améliorations | 0 | 0 | 6 (3 à 6) | 57 (55 à 60) |
| Quêtes réussies | 0 | 3 (0 à 4) | 9 (5 à 10) | 45 (41 à 46) |
| Objectifs encaissés | 3 (0 à 5) | 10 (3 à 16) | 20 (13 à 29) | 28 (13 à 44) |
| Production perdue, stock plein (fois) | 28 (24 à 31) | 126 (107 à 163) | 606 (492 à 810) | 8450 (7466 à 9584) |
| Temps sans nourriture (%) | 0 | 0 (0 à 1) | 0 | 0 |
| Temps sans eau (%) | 0 (0 à 5) | 0 (0 à 1) | 0 | 0 |
| Temps sans énergie (%) | 0 | 0 | 0 | 0 |
| Construction voulue impayable (%) | 0 | 24 (0 à 65) | 18 (0 à 47) | 5 (0 à 10) |
| Construction voulue sans place (%) | 0 | 0 | 0 | 0 |
| Plus long temps sans nouveauté (min) | 19 (19 à 39) | 20 (19 à 59) | 22 (19 à 59) | 58 (39 à 79) |
| Temps mort, présence (%) | 49 (44 à 66) | 36 (20 à 57) | 18 (9 à 29) | 51 (47 à 56) |

### Profil `continuous` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 99 | 99 | 99 | 1102 | 0 | 4 | 0 | 66 | 2 |
| 6 | 8 | 14 | 99 | 98 | 99 | 1706 | 0 | 5 | 0 | 66 | 3 |
| 12 | 12 | 14 | 99 | 98 | 99 | 1695 | 0 | 5 | 0 | 66 | 4 |
| 24 | 26 | 32 | 173 | 174 | 174 | 1216 | 22 | 12 | 2 | 67 | 4 |
| 48 | 176 | 176 | 522 | 520 | 522 | 340 | 58 | 52 | 2 | 70 | 4 |
| 72 | 200 | 200 | 998 | 990 | 997 | 1617 | 106 | 63 | 2 | 70 | 5 |
| 168 | 200 | 200 | 1244 | 1243 | 1244 | 2679 | 139 | 63 | 2 | 71 | 7 |
| 336 | 200 | 200 | 1458 | 1453 | 1458 | 2874 | 157 | 63 | 2 | 71 | 9 |
| 504 | 200 | 200 | 1622 | 1622 | 1622 | 6526 | 176 | 63 | 2 | 72 | 11 |
| 720 | 200 | 200 | 1796 | 1793 | 1797 | 120520 | 190 | 63 | 16 | 72 | 11 |

### Profil `sessions` : courbes sur 30 jours (médiane des graines)

| Heure | Population | Places | Énergie | Eau | Nourriture | Piles | Trousses | Salles | Morts | Moral | Niveau moyen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 6 | 6 | 8 | 50 | 50 | 50 | 1000 | 0 | 1 | 0 | 50 | 1 |
| 12 | 8 | 8 | 99 | 99 | 99 | 813 | 0 | 4 | 0 | 63 | 4 |
| 24 | 12 | 14 | 99 | 98 | 98 | 1161 | 0 | 5 | 1 | 60 | 4 |
| 48 | 24 | 26 | 148 | 146 | 147 | 722 | 20 | 10 | 4 | 64 | 4 |
| 72 | 36 | 38 | 196 | 196 | 196 | 982 | 25 | 14 | 10 | 65 | 4 |
| 168 | 133 | 133 | 546 | 542 | 542 | 4038 | 60 | 42 | 22 | 68 | 6 |
| 336 | 200 | 200 | 994 | 990 | 990 | 4344 | 110 | 61 | 27 | 70 | 8 |
| 504 | 200 | 200 | 1096 | 1090 | 1090 | 5586 | 124 | 61 | 30 | 71 | 10 |
| 720 | 200 | 200 | 1244 | 1240 | 1240 | 8904 | 136 | 61 | 30 | 71 | 11 |
