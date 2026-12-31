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
- **Énergie à 0** : les salles sont désactivées une par une, dans l'ordre décroissant de leur distance au générateur le plus proche (distance = nombre de cellules en chemin dans l'abri), jusqu'à ce que la consommation soit inférieure ou égale à la production. Une salle désactivée ne produit plus et ne consomme plus. Elles se réactivent dans l'ordre inverse quand le stock remonte au-dessus de 5 % de la capacité.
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
| `base:generator` | Énergie | vigor | 0 | 100 / 25 | 10 / 13 / 16 | 30 / 28 / 26 | 2 par module |
| `base:water_plant` | Eau | acuity | 0 | 100 / 25 | 9 / 12 / 15 | 32 / 30 / 28 | 2 par module |
| `base:kitchen` | Nourriture | dexterity | 0 | 100 / 25 | 9 / 12 / 15 | 32 / 30 / 28 | 2 par module |
| `base:storage` | +capacité de stockage | — | 10 | 250 / 50 | stock +50 / +75 / +100 par ressource | — | 2 par module |

Coûts d'amélioration (par module) : niveau 2 = 400, niveau 3 = 1 200, pour toutes les salles ci-dessus.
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
| `xp_per_collect` | 10 |
| `xp_per_rush` | 25 |
| `rush_success_cells` | 20 |

Les salles des phases suivantes (infirmerie, laboratoire, radio, entraînement, ateliers, bureau…) sont listées dans `docs/PARITY.md` et seront spécifiées ici avant leur phase.

---

### 5.x Compléments du pack `base` (réponse à Q-006)
- **Incidents aléatoires** (poids) : générateur, station d'eau et cuisine : incendie 2, rats 2 (générateur : incendie 3, rats 1) ; dortoir et entrepôt : rats 3, incendie 1 ; sas : aucun (il ne reçoit que les pillards).
- **Incidents d'accélération** (poids) : générateur : incendie 1 ; station d'eau et cuisine : incendie 1, rats 1. Les salles sans production ne s'accélèrent pas.
- **Piles bonus à la collecte** (`bonus_cells`) : `[5, 8, 12]` pour les trois salles de production.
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
| `base:infirmary` | Infirmerie | production | knowledge | 14 | 300 / 50 | 600 / 1 800 | 4 / 5 / 6 | trousse : 1 / 1 / 1 par module, cycle 180 / 160 / 140 s, poids 10 ; stockage trousse + 5 / + 8 / + 10 par module |
| `base:laboratory` | Laboratoire | production | knowledge | 16 | 300 / 50 | 600 / 1 800 | 4 / 5 / 6 | anti-rad : mêmes valeurs que l'infirmerie |
| `base:radio` | Radio | special | charm | 20 | 400 / 75 | 800 / 2 400 | 4 / 5 / 6 | recrutement : cycle 600 / 540 / 480 s, poids 10 ; moral + 2 / + 3 / + 4 par module |
| `base:weight_room` | Salle de musculation | training | vigor | 18 | 400 / 75 | 800 / 2 400 | 3 / 4 / 5 | `seconds_per_point` 600 / 520 / 450 |
| `base:lookout` | Poste d'observation | training | acuity | 20 | idem | idem | idem | idem |
| `base:cardio_room` | Salle de cardio | training | stamina | 22 | idem | idem | idem | idem |
| `base:library` | Bibliothèque | training | knowledge | 24 | idem | idem | idem | idem |
| `base:games_room` | Salle d'adresse | training | dexterity | 26 | idem | idem | idem | idem |
| `base:lounge` | Salon | training | charm | 28 | idem | idem | idem | idem |
| `base:card_room` | Salle de jeux | training | fortune | 30 | idem | idem | idem | idem |

Salles de production avancées (P-113, mêmes règles que § 4 et § 5, 2 résidents par module, fusionnables, catégorie `production`) :

| Identifiant | Nom provisoire | Ressource | Aptitude | Déblocage | Coût base / pas | Amélioration | Énergie/h/module | Production par niveau (× module) | Cycle (s) par niveau | `bonus_cells` |
|---|---|---|---|---|---|---|---|---|---|---|
| `base:power_station` | Centrale | énergie | vigor | 40 | 1 200 / 150 | 2 400 / 7 200 | 0 / 0 / 0 | 24 / 30 / 36 | 40 / 38 / 36 | 15 / 22 / 30 |
| `base:purifier` | Purificateur | eau | acuity | 45 | 1 200 / 150 | 2 400 / 7 200 | 5 / 6 / 7 | 22 / 28 / 34 | 42 / 40 / 38 | 15 / 22 / 30 |
| `base:greenhouse` | Serre | nourriture | dexterity | 50 | 1 200 / 150 | 2 400 / 7 200 | 5 / 6 / 7 | 22 / 28 / 34 | 42 / 40 / 38 | 15 / 22 / 30 |

Incidents aléatoires de ces salles (poids) : infirmerie, laboratoire et salles avancées : incendie 2, rats 2 ; radio et salles d'entraînement : incendie 1, rats 3. Accélération : infirmerie, laboratoire et salles avancées : incendie 1, rats 1 ; `bonus_cells` de l'infirmerie et du laboratoire `[8, 12, 18]`. Les deux nouvelles ressources entrent dans `storage_bonus` de l'entrepôt (`+ 5 / + 8 / + 10` par module).

### 9.13 Sauvegarde (`save_version` 2)

Nouveaux champs (défaut entre parenthèses, utilisé par la migration 1 → 2) :
- `Resident` : `rarity: Option<ContentId>` (`null`), `health_gained: Milli` (0), `stage` (`"adult"`), `parents: Option<(ResidentId, ResidentId)>` (`null`), `bond: Option<{ partner, until }>` (`null`), `pregnancy: Option<{ father, father_rarity, due }>` (`null`), `training_elapsed: Ms` (0).
- `GameState` : `fallen: BTreeMap<ResidentId, Fallen>` (`{}`), `courtships: BTreeMap<RoomId, Courtship { female, male, progress }>` (`{}`).

La migration `v1 → v2` ajoute ces champs avec leurs valeurs par défaut ; l'expérience garde son sens (total). Une sauvegarde de phase 1 se joue donc à l'identique jusqu'au premier gain d'expérience.

## 10. Phase 3 — Équipement — À SPÉCIFIER

À compléter : catalogue d'armes (dégâts min-max) et de tenues (bonus d'aptitudes), rareté des objets, inventaire et capacité (lié aux entrepôts), ateliers (armes, tenues, thèmes), plans, ferraille et recyclage, recettes et temps de fabrication.

## 11. Phase 4 — Extérieur — À SPÉCIFIER

À compléter : exploration (déroulé par pas, rencontres, consommation de soins, retour qui prend la moitié du temps passé dehors), journal (modèles de phrases), butin (tables), quêtes (carte, lieux, équipes de 3, salles successives, dialogues simples), combat de quête, coup critique (fenêtre de timing), bureau du responsable, accélérateur.

## 12. Phase 5 — Compléments — À SPÉCIFIER

À compléter : animaux (types, bonus, rareté), robots de service (récolte automatique d'un étage, exploration), caisses de ravitaillement (tables de tirage), objectifs quotidiens (catalogue, récompenses), mode Survie (règles), events saisonniers (thèmes), visiteur rare (apparition, récompense), thèmes de salles, améliorations de la porte, succès.
