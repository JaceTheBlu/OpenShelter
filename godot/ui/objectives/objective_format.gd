class_name ObjectiveFormat
extends RefCounted
## Texts of the objectives and achievements (docs/ROADMAP.md T5.18): their sentence and their
## reward. Progress and amounts come from the core.


## Sentence of the objective `id` for `target`.
static func text(content: Content, id: String, target: int) -> String:
	var key: String = content.def_of("objectives", id).get("text_key", id)
	return String(TranslationServer.translate(key)).replace(
		"{target}", NumberFormat.integer(target)
	)


## `"Reward: +200 Cells, Supply crate ×1"`. `resources` are the amounts of the core for this
## mode; crates and loot are those of the definition.
static func reward(content: Content, id: String, resources: Dictionary) -> String:
	var def: Dictionary = content.def_of("objectives", id)
	var given: Dictionary = def.get("reward", {})
	var parts: PackedStringArray = []
	var names: Array = resources.keys()
	names.sort()
	for resource: String in names:
		var amount: float = resources[resource]
		var name: String = content.display_name(content.resource_def(resource))
		var units: String = NumberFormat.integer(floori(amount))
		parts.append(TranslationServer.translate("ui.loot.resource") % [units, name])
	var crates: Dictionary = given.get("crates", {})
	for supply: String in crates:
		var crate: String = content.display_name(content.def_of("crates", supply))
		parts.append(TranslationServer.translate("ui.loot.crate") % [crate, crates[supply]])
	if given.get("loot") != null:
		parts.append(TranslationServer.translate("ui.objectives.find"))
	return TranslationServer.translate("ui.objectives.reward") % ", ".join(parts)
