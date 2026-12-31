class_name EquipDialog
extends ListScreen
## Choice of an equipment (docs/ROADMAP.md T3.11): the stored items of a slot of a resident, or
## the residents who can take an item. Each choice shows the aptitudes before and after
## (`equip_preview` of the bridge); choosing sends `equip_item` and closes the dialog.

var _resident: int = -1
var _slot: String = ""
var _item: int = -1


## Opens the items that resident `resident` can put in `slot` (`"weapon"` or `"outfit"`).
func show_for_resident(game: Main, screens: ScreenManager, resident: int, slot: String) -> void:
	_resident = resident
	_slot = slot
	_open(game, screens)


## Opens the residents who can take the stored item `item`.
func show_for_item(game: Main, screens: ScreenManager, item: int) -> void:
	_item = item
	_open(game, screens)


## Equips `item` on `resident`, and closes the dialog if it was accepted.
func choose(resident: int, item: int) -> void:
	var command: Dictionary = {"type": "equip_item", "resident": resident, "item": item}
	if _game.send_command(command):
		_close()


func _refresh() -> void:
	ItemFormat.clear(_list)
	if _item < 0:
		_show_items()
	else:
		_show_residents()


func _show_items() -> void:
	var name: String = ItemFormat.resident_name(_game.store, _resident)
	_title.text = tr("ui.equip.items_for_" + _slot) % name
	var ids: Array = _game.store.items.keys()
	ids.sort()
	for id: int in ids:
		var entry: Dictionary = _game.store.items[id]
		var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
		if entry.get("equipped_by") != null or def.get("kind", "") != _slot:
			continue
		var lines: Array = [
			ItemFormat.name_label(_game.content, def),
			ItemFormat.text_label(ItemFormat.effect(_game.content, def)),
		]
		_add_comparison(lines, _resident, id)
		var icon: TextureRect = ItemFormat.icon_rect(_game.content, def)
		_list.add_child(ItemFormat.card(icon, lines, [_equip_button(_resident, id)]))
	if _list.get_child_count() == 0:
		_list.add_child(ItemFormat.text_label(tr("ui.equip.no_item"), UiStyle.MUTED))


func _show_residents() -> void:
	var entry: Dictionary = _game.store.items.get(_item, {})
	var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
	_title.text = tr("ui.equip.residents_for") % _game.content.display_name(def)
	var slot: String = def.get("kind", "")
	var ids: Array = _game.store.residents.keys()
	ids.sort()
	for id: int in ids:
		var resident: Dictionary = _game.store.residents[id]
		if resident.get("stage", "") == "child":
			continue
		var rarity: String = resident.get("rarity", "")
		var name: Label = ItemFormat.text_label(ItemFormat.resident_name(_game.store, id))
		name.add_theme_color_override("font_color", _game.content.rarity_color(rarity))
		var lines: Array = [name, ItemFormat.text_label(_worn(resident, slot), UiStyle.MUTED)]
		_add_comparison(lines, id, _item)
		_list.add_child(ItemFormat.card(null, lines, [_equip_button(id, _item)]))


## What `resident` has in `slot` now.
func _worn(resident: Dictionary, slot: String) -> String:
	var worn: Variant = resident.get(slot)
	if worn == null:
		return tr("ui.equip.empty_" + slot)
	var entry: Dictionary = _game.store.items.get(worn, {})
	var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
	var effect: String = ItemFormat.effect(_game.content, def)
	return "%s (%s)" % [_game.content.display_name(def), effect]


func _add_comparison(lines: Array, resident: int, item: int) -> void:
	var after: Variant = _game.ask("equip_preview", {"resident": resident, "item": item})
	if not after is Dictionary:
		return
	var values: Dictionary = after
	var entry: Dictionary = _game.store.residents.get(resident, {})
	var before: Dictionary = entry.get("aptitudes", {})
	var text: String = ItemFormat.comparison(_game.content, before, values)
	if not text.is_empty():
		var label: Label = ItemFormat.text_label(text)
		label.add_theme_color_override("font_color", UiStyle.ACCENT)
		lines.append(label)


func _equip_button(resident: int, item: int) -> Button:
	var button: Button = UiStyle.button("ui.inventory.equip", UiStyle.PRIMARY)
	button.pressed.connect(choose.bind(resident, item))
	return button


func _concerns(changes: Dictionary) -> bool:
	var changed: Array = changes.get("items", [])
	var removed: Array = changes.get("removed_items", [])
	return not changed.is_empty() or not removed.is_empty()
