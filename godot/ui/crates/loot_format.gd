class_name LootFormat
extends RefCounted
## Text of one result of a crate card (`crate_opened` event, docs/ROADMAP.md T5.17).

## The quantities of the events are in thousandths of a unit.
const MILLI: float = 1000.0


## `loot` is one result of the core: `{"type": …, …}`.
static func line(content: Content, loot: Dictionary) -> String:
	var type: String = loot.get("type", "")
	var text: String = TranslationServer.translate("ui.loot." + type)
	if type == "resource":
		var amount: int = loot.get("amount", 0)
		var resource: String = loot.get("resource", "")
		var def: Dictionary = content.resource_def(resource)
		var units: String = NumberFormat.integer(floori(amount / MILLI))
		return text % [units, content.display_name(def)]
	if type == "crate":
		var supply: String = loot.get("crate", "")
		var crate: String = content.display_name(content.def_of("crates", supply))
		return text % [crate, loot.get("count", 1)]
	if type == "legend":
		return text % legend_name(content, str(loot.get("legend", "")))
	return text % _name_of(content, type, loot)


## First and last name of the legendary resident `id`, or a general word when the crate
## could not name one.
static func legend_name(content: Content, id: String) -> String:
	var def: Dictionary = content.def_of("legends", id)
	if def.is_empty():
		return TranslationServer.translate("ui.loot.legend_any")
	return "%s %s" % [def.get("first_name", ""), def.get("last_name", "")]


## Name of what an item, plan, resident or robot result gives.
static func _name_of(content: Content, type: String, loot: Dictionary) -> String:
	var field: String = "recipe" if type == "plan" else type
	var id: String = loot.get(field, "")
	var def: Dictionary = {}
	match type:
		"item":
			def = content.equipment.item(id)
		"plan":
			def = content.equipment.result_of(id)
		"resident":
			var rarity: String = loot.get("rarity", "")
			def = content.rarity_def(rarity)
		"robot":
			def = content.def_of("robots", id)
	return content.display_name(def)
