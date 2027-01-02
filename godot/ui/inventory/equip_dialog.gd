class_name EquipDialog
extends ListScreen
## Choice of an equipment (docs/ROADMAP.md T3.11): the stored items of a slot of a resident, or
## the residents who can take an item. Each choice shows the aptitudes before and after
## (`equip_preview` of the bridge); choosing sends `equip_item` and closes the dialog. The
## residents are asked in one query (`equip_candidates`, T1.51), the best gain first: only the
## `BEST` ones are listed until "See all".

## Residents listed before "See all".
const BEST: int = 20

var _resident: int = -1
var _slot: String = ""
var _item: int = -1
var _show_all: bool = false
## Per resident who can take the item: `{"after", "gain"}`.
var _candidates: Dictionary = {}
## Number of times the items have been read: their cards are built again then.
var _reading: int = 0
var _more: HBoxContainer = HBoxContainer.new()
var _count: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _all: Button = UiStyle.button("ui.equip.see_all")
var _sell: Button = UiStyle.button("")


func _init() -> void:
	super()
	_spread = true
	_more.add_theme_constant_override("separation", 12)
	_more.add_child(_count)
	_all.pressed.connect(see_all)
	_more.add_child(_all)
	_more.visible = false
	_top.add_child(_more)
	_sell.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_sell.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_sell.visible = false
	_sell.pressed.connect(sell_item)
	_top.add_child(_sell)


## Opens the items that resident `resident` can put in `slot` (`"weapon"`, `"outfit"` or `"pet"`).
func show_for_resident(game: Main, screens: ScreenManager, resident: int, slot: String) -> void:
	_resident = resident
	_slot = slot
	_open(game, screens)


## Opens the residents who can take the stored item `item`.
func show_for_item(game: Main, screens: ScreenManager, item: int) -> void:
	_item = item
	_open(game, screens)
	_sell.visible = ItemSale.is_sellable(game, item)
	var one: Array[int] = [item]
	var money: String = NumberFormat.integer(ItemSale.total(game, one))
	_sell.text = tr("ui.inventory.sell_for") % money
	ResourceIcon.on_button(_sell, ResourceIcon.currency(game.content))


## Sells the item of the sheet (R.17); the sheet closes with it.
func sell_item() -> ConfirmDialog:
	var one: Array[int] = [_item]
	var dialog: ConfirmDialog = ItemSale.sell(_game, _screens, one)
	if dialog == null:
		_close()
	else:
		dialog.confirmed.connect(_close)
	return dialog


## Equips `item` on `resident`, and closes the dialog if it was accepted.
func choose(resident: int, item: int) -> void:
	var command: Dictionary = {"type": "equip_item", "resident": resident, "item": item}
	if _game.send_command(command):
		_close()


## Lists every resident, not only the best ones.
func see_all() -> void:
	_show_all = true
	_refresh()


## Residents listed, best gain first (for the tests).
func listed_residents() -> Array[int]:
	var ids: Array[int] = []
	ids.assign(_list.shown_keys())
	return ids


func _refresh() -> void:
	if _item < 0:
		_show_items()
	else:
		_show_residents()


## The stored items of the slot, a page of cards at a time: a full inventory is long (R.07).
func _show_items() -> void:
	var name: String = ItemFormat.resident_name(_game.store, _resident)
	_title.text = tr("ui.equip.items_for_" + _slot) % name
	_reading += 1
	var keys: Array = []
	var ids: Array = _game.store.items.keys()
	ids.sort()
	for id: int in ids:
		var entry: Dictionary = _game.store.items[id]
		if entry.get("equipped_by") == null and _item_def(id).get("kind", "") == _slot:
			keys.append(id)
	_list.show_cards(keys, _item_signature, _item_card)
	if keys.is_empty():
		_list.add_child(EmptyState.new(tr("ui.equip.no_item"), tr("ui.empty.equip_hint")))


func _item_signature(id: int) -> String:
	return "%d %d" % [id, _reading]


func _item_card(id: int) -> PanelContainer:
	var entry: Dictionary = _game.store.items.get(id, {})
	var def: Dictionary = _item_def(id)
	var lines: Array = [
		ItemFormat.name_label(_game.content, def),
		ItemFormat.text_label(ItemFormat.effect(_game.content, def, entry.get("bonus"))),
	]
	var after: Variant = _game.ask("equip_preview", {"resident": _resident, "item": id})
	if after is Dictionary:
		var resident: Dictionary = _game.store.residents.get(_resident, {})
		var values: Dictionary = after
		_add_comparison(lines, resident, values)
	var icon: TextureRect = ItemFormat.icon_rect(_game.content, def)
	return ItemFormat.card(icon, lines, [_equip_button(_resident, id)])


func _show_residents() -> void:
	var def: Dictionary = _item_def(_item)
	_title.text = tr("ui.equip.residents_for") % _game.content.display_name(def)
	_read_candidates(def)
	var ids: Array = _candidates.keys()
	ids.sort_custom(_better)
	var total: int = ids.size()
	_more.visible = total > BEST and not _show_all
	_count.text = tr("ui.equip.best") % [BEST, total]
	if not _show_all:
		ids = ids.slice(0, BEST)
	_list.show_cards(ids, _signature, _card)


## Asks once what every resident would become with the item, and keeps those who can take it.
func _read_candidates(def: Dictionary) -> void:
	_candidates.clear()
	var answer: Variant = _game.ask("equip_candidates", {"item": _item})
	var list: Array = answer if answer is Array else []
	for entry: Dictionary in list:
		var id: int = entry.get("resident", -1)
		var resident: Dictionary = _game.store.residents.get(id, {})
		if resident.is_empty() or resident.get("stage", "") == "child":
			continue
		var after: Dictionary = entry.get("aptitudes", {})
		_candidates[id] = {"after": after, "gain": _gain(resident, after, def)}


## How much `resident` gains with the item `def`: the points of aptitude of an outfit, the mean
## damage of a weapon beyond the one it holds. Only orders the list (docs/QUESTIONS.md Q-131).
func _gain(resident: Dictionary, after: Dictionary, def: Dictionary) -> float:
	if def.get("kind", "") == "weapon":
		var old: Dictionary = {}
		if resident.get("weapon") != null:
			var held: int = resident.get("weapon")
			old = _item_def(held)
		return _mean_damage(def) - _mean_damage(old)
	var before: Dictionary = resident.get("aptitudes", {})
	var gain: float = 0.0
	for aptitude: String in after:
		var new: int = after[aptitude]
		var previous: int = before.get(aptitude, new)
		gain += new - previous
	return gain


func _mean_damage(def: Dictionary) -> float:
	var damage: Variant = def.get("damage")
	if not damage is Array:
		return 0.0
	var bounds: Array = damage
	var low: float = bounds[0]
	var high: float = bounds[1]
	return (low + high) / 2.0


## Highest gain first, then by identifier.
func _better(a: int, b: int) -> bool:
	var first: float = _candidates[a]["gain"]
	var second: float = _candidates[b]["gain"]
	return a < b if first == second else first > second


func _signature(id: int) -> String:
	var resident: Dictionary = _game.store.residents[id]
	var slot: String = _item_def(_item).get("kind", "")
	var parts: Array = [
		ItemFormat.resident_name(_game.store, id),
		_worn(resident, slot),
		resident.get("aptitudes"),
		_candidates[id]["after"],
	]
	return str(parts)


func _card(id: int) -> PanelContainer:
	var resident: Dictionary = _game.store.residents[id]
	var slot: String = _item_def(_item).get("kind", "")
	var rarity: String = resident.get("rarity", "")
	var name: Label = ItemFormat.text_label(ItemFormat.resident_name(_game.store, id))
	name.add_theme_color_override("font_color", _game.content.rarity_color(rarity))
	var lines: Array = [name, ItemFormat.text_label(_worn(resident, slot), UiStyle.MUTED)]
	var after: Dictionary = _candidates[id]["after"]
	_add_comparison(lines, resident, after)
	var sex: TextureRect = SexIcon.rect(str(resident.get("sex", "")))
	return ItemFormat.card(sex, lines, [_equip_button(id, _item)])


## What `resident` has in `slot` now.
func _worn(resident: Dictionary, slot: String) -> String:
	var worn: Variant = resident.get(slot)
	if worn == null:
		return tr("ui.equip.empty_" + slot)
	var item: int = worn
	var def: Dictionary = _item_def(item)
	var entry: Dictionary = _game.store.items.get(item, {})
	var bonus: Variant = entry.get("bonus")
	var effect: String = ItemFormat.effect(_game.content, def, bonus)
	return "%s (%s)" % [_game.content.display_name(def), effect]


func _add_comparison(lines: Array, resident: Dictionary, after: Dictionary) -> void:
	var before: Dictionary = resident.get("aptitudes", {})
	var text: String = ItemFormat.comparison(_game.content, before, after)
	if not text.is_empty():
		var label: Label = ItemFormat.text_label(text)
		label.add_theme_color_override("font_color", UiStyle.ACCENT)
		lines.append(label)


func _item_def(item: int) -> Dictionary:
	var entry: Dictionary = _game.store.items.get(item, {})
	return _game.content.equipment.item(str(entry.get("def", "")))


func _equip_button(resident: int, item: int) -> Button:
	var button: Button = UiStyle.button("ui.inventory.equip", UiStyle.PRIMARY)
	button.pressed.connect(choose.bind(resident, item))
	return button


func _concerns(changes: Dictionary) -> bool:
	var changed: Array = changes.get("items", [])
	var removed: Array = changes.get("removed_items", [])
	return not changed.is_empty() or not removed.is_empty()
