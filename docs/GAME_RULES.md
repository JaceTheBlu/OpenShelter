# Règles de jeu

Ce document décrit **les règles et les formules d'OpenShelter**. Les valeurs sont les nôtres : elles visent un ressenti comparable à Fallout Shelter, sans copier ses chiffres. Les valeurs numériques de contenu (coûts, productions…) vivent dans les packs ; ce document donne les **formules** et les **valeurs du pack `base`** de départ.

Statut des sections :
- **SPÉCIFIÉ** : implémentable tel quel.
- **À SPÉCIFIER** : ne pas implémenter. Un humain ou un modèle de conception doit d'abord compléter la section. Les questions vont dans `docs/QUESTIONS.md`.

Toutes les quantités sont en milli-unités et les durées en millisecondes dans le code. Ce document parle en unités et en secondes pour la lisibilité.

---

## 0. Arithmétique entière — SPÉCIFIÉ

La simulation (Rust, `crates/core`) n'utilise **aucun nombre à virgule flottante**. Les formules de ce document sont écrites avec des décimaux pour la lisibilité ; elles sont implémentées ainsi :

- **Quantités** : `Milli` (1 unité = 1 000). **Durées** : `Ms`. **Probabilités, facteurs et pourcentages** : `Bp`, points de base (1,0 = 10 000 ; 0,15 = 1 500).
- Les valeurs décimales des packs sont converties à la lecture, à partir du texte JSON (jamais via un flottant).
- Un produit de facteurs se calcule de gauche à droite, en `i64`, avec une division par 10 000 après chaque multiplication par un `Bp`.
- **Arrondi par défaut : vers le bas** (division entière sur des valeurs positives). Exceptions, à appliquer telles quelles :
  - durées de cycle : arrondi **vers le haut** à la milliseconde, minimum 1 000 ms ;
  - dégâts et soins par pas : calculés en milli-points de vie, sans arrondi intermédiaire.
- Les bornes (`clamp`) s'appliquent après l'arrondi.
- Un tirage « chance p » est `rng.roll_bp(p)` : vrai si `range(0, 10 000) < p`.
- Chaque implémentation de formule a un test dont la valeur attendue est calculée à la main, en entiers, dans un commentaire.

---

## 1. L'abri et la grille — SPÉCIFIÉ

### 1.1 Grille
- La grille fait **27 colonnes** (0 à 26) et **24 étages** (0 à 23, 0 en haut).
- Une **cellule** fait 1 colonne sur 1 étage.
- Le **sas d'entrée** occupe les colonnes 0 à 2 de l'étage 0. Il est présent au début et ne peut pas être détruit.
- Un **monte-charge** occupe 1 colonne. Un monte-charge est placé automatiquement en colonne 3 de l'étage 0 au début.
- Une **salle** occupe 3 colonnes par module. Une salle peut avoir 1, 2 ou 3 modules (largeur 3, 6 ou 9 cellules).

### 1.2 Placement
Une salle (1 module) ou un monte-charge peut être placé si :
1. toutes ses cellules sont libres et dans la grille ;
2. elle est adjacente horizontalement à une salle, au sas ou à un monte-charge existant sur le même étage, **ou** (monte-charge uniquement) directement sous ou sur un monte-charge existant ;
3. le joueur a assez de monnaie (coût : § 1.4) ;
4. le type de salle est débloqué (§ 7) ;
5. pour un monte-charge à un nouvel étage : l'étage du dessus contient un monte-charge à la même colonne.

Le creusement est gratuit et instantané (parité).

### 1.3 Fusion
- Deux salles **du même type**, **du même niveau**, adjacentes sur le même étage, fusionnent automatiquement si la largeur totale ne dépasse pas 3 modules.
- Une salle de 1 module construite à côté d'une salle de 2 modules du même type et du même niveau donne une salle de 3 modules.
- La salle fusionnée garde les résidents des deux salles (dans la limite de sa capacité) et le niveau commun.
- Les salles de niveaux différents ne fusionnent pas. Quand une amélioration les met au même niveau, elles fusionnent immédiatement.
- Certaines salles ne fusionnent pas (`mergeable: false` dans les données : sas, bureau, radio…).

### 1.4 Coûts
- Coût de construction d'une salle de type T :
  `cost = build_cost_base(T) + build_cost_step(T) × nombre_de_salles_T_existantes`
  (une salle fusionnée de 3 modules compte pour 3).
- Coût d'un monte-charge : `elevator_cost` (valeur dans `pack.json` → `rules`).
- Coût d'amélioration : `upgrade_cost(T, niveau_cible) × modules`.
- Destruction : rembourse `refund_percent` (pack) du coût de construction **actuel** du module, arrondi à l'entier inférieur. Impossible si la salle contient des résidents ou un incident, ou si elle est la seule à relier une autre salle au reste de l'abri.

### 1.5 Niveaux
Chaque salle a **3 niveaux**. Le niveau multiplie sa production, sa capacité de stockage ou son effet selon les tableaux de la définition de la salle (`by_level`).

---

## 2. Ressources — SPÉCIFIÉ

### 2.1 Ressources du pack `base`

| Identifiant | Nom provisoire (FR) | Rôle |
|---|---|---|
| `base:power` | Énergie | Fait fonctionner les salles |
| `base:water` | Eau | Évite l'irradiation des résidents |
| `base:food` | Nourriture | Évite la perte de santé des résidents |
| `base:cells` | Piles (monnaie) | Construire, améliorer, réanimer |
| `base:medkit` | Trousse de soin | Soigne (phase 2) |
| `base:antirad` | Anti-rad | Retire la radiation (phase 2) |
| `base:accelerator` | Accélérateur | Termine instantanément une attente (phase 4) |
| `base:scrap` | Ferraille | Artisanat (phase 3) |

Énergie, eau, nourriture et piles sont présentes dès la phase 1.

### 2.2 Stockage
- Chaque ressource a une capacité de base (`base_capacity`) et des bonus apportés par certaines salles (`storage_bonus.by_level`).
- Les piles n'ont pas de plafond (`base_capacity: null`).
- Au-delà du plafond, la production est perdue (événement `storage_full`).

### 2.3 Consommation (par heure de jeu, répartie à chaque pas)
- Nourriture : `food_per_resident_per_hour` × nombre de résidents présents dans l'abri.
- Eau : `water_per_resident_per_hour` × nombre de résidents présents.
- Énergie : somme des `power_per_hour.by_level` des salles actives.

### 2.4 Pénuries
- **Énergie à 0** : les salles sont désactivées une par une, dans l'ordre décroissant de leur distance au générateur le plus proche (distance = nombre de cellules en chemin dans l'abri), jusqu'à ce que la consommation soit inférieure ou égale à la production. Les salles qui produisent de l'énergie ne sont jamais désactivées (R.10, Q-180) : leur cycle ne finirait jamais et l'énergie ne reviendrait plus (une telle salle désactivée par une version antérieure est réactivée). Une salle désactivée ne produit plus et ne consomme plus. Elles se réactivent dans l'ordre inverse quand le stock remonte au-dessus de 5 % de la capacité.
- **Nourriture à 0** : chaque résident perd `starvation_damage_per_hour` points de santé.
- **Eau à 0** : chaque résident gagne `dehydration_rad_per_hour` points de radiation.

---

## 3. Résidents — SPÉCIFIÉ (phase 1), À SPÉCIFIER (rareté détaillée)

### 3.1 Aptitudes
Sept aptitudes, valeur de base 1 à 10, bonus d'équipement jusqu'à +5 (valeur effective maximale 15).

| Identifiant | Nom provisoire | Utilisée par |
|---|---|---|
| `base:vigor` | Vigueur | Générateur, combat au corps à corps (phase 3) |
| `base:acuity` | Acuité | Station d'eau, exploration (trouvailles) |
| `base:stamina` | Endurance | Santé gagnée par niveau, résistance aux radiations, exploration |
| `base:charm` | Charme | Radio, formation des couples |
| `base:knowledge` | Savoir | Infirmerie, laboratoire |
| `base:dexterity` | Dextérité | Cuisine, rapidité en combat |
| `base:fortune` | Fortune | Réussite des accélérations de production, piles bonus, butin |

### 3.2 Génération d'un résident (phase 1)
- Prénom et nom tirés dans `names.json`, sexe tiré à 50/50 (utilisé pour les couples en phase 2).
- Niveau 1.
- Aptitudes : chacune tirée entre 1 et 3 (résident commun). Rareté détaillée : phase 2.
- Moral initial : 50.
- Santé : maximum de départ `base_max_health` (pack).

### 3.3 Affectation
- Un résident est affecté à au plus une salle.
- Capacité d'une salle : `residents_per_module × modules`.
- Un résident non affecté se trouve dans le sas et ne produit rien.
- **Plafond de population** (`rules.max_population`, facultatif ; pack `base` : 200, R.12) : les places (`starting_population_capacity` plus les dortoirs) ne le dépassent jamais. Au plafond, comme dans un abri plein : la radio reste prête, aucun errant ne frappe, aucun couple ne commence de grossesse, une naissance attend, un résident tiré d'une caisse ou d'une table de butin devient des piles (§ 12.3). La réanimation est refusée avec `population_limit` au lieu de `population_full` : construire un dortoir n'y change rien. Une sauvegarde qui dépasse le plafond garde ses résidents.
- **Échange** (commande `SwapResident`, glisser-déposer sur une salle pleine) : un résident R envoyé dans une salle S pleine prend la place du résident E de S le moins compatible, et E prend la place d'origine de R.
  - S est pleine quand elle n'a pas de place libre pour R et pas d'incident en cours (pendant un incident, l'affectation au-delà de la capacité suffit, § 6.2).
  - E est le résident de S qui a la plus faible valeur effective de l'aptitude principale de S ; à égalité, ou si S n'a pas d'aptitude principale, le plus petit identifiant (l'ordre d'affectation n'est pas gardé dans l'état : voir Q-050).
  - E va dans la salle d'origine de R si R en avait une et si elle a une place pour E une fois R parti (ou un incident en cours) ; sinon E est désaffecté (sas).
  - Refus (rien n'est modifié) : R déjà dans S (`same_room`) ; S a une place libre pour R ou un incident en cours (`room_not_full`, une affectation simple suffit) ; S n'a toujours pas de place pour R une fois E parti, ou n'a aucun résident (`room_full`).
  - L'échange est atomique : tout est vérifié avant la moindre modification ; il produit l'événement `residents_swapped`.

### 3.4 Moral (0 à 100)
Le moral tend vers une **valeur cible** à raison de 1 point par minute de jeu.

```
cible = 50
      + 20 si le résident travaille dans une salle dont l'aptitude principale est sa meilleure aptitude (ex aequo compris)
      + 10 s'il est affecté à une salle (quelle qu'elle soit)
      − 20 si une pénurie de nourriture ou d'eau est en cours
      − 10 si un incident est en cours dans l'abri
      + bonus de radio (phase 2)
      + 10 s'il est en couple (phase 2)
bornée entre 0 et 100
```

Effet : `facteur_moral = 0.5 + moral / 200` (de 0,5 à 1,0), utilisé dans la production.

### 3.5 Santé et radiation
- `max_health = base_max_health + somme des gains par niveau` (phase 2 pour les niveaux).
- La radiation (0 à `max_health`) réduit la santé maximale effective : `max_health_effective = max_health − radiation`.
- Santé à 0 : le résident meurt. En phase 1, il disparaît (événement `resident_died`). La réanimation arrive en phase 2.
- Régénération : un résident affecté à une salle sans incident récupère `regen_per_hour` points par heure.

---

## 4. Production — SPÉCIFIÉ

### 4.1 Cycle
Une salle de production produit par **cycles**. À la fin d'un cycle, elle passe à l'état `READY` et attend la collecte.

```
somme_aptitude = Σ aptitude principale effective des résidents présents dans la salle
moral_moyen     = moyenne des facteurs de moral des résidents présents

cycle_ms = base_cycle_ms × 100 / (100 + somme_aptitude × aptitude_weight × moral_moyen)
```

- `base_cycle_ms` et `aptitude_weight` viennent de la définition de la salle (par niveau pour `base_cycle_ms`).
- Sans résident : pas de production.
- Salle désactivée (pénurie d'énergie) : le cycle est en pause.
- `cycle_ms` est recalculé à chaque changement de résidents ; la progression déjà faite est conservée en proportion.

### 4.2 Quantité produite
```
output = output_by_level[niveau] × modules
```

### 4.3 Collecte
- Commande `CollectCommand(room_id)` : ajoute la production au stock (plafonné), remet la salle en production.
- À chaque collecte, chance de recevoir des piles bonus : `fortune_moyenne × 1 %` de chance de gagner `bonus_cells_by_level[niveau]` piles.
- Chaque résident présent gagne `xp_per_collect` points d'expérience (utilisés en phase 2).
- En progression hors ligne, la collecte est automatique.

### 4.4 Accélération (« rush »)
Commande `RushCommand(room_id)` : disponible si la salle est en production (pas `READY`, pas d'incident).

```
chaleur          = nombre d'accélérations de cette salle dans les 10 dernières minutes de jeu
fortune_moyenne  = moyenne de l'aptitude fortune effective des résidents présents
risque_echec     = rush_base_fail + chaleur × rush_heat_fail − fortune_moyenne × rush_fortune_reduction
risque_echec     = borné entre 0,05 et 0,95
```

Valeurs du pack `base` : `rush_base_fail = 0,40`, `rush_heat_fail = 0,12`, `rush_fortune_reduction = 0,02`.

- **Réussite** : le cycle se termine immédiatement (`READY`), les résidents gagnent `xp_per_rush`, le joueur gagne `rush_success_cells × niveau` piles.
- **Échec** : un incident démarre dans la salle (§ 6), tiré dans la table `rush_incidents` de la salle.
- Le risque affiché au joueur est `risque_echec` arrondi au pourcent.

---

## 5. Salles du pack `base` — SPÉCIFIÉ pour la phase 1

Valeurs de départ, à équilibrer par playtest. Coûts en piles.

| Identifiant | Rôle | Aptitude | Déblocage (pop.) | Coût base / pas | Production par niveau (×module) | Cycle de base (s) par niveau | Capacité |
|---|---|---|---|---|---|---|---|
| `base:entrance` | Sas, défense | — | départ | — | — | — | 2 |
| `base:dormitory` | Logement : +capacité de population | charm | 0 | 100 / 25 | pop +6 / +8 / +10 | — | 2 par module |
| `base:generator` | Énergie | vigor | 0 | 100 / 25 | 10 / 13 / 16 | 300 / 280 / 260 | 2 par module |
| `base:water_plant` | Eau | acuity | 0 | 100 / 25 | 9 / 12 / 15 | 320 / 300 / 280 | 2 par module |
| `base:kitchen` | Nourriture | dexterity | 0 | 100 / 25 | 9 / 12 / 15 | 320 / 300 / 280 | 2 par module |
| `base:storage` | +capacité de stockage | — | 9 | 250 / 50 | stock +50 / +75 / +100 par ressource | — | 2 par module |

Coûts d'amélioration (par module) : niveau 2 = 2 000, niveau 3 = 6 000, pour les salles ci-dessus (le sas : 2 500 / 7 500, § 12.7).
Énergie consommée par heure et par module : 3 / 4 / 5 pour les salles de production, 2 / 2 / 3 pour les autres, 0 pour le sas.
`aptitude_weight` = 10 pour les salles de production.

Population de départ : 6 résidents. Capacité de population de départ (sans dortoir) : 8.

Paramètres généraux du pack `base` (`pack.json` → `rules`) :

| Paramètre | Valeur |
|---|---|
| `starting_cells` | 1 000 |
| `starting_stock` | énergie 50, eau 50, nourriture 50 |
| `base_capacity` | énergie 100, eau 100, nourriture 100 |
| `food_per_resident_per_hour` | 3 |
| `water_per_resident_per_hour` | 3 |
| `starvation_damage_per_hour` | 5 |
| `dehydration_rad_per_hour` | 5 |
| `base_max_health` | 100 |
| `regen_per_hour` | 10 |
| `elevator_cost` | 50 |
| `refund_percent` | 50 |
| `max_offline_hours` | 24 |
| `max_population` | 200 |
| `xp_per_collect` | 10 |
| `xp_per_rush` | 25 |
| `rush_success_cells` | 20 |

Les salles des phases suivantes (infirmerie, laboratoire, radio, entraînement, ateliers, bureau…) sont listées dans `docs/PARITY.md` et seront spécifiées ici avant leur phase.

---

### 5.x Compléments du pack `base` (réponse à Q-006)
- **Incidents aléatoires** (poids) : générateur, station d'eau et cuisine : incendie 2, rats 2 (générateur : incendie 3, rats 1) ; dortoir et entrepôt : rats 3, incendie 1 ; sas : aucun (il ne reçoit que les pillards).
- **Incidents d'accélération** (poids) : générateur : incendie 1 ; station d'eau et cuisine : incendie 1, rats 1. Les salles sans production ne s'accélèrent pas.
- **Piles bonus à la collecte** (`bonus_cells`) : `[2, 3, 5]` pour les trois salles de production de base.
- **Expérience** (`xp_reward`) : incendie 20, rats 15, pillards 30.
- **Sas** : non améliorable en phase 1 (les améliorations de la porte arrivent en phase 5). `UpgradeRoom` sur une salle de catégorie `entrance` est refusé avec `not_upgradable` ; son `upgrade_cost` est ignoré.
- **Vol des pillards** : la valeur qui fait foi est `steal_per_second` de l'incident. `rules.raid_steal_per_second` est supprimé du format (à faire en T1.13).
- **Sons d'incident** : facultatifs, aucun en phase 1.

## 6. Incidents — SPÉCIFIÉ (feu, nuisibles, pillards), À SPÉCIFIER (autres)

### 6.1 Déclenchement
- Échec d'une accélération (§ 4.4).
- **Aléatoire** : toutes les `incident_check_interval` (10 minutes de jeu), avec une probabilité `incident_chance` (pack `base` : 0,15), un incident démarre dans une salle tirée au hasard parmi les salles occupées. Le type est tiré dans la table `random_incidents` de la salle, filtrée par `min_population`.
- **Pillards** : toutes les `raid_check_interval` (30 minutes de jeu), probabilité `raid_chance` (pack `base` : 0,10) si la population ≥ `raid_min_population` (pack `base` : 12). Les pillards apparaissent au sas.
- Pas d'incident aléatoire pendant les 10 premières minutes de jeu, ni pendant la progression hors ligne.
- Au plus un incident aléatoire actif à la fois (les échecs d'accélération peuvent s'ajouter).

### 6.2 Fonctionnement générique
Chaque incident a, dans sa définition :
- `health` : points de vie de l'incident, multipliés par le nombre de modules de la salle ;
- `damage_per_second` : dégâts infligés à chaque résident de la salle ;
- `resolve_aptitude` : l'aptitude qui augmente les dégâts que les résidents infligent à l'incident ;
- `spread_after_seconds` : si l'incident n'est pas résolu au bout de ce délai, il s'étend aux salles adjacentes (même étage, ou par monte-charge pour les pillards) ;
- `blocks_production` : la salle est en pause pendant l'incident.

Dégâts infligés par chaque résident présent, par seconde :
```
dps_resident = 1 + aptitude_resolve_effective × 0.1 + dégâts_arme (phase 3, 0 en phase 1)
```
Quand la santé de l'incident atteint 0 : incident résolu, chaque résident présent gagne `xp_reward`, événement `incident_resolved`.

Les résidents d'autres salles peuvent être déplacés par le joueur dans la salle touchée (affectation temporaire autorisée au-delà de la capacité pendant un incident).

### 6.3 Incidents du pack `base`

| Identifiant | Nom provisoire | Santé | Dégâts/s | Aptitude | Extension (s) | Population min. |
|---|---|---|---|---|---|---|
| `base:fire` | Incendie | 60 | 2 | stamina | 20 | 0 |
| `base:rats` | Rats | 80 | 1,5 | vigor | 25 | 0 |
| `base:raiders` | Pillards | 150 | 3 | dexterity | (se déplacent) | 12 |

Pillards : ils attaquent d'abord la porte du sas (santé de la porte : `door_health`, pack `base` : 300). Une fois la porte détruite, ils entrent dans la salle la plus proche, combattent, puis passent à la salle adjacente suivante toutes les 15 s si personne ne les arrête. Chaque seconde dans une salle de production, ils retirent `steal_per_second` de l'incident (pack `base` : 2 piles ; voir § 5.x).

---

## 7. Déblocages — SPÉCIFIÉ

- Chaque type de salle a un seuil `unlock_population`.
- Le seuil est comparé à la population **maximale atteinte** (pas la population actuelle) : un déblocage est définitif.
- Événement `room_unlocked` au franchissement.

---

## 8. Progression hors ligne — SPÉCIFIÉ

- Durée prise en compte : temps réel écoulé depuis la dernière sauvegarde, plafonné à `max_offline_hours`.
- Mode grossier : pas de 60 s, collectes automatiques, pas d'incident, pas de pillards, pas d'accélération.
- Rapport affiché au retour : ressources produites et consommées par type, résidents morts, explorateurs revenus (phase 4).

---

## 9. Phase 2 — Vie de l'abri — SPÉCIFIÉ

Cette section complète § 3 (résidents) et § 6.2 (combat) pour la phase 2 : expérience et niveaux, rareté, entraînement, couples et enfants, radio, résidents errants, soins, réanimation, expulsion. Les valeurs du pack `base` sont au § 9.12 ; le format des données dans `docs/DATA_FORMAT.md` § 12.

### 9.0 Règles communes des phases 2 à 5

- **Mécaniques facultatives.** Chaque mécanique des phases 2 à 5 lit ses paramètres dans un sous-objet de `rules` (`rules.progression`, `rules.family`…), dans un fichier de pack facultatif ou dans un champ facultatif d'une définition. Sous-objet, fichier ou champ absent : la mécanique est **désactivée**, avec le comportement de la phase précédente indiqué dans chaque section. Un pack de la phase 1 reste donc valide et se joue comme avant (`schema_version` inchangée, `DATA_FORMAT.md` § 9).
- **Contrôles périodiques.** Un contrôle « toutes les P » a lieu à chaque instant multiple de P depuis le début de la partie. Un pas de durée `step` qui se termine à `now` franchit `now / P − (now − step) / P` instants (divisions entières) ; le contrôle est fait autant de fois, dans l'ordre (fonction commune `systems::periods_crossed(now, step, period) -> u64`). Hors ligne (pas de 60 s), le nombre de contrôles est donc le même qu'en jeu, mais ils ont lieu à la fin du pas grossier.
- **Échéances.** Un délai (grossesse, enfance, retour…) est gardé comme un instant d'échéance (`Ms`). Il est atteint au premier pas tel que `now ≥ échéance` ; hors ligne, à la fin du pas grossier qui le contient.
- **Population.** `population` = résidents vivants de `GameState::residents` : dans l'abri, dehors (phase 4), enfants compris ; les résidents tombés (§ 9.8) n'en font pas partie. `occupation = population + grossesses en cours`. Une **arrivée** (naissance, radio, errant, caisse) n'est possible que si `population < population_capacity` ; une **nouvelle grossesse**, que si `occupation < population_capacity`. La population maximale atteinte (§ 7) suit `population` après chaque arrivée.
- **Présents dans l'abri** : résidents vivants qui ne sont ni en exploration ni en quête (phase 4). Eux seuls consomment (§ 2.3), ont un moral qui évolue (§ 3.4), régénèrent et combattent les incidents.
- **Adulte** : résident dont l'étape est `adult` (§ 9.4). Les enfants ne travaillent pas, ne s'entraînent pas, ne combattent pas, ne sortent pas.
- **Expérience.** Tout gain d'expérience passe par une seule fonction, `progression::grant_xp` (§ 9.1).
- **Arrivée d'un résident** : fonction commune `resident_factory::arrive(source, rarity)` : vérifie la place (sinon rien), crée le résident (§ 9.2), non affecté (`room: None`, dans le sas), met à jour la population maximale atteinte, événement `ResidentArrived { resident, source }` (`source` : `birth`, `radio`, `wanderer`, `crate`).

### 9.1 Expérience et niveaux

- Niveau de 1 à `max_level` (pack `base` : 50). `Resident::xp` est l'**expérience totale** gagnée depuis l'arrivée (comme en phase 1, entier saturant).
- Expérience nécessaire pour passer du niveau `n` au niveau `n + 1` :
  ```
  xp_requise(n) = xp_level_base + xp_level_step × (n − 1) + xp_level_square × (n − 1)²
  seuil(n)      = Σ xp_requise(k) pour k de 1 à n − 1      (expérience totale du niveau n ; seuil(1) = 0)
  ```
  Pack `base` (`100`, `60`, `6`) : `seuil(2) = 100`, `seuil(3) = 266`, `seuil(10) = 900 + 60 × 36 + 6 × 204 = 4 284`, `seuil(50) = 4 900 + 60 × 1 176 + 6 × 38 024 = 303 604`.
- `grant_xp(résident, montant)` : sans effet pour un enfant ou au niveau maximal. Sinon `xp += montant`, puis **tant que** `niveau < max_level` et `xp ≥ seuil(niveau + 1)` : `niveau += 1`, gain de santé (ci-dessous), événement `ResidentLeveledUp { resident, level }`. Un gain peut faire passer plusieurs niveaux. Au niveau maximal, `xp` n'augmente plus.
- Sources d'expérience (montants inchangés) : collecte (`xp_per_collect`, § 4.3), accélération réussie (`xp_per_rush`, § 4.4), incident résolu (`xp_reward`, § 6.2) ; fabrication (§ 10.5), exploration et quêtes (§ 11) ensuite. Une collecte automatique hors ligne passe aussi par `grant_xp` (au lieu de l'ajout direct de T1.16, à la fin du rattrapage).
- Le passage de niveau n'est vérifié qu'au moment d'un gain : un résident d'une sauvegarde de phase 1 qui a déjà assez d'expérience monte de niveau à son prochain gain.
- Le niveau ne change ni la production ni le combat ; il donne de la santé et fixe le coût de réanimation (§ 9.8).

**Santé par niveau** (P-102). À chaque niveau gagné :
```
gain_sante = health_per_level_base + endurance_effective × health_per_level_per_aptitude      (milli-points)
health_gained += gain_sante
sante = sante_max_effective                                                               (le résident est soigné)
```
- `endurance_effective` est l'aptitude effective `rules.progression.health_aptitude` (`stamina` dans `base`) **au moment** du passage de niveau (équipement compris à partir de la phase 3) : s'entraîner avant de monter de niveau rapporte plus.
- `sante_max = base_max_health + health_gained` (champ `Resident::health_gained`, 0 au départ) ; `sante_max_effective = sante_max − radiation`. Cette valeur remplace `base_max_health` partout en phase 1 : plafond de la radiation (§ 2.4, la radiation est bornée à `sante_max`), borne de la santé (§ 3.5), requête `resident_max_health`.
- Pack `base` : `2 + endurance × 0,5` par niveau. Endurance 3 : 3,5 par niveau ; un résident d'endurance 15 au niveau 50 a `100 + 49 × 9,5 = 565,5` points.
- `rules.progression` absent : pas de niveau (le niveau reste 1), l'expérience s'accumule comme en phase 1, `health_gained` reste 0.

### 9.2 Rareté (P-103)

- Les raretés sont définies par le fichier `rarities.json` (`DATA_FORMAT.md` § 12.1). Chacune a un `rank` (0 = la plus commune, entier unique) et une plage d'aptitudes `aptitude_range: [min, max]`, bornée par `base_min` et `base_max` de `aptitudes.json`. Le fichier désigne la rareté par défaut (`default`).
- Génération (§ 3.2 complété) : la rareté est fixée par la source de l'arrivée. Quand elle est tirée, le tirage (`pick_weighted` sur les poids de la source, raretés dans l'ordre croissant de `rank`) a lieu **avant** les tirages de § 3.2 (sexe, prénom, nom, aptitudes). Chaque aptitude est ensuite tirée uniformément dans la plage de la rareté (au lieu de 1 à 3).
- Sources et poids :
  - population de départ (`new_game`) : rareté par défaut, **sans tirage** (la suite des tirages d'une nouvelle partie est inchangée par rapport à la phase 1) ;
  - radio : `rules.recruitment.radio_rarity` ; errants : `rules.recruitment.wanderer_rarity` ;
  - naissance : `child_weights` de la rareté de plus haut rang des deux parents (§ 9.4) ;
  - caisses et butin : rareté fixée par l'entrée de la table (phases 4 et 5).
- `Resident::rarity` garde l'identifiant ; `None` (résidents d'une sauvegarde de phase 1) vaut la rareté par défaut.
- La rareté n'a pas d'autre effet : elle se voit à l'affichage (nom, couleur `color` de la définition) et compte pour les naissances.
- `rarities.json` absent : tous les résidents sont de rareté `None` et les aptitudes sont tirées entre 1 et 3, comme en phase 1.

### 9.3 Entraînement (P-104)

- Une salle d'entraînement a le champ `training` (`DATA_FORMAT.md` § 12.2) et une aptitude principale (`aptitude`). Catégorie conseillée : `training`.
- À chaque pas (système `training`), pour chaque résident adulte présent dans une salle d'entraînement **active** (alimentée, sans incident qui bloque la production) et dont l'aptitude de base `v` est inférieure à `base_max` :
  ```
  duree_point = seconds_per_point[niveau_salle] × v × 10 000 / facteur_moral      (ms, arrondi vers le haut)
  training_elapsed += step
  si training_elapsed ≥ duree_point : v += 1 ; training_elapsed −= duree_point ; événement AptitudeTrained { resident, aptitude, value }
  ```
  `facteur_moral` est celui de § 3.4 (5 000 à 10 000 `Bp`). La durée est recalculée à chaque pas (moral, niveau de la salle) ; l'avance déjà faite est gardée telle quelle. Un seul point au plus par pas.
- Pack `base`, niveau 1, moral 100 : de 1 à 2 en 10 min, de 9 à 10 en 90 min ; de 1 à 10 en `600 × 45 = 27 000 s` (7 h 30).
- À `base_max`, `training_elapsed` reste à 0 et le résident ne progresse plus (il reste dans la salle). Seule l'aptitude de base progresse ; les bonus d'équipement (phase 3) s'y ajoutent.
- `training_elapsed` est remis à 0 dès que le résident quitte la salle (affectation, sortie, mort). Une amélioration ou une fusion de la salle le garde.
- Un résident en entraînement ne produit rien. Le bonus de moral « meilleure aptitude » (§ 3.4) s'applique avec l'aptitude de la salle. L'entraînement ne donne pas d'expérience.
- L'entraînement avance hors ligne.

### 9.4 Couples, grossesse, enfants (P-105)

**Étapes de la vie.** `Resident::stage` : `adult`, ou `child { grows_at }`. Un enfant ne peut pas être affecté (`AssignResident` vers une salle : erreur `resident_is_child` ; `room: None` reste permis), ne combat pas (§ 6.2 : il n'inflige ni ne reçoit de dégâts), ne s'entraîne pas, ne sort pas, ne gagne pas d'expérience. Il consomme comme un adulte et compte dans la population. Sa santé ne descend pas sous 1 point (faim ou radiation ne le tuent pas). À `grows_at`, il devient adulte : événement `ResidentGrewUp { resident }`.

**Parenté.** `Resident::parents : Option<(mère, père)>`. Deux résidents sont **apparentés** si l'un est parent de l'autre ou s'ils ont un parent en commun.

**Rapprochement.** Dans chaque salle de catégorie `housing` (dortoir) :
- candidats : adultes présents dans la salle, sans grossesse, sans lien en cours (ci-dessous) ;
- la salle a au plus un **rapprochement** (`GameState::courtships`, par salle) entre une candidate et un candidat non apparentés : quand il n'y en a pas, on prend la candidate d'identifiant le plus petit qui a au moins un candidat non apparenté, puis le candidat non apparenté d'identifiant le plus petit (aucun tirage) ;
- à chaque pas où la salle est active et les deux toujours candidats, `progress += vitesse × step_ms`, avec
  ```
  vitesse = courtship_base + (charme_effectif_elle + charme_effectif_lui) × courtship_per_aptitude     (Bp par seconde)
  ```
  le rapprochement aboutit quand `progress ≥ 10 000 × 1 000` (100 % en `Bp`·ms). L'aptitude est `rules.family.courtship_aptitude` (`charm`).
- salle désactivée ou en incident : le rapprochement est en pause (gardé). Si l'un des deux n'est plus candidat dans la salle, le rapprochement est effacé ; un autre est choisi au pas suivant.
- Pack `base` : `20 + charme × 6` `Bp`/s ; deux résidents de charme 2 : 44 `Bp`/s, soit 228 s (`10 000 × 1 000 / 44 = 227 273` ms, arrondi au pas) ; deux résidents de charme 15 : 200 `Bp`/s, 50 s.

**Lien et grossesse.** Quand le rapprochement aboutit :
- les deux reçoivent un **lien** `bond { partner, until: now + couple_bond_seconds }`, événement `CoupleFormed { room, female, male }` ; le rapprochement est effacé ;
- si `occupation < population_capacity`, la résidente devient enceinte : `pregnancy { father, father_rarity, due: now + pregnancy_seconds }`, événement `PregnancyStarted { resident, father }`. Sinon, il n'y a pas de grossesse (le lien existe quand même) ;
- tant que le lien dure (`now < until`), chacun a + 10 de moral cible (§ 3.4, le « + 10 s'il est en couple ») ; à l'échéance, le lien disparaît sans événement. Il disparaît aussi si le partenaire est expulsé ou perdu.

**Grossesse.** Une résidente enceinte travaille et s'entraîne normalement, mais ne combat pas (§ 6.2), ne sort pas (`resident_pregnant`), ne peut pas être expulsée, et sa santé ne descend pas sous 1 point.

**Naissance.** À l'échéance `due`, si `population < population_capacity`, un enfant arrive (`arrive(birth, rareté)`) ; sinon la naissance attend (vérifiée à chaque pas). L'enfant :
- rareté tirée dans `child_weights` de la rareté de plus haut rang entre la mère et `father_rarity` ;
- tirages dans cet ordre : rareté, sexe, prénom ; **nom de famille de la mère** (pas de tirage) ; aptitudes dans la plage de sa rareté ;
- niveau 1, moral 50, santé `base_max_health`, `parents: (mère, père)`, `stage: child { grows_at: now + childhood_seconds }`, non affecté ;
- événement `ResidentArrived { resident, source: birth }` ; la grossesse de la mère est effacée.

Tout ce paragraphe avance hors ligne (rapprochements, liens, grossesses, naissances, croissance). `rules.family` absent : ni rapprochement, ni grossesse ; tous les résidents sont adultes.

### 9.5 Radio (P-106)

- Une salle de radio a le champ `recruitment` (`DATA_FORMAT.md` § 12.2) et une aptitude principale (`charm` dans `base`).
- **Recrutement** : la radio a un cycle comme une salle de production (§ 4.1, même formule avec `recruitment.base_cycle_seconds` et `recruitment.aptitude_weight`, mêmes pauses : sans résident, désactivée, incident). Le système `production` avance ce cycle ; à la fin, la salle passe à `ready` (événement `RoomReady`). Ensuite, au même pas, la sous-étape `recruitment` (§ 9.10) : si `population < population_capacity`, un nouveau résident arrive (`arrive(radio, rareté tirée)`) et la radio repart à `producing` avec `elapsed` 0 ; sinon elle reste `ready` jusqu'à ce qu'il y ait de la place.
- Une radio ne se collecte pas (`Collect` : erreur `not_collectable`) et ne s'accélère pas (`not_rushable`).
- **Bonus de moral** (§ 3.4) pour chaque résident présent :
  ```
  bonus_radio = min(radio_morale_cap, Σ morale_bonus[niveau] × modules)
  ```
  sur les radios actives (alimentées, sans incident) qui ont au moins un résident présent.
- Le recrutement avance hors ligne.

### 9.6 Résidents errants (P-107)

- Toutes les `wanderer_check_interval` (contrôle périodique, § 9.0), si `population < population_capacity` et qu'aucun raid n'est en cours : tirage `roll_bp(wanderer_chance)` ; s'il réussit, un résident arrive (`arrive(wanderer, rareté tirée dans wanderer_rarity)`).
- Le contrôle a lieu aussi hors ligne (comme la radio, c'est une arrivée, pas un incident). Pas de contrôle pendant `incident_grace` (§ 6.1) : le premier a lieu au premier multiple strictement supérieur.
- `rules.recruitment` absent : ni errants, ni tirage de rareté de la radio (la radio recrute alors avec la rareté par défaut).

### 9.7 Trousses de soin et anti-rad (P-108, P-109)

- Ressources `rules.healing.medkit_resource` et `antirad_resource`, produites par des salles de production ordinaires (§ 4 ; infirmerie et laboratoire dans `base`) et stockées avec un plafond (§ 2.2, avec les bonus de stockage de ces salles).
- Commande `UseMedkit { resident }` : retire 1 unité du stock et
  ```
  sante = min(sante + sante_max × medkit_heal, sante_max_effective)
  ```
  (`medkit_heal` en `Bp`, produit arrondi vers le bas, en milli-points). Événement `MedkitUsed { resident, healed }`.
- Commande `UseAntirad { resident }` : retire 1 unité et `radiation = max(0, radiation − sante_max × antirad_remove)` ; la santé ne change pas (seule la santé maximale effective remonte). Événement `AntiradUsed { resident, removed }`.
- Utilisables à tout moment, incident compris, pour un résident présent dans l'abri. Dehors, ils sont utilisés automatiquement (§ 11).
- `rules.healing` absent : les deux commandes sont refusées (`unknown_resource`).

### 9.8 Réanimation (P-110)

- Un résident dont la santé atteint 0 **tombe** (au lieu de disparaître, § 3.5) : il est retiré de sa salle et de `residents`, et rangé dans `GameState::fallen` (`Fallen { resident, fell_at, place }`, résident entier gardé : niveau, aptitudes, équipement). `place` : la salle où il est tombé (`room`), `None` s'il n'était pas affecté, ou dehors (phase 4). L'événement `ResidentDied` est inchangé. Un tombé ne compte pas dans la population, ne consomme pas, n'a pas de moral. Il reste sans limite de temps.
- Une salle détruite rend ses tombés au sas (`place: None`).
- Commande `ReviveResident { resident }`, coût en monnaie :
  ```
  cout = revive_cost_base + revive_cost_per_level × (niveau − 1)
  ```
  Effet : le résident revient dans `residents` avec radiation 0, santé `sante_max`, `training_elapsed` 0, non affecté (sas) ; niveau, expérience, aptitudes, rareté, équipement, parenté et lien éventuel gardés. Événement `ResidentRevived { resident, cost }`. Pack `base` : `150 + 30 × (niveau − 1)` (niveau 50 : 1 620).
- Commande `DismissFallen { resident }` : le tombé est retiré définitivement ; son équipement revient dans l'inventaire (§ 10.2). Événement `FallenDismissed { resident }`.
- `rules.revive` absent : comportement de la phase 1 (le résident disparaît aussitôt, pas de `fallen`).

### 9.9 Expulsion et renommage (P-111, P-112)

- `EvictResident { resident }` : le résident quitte l'abri définitivement. Refusé pour un enfant ou une résidente enceinte (`cannot_evict`) et pour un résident dehors (`resident_away`, phase 4). Son équipement revient dans l'inventaire (phase 3) ; le lien de son partenaire est effacé ; un rapprochement où il figure est effacé. Événement `ResidentEvicted { resident }`. Aucun remboursement.
- `RenameResident { resident, first_name, last_name }` : chaque nom, sans espaces au début et à la fin, fait 1 à 24 caractères (valeurs scalaires Unicode), sans caractère de contrôle ; sinon `invalid_name`. Événement `ResidentRenamed { resident }`. Le nom de famille d'un enfant à naître reste celui de la mère au moment de la naissance.

### 9.10 Moral, combat et ordre du pas

**Moral** (§ 3.4) : `cible` reçoit en plus `+ bonus_radio` (§ 9.5) et `+ 10` si le résident a un lien en cours (§ 9.4). Les enfants suivent les mêmes règles (ils sont non affectés : `50 + …`).

**Combat** (§ 6.2) : un enfant ou une résidente enceinte présent dans une salle en incident ne frappe pas et ne reçoit pas de dégâts.

**Ordre dans le pas** (complète `docs/ARCHITECTURE.md` § 3.3, sans changer l'ordre existant) :
- emplacement 3 `production` : les cycles des radios avancent avec ceux des salles de production ;
- emplacement 6 `residents` : `morale`, `health` (planchers à 1 point compris), puis `family` (fin des liens, naissances, croissance, rapprochements, dans cet ordre), puis `recruitment` (radios prêtes par identifiant croissant, puis contrôle des errants) ;
- emplacement 7 `training`.

Tous ces systèmes tournent hors ligne. Le rapport hors ligne (`OfflineReport`, § 8) ajoute `arrivals` : les arrivées par source (`birth`, `radio`, `wanderer`).

### 9.11 Commandes et événements de la phase 2

| Commande | Erreurs, dans l'ordre des vérifications | Événements |
|---|---|---|
| `AssignResident` (complétée) | … `resident_is_child` avant `room_full` | inchangés |
| `UseMedkit { resident }` | `unknown_resident`, `resident_away`, `unknown_resource` (pas de `rules.healing`), `not_injured` (santé = santé max effective), `not_enough_resource` | `MedkitUsed { resident, healed }` |
| `UseAntirad { resident }` | `unknown_resident`, `resident_away`, `unknown_resource`, `not_irradiated` (radiation 0), `not_enough_resource` | `AntiradUsed { resident, removed }` |
| `ReviveResident { resident }` | `not_fallen`, `revive_disabled` (mode de jeu, § 12.5), `population_full`, `not_enough_currency` | `ResidentRevived { resident, cost }` |
| `DismissFallen { resident }` | `not_fallen` | `FallenDismissed { resident }` |
| `EvictResident { resident }` | `unknown_resident`, `cannot_evict`, `resident_away` | `ResidentEvicted { resident }` |
| `RenameResident { resident, first_name, last_name }` | `unknown_resident`, `invalid_name` | `ResidentRenamed { resident }` |
| `Collect` (complétée) | … `not_collectable` (radio) avant `not_ready` | inchangés |

Événements des systèmes : `ResidentLeveledUp { resident, level }`, `AptitudeTrained { resident, aptitude, value }`, `CoupleFormed { room, female, male }`, `PregnancyStarted { resident, father }`, `ResidentArrived { resident, source }`, `ResidentGrewUp { resident }`.

### 9.12 Valeurs du pack `base` (phase 2)

`rules.progression` : `max_level` 50, `xp_level_base` 100, `xp_level_step` 60, `xp_level_square` 6, `health_aptitude` `stamina`, `health_per_level_base` 2, `health_per_level_per_aptitude` 0,5.

`rules.family` : `courtship_aptitude` `charm`, `courtship_base` 20 `Bp`/s, `courtship_per_aptitude` 6 `Bp`/s, `couple_bond_seconds` 21 600 (6 h), `pregnancy_seconds` 9 000 (2 h 30), `childhood_seconds` 7 200 (2 h).

`rules.recruitment` : `wanderer_check_interval_seconds` 2 400, `wanderer_chance` 0,20, `radio_rarity` commun 88 / rare 11 / légendaire 1, `wanderer_rarity` 93 / 6 / 1, `radio_morale_cap` 10.

`rules.healing` : `medkit_resource` `medkit`, `antirad_resource` `antirad`, `medkit_heal` 0,40, `antirad_remove` 0,35.

`rules.revive` : `revive_cost_base` 150, `revive_cost_per_level` 30.

Ressources ajoutées : `base:medkit` et `base:antirad`, `base_capacity` 10, affichées dans la barre.

Raretés (`rarities.json`, défaut `common`) :

| Identifiant | Nom provisoire | Rang | Aptitudes | `child_weights` (commun / rare / légendaire) |
|---|---|---|---|---|
| `base:common` | Commun | 0 | 1 à 3 | 95 / 5 / 0 |
| `base:rare` | Rare | 1 | 3 à 6 | 70 / 27 / 3 |
| `base:legendary` | Légendaire | 2 | 5 à 9 | 50 / 38 / 12 |

Salles ajoutées (2 résidents par module, fusionnables, coûts en piles, amélioration par module niveau 2 / niveau 3) :

| Identifiant | Nom provisoire | Catégorie | Aptitude | Déblocage | Coût base / pas | Amélioration | Énergie/h/module | Effet par niveau |
|---|---|---|---|---|---|---|---|---|
| `base:infirmary` | Infirmerie | production | knowledge | 13 | 300 / 50 | 3 000 / 9 000 | 4 / 5 / 6 | trousse : 1 / 1 / 1 par module, cycle 180 / 160 / 140 s, poids 10 ; stockage trousse + 5 / + 8 / + 10 par module |
| `base:laboratory` | Laboratoire | production | knowledge | 22 | 300 / 50 | 3 000 / 9 000 | 4 / 5 / 6 | anti-rad : mêmes valeurs que l'infirmerie |
| `base:radio` | Radio | special | charm | 19 | 400 / 75 | 4 000 / 12 000 | 4 / 5 / 6 | recrutement : cycle 600 / 540 / 480 s, poids 10 ; moral + 2 / + 3 / + 4 par module |
| `base:weight_room` | Salle de musculation | training | vigor | 26 | 400 / 75 | 4 000 / 12 000 | 3 / 4 / 5 | `seconds_per_point` 600 / 520 / 450 |
| `base:lookout` | Poste d'observation | training | acuity | 34 | idem | idem | idem | idem |
| `base:cardio_room` | Salle de cardio | training | stamina | 43 | idem | idem | idem | idem |
| `base:library` | Bibliothèque | training | knowledge | 53 | idem | idem | idem | idem |
| `base:games_room` | Salle d'adresse | training | dexterity | 58 | idem | idem | idem | idem |
| `base:lounge` | Salon | training | charm | 69 | idem | idem | idem | idem |
| `base:card_room` | Salle de jeux | training | fortune | 84 | idem | idem | idem | idem |

Salles de production avancées (P-113, mêmes règles que § 4 et § 5, 2 résidents par module, fusionnables, catégorie `production`) :

| Identifiant | Nom provisoire | Ressource | Aptitude | Déblocage | Coût base / pas | Amélioration | Énergie/h/module | Production par niveau (× module) | Cycle (s) par niveau | `bonus_cells` |
|---|---|---|---|---|---|---|---|---|---|---|
| `base:power_station` | Centrale | énergie | vigor | 48 | 1 200 / 150 | 12 000 / 36 000 | 0 / 0 / 0 | 24 / 30 / 36 | 400 / 380 / 360 | 15 / 22 / 30 |
| `base:purifier` | Purificateur | eau | acuity | 63 | 1 200 / 150 | 12 000 / 36 000 | 5 / 6 / 7 | 22 / 28 / 34 | 420 / 400 / 380 | 15 / 22 / 30 |
| `base:greenhouse` | Serre | nourriture | dexterity | 76 | 1 200 / 150 | 12 000 / 36 000 | 5 / 6 / 7 | 22 / 28 / 34 | 420 / 400 / 380 | 15 / 22 / 30 |

Incidents aléatoires de ces salles (poids) : infirmerie, laboratoire et salles avancées : incendie 2, rats 2 ; radio et salles d'entraînement : incendie 1, rats 3. Accélération : infirmerie, laboratoire et salles avancées : incendie 1, rats 1 ; `bonus_cells` de l'infirmerie et du laboratoire `[8, 12, 18]`. Les deux nouvelles ressources entrent dans `storage_bonus` de l'entrepôt (`+ 5 / + 8 / + 10` par module).

### 9.13 Sauvegarde (`save_version` 2)

Nouveaux champs (défaut entre parenthèses, utilisé par la migration 1 → 2) :
- `Resident` : `rarity: Option<ContentId>` (`null`), `health_gained: Milli` (0), `stage` (`"adult"`), `parents: Option<(ResidentId, ResidentId)>` (`null`), `bond: Option<{ partner, until }>` (`null`), `pregnancy: Option<{ father, father_rarity, due }>` (`null`), `training_elapsed: Ms` (0).
- `GameState` : `fallen: BTreeMap<ResidentId, Fallen>` (`{}`), `courtships: BTreeMap<RoomId, Courtship { female, male, progress }>` (`{}`).

La migration `v1 → v2` ajoute ces champs avec leurs valeurs par défaut ; l'expérience garde son sens (total). Une sauvegarde de phase 1 se joue donc à l'identique jusqu'au premier gain d'expérience.

## 10. Phase 3 — Équipement — SPÉCIFIÉ

Objets (armes, tenues, débris), inventaire, équipement, recyclage, ateliers et fabrication, plans, thèmes de salles. Règles communes : § 9.0. Format : `docs/DATA_FORMAT.md` § 13. Paramètres : `rules.equipment` ; absent, aucun objet n'existe (les commandes de cette section sont refusées avec `unknown_item` ou `not_a_workshop`).

### 10.1 Objets

- Une définition d'objet (`items/<id>.json`) a un genre (`kind`) : `weapon` (arme), `outfit` (tenue), `junk` (débris) ; `pet` (animal) arrive en phase 5. Chaque objet a une rareté (`rarities.json`, § 9.2) et une valeur de ferraille (`scrap_value`, unités de `rules.equipment.scrap_resource`).
- Arme : dégâts `damage: [min, max]` (entiers, `0 ≤ min ≤ max`). Tenue : bonus d'aptitude `aptitude_bonus` (aptitude → entier de 1 à `bonus_max`). Débris : pas d'effet, sert d'ingrédient (§ 10.5).
- Instance : `Item { id: ItemId, def }` dans `GameState::items`. `ItemId` est tiré du compteur commun `next_id`. Un objet est soit **rangé** (dans l'inventaire), soit **équipé** par un résident (`Resident::weapon`, `Resident::outfit` : `Option<ItemId>`), y compris un résident dehors ou tombé.

### 10.2 Inventaire (P-203)

```
capacite_inventaire = inventory_base_capacity + Σ inventory_bonus[niveau] × modules     (salles qui ont inventory_bonus)
objets_ranges       = nombre d'objets non équipés
```
- La capacité est en cache, recalculée avec les autres capacités (§ 2.2) à chaque changement de salle.
- **Recevoir** un objet (fabrication, butin, caisse) : fonction commune `inventory::receive(def, source)`. Si `objets_ranges < capacite_inventaire`, l'objet est créé, événement `ItemReceived { item, def, source }`. Sinon il est **recyclé aussitôt** : sa `scrap_value` est ajoutée au stock de ferraille (plafonné, § 2.2), événement `ItemScrapped { def, scrap, reason: inventory_full }`.
- **Rendre** un objet (déséquipement, expulsion, corps retiré, remplacement à l'équipement) : il entre **toujours** dans l'inventaire, même au-delà de la capacité. Tant que `objets_ranges ≥ capacite_inventaire`, plus aucun objet n'est reçu (règle ci-dessus) et la collecte d'un atelier est refusée (`inventory_full`). La destruction d'un entrepôt est permise même si l'inventaire dépasse alors sa capacité ; rien n'est perdu.

### 10.3 Équiper (P-201, P-202)

- `EquipItem { resident, item }` : l'objet va dans l'emplacement de son genre (`weapon` ou `outfit` ; un débris n'est pas équipable). Si l'emplacement est occupé, l'ancien objet est rendu à l'inventaire. Un objet équipé par un autre résident est refusé (`item_in_use`). Événement `ItemEquipped { resident, item, replaced }`.
- `UnequipItem { resident, slot }` (`slot` : `weapon`, `outfit`) : l'objet est rendu. Événement `ItemUnequipped { resident, item }`.
- Un enfant ne s'équipe pas. On ne change pas l'équipement d'un résident dehors ou tombé.
- **Tenue** : aptitude effective (§ 3.1)
  ```
  aptitude_effective = base + min(Σ bonus d'équipement de l'aptitude, bonus_max)
  ```
  (la somme comprendra les animaux en phase 5). Toutes les règles qui lisent une aptitude effective (production, combat, moral, fortune, rapprochement, santé par niveau…) la prennent en compte aussitôt.
- **Arme**, combat d'un incident dans l'abri (§ 6.2) : `dégâts_arme = (min + max) / 2` par seconde, soit en milli-points
  ```
  dps_resident = 1 000 + 100 × aptitude_resolve_effective + (min + max) × 500
  ```
  Sans arme, le terme vaut 0 (phase 1). L'abri n'utilise pas de tirage pour les armes ; les combats de l'extérieur tirent les dégâts (§ 11).

### 10.4 Ferraille et recyclage (P-204)

- La ferraille est la ressource `rules.equipment.scrap_resource` (`base:scrap`), avec un plafond (§ 2.2) que l'entrepôt augmente.
- `ScrapItem { item }` : un objet rangé est détruit et sa `scrap_value` ajoutée au stock (le surplus au-delà du plafond est perdu, `StorageFull`). Objet équipé : `item_in_use`. Événement `ItemScrapped { def, scrap, reason: player }`.
- Les débris (`junk`) se trouvent dehors et dans les caisses (phases 4 et 5) ; ils servent d'ingrédients ou se recyclent.

### 10.5 Ateliers et fabrication (P-205)

- Un atelier est une salle qui a le champ `crafting` : genres fabriqués (`kinds` : `weapon`, `outfit`, `theme`), rang maximal par niveau (`max_rank`), poids de l'aptitude ; et une aptitude principale.
- Une **recette** (`recipes/<id>.json`) donne un résultat (objet, ou thème si `kind: theme`), un coût en ressources (`cost`, la monnaie comprise), des ingrédients (`ingredients` : débris ou autres objets rangés), une durée de base et `requires_plan`. Le rang d'une recette est le rang de la rareté de son résultat.
- `StartCraft { room, recipe }` (erreurs : § 10.9) : paie aussitôt le coût et retire les ingrédients (objets rangés du bon type, identifiants les plus petits d'abord). L'atelier garde un chantier `Craft { recipe, elapsed, cycle }` (`GameState::crafts`, un par salle). Événement `CraftStarted { room, recipe }`.
- Avancée, à chaque pas, comme un cycle de production (§ 4.1) :
  ```
  cycle_ms = base_seconds × 1 000 × 100 / (100 + somme_aptitude × aptitude_weight × moral_moyen)     (vers le haut, minimum 1 000 ms)
  ```
  avec `somme_aptitude` et `moral_moyen` des résidents présents ; pause sans résident, salle désactivée ou incident qui bloque la production ; si la durée change, `elapsed` est mis à l'échelle comme en production. À la fin, le chantier est **prêt** : événement `CraftReady { room }`.
- `Collect { room }` sur un atelier prêt : refusé si `objets_ranges ≥ capacite_inventaire` (`inventory_full`, sauf pour un thème) ; sinon le résultat est reçu (objet créé, ou thème possédé, § 10.7), chaque résident présent gagne `xp_per_craft` (`grant_xp`), le chantier est effacé. Événement `CraftCollected { room, recipe, item }` (`item` : `null` pour un thème).
- `CancelCraft { room }` : rend 100 % du coût (dans la limite des plafonds) et les ingrédients (rendus, § 10.2). Événement `CraftCancelled { room, recipe }`.
- Un atelier avec un chantier ne fusionne pas, ni comme salle gardée ni comme salle absorbée, et ne se détruit pas (`craft_in_progress`) ; il s'améliore (le chantier continue, avec le nouveau `max_rank` pour les chantiers suivants). Un atelier ne s'accélère pas.
- Hors ligne : les chantiers avancent ; un chantier prêt attend la collecte du joueur (pas de collecte automatique). Le rapport hors ligne ajoute `crafts_ready` (salles prêtes au retour).

### 10.6 Plans (P-206)

- `GameState::known_plans` : recettes connues. Une recette `requires_plan: false` est toujours connue ; sinon il faut son plan.
- Recevoir un plan (butin, caisse, quête : phases 4 et 5) : fonction commune `crafting::grant_plan(recipe)` : inconnu, il est ajouté, événement `PlanLearned { recipe }` ; déjà connu, il est converti en `plan_duplicate_scrap` ferraille, événement `PlanDuplicated { recipe, scrap }`.
- En phase 3 seule, aucune source de plan n'existe encore en jeu : la commande de test `TestGrantPlan { recipe }` (fonction `test-support`) appelle `grant_plan`.

### 10.7 Thèmes de salles (P-207)

- Un thème (`themes/<id>.json`) est purement visuel : pour chaque type de salle auquel il s'applique, il donne des sprites qui remplacent ceux de la salle (même forme que `sprites`, § 5 de `DATA_FORMAT.md`). Il a une rareté (rang de sa recette).
- `GameState::themes_owned` : thèmes possédés (une fabrication, ou une saison en phase 5, en donne la possession définitive, utilisable sur autant de salles qu'on veut).
- `SetRoomTheme { room, theme }` (`theme: null` : thème par défaut) : `Room::theme`. Événement `RoomThemeChanged { room, theme }`. Fusion : la salle gardée garde son thème. Le thème ne change aucune règle.

### 10.8 Ordre du pas et hors ligne

- Emplacement 3 `production` : `production`, puis `crafting` (chantiers des ateliers).
- Le combat (emplacement 9) lit les armes ; les aptitudes effectives lisent les tenues partout.
- Tout avance hors ligne (§ 10.5). Aucune sous-étape ne tire de nombre aléatoire.

### 10.9 Commandes et événements de la phase 3

| Commande | Erreurs, dans l'ordre des vérifications | Événements |
|---|---|---|
| `EquipItem { resident, item }` | `unknown_resident`, `unknown_item`, `resident_is_child`, `resident_away`, `not_equippable`, `item_in_use` | `ItemEquipped { resident, item, replaced }` |
| `UnequipItem { resident, slot }` | `unknown_resident`, `resident_away`, `slot_empty` | `ItemUnequipped { resident, item }` |
| `ScrapItem { item }` | `unknown_item`, `item_in_use` | `ItemScrapped { def, scrap, reason }`, puis `StorageFull` éventuel |
| `StartCraft { room, recipe }` | `unknown_room`, `not_a_workshop`, `unknown_recipe`, `recipe_not_allowed` (genre absent de `kinds`), `rarity_too_high` (rang > `max_rank[niveau]`), `plan_unknown`, `craft_in_progress`, `incident_in_progress`, `not_enough_resource` (une ressource du coût, la monnaie comprise : `not_enough_currency`), `missing_ingredients` | `CraftStarted { room, recipe }` |
| `CancelCraft { room }` | `unknown_room`, `no_craft` | `CraftCancelled { room, recipe }` |
| `Collect { room }` (atelier) | `unknown_room`, `not_ready`, `inventory_full` | `CraftCollected { room, recipe, item }`, `ItemReceived` |
| `SetRoomTheme { room, theme }` | `unknown_room`, `unknown_theme`, `theme_not_owned`, `theme_not_applicable` | `RoomThemeChanged { room, theme }` |
| `DestroyRoom` (complétée) | … `craft_in_progress` après `incident_in_progress` | inchangés |

Événements des systèmes : `CraftReady { room }`, `ItemReceived { item, def, source }` (`source` : `craft`, `loot`, `crate`, `quest`), `PlanLearned { recipe }`, `PlanDuplicated { recipe, scrap }`.

### 10.10 Sauvegarde (`save_version` 3)

Nouveaux champs (défaut de la migration 2 → 3) : `GameState::items: BTreeMap<ItemId, Item>` (`{}`), `crafts: BTreeMap<RoomId, Craft>` (`{}`), `known_plans: BTreeSet<ContentId>` (`[]`), `themes_owned: BTreeSet<ContentId>` (`[]`) ; `Resident::weapon`, `Resident::outfit` (`null`), aussi dans le résident gardé par un tombé ; `Room::theme` (`null`).

### 10.11 Valeurs du pack `base` (phase 3)

`rules.equipment` : `scrap_resource` `scrap`, `inventory_base_capacity` 12, `xp_per_craft` 40, `plan_duplicate_scrap` 15. Ressource `base:scrap` : `base_capacity` 200, ajoutée à `storage_bonus` de l'entrepôt. Entrepôt : `inventory_bonus` `[10, 14, 18]` par module.

Ateliers (2 résidents par module, fusionnables, catégorie `crafting`, coût 600 / 100, amélioration 6 000 / 18 000, énergie 5 / 6 / 7, `max_rank` `[0, 1, 2]`, `aptitude_weight` 10 ; incidents aléatoires : incendie 2, rats 2 ; pas d'accélération) :

| Identifiant | Nom provisoire | Aptitude | Déblocage | Genres |
|---|---|---|---|---|
| `base:weapon_workshop` | Atelier d'armes | dexterity | 30 | `weapon` |
| `base:outfit_workshop` | Atelier de couture | acuity | 38 | `outfit` |
| `base:theme_workshop` | Atelier de décoration | charm | 95 | `theme` |

Armes (rareté, dégâts, ferraille) :

| Identifiant | Nom provisoire | Rareté | Dégâts | Ferraille |
|---|---|---|---|---|
| `base:wrench` | Clé à molette | commun | 1 – 3 | 4 |
| `base:crowbar` | Pied-de-biche | commun | 2 – 4 | 5 |
| `base:slingshot` | Fronde | commun | 2 – 5 | 5 |
| `base:nail_gun` | Cloueuse | commun | 3 – 6 | 6 |
| `base:hunting_bow` | Arc de chasse | rare | 4 – 8 | 14 |
| `base:revolver` | Revolver | rare | 5 – 9 | 15 |
| `base:carbine` | Carabine | rare | 6 – 11 | 16 |
| `base:shotgun` | Fusil à pompe | rare | 7 – 13 | 18 |
| `base:storm_lance` | Lance d'orage | légendaire | 11 – 16 | 40 |
| `base:ember_rifle` | Fusil braise | légendaire | 13 – 19 | 45 |
| `base:iron_verdict` | Verdict de fer | légendaire | 15 – 21 | 50 |

Tenues (bonus d'aptitude, ferraille commun 4, rare 14, légendaire 40) :

| Identifiant | Nom provisoire | Rareté | Bonus |
|---|---|---|---|
| `base:work_overalls` | Bleu de travail | commun | vigor + 1, stamina + 1 |
| `base:lab_coat` | Blouse | commun | knowledge + 2 |
| `base:hiking_gear` | Tenue de randonnée | commun | acuity + 1, stamina + 1 |
| `base:apron` | Tablier | commun | dexterity + 2 |
| `base:padded_jacket` | Veste matelassée | rare | vigor + 2, stamina + 2 |
| `base:formal_suit` | Costume | rare | charm + 3, fortune + 1 |
| `base:athletic_wear` | Tenue de sport | rare | dexterity + 2, stamina + 2 |
| `base:scout_cloak` | Cape d'éclaireur | rare | acuity + 3, fortune + 1 |
| `base:pioneer_coat` | Manteau de pionnier | légendaire | vigor + 3, stamina + 3, acuity + 2 |
| `base:gambler_vest` | Gilet du joueur | légendaire | fortune + 5, charm + 3 |
| `base:scholar_robe` | Robe d'érudit | légendaire | knowledge + 5, acuity + 2, charm + 1 |

Débris (rareté, ferraille) : `base:copper_wire` Fil de cuivre (commun, 2), `base:screws` Vis (commun, 1), `base:adhesive_tape` Ruban adhésif (commun, 2), `base:glass_jar` Bocal (commun, 1), `base:fabric_roll` Rouleau de tissu (commun, 2), `base:spring` Ressort (commun, 2), `base:gear` Engrenage (rare, 4), `base:circuit_board` Carte électronique (rare, 5).

Recettes : une par arme, tenue et thème, de même identifiant que son résultat. Coût, durée et ingrédients selon le rang du résultat :

| Rang | Piles | Ferraille | Durée de base | Plan | Ingrédients (arme) | Ingrédients (tenue) | Ingrédients (thème) |
|---|---|---|---|---|---|---|---|
| 0 | 150 | 10 | 1 800 s | non | fil de cuivre, vis | rouleau de tissu, ruban adhésif | ruban adhésif, bocal |
| 1 | 600 | 40 | 7 200 s | oui | ressort, engrenage, fil de cuivre | 2 rouleaux de tissu, engrenage | 2 rubans adhésifs, engrenage |
| 2 | 2 000 | 120 | 21 600 s | oui | 2 engrenages, 2 cartes électroniques | 2 rouleaux de tissu, 2 cartes électroniques | 2 engrenages, 2 cartes électroniques |

Thèmes (salles concernées) : `base:rustic` Rustique (commun : dortoir, cuisine), `base:neon` Néon (rare : dortoir, salon, salle de jeux), `base:greenery` Verdure (légendaire : dortoir, serre, salon).

## 11. Phase 4 — Extérieur — SPÉCIFIÉ

Exploration en solitaire, journal, tables de butin, bureau du responsable, quêtes en équipe sur une carte, combat de quête avec coup critique, accélérateur. Tout est déterministe (`SimRng`) et avance aussi hors ligne. Règles communes : § 9.0. Format : `docs/DATA_FORMAT.md` § 14.

### 11.0 Dehors

- Un résident est **dehors** (`Resident::away`) en exploration (`exploring`, aller, retour ou après une réanimation dehors) ou en quête (`quest { team }`). Il n'a pas de salle (`room: None`), ne consomme pas (§ 2.3 : seuls les présents), n'a pas de moral qui évolue (le moral est figé), ne régénère pas, ne combat pas les incidents, ne s'entraîne pas ; il compte dans la population.
- Sortir est refusé pour un enfant (`resident_is_child`), une résidente enceinte (`resident_pregnant`) ou un résident déjà dehors (`resident_away`). Le résident quitte sa salle comme par `AssignResident { room: null }` (entraînement remis à 0, rapprochement effacé).
- Les trousses et anti-rad emportés sont retirés du stock au départ ; ceux qui restent reviennent au stock à l'arrivée (plafonnés). Soin et retrait de radiation dehors : mêmes quantités que § 9.7.
- Un résident qui tombe dehors va dans `fallen` avec `place: outside`. Le réanimer (§ 9.8, même coût) le fait **rentrer** : il reste dehors, en retour (§ 11.4), avec sa santé pleine.

### 11.1 Ennemis

Une définition d'ennemi (`enemies/<id>.json`) a : `health` (points), `damage: [min, max]` (points par attaque), `attack_interval_seconds`, `xp_reward`, `loot` (table facultative, § 11.2). Elle sert à l'exploration et aux quêtes. Son **dps moyen** (exploration) est
```
dps_ennemi = (min + max) × 500 × 1 000 / intervalle_ms        (milli-points par seconde, vers le bas)
```

### 11.2 Tables de butin (P-303)

- Une table (`loot_tables/<id>.json`) a un nombre de tirages `rolls` et des entrées pondérées : `resource` (quantité tirée dans `amount: [min, max]`), `item` (un objet précis), `item_rarity` (un objet d'un genre et d'une rareté, tiré uniformément parmi les définitions dans l'ordre des identifiants), `plan` (une recette), `table` (une autre table, tirée récursivement, profondeur 4 au plus, sans cycle), `nothing` ; phase 5 : `resident`, `robot`, `crate`.
- Tirage d'une table avec une fortune `f` (aptitude effective de fortune, `rules.fortune_aptitude`) : pour chacun des `rolls` tirages, le poids de chaque entrée est ajusté
  ```
  poids_ajuste = poids × (100 + f × loot_fortune_weight × rang) / 100      (vers le bas)
  ```
  où `rang` est le rang de rareté du résultat (objet, plan : rareté du résultat de la recette, `item_rarity` : sa rareté ; 0 pour les autres entrées) ; puis `pick_weighted`, puis le tirage propre à l'entrée (`range` pour une quantité, `range` sur la liste pour `item_rarity`, la table pour `table`).
- La fortune du tirage : celle de l'explorateur ; pour une quête, la moyenne (vers le bas) des membres vivants ; pour une caisse (phase 5), 0.
- Le résultat est une liste (ressources, objets, plans…) donnée à celui qui l'emporte : gardée par l'expédition ou l'équipe jusqu'au retour, puis reçue (`inventory::receive`, `grant_plan`, stock plafonné).

### 11.3 Exploration : départ et tours (P-301)

- `StartExploration { resident, medkits, antirads }` (erreurs : § 11.10) crée une expédition `Expedition { resident, started, rounds, medkits, antirads, phase: outbound, loot, journal }` (`GameState::expeditions`, par résident). Événement `ExplorationStarted { resident }`, entrée de journal `departed`.
- **Tours.** L'expédition joue un tour toutes les `round_seconds` (60 s dans `base`) comptées depuis `started` : au pas qui se termine à `now`, les tours `k` tels que `started + k × round ≤ now` et pas encore joués le sont, dans l'ordre. `heures = k × round / 3 600 000` (heures entières passées dehors). Les expéditions sont traitées par identifiant de résident croissant. Un tour :
  1. **Radiation** : `rad = rad_per_round × 100 / (100 + endurance_effective × rad_aptitude_weight)` (milli-points, vers le bas) ; `radiation = min(radiation + rad, sante_max)` ; `sante = min(sante, sante_max_effective)`. À 0 de santé, le résident tombe (fin du tour).
  2. **Rencontre** : `pick_weighted` sur `[calme, combat, trouvaille_ajustee, evenement]`, avec `trouvaille_ajustee = trouvaille × (100 + acuite_effective × find_aptitude_weight) / 100`.
     - **combat** : un ennemi est tiré (`pick_weighted`) parmi ceux de `exploration.json` dont `min_hours ≤ heures`, puis le combat est résolu (§ 11.3.1) ;
     - **trouvaille** : tirage de la table de la tranche d'heures (`find_tables` : la dernière dont `min_hours ≤ heures`) avec la fortune de l'explorateur ; entrée de journal `found_item`, `found_plan` ou `found_resource` par résultat ;
     - **événement** : un événement est tiré (`pick_weighted`, `min_hours ≤ heures`) et ses effets appliqués : `resources` (quantité tirée), `xp` (`grant_xp`), `radiation`, `damage`, `heal` (points) ; entrée de journal de l'événement ;
     - **calme** : rien, pas d'entrée de journal.
  3. **Piles trouvées** (s'il n'est pas tombé) : `range(cells[0], cells[1] + 1) × (100 + fortune_effective × cells_aptitude_weight) / 100` unités de la monnaie, gardées par l'expédition.
  4. **Soins automatiques** (s'il n'est pas tombé) : si `radiation ≥ sante_max × auto_antirad_threshold` et qu'il reste un anti-rad, il en utilise un ; puis si `sante ≤ sante_max_effective × auto_heal_threshold` et qu'il reste une trousse, il en utilise une. Au plus un de chaque par tour (en plus des soins pendant un combat). Entrées `antirad_used`, `healed`.
  Ordre des tirages d'un tour : rencontre, tirages de la rencontre (ennemi, table, événement, quantités), piles, puis une variante de journal par entrée, au moment où l'entrée est créée (§ 11.6).

#### 11.3.1 Combat d'exploration

Un échange par seconde, au plus `combat_max_seconds` échanges :
1. le résident frappe : `1 000 + 100 × aptitude_effective(combat_aptitude) + (min + max) × 500` de son arme (§ 10.3) ; si l'ennemi est à 0 (santé de départ `health × 1 000`), victoire ;
2. l'ennemi frappe : `dps_ennemi` (§ 11.1) ; si la santé du résident atteint 0, il tombe ;
3. si `sante ≤ sante_max_effective × auto_heal_threshold` et qu'il reste une trousse, il en utilise une (au plus une par échange).

Victoire : `grant_xp(xp_reward)`, tirage de la table `loot` de l'ennemi si elle existe, entrée `combat_won`. Au bout de `combat_max_seconds` sans vainqueur, l'ennemi s'enfuit (pas d'expérience), entrée `combat_fled`. Le résultat doit être celui de cette suite d'échanges ; l'implémentation peut la calculer par segments (sans boucle par seconde), le test compare les deux.

#### 11.3.2 Chute

Un explorateur à 0 tombe (`ResidentDied`, `place: outside`), l'expédition passe à `fallen` (son butin est gardé), entrée de journal `fell`, événement `ExplorerFell { resident }`. Réanimé, il rentre (`returning`, durée de § 11.4 calculée au moment de la chute). Corps retiré (`DismissFallen`) : l'expédition est effacée, son butin et ses soins perdus.

### 11.4 Exploration : retour et arrivée

- `RecallExplorer { resident }` : l'expédition passe à `returning { arrives_at }` avec
  ```
  duree_retour = (now − started) × return_ratio / 10 000        (ms, vers le haut)
  ```
  (pack `base` : la moitié du temps passé dehors). Pendant le retour, aucun tour. Entrée `recalled`, événement `ExplorerRecalled { resident, arrives_at }`.
- Arrivée (`now ≥ arrives_at`) : le butin est reçu (ressources plafonnées, objets par `receive`, plans par `grant_plan`), les soins non utilisés reviennent au stock, le résident revient au sas (`away: None`, non affecté), entrée `returned`, événement `ExplorerReturned { resident }`. L'expédition passe à `returned` et reste dans l'état (journal et bilan pour l'interface) jusqu'à `ClearExpeditionReport { resident }` ou jusqu'à la prochaine sortie du résident.
- L'exploration ne s'arrête jamais d'elle-même : seuls le rappel ou la chute l'arrêtent.

### 11.5 Hors ligne

- Expéditions et quêtes avancent hors ligne : chaque pas grossier joue tous les tours dus, avec les mêmes règles et les mêmes tirages qu'en jeu (les combats de l'extérieur ne sont pas des incidents de l'abri : ils ont lieu hors ligne).
- Ce qui diffère hors ligne : dans les quêtes, pas de coup critique (aucune commande) et les soins automatiques de § 11.8 s'appliquent ; les dialogues prennent leur option par défaut à l'échéance (§ 11.7), comme en jeu sans choix du joueur.
- `OfflineReport` ajoute `explorers_returned` (résident, piles et objets rapportés), `explorers_fallen` et `quests` (quête, réussie, échouée ou abandonnée).
- Le budget de `bench_offline` comprend un abri avec explorateurs et quêtes (T4.16) : 24 h d'un explorateur = 1 440 tours.

### 11.6 Journal (P-302)

- Chaque expédition garde au plus `journal_max_entries` entrées (les plus anciennes sont retirées, `dropped` compte les retirées). Une entrée : `{ round, kind, variant, params }`.
- `kind` : `departed`, `combat_won`, `combat_fled`, `fell`, `found_item`, `found_plan`, `found_resource`, `healed`, `antirad_used`, `recalled`, `returned`, ou `event` (avec l'identifiant de l'événement). Les textes sont des **modèles de phrases** : pour chaque genre, `journal.json` donne une liste de clés de localisation (variantes) ; un événement d'exploration a sa propre liste.
- À la création d'une entrée, la variante est tirée (`range(0, nombre de variantes)`). `params` donne les valeurs à insérer : `resident` (prénom), `enemy`, `item`, `resource` (clés de nom), `amount`, `hours`. Chaque entrée a `resident` et `hours` ; `enemy` : `combat_won`, `combat_fled`, `fell` en combat ; `item` : `found_item`, `found_plan` ; `resource` et `amount` : `found_resource` ; `amount` : `healed`, `antirad_used`. Le butin d'un ennemi, les ressources d'un événement et les trousses d'un combat n'ont pas d'entrée propre (Q-124). Godot affiche `tr(variante)` avec ces valeurs (`{resident}`, `{enemy}`…), les clés de nom étant traduites ; le core ne produit aucun texte.
- Les textes du pack `base` sont originaux, au moins 3 variantes par genre, en `fr` et `en`.

### 11.7 Bureau du responsable et quêtes (P-304, P-305)

- **Bureau** : salle qui a le champ `quest_office` (`slots` par niveau : nombre d'équipes en quête en même temps). Champ général de salle `max_count` : nombre maximal de salles de ce type (le bureau : 1) ; `BuildRoom` au-delà : `room_limit_reached` (dès que le nombre de salles de ce type atteint `max_count`, même si la nouvelle fusionnerait : Q-125).
- **Lieux** (`locations/<id>.json`) : position sur la carte (`map: [x, y]`, de 0 à 100) et durée du trajet `travel_seconds`.
- **Quêtes** (`quests/<id>.json`) : lieu, taille d'équipe (1 à 3), conditions (`requires` : population maximale atteinte, niveau du bureau, quêtes faites), répétition (`repeat_after_hours`, `null` : une seule fois), suite de **salles de quête** (dialogue facultatif, ennemis, table de butin) et récompenses.
- Une quête est **disponible** si un bureau existe, si ses conditions sont remplies, si elle n'est pas en cours, et si elle n'a jamais été faite ou est répétable et `now ≥ dernière réussite + repeat_after_hours`. Requête `available_quests`.
- `StartQuest { quest, team, medkits }` : crée une équipe `QuestTeam { id: TeamId, quest, members, medkits, phase, loot }` (`TeamId` du compteur `next_id`, membres dans l'ordre donné = ordre des places), les membres sortent (§ 11.0). Événement `QuestStarted { team, quest }`.
- **Déroulé** (système `quests`, équipes par identifiant croissant ; plusieurs transitions possibles dans un même pas ; chaque phase commence à l'instant de l'échéance précédente, pas à la fin du pas, Q-126) :
  1. `outbound { arrives_at: départ + travel_seconds }` ;
  2. pour chaque salle de quête, dans l'ordre : `dialogue` (s'il y en a un), puis `combat` (s'il y a des ennemis et qu'un effet ne l'a pas sauté), puis tirage de la table de la salle (fortune moyenne de l'équipe), puis `walking { until: now + room_walk_seconds }` vers la salle suivante (sauf après la dernière) ;
  3. `returning { arrives_at: now + travel_seconds, outcome }` ;
  4. arrivée : membres vivants au sas, corps des membres tombés pendant la quête au sas (`place: None`), soins restants au stock. Si `outcome` est `completed` : récompenses (`resources` plafonnées, `xp` par membre vivant, objets et plans), butin des salles reçu, quête notée (`GameState::quests_done` : nombre de réussites, instant de la dernière), événement `QuestCompleted { team, quest }`. Si `abandoned` : butin des salles reçu, pas de récompense, `QuestAbandoned`.
- **Dialogue** : l'équipe attend un choix (`QuestChoose { team, option }`) au plus `dialogue_timeout_seconds` ; à l'échéance, l'option `default` est prise. Une option peut avoir un test `{ aptitude, difficulty }` :
  ```
  chance = 5 000 + (meilleure_aptitude_effective − difficulty) × 1 000      (Bp, bornée entre 500 et 9 500)
  ```
  (meilleure valeur parmi les membres vivants), tirée par `roll_bp` ; sans test, réussite. Les effets de `success` ou `failure` s'appliquent : `skip_combat`, `add_enemies`, `resources`, `loot`, `xp` (par membre vivant), `damage` (par membre vivant, peut faire tomber). Événement `QuestDialogueResolved { team, option, success }`.
- `AbandonQuest { team }` : passe à `returning { outcome: abandoned }` (durée `travel_seconds`) depuis n'importe quelle phase sauf le retour. Événement `QuestAbandoned` à l'arrivée.
- **Équipe décimée** : si tous les membres sont tombés, la quête échoue aussitôt (`QuestFailed { team, quest }`), le butin est perdu, l'équipe est effacée ; les tombés restent dehors (`place: outside`) ; chacun, réanimé, rentre seul (`returning` de durée `travel_seconds`, expédition sans butin ; cette expédition, en `fallen`, existe dès l'échec et compte dans `max_explorers`, Q-130).
- Un membre tombé pendant la quête reste lié à l'équipe (`place: quest { team }`) ; réanimé pendant la quête, il la rejoint avec sa santé pleine (dans un combat, sa prochaine attaque est à `now + intervalle`).

### 11.8 Combat de quête et coup critique (P-306, P-307)

- **Combattants** : les membres vivants (ordre des places) et les ennemis de la salle (ordre de la définition, `count` exemplaires chacun, santé `health × 1 000`). Le combat commence à `t0 = now` ; chaque combattant a une prochaine attaque : `t0 + intervalle`. À chaque pas, toutes les attaques d'instant `≤ now` sont jouées par instant croissant ; à égalité, les membres (ordre des places) avant les ennemis (ordre). Après une attaque, la suivante est à `instant + intervalle`.
- **Membre** :
  ```
  intervalle = attack_base_ms × 100 / (100 + aptitude_effective(attack_aptitude) × attack_aptitude_weight)     (vers le haut, minimum min_attack_ms)
  degats     = range(min_arme, max_arme + 1) × 1 000 + aptitude_effective(damage_aptitude) × damage_per_aptitude     (milli-points)
  ```
  sans arme : `unarmed_damage`. Cible : celle choisie par `QuestTarget { team, enemy }` si elle est vivante, sinon le premier ennemi vivant. Coup critique armé : `degats × multiplicateur / 10 000`.
- **Ennemi** : `intervalle = attack_interval_seconds` ; cible : le membre vivant de place `index_ennemi mod membres_vivants` ; `degats = range(min, max + 1) × 1 000 × 100 / (100 + aptitude_effective(defense_aptitude) × defense_aptitude_weight)` (vers le bas). Un membre à 0 tombe (§ 11.7).
- **Fin** : tous les ennemis à 0 : victoire, chaque membre vivant gagne la somme des `xp_reward` des ennemis de la salle (`grant_xp`) ; tous les membres tombés : équipe décimée.
- **Soins** : `QuestUseMedkit { team, resident }` (trousses de l'équipe, effet de § 9.7) à tout moment de la quête. Hors ligne seulement, après chaque attaque ennemie, le membre touché utilise une trousse de l'équipe si `sante ≤ sante_max_effective × auto_heal_threshold`.
- **Coup critique** : chaque membre a une jauge (`Bp`, 0 à 10 000). À chacune de ses attaques sans critique, `jauge = min(10 000, jauge + crit_base + aptitude_effective(crit_aptitude) × crit_per_aptitude)`. Pleine, elle le reste ; `crit_ready_at` = instant où elle s'est remplie, événement `CriticalReady { team, resident }`.
  `QuestCritical { team, resident }` à l'instant `t` (temps de jeu, précision du pas) :
  ```
  phase     = (t − crit_ready_at) mod crit_cycle_ms
  ecart     = |phase − crit_cycle_ms / 2|
  qualite   = 10 000 − ecart × 10 000 / (crit_cycle_ms / 2)                                  (Bp, vers le bas)
  multiplicateur = crit_max_multiplier                       si ecart ≤ crit_perfect_ms
                 = crit_min_multiplier + (crit_max_multiplier − crit_min_multiplier) × qualite / 10 000   sinon
  ```
  La prochaine attaque du membre est multipliée, la jauge repart à 0. Événement `CriticalArmed { team, resident, multiplier, perfect }`. L'interface dessine l'indicateur à partir de `crit_ready_at` et `crit_cycle_ms` (requête `critical_window`) : le cercle est au plus juste à mi-cycle.
  Pack `base` : cycle 1,2 s, parfait à ± 0,1 s, de × 1,5 à × 3. Exemple : `t − crit_ready_at = 900 ms`, phase 900, écart 300, qualité `10 000 − 300 × 10 000 / 600 = 5 000`, multiplicateur `15 000 + 15 000 × 5 000 / 10 000 = 22 500` (× 2,25).

### 11.9 Accélérateur (P-308)

- Ressource `rules.accelerator.resource` (`base:accelerator`), gagnée seulement en jeu (butin, récompenses de quête, objectifs et caisses en phase 5).
- `UseAccelerator { target }` termine aussitôt une attente : `target` est `{ "expedition": résident }` (retour d'une expédition), `{ "team": équipe }` (trajet aller ou retour, ou marche entre deux salles ; pas un combat ni un dialogue) ou `{ "craft": salle }` (chantier d'atelier en cours : un chantier en pause ou fini n'a rien à attendre, Q-127).
  ```
  cout = max(1, ⌈temps_restant / (seconds_per_unit × 1 000)⌉)      (unités)
  ```
  Effet : l'échéance devient `now` (traitée au pas suivant) ; un chantier passe à `elapsed = cycle`. Événement `AcceleratorUsed { cost }`. Pack `base` : 1 unité par tranche de 30 min commencée.

### 11.10 Ordre, commandes et événements

- Emplacement 10 `exploration` : pour chaque expédition, arrivée éventuelle, puis tours dus. Emplacement 11 `quests` : pour chaque équipe, transitions et combat. Les deux tournent hors ligne.

| Commande | Erreurs, dans l'ordre des vérifications | Événements |
|---|---|---|
| `StartExploration { resident, medkits, antirads }` | `exploration_disabled` (pas de `exploration.json`), `unknown_resident`, `resident_is_child`, `resident_pregnant`, `resident_away`, `exploration_limit` (`max_explorers` expéditions hors `returned`), `carry_limit` (plus de `max_carried` de chaque), `not_enough_resource` | `ExplorationStarted { resident }` |
| `RecallExplorer { resident }` | `unknown_resident`, `not_exploring`, `already_returning` | `ExplorerRecalled { resident, arrives_at }` |
| `ClearExpeditionReport { resident }` | `no_report` | — |
| `StartQuest { quest, team, medkits }` | `unknown_quest`, `no_quest_office`, `quest_unavailable`, `quest_slots_full`, `invalid_team` (vide, trop grande, doublon), puis pour chaque membre `unknown_resident`, `resident_is_child`, `resident_pregnant`, `resident_away`, puis `carry_limit`, `not_enough_resource` | `QuestStarted { team, quest }` |
| `QuestChoose { team, option }` | `unknown_team`, `no_dialogue`, `unknown_option` | `QuestDialogueResolved { team, option, success }` |
| `QuestTarget { team, enemy }` | `unknown_team`, `not_in_combat`, `unknown_enemy` (index hors de la liste ou ennemi à 0) | — |
| `QuestUseMedkit { team, resident }` | `unknown_team`, `not_in_team`, `not_injured`, `no_medkit_left` | `MedkitUsed { resident, healed }` |
| `QuestCritical { team, resident }` | `unknown_team`, `not_in_team`, `not_in_combat`, `critical_not_ready` | `CriticalArmed { team, resident, multiplier, perfect }` |
| `AbandonQuest { team }` | `unknown_team`, `quest_returning` | (à l'arrivée) `QuestAbandoned { team, quest }` |
| `UseAccelerator { target }` | `unknown_target`, `accelerator_disabled` (mode, § 12.5), `nothing_to_accelerate`, `not_enough_resource` | `AcceleratorUsed { cost }` |
| `BuildRoom` (complétée) | … `room_limit_reached` après `room_locked` | inchangés |
| `ReviveResident` (complétée) | inchangées ; un tombé dehors rentre (§ 11.0) | `ResidentRevived` |

Événements des systèmes : `ExplorerFell`, `ExplorerReturned`, `CombatEnded { team, victory, enemies }` (`enemies` : ennemis vaincus de la salle), `CriticalReady`, `QuestCompleted`, `QuestFailed`, `QuestRoomReached { team, room }` ; en phase 5 (compteurs, § 12.4), `ExplorationRoundPlayed { resident, victory }` à chaque tour joué.

`AssignResident` et `SwapResident` d'un résident dehors : `resident_away`, juste après `unknown_resident` (Q-123).

### 11.11 Sauvegarde (`save_version` 4)

Nouveaux champs (défaut de la migration 3 → 4) : `Resident::away: Option<Away>` (`null`, aussi pour les résidents tombés) ; `Fallen::place` accepte `outside` et `quest { team }` ; `GameState::expeditions: BTreeMap<ResidentId, Expedition>` (`{}`), `quest_teams: BTreeMap<TeamId, QuestTeam>` (`{}`), `quests_done: BTreeMap<ContentId, QuestRecord>` (`{}`). Les combats (santé des ennemis, prochaines attaques, jauges, cible choisie) et les journaux font partie de l'état sauvegardé.

### 11.12 Valeurs du pack `base` (phase 4)

`rules.outside` : `max_explorers` 20, `max_carried` 15, `return_ratio` 0,5, `auto_heal_threshold` 0,35, `auto_antirad_threshold` 0,40, `journal_max_entries` 100, `loot_fortune_weight` 3.

`exploration.json` : `round_seconds` 60, `combat_aptitude` `vigor`, `combat_max_seconds` 120, `rad_per_round` 0,8, `rad_aptitude` `stamina`, `rad_aptitude_weight` 8, `find_aptitude` `acuity`, `find_aptitude_weight` 4, `cells` `[1, 4]`, `cells_aptitude` `fortune`, `cells_aptitude_weight` 5 ; poids : calme 58, combat 12, trouvaille 22, événement 8 ; tables : `explore_early` dès 0 h, `explore_mid` dès 4 h, `explore_late` dès 12 h.

Exemple : endurance 5, `0,8 × 100 / 140 = 571` milli-points de radiation par tour, 34,3 points par heure.

`rules.quests` : `room_walk_seconds` 15, `dialogue_timeout_seconds` 30, `attack_base_seconds` 2, `min_attack_seconds` 0,3, `attack_aptitude` `dexterity`, `attack_aptitude_weight` 5, `damage_aptitude` `vigor`, `damage_per_aptitude` 0,2, `defense_aptitude` `stamina`, `defense_aptitude_weight` 2, `unarmed_damage` `[1, 2]`, `max_carried` 15, `crit_base` 0,15, `crit_aptitude` `fortune`, `crit_per_aptitude` 0,015, `crit_cycle_seconds` 1,2, `crit_perfect_seconds` 0,1, `crit_min_multiplier` 1,5, `crit_max_multiplier` 3.

`rules.accelerator` : `resource` `accelerator`, `seconds_per_unit` 1 800. Ressource `base:accelerator` : `base_capacity` 50.

Bureau : `base:warden_office`, Bureau du responsable, catégorie `special`, déblocage 16, coût 500 / 0, `max_count` 1, non fusionnable, 0 résident, amélioration 5 000 / 15 000, énergie 4 / 5 / 6, `quest_office.slots` `[1, 2, 3]`, incidents aléatoires : incendie 1, rats 1.

Ennemis (exploration : poids et heures minimales) :

| Identifiant | Nom provisoire | Santé | Dégâts | Intervalle (s) | XP | Poids | Dès (h) |
|---|---|---|---|---|---|---|---|
| `base:feral_dog` | Chien errant | 12 | 1 – 1 | 1,6 | 8 | 30 | 0 |
| `base:scavenger` | Pilleur | 20 | 1 – 2 | 2,0 | 12 | 25 | 0 |
| `base:burrower` | Fouisseur | 30 | 1 – 3 | 1,8 | 18 | 20 | 2 |
| `base:rust_crawler` | Rampeur rouillé | 45 | 3 – 6 | 2,2 | 25 | 15 | 4 |
| `base:marauder` | Maraudeur | 60 | 4 – 8 | 2,0 | 35 | 10 | 8 |
| `base:ash_stalker` | Rôdeur des cendres | 90 | 6 – 10 | 1,8 | 55 | 6 | 14 |
| `base:warlord` | Chef de bande | 150 | 8 – 14 | 2,4 | 90 | 3 | 24 |

Événements d'exploration (poids, dès, effets) : `base:abandoned_cache` Cache abandonnée (30, 0 h, piles 10 à 30), `base:rad_storm` Orage chargé (20, 1 h, radiation 5), `base:friendly_trader` Marchand de passage (20, 0 h, expérience 20), `base:old_clinic` Vieux dispensaire (15, 2 h, soin 15), `base:collapsed_tunnel` Tunnel effondré (15, 3 h, dégâts 8).

Tables de butin (poids sur 100, un tirage) :
- `base:explore_early` : rien 40, table `junk_common` 30, arme commune 8, tenue commune 6, trousse 1 : 6, anti-rad 1 : 5, ferraille 2 à 6 : 5 ;
- `base:explore_mid` : rien 30, `junk_common` 25, `junk_rare` 10, arme commune 8, arme rare 4, tenue commune 6, tenue rare 3, table `plans_rare` 2, trousse 1 : 6, anti-rad 1 : 6 ;
- `base:explore_late` : rien 20, `junk_common` 18, `junk_rare` 15, arme rare 10, tenue rare 8, arme légendaire 2, tenue légendaire 2, `plans_rare` 4, `plans_legendary` 1, trousse 1 : 8, anti-rad 1 : 8, accélérateur 1 : 4 ;
- `base:junk_common` : chaque débris commun, poids 1 ; `base:junk_rare` : chaque débris rare, poids 1 ;
- `base:plans_rare`, `base:plans_legendary` : le plan de chaque recette de ce rang, poids 1.

Lieux (position, trajet) : `base:dry_well` Puits asséché (20, 70 ; 900 s), `base:radio_mast` Antenne relais (45, 30 ; 1 500 s), `base:sealed_depot` Dépôt scellé (70, 60 ; 2 100 s), `base:rail_yard` Gare de triage (30, 15 ; 2 700 s), `base:dam` Barrage (85, 20 ; 3 600 s).

Quêtes :

| Identifiant | Nom provisoire | Lieu | Équipe | Conditions | Salles (ennemis) | Récompenses | Répétition |
|---|---|---|---|---|---|---|---|
| `base:first_steps` | Premiers pas | puits | 1 | bureau 1 | 2 chiens ; 1 pilleur (table `explore_early`) | 150 piles, 50 XP, tenue de randonnée | non |
| `base:supply_run` | Ravitaillement | puits | 2 | bureau 1 | 2 pilleurs ; 2 chiens | 200 piles, 60 XP, table `explore_early` | 8 h |
| `base:lost_signal` | Signal perdu | antenne | 2 | `first_steps` | 2 pilleurs ; dialogue (charme 8 : sans combat, sinon 2 fouisseurs de plus) + 1 fouisseur ; 1 rampeur | 400 piles, 120 XP, plan `revolver` | non |
| `base:sealed_depot` | Le dépôt scellé | dépôt | 3 | bureau 2, population 25, `lost_signal` | 3 fouisseurs ; 2 rampeurs ; dialogue (savoir 9 : table `explore_mid`) ; 2 maraudeurs | 900 piles, 250 XP, veste matelassée, table `explore_mid` | non |
| `base:rail_yard` | Les wagons oubliés | gare | 3 | bureau 2, population 30 | 2 maraudeurs ; 3 rampeurs ; 1 rôdeur ; 2 maraudeurs | 1 200 piles, 300 XP, plan `carbine` | non |
| `base:dam_gates` | Les vannes du barrage | barrage | 3 | bureau 3, population 40, `sealed_depot`, `rail_yard` | 2 rôdeurs ; 3 maraudeurs ; dialogue (vigueur 10 : dégâts 10 sinon) ; 2 rôdeurs ; 1 chef de bande + 2 maraudeurs | 3 000 piles, 800 XP, plan `storm_lance`, 3 accélérateurs | non |

### 11.13 Avertissement avant un départ (R.33)

`rules.risk` donne les seuils d'un avertissement affiché avant une expédition ou une quête. Il n'interdit rien et ne change rien à la simulation.

| Raison | Expédition | Quête |
|---|---|---|
| `low_level` | niveau sous `min_level` | niveau sous le niveau conseillé de la quête |
| `low_health` | santé sous la part `min_health` du maximum | idem |
| `few_medkits` | moins de `min_medkits` trousses emportées | moins de `quest_min_medkits` pour l'équipe |
| `few_antirads` | moins de `min_antirads` anti-rad | sans objet |
| `unarmed` | pas d'arme équipée (si le pack a des objets) | idem |
| `short_team` | sans objet | moins de membres que `team_size` |

Chaque raison présente compte une fois son poids (`weights`), quel que soit le nombre de membres concernés ; un poids nul la retire. Aucune raison : départ sûr. Score au moins égal à `high_score` : risque élevé, que l'interface fait confirmer. Sinon : simple avertissement. Sans règles de soins, les trousses et anti-rad ne comptent pas.

## 12. Phase 5 — Compléments — SPÉCIFIÉ

Animaux, robots de service, caisses, objectifs et succès, mode Survie, visiteur rare, améliorations de la porte, saisons, notifications. **Rien ne s'achète** : tout ce qui se gagne ici vient du jeu (objectifs, quêtes, butin, saisons, visiteur). Règles communes : § 9.0. Format : `docs/DATA_FORMAT.md` § 15.

### 12.1 Animaux (P-401)

- Un animal est un objet de genre `pet` (§ 10.1) avec un bonus : `pet: { bonus, value: [min, max] }` (fractions). À la réception, la valeur est tirée une fois (`range(min, max + 1)` en `Bp`) et gardée par l'instance (`Item::bonus`). Un animal rangé compte dans l'inventaire.
- Un résident adulte a au plus un animal : emplacement `pet` (`EquipItem`, `UnequipItem { slot: pet }`, mêmes règles que § 10.3). `ScrapItem` sur un animal le relâche (sa `scrap_value`, 0 dans `base`).
- Effets de l'animal d'un résident, avec `v` sa valeur (`Bp`) ; un multiplicateur `(10 000 + v) / 10 000` ou un diviseur `10 000 / (10 000 + v)` est appliqué au point indiqué, arrondi comme la valeur qu'il modifie (§ 0) :

| `bonus` | Effet | Point d'application |
|---|---|---|
| `xp_gain` | × | montant de `grant_xp` (§ 9.1) |
| `max_health` | × | `gain_sante` du passage de niveau (§ 9.1) |
| `production_speed` | ÷ | durée du cycle de sa salle (§ 4.1), avec `v_moyen` = Σ `v` de ce bonus des résidents présents / résidents présents (vers le bas) ; minimum 1 000 ms gardé |
| `crafting_speed` | ÷ | durée du chantier de son atelier (§ 10.5), même moyenne |
| `training_speed` | ÷ | `duree_point` (§ 9.3) |
| `damage` | × | dégâts infligés : incident (§ 6.2), exploration (§ 11.3.1), quête (§ 11.8) |
| `damage_resist` | ÷ | dégâts reçus : incident, exploration, quête |
| `explore_find` | × | `trouvaille_ajustee` (§ 11.3) |
| `explore_cells` | × | piles trouvées par tour (§ 11.3) |
| `return_speed` | ÷ | `duree_retour` (§ 11.4) |
| `radiation_resist` | ÷ | radiation reçue : soif (§ 2.4), tours d'exploration (§ 11.3) |
| `child_rarity` | × | poids des raretés de rang ≥ 1 d'un enfant (§ 9.4) ; `v` = le plus grand entre l'animal de la mère à la naissance et celui du père au début de la grossesse (gardé par `Pregnancy::father_pet_bonus`) |

- Sources : caisse d'animal (§ 12.3), butin (`item_rarity` de genre `pet`), récompenses.

### 12.2 Robots de service (P-402)

- Un robot (`robots/<id>.json`) a : santé, période de collecte, dégâts par seconde contre les incidents, coût de réparation, exploration (piles par tour, durée maximale). Instances : `GameState::robots: BTreeMap<RobotId, Robot { def, health, place }>` (`RobotId` du compteur `next_id`). Au plus `rules.robots.max_count` robots ; un robot reçu au-delà est converti en `robot_fallback_cells` piles.
- `place` : `idle` (rangé, hors inventaire), `floor(n)` (au plus un robot par étage), `exploring { started, rounds, cells, phase }`, `broken`.
- `PlaceRobot { robot, floor }` (`floor: null` : ranger) ; `SendRobot { robot }`, `RecallRobot { robot }` ; `RepairRobot { robot }` (coût `repair_cost`, santé pleine, place `idle`).
- **Collecte** (emplacement 3, sous-étape `robots`, en jeu seulement : hors ligne la collecte est déjà automatique) : toutes les `collect_interval_seconds` (contrôle périodique de § 9.0), chaque robot placé collecte **une** salle de son étage, la salle prête de colonne la plus petite, comme `Collect` (`take_output` : bonus de monnaie tiré, expérience des résidents présents). Événement `ProductionCollected` habituel.
- **Incidents** (emplacement 9 `combat`, une fois par seconde, après les résidents) : un robot placé dont l'étage a une salle en incident combat dans la plus à gauche : il inflige `combat_dps` (même s'il n'y a aucun résident) et reçoit `damage_per_second` de l'incident (× mode, § 12.5). À 0, il est cassé (`broken`, événement `RobotBroken { robot }`). Un robot ne gagne pas d'expérience et ne compte pas dans la population.
- **Exploration** : comme § 11.3, mais un tour ne fait que ramasser `range(cells[0], cells[1] + 1)` piles (aucune rencontre, pas de radiation). Au bout de `max_hours`, le robot rentre seul (`returning`, durée `max_hours × return_ratio`) ; `RecallRobot` le fait rentrer avant (durée de § 11.4). À l'arrivée, les piles vont au stock, le robot est `idle`. Hors ligne compris.

### 12.3 Caisses (P-403)

- Une caisse (`crates/<id>.json`) a un nombre de cartes `cards`, une table de butin et une garantie facultative `{ min_rank, table }`. `GameState::crates` compte les caisses possédées par type.
- Recevoir une caisse (objectif, succès, quête, saison, visiteur, butin `crate`) : `crates[type] += count`, événement `CrateReceived { crate, count, source }`.
- `OpenCrate { crate }` : `cards` tirages de la table (fortune 0, § 11.2) ; si aucune carte n'a un résultat de rang ≥ `min_rank`, la dernière carte est retirée dans la table de garantie. Les résultats sont donnés aussitôt : ressources plafonnées, objets et animaux par `receive`, plans par `grant_plan`, résidents par `arrive(crate, rareté de l'entrée)` (sans place : `resident_fallback_cells` piles), robots (limite : piles), caisses (ajoutées, pas ouvertes). Événement `CrateOpened { crate, cards }` (résultats dans l'ordre des cartes).

### 12.4 Objectifs et succès (P-404, P-410)

**Compteurs.** `GameState::stats: BTreeMap<StatKey, u64>` compte, depuis le début de la partie, ce que mesurent les objectifs. Une clé est un genre, éventuellement précisé par un identifiant (`rooms_built` et `rooms_built:base:kitchen` augmentent ensemble). Les compteurs sont mis à jour à partir des événements :

| Genre | Événement | Augmente de |
|---|---|---|
| `collected:<ressource>` | `ProductionCollected` | quantité ajoutée au stock, en unités (vers le bas) |
| `rooms_built[:<type>]` | `RoomBuilt` | 1 |
| `rooms_upgraded[:<type>]` | `RoomUpgraded` | 1 |
| `incidents_resolved[:<type>]` | `IncidentResolved` | 1 |
| `rushes_succeeded` | `RushSucceeded` | 1 |
| `level_ups` | `ResidentLeveledUp` | 1 |
| `arrivals[:<source>]` | `ResidentArrived` | 1 |
| `aptitude_points[:<aptitude>]` | `AptitudeTrained` | 1 |
| `medkits_used` | `MedkitUsed` | 1 |
| `revives` | `ResidentRevived` | 1 |
| `items_crafted` | `CraftCollected` | 1 |
| `items_scrapped` | `ItemScrapped` | 1 |
| `explore_rounds` | `ExplorationRoundPlayed { resident, victory }` (un par tour joué, § 11.3) | 1 |
| `enemies_defeated` | `CombatEnded { victory: true }` (quête : ennemis de la salle) et `ExplorationRoundPlayed { victory: true }` (1) | ennemis vaincus |
| `quests_completed[:<quête>]` | `QuestCompleted` | 1 |
| `crates_opened` | `CrateOpened` | 1 |
| `visitors_caught` | `VisitorCaught` | 1 |

Les événements d'un pas sont lus par la sous-étape `stats` (emplacement 12), ceux d'une commande juste après son exécution par `Simulation::apply`. Hors ligne, les événements des pas sont lus avant d'être jetés : les compteurs avancent.

**Objectifs quotidiens.** `rules.objectives.slots` emplacements (3 dans `base`). Un emplacement vide est rempli à la sous-étape `objectives` : tirage (`pick_weighted`) parmi les objectifs `daily` dont `min_population ≤ max_population_reached`, dont la saison est active si elle est nommée, et qui ne sont pas déjà dans un autre emplacement ; cible `target_range[0] + target_step × range(0, (target_range[1] − target_range[0]) / target_step + 1)` ; départ = valeur actuelle du compteur. Progrès = compteur − départ. Atteint : événement `ObjectiveCompleted { slot }` (une fois).
- `ClaimObjective { slot }` : récompense (ressources plafonnées et × mode, caisses, table de butin), puis nouveau tirage de l'emplacement. Événement `ObjectiveClaimed { slot, objective }`.
- `RerollObjective { slot }` : nouveau tirage si `now ≥ reroll_ready_at` ; puis `reroll_ready_at = now + reroll_cooldown_seconds` (24 h de jeu dans `base`).

**Succès.** Les objectifs `achievement` ont une cible fixe ; à la sous-étape `achievements`, chaque succès non obtenu dont le compteur atteint la cible est obtenu (`GameState::achievements`), sa récompense donnée, événement `AchievementUnlocked { achievement }`. Les succès sont internes au jeu (aucune plateforme tierce).

### 12.5 Modes de jeu et mode Survie (P-405)

- `modes.json` liste les modes et leurs modificateurs ; `default` est le mode par défaut. Le mode est choisi à la nouvelle partie (`Simulation::new_game(registry, seed, NewGameOptions { mode })`, pont `new_game(seed, mode)`) et ne change plus (`GameState::mode`, `None` = mode par défaut).
- Modificateurs (multiplicateurs en `Bp`, 10 000 = neutre) et leur point d'application :

| Modificateur | Effet |
|---|---|
| `revive_allowed` (bool) | faux : un résident à 0 disparaît définitivement (comportement sans `rules.revive`) ; `ReviveResident` : `revive_disabled` |
| `incident_chance`, `raid_chance` | × la chance du tirage (§ 6.1), bornée à 10 000 |
| `incident_damage` | × `damage_per_second` des incidents (résidents et robots) |
| `enemy_damage` | × dégâts des ennemis (exploration et quêtes) |
| `consumption` | × nourriture et eau consommées par résident (§ 2.3) |
| `rush_fail_bonus` (fraction) | + au risque d'accélération avant la borne (§ 4.4) |
| `accelerator_allowed` (bool) | faux : `UseAccelerator` refusé (`accelerator_disabled`) |
| `reward` | × les piles des récompenses d'objectifs et du visiteur |

- Pack `base` : `normal` (neutre) et `survival` (pas de réanimation, incidents et raids × 1,5, dégâts des incidents × 1,5, ennemis × 1,25, consommation × 1,25, accélération + 0,10, accélérateur permis, récompenses × 1,5).
- L'interface d'une partie en Survie n'a qu'un emplacement de sauvegarde, sans chargement manuel (Godot) ; le core n'en sait rien.

### 12.6 Visiteur rare (P-406)

- En jeu seulement (pas hors ligne, pas pendant un raid, pas pendant `incident_grace`) : toutes les `check_interval_seconds`, s'il n'y a pas de visiteur, tirage `roll_bp(chance)` avec
  ```
  chance = chance_base + fortune_moyenne × chance_per_fortune      (Bp ; fortune moyenne des présents, vers le bas)
  ```
  puis une salle tirée uniformément parmi celles qui ont au moins un résident présent. `GameState::visitor = { room, leaves_at: now + stay_seconds }`, événement `VisitorAppeared { room }`.
- `CatchVisitor { room }` avant `leaves_at` : piles `range(cells[0], cells[1] + 1) × (100 + fortune_moyenne × cells_fortune_weight) / 100`, × `reward` du mode, × `visitor_reward` des saisons actives ; puis `roll_bp(crate_chance)` : une caisse `crate`. Événement `VisitorCaught { cells, crate }`.
- À `leaves_at`, le visiteur part : `VisitorLeft`.

### 12.7 Améliorations de la porte (P-407)

- Le sas peut avoir le champ `door: { health: [n1, n2, n3] }`. S'il l'a, `UpgradeRoom` sur le sas est permis (coût `upgrade_cost × 1`, § 1.4) au lieu de `not_upgradable` (§ 5.x), mais refusé pendant un raid (`incident_in_progress`). La santé de la porte au début d'un raid est `door.health[niveau]` (au lieu de `rules.door_health`).
- Pack `base` : santé 300 / 600 / 1 000, amélioration 2 500 / 7 500.

### 12.8 Saisons (P-408)

- Le core n'a pas d'horloge : Godot envoie la date locale par `SetCalendarDate { year, month, day }` au lancement, après chaque rattrapage et au changement de jour. Date invalide (mois 1 à 12, jour selon le mois, années bissextiles, année 2000 à 2999) : `invalid_date`. `GameState::calendar` garde la dernière date. Sans date, aucune saison n'est active.
- Une saison (`seasons/<id>.json`) va de `start` à `end` (`"MM-DD"`, inclus ; `start > end` passe le nouvel an). **Occurrence** : l'année de son début (pour une date de janvier d'une saison qui passe le nouvel an, l'année précédente).
- À chaque `SetCalendarDate`, pour chaque saison (ordre des identifiants) : devenue active, événement `SeasonStarted { season }` ; devenue inactive, `SeasonEnded { season }`. Quand une saison est active, si son occurrence n'est pas dans `GameState::season_gifts`, elle y est ajoutée et donne son cadeau (caisses, `CrateReceived { source: season }`) et ses thèmes (possédés définitivement, § 10.7).
- Pendant une saison active : ses objectifs (`season` nommée) entrent dans le tirage, `visitor_reward` multiplie les piles du visiteur, `decor` est une clé lue par Godot (décorations, aucun effet de règle).
- Pack `base` : `harvest_festival` Fête des récoltes (10-20 au 11-05, une caisse de ravitaillement, visiteur × 2), `longest_night` Nuit la plus longue (12-15 au 01-05, deux caisses de ravitaillement et une caisse d'animal, thème `lanterns`), `spring_return` Retour du printemps (03-15 au 04-05, une caisse d'animal, objectifs de saison).

### 12.9 Notifications (P-409)

- Requête du core `notification_forecast(state, registry) -> Vec<Forecast { delay, kind, subject }>` : ce qui arrivera si rien ne change, trié par délai. Genres : `production_ready` (par salle en production active : `cycle − elapsed`), `craft_ready` (chantier), `explorer_returned` (retour), `quest_arrived` (trajet d'une équipe), `birth` (échéance, si la place le permet), `child_grown`, `objective_reroll_ready`, `robot_returned`. Aucun effet sur l'état.
- Godot programme les notifications du système au passage en arrière-plan à partir de cette liste (réglages par genre dans les paramètres de l'interface, regroupement des `production_ready` en une seule notification) et les annule au retour. La notification groupée part quand la dernière salle est prête, et aucune avant 60 s (Q-241). La permission d'Android est demandée au premier retour après un passage en arrière-plan, ou à l'activation de l'option, jamais au lancement. Sur Android seulement, par le greffon du dépôt (ADR-013). Hors ligne, la collecte est automatique : les notifications sont indicatives.

### 12.10 Ordre du pas et hors ligne

| Emplacement | Sous-étapes de la phase 5 | Hors ligne |
|---|---|---|
| 3 `production` | après `crafting` : `robots` (collecte) | non |
| 9 `combat` | robots, après les résidents | non (comme `combat`) |
| 10 `exploration` | robots en exploration, après les expéditions | oui |
| 12 `objectives` | `stats`, `objectives`, `achievements`, `visitor` | oui, sauf `visitor` |

Les animaux, les modes et la porte modifient des règles existantes, sans système propre. Les saisons ne changent qu'avec `SetCalendarDate`.

### 12.11 Commandes et événements de la phase 5

| Commande | Erreurs, dans l'ordre des vérifications | Événements |
|---|---|---|
| `EquipItem` (animal) | celles de § 10.9 | `ItemEquipped` |
| `PlaceRobot { robot, floor }` | `unknown_robot`, `robot_broken`, `robot_away`, `out_of_grid`, `floor_taken` | `RobotPlaced { robot, floor }` |
| `SendRobot { robot }` | `unknown_robot`, `robot_broken`, `robot_away` | `RobotSent { robot }` |
| `RecallRobot { robot }` | `unknown_robot`, `not_exploring`, `already_returning` | `RobotRecalled { robot, arrives_at }` |
| `RepairRobot { robot }` | `unknown_robot`, `not_broken`, `not_enough_currency` | `RobotRepaired { robot }` |
| `OpenCrate { crate }` | `unknown_crate`, `no_crate` | `CrateOpened { crate, cards }` |
| `ClaimObjective { slot }` | `unknown_slot`, `objective_not_complete` | `ObjectiveClaimed { slot, objective }` |
| `RerollObjective { slot }` | `unknown_slot`, `reroll_not_ready` | — |
| `CatchVisitor { room }` | `no_visitor`, `wrong_room` | `VisitorCaught { cells, crate }` |
| `SetCalendarDate { year, month, day }` | `invalid_date` | `SeasonStarted`, `SeasonEnded`, `CrateReceived` |
| `UpgradeRoom` (sas) | … `incident_in_progress` (raid) après `not_upgradable` | inchangés |
| `ReviveResident` | `revive_disabled` (§ 9.11) | |

Événements des systèmes : `RobotBroken`, `RobotReturned { robot, cells }`, `CrateReceived { crate, count, source }`, `ObjectiveCompleted { slot }`, `AchievementUnlocked { achievement }`, `VisitorAppeared { room }`, `VisitorLeft`.

### 12.12 Sauvegarde (`save_version` 5)

Nouveaux champs (défaut de la migration 4 → 5) : `GameState::mode: Option<ContentId>` (`null` = mode par défaut), `robots` (`{}`), `crates` (`{}`), `stats` (`{}`), `objectives: Vec<ObjectiveSlot>` (`[]`, rempli au premier pas), `objective_reroll_ready_at` (0), `achievements` (`[]`), `visitor` (`null`), `calendar` (`null`), `season_gifts` (`[]`), `active_seasons` (`[]`) ; `Item::bonus: Option<Bp>` (`null`) ; `Resident::pet` (`null`) ; `Pregnancy::father_pet_bonus` (0). Une partie d'avant la phase 5 est en mode par défaut ; ses compteurs partent de 0.

### 12.13 Valeurs du pack `base` (phase 5)

Animaux (`items/`, genre `pet`, ferraille 0 ; plages : commun 0,05 – 0,10, rare 0,10 – 0,20, légendaire 0,20 – 0,35) :

| Identifiant | Nom provisoire | Rareté | Bonus |
|---|---|---|---|
| `base:terrier` | Terrier | commun | `explore_find` |
| `base:tabby_cat` | Chat tigré | commun | `production_speed` |
| `base:parrot` | Perroquet | commun | `training_speed` |
| `base:ferret` | Furet | commun | `explore_cells` |
| `base:raven` | Corbeau | commun | `radiation_resist` |
| `base:shepherd_dog` | Chien de berger | rare | `damage` |
| `base:siamese_cat` | Chat siamois | rare | `xp_gain` |
| `base:tortoise` | Tortue | rare | `max_health` |
| `base:owl` | Chouette | rare | `crafting_speed` |
| `base:husky` | Chien de traîneau | rare | `return_speed` |
| `base:rabbit` | Lapin | rare | `child_rarity` |
| `base:fox` | Renard argenté | légendaire | `damage_resist` |
| `base:snow_owl` | Harfang | légendaire | `xp_gain` |

Robot `base:service_bot` Robot de service : rare, santé 300, collecte toutes les 5 s, 4 dégâts/s, réparation 300 piles, exploration 3 à 8 piles par tour pendant 12 h au plus. `rules.robots` : `max_count` 5, `robot_fallback_cells` 500.

Caisses : `base:supply_crate` Caisse de ravitaillement (4 cartes, table `crate_supply`, garantie rang 1 : `crate_supply_rare`), `base:pet_crate` Caisse d'animal (1 carte, table `crate_pet`). `rules.crates.resident_fallback_cells` 300. Tables (poids) :
- `base:crate_supply` : piles 50 à 200 : 30, ferraille 10 à 30 : 12, trousses 1 à 3 : 10, anti-rad 1 à 3 : 10, accélérateur 1 : 5, arme commune 8, tenue commune 8, `junk_rare` 5, arme rare 3, tenue rare 3, résident rare 3, `plans_rare` 1 ;
- `base:crate_supply_rare` : arme rare 30, tenue rare 30, résident rare 15, `plans_rare` 10, arme légendaire 4, tenue légendaire 4, résident légendaire 3, robot `service_bot` 2, `plans_legendary` 2 ;
- `base:crate_pet` : animal commun 70, rare 25, légendaire 5.

Objectifs (`rules.objectives` : `slots` 3, `reroll_cooldown_seconds` 86 400). Quotidiens (cible, pas, récompense, poids, population minimale) :

| Identifiant | Compteur | Cible | Récompense | Poids | Pop. |
|---|---|---|---|---|---|
| `base:daily_collect_food` | `collected:base:food` | 100 – 400 (pas 50) | 150 piles | 10 | 0 |
| `base:daily_collect_water` | `collected:base:water` | 100 – 400 (pas 50) | 150 piles | 10 | 0 |
| `base:daily_collect_power` | `collected:base:power` | 100 – 400 (pas 50) | 150 piles | 10 | 0 |
| `base:daily_build` | `rooms_built` | 1 – 3 | 200 piles | 6 | 0 |
| `base:daily_upgrade` | `rooms_upgraded` | 1 – 2 | 250 piles | 5 | 10 |
| `base:daily_incidents` | `incidents_resolved` | 2 – 5 | 1 accélérateur | 6 | 0 |
| `base:daily_rush` | `rushes_succeeded` | 3 – 8 | 200 piles | 6 | 0 |
| `base:daily_level_ups` | `level_ups` | 3 – 10 | 250 piles | 6 | 0 |
| `base:daily_train` | `aptitude_points` | 2 – 6 | 1 caisse de ravitaillement | 4 | 26 |
| `base:daily_craft` | `items_crafted` | 1 – 2 | 300 piles | 4 | 30 |
| `base:daily_explore` | `explore_rounds` | 120 – 360 (pas 60) | 1 caisse de ravitaillement | 5 | 0 |
| `base:daily_enemies` | `enemies_defeated` | 5 – 20 (pas 5) | 2 accélérateurs | 5 | 0 |
| `base:daily_quest` | `quests_completed` | 1 – 1 | 1 caisse de ravitaillement | 3 | 16 |
| `base:daily_visitor` | `visitors_caught` | 1 – 1 | 1 caisse d'animal | 2 | 0 |
| `base:season_harvest` | `collected:base:food` | 500 – 1 000 (pas 100) | 1 caisse de ravitaillement | 8 | 0 (saison `harvest_festival`) |
| `base:season_night` | `incidents_resolved` | 5 – 10 | 1 caisse d'animal | 8 | 0 (saison `longest_night`) |
| `base:season_spring` | `arrivals:birth` | 1 – 3 | 1 caisse d'animal | 8 | 0 (saison `spring_return`) |

Succès (cible, récompense) : `base:ach_newcomers` (`arrivals` 20 : 1 caisse de ravitaillement), `base:ach_builder` (`rooms_built` 30 : 500 piles), `base:ach_firefighter` (`incidents_resolved:base:fire` 50 : 1 caisse de ravitaillement), `base:ach_defender` (`incidents_resolved:base:raiders` 10 : 1 caisse de ravitaillement), `base:ach_veteran` (`level_ups` 200 : 1 caisse d'animal), `base:ach_craftsman` (`items_crafted` 25 : 1 caisse de ravitaillement), `base:ach_wanderer` (`explore_rounds` 2 880 : 3 accélérateurs), `base:ach_hunter` (`enemies_defeated` 500 : 1 caisse d'animal), `base:ach_questor` (`quests_completed` 6 : 2 caisses de ravitaillement), `base:ach_lucky` (`visitors_caught` 10 : 1 caisse d'animal), `base:ach_family` (`arrivals:birth` 20 : 1 caisse d'animal), `base:ach_healer` (`revives` 10 : 500 piles).

Modes : `base:normal` Normal, `base:survival` Survie (§ 12.5). Visiteur (`rules.visitor`) : `check_interval_seconds` 60, `chance_base` 0,02, `chance_per_fortune` 0,002, `stay_seconds` 8, `cells` `[50, 250]`, `cells_fortune_weight` 5, `crate_chance` 0,05, `crate` `supply_crate`. Porte : § 12.7. Thème de saison `base:lanterns` Lanternes (rare : dortoir, salon). Saisons : § 12.8.

## 13. Compléments de parité (R.17 à R.21) — SPÉCIFIÉ

Comble les manques de parité de priorité 1 et 2 de `docs/PARITY.md`. Règles communes : § 9.0. Format : `docs/DATA_FORMAT.md` § 16.

### 13.1 Vente d'objets (P-208)

- Chaque rareté a une valeur de vente `sell_value` (unités de la monnaie, 0 par défaut). Tout objet rangé (arme, tenue, débris, animal) dont la rareté a une valeur de vente non nulle peut être vendu.
- `SellItem { item }`, vérifications dans l'ordre : l'objet existe (`unknown_item`), n'est pas équipé (`item_in_use`), a une valeur de vente (`item_not_sellable`). L'objet est détruit et sa valeur ajoutée aux piles (sans plafond ; le multiplicateur `reward` du mode ne s'applique pas). Événement `ItemSold { def, cells }`.
- Vendre plusieurs objets : une commande par objet. Godot demande une confirmation pour plusieurs objets ou pour un objet au-delà de la rareté la plus commune (`rank > 0`).
- Pack `base` : commun 5, rare 25, légendaire 150 piles.

### 13.2 Quêtes du jour (P-305, P-310)

- Une quête avec `daily: true` n'est jamais disponible par la règle de § 11.7 seule : la **rotation** la propose. Elle n'a pas de `repeat_after_hours`.
- **Jour** : nombre de jours depuis le 2000-01-01 (jour 0) de la dernière date envoyée par l'hôte (`GameState::calendar`, § 12.8). Sans date, aucune quête du jour n'est proposée.
- **Réserve** : les quêtes `daily` dont les conditions (`requires`, bureau) sont remplies, par identifiant : `n` quêtes. Avec `s = rules.quests.daily_slots` : si `n ≤ s`, toutes sont proposées ; sinon celles d'indice `(jour × s + k) mod n`, `k` de 0 à `s − 1`. La réserve qui s'agrandit en cours de journée peut changer la sélection.
- **Une fois par jour proposé** : la réussite d'une quête note la date du moment (`QuestRecord::day`) ; une quête du jour réussie à la date courante ou à une date postérieure (horloge reculée) n'est pas proposée. Un échec ou un abandon ne note rien.
- Pack `base` : `daily_slots` 3 ; 10 quêtes du jour et 10 quêtes uniques de plus (liste dans `packs/base/quests/`, récompenses de 90 à 5 000 piles selon la progression), 5 lieux de plus (aire d'autoroute, école du village, métro noyé, poste frontière, observatoire).

### 13.3 Menaces variées (P-019, P-026, P-027)

- **Rafleurs de vivres** (`base:gleaners`) : second type de pillards. Mêmes règles que les pillards (porte, progression de salle en salle, contrôle de raid qui tire le type parmi ceux que la population permet), mais ils prennent une autre ressource : `steal_resource` de l'incident (la monnaie si absent), `steal_per_second` unités par seconde dans une salle de production (événement `ResourceStolen`, sinon `CurrencyStolen`). Pack `base` : santé 220, dégâts 2, `vigor`, déplacement 20 s, population 30, nourriture 1 par seconde, 40 XP.
- **Nuisibles par position** : un type d'incident `room` avec `spawn` n'apparaît pas au hasard ordinaire mais par le **contrôle d'infestation** : à chaque multiple de `rules.infestation.check_interval_seconds` après le délai de grâce, jamais hors ligne, si aucun incident aléatoire n'est actif, un tirage `chance` (× `incident_chance` du mode) ; le type est tiré parmi ceux que la population permet, puis la salle parmi les salles **occupées**, sans incident, autres que le sas. Une salle préférée pèse `spawn.weight`, les autres 1. `edge` : aucune salle de son étage plus à gauche, ou aucune plus à droite. `deep` : à l'étage le plus profond qui a une salle. Ensuite : un incident ordinaire (origine aléatoire, combat, extension aux voisines).
- Pack `base` : `infestation` toutes les 1 500 s, chance 0,12. `base:borers` (scarabées foreurs, `edge`, poids 4, santé 100, dégâts 2, `stamina`, extension 30 s, population 15, 25 XP) ; `base:leeches` (sangsues des profondeurs, `deep`, poids 4, santé 70, dégâts 1,5, `acuity`, extension 20 s, population 25, 25 XP).

### 13.4 Résidents légendaires (P-309)

- Un **résident légendaire** est défini par le pack : prénom, nom, sexe, biographie et ses sept aptitudes. Il a la rareté de rang le plus élevé. Il arrive adulte, au niveau 1, sans tirage.
- **Jamais en double** : `GameState::legends_met` garde chaque légendaire arrivé, même mort ou renvoyé.
- **Sources** : une entrée de butin `legend` (caisses rares ; le pack `base` la met dans `crate_supply_rare`, poids 4) et `rewards.legends` d'une quête.
- Une entrée `legend` d'une caisse est nommée à l'ouverture : tirée parmi les non rencontrés, un différent par carte. Ailleurs (butin rapporté), le nom est tiré à l'arrivée.
- **Arrivée impossible** : sans place libre, ou si celui nommé est déjà là, la monnaie `rules.crates.resident_fallback_cells` est donnée ; faute de place, il reste à trouver. Quand tous sont rencontrés, une entrée `legend` donne un résident ordinaire de la rareté la plus haute.
- Pack `base` : dix personnages originaux (`packs/base/residents/`), dont quatre promis par des quêtes (douanes, carte du ciel, cour du chef, chorale).

### 13.5 Salle à deux ressources (P-114)

- Une production peut avoir des `extra_outputs` : d'autres ressources, chacune une fois, produites par le **même cycle**. Chaque collecte (manuelle, automatique ou hors ligne) donne `output(niveau) × modules` de chaque ressource, plafonnée à la capacité de chacune ; un événement `ProductionCollected` par ressource. La monnaie bonus n'est tirée qu'une fois et va avec la ressource principale ; l'expérience n'est donnée qu'une fois.
- Une salle qui produit de l'énergie, même en second, compte comme un générateur.
- Pack `base` : `base:hydroponics` (jardin hydroponique), déblocage 32, coût 400 / 80, amélioration 4 000 / 12 000, énergie 5 / 6 / 7, `acuity`, nourriture et eau 6 / 8 / 10 chacune, cycle 360 / 340 / 320 s, bonus 5 / 8 / 12.

### 13.6 Sauvegarde (`save_version` 6)

Nouveaux champs (défaut de la migration 5 → 6) : `QuestRecord::day` (`null`), `Resident::unique` (`null`), `GameState::legends_met` (vide). Les sacs de butin gagnent `legends`, absent s'il est vide.

## 14. Suites de la parité (R.25 à R.29) — SPÉCIFIÉ

### 14.1 Nom de l'abri (P-116)

- L'abri a un nom (`GameState::shelter_name`). Règle d'un nom : sans ses espaces de début et de fin, 1 à 24 caractères (valeurs scalaires Unicode), aucun caractère de contrôle (celle des noms des résidents, § 9.9). Les espaces de début et de fin sont retirés.
- Les packs proposent des noms (`names.json`, `shelter_names`). Une nouvelle partie sans nom prend celui d'indice `graine mod nombre de noms`, sans tirage (la suite aléatoire de la partie ne change pas) ; sans aucun nom dans les packs, l'abri n'en a pas.
- `RenameShelter { name }` : refus `invalid_shelter_name` si le nom n'est pas valide. Événement `ShelterRenamed`. Gratuit, à tout moment.
- Godot propose le nom à la nouvelle partie (requête `default_shelter_name`), le vérifie (`is_valid_shelter_name`), et le montre dans le menu de pause, où il se change.

### 14.2 Apparence des résidents (P-115)

- Chaque résident porte une apparence (`Resident::look`) : coiffure (parmi celles de son sexe), couleur des cheveux, couleur de la tenue et barbe (hommes seulement). Ce sont des indices dans les listes d'`appearance.json`.
- Un nouveau résident prend celle que l'affichage tirait de son identifiant, sans tirage aléatoire : tenue `id mod 6`, cheveux `(id × 3) mod 5`, coiffure des femmes `id mod 2`, barbe pour un homme dont l'identifiant est multiple de 3.
- Le salon de coiffure (`base:hair_salon`, débloqué à 24 résidents, un seul) change l'apparence d'un résident contre 150, 100 ou 60 piles selon son niveau. Personne n'y est affecté ; il lui faut du courant.
- `SetAppearance { resident, look }` : refus, dans cet ordre, `unknown_resident`, `resident_is_child`, `resident_away`, `no_salon` (aucun salon alimenté), `invalid_appearance` (indice hors liste, ou barbe d'une femme), `appearance_unchanged`, `not_enough_currency`. Événement `AppearanceChanged { resident, cells }`.

### 14.3 Quêtes de la semaine (P-310)

- Une quête avec `weekly: true` suit une rotation comme celle des quêtes du jour (§ 13.2), à la semaine. Elle n'est pas `daily` et n'a pas de `repeat_after_hours`.
- **Semaine** : du lundi au dimanche, d'indice `(jour + 5) / 7` (division entière ; le jour 0, 2000-01-01, est un samedi).
- **Réserve** : les quêtes `weekly` dont les conditions sont remplies, par identifiant : `n` quêtes. Avec `s = rules.quests.weekly_slots` (2 dans `base`) : si `n ≤ s`, toutes sont proposées ; sinon celles d'indice `(semaine × s + k) mod n`, `k` de 0 à `s − 1`.
- Une quête de la semaine réussie attend une autre semaine. Sans date, aucune n'est proposée.
- `base` en a huit, plus longues (3 à 5 salles) et mieux récompensées que celles du jour, avec des caisses. La carte marque d'un badge les lieux où l'une d'elles peut partir.

### 14.4 Sauvegarde (`save_version` 7)

Nouveaux champs (défaut de la migration 6 → 7) : `GameState::shelter_name` (vide : abri sans nom) et `Resident::look`, vivants et morts (l'apparence de l'identifiant, § 14.2 : un abri chargé ne change pas d'aspect).

### 14.5 Arrivée du tutoriel (R.38)

- Le tutoriel d'accueil fait venir une personne à la porte, sans attendre les errants (§ 9.6) : commande `TutorialArrival`, une seule fois par partie.
- Refus, dans cet ordre : `tutorial_over` (le tutoriel de cette partie est terminé, ou sa personne est déjà venue), `shelter_full` (aucune place libre ; l'arrivée reste disponible).
- La personne arrive comme un errant : rareté tirée dans `wanderer_rarity`, mêmes tirages du générateur, source `wanderer`, elle attend au sas. Ni `incident_grace` ni `wanderer_chance` ne comptent.
- `EndTutorial` (toujours accepté) : le tutoriel est terminé ou quitté ; il ne fera plus venir personne. L'interface l'envoie alors.
- Sauvegarde (`save_version` 8) : `GameState::tutorial_over`, `false` après la migration 7 → 8.
