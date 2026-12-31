# Format des packs

Version du format : **`schema_version: 2`** (la version 1 avait `rules.raid_steal_per_second`, supprimé par T1.13 : le vol des pillards est `steal_per_second` de l'incident)

Ce document décrit tous les fichiers d'un pack. Chaque type de fichier correspond à une structure `Raw*` de `crates/core/src/data/raw.rs`, dont le JSON Schema est **généré** dans `schemas/` par `openshelter-cli schema` : `pack.schema.json`, `resources.schema.json`, `aptitudes.schema.json`, `room.schema.json` (un fichier de `rooms/`), `incident.schema.json` (un fichier de `incidents/`), `names.schema.json`, `localization.schema.json` (un fichier de `localization/`). `openshelter-cli schema --check` échoue si un schéma versionné est absent, différent ou en trop. `openshelter-cli validate packs` vérifie tous les packs en CI. Toute modification d'un champ met à jour ce document, la structure `Raw*`, les schémas régénérés et, en cas de rupture, `schema_version`.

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

Dans `rules`, `fortune_aptitude` (string, facultatif, défaut `null`) est l'aptitude des règles de chance : piles bonus à la collecte (`GAME_RULES.md` § 4.3) et risque d'accélération (§ 4.4). Absente, aucun résident n'a de fortune (voir `docs/QUESTIONS.md` Q-011). Les autres champs de `rules` sont décrits dans `docs/GAME_RULES.md` § 5.

---

## 3. `resources.json`

```json
{
  "resources": [
    {
      "id": "power",
      "name_key": "resource.power.name",
      "icon": "assets/ui/icon_power.png",
      "base_capacity": 100,
      "shown_in_hud": true
    },
    {
      "id": "cells",
      "name_key": "resource.cells.name",
      "icon": "assets/ui/icon_cells.png",
      "base_capacity": null,
      "shown_in_hud": true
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
| `population_bonus` | array de 3 int ou null | `null` | Capacité de population ajoutée par module |
| `random_incidents` | array | `[]` | Table pondérée des incidents aléatoires |
| `rush_incidents` | array | `[]` | Table pondérée des incidents en cas d'échec d'accélération. Vide = pas d'accélération possible |
| `sprites` | object, *obligatoire* | | Par niveau (`"1"`,`"2"`,`"3"`), un sprite par largeur (1, 2, 3 modules) |

`production` :

| Champ | Type | Description |
|---|---|---|
| `resource` | string, *obligatoire* | Ressource produite |
| `output` | array de 3 int, *obligatoire* | Quantité par cycle et par module, par niveau |
| `base_cycle_seconds` | array de 3 int, *obligatoire* | Durée de base d'un cycle, par niveau |
| `aptitude_weight` | int, *obligatoire* | Poids de l'aptitude dans la formule du cycle |
| `bonus_cells` | array de 3 int | Piles bonus possibles à la collecte, par niveau. Défaut `[0,0,0]` (voir `docs/QUESTIONS.md` Q-004) |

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
  "last_names": ["Berg", "Moreau", "Novak"]
}
```

Au moins 50 prénoms par liste et 100 noms de famille dans le pack `base`. Les noms doivent être génériques (aucun nom de personnage existant d'une œuvre).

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

Une entrée de `files` absente veut dire que le pack ne fournit pas ce contenu. Les dossiers de contenu se lisent comme `rooms/` (§ 11 : ordre alphabétique, fichiers `.json`, nom du fichier = identifiant).

## 11. Chargement et validation

`openshelter_core::data::load_packs(dossier)` (et `openshelter-cli validate <dossier>`) applique ces règles, en plus de celles des sections précédentes. Toutes les erreurs sont collectées ; chacune donne le fichier (relatif au dossier des packs, séparateurs `/`), le chemin du champ (`production.output`, `random_incidents[0].incident`, `-` pour le fichier entier) et le problème.

- **Dossier des packs** : un sous-dossier par pack, lus dans l'ordre alphabétique ; les fichiers posés directement dans le dossier sont ignorés. Un sous-dossier sans `pack.json` est une erreur.
- **Manifeste** : `schema_version` égale à la version du moteur (sinon le pack n'est pas lu plus loin) ; `id` au format `[a-z][a-z0-9_]{2,31}` ; `version` et `depends_on[].version` au format `MAJOR.MINOR.PATCH` (chiffres seulement, sans suffixe) ; deux packs avec le même `id` sont une erreur.
- **Dépendances** : un pack requis doit être chargé, dans une version supérieure ou égale à la version demandée ; un cycle est une erreur. Ordre de chargement : un pack vient après tous ceux dont il dépend, à égalité par ordre alphabétique d'identifiant.
- **Fichiers** : les dossiers `rooms/`, `incidents/` et `localization/` sont lus dans l'ordre alphabétique, seuls les fichiers `.json` comptent. Un fichier de `rooms/` ou d'`incidents/` porte le nom de son identifiant (`rooms/generator.json` contient `"id": "generator"`). La langue d'un fichier de `localization/` est son nom sans extension.
- **Identifiants** : `thing_id` au format `[a-z][a-z0-9_]*` (voir `docs/QUESTIONS.md` Q-003) ; un même identifiant complet défini deux fois (ressource, aptitude, salle ou incident) est une erreur.
- **Nombres** : un entier trop grand pour sa grandeur est une erreur (`grid_columns` et `grid_floors` : 255 au plus) ; `damage_per_second` ne peut pas être négatif.
- **`rules`** : exactement un pack chargé définit `rules` (aucun est aussi une erreur) ; `currency`, `food_resource`, `water_resource`, `power_resource` et les clés de `starting_stock` sont des ressources existantes ; `fortune_aptitude`, si présent, est une aptitude existante ; la grille contient au moins 4 colonnes et 1 étage (le sas et le premier monte-charge, côte à côte à l'étage 0).
- **Aptitudes** : `base_min` ≤ `base_max` ; si plusieurs packs ont un fichier d'aptitudes, leurs bornes (`base_min`, `base_max`, `bonus_max`) sont identiques (voir Q-005).
- **Localisation** : une clé est requise si une définition la nomme (`name_key`, `description_key`, `short_key`) ou si une langue la définit. Absente en `en` : erreur ; absente dans une autre langue : avertissement (le texte `en` est utilisé). Une même clé définie par deux packs dans la même langue est une erreur (voir Q-005).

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
| `progression.max_level` | int ≥ 1 | Niveau maximal |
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
| `crafting` | object ou null | `null` | Atelier : `kinds` (array d'enums `weapon`, `outfit`, `theme`, non vide, sans doublon), `max_rank` (array de 3 int, croissant), `aptitude_weight` (int) ; exige `aptitude` |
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
