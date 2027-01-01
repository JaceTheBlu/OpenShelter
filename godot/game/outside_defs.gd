class_name OutsideDefs
extends RefCounted
## Definitions of the outside (docs/ROADMAP.md T4.15 and T4.16): enemies, places and quests.
## Read from `Content.outside`. Contains no game rule.

var _definitions: Dictionary
var _indexes: Dictionary


## `indexes` maps `enemies`, `locations` and `quests` to their definitions by identifier.
func _init(definitions: Dictionary, indexes: Dictionary) -> void:
	_definitions = definitions
	_indexes = indexes


## `true` if the packs let residents explore or go on quests.
func enabled() -> bool:
	var rules: Dictionary = _definitions.get("rules", {})
	return rules.get("outside") is Dictionary


## Definition of enemy `id` (`{}` if unknown).
func enemy(id: String) -> Dictionary:
	return _find("enemies", id)


## Definition of location `id` (`{}` if unknown).
func place(id: String) -> Dictionary:
	return _find("locations", id)


## Locations, in identifier order.
func places() -> Array:
	return _definitions.get("locations", [])


## Definition of quest `id` (`{}` if unknown).
func quest(id: String) -> Dictionary:
	return _find("quests", id)


## Quests, in identifier order.
func quests() -> Array:
	return _definitions.get("quests", [])


func _find(kind: String, id: String) -> Dictionary:
	var index: Dictionary = _indexes.get(kind, {})
	return index.get(id, {})
