# Modding guide

This guide is for someone who wants to add content to OpenShelter without touching the game's code. You only write JSON files and PNG images.

This is the English translation. **The reference version is the French one, [`MODDING.md`](MODDING.md)**; if they differ, the French text wins. The exact specification of every field is in [`DATA_FORMAT.md`](DATA_FORMAT.md) (in French; the field names and examples are readable as they are): this guide links to it instead of copying it.

Contents: [What a pack is](#what-a-pack-is) · [What you can and cannot mod](#what-you-can-and-cannot-mod) · [Tutorial](#tutorial-the-brewery-pack) · [Validating](#validating-and-reading-errors) · [Installing](#installing-a-mod-in-the-game) · [Balance](#testing-balance) · [Art](#art-guidelines) · [Localisation](#localisation) · [Troubleshooting](#troubleshooting-and-faq) · [Licence and sharing](#licence-and-sharing) · [File reference](#file-reference)

## What a pack is

A **pack** is a folder with a `pack.json` file (the manifest) and content. The game has no hard-coded content: rooms, resources, items and quests all come from the `base` pack (`packs/base/`). A mod is one more pack, placed **next to** `base`:

```
packs/
├── base/              the game
└── brasserie/         your mod
    ├── pack.json      manifest (required)
    ├── resources.json
    ├── rooms/         one file per room
    ├── localization/  fr.json, en.json
    └── assets/        your images
```

The exact folders are the ones `files` names in `pack.json`. A folder or file named in `files` must exist; a file that is present but not named is ignored.

**Stacking.** Every sub-folder of the packs folder is loaded; there is no list of mods to enable and no order to choose. `depends_on` says which packs yours needs, with a minimum version; a pack is loaded after the ones it depends on, ties broken by identifier.

**Identifiers.** Every piece of content has a complete identifier `pack:thing`, such as `base:kitchen` or `brasserie:brewery`. In your files, **an identifier without a prefix means your own pack**. To name content of `base`, always write `base:...`: `"aptitude": "base:dexterity"`, `"base:cells"`, `"base:rats"`. A pack identifier has 3 to 32 characters (`a` to `z`, digits, `_`, starting with a letter). A file of a content folder is named after its identifier: `rooms/brewery.json` holds `"id": "brewery"`.

**Versions.** `version` looks like `1.0.0`. Note that a saved game remembers the exact version of every pack (see [Troubleshooting](#troubleshooting-and-faq)).

## What you can and cannot mod

| You want to… | Possible? | How, or why not |
|---|---|---|
| Add a room, a resource, a top bar group | Yes | Buildable and shown as soon as the pack loads |
| Add an incident to **your** rooms | Yes | `random_incidents`, `rush_incidents` of your rooms |
| Add raiders (`kind: invader`) | Yes | They join the game's raid draw |
| Add weapons and outfits | Yes | Crafted by your recipes in the `base` workshops; items can also drop from `base` tables that draw "an item of such rarity" |
| Add quests, places, objectives, achievements, seasons, legendary residents, room themes | Yes | They join what exists. A theme can dress `base` rooms |
| Add pets, robots, crates | Yes | Pets drop from the `base` pet crates; a mod's robots and crates are only obtained through **its** quests, objectives, seasons or tables |
| Add first and last names | Yes | `names.json` is appended to the lists |
| Change residents' hairstyles and colours | Yes | `appearance.json`: the last loaded pack replaces the whole file (example [`examples/mods/dusk_colors/`](../examples/mods/dusk_colors/)) |
| **Change** a `base` room, item, text… | **No** | Redefining an identifier is an error (`is defined twice`); so is redefining a translation key |
| Change the rules (`rules`: consumption, costs, chances) | **No** from a mod | Only one pack may define `rules`, and `base` does. See [Making a variant of base](#making-a-variant-of-base) |
| Change exploration, journal, rarities, game modes, the shelter entrance, the quest office | **No** from a mod | There is one of each, provided by `base` |
| Add an incident, loot or enemy **to** a `base` room, table or to exploration | **No** | `base` tables cannot be extended |
| Add an aptitude or a rarity | **No** | The `base` legendary residents must give every aptitude; there is a single rarity file |
| Write a new rule (a room that consumes water to produce, a special effect) | **No** | No scripting: only the engine's mechanics exist. A room only consumes power |
| Choose an incident's animation, a room's lamp colour, where the beds are | **No** | Lists inside the game. A mod room incident shows smoke, mod raiders show a fight; a room takes the colour of its category; a mod dormitory has no known beds |
| Change how a resident's clothes are drawn with an outfit | **No** | The `outfit.sprite` field is not used by the current display |
| Translate the interface into a language other than fr and en | **No** | A mod's texts can exist in other languages, but the game only offers French and English |
| Enable, disable or install a mod from inside the game | **No** | There is no mod manager |

A known defect of `base`, not to be mistaken for a bug in your mod: an incident with `spawn` only appears if `rules.infestation` exists, and `base`'s `pack.json` does not have it (`QUESTIONS.md` Q-370), so a `spawn` incident in a mod never appears today.

## Tutorial: the brewery pack

In about a quarter of an hour we build [`examples/mods/brasserie/`](../examples/mods/brasserie/): a production room with three levels, its resource in a new top bar group, a work gesture, an incident, an outfit and its recipe, a place, a quest and a daily objective.

You need the game repository and Rust (installed through `rustup`; the right version is picked automatically). All commands are run from the repository root, in a Linux or macOS terminal (on Windows: Git Bash; not tried).

### Step 0: a work folder

```bash
mkdir -p build/modtest
cp -r packs/base build/modtest/
mkdir build/modtest/brasserie
```

`build/` is ignored by git. We work on a copy so nothing breaks.

### Step 1: the manifest and the texts

`build/modtest/brasserie/pack.json`:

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

The game never hard-codes a text: every name is a **key**, translated in `localization/`. Keys are shared by all packs, so prefix them with your identifier. Write both files in full right away.

`localization/fr.json`:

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

`localization/en.json` (required: it is the fallback language):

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

Check:

```bash
cargo run -p openshelter-cli -- validate build/modtest
```

```
2 pack(s) valid: base, brasserie
```

Run this again after every step. At every step, add to `files` in the manifest the entry of the content you created.

### Step 2: the resource and its group

Add `"resources": "resources.json"` to `files`, then create `resources.json`:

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

`hud_groups` creates one more frame in the top bar; `order` places it between the supplies (30) and the materials (40) of `base`.

### Step 3: the room, its gesture and its incident

Add `"rooms": "rooms/"` and `"incidents": "incidents/"` to `files`.

`rooms/brewery.json`:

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

- Arrays of three values are levels 1, 2 and 3.
- `work_gesture` picks what residents are seen doing (here stirring a vat) from the list in [DATA_FORMAT § 5](DATA_FORMAT.md#5-roomsidjson).
- `sprites`: three levels, and three widths (1, 2 or 3 modules) because the room can merge.
- `foam` is our incident; `base:rats` and `base:fire` are the game's.

`incidents/foam.json`:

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

### Step 4: the images

To start without drawing, the repository generates placeholder images (labelled rectangles) for everything your pack names:

```bash
python3 tools/make_placeholders.py build/modtest/brasserie
```

Do it after step 7, or run it again at the end. **This command overwrites the existing images** of the pack. The example pack has its own drawings, written by `examples/mods/brasserie/make_art.py`: copy its `assets/` folder if you want the same result.

```bash
cp -r examples/mods/brasserie/assets build/modtest/brasserie/
```

### Step 5: the outfit and its recipe

Add `"items": "items/"` and `"recipes": "recipes/"` to `files`.

`items/brewer_apron.json`:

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

`recipes/brewer_apron.json` (ale is finally good for something):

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

The recipe shows up in the `base` sewing workshop (unlocked at 38 residents). `base:fabric_roll` is a junk item of the game.

### Step 6: a place, a quest, an objective

Add `"locations": "locations/"`, `"quests": "quests/"` and `"objectives": "objectives/"` to `files`.

`locations/malt_house.json` (`map`: position from 0 to 100 on the map; keep away from the `base` places):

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

`quests/cellar_run.json` (the apron is also a reward, to see it sooner):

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

`objectives/daily_collect_brew.json` (`{target}` in the text is replaced by the drawn number):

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

### Step 7: the result

The complete manifest:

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

Then [install the mod](#installing-a-mod-in-the-game) and build the brewery: it is available from the start (`unlock_population: 0`).

## Validating and reading errors

`validate` takes the folder **that contains the packs** (not the mod's folder) and lists every problem at once. Each line reads `file: field: problem`. Real examples obtained by breaking the brewery pack:

| Message | Cause |
|---|---|
| `brasserie/recipes/brewer_apron.json: cost.cells: unknown resource `​`brasserie:cells`​`` | Forgotten prefix: write `base:cells` |
| `brasserie/rooms/brewery.json: -: invalid format: unknown field `​`colour`​`, expected one of ...` | Unknown or misspelt field (the accepted fields follow) |
| `brasserie/rooms/brewery.json: upgrade_cost: expected 3 values (one per level), found 2` | Incomplete per-level array |
| `brasserie/resources.json: resources[0].name_key: localization key `​`brasserie.resource.brew`​` is missing in `​`en`​`` | Missing English text (error) |
| `warning: ... is missing in `​`fr`​`` | Missing French text (warning: English is shown) |
| `brasserie/incidents/foam.json: -: invalid format: key must be a string at line 10 column 19` | Malformed JSON (here an extra comma). The "unknown incident" errors that follow come from the unreadable file: fix the first one first |
| `brasserie/items/apron.json: id: file name `​`apron`​` does not match the identifier `​`brewer_apron`​`` | File name differs from the identifier |
| `brasserie/pack.json: depends_on[0]: pack `​`base`​` 0.1.0 is older than the required 9.0.0` | Required version too high |
| `brasserie/pack.json: depends_on[0]: required pack `​`base`​` is not loaded` | `base` is not in the validated folder |
| `brasserie/pack.json: schema_version: schema_version 1 is not supported (expected 2)` | Wrong format version |

The field `-` means the whole file. With an error, the command exits with code 1.

**What `validate` does not check**: that images and sounds exist (a missing image gives a plain rectangle in game), their size, that the licence is valid, that the balance makes sense.

To have your editor suggest fields, associate your files with the schemas of `schemas/` in its settings (in VS Code: `json.schemas`). Do **not** add a `"$schema"` line to a file: it is an unknown field, hence an error.

## Installing a mod in the game

The game has **no mod installer**. You copy the mod folder into the game's packs folder. It reads folders, not `.zip` archives.

### From the sources (development)

The game reads the `packs/` folder of the repository:

```bash
cp -r examples/mods/brasserie packs/
./tools/build.sh debug
godot --path godot
```

Remove the folder before running the project's tests (`rm -r packs/brasserie`): they expect the `base` pack alone.

### Exported desktop game (Linux, Windows)

At first start the game copies its packs into its user folder. Start it once, close it, then copy your mod next to `base`:

| System | Packs folder |
|---|---|
| Linux (tried) | `~/.local/share/godot/app_userdata/OpenShelter/packs/` |
| Windows (not tried) | `%APPDATA%\Godot\app_userdata\OpenShelter\packs\` |

```bash
cp -r brasserie ~/.local/share/godot/app_userdata/OpenShelter/packs/
```

**A game update that changes its packs erases this folder, mod included** (`godot/platform/pack_installer.gd` replaces it entirely). Keep the original elsewhere and copy it back after each update.

If the mod has an error, the game does not start playing: it shows the list of errors. Remove the folder to get the game back.

### Android

**You cannot add a mod to the installed app.** The packs folder is in the app's private storage, and the game has no import button and reads no other location. The only way is to build your own APK with the mod placed in the repository's `packs/` (`tools/stage_packs.sh` copies every pack before the export; see [ARCHITECTURE § 8](ARCHITECTURE.md)). This has not been tried with a mod, and an APK signed with your key does not replace an installed version signed with another one (you must uninstall it, which erases the game).

### Before adding or removing a mod: back up your game

Copy `saves/shelter.json` (in the game's user folder, next to `packs/`). Adding a mod to a running game works. **Removing a mod, or changing its `version`, makes the games played with it unreadable**: the game refuses them, and a new game eventually replaces them.

## Testing balance

`simulate` runs the engine without display. With no player nothing gets built: it checks that a game starts and that the resource exists.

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

With `--player continuous` (or `sessions`), an automatic player builds, assigns and collects. According to its code it also builds one room of each non-vital production type, so yours, as soon as it can pay for it.

```bash
cargo run --release -p openshelter-cli -- simulate --player continuous --days 3 --seed 42 --packs build/modtest > mod.csv
cargo run --release -p openshelter-cli -- simulate --player continuous --days 3 --seed 42 > base.csv
```

Each line is one game hour (`hour,population,capacity,power,water,food,cells,...`), `#` lines are totals. Limits: the table does **not** show a mod's resource, and a mod changes the random course of the game, so a single seed proves nothing (over one day with seed 42, the final population goes from 38 without the mod to 19 with it). Compare at least ten seeds.

Reference points from `base`: the kitchen costs 100 + 25 per module already built and produces 9 units per module in 320 s at level 1; upgrades cost from a few hundred to a few thousand cells.

## Art guidelines

| Image | Size (as in `base`) |
|---|---|
| Room | 192 × 128 px per module (384 and 576 wide for 2 and 3 modules) |
| Icons (resource, item, place, crate), enemy, robot, pet, incident effect | 64 × 64 px |

- PNG, paths relative to the pack folder.
- Room: the floor is at y = 114, residents are drawn in front; the room name covers y = 13 to 35, keep that strip calm.
- **One image per level and per width.** Levels must be told apart at a glance (wall colour, lighting, equipment): that is what the upgrade preview shows.
- **From afar** only large shapes read: one big recognisable object per room (here the copper kettle), contrast, no fine detail.
- Palette: none is enforced. The `base` drawings are muted and warm; very bright colours will clash.
- Licence: only images you made, or under a free licence with attribution (see [Licence](#licence-and-sharing)).

Incident sounds (`sound`, `.ogg` or `.wav`) are read too.

## Localisation

One file per language in `localization/`, named by its code (`fr.json`, `en.json`): an object `key → text`. `en` must contain every key. A key may be defined by only one pack in a given language. Keep markers such as `{target}` or `{resident}` unchanged.

## Making a variant of base

For a "hard winter" (eat more, be raided more often), no add-on mod is enough. Copy `base` and change its values:

```bash
mkdir -p build/hiver
cp -r packs/base build/hiver/
```

In `build/hiver/base/pack.json` change for instance `rules.food_per_resident_per_hour` (3 to 5) and `rules.raid_chance` (0.1 to 0.25), then validate `build/hiver`. To play, your folder replaces `packs/base` (from the sources) or the `packs/base` of the user folder (exported game, erased at the next update).

Keep the identifier `base` (other mods and the game name `base:...`) and **the same `version`** if your existing games must load. A variant you distribute stays under CC BY-SA 4.0, with the original attribution.

## Troubleshooting and FAQ

**My content does not show up.** Is the entry in `files` of the manifest? Does the file end in `.json`? Did you run `validate` on the folder the game really reads?

**Plain rectangles instead of images.** The path is wrong (case included) or the file is missing. `validate` does not see it.

**The game shows errors at start.** They are those of `validate`. A sub-folder of `packs/` without a `pack.json` (for instance `__MACOSX` after unzipping) is one.

**"A content pack of the save has another version."** You changed the `version` of a pack the game uses. Restore the old one, or start a new game. Only change the number if you accept this (there is no pack migration, `QUESTIONS.md` Q-017).

**My recipe is not in the workshop.** Check the kind (`weapon`, `outfit`, `theme`), the rarity (a level 1 workshop only makes common) and `requires_plan`.

**My incident never happens.** It must be in the table of one of your rooms, the room must be occupied and `min_population` reached. With `spawn`: see the known defect above.

**Two mods together?** Yes, if they share no translation key. Prefix everything.

## Licence and sharing

- Put an SPDX identifier in `license` and ship the text or a link (`LICENSE` file). Advice: **CC0-1.0** (the easiest to reuse), **CC-BY-4.0**, or **CC-BY-SA-4.0** like `base`. If you reuse files of `base`, texts or images, you must publish under CC BY-SA 4.0 and credit the project.
- Include nothing from another game, film or book: no names, images, sounds or texts. Avoid fonts and images whose licence you do not know.
- This paragraph is not legal advice.

To share, publish the folder (a git repository) or an archive holding the pack folder itself:

```bash
cd examples/mods && zip -r brasserie.zip brasserie
```

The player **unzips** it into their packs folder (the game does not read zips). Say which versions of the game and of `base` you target. There is no official mod catalogue.

## File reference

"Required": fields without a default. Details, defaults and validation rules are in the linked section. A folder holds one file per element, named `<id>.json`.

| File (`files` entry) | Purpose | Required fields | Optional fields | Format | Schema |
|---|---|---|---|---|---|
| `pack.json` | Manifest; `rules`: global rules | `schema_version`, `id`, `version`, `name_key`, `description_key`, `license`, `files` | `authors`, `depends_on`, `rules` | [§ 2](DATA_FORMAT.md#2-packjson--manifeste) | [`pack`](../schemas/pack.schema.json) |
| `resources.json` (`resources`) | Resources and top bar groups | `resources` | `hud_groups` | [§ 3](DATA_FORMAT.md#3-resourcesjson) | [`resources`](../schemas/resources.schema.json) |
| `aptitudes.json` (`aptitudes`) | Aptitudes (`base` only) | `aptitudes`, `base_min`, `base_max`, `bonus_max` | - | [§ 4](DATA_FORMAT.md#4-aptitudesjson) | [`aptitudes`](../schemas/aptitudes.schema.json) |
| `rooms/` (`rooms`) | Rooms | `id`, `name_key`, `description_key`, `category`, `residents_per_module`, `sprites` | `aptitude`, `build_cost_base`, `build_cost_step`, `crafting`, `destructible`, `door`, `inventory_bonus`, `max_count`, `mergeable`, `population_bonus`, `power_per_hour`, `production`, `quest_office`, `random_incidents`, `recruitment`, `rush_incidents`, `salon`, `storage_bonus`, `training`, `unlock_population`, `upgrade_cost`, `work_gesture` | [§ 5](DATA_FORMAT.md#5-roomsidjson) | [`room`](../schemas/room.schema.json) |
| `incidents/` (`incidents`) | Incidents and raiders | `id`, `name_key`, `kind`, `health`, `damage_per_second`, `resolve_aptitude` | `blocks_production`, `effect`, `min_population`, `move_after_seconds`, `sound`, `spawn`, `spread_after_seconds`, `steal_per_second`, `steal_resource`, `xp_reward` | [§ 6](DATA_FORMAT.md#6-incidentsidjson) | [`incident`](../schemas/incident.schema.json) |
| `names.json` (`names`) | First, last and shelter names | `first_names`, `last_names` | `shelter_names` | [§ 7](DATA_FORMAT.md#7-namesjson) | [`names`](../schemas/names.schema.json) |
| `localization/` (`localization`) | Texts, one file per language | (key → text) | - | [§ 8](DATA_FORMAT.md#8-localizationlanguejson) | [`localization`](../schemas/localization.schema.json) |
| `rarities.json` (`rarities`) | Rarities (`base` only) | `default`, `rarities` | - | [§ 12.1](DATA_FORMAT.md#121-raritiesjson) | [`rarities`](../schemas/rarities.schema.json) |
| `items/` (`items`) | Weapons, outfits, junk, pets | `id`, `name_key`, `description_key`, `kind`, `rarity`, `icon` | `outfit`, `pet`, `scrap_value`, `weapon` | [§ 13.1](DATA_FORMAT.md#131-itemsidjson) | [`item`](../schemas/item.schema.json) |
| `recipes/` (`recipes`) | Workshop recipes | `id`, `kind`, `result`, `base_seconds` | `cost`, `ingredients`, `requires_plan` | [§ 13.2](DATA_FORMAT.md#132-recipesidjson) | [`recipe`](../schemas/recipe.schema.json) |
| `themes/` (`themes`) | Room looks | `id`, `name_key`, `rarity`, `rooms` | - | [§ 13.3](DATA_FORMAT.md#133-themesidjson) | [`theme`](../schemas/theme.schema.json) |
| `enemies/` (`enemies`) | Enemies | `id`, `name_key`, `health`, `damage`, `attack_interval_seconds`, `sprite` | `loot`, `xp_reward` | [§ 14.1](DATA_FORMAT.md#141-enemiesidjson) | [`enemy`](../schemas/enemy.schema.json) |
| `loot_tables/` (`loot_tables`) | Loot tables | `id`, `rolls`, `entries` | - | [§ 14.2](DATA_FORMAT.md#142-loot_tablesidjson) | [`loot_table`](../schemas/loot_table.schema.json) |
| `exploration.json` (`exploration`) | Exploration (`base` only) | `round_seconds`, `combat_aptitude`, `combat_max_seconds`, `rad_per_round`, `rad_aptitude`, `rad_aptitude_weight`, `find_aptitude`, `find_aptitude_weight`, `cells`, `cells_aptitude`, `cells_aptitude_weight`, `encounter_weights`, `find_tables`, `enemies` | `events` | [§ 14.3](DATA_FORMAT.md#143-explorationjson) | [`exploration`](../schemas/exploration.schema.json) |
| `journal.json` (`journal`) | Journal (`base` only) | `entries` | - | [§ 14.4](DATA_FORMAT.md#144-journaljson) | [`journal`](../schemas/journal.schema.json) |
| `locations/` (`locations`) | Map locations | `id`, `name_key`, `map`, `travel_seconds`, `icon` | - | [§ 14.5](DATA_FORMAT.md#145-locationsidjson-et-questsidjson) | [`location`](../schemas/location.schema.json) |
| `quests/` (`quests`) | Quests | `id`, `name_key`, `description_key`, `location`, `team_size`, `rooms` | `daily`, `recommended_level`, `repeat_after_hours`, `requires`, `rewards`, `weekly` | [§ 14.5](DATA_FORMAT.md#145-locationsidjson-et-questsidjson) | [`quest`](../schemas/quest.schema.json) |
| `robots/` (`robots`) | Service robots | `id`, `name_key`, `rarity`, `health`, `collect_interval_seconds`, `combat_dps`, `repair_cost`, `sprite` | `explore` | [§ 15.2](DATA_FORMAT.md#152-robotsidjson) | [`robot`](../schemas/robot.schema.json) |
| `crates/` (`crates`) | Crates | `id`, `name_key`, `icon`, `cards`, `table` | `guaranteed` | [§ 15.3](DATA_FORMAT.md#153-cratesidjson) | [`crate`](../schemas/crate.schema.json) |
| `objectives/` (`objectives`) | Daily objectives and achievements | `id`, `kind`, `text_key`, `stat` | `min_population`, `reward`, `season`, `target`, `target_range`, `target_step`, `weight` | [§ 15.4](DATA_FORMAT.md#154-objectivesidjson) | [`objective`](../schemas/objective.schema.json) |
| `modes.json` (`modes`) | Game modes (`base` only) | `default`, `modes` | - | [§ 15.5](DATA_FORMAT.md#155-modesjson) | [`modes`](../schemas/modes.schema.json) |
| `seasons/` (`seasons`) | Seasons | `id`, `name_key`, `start`, `end` | `decor`, `gift`, `themes`, `visitor_reward` | [§ 15.6](DATA_FORMAT.md#156-seasonsidjson) | [`season`](../schemas/season.schema.json) |
| `residents/` (`residents`) | Legendary residents | `id`, `first_name`, `last_name`, `sex`, `description_key`, `aptitudes` | - | [§ 16.4](DATA_FORMAT.md#164-résidents-légendaires) | [`resident`](../schemas/resident.schema.json) |
| `appearance.json` (`appearance`) | Hairstyles and colours (last one wins) | `hair_styles`, `hair_colors`, `outfit_colors` | - | [§ 17](DATA_FORMAT.md#17-apparence-des-résidents-r26) | [`appearance`](../schemas/appearance.schema.json) |
