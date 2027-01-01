class_name PetFormat
extends RefCounted
## Texts and pictures of the animals (docs/ROADMAP.md T5.17). The value of a bonus is the one of
## the item (snapshot), else the range of its definition; nothing is computed by the display.

## Basis points in one percent.
const BP_PER_PERCENT: float = 100.0


## `true` if the packs have animals.
static func enabled(content: Content) -> bool:
	var items: Array = content.definitions.get("items", [])
	return items.any(func(def: Dictionary) -> bool: return def.get("kind", "") == "pet")


## Bonus of the animal type `def`, for an animal of value `bonus` (basis points; `null`: the
## range of the type).
static func effect(def: Dictionary, bonus: Variant = null) -> String:
	var pet: Dictionary = def.get("pet", {})
	var value: String = ""
	if bonus is int:
		var points: int = bonus
		value = _percent(points)
	else:
		var low: int = pet.get("min", 0)
		var high: int = pet.get("max", 0)
		value = "%s–%s" % [_percent(low), _percent(high)]
	var key: String = "ui.pet.bonus." + str(pet.get("bonus", ""))
	return TranslationServer.translate(key) % value


## Sprite of the animal of `resident`, or `null` if it has none.
static func sprite_of(game: Main, resident: Dictionary) -> Texture2D:
	var id: Variant = resident.get("pet")
	if not id is int:
		return null
	var entry: Dictionary = game.store.items.get(id, {})
	var def: Dictionary = game.content.equipment.item(str(entry.get("def", "")))
	var pack: String = def.get("pack", "")
	return game.content.texture(pack, Content.asset_path(def, "sprite"))


static func _percent(points: int) -> String:
	var decimals: int = 0 if points % int(BP_PER_PERCENT) == 0 else 1
	return NumberFormat.decimal(points / BP_PER_PERCENT, decimals)
