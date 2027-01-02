# Format des packs

Version du format : **`schema_version: 2`** (la version 1 avait `rules.raid_steal_per_second`, supprimé par T1.13 : le vol des pillards est `steal_per_second` de l'incident)

Ce document décrit tous les fichiers d'un pack. Chaque type de fichier correspond à une structure `Raw*` de `crates/core/src/data/raw.rs`, dont le JSON Schema est **généré** dans `schemas/` par `openshelter-cli schema` : un schéma par type de fichier (`room.schema.json` décrit un fichier de `rooms/`, `localization.schema.json` un fichier de `localization/`, etc.). Pour écrire un mod, lire d'abord `docs/MODDING.md`. `openshelter-cli schema --check` échoue si un schéma versionné est absent, différent ou en trop. `openshelter-cli validate packs` vérifie tous les packs en CI. Toute modification d'un champ met à jour ce document, la structure `Raw*`, les schémas régénérés et, en cas de rupture, `schema_version`.

Les nombres décimaux (fractions, quantités) sont lus à partir du texte, sans passer par un flottant : 3 décimales au plus pour une quantité, 4 pour une fraction (voir `docs/GAME_RULES.md` § 0). Les champs inconnus sont une erreur.

Les champs de type « int » sont des entiers positifs ou nuls ; un décimal y est refusé. Les champs de type « number » acceptent un décimal : `damage_per_second` (quantité) et, dans `rules`, les chances et fractions `rush_base_fail`, `rush_heat_fail`, `rush_fortune_reduction`, `incident_chance`, `raid_chance`.

Conventions : clés en `snake_case`, identifiants au format `pack_id:thing_id` (le préfixe peut être omis à l'intérieur du pack), quantités en **unités** (le chargeur convertit en milli-unités), durées en **secondes** (le chargeur convertit en millisecondes). Les champs marqués *obligatoire* doivent être présents ; les autres ont la valeur par défaut indiquée.

---

## 1. Arborescence d'un pack

```
packs/base/
├── pack.json              manifeste (obligatoire)
├── resources.json         liste des ressources
├── aptitudes.json         liste des aptitudes
├── rooms/                 un fichier par type de salle
│   ├── generator.json
│   └── …
├── incidents/             un fichier par type d'incident
│   ├── fire.json
│   └── …
├── names.json             prénoms et noms
├── localization/
│   ├── fr.json
│   └── en.json
└── assets/
    ├── rooms/
    ├── incidents/
    ├── residents/
    └── ui/
```

---

## 2. `pack.json` — manifeste

```json
{
  "schema_version": 2,
  "id": "base",
  "version": "0.1.0",
  "name_key": "pack.base.name",
  "description_key": "pack.base.description",
  "authors": ["OpenShelter contributors"],
  "license": "CC-BY-SA-4.0",
  "depends_on": [],
  "files": {
    "resources": "resources.json",
    "aptitudes": "aptitudes.json",
    "rooms": "rooms/",
    "incidents": "incidents/",
    "names": "names.json",
    "localization": "localization/"
  },
  "rules": {
    "starting_cells": 1000,
    "starting_population": 6,
    "starting_population_capacity": 8,
    "starting_stock": { "power": 50, "water": 50, "food": 50 },
    "currency": "cells",
    "food_resource": "food",
    "water_resource": "water",
    "power_resource": "power",
    "fortune_aptitude": "fortune",
    "food_per_resident_per_hour": 3,
    "water_per_resident_per_hour": 3,
    "starvation_damage_per_hour": 5,
    "dehydration_rad_per_hour": 5,
    "base_max_health": 100,
    "regen_per_hour": 10,
    "elevator_cost": 50,
    "refund_percent": 50,
    "max_offline_hours": 24,
    "xp_per_collect": 10,
    "xp_per_rush": 25,
    "rush_success_cells": 20,
    "rush_base_fail": 0.40,
    "rush_heat_fail": 0.12,
    "rush_fortune_reduction": 0.02,
    "rush_heat_window_seconds": 600,
    "incident_check_interval_seconds": 600,
    "incident_chance": 0.15,
    "incident_grace_seconds": 600,
    "raid_check_interval_seconds": 1800,
    "raid_chance": 0.10,
    "raid_min_population": 12,
    "door_health": 300,
    "grid_columns": 27,
    "grid_floors": 24
  }
}
```

| Champ | Type | Description |
|---|---|---|
| `schema_version` | int, *obligatoire* | Version du format. Doit être égale à la version supportée par le moteur |
| `id` | string, *obligatoire* | Identifiant du pack, `[a-z][a-z0-9_]{2,31}` |
| `version` | string, *obligatoire* | Version sémantique du pack |
| `name_key`, `description_key` | string, *obligatoire* | Clés de localisation |
| `authors` | array de string | Auteurs |
| `license` | string, *obligatoire* | Identifiant SPDX |
| `depends_on` | array de `{ "id": string, "version": string }` | Packs requis, version minimale |
| `files` | object, *obligatoire* | Chemins relatifs des fichiers et dossiers du pack. Chaque entrée (`resources`, `aptitudes`, `rooms`, `incidents`, `names`, `localization`, et celles des phases suivantes, § 10) est facultative : absente, le pack ne fournit pas ce contenu |
| `rules` | object | Paramètres globaux (voir `docs/GAME_RULES.md`). Un seul pack chargé peut définir `rules` en phase 1 |

Dans `rules`, `fortune_aptitude` (string, facultatif, défaut `null`) est l'aptitude des règles de chance : piles bonus à la collecte (`GAME_RULES.md` § 4.3) et risque d'accélération (§ 4.4). Absente, aucun résident n'a de fortune (voir `docs/QUESTIONS.md` Q-011). `max_population` (int, facultatif, défaut : absent) est le plus grand nombre de places de l'abri, quels que soient les dortoirs (`GAME_RULES.md` § 3.3) ; il vaut au moins `starting_population` et `starting_population_capacity`. Les autres champs de `rules` sont décrits dans `docs/GAME_RULES.md` § 5.

---

## 3. `resources.json`

```json
{
  "hud_groups": [
    { "id": "shelter", "name_key": "hud_group.shelter.name", "order": 10, "alert_on_empty": true },
    { "id": "credits", "name_key": "hud_group.credits.name", "order": 20, "prominent": true }
  ],
  "resources": [
    {
      "id": "power",
      "name_key": "resource.power.name",
      "icon": "assets/ui/icon_power.png",
      "base_capacity": 100,
      "shown_in_hud": true,
      "hud_group": "shelter",
      "hud_order": 1
    },
    {
      "id": "cells",
      "name_key": "resource.cells.name",
      "icon": "assets/ui/icon_cells.png",
      "base_capacity": null,
      "shown_in_hud": true,
      "hud_group": "credits"
    }
  ]
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `id` | string, *obligatoire* | | Identifiant |
| `name_key` | string, *obligatoire* | | Clé de localisation |
| `icon` | string, *obligatoire* | | Chemin relatif au pack |
| `base_capacity` | int ou null | `null` | Capacité sans entrepôt. `null` = illimitée |
| `shown_in_hud` | bool | `true` | Affichée dans la barre du haut |
| `hud_group` | string ou null | `null` | Groupe de la barre du haut (`hud_groups`, d'un pack chargé) |
| `hud_order` | int | `0` | Place dans le groupe (croissant, puis identifiant) |

`hud_groups` (facultatif) définit les groupes de la barre du haut ; tout pack peut en ajouter, et classer ses ressources dans ceux d'un autre pack (`base:shelter`). Affichage seulement : aucune règle de simulation ne les lit.

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `id` | string, *obligatoire* | | Identifiant, unique entre les packs |
| `name_key` | string, *obligatoire* | | Clé de localisation (obligatoire en anglais) |
| `order` | int | `0` | Place dans la barre, de gauche à droite (croissant, puis identifiant) |
| `alert_on_empty` | bool | `false` | Une ressource limitée du groupe à 0 est montrée en pénurie |
| `prominent` | bool | `false` | Groupe mis en avant, sans jauge (la monnaie) |

Une ressource sans `hud_group`, ou qui nomme un groupe qu'aucun pack ne définit (avertissement de `validate`), va dans un dernier groupe « Divers », sans alerte ni mise en avant. Les groupes du pack `base` : `shelter` (10 : énergie, eau, nourriture ; alerte), `credits` (20 : piles ; mis en avant), `supplies` (30 : trousses, anti-rad, accélérateurs), `materials` (40 : ferraille).

---

## 4. `aptitudes.json`

```json
{
  "aptitudes": [
    { "id": "vigor", "name_key": "aptitude.vigor.name", "short_key": "aptitude.vigor.short", "icon": "assets/ui/apt_vigor.png" }
  ],
  "base_min": 1,
  "base_max": 10,
  "bonus_max": 5
}
```

| Champ | Type | Description |
|---|---|---|
| `aptitudes[].id` | string, *obligatoire* | Identifiant |
| `aptitudes[].name_key` | string, *obligatoire* | Nom complet |
| `aptitudes[].short_key` | string, *obligatoire* | Abréviation affichée (3 lettres max dans la langue) |
| `aptitudes[].icon` | string, *obligatoire* | Icône |
| `base_min`, `base_max` | int, *obligatoire* | Bornes de la valeur de base |
| `bonus_max` | int, *obligatoire* | Bonus d'équipement maximal |

Le pack `base` en définit exactement 7 : `vigor`, `acuity`, `stamina`, `charm`, `knowledge`, `dexterity`, `fortune`. Les règles de jeu qui citent une aptitude précise le font via `rules` ou via les définitions de salles et d'incidents, jamais dans le code.

---

## 5. `rooms/<id>.json`

```json
{
  "id": "generator",
  "name_key": "room.generator.name",
  "description_key": "room.generator.description",
  "category": "production",
  "unlock_population": 0,
  "mergeable": true,
  "destructible": true,
  "residents_per_module": 2,
  "build_cost_base": 100,
  "build_cost_step": 25,
  "upgrade_cost": [0, 400, 1200],
  "power_per_hour": [3, 4, 5],
  "aptitude": "vigor",
  "production": {
    "resource": "power",
    "output": [10, 13, 16],
    "base_cycle_seconds": [30, 28, 26],
    "aptitude_weight": 10,
    "bonus_cells": [5, 8, 12]
  },
  "storage_bonus": null,
  "population_bonus": null,
  "random_incidents": [
    { "incident": "fire", "weight": 3 },
    { "incident": "rats", "weight": 1 }
  ],
  "rush_incidents": [
    { "incident": "fire", "weight": 1 }
  ],
  "sprites": {
    "1": ["assets/rooms/generator_l1_w1.png", "assets/rooms/generator_l1_w2.png", "assets/rooms/generator_l1_w3.png"],
    "2": ["assets/rooms/generator_l2_w1.png", "assets/rooms/generator_l2_w2.png", "assets/rooms/generator_l2_w3.png"],
    "3": ["assets/rooms/generator_l3_w1.png", "assets/rooms/generator_l3_w2.png", "assets/rooms/generator_l3_w3.png"]
  }
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `id` | string, *obligatoire* | | Identifiant |
| `name_key`, `description_key` | string, *obligatoire* | | Clés de localisation |
| `category` | enum, *obligatoire* | | `entrance`, `production`, `housing`, `storage`, `training`, `crafting`, `special` |
| `unlock_population` | int | `0` | Population maximale atteinte nécessaire |
| `mergeable` | bool | `true` | Peut fusionner |
| `destructible` | bool | `true` | Peut être détruite |
| `residents_per_module` | int, *obligatoire* | | Capacité par module |
| `build_cost_base`, `build_cost_step` | int | `0` | Coût en monnaie (§ 1.4 de GAME_RULES) |
| `upgrade_cost` | array de 3 int | `[0,0,0]` | Coût par module pour atteindre chaque niveau (index 0 = niveau 1, toujours 0) |
| `power_per_hour` | array de 3 int | `[0,0,0]` | Énergie consommée par module et par heure |
| `aptitude` | string ou null | `null` | Aptitude principale |
| `production` | object ou null | `null` | Voir ci-dessous |
| `storage_bonus` | object ou null | `null` | `{ "resources": ["power","water","food"], "amount": [50,75,100] }` par module |
| `storage_bonus.extra_amounts` | object ressource → array de 3 int | `{}` | Ressources stockées avec leurs propres quantités par module et par niveau ; ajoutées à `amount` si la ressource est aussi dans `resources` |
| `population_bonus` | array de 3 int ou null | `null` | Capacité de population ajoutée par module |
| `random_incidents` | array | `[]` | Table pondérée des incidents aléatoires |
| `rush_incidents` | array | `[]` | Table pondérée des incidents en cas d'échec d'accélération. Vide = pas d'accélération possible |
| `sprites` | object, *obligatoire* | | Par niveau (`"1"`,`"2"`,`"3"`), un sprite par largeur (1, 2, 3 modules) |
| `work_gesture` | enum ou null | `null` | Geste montré par ceux qui travaillent dans la salle (affichage seulement, aucune règle ne le lit) : `crank`, `valve`, `hammer`, `stir`, `sew`, `paint`, `read`, `broadcast`, `mix`, `snip`, `lift`, `watch`, `throw`, `cards`, `talk`, `run`, `tend`. Absent, il est déduit de la définition (catégorie, ressource produite, fabrication…) |

`production` :

| Champ | Type | Description |
|---|---|---|
| `resource` | string, *obligatoire* | Ressource produite |
| `output` | array de 3 int, *obligatoire* | Quantité par cycle et par module, par niveau |
| `base_cycle_seconds` | array de 3 int, *obligatoire* | Durée de base d'un cycle, par niveau |
| `aptitude_weight` | int, *obligatoire* | Poids de l'aptitude dans la formule du cycle |
| `bonus_cells` | array de 3 int | Piles bonus possibles à la collecte, par niveau. Défaut `[0,0,0]` (voir `docs/QUESTIONS.md` Q-004) |

Les sprites portent le niveau : un mod fournit ses propres images par niveau et par largeur, rien n'est dessiné par le moteur à leur place. Conseils de dessin (non validés) : 192 × 128 px par module ; sol à y = 114, les résidents y sont dessinés devant ; le nom de la salle couvre y = 13 à 35 ; chaque niveau se distingue de loin (murs, éclairage, équipement). Pack `base` : `tools/room_art.py`.

Règles de validation supplémentaires (dans `crates/core/src/data/validate.rs`, exécutées au chargement et par `openshelter-cli validate`) :
- les tableaux « par niveau » ont exactement 3 valeurs ;
- toute référence (`aptitude`, `resource`, `incident`) existe dans un pack chargé ;
- `sprites` contient 3 niveaux × 3 largeurs si `mergeable`, sinon 3 niveaux × 1 largeur ; les seules clés admises sont `"1"`, `"2"` et `"3"` ;
- un seul type de salle a `category: "entrance"` : exactement un parmi tous les packs chargés (aucun est aussi une erreur, le sas est créé au début de chaque partie).

Les règles communes à tous les fichiers sont au § 11.

---

## 6. `incidents/<id>.json`

```json
{
  "id": "fire",
  "name_key": "incident.fire.name",
  "kind": "room",
  "health": 60,
  "damage_per_second": 2,
  "resolve_aptitude": "stamina",
  "spread_after_seconds": 20,
  "blocks_production": true,
  "min_population": 0,
  "xp_reward": 20,
  "effect": "assets/incidents/fire.png",
  "sound": "assets/sfx/fire_loop.ogg"
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `id` | string, *obligatoire* | | Identifiant |
| `name_key` | string, *obligatoire* | | Clé de localisation |
| `kind` | enum, *obligatoire* | | `room` (reste dans sa salle et s'étend) ou `invader` (entre par le sas et se déplace) |
| `health` | int, *obligatoire* | | Santé par module de salle |
| `damage_per_second` | number, *obligatoire* | | Dégâts à chaque résident présent |
| `resolve_aptitude` | string, *obligatoire* | | Aptitude qui augmente les dégâts infligés |
| `spread_after_seconds` | int ou null | `null` | Délai avant extension (`room`) ; `null` = ne s'étend pas |
| `move_after_seconds` | int ou null | `null` | Délai avant de passer à la salle suivante (`invader`) |
| `blocks_production` | bool | `true` | Met la salle en pause |
| `min_population` | int | `0` | Population minimale pour apparaître aléatoirement |
| `xp_reward` | int | `0` | Expérience gagnée par résident à la résolution |
| `steal_per_second` | int | `0` | Monnaie volée par seconde (`invader`) |
| `effect`, `sound` | string | | Assets |

---

## 7. `names.json`

```json
{
  "first_names": { "female": ["Alma", "Nora"], "male": ["Bruno", "Ilan"] },
  "last_names": ["Berg", "Moreau", "Novak"],
  "shelter_names": ["Les Aulnes", "Cairn"]
}
```

Au moins 50 prénoms par liste et 100 noms de famille dans le pack `base`. Les noms doivent être génériques (aucun nom de personnage existant d'une œuvre). `shelter_names` (facultatif) : noms proposés pour un nouvel abri, chacun valide selon `GAME_RULES.md` § 14.1.

---

## 8. `localization/<langue>.json`

```json
{
  "pack.base.name": "Contenu de base",
  "room.generator.name": "Générateur",
  "room.generator.description": "Produit de l'énergie. Les résidents vigoureux y travaillent plus vite."
}
```

- Une clé manquante dans une langue = avertissement au chargement, la clé `en` est utilisée.
- Une clé manquante en `en` = erreur.
- Les textes de l'interface (non liés au contenu) sont dans `godot/localization/`, avec le même format.

---

## 9. Versions et compatibilité

- Le moteur supporte une seule `schema_version` à la fois en phase de parité.
- Ajouter un champ facultatif avec une valeur par défaut : pas de changement de version.
- Renommer, supprimer un champ ou changer son type : `schema_version` + 1, mise à jour de tous les packs du dépôt, entrée dans `CHANGELOG.md`.

## 10. Fichiers des phases suivantes

Les formats des phases 2 à 5 sont spécifiés aux sections suivantes, en ajouts **facultatifs** au format de la phase 1 (`schema_version` reste 2) :

| Phase | Section | Nouvelles entrées de `files` | Nouveaux champs |
|---|---|---|---|
| 2 | § 12 | `rarities` (fichier) | salles : `training`, `recruitment` ; `rules` : `progression`, `family`, `recruitment`, `healing`, `revive` |
| 3 | § 13 | `items`, `recipes`, `themes` (dossiers) | salles : `crafting`, `inventory_bonus` ; `rules` : `equipment` |
| 4 | § 14 | `enemies`, `loot_tables`, `locations`, `quests` (dossiers), `exploration`, `journal` (fichiers) | salles : `max_count`, `quest_office` ; `rules` : `outside`, `quests`, `accelerator` |
| 5 | § 15 | `robots`, `crates`, `objectives`, `seasons` (dossiers), `modes` (fichier) | objets : `pet` ; sas : `door` ; tables : entrées `resident`, `robot`, `crate` ; `rules` : `robots`, `crates`, `objectives`, `visitor` |
| Compléments | § 16, § 17 | `residents` (dossier), `appearance` (fichier) | quêtes : `daily`, `weekly` ; incidents : `steal_resource`, `spawn` ; salles : `salon`, `production.extra_outputs` ; `rules` : `infestation` |

Une entrée de `files` absente veut dire que le pack ne fournit pas ce contenu. Les dossiers de contenu se lisent comme `rooms/` (§ 11 : ordre alphabétique, fichiers `.json`, nom du fichier = identifiant).

## 11. Chargement et validation

`openshelter_core::data::load_packs(dossier)` (et `openshelter-cli validate <dossier>`) applique ces règles, en plus de celles des sections précédentes. Toutes les erreurs sont collectées ; chacune donne le fichier (relatif au dossier des packs, séparateurs `/`), le chemin du champ (`production.output`, `random_incidents[0].incident`, `-` pour le fichier entier) et le problème.

- **Dossier des packs** : un sous-dossier par pack, lus dans l'ordre alphabétique ; les fichiers posés directement dans le dossier sont ignorés. Un sous-dossier sans `pack.json` est une erreur.
- **Manifeste** : `schema_version` égale à la version du moteur (sinon le pack n'est pas lu plus loin) ; `id` au format `[a-z][a-z0-9_]{2,31}` ; `version` et `depends_on[].version` au format `MAJOR.MINOR.PATCH` (chiffres seulement, sans suffixe) ; deux packs avec le même `id` sont une erreur.
- **Dépendances** : un pack requis doit être chargé, dans une version supérieure ou égale à la version demandée ; un cycle est une erreur. Ordre de chargement : un pack vient après tous ceux dont il dépend, à égalité par ordre alphabétique d'identifiant.
- **Fichiers** : les dossiers de contenu sont lus dans l'ordre alphabétique, seuls les fichiers `.json` comptent. Un fichier d'un dossier de contenu (hors `localization/`) porte le nom de son identifiant (`rooms/generator.json` contient `"id": "generator"`). La langue d'un fichier de `localization/` est son nom sans extension.
- **Identifiants** : `thing_id` au format `[a-z][a-z0-9_]*` (voir `docs/QUESTIONS.md` Q-003) ; un même identifiant complet défini deux fois est une erreur, pour tout type de contenu (un pack ne peut donc pas redéfinir le contenu d'un autre).
- **Nombres** : un entier trop grand pour sa grandeur est une erreur (`grid_columns` et `grid_floors` : 255 au plus) ; `damage_per_second` ne peut pas être négatif.
- **`rules`** : exactement un pack chargé définit `rules` (aucun est aussi une erreur) ; `currency`, `food_resource`, `water_resource`, `power_resource` et les clés de `starting_stock` sont des ressources existantes ; `fortune_aptitude`, si présent, est une aptitude existante ; la grille contient au moins 4 colonnes et 1 étage (le sas et le premier monte-charge, côte à côte à l'étage 0) ; `max_population`, si présent, n'est pas inférieur à la population ni à la capacité de départ.
- **Aptitudes** : `base_min` ≤ `base_max` ; si plusieurs packs ont un fichier d'aptitudes, leurs bornes (`base_min`, `base_max`, `bonus_max`) sont identiques (voir Q-005).
- **Localisation** : une clé est requise si une définition la nomme (`name_key`, `description_key`, `short_key`) ou si une langue la définit. Absente en `en` : erreur ; absente dans une autre langue : avertissement (le texte `en` est utilisé). Une même clé définie par deux packs dans la même langue est une erreur (voir Q-005).

- **Images et sons** : les chemins ne sont pas vérifiés au chargement ; une image absente donne un rectangle uni à l'affichage.

Les avertissements n'empêchent pas le chargement ; `openshelter-cli validate` les affiche avec le préfixe `warning:`.

## 12. Phase 2 — rareté, entraînement, radio, règles de la vie de l'abri

Toutes les additions de la phase 2 sont **facultatives** : un pack sans elles reste valide et désactive la mécanique (`GAME_RULES.md` § 9.0). `schema_version` reste 2.

### 12.1 `rarities.json`

Entrée `files.rarities` du manifeste (facultative).

```json
{
  "default": "common",
  "rarities": [
    {
      "id": "common",
      "name_key": "rarity.common.name",
      "rank": 0,
      "color": "#b8b8b8",
      "aptitude_range": [1, 3],
      "child_weights": { "common": 95, "rare": 5, "legendary": 0 }
    },
    {
      "id": "rare",
      "name_key": "rarity.rare.name",
      "rank": 1,
      "color": "#4f8fd6",
      "aptitude_range": [3, 6],
      "child_weights": { "common": 70, "rare": 27, "legendary": 3 }
    },
    {
      "id": "legendary",
      "name_key": "rarity.legendary.name",
      "rank": 2,
      "color": "#e0a526",
      "aptitude_range": [5, 9],
      "child_weights": { "common": 50, "rare": 38, "legendary": 12 }
    }
  ]
}
```

| Champ | Type | Description |
|---|---|---|
| `default` | string, *obligatoire* | Rareté par défaut (population de départ, résidents d'une sauvegarde de phase 1) |
| `rarities[].id` | string, *obligatoire* | Identifiant |
| `rarities[].name_key` | string, *obligatoire* | Clé de localisation |
| `rarities[].rank` | int, *obligatoire* | Rang, 0 = la plus commune ; unique |
| `rarities[].color` | string, *obligatoire* | Couleur d'affichage `#rrggbb` |
| `rarities[].aptitude_range` | array de 2 int, *obligatoire* | Plage des aptitudes de base tirées (`[min, max]`) |
| `rarities[].child_weights` | object rareté → int, *obligatoire* | Poids de la rareté d'un enfant dont le parent de plus haut rang a cette rareté |

Validation : au plus un pack chargé fournit `rarities.json` (en phase de parité) ; `default` et les clés de `child_weights` sont des raretés du fichier ; les rangs sont uniques ; `aptitude_range` vérifie `base_min ≤ min ≤ max ≤ base_max` ; chaque `child_weights` a au moins un poids non nul ; `color` respecte `#[0-9a-f]{6}`. Les raretés servent aussi aux objets (phase 3) et aux animaux (phase 5).

### 12.2 Champs de salle (`rooms/<id>.json`)

```json
{
  "id": "weight_room",
  "category": "training",
  "aptitude": "vigor",
  "training": { "seconds_per_point": [600, 520, 450] }
}
```

```json
{
  "id": "radio",
  "category": "special",
  "aptitude": "charm",
  "recruitment": {
    "base_cycle_seconds": [600, 540, 480],
    "aptitude_weight": 10,
    "morale_bonus": [2, 3, 4]
  }
}
```

(Les autres champs d'une salle sont ceux de § 5, inchangés.)

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `training` | object ou null | `null` | Salle d'entraînement (`GAME_RULES.md` § 9.3) |
| `training.seconds_per_point` | array de 3 int, *obligatoire* | | Secondes par point d'aptitude et par point de valeur actuelle, par niveau |
| `recruitment` | object ou null | `null` | Radio (`GAME_RULES.md` § 9.5) |
| `recruitment.base_cycle_seconds` | array de 3 int, *obligatoire* | | Durée de base d'un cycle de recrutement, par niveau |
| `recruitment.aptitude_weight` | int, *obligatoire* | | Poids de l'aptitude (formule de § 4.1) |
| `recruitment.morale_bonus` | array de 3 int, *obligatoire* | | Moral cible ajouté par module, par niveau |

Validation : une salle a au plus un des champs `production`, `training`, `recruitment` (et, phase 3, `crafting`) ; `training` et `recruitment` exigent `aptitude` ; `seconds_per_point` et `base_cycle_seconds` sont non nuls ; `rush_incidents` doit être vide sans `production` (pas d'accélération sans production).

### 12.3 Nouveaux objets de `rules`

```json
"rules": {
  "progression": {
    "max_level": 50,
    "xp_level_base": 100,
    "xp_level_step": 60,
    "xp_level_square": 6,
    "health_aptitude": "stamina",
    "health_per_level_base": 2,
    "health_per_level_per_aptitude": 0.5
  },
  "family": {
    "courtship_aptitude": "charm",
    "courtship_base": 20,
    "courtship_per_aptitude": 6,
    "couple_bond_seconds": 21600,
    "pregnancy_seconds": 9000,
    "childhood_seconds": 7200
  },
  "recruitment": {
    "wanderer_check_interval_seconds": 2400,
    "wanderer_chance": 0.20,
    "radio_rarity": { "common": 88, "rare": 11, "legendary": 1 },
    "wanderer_rarity": { "common": 93, "rare": 6, "legendary": 1 },
    "radio_morale_cap": 10
  },
  "healing": {
    "medkit_resource": "medkit",
    "antirad_resource": "antirad",
    "medkit_heal": 0.40,
    "antirad_remove": 0.35
  },
  "revive": {
    "revive_cost_base": 150,
    "revive_cost_per_level": 30
  }
}
```

| Champ | Type | Description |
|---|---|---|
| `progression` | object ou absent | Niveaux (`GAME_RULES.md` § 9.1). Absent : pas de niveaux |
| `progression.max_level` | int de 1 à 255 | Niveau maximal |
| `progression.xp_level_base`, `xp_level_step`, `xp_level_square` | int | Coefficients de `xp_requise(n)` |
| `progression.health_aptitude` | string | Aptitude du gain de santé par niveau |
| `progression.health_per_level_base`, `health_per_level_per_aptitude` | number (quantité) | Gain de santé par niveau, en points |
| `family` | object ou absent | Couples et enfants (§ 9.4) |
| `family.courtship_aptitude` | string | Aptitude du rapprochement |
| `family.courtship_base`, `courtship_per_aptitude` | int | Vitesse du rapprochement, en `Bp` par seconde |
| `family.couple_bond_seconds`, `pregnancy_seconds`, `childhood_seconds` | int > 0 | Durées |
| `recruitment` | object ou absent | Radio et errants (§ 9.5, § 9.6) |
| `recruitment.wanderer_check_interval_seconds` | int > 0 | Période du contrôle des errants |
| `recruitment.wanderer_chance` | number (fraction) | Chance par contrôle |
| `recruitment.radio_rarity`, `wanderer_rarity` | object rareté → int | Poids de rareté des arrivants |
| `recruitment.radio_morale_cap` | int | Plafond du bonus de moral des radios |
| `healing` | object ou absent | Trousses et anti-rad (§ 9.7) |
| `healing.medkit_resource`, `antirad_resource` | string | Ressources consommées |
| `healing.medkit_heal`, `antirad_remove` | number (fraction) | Part de la santé maximale soignée ou retirée de la radiation |
| `revive` | object ou absent | Réanimation (§ 9.8). Absent : mort définitive |
| `revive.revive_cost_base`, `revive_cost_per_level` | int | Coût en monnaie |

Validation : les aptitudes et ressources nommées existent ; les clés de `radio_rarity` et `wanderer_rarity` sont des raretés de `rarities.json` (le fichier est alors obligatoire) avec au moins un poids non nul ; `family` exige une salle de catégorie `housing` dans un pack chargé (avertissement sinon) ; `seuil(max_level)` tient dans un `u32` (erreur sinon). Les fractions sont des `number` lus en `Bp` (4 décimales au plus), les quantités en `Milli` (3 décimales au plus).

### 12.4 Pack `base`

`pack.json` (`files.rarities: "rarities.json"`, objets de `rules` ci-dessus), `rarities.json`, `resources.json` (`medkit`, `antirad`), treize salles (`GAME_RULES.md` § 9.12), textes `fr` et `en` des raretés, salles et ressources, sprites placeholders (`tools/make_placeholders.py`).

## 13. Phase 3 — objets, recettes, thèmes

Additions facultatives (`schema_version` 2). Elles exigent `rarities.json` (§ 12.1) dès qu'un objet, une recette ou un thème existe.

### 13.1 `items/<id>.json`

Entrée `files.items` (dossier). Un fichier par objet, nommé d'après son identifiant.

```json
{
  "id": "revolver",
  "name_key": "item.revolver.name",
  "description_key": "item.revolver.description",
  "kind": "weapon",
  "rarity": "rare",
  "scrap_value": 15,
  "icon": "assets/items/revolver.png",
  "weapon": { "damage": [5, 9] }
}
```

```json
{
  "id": "padded_jacket",
  "name_key": "item.padded_jacket.name",
  "description_key": "item.padded_jacket.description",
  "kind": "outfit",
  "rarity": "rare",
  "scrap_value": 14,
  "icon": "assets/items/padded_jacket.png",
  "outfit": { "aptitude_bonus": { "vigor": 2, "stamina": 2 }, "sprite": "assets/residents/outfit_padded_jacket.png" }
}
```

```json
{
  "id": "gear",
  "name_key": "item.gear.name",
  "description_key": "item.gear.description",
  "kind": "junk",
  "rarity": "rare",
  "scrap_value": 4,
  "icon": "assets/items/gear.png"
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `id`, `name_key`, `description_key` | string, *obligatoire* | | |
| `kind` | enum, *obligatoire* | | `weapon`, `outfit`, `junk` (`pet` : § 15.1) |
| `rarity` | string, *obligatoire* | | Rareté de `rarities.json` |
| `scrap_value` | int | `0` | Ferraille obtenue au recyclage |
| `icon` | string, *obligatoire* | | Icône |
| `weapon` | object | | Obligatoire si `kind: weapon`, interdit sinon : `damage` (array de 2 int, `min ≤ max`) |
| `outfit` | object | | Obligatoire si `kind: outfit`, interdit sinon : `aptitude_bonus` (aptitude → int de 1 à `bonus_max`, au moins une entrée), `sprite` (string, facultatif) |

### 13.2 `recipes/<id>.json`

Entrée `files.recipes` (dossier).

```json
{
  "id": "revolver",
  "kind": "weapon",
  "result": "revolver",
  "cost": { "cells": 600, "scrap": 40 },
  "ingredients": [
    { "item": "spring", "count": 1 },
    { "item": "gear", "count": 1 },
    { "item": "copper_wire", "count": 1 }
  ],
  "base_seconds": 7200,
  "requires_plan": true
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `id` | string, *obligatoire* | | Identifiant (peut être celui du résultat) |
| `kind` | enum, *obligatoire* | | `weapon`, `outfit`, `theme` |
| `result` | string, *obligatoire* | | Objet (`weapon`, `outfit`) dont le genre est `kind`, ou thème (`theme`) |
| `cost` | object ressource → int | `{}` | Coût payé au départ |
| `ingredients` | array de `{ item, count }` | `[]` | Objets rangés consommés (`count` ≥ 1, pas deux fois le même objet) |
| `base_seconds` | int > 0, *obligatoire* | | Durée de base (`GAME_RULES.md` § 10.5) |
| `requires_plan` | bool | `false` | Recette inconnue sans son plan |

### 13.3 `themes/<id>.json`

Entrée `files.themes` (dossier).

```json
{
  "id": "rustic",
  "name_key": "theme.rustic.name",
  "rarity": "common",
  "rooms": {
    "dormitory": {
      "1": ["assets/themes/rustic_dormitory_l1_w1.png", "assets/themes/rustic_dormitory_l1_w2.png", "assets/themes/rustic_dormitory_l1_w3.png"],
      "2": ["assets/themes/rustic_dormitory_l2_w1.png", "assets/themes/rustic_dormitory_l2_w2.png", "assets/themes/rustic_dormitory_l2_w3.png"],
      "3": ["assets/themes/rustic_dormitory_l3_w1.png", "assets/themes/rustic_dormitory_l3_w2.png", "assets/themes/rustic_dormitory_l3_w3.png"]
    }
  }
}
```

| Champ | Type | Description |
|---|---|---|
| `id`, `name_key` | string, *obligatoire* | |
| `rarity` | string, *obligatoire* | Rareté (rang des recettes de ce thème) |
| `rooms` | object type de salle → sprites, *obligatoire* | Au moins une salle ; les sprites suivent la règle de `sprites` de la salle (§ 5) |

### 13.4 Champs de salle

```json
{
  "id": "weapon_workshop",
  "category": "crafting",
  "aptitude": "dexterity",
  "crafting": { "kinds": ["weapon"], "max_rank": [0, 1, 2], "aptitude_weight": 10 }
}
```

```json
{ "id": "storage", "inventory_bonus": [10, 14, 18] }
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `crafting` | object ou null | `null` | Atelier : `kinds` (array d'enums `weapon`, `outfit`, `theme`, non vide, sans doublon), `max_rank` (array de 3 int, non décroissant), `aptitude_weight` (int) ; exige `aptitude` ; une salle a au plus un des champs `production`, `training`, `recruitment`, `crafting` |
| `inventory_bonus` | array de 3 int ou null | `null` | Places d'inventaire ajoutées par module, par niveau |

### 13.5 `rules.equipment`

```json
"equipment": {
  "scrap_resource": "scrap",
  "inventory_base_capacity": 12,
  "xp_per_craft": 40,
  "plan_duplicate_scrap": 15
}
```

| Champ | Type | Description |
|---|---|---|
| `scrap_resource` | string, *obligatoire* | Ressource de la ferraille |
| `inventory_base_capacity` | int, *obligatoire* | Capacité de l'inventaire sans entrepôt |
| `xp_per_craft` | int | Expérience par résident présent à la collecte d'un atelier (défaut 0) |
| `plan_duplicate_scrap` | int | Ferraille donnée pour un plan déjà connu (défaut 0) |

Validation : références existantes (rareté, objet, ressource, thème, type de salle d'un thème, aptitude) ; `result` du bon genre ; `rules.equipment` obligatoire si un pack chargé a des objets ; les rangs de `max_rank` existent dans `rarities.json` ; un thème ne nomme que des salles existantes, avec 3 largeurs si la salle est fusionnable.

### 13.6 Pack `base`

`files.items`, `files.recipes`, `files.themes` ; 11 armes, 11 tenues, 8 débris, 25 recettes, 3 thèmes, 3 ateliers, `inventory_bonus` et `storage_bonus` de l'entrepôt, ressource `scrap` (`GAME_RULES.md` § 10.11) ; textes `fr` et `en` ; placeholders dans `assets/items/`, `assets/themes/`.

## 14. Phase 4 — extérieur

Additions facultatives (`schema_version` 2). Sans `exploration.json`, `StartExploration` est refusée (`exploration_disabled`) ; sans quêtes ni bureau, aucune quête n'est disponible.

### 14.1 `enemies/<id>.json`

Entrée `files.enemies` (dossier).

```json
{
  "id": "marauder",
  "name_key": "enemy.marauder.name",
  "health": 60,
  "damage": [4, 8],
  "attack_interval_seconds": 2.0,
  "xp_reward": 35,
  "loot": null,
  "sprite": "assets/enemies/marauder.png"
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `id`, `name_key` | string, *obligatoire* | | |
| `health` | int > 0, *obligatoire* | | Points de vie |
| `damage` | array de 2 int, *obligatoire* | | Dégâts par attaque, `min ≤ max` |
| `attack_interval_seconds` | number (durée) > 0, *obligatoire* | | Intervalle entre deux attaques (3 décimales) |
| `xp_reward` | int | `0` | Expérience de la victoire |
| `loot` | string ou null | `null` | Table tirée à la victoire (exploration et salle de quête) |
| `sprite` | string, *obligatoire* | | |

### 14.2 `loot_tables/<id>.json`

Entrée `files.loot_tables` (dossier).

```json
{
  "id": "explore_mid",
  "rolls": 1,
  "entries": [
    { "weight": 30, "type": "nothing" },
    { "weight": 25, "type": "table", "table": "junk_common" },
    { "weight": 8, "type": "item_rarity", "kind": "weapon", "rarity": "common" },
    { "weight": 4, "type": "item_rarity", "kind": "weapon", "rarity": "rare" },
    { "weight": 2, "type": "table", "table": "plans_rare" },
    { "weight": 6, "type": "resource", "resource": "medkit", "amount": [1, 1] },
    { "weight": 1, "type": "item", "item": "revolver" },
    { "weight": 1, "type": "plan", "recipe": "carbine" }
  ]
}
```

| Champ | Type | Description |
|---|---|---|
| `id` | string, *obligatoire* | |
| `rolls` | int ≥ 1, *obligatoire* | Nombre de tirages |
| `entries[].weight` | int, *obligatoire* | Poids (au moins une entrée de poids non nul) |
| `entries[].type` | enum, *obligatoire* | `nothing`, `resource` (`resource`, `amount: [min, max]`), `item` (`item`), `item_rarity` (`kind`, `rarity` ; au moins un objet correspond), `plan` (`recipe`, avec `requires_plan: true`), `table` (`table`) ; phase 5 : `resident` (`rarity`), `robot` (`robot`), `crate` (`crate`, `count`) |

Validation : références existantes (la recette d'une entrée `plan` a `requires_plan: true`, au moins un objet a le genre et la rareté d'une entrée `item_rarity`) ; `rolls` ≥ 1 ; au moins un poids non nul ; `amount` avec `min ≤ max` ; pas de cycle entre tables ; une chaîne de tables contenues les unes dans les autres en compte 4 au plus (Q-120) ; champs propres au `type` présents, les autres absents.

### 14.3 `exploration.json`

Entrée `files.exploration` (fichier, un seul pack chargé au plus).

```json
{
  "round_seconds": 60,
  "combat_aptitude": "vigor",
  "combat_max_seconds": 120,
  "rad_per_round": 0.8,
  "rad_aptitude": "stamina",
  "rad_aptitude_weight": 8,
  "find_aptitude": "acuity",
  "find_aptitude_weight": 4,
  "cells": [1, 4],
  "cells_aptitude": "fortune",
  "cells_aptitude_weight": 5,
  "encounter_weights": { "quiet": 45, "combat": 25, "find": 22, "event": 8 },
  "find_tables": [
    { "min_hours": 0, "table": "explore_early" },
    { "min_hours": 4, "table": "explore_mid" },
    { "min_hours": 12, "table": "explore_late" }
  ],
  "enemies": [
    { "enemy": "feral_dog", "weight": 30, "min_hours": 0 },
    { "enemy": "warlord", "weight": 3, "min_hours": 24 }
  ],
  "events": [
    {
      "id": "abandoned_cache",
      "weight": 30,
      "min_hours": 0,
      "effects": [{ "type": "resources", "resources": { "cells": [10, 30] } }],
      "journal": ["journal.event.abandoned_cache.1", "journal.event.abandoned_cache.2", "journal.event.abandoned_cache.3"]
    }
  ]
}
```

| Champ | Type | Description |
|---|---|---|
| `round_seconds` | int > 0 | Durée d'un tour |
| `combat_aptitude`, `rad_aptitude`, `find_aptitude`, `cells_aptitude` | string | Aptitudes (`GAME_RULES.md` § 11.3) |
| `combat_max_seconds` | int > 0 | Échanges au plus par combat |
| `rad_per_round` | number (quantité) | Radiation de base par tour, en points |
| `rad_aptitude_weight`, `find_aptitude_weight`, `cells_aptitude_weight` | int | Poids en pourcent par point d'aptitude |
| `cells` | array de 2 int | Piles par tour avant la fortune |
| `encounter_weights` | object `quiet`, `combat`, `find`, `event` → int | Poids des rencontres |
| `find_tables` | array de `{ min_hours, table }` | Tables de trouvaille par tranche, `min_hours` strictement croissants, le premier à 0 |
| `enemies` | array de `{ enemy, weight, min_hours }` | Ennemis possibles ; au moins un à `min_hours` 0 |
| `events[].effects` | array | `{ "type": "resources", "resources": { ressource: [min, max] } }`, `{ "type": "xp", "amount": int }`, `{ "type": "radiation" \| "damage" \| "heal", "amount": number }` |
| `events[].journal` | array de string, non vide | Variantes de texte de l'événement |

### 14.4 `journal.json`

Entrée `files.journal` (fichier).

```json
{
  "entries": {
    "departed": ["journal.departed.1", "journal.departed.2", "journal.departed.3"],
    "combat_won": ["journal.combat_won.1", "journal.combat_won.2", "journal.combat_won.3"],
    "combat_fled": ["journal.combat_fled.1", "journal.combat_fled.2", "journal.combat_fled.3"],
    "fell": ["journal.fell.1", "journal.fell.2", "journal.fell.3"],
    "found_item": ["journal.found_item.1", "journal.found_item.2", "journal.found_item.3"],
    "found_plan": ["journal.found_plan.1", "journal.found_plan.2", "journal.found_plan.3"],
    "found_resource": ["journal.found_resource.1", "journal.found_resource.2", "journal.found_resource.3"],
    "healed": ["journal.healed.1", "journal.healed.2", "journal.healed.3"],
    "antirad_used": ["journal.antirad_used.1", "journal.antirad_used.2", "journal.antirad_used.3"],
    "recalled": ["journal.recalled.1", "journal.recalled.2", "journal.recalled.3"],
    "returned": ["journal.returned.1", "journal.returned.2", "journal.returned.3"]
  }
}
```

Entrée dans un seul pack chargé au plus (Q-121). Toutes les clés de genre sont obligatoires, chacune avec au moins une variante. Les textes vivent dans `localization/` avec les marqueurs `{resident}`, `{enemy}`, `{item}`, `{resource}`, `{amount}`, `{hours}` ; exemple `fr` : `"journal.combat_won.1": "{resident} a mis en fuite un {enemy} sans trop de casse."`. Validation : un marqueur inconnu (ou une accolade jamais fermée) dans un texte du journal ou d'un événement est une erreur, dans toutes les langues.

Validation d'`exploration.json` : `round_seconds` et `combat_max_seconds` > 0 ; `cells` avec `min ≤ max` ; au moins un poids de rencontre non nul ; `find_tables` strictement croissant à partir de 0 ; au moins un ennemi de poids non nul à `min_hours` 0 ; identifiants d'événements uniques et `journal` non vide ; `amount` entier pour `xp`.

### 14.5 `locations/<id>.json` et `quests/<id>.json`

Entrées `files.locations` et `files.quests` (dossiers).

```json
{ "id": "radio_mast", "name_key": "location.radio_mast.name", "map": [45, 30], "travel_seconds": 1500, "icon": "assets/map/radio_mast.png" }
```

```json
{
  "id": "lost_signal",
  "name_key": "quest.lost_signal.name",
  "description_key": "quest.lost_signal.description",
  "location": "radio_mast",
  "team_size": 2,
  "recommended_level": 5,
  "requires": { "population": 0, "office_level": 1, "quests": ["first_steps"] },
  "repeat_after_hours": null,
  "rooms": [
    { "enemies": [{ "enemy": "scavenger", "count": 2 }] },
    {
      "dialogue": {
        "text_key": "quest.lost_signal.dialogue.text",
        "options": [
          {
            "text_key": "quest.lost_signal.dialogue.talk",
            "check": { "aptitude": "charm", "difficulty": 8 },
            "success": [{ "type": "skip_combat" }],
            "failure": [{ "type": "add_enemies", "enemies": [{ "enemy": "burrower", "count": 2 }] }]
          },
          { "text_key": "quest.lost_signal.dialogue.fight", "default": true, "check": null, "success": [], "failure": [] }
        ]
      },
      "enemies": [{ "enemy": "burrower", "count": 1 }]
    },
    { "enemies": [{ "enemy": "rust_crawler", "count": 1 }], "loot": "explore_early" }
  ],
  "rewards": { "resources": { "cells": 400 }, "xp": 120, "items": [], "plans": ["revolver"], "loot": null }
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `map` | array de 2 int (0 à 100), *obligatoire* | | Position sur la carte |
| `travel_seconds` | int > 0, *obligatoire* | | Trajet depuis l'abri |
| `location` | string, *obligatoire* | | Lieu |
| `team_size` | int 1 à 3, *obligatoire* | | Taille maximale de l'équipe |
| `recommended_level` | int | `1` | Indication affichée |
| `requires` | object | `{}` | `population` (int), `office_level` (int, défaut 1), `quests` (identifiants) |
| `repeat_after_hours` | int ou null | `null` | `null` : une seule réussite |
| `rooms` | array non vide | | Salles de quête : `enemies` (`[{ enemy, count ≥ 1 }]`, défaut `[]`), `loot` (table ou `null`), `dialogue` (ou absent) |
| `dialogue.options` | array non vide | | Exactement une option `default: true` ; `check` : `{ aptitude, difficulty }` ou `null` ; `success`, `failure` : effets `skip_combat`, `add_enemies` (`enemies`), `resources` (`resources` : ressource → int), `loot` (`table`), `xp` (`amount`), `damage` (`amount`, number) |
| `rewards` | object | `{}` | `resources`, `xp`, `items`, `plans`, `loot` ; phase 5 : `crates` |

Validation : références existantes ; `requires.quests` sans cycle ; `requires.office_level` au plus 3 ; une salle a des ennemis, un dialogue ou les deux ; `count` ≥ 1 ; un dialogue a au moins une option et exactement une par défaut ; champs d'un effet propres à son `type` présents, les autres absents ; la recette d'une récompense `plans` a `requires_plan: true` ; `map` entre 0 et 100, `travel_seconds` > 0.

### 14.6 Champs de salle et `rules`

```json
{ "id": "warden_office", "category": "special", "mergeable": false, "max_count": 1, "residents_per_module": 0, "quest_office": { "slots": [1, 2, 3] } }
```

```json
"outside": {
  "max_explorers": 20, "max_carried": 15, "return_ratio": 0.5,
  "auto_heal_threshold": 0.35, "auto_antirad_threshold": 0.40,
  "journal_max_entries": 100, "loot_fortune_weight": 3
},
"quests": {
  "room_walk_seconds": 15, "dialogue_timeout_seconds": 30,
  "attack_base_seconds": 2, "min_attack_seconds": 0.3,
  "attack_aptitude": "dexterity", "attack_aptitude_weight": 5,
  "damage_aptitude": "vigor", "damage_per_aptitude": 0.2,
  "defense_aptitude": "stamina", "defense_aptitude_weight": 2,
  "unarmed_damage": [1, 2], "max_carried": 15,
  "crit_base": 0.15, "crit_aptitude": "fortune", "crit_per_aptitude": 0.015,
  "crit_cycle_seconds": 1.2, "crit_perfect_seconds": 0.1,
  "crit_min_multiplier": 1.5, "crit_max_multiplier": 3
},
"accelerator": { "resource": "accelerator", "seconds_per_unit": 1800 }
```

| Champ | Type | Description |
|---|---|---|
| salle `max_count` | int ou null (défaut `null`) | Nombre maximal de salles de ce type (une salle fusionnée compte pour une) |
| salle `quest_office.slots` | array de 3 int | Équipes simultanées par niveau ; au plus un type de salle a `quest_office` |
| salle `residents_per_module` | int | Peut valoir 0 (salle sans résident) |
| `outside.*` | | `GAME_RULES.md` § 11.0 à 11.4 ; `return_ratio` et seuils : fractions |
| `quests.*` | | § 11.7 et 11.8 ; durées en secondes décimales (3 décimales), multiplicateurs et fractions en `Bp` (`crit_max_multiplier` jusqu'à 10) |
| `accelerator.resource`, `seconds_per_unit` | string, int > 0 | § 11.9 |

Autres contraintes : salle `max_count` ≥ 1 ; `return_ratio`, `auto_heal_threshold`, `auto_antirad_threshold`, `crit_base` et `crit_per_aptitude` au plus 1 ; `journal_max_entries`, `seconds_per_unit` et toutes les durées de `quests` > 0. `rules.accelerator` est facultatif : sans lui, aucune échéance n'est accélérable (Q-122).

`rules.outside` est obligatoire si `exploration.json` ou une quête existe ; `rules.quests` si une quête existe ; `crit_min_multiplier ≤ crit_max_multiplier` ; `crit_perfect_seconds ≤ crit_cycle_seconds / 2`.

`rules.risk` (facultatif, R.33) donne les seuils de l'avertissement avant un départ (`GAME_RULES.md` § 11.13) :

```json
"risk": {
  "min_level": 10,
  "min_health": 0.8,
  "min_medkits": 10,
  "min_antirads": 5,
  "quest_min_medkits": 3,
  "weights": { "low_level": 2, "low_health": 2, "few_medkits": 2, "few_antirads": 1, "unarmed": 1, "short_team": 2 },
  "high_score": 4
}
```

Tous les champs sont obligatoires ; `min_health` est une fraction de 1, `high_score` vaut au moins 1.

### 14.7 Pack `base`

`files` : `enemies`, `loot_tables`, `exploration`, `journal`, `locations`, `quests` ; 7 ennemis, 7 tables, 5 événements, 5 lieux, 6 quêtes, le bureau, la ressource `accelerator`, objets de `rules` (`GAME_RULES.md` § 11.12) ; textes `fr` et `en` (au moins 3 variantes originales par genre de journal et par événement) ; placeholders `assets/enemies/`, `assets/map/`.

## 15. Phase 5 — animaux, robots, caisses, objectifs, modes, saisons

Additions facultatives (`schema_version` 2). Sans le fichier ou l'objet de `rules` d'une mécanique, elle est absente (pas de robot, d'objectif, de visiteur… ; un seul mode neutre).

### 15.1 Animaux (`items/<id>.json`, `kind: pet`)

```json
{
  "id": "shepherd_dog",
  "name_key": "item.shepherd_dog.name",
  "description_key": "item.shepherd_dog.description",
  "kind": "pet",
  "rarity": "rare",
  "scrap_value": 0,
  "icon": "assets/pets/shepherd_dog.png",
  "pet": { "bonus": "damage", "value": [0.10, 0.20], "sprite": "assets/pets/shepherd_dog_walk.png" }
}
```

`pet` est obligatoire si `kind: pet`, interdit sinon : `bonus` (enum de `GAME_RULES.md` § 12.1 : `xp_gain`, `max_health`, `production_speed`, `crafting_speed`, `training_speed`, `damage`, `damage_resist`, `explore_find`, `explore_cells`, `return_speed`, `radiation_resist`, `child_rarity`), `value` (2 fractions, `min ≤ max`), `sprite`.

### 15.2 `robots/<id>.json`

Entrée `files.robots` (dossier).

```json
{
  "id": "service_bot",
  "name_key": "robot.service_bot.name",
  "rarity": "rare",
  "health": 300,
  "collect_interval_seconds": 5,
  "combat_dps": 4,
  "repair_cost": 300,
  "explore": { "cells": [3, 8], "max_hours": 12 },
  "sprite": "assets/robots/service_bot.png"
}
```

| Champ | Type | Description |
|---|---|---|
| `health` | int > 0 | Santé |
| `collect_interval_seconds` | int > 0 | Période de collecte |
| `combat_dps` | number (quantité) | Dégâts par seconde contre un incident |
| `repair_cost` | int | Piles |
| `explore` | object ou null (défaut `null` : n'explore pas) | `cells` (2 int), `max_hours` (int > 0) |

### 15.3 `crates/<id>.json`

Entrée `files.crates` (dossier).

```json
{
  "id": "supply_crate",
  "name_key": "crate.supply_crate.name",
  "icon": "assets/crates/supply_crate.png",
  "cards": 4,
  "table": "crate_supply",
  "guaranteed": { "min_rank": 1, "table": "crate_supply_rare" }
}
```

`cards` ≥ 1 ; `guaranteed` facultatif (`null`). Entrées de table de butin ajoutées en phase 5 (§ 14.2) : `{ "type": "resident", "rarity": "rare" }`, `{ "type": "robot", "robot": "service_bot" }`, `{ "type": "crate", "crate": "pet_crate", "count": 1 }` (une caisse ne peut pas se contenir elle-même, même indirectement). Récompenses de quête : `rewards.crates` (caisse → nombre).

### 15.4 `objectives/<id>.json`

Entrée `files.objectives` (dossier).

```json
{
  "id": "daily_collect_food",
  "kind": "daily",
  "text_key": "objective.daily_collect_food.text",
  "stat": "collected:food",
  "target_range": [100, 400],
  "target_step": 50,
  "weight": 10,
  "min_population": 0,
  "season": null,
  "reward": { "resources": { "cells": 150 }, "crates": {}, "loot": null }
}
```

```json
{
  "id": "ach_firefighter",
  "kind": "achievement",
  "text_key": "objective.ach_firefighter.text",
  "stat": "incidents_resolved:fire",
  "target": 50,
  "reward": { "crates": { "supply_crate": 1 } }
}
```

| Champ | Type | Défaut | Description |
|---|---|---|---|
| `kind` | enum, *obligatoire* | | `daily` ou `achievement` |
| `text_key` | string, *obligatoire* | | Texte, avec le marqueur `{target}` |
| `stat` | string, *obligatoire* | | Genre de compteur (`GAME_RULES.md` § 12.4), suivi de `:` et d'un identifiant pour les genres qui l'acceptent (préfixe du pack complété) |
| `target_range`, `target_step` | array de 2 int, int ≥ 1 | | `daily` seulement, obligatoires ; `(max − min)` multiple de `target_step` |
| `target` | int ≥ 1 | | `achievement` seulement, obligatoire |
| `weight` | int | `1` | `daily` : poids du tirage |
| `min_population` | int | `0` | `daily` : population maximale atteinte nécessaire |
| `season` | string ou null | `null` | `daily` : seulement pendant cette saison |
| `reward` | object | `{}` | `resources`, `crates`, `loot` (table) |

### 15.5 `modes.json`

Entrée `files.modes` (fichier).

```json
{
  "default": "normal",
  "modes": [
    { "id": "normal", "name_key": "mode.normal.name", "description_key": "mode.normal.description" },
    {
      "id": "survival",
      "name_key": "mode.survival.name",
      "description_key": "mode.survival.description",
      "revive_allowed": false,
      "incident_chance": 1.5,
      "raid_chance": 1.5,
      "incident_damage": 1.5,
      "enemy_damage": 1.25,
      "consumption": 1.25,
      "rush_fail_bonus": 0.10,
      "accelerator_allowed": true,
      "reward": 1.5
    }
  ]
}
```

Modificateurs facultatifs : booléens (défaut `true`), multiplicateurs (number, fraction, 4 décimales, de 0 à 10, défaut 1), `rush_fail_bonus` (fraction, défaut 0).

### 15.6 `seasons/<id>.json`

Entrée `files.seasons` (dossier).

```json
{
  "id": "longest_night",
  "name_key": "season.longest_night.name",
  "start": "12-15",
  "end": "01-05",
  "decor": "longest_night",
  "gift": { "crates": { "supply_crate": 2, "pet_crate": 1 } },
  "themes": ["lanterns"],
  "visitor_reward": 1.0
}
```

`start`, `end` : `"MM-DD"` valides (le 29 février est refusé) ; `gift`, `themes` (défaut `[]`), `visitor_reward` (fraction, défaut 1), `decor` (string, défaut `null`).

### 15.7 Champs de salle et `rules`

```json
{ "id": "entrance", "category": "entrance", "upgrade_cost": [0, 500, 1500], "door": { "health": [300, 600, 1000] } }
```

```json
"robots": { "max_count": 5, "robot_fallback_cells": 500 },
"crates": { "resident_fallback_cells": 300 },
"objectives": { "slots": 3, "reroll_cooldown_seconds": 86400 },
"visitor": {
  "check_interval_seconds": 60, "chance_base": 0.02, "chance_per_fortune": 0.002,
  "stay_seconds": 8, "cells": [50, 250], "cells_fortune_weight": 5,
  "crate_chance": 0.05, "crate": "supply_crate"
}
```

| Champ | Description |
|---|---|
| salle `door.health` | array de 3 int > 0, sur le type `entrance` seulement (`GAME_RULES.md` § 12.7) |
| `robots` | Exigé si un robot existe |
| `crates.resident_fallback_cells` | Piles données à la place d'un résident sans place |
| `objectives.slots` | 1 à 5 ; `reroll_cooldown_seconds` > 0 |
| `visitor.*` | § 12.6 ; chances en fractions ; `crate` facultatif |

### 15.8 Pack `base`

`files` : `robots`, `crates`, `objectives`, `modes`, `seasons` ; 13 animaux, 1 robot, 2 caisses et 3 tables, 29 objectifs (17 quotidiens dont 3 de saison, 12 succès), 2 modes, 3 saisons, le thème `lanterns`, `door` et `upgrade_cost` du sas, objets de `rules` (`GAME_RULES.md` § 12.13) ; textes `fr` et `en` ; placeholders `assets/pets/`, `assets/robots/`, `assets/crates/`.

## 16. Compléments de parité (R.17 à R.21)

Additions facultatives (`schema_version` 2). Règles : `docs/GAME_RULES.md` § 13.

### 16.1 `rarities.json` : `sell_value`

Chaque rareté accepte `sell_value` (int, défaut `0`) : piles gagnées par la vente d'un objet de cette rareté ; `0` : les objets de cette rareté ne se vendent pas (§ 13.1).

### 16.2 Quêtes du jour

`quests/<id>.json` : `daily` (bool, défaut `false`) : la quête suit la rotation quotidienne (§ 13.2) ; `repeat_after_hours` doit alors être `null` ou absent (erreur sinon). `rules.quests.daily_slots` (int, défaut `3`) : quêtes du jour proposées en même temps.

`weekly` (bool, défaut `false`) : la quête suit la rotation hebdomadaire (`GAME_RULES.md` § 14.3) ; mêmes règles pour `repeat_after_hours`, et `daily` doit être `false`. `rules.quests.weekly_slots` (int, défaut `2`) : quêtes de la semaine proposées en même temps.

### 16.3 Menaces

`incidents/<id>.json` :

- `steal_resource` (identifiant de ressource, facultatif) : ressource prise par un `invader` ; absent ou `null`, la monnaie.
- `spawn` (facultatif, `kind: "room"` seulement) : `{ "where": "edge" | "deep", "weight": n }` avec `n ≥ 1` (§ 13.3 des règles).

`rules.infestation` (facultatif) : `{ "check_interval_seconds": n ≥ 1, "chance": fraction }` ; absent, les incidents avec `spawn` n'apparaissent jamais.

### 16.4 Résidents légendaires

`pack.json` : `files.residents` (dossier, facultatif). `residents/<id>.json` (`schemas/resident.schema.json`) :

- `id` (nom du fichier), `first_name`, `last_name` (noms propres, non traduits, non vides), `sex` (`"female"` | `"male"`), `description_key` (biographie) ;
- `aptitudes` : une valeur pour **chaque** aptitude des packs, entre `base_min` et `base_max`.

Table de butin : entrée `{ "weight": n, "type": "legend" }`, sans autre champ. Quête : `rewards.legends` (liste d'identifiants).

### 16.5 Production à plusieurs ressources

`rooms/<id>.json`, `production.extra_outputs` (facultatif) : liste de `{ "resource": id, "output": [niveau 1, 2, 3] }`. Chaque ressource diffère de `production.resource` et des autres de la liste.

## 17. Apparence des résidents (R.26)

`appearance.json`, déclaré par `files.appearance` de `pack.json` ; le dernier pack qui en fournit un l'emporte. Schéma : `schemas/appearance.schema.json`.

```json
{
  "hair_styles": {
    "female": [{ "id": "ponytail", "name_key": "hair.ponytail" }],
    "male": [{ "id": "cropped", "name_key": "hair.cropped" }]
  },
  "hair_colors": ["#33211a"],
  "outfit_colors": ["#458cd9"]
}
```

Chaque liste a de 1 à 256 entrées. Les couleurs s'écrivent `#rrggbb` en minuscules. L'`id` d'une coiffure désigne la forme dessinée par l'affichage (`ponytail`, `long`, `bob`, `bun` ; `cropped`, `quiff`, `curly`, `shaved`) et ne se répète pas dans une liste. L'état range des indices : ajouter à la fin d'une liste ne change personne ; les premières valeurs (deux coiffures de femme, une d'homme, cinq couleurs de cheveux, six de tenue) sont celles des nouveaux résidents (`GAME_RULES.md` § 14.2).

Champ de salle `salon` : `{ "cost": [150, 100, 60] }`, le prix d'un changement d'apparence par niveau.

