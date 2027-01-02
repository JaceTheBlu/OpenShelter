# Guide du modding

Ce guide s'adresse à quelqu'un qui veut ajouter du contenu à OpenShelter sans toucher au code du jeu. Il suffit d'écrire des fichiers JSON et des images PNG.

Ce fichier (français) est **la version de référence**. `MODDING.en.md` en est la traduction ; en cas d'écart, le français l'emporte. La spécification exacte de chaque champ est dans [`DATA_FORMAT.md`](DATA_FORMAT.md) : ce guide y renvoie sans la recopier.

Sommaire : [Ce qu'est un pack](#ce-quest-un-pack) · [Ce qu'on peut modder, et les limites](#ce-quon-peut-modder-et-les-limites) · [Tutoriel](#tutoriel--le-pack-brasserie) · [Valider](#valider-et-lire-les-erreurs) · [Installer](#installer-un-mod-dans-le-jeu) · [Équilibrer](#tester-léquilibrage) · [Images](#conseils-pour-les-images) · [Traductions](#traductions) · [Dépannage](#dépannage-et-questions-fréquentes) · [Licence et partage](#licence-et-partage) · [Référence des fichiers](#référence-des-fichiers)

## Ce qu'est un pack

Un **pack** est un dossier qui contient un fichier `pack.json` (le manifeste) et du contenu. Le jeu n'a aucun contenu codé en dur : ses salles, ressources, objets et quêtes viennent du pack `base` (`packs/base/`). Un mod est un pack de plus, posé **à côté** de `base` :

```
packs/
├── base/              le jeu
└── brasserie/         votre mod
    ├── pack.json      manifeste (obligatoire)
    ├── resources.json
    ├── rooms/         un fichier par salle
    ├── localization/  fr.json, en.json
    └── assets/        vos images
```

Les dossiers exacts sont ceux que nomme `files` dans `pack.json`. Un dossier ou un fichier nommé dans `files` doit exister ; un fichier présent mais non nommé est ignoré.

**Empilement.** Tous les sous-dossiers du dossier des packs sont chargés ; il n'y a pas de liste de mods à activer ni d'ordre à choisir. `depends_on` dit de quels packs le vôtre a besoin, avec une version minimale ; un pack est chargé après ceux dont il dépend, à égalité par ordre alphabétique d'identifiant.

**Identifiants.** Chaque contenu a un identifiant complet `pack:chose`, par exemple `base:kitchen` ou `brasserie:brewery`. Dans vos fichiers, **un identifiant sans préfixe désigne votre propre pack**. Pour citer le contenu de `base`, écrivez toujours `base:...` : `"aptitude": "base:dexterity"`, `"base:cells"`, `"base:rats"`. Un identifiant de pack fait 3 à 32 caractères (`a` à `z`, chiffres, `_`, en commençant par une lettre). Un fichier d'un dossier de contenu porte le nom de son identifiant : `rooms/brewery.json` contient `"id": "brewery"`.

**Versions.** `version` est de la forme `1.0.0`. Attention : une partie sauvegardée retient la version exacte de chaque pack (voir [Dépannage](#dépannage-et-questions-fréquentes)).

## Ce qu'on peut modder, et les limites

| Vous voulez… | Possible ? | Comment, ou pourquoi non |
|---|---|---|
| Ajouter une salle, une ressource, un groupe de la barre du haut | Oui | Constructible et affiché dès le chargement |
| Ajouter un incident dans **vos** salles | Oui | `random_incidents`, `rush_incidents` de vos salles |
| Ajouter des pillards (`kind: invader`) | Oui | Ils rejoignent le tirage des raids du jeu |
| Ajouter des armes et des tenues | Oui | Fabrication par vos recettes dans les ateliers de `base` ; les objets peuvent aussi sortir des tables de `base` qui tirent « un objet de telle rareté » |
| Ajouter quêtes, lieux, objectifs, succès, saisons, résidents légendaires, thèmes de salle | Oui | Ils rejoignent ce qui existe. Un thème peut habiller les salles de `base` |
| Ajouter animaux de compagnie, robots, caisses | Oui | Les animaux sortent des caisses à animaux de `base` ; les robots et les caisses d'un mod ne s'obtiennent que par **ses** quêtes, objectifs, saisons ou tables |
| Ajouter des prénoms et des noms | Oui | `names.json` s'ajoute aux listes |
| Changer les coiffures et les couleurs des résidents | Oui | `appearance.json` : le dernier pack chargé remplace tout le fichier (exemple [`examples/mods/dusk_colors/`](../examples/mods/dusk_colors/)) |
| **Modifier** une salle, un objet, un texte… de `base` | **Non** | Redéfinir un identifiant est une erreur (`is defined twice`) ; une clé de traduction aussi |
| Changer les règles (`rules` : consommation, coûts, chances) | **Non** par un mod | Un seul pack peut définir `rules`, et `base` le fait. Voir [Faire une variante de base](#faire-une-variante-de-base) |
| Changer l'exploration, le journal, les raretés, les modes de jeu, l'entrée de l'abri, le bureau des quêtes | **Non** par un mod | Un seul de chaque, et `base` le fournit |
| Ajouter un incident, un butin ou un ennemi **à** une salle, une table ou l'exploration de `base` | **Non** | Les tables de `base` ne sont pas extensibles |
| Ajouter une aptitude ou une rareté | **Non** | Les résidents légendaires de `base` doivent donner toutes les aptitudes ; un seul fichier de raretés |
| Écrire une règle nouvelle (une salle qui consomme de l'eau pour produire, un effet particulier) | **Non** | Pas de scripts : seules les mécaniques du moteur existent. Une salle ne consomme que de l'énergie |
| Choisir l'animation d'un incident, la couleur des lampes d'une salle, la place des lits | **Non** | Listes dans le code du jeu. Un incident de mod en salle montre de la fumée, des pillards de mod montrent une bagarre ; une salle prend la couleur de sa catégorie ; un dortoir de mod n'a pas de lits reconnus |
| Changer l'habit dessiné d'un résident par une tenue | **Non** | Le champ `outfit.sprite` n'est pas utilisé par l'affichage actuel |
| Traduire l'interface dans une autre langue que fr et en | **Non** | Les textes d'un mod peuvent exister en d'autres langues, mais le jeu ne propose que le français et l'anglais |
| Activer ou désactiver un mod depuis le jeu, l'installer depuis le jeu | **Non** | Pas de gestionnaire de mods |

Deux défauts connus de `base` à ne pas prendre pour des erreurs de votre mod : un incident avec `spawn` n'apparaît que si `rules.infestation` existe, et le `pack.json` de `base` ne l'a pas (`QUESTIONS.md` Q-370) ; un incident `spawn` dans un mod n'apparaît donc jamais aujourd'hui.

## Tutoriel : le pack Brasserie

En un quart d'heure environ, on construit le pack [`examples/mods/brasserie/`](../examples/mods/brasserie/) : une salle de production à trois niveaux, sa ressource dans un nouveau groupe de la barre du haut, un geste de travail, un incident, une tenue et sa recette, un lieu, une quête et un objectif du jour.

Il faut le dépôt du jeu et Rust (installé par `rustup`, la bonne version est choisie toute seule). Toutes les commandes se lancent depuis la racine du dépôt, dans un terminal Linux ou macOS (sous Windows : Git Bash ; non essayé).

### Étape 0 : un dossier de travail

```bash
mkdir -p build/modtest
cp -r packs/base build/modtest/
mkdir build/modtest/brasserie
```

`build/` est ignoré par git. On travaille sur une copie pour ne rien casser.

### Étape 1 : le manifeste et les textes

`build/modtest/brasserie/pack.json` :

```json
{
  "schema_version": 2,
  "id": "brasserie",
  "version": "1.0.0",
  "name_key": "brasserie.pack.name",
  "description_key": "brasserie.pack.description",
  "authors": ["OpenShelter contributors"],
  "license": "CC0-1.0",
  "depends_on": [{ "id": "base", "version": "0.1.0" }],
  "files": { "localization": "localization/" }
}
```

Le jeu n'écrit jamais un texte en dur : chaque nom est une **clé**, traduite dans `localization/`. Les clés sont communes à tous les packs : préfixez-les par votre identifiant. Écrivez tout de suite les deux fichiers complets.

`localization/fr.json` :

<!-- examples/mods/brasserie/localization/fr.json -->
```json
{
  "brasserie.pack.name": "Brasserie",
  "brasserie.pack.description": "Une cave à brasser la cervoise, son incident, une tenue et une quête.",
  "brasserie.hud_group.cellar": "Cave",
  "brasserie.resource.brew": "Cervoise",
  "brasserie.room.brewery.name": "Brasserie",
  "brasserie.room.brewery.description": "Brasse la cervoise. Les résidents adroits y travaillent plus vite.",
  "brasserie.incident.foam": "Débordement de mousse",
  "brasserie.item.apron.name": "Tablier de brasseur",
  "brasserie.item.apron.description": "Cuir épais, poches pleines de houblon.",
  "brasserie.location.malt_house": "Vieille malterie",
  "brasserie.quest.cellar_run.name": "La cave oubliée",
  "brasserie.quest.cellar_run.description": "Des fûts dorment encore sous la malterie. Des bêtes aussi.",
  "brasserie.objective.collect_brew": "Récolter {target} de cervoise"
}
```

`localization/en.json` (obligatoire : c'est la langue de repli) :

<!-- examples/mods/brasserie/localization/en.json -->
```json
{
  "brasserie.pack.name": "Brewery",
  "brasserie.pack.description": "A cellar that brews ale, its incident, an outfit and a quest.",
  "brasserie.hud_group.cellar": "Cellar",
  "brasserie.resource.brew": "Ale",
  "brasserie.room.brewery.name": "Brewery",
  "brasserie.room.brewery.description": "Brews ale. Dexterous residents work faster here.",
  "brasserie.incident.foam": "Foam overflow",
  "brasserie.item.apron.name": "Brewer's apron",
  "brasserie.item.apron.description": "Thick leather, pockets full of hops.",
  "brasserie.location.malt_house": "Old malt house",
  "brasserie.quest.cellar_run.name": "The forgotten cellar",
  "brasserie.quest.cellar_run.description": "Casks still sleep under the malt house. So do beasts.",
  "brasserie.objective.collect_brew": "Collect {target} ale"
}
```

Vérifiez :

```bash
cargo run -p openshelter-cli -- validate build/modtest
```

```
2 pack(s) valid: base, brasserie
```

Refaites cette commande après chaque étape. À chaque étape, ajoutez dans `files` du manifeste l'entrée du contenu créé.

### Étape 2 : la ressource et son groupe

Ajoutez `"resources": "resources.json"` dans `files`, puis créez `resources.json` :

<!-- examples/mods/brasserie/resources.json -->
```json
{
  "hud_groups": [
    {
      "id": "cellar",
      "name_key": "brasserie.hud_group.cellar",
      "order": 35
    }
  ],
  "resources": [
    {
      "id": "brew",
      "name_key": "brasserie.resource.brew",
      "icon": "assets/ui/icon_brew.png",
      "base_capacity": 100,
      "hud_group": "cellar",
      "hud_order": 1
    }
  ]
}
```

`hud_groups` crée un cadre de plus dans la barre du haut ; `order` le place entre les consommables (30) et les matériaux (40) de `base`.

### Étape 3 : la salle, son geste et son incident

Ajoutez `"rooms": "rooms/"` et `"incidents": "incidents/"` dans `files`.

`rooms/brewery.json` :

<!-- examples/mods/brasserie/rooms/brewery.json -->
```json
{
  "id": "brewery",
  "name_key": "brasserie.room.brewery.name",
  "description_key": "brasserie.room.brewery.description",
  "category": "production",
  "unlock_population": 0,
  "residents_per_module": 2,
  "build_cost_base": 150,
  "build_cost_step": 30,
  "upgrade_cost": [
    0,
    1500,
    4000
  ],
  "power_per_hour": [
    3,
    4,
    5
  ],
  "aptitude": "base:dexterity",
  "work_gesture": "stir",
  "production": {
    "resource": "brew",
    "output": [
      8,
      11,
      14
    ],
    "base_cycle_seconds": [
      300,
      280,
      260
    ],
    "aptitude_weight": 10,
    "bonus_cells": [
      2,
      3,
      4
    ]
  },
  "random_incidents": [
    {
      "incident": "foam",
      "weight": 2
    },
    {
      "incident": "base:rats",
      "weight": 1
    }
  ],
  "rush_incidents": [
    {
      "incident": "foam",
      "weight": 2
    },
    {
      "incident": "base:fire",
      "weight": 1
    }
  ],
  "sprites": {
    "1": [
      "assets/rooms/brewery_l1_w1.png",
      "assets/rooms/brewery_l1_w2.png",
      "assets/rooms/brewery_l1_w3.png"
    ],
    "2": [
      "assets/rooms/brewery_l2_w1.png",
      "assets/rooms/brewery_l2_w2.png",
      "assets/rooms/brewery_l2_w3.png"
    ],
    "3": [
      "assets/rooms/brewery_l3_w1.png",
      "assets/rooms/brewery_l3_w2.png",
      "assets/rooms/brewery_l3_w3.png"
    ]
  }
}
```

- Les tableaux de trois valeurs sont les niveaux 1, 2 et 3.
- `work_gesture` choisit le geste des résidents au travail (ici remuer une cuve) parmi la liste de [DATA_FORMAT § 5](DATA_FORMAT.md#5-roomsidjson).
- `sprites` : trois niveaux, et trois largeurs (1, 2 ou 3 modules) car la salle peut fusionner.
- `foam` est notre incident ; `base:rats` et `base:fire` sont ceux du jeu.

`incidents/foam.json` :

<!-- examples/mods/brasserie/incidents/foam.json -->
```json
{
  "id": "foam",
  "name_key": "brasserie.incident.foam",
  "kind": "room",
  "health": 55,
  "damage_per_second": 1.5,
  "resolve_aptitude": "base:vigor",
  "spread_after_seconds": 30,
  "blocks_production": true,
  "xp_reward": 15,
  "effect": "assets/incidents/foam.png"
}
```

### Étape 4 : les images

Pour démarrer sans dessiner, le dépôt fabrique des images d'attente (des rectangles étiquetés) pour tout ce que votre pack nomme :

```bash
python3 tools/make_placeholders.py build/modtest/brasserie
```

Faites-le après l'étape 7, ou relancez-le à la fin. **Cette commande écrase les images existantes** du pack. Le pack d'exemple a ses propres dessins, écrits par `examples/mods/brasserie/make_art.py` : copiez son dossier `assets/` si vous voulez le même résultat.

```bash
cp -r examples/mods/brasserie/assets build/modtest/brasserie/
```

### Étape 5 : la tenue et sa recette

Ajoutez `"items": "items/"` et `"recipes": "recipes/"` dans `files`.

`items/brewer_apron.json` :

<!-- examples/mods/brasserie/items/brewer_apron.json -->
```json
{
  "id": "brewer_apron",
  "name_key": "brasserie.item.apron.name",
  "description_key": "brasserie.item.apron.description",
  "kind": "outfit",
  "rarity": "base:common",
  "scrap_value": 5,
  "icon": "assets/items/brewer_apron.png",
  "outfit": {
    "aptitude_bonus": {
      "base:dexterity": 2,
      "base:charm": 1
    }
  }
}
```

`recipes/brewer_apron.json` (la cervoise sert enfin à quelque chose) :

<!-- examples/mods/brasserie/recipes/brewer_apron.json -->
```json
{
  "id": "brewer_apron",
  "kind": "outfit",
  "result": "brewer_apron",
  "cost": {
    "base:cells": 120,
    "brew": 40
  },
  "ingredients": [
    {
      "item": "base:fabric_roll",
      "count": 1
    }
  ],
  "base_seconds": 1800
}
```

La recette apparaît dans l'atelier de couture de `base` (débloqué à 38 résidents). `base:fabric_roll` est un débris du jeu.

### Étape 6 : un lieu, une quête, un objectif

Ajoutez `"locations": "locations/"`, `"quests": "quests/"` et `"objectives": "objectives/"` dans `files`.

`locations/malt_house.json` (`map` : position de 0 à 100 sur la carte ; évitez les lieux de `base`) :

<!-- examples/mods/brasserie/locations/malt_house.json -->
```json
{
  "id": "malt_house",
  "name_key": "brasserie.location.malt_house",
  "map": [
    34,
    62
  ],
  "travel_seconds": 1200,
  "icon": "assets/map/malt_house.png"
}
```

`quests/cellar_run.json` (la tenue est aussi donnée en récompense, pour la voir plus tôt) :

<!-- examples/mods/brasserie/quests/cellar_run.json -->
```json
{
  "id": "cellar_run",
  "name_key": "brasserie.quest.cellar_run.name",
  "description_key": "brasserie.quest.cellar_run.description",
  "location": "malt_house",
  "team_size": 2,
  "recommended_level": 3,
  "requires": {
    "office_level": 1
  },
  "repeat_after_hours": 24,
  "rooms": [
    {
      "enemies": [
        {
          "enemy": "base:feral_dog",
          "count": 2
        }
      ]
    },
    {
      "enemies": [
        {
          "enemy": "base:rust_crawler",
          "count": 1
        }
      ]
    }
  ],
  "rewards": {
    "resources": {
      "brew": 40,
      "base:cells": 150
    },
    "xp": 80,
    "items": [
      "brewer_apron"
    ]
  }
}
```

`objectives/daily_collect_brew.json` (`{target}` dans le texte est remplacé par le nombre tiré) :

<!-- examples/mods/brasserie/objectives/daily_collect_brew.json -->
```json
{
  "id": "daily_collect_brew",
  "kind": "daily",
  "text_key": "brasserie.objective.collect_brew",
  "stat": "collected:brew",
  "target_range": [
    40,
    120
  ],
  "target_step": 20,
  "weight": 8,
  "reward": {
    "resources": {
      "base:cells": 150
    }
  }
}
```

### Étape 7 : le résultat

Le manifeste complet :

<!-- examples/mods/brasserie/pack.json -->
```json
{
  "schema_version": 2,
  "id": "brasserie",
  "version": "1.0.0",
  "name_key": "brasserie.pack.name",
  "description_key": "brasserie.pack.description",
  "authors": [
    "OpenShelter contributors"
  ],
  "license": "CC0-1.0",
  "depends_on": [
    {
      "id": "base",
      "version": "0.1.0"
    }
  ],
  "files": {
    "resources": "resources.json",
    "rooms": "rooms/",
    "incidents": "incidents/",
    "items": "items/",
    "recipes": "recipes/",
    "locations": "locations/",
    "quests": "quests/",
    "objectives": "objectives/",
    "localization": "localization/"
  }
}
```

```bash
cargo run -p openshelter-cli -- validate build/modtest
cargo run -p openshelter-cli -- simulate --packs build/modtest --hours 2 --seed 42
```

Puis [installez le mod](#installer-un-mod-dans-le-jeu) et construisez la brasserie : elle est disponible dès le début (`unlock_population: 0`).

## Valider et lire les erreurs

`validate` prend le dossier **qui contient les packs** (pas le dossier du mod) et liste tous les problèmes d'un coup. Chaque ligne se lit `fichier: champ: problème`. Exemples réels obtenus en abîmant le pack Brasserie :

| Message | Cause |
|---|---|
| `brasserie/recipes/brewer_apron.json: cost.cells: unknown resource `​`brasserie:cells`​`` | Préfixe oublié : écrire `base:cells` |
| `brasserie/rooms/brewery.json: -: invalid format: unknown field `​`colour`​`, expected one of ...` | Champ inconnu ou mal orthographié (la liste des champs admis suit) |
| `brasserie/rooms/brewery.json: upgrade_cost: expected 3 values (one per level), found 2` | Tableau par niveau incomplet |
| `brasserie/resources.json: resources[0].name_key: localization key `​`brasserie.resource.brew`​` is missing in `​`en`​`` | Texte anglais manquant (erreur) |
| `warning: ... is missing in `​`fr`​`` | Texte français manquant (avertissement : l'anglais est montré) |
| `brasserie/incidents/foam.json: -: invalid format: key must be a string at line 10 column 19` | JSON mal formé (ici une virgule en trop). Les erreurs « unknown incident » qui suivent viennent du fichier illisible : corrigez d'abord la première |
| `brasserie/items/apron.json: id: file name `​`apron`​` does not match the identifier `​`brewer_apron`​`` | Nom de fichier différent de l'identifiant |
| `brasserie/pack.json: depends_on[0]: pack `​`base`​` 0.1.0 is older than the required 9.0.0` | Version demandée trop haute |
| `brasserie/pack.json: depends_on[0]: required pack `​`base`​` is not loaded` | `base` n'est pas dans le dossier validé |
| `brasserie/pack.json: schema_version: schema_version 1 is not supported (expected 2)` | Mauvaise version de format |

Le champ `-` désigne le fichier entier. Avec une erreur, la commande finit avec le code 1.

**Ce que `validate` ne vérifie pas** : que les images et les sons existent (une image absente donne un rectangle uni dans le jeu), leur taille, que la licence est valide, que l'équilibrage a du sens.

Pour que votre éditeur propose les champs, associez les fichiers aux schémas de `schemas/` dans ses réglages (dans VS Code : `json.schemas`). N'ajoutez **pas** de ligne `"$schema"` dans un fichier : c'est un champ inconnu, donc une erreur.

## Installer un mod dans le jeu

Le jeu **n'a pas d'installateur de mods**. On copie le dossier du mod dans le dossier des packs du jeu. Il lit des dossiers, pas des archives `.zip`.

### Depuis les sources (développement)

Le jeu lit le dossier `packs/` du dépôt :

```bash
cp -r examples/mods/brasserie packs/
./tools/build.sh debug
godot --path godot
```

Retirez le dossier avant de lancer les tests du projet (`rm -r packs/brasserie`), qui attendent le seul pack `base`.

### Jeu exporté sur ordinateur (Linux, Windows)

Au premier lancement, le jeu copie ses packs dans son dossier utilisateur. Lancez-le une fois, fermez-le, puis copiez votre mod à côté de `base` :

| Système | Dossier des packs |
|---|---|
| Linux (essayé) | `~/.local/share/godot/app_userdata/OpenShelter/packs/` |
| Windows (non essayé) | `%APPDATA%\Godot\app_userdata\OpenShelter\packs\` |

```bash
cp -r brasserie ~/.local/share/godot/app_userdata/OpenShelter/packs/
```

**Une mise à jour du jeu qui change ses packs efface ce dossier, mod compris** (`godot/platform/pack_installer.gd` le remplace entièrement). Gardez l'original ailleurs et recopiez-le après chaque mise à jour.

Si le mod a une erreur, le jeu ne démarre pas la partie : il affiche la liste des erreurs. Retirez le dossier pour retrouver le jeu.

### Android

**On ne peut pas ajouter un mod à l'application installée.** Le dossier des packs est dans l'espace privé de l'application, et le jeu n'a ni bouton d'import ni lecture d'un autre emplacement. La seule voie est de construire son propre APK avec le mod placé dans `packs/` du dépôt (`tools/stage_packs.sh` copie tous les packs avant l'export ; voir [ARCHITECTURE § 8](ARCHITECTURE.md)). Cette voie n'a pas été essayée avec un mod, et un APK signé avec votre clé ne remplace pas une version installée signée avec une autre (il faut la désinstaller, ce qui efface la partie).

### Avant d'ajouter ou de retirer un mod : sauvegardez la partie

Copiez `saves/shelter.json` (dans le dossier utilisateur du jeu, à côté de `packs/`). Ajouter un mod à une partie en cours fonctionne. **Retirer un mod, ou changer sa `version`, rend illisibles les parties jouées avec** : le jeu les refuse, et une nouvelle partie finit par les remplacer.

## Tester l'équilibrage

`simulate` joue le moteur sans affichage. Sans joueur, rien n'est construit : il sert à vérifier qu'une partie démarre et que la ressource existe.

```bash
cargo run -p openshelter-cli -- simulate --packs build/modtest --hours 2 --seed 42
```

```
Packs: base, brasserie
Seed: 42
Game time: 7200 s
Events: 2
Stocks:
  base:cells: 1000.000
  base:food: 12.000
  base:power: 50.000
  base:water: 12.000
State hash: ef91295fd82d233d
```

Avec `--player continuous` (ou `sessions`), un joueur automatique construit, affecte, collecte. D'après son code, il construit aussi une salle de chaque type de production non vitale, donc votre salle, dès qu'il peut la payer.

```bash
cargo run --release -p openshelter-cli -- simulate --player continuous --days 3 --seed 42 --packs build/modtest > mod.csv
cargo run --release -p openshelter-cli -- simulate --player continuous --days 3 --seed 42 > base.csv
```

Chaque ligne est une heure de jeu (`hour,population,capacity,power,water,food,cells,...`), les lignes `#` sont des totaux. Limites : le tableau ne montre **pas** la ressource d'un mod, et un mod change le déroulement aléatoire, donc une seule graine ne prouve rien (sur un jour avec la graine 42, la population finale passe de 38 sans le mod à 19 avec). Comparez au moins dix graines.

Repères de `base` : la cuisine coûte 100 + 25 par module déjà construit, produit 9 unités par module en 320 s au niveau 1 ; les améliorations coûtent de quelques centaines à quelques milliers de piles.

## Conseils pour les images

| Image | Taille (celle de `base`) |
|---|---|
| Salle | 192 × 128 px par module (384 et 576 de large pour 2 et 3 modules) |
| Icônes (ressource, objet, lieu, caisse), ennemi, robot, animal, effet d'incident | 64 × 64 px |

- PNG, chemins relatifs au dossier du pack.
- Salle : le sol est à y = 114, les résidents sont dessinés devant ; le nom de la salle couvre y = 13 à 35, gardez cette bande calme.
- **Une image par niveau et par largeur.** Les niveaux doivent se distinguer d'un coup d'oeil (couleur des murs, éclairage, équipement) : c'est ce que montre l'aperçu d'amélioration.
- **Vu de loin**, seules les grandes formes se lisent : un gros objet reconnaissable par salle (ici la cuve en cuivre), du contraste, pas de détail fin.
- Palette : aucune n'est imposée. Les dessins de `base` sont désaturés et chauds ; des couleurs très vives jureront.
- Licence : uniquement des images que vous avez faites, ou sous licence libre avec attribution (voir [Licence](#licence-et-partage)).

Les sons d'incident (`sound`, `.ogg` ou `.wav`) sont lus aussi.

## Traductions

Un fichier par langue dans `localization/`, nommé par son code (`fr.json`, `en.json`) : un objet `clé → texte`. `en` doit contenir toutes les clés. Une clé ne peut être définie que par un seul pack dans une langue. Les marqueurs comme `{target}` ou `{resident}` se gardent tels quels.

## Faire une variante de base

Pour un « hiver rude » (manger plus, être attaqué plus souvent), aucun mod additionnel ne suffit. On copie `base` et on change ses valeurs :

```bash
mkdir -p build/hiver
cp -r packs/base build/hiver/
```

Modifiez dans `build/hiver/base/pack.json`, par exemple `rules.food_per_resident_per_hour` (3 → 5) et `rules.raid_chance` (0.1 → 0.25), puis validez `build/hiver`. Pour jouer, votre dossier remplace `packs/base` (depuis les sources) ou le `packs/base` du dossier utilisateur (jeu exporté, effacé à la mise à jour suivante).

Gardez l'identifiant `base` (les autres mods et le jeu citent `base:...`) et **la même `version`** si vos parties existantes doivent se charger. Une variante diffusée reste sous CC BY-SA 4.0, avec l'attribution d'origine.

## Dépannage et questions fréquentes

**Mon contenu n'apparaît pas.** L'entrée est-elle dans `files` du manifeste ? Le fichier finit-il par `.json` ? Avez-vous lancé `validate` sur le dossier que le jeu lit vraiment ?

**Des rectangles unis à la place des images.** Le chemin est faux (majuscules comprises) ou le fichier manque. `validate` ne le voit pas.

**Le jeu affiche des erreurs au démarrage.** Ce sont celles de `validate`. Un sous-dossier sans `pack.json` dans `packs/` (par exemple `__MACOSX` après une décompression) en est une.

**« Un pack de contenu de la sauvegarde a une autre version. »** Vous avez changé la `version` d'un pack utilisé par la partie. Remettez l'ancienne, ou commencez une partie. Ne changez le numéro que si vous acceptez cela (il n'y a pas de migration de pack, `QUESTIONS.md` Q-017).

**Ma recette n'est pas dans l'atelier.** Vérifiez le genre (`weapon`, `outfit`, `theme`), la rareté (un atelier de niveau 1 ne fait que le commun) et `requires_plan`.

**Mon incident n'arrive jamais.** Il doit être dans la table d'une de vos salles, la salle doit être occupée, et `min_population` atteint. Avec `spawn` : voir le défaut connu ci-dessus.

**Deux mods ensemble ?** Oui, s'ils n'ont pas de clé de traduction identique. Préfixez tout.

## Licence et partage

- Indiquez un identifiant SPDX dans `license` et joignez le texte ou un lien (fichier `LICENSE`). Conseil : **CC0-1.0** (le plus simple à réutiliser), **CC-BY-4.0**, ou **CC-BY-SA-4.0** comme `base`. Si vous reprenez des fichiers de `base`, textes ou images, vous devez publier sous CC BY-SA 4.0 et créditer le projet.
- N'incluez rien d'un autre jeu, film ou livre : ni noms, ni images, ni sons, ni textes. Évitez les polices et images dont vous ne connaissez pas la licence.
- Ce paragraphe n'est pas un avis juridique.

Pour partager, publiez le dossier (dépôt git) ou une archive qui contient le dossier du pack lui-même :

```bash
cd examples/mods && zip -r brasserie.zip brasserie
```

Le joueur la **décompresse** dans son dossier des packs (le jeu ne lit pas le zip). Annoncez la version du jeu et de `base` visée. Il n'y a pas de catalogue de mods officiel.

## Référence des fichiers

« Obligatoires » : les champs sans valeur par défaut. Le détail, les valeurs par défaut et les règles de validation sont dans la section liée. Un dossier contient un fichier par élément, nommé `<id>.json`.

| Fichier (entrée de `files`) | À quoi il sert | Champs obligatoires | Champs facultatifs | Format | Schéma |
|---|---|---|---|---|---|
| `pack.json` | Manifeste ; `rules` : règles globales | `schema_version`, `id`, `version`, `name_key`, `description_key`, `license`, `files` | `authors`, `depends_on`, `rules` | [§ 2](DATA_FORMAT.md#2-packjson--manifeste) | [`pack`](../schemas/pack.schema.json) |
| `resources.json` (`resources`) | Ressources et groupes de la barre du haut | `resources` | `hud_groups` | [§ 3](DATA_FORMAT.md#3-resourcesjson) | [`resources`](../schemas/resources.schema.json) |
| `aptitudes.json` (`aptitudes`) | Aptitudes (fourni par `base` seul) | `aptitudes`, `base_min`, `base_max`, `bonus_max` | - | [§ 4](DATA_FORMAT.md#4-aptitudesjson) | [`aptitudes`](../schemas/aptitudes.schema.json) |
| `rooms/` (`rooms`) | Salles | `id`, `name_key`, `description_key`, `category`, `residents_per_module`, `sprites` | `aptitude`, `build_cost_base`, `build_cost_step`, `crafting`, `destructible`, `door`, `inventory_bonus`, `max_count`, `mergeable`, `population_bonus`, `power_per_hour`, `production`, `quest_office`, `random_incidents`, `recruitment`, `rush_incidents`, `salon`, `storage_bonus`, `training`, `unlock_population`, `upgrade_cost`, `work_gesture` | [§ 5](DATA_FORMAT.md#5-roomsidjson) | [`room`](../schemas/room.schema.json) |
| `incidents/` (`incidents`) | Incidents et pillards | `id`, `name_key`, `kind`, `health`, `damage_per_second`, `resolve_aptitude` | `blocks_production`, `effect`, `min_population`, `move_after_seconds`, `sound`, `spawn`, `spread_after_seconds`, `steal_per_second`, `steal_resource`, `xp_reward` | [§ 6](DATA_FORMAT.md#6-incidentsidjson) | [`incident`](../schemas/incident.schema.json) |
| `names.json` (`names`) | Prénoms, noms, noms d'abri | `first_names`, `last_names` | `shelter_names` | [§ 7](DATA_FORMAT.md#7-namesjson) | [`names`](../schemas/names.schema.json) |
| `localization/` (`localization`) | Textes, un fichier par langue | (clé → texte) | - | [§ 8](DATA_FORMAT.md#8-localizationlanguejson) | [`localization`](../schemas/localization.schema.json) |
| `rarities.json` (`rarities`) | Raretés (fourni par `base` seul) | `default`, `rarities` | - | [§ 12.1](DATA_FORMAT.md#121-raritiesjson) | [`rarities`](../schemas/rarities.schema.json) |
| `items/` (`items`) | Armes, tenues, débris, animaux | `id`, `name_key`, `description_key`, `kind`, `rarity`, `icon` | `outfit`, `pet`, `scrap_value`, `weapon` | [§ 13.1](DATA_FORMAT.md#131-itemsidjson) | [`item`](../schemas/item.schema.json) |
| `recipes/` (`recipes`) | Recettes d'atelier | `id`, `kind`, `result`, `base_seconds` | `cost`, `ingredients`, `requires_plan` | [§ 13.2](DATA_FORMAT.md#132-recipesidjson) | [`recipe`](../schemas/recipe.schema.json) |
| `themes/` (`themes`) | Habillages de salles | `id`, `name_key`, `rarity`, `rooms` | - | [§ 13.3](DATA_FORMAT.md#133-themesidjson) | [`theme`](../schemas/theme.schema.json) |
| `enemies/` (`enemies`) | Ennemis | `id`, `name_key`, `health`, `damage`, `attack_interval_seconds`, `sprite` | `loot`, `xp_reward` | [§ 14.1](DATA_FORMAT.md#141-enemiesidjson) | [`enemy`](../schemas/enemy.schema.json) |
| `loot_tables/` (`loot_tables`) | Tables de butin | `id`, `rolls`, `entries` | - | [§ 14.2](DATA_FORMAT.md#142-loot_tablesidjson) | [`loot_table`](../schemas/loot_table.schema.json) |
| `exploration.json` (`exploration`) | Exploration (fourni par `base` seul) | `round_seconds`, `combat_aptitude`, `combat_max_seconds`, `rad_per_round`, `rad_aptitude`, `rad_aptitude_weight`, `find_aptitude`, `find_aptitude_weight`, `cells`, `cells_aptitude`, `cells_aptitude_weight`, `encounter_weights`, `find_tables`, `enemies` | `events` | [§ 14.3](DATA_FORMAT.md#143-explorationjson) | [`exploration`](../schemas/exploration.schema.json) |
| `journal.json` (`journal`) | Journal (fourni par `base` seul) | `entries` | - | [§ 14.4](DATA_FORMAT.md#144-journaljson) | [`journal`](../schemas/journal.schema.json) |
| `locations/` (`locations`) | Lieux de la carte | `id`, `name_key`, `map`, `travel_seconds`, `icon` | - | [§ 14.5](DATA_FORMAT.md#145-locationsidjson-et-questsidjson) | [`location`](../schemas/location.schema.json) |
| `quests/` (`quests`) | Quêtes | `id`, `name_key`, `description_key`, `location`, `team_size`, `rooms` | `daily`, `recommended_level`, `repeat_after_hours`, `requires`, `rewards`, `weekly` | [§ 14.5](DATA_FORMAT.md#145-locationsidjson-et-questsidjson) | [`quest`](../schemas/quest.schema.json) |
| `robots/` (`robots`) | Robots de service | `id`, `name_key`, `rarity`, `health`, `collect_interval_seconds`, `combat_dps`, `repair_cost`, `sprite` | `explore` | [§ 15.2](DATA_FORMAT.md#152-robotsidjson) | [`robot`](../schemas/robot.schema.json) |
| `crates/` (`crates`) | Caisses | `id`, `name_key`, `icon`, `cards`, `table` | `guaranteed` | [§ 15.3](DATA_FORMAT.md#153-cratesidjson) | [`crate`](../schemas/crate.schema.json) |
| `objectives/` (`objectives`) | Objectifs du jour et succès | `id`, `kind`, `text_key`, `stat` | `min_population`, `reward`, `season`, `target`, `target_range`, `target_step`, `weight` | [§ 15.4](DATA_FORMAT.md#154-objectivesidjson) | [`objective`](../schemas/objective.schema.json) |
| `modes.json` (`modes`) | Modes de jeu (fourni par `base` seul) | `default`, `modes` | - | [§ 15.5](DATA_FORMAT.md#155-modesjson) | [`modes`](../schemas/modes.schema.json) |
| `seasons/` (`seasons`) | Saisons | `id`, `name_key`, `start`, `end` | `decor`, `gift`, `themes`, `visitor_reward` | [§ 15.6](DATA_FORMAT.md#156-seasonsidjson) | [`season`](../schemas/season.schema.json) |
| `residents/` (`residents`) | Résidents légendaires | `id`, `first_name`, `last_name`, `sex`, `description_key`, `aptitudes` | - | [§ 16.4](DATA_FORMAT.md#164-résidents-légendaires) | [`resident`](../schemas/resident.schema.json) |
| `appearance.json` (`appearance`) | Coiffures et couleurs (le dernier l'emporte) | `hair_styles`, `hair_colors`, `outfit_colors` | - | [§ 17](DATA_FORMAT.md#17-apparence-des-résidents-r26) | [`appearance`](../schemas/appearance.schema.json) |
