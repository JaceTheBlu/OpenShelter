class_name OutsideFormat
extends RefCounted
## Texts and widgets shared by the views of the outside (docs/ROADMAP.md T4.15 and T4.16):
## loot bags and journal lines. Every value comes from the definitions, the snapshots and the
## queries of the core.

const ICON_SIZE: Vector2 = Vector2(32, 32)


## Full name of the resident `id`, alive or fallen, in the colour of its rarity.
static func resident_label(game: Main, id: int, variation: StringName = &"") -> Label:
	var label: Label = ItemFormat.text_label(
		ItemFormat.resident_name(game.store, id).strip_edges(), variation
	)
	var resident: Dictionary = game.store.residents.get(id, game.store.fallen.get(id, {}))
	var rarity: String = resident.get("rarity", "")
	label.add_theme_color_override("font_color", game.content.rarity_color(rarity))
	return label


## The loot `loot` (`{"resources", "items", "plans"}`) in one line, `""` if there is none.
static func loot_summary(content: Content, loot: Dictionary) -> String:
	var parts: PackedStringArray = []
	var resources: Dictionary = loot.get("resources", {})
	var ids: Array = resources.keys()
	ids.sort()
	for id: String in ids:
		var amount: float = resources[id]
		var name: String = content.display_name(content.resource_def(id))
		parts.append("%s %s" % [name, NumberFormat.integer(floori(amount))])
	var items: Array = loot.get("items", [])
	if not items.is_empty():
		parts.append(TranslationServer.translate("ui.outside.items") % items.size())
	var plans: Array = loot.get("plans", [])
	if not plans.is_empty():
		parts.append(TranslationServer.translate("ui.outside.plans") % plans.size())
	for id: Variant in loot.get("legends", []):
		parts.append(LootFormat.legend_name(content, str(id)))
	var crates: Dictionary = loot.get("crates", {})
	for id: String in crates:
		var name: String = content.display_name(content.def_of("crates", id))
		parts.append(TranslationServer.translate("ui.loot.crate") % [name, crates[id]])
	return " · ".join(parts)


## One row per resource, item and plan of `loot`: an icon and a text.
static func loot_rows(content: Content, loot: Dictionary) -> Array[Control]:
	var rows: Array[Control] = []
	var resources: Dictionary = loot.get("resources", {})
	var ids: Array = resources.keys()
	ids.sort()
	for id: String in ids:
		var amount: float = resources[id]
		var def: Dictionary = content.resource_def(id)
		var units: String = NumberFormat.integer(floori(amount))
		var text: String = "+%s %s" % [units, content.display_name(def)]
		rows.append(_row(content.icon(def), text))
	for id: String in loot.get("items", []):
		var def: Dictionary = content.equipment.item(id)
		var rarity: String = def.get("rarity", "")
		var text: String = (
			"%s · %s" % [content.display_name(def), ItemFormat.rarity_name(content, def)]
		)
		var row: HBoxContainer = _row(content.icon(def), text)
		var label: Label = row.get_child(1)
		label.add_theme_color_override("font_color", content.rarity_color(rarity))
		rows.append(row)
	for recipe: String in loot.get("plans", []):
		var def: Dictionary = content.equipment.result_of(recipe)
		var text: String = TranslationServer.translate("ui.outside.plan")
		rows.append(_row(content.icon(def), text % content.display_name(def)))
	for id: Variant in loot.get("legends", []):
		rows.append(_row(null, LootFormat.legend_name(content, str(id))))
	return rows


## The sentence of the journal entry `entry` of `expedition_journal`: the model of its key,
## with its values put in place of the markers; the names are translated.
static func journal_text(entry: Dictionary) -> String:
	var key: Variant = entry.get("key")
	if not key is String:
		return ""
	var model: String = key
	var hours: int = entry.get("hours", 0)
	var values: Dictionary = {"resident": entry.get("resident", ""), "hours": str(hours)}
	for name: String in ["enemy", "item", "resource"]:
		if entry.has(name):
			var name_key: String = entry[name]
			values[name] = TranslationServer.translate(name_key)
	if entry.has("amount"):
		var amount: float = entry["amount"]
		values["amount"] = NumberFormat.integer(ceili(amount))
	return String(TranslationServer.translate(model)).format(values)


static func _row(icon: Texture2D, text: String) -> HBoxContainer:
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	var image: TextureRect = TextureRect.new()
	image.texture = icon
	image.custom_minimum_size = ICON_SIZE
	image.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	image.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	row.add_child(image)
	row.add_child(ItemFormat.text_label(text))
	return row
