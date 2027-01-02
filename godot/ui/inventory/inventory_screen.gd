class_name InventoryScreen
extends ListScreen
## The items of the shelter (docs/ROADMAP.md T3.11): the places taken, the items filtered by kind
## and rarity, with their effect and who wears them; equip, take off, recycle (after a
## confirmation) and sell (confirmed when rare or several, R.17). The items of the same type share
## one card "×N" (T1.50): equipping and recycling act on one stored copy, selling on one or all,
## taking off on one worn copy. A card is built again only when its copies change. The items are
## those of the snapshots. Animals of a type differ by their value: the best stored one is
## equipped first, the weakest one is released first.

const KINDS: Array[String] = ["", "weapon", "outfit", "pet", "junk"]
## Width of the screen, so that a card has room for its texts and its actions (R.28).
const CARDS_WIDTH: float = 1040.0

var _kind: String = ""
var _rarity: String = ""
var _places: Label = ItemFormat.text_label("")
var _kind_buttons: Dictionary = {}
var _rarities: OptionButton = OptionButton.new()
## Per type of item listed: `{"stored": [ids], "worn": [ids]}`, each in identifier order.
var _stacks: Dictionary = {}


func _init() -> void:
	super()
	_spread = true
	_top.custom_minimum_size.x = CARDS_WIDTH
	_title.text = "ui.inventory.title"
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_ALWAYS
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	var group: ButtonGroup = ButtonGroup.new()
	for kind: String in KINDS:
		var key: String = "ui.inventory.all" if kind.is_empty() else "ui.inventory." + kind
		var variation: StringName = UiStyle.PRIMARY if kind.is_empty() else &""
		var button: Button = UiStyle.button(key, variation)
		button.toggle_mode = true
		button.button_group = group
		button.button_pressed = kind.is_empty()
		button.pressed.connect(filter_kind.bind(kind))
		_kind_buttons[kind] = button
		row.add_child(button)
	_rarities.custom_minimum_size = Vector2(180, UiStyle.MIN_BUTTON.y)
	_rarities.item_selected.connect(_on_rarity_selected)
	row.add_child(_rarities)
	_top.add_child(row)
	var summary: HBoxContainer = HBoxContainer.new()
	summary.add_child(_places)
	var plans: Button = UiStyle.button("ui.plans.open")
	plans.pressed.connect(open_plans)
	summary.add_child(plans)
	_top.add_child(summary)
	_top.add_child(ItemFormat.text_label(tr("ui.drag.inventory"), UiStyle.MUTED))


## Opens the inventory of `game` in `screens`.
func show_inventory(game: Main, screens: ScreenManager) -> void:
	_rarities.add_item(tr("ui.inventory.any_rarity"))
	for rarity: Dictionary in game.content.equipment.rarities():
		_rarities.add_item(game.content.display_name(rarity))
		_rarities.set_item_metadata(_rarities.item_count - 1, rarity.get("id", ""))
	var animals: Button = _kind_buttons["pet"]
	animals.visible = PetFormat.enabled(game.content)
	_open(game, screens)


## Shows only the items of `kind` (`""`: every kind).
func filter_kind(kind: String) -> void:
	_kind = kind
	var button: Button = _kind_buttons.get(kind)
	button.set_pressed_no_signal(true)
	# The active filter stands out.
	for other: Button in _kind_buttons.values():
		other.theme_type_variation = UiStyle.PRIMARY if other == button else &""
	_refresh()


## Shows only the items of rarity `rarity` (`""`: every rarity).
func filter_rarity(rarity: String) -> void:
	_rarity = rarity
	_refresh()


## Identifiers of the items listed, card after card: the stored copies, then the worn ones
## (for the tests).
func listed_items() -> Array[int]:
	var ids: Array[int] = []
	for def: String in _list.shown_keys():
		var stack: Dictionary = _stacks[def]
		var stored: Array = stack["stored"]
		var worn: Array = stack["worn"]
		ids.append_array(stored)
		ids.append_array(worn)
	return ids


## Opens the list of the residents who wear the items of type `def`.
func wearers(def: String) -> WearersDialog:
	var dialog: WearersDialog = WearersDialog.new()
	dialog.show_wearers(_game, _screens, def)
	return dialog


## Opens the choice of the resident who takes the item `item`.
func equip(item: int) -> EquipDialog:
	var dialog: EquipDialog = EquipDialog.new()
	dialog.show_for_item(_game, _screens, item)
	return dialog


## Asks to confirm the recycling of the item `item`.
func scrap(item: int) -> ConfirmDialog:
	var entry: Dictionary = _game.store.items.get(item, {})
	var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_game.send_command.bind({"type": "scrap_item", "item": item}))
	var value: float = def.get("scrap_value", 0.0)
	var name: String = _game.content.display_name(def)
	var scrap: String = NumberFormat.integer(floori(value))
	var question: String = tr("ui.inventory.scrap_confirm") % [name, scrap]
	if def.get("kind", "") == "pet":
		question = tr("ui.pet.release_confirm") % name
	dialog.ask(_screens, question)
	return dialog


## Sells the stored items `items` of one type, after a confirmation for several or rare ones.
func sell(items: Array[int]) -> ConfirmDialog:
	return ItemSale.sell(_game, _screens, items)


## Takes the item `item` off the resident who wears it.
func unequip(item: int) -> void:
	var entry: Dictionary = _game.store.items.get(item, {})
	var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
	_game.send_command(
		{"type": "unequip_item", "resident": entry.get("equipped_by"), "slot": def.get("kind")}
	)


## Opens the list of the plans.
func open_plans() -> void:
	PlansScreen.new().show_plans(_game, _screens)


func _refresh() -> void:
	var store: SnapshotStore = _game.store
	_places.text = (
		tr("ui.inventory.places")
		% [store.header.get("inventory_count", 0), store.header.get("inventory_capacity", 0)]
	)
	_stacks = _stack_items()
	var keys: Array = _stacks.keys()
	keys.sort_custom(_before)
	_list.show_cards(keys, _signature, _card)
	if keys.is_empty():
		_list.add_child(EmptyState.new(tr("ui.inventory.empty"), tr("ui.empty.inventory_hint")))


## The items that pass the filters, by type.
func _stack_items() -> Dictionary:
	var stacks: Dictionary = {}
	var ids: Array = _game.store.items.keys()
	ids.sort()
	for id: int in ids:
		var entry: Dictionary = _game.store.items[id]
		var type: String = entry.get("def", "")
		if not stacks.has(type):
			var def: Dictionary = _game.content.equipment.item(type)
			if not _kind.is_empty() and def.get("kind", "") != _kind:
				continue
			if not _rarity.is_empty() and def.get("rarity", "") != _rarity:
				continue
			stacks[type] = {"stored": [], "worn": []}
		var place: String = "stored" if entry.get("equipped_by") == null else "worn"
		var list: Array = stacks[type][place]
		list.append(id)
	for stack: Dictionary in stacks.values():
		var stored: Array = stack["stored"]
		stored.sort_custom(_stronger)
	return stacks


## The animal of the higher value first, then by identifier (other items have no value).
func _stronger(a: int, b: int) -> bool:
	var first: int = _value_of(a)
	var second: int = _value_of(b)
	return a < b if first == second else first > second


func _value_of(id: int) -> int:
	var entry: Dictionary = _game.store.items.get(id, {})
	var bonus: Variant = entry.get("bonus")
	return bonus if bonus is int else 0


## Types with a stored copy first, then by identifier.
func _before(a: String, b: String) -> bool:
	var stored_a: Array = _stacks[a]["stored"]
	var stored_b: Array = _stacks[b]["stored"]
	if stored_a.is_empty() != stored_b.is_empty():
		return stored_b.is_empty()
	return a < b


## What the card of type `type` shows: it is built again only when this changes.
func _signature(type: String) -> String:
	var stored: Array = _stacks[type]["stored"]
	var worn: Array = _stacks[type]["worn"]
	var first: int = stored[0] if not stored.is_empty() else -1
	var only: String = ""
	if worn.size() == 1:
		var item: int = worn[0]
		only = _wearer_line(item)
	return "%d %d %d %s" % [stored.size(), first, worn.size(), only]


## `"Worn by …"`, or `"Kept by … (fallen)"`, for the worn item `id`.
func _wearer_line(id: int) -> String:
	var wearer: int = _wearer_of(id)
	var key: String = (
		"ui.inventory.held_by_fallen" if _game.store.fallen.has(wearer) else "ui.inventory.worn_by"
	)
	return tr(key) % ItemFormat.resident_name(_game.store, wearer)


## Resident who wears the item `id`.
func _wearer_of(id: int) -> int:
	var entry: Dictionary = _game.store.items[id]
	return entry.get("equipped_by")


func _card(type: String) -> PanelContainer:
	var content: Content = _game.content
	var def: Dictionary = content.equipment.item(type)
	var stored: Array = _stacks[type]["stored"]
	var worn: Array = _stacks[type]["worn"]
	var title: Label = ItemFormat.name_label(content, def)
	if stored.size() + worn.size() > 1:
		title.text += "  ×%d" % (stored.size() + worn.size())
	var shown: int = stored[0] if not stored.is_empty() else worn[0]
	var entry: Dictionary = _game.store.items.get(shown, {})
	var bonus: Variant = entry.get("bonus")
	var lines: Array = [title, ItemFormat.text_label(ItemFormat.effect(content, def, bonus))]
	var weakest: String = _weakest_line(def, stored)
	if not weakest.is_empty():
		lines.append(ItemFormat.text_label(weakest, UiStyle.MUTED))
	if worn.size() > 0 and stored.size() + worn.size() > 1:
		var parts: String = tr("ui.inventory.stack") % [stored.size(), worn.size()]
		lines.append(ItemFormat.text_label(parts, UiStyle.MUTED))
	if worn.size() == 1:
		var item: int = worn[0]
		lines.append(ItemFormat.text_label(_wearer_line(item), UiStyle.MUTED))
	var icon: Control = ItemFormat.icon_rect(content, def)
	# A stored item that can be worn is dragged by its icon (T1.54).
	if not stored.is_empty() and def.get("kind", "") != "junk":
		var one: int = stored[0]
		icon = ItemDragHandle.new(_game.item_drag, self, one, icon)
	var card: PanelContainer = ItemFormat.flow_card(icon, lines, _actions(type, def, stored, worn))
	card.set_meta("item_type", type)
	return card


## The lowest value of the stored animals when they differ, else `""`.
func _weakest_line(def: Dictionary, stored: Array) -> String:
	if stored.size() < 2:
		return ""
	var best: int = stored[0]
	var last: int = stored[-1]
	var low: int = _value_of(last)
	if _value_of(best) == low:
		return ""
	return tr("ui.pet.weakest") % ItemFormat.effect(_game.content, def, low)


func _actions(type: String, def: Dictionary, stored: Array, worn: Array) -> Array:
	var actions: Array = []
	if not stored.is_empty():
		var one: int = stored[0]
		if def.get("kind", "") != "junk":
			var wear: Button = UiStyle.button("ui.inventory.equip", UiStyle.PRIMARY)
			wear.pressed.connect(equip.bind(one))
			actions.append(wear)
		var verb: String = (
			"ui.pet.release" if def.get("kind", "") == "pet" else "ui.inventory.scrap"
		)
		var recycle: Button = UiStyle.button(verb, UiStyle.DANGER)
		var weakest: int = stored[-1]
		recycle.pressed.connect(scrap.bind(weakest))
		actions.append(recycle)
		actions.append_array(_sale_actions(stored))
	if worn.size() == 1:
		var item: int = worn[0]
		if not _game.store.fallen.has(_wearer_of(item)):
			var off: Button = UiStyle.button("ui.inventory.unequip")
			off.pressed.connect(unequip.bind(item))
			actions.append(off)
	elif worn.size() > 1:
		var list: Button = UiStyle.button("ui.inventory.wearers")
		list.pressed.connect(wearers.bind(type))
		actions.append(list)
	return actions


## « Sell » for the weakest stored item, and « Sell ×N » for all of them.
func _sale_actions(stored: Array) -> Array:
	var ids: Array[int] = []
	ids.assign(stored)
	var actions: Array = []
	if not ItemSale.is_sellable(_game, ids[-1]):
		return actions
	var one: Array[int] = [ids[-1]]
	var single: Button = UiStyle.button("")
	single.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	single.text = tr("ui.inventory.sell_for") % NumberFormat.integer(ItemSale.total(_game, one))
	ResourceIcon.on_button(single, ResourceIcon.currency(_game.content))
	single.pressed.connect(sell.bind(one))
	actions.append(single)
	if ids.size() > 1:
		var all: Button = UiStyle.button("")
		all.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		all.text = tr("ui.inventory.sell_all") % ids.size()
		all.pressed.connect(sell.bind(ids))
		actions.append(all)
	return actions


func _concerns(changes: Dictionary) -> bool:
	for key: String in ["items", "removed_items", "fallen", "removed_fallen"]:
		var entries: Array = changes.get(key, [])
		if not entries.is_empty():
			return true
	var places: String = (
		tr("ui.inventory.places")
		% [changes.get("inventory_count", 0), changes.get("inventory_capacity", 0)]
	)
	return places != _places.text


func _on_rarity_selected(index: int) -> void:
	var rarity: Variant = _rarities.get_item_metadata(index)
	filter_rarity(str(rarity) if rarity is String else "")
