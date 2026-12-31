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

## 9. Phase 2 — Vie de l'abri — À SPÉCIFIER

À compléter avant la phase 2 : niveaux et courbe d'expérience (niveau max 50), gain de santé par niveau (fonction de l'endurance), rareté (commun, rare, légendaire : plages d'aptitudes), couples (formation au dortoir selon le charme, durée de grossesse, enfants qui deviennent adultes), entraînement (salles par aptitude, durée par point), radio (recrutement et bonus de moral), résidents errants au sas, réanimation (coût selon le niveau, délai), trousses de soin et anti-rad (production, utilisation manuelle et automatique), infirmerie et laboratoire.

## 10. Phase 3 — Équipement — À SPÉCIFIER

À compléter : catalogue d'armes (dégâts min-max) et de tenues (bonus d'aptitudes), rareté des objets, inventaire et capacité (lié aux entrepôts), ateliers (armes, tenues, thèmes), plans, ferraille et recyclage, recettes et temps de fabrication.

## 11. Phase 4 — Extérieur — À SPÉCIFIER

À compléter : exploration (déroulé par pas, rencontres, consommation de soins, retour qui prend la moitié du temps passé dehors), journal (modèles de phrases), butin (tables), quêtes (carte, lieux, équipes de 3, salles successives, dialogues simples), combat de quête, coup critique (fenêtre de timing), bureau du responsable, accélérateur.

## 12. Phase 5 — Compléments — À SPÉCIFIER

À compléter : animaux (types, bonus, rareté), robots de service (récolte automatique d'un étage, exploration), caisses de ravitaillement (tables de tirage), objectifs quotidiens (catalogue, récompenses), mode Survie (règles), events saisonniers (thèmes), visiteur rare (apparition, récompense), thèmes de salles, améliorations de la porte, succès.
