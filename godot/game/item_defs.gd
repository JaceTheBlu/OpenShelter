class_name ItemDefs
extends RefCounted
## Definitions of the equipment (docs/ROADMAP.md T3.11 and T3.12): items, recipes, room themes
## and the rarities in order. Read from `Content.equipment`. Contains no game rule.

var _definitions: Dictionary
var _indexes: Dictionary


## `indexes` maps `items`, `recipes` and `themes` to their definitions by identifier.
func _init(definitions: Dictionary, indexes: Dictionary) -> void:
	_definitions = definitions
	_indexes = indexes


## `true` if the packs have items (inventory, equipment and crafting).
func has_items() -> bool:
	return not _list("items").is_empty()


## Definition of item type `id` (`{}` if unknown).
func item(id: String) -> Dictionary:
	return _find("items", id)


## Definition of recipe `id` (`{}` if unknown).
func recipe(id: String) -> Dictionary:
	return _find("recipes", id)


## Recipes, in identifier order.
func recipes() -> Array:
	return _list("recipes")


## Definition of room theme `id` (`{}` if unknown).
func theme(id: String) -> Dictionary:
	return _find("themes", id)


## Room themes, in identifier order.
func themes() -> Array:
	return _list("themes")


## Definition of what recipe `id` makes: an item, or a theme for a theme recipe.
func result_of(id: String) -> Dictionary:
	var made: Dictionary = recipe(id)
	var result: String = made.get("result", "")
	return theme(result) if made.get("kind", "") == "theme" else item(result)


## Rarities, from the lowest rank.
func rarities() -> Array:
	var defs: Array = _list("rarities").duplicate()
	defs.sort_custom(
		func(a: Dictionary, b: Dictionary) -> bool: return a.get("rank", 0) < b.get("rank", 0)
	)
	return defs


func _list(kind: String) -> Array:
	var defs: Array = _definitions.get(kind, [])
	return defs


func _find(kind: String, id: String) -> Dictionary:
	var index: Dictionary = _indexes.get(kind, {})
	return index.get(id, {})
