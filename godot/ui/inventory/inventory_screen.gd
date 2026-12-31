class_name InventoryScreen
extends ListScreen
## The items of the shelter (docs/ROADMAP.md T3.11): the places taken, the items filtered by kind
## and rarity, with their effect and who wears them; equip, take off and recycle (after a
## confirmation). The items are those of the snapshots.

const KINDS: Array[String] = ["", "weapon", "outfit", "junk"]

var _kind: String = ""
var _rarity: String = ""
var _places: Label = ItemFormat.text_label("")
var _kind_buttons: Dictionary = {}
var _rarities: OptionButton = OptionButton.new()


func _init() -> void:
	super()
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
	_rarities.custom_minimum_size = Vector2(180, 44)
	_rarities.item_selected.connect(_on_rarity_selected)
	row.add_child(_rarities)
	_top.add_child(row)
	var summary: HBoxContainer = HBoxContainer.new()
	summary.add_child(_places)
	var plans: Button = UiStyle.button("ui.plans.open")
	plans.pressed.connect(open_plans)
	summary.add_child(plans)
	_top.add_child(summary)


## Opens the inventory of `game` in `screens`.
func show_inventory(game: Main, screens: ScreenManager) -> void:
	_rarities.add_item(tr("ui.inventory.any_rarity"))
	for rarity: Dictionary in game.content.equipment.rarities():
		_rarities.add_item(game.content.display_name(rarity))
		_rarities.set_item_metadata(_rarities.item_count - 1, rarity.get("id", ""))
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


## Identifiers of the items listed, in order (for the tests).
func listed_items() -> Array[int]:
	var ids: Array[int] = []
	for card: Node in _list.get_children():
		if card.has_meta("item"):
			ids.append(card.get_meta("item"))
	return ids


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
	dialog.ask(
		_screens,
		tr("ui.inventory.scrap_confirm") % [_game.content.display_name(def), floori(value)]
	)
	return dialog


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
	ItemFormat.clear(_list)
	var ids: Array = store.items.keys()
	ids.sort_custom(_before)
	for id: int in ids:
		var entry: Dictionary = store.items[id]
		var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
		if not _kind.is_empty() and def.get("kind", "") != _kind:
			continue
		if not _rarity.is_empty() and def.get("rarity", "") != _rarity:
			continue
		_list.add_child(_card(entry, def))
	if _list.get_child_count() == 0:
		_list.add_child(ItemFormat.text_label(tr("ui.inventory.empty"), UiStyle.MUTED))


## Stored items first, then by type and identifier.
func _before(a: int, b: int) -> bool:
	var first: Dictionary = _game.store.items[a]
	var second: Dictionary = _game.store.items[b]
	var worn_a: bool = first.get("equipped_by") != null
	var worn_b: bool = second.get("equipped_by") != null
	if worn_a != worn_b:
		return worn_b
	var def_a: String = first.get("def", "")
	var def_b: String = second.get("def", "")
	return a < b if def_a == def_b else def_a < def_b


func _card(entry: Dictionary, def: Dictionary) -> PanelContainer:
	var id: int = entry.get("id", 0)
	var content: Content = _game.content
	var lines: Array = [
		ItemFormat.name_label(content, def),
		ItemFormat.text_label(ItemFormat.effect(content, def)),
	]
	var actions: Array = []
	var owner: Variant = entry.get("equipped_by")
	if owner == null:
		if def.get("kind", "") != "junk":
			var wear: Button = UiStyle.button("ui.inventory.equip", UiStyle.PRIMARY)
			wear.pressed.connect(equip.bind(id))
			actions.append(wear)
		var recycle: Button = UiStyle.button("ui.inventory.scrap", UiStyle.DANGER)
		recycle.pressed.connect(scrap.bind(id))
		actions.append(recycle)
	else:
		var wearer: int = owner
		var fallen: bool = _game.store.fallen.has(wearer)
		var key: String = "ui.inventory.held_by_fallen" if fallen else "ui.inventory.worn_by"
		var name: String = ItemFormat.resident_name(_game.store, wearer)
		lines.append(ItemFormat.text_label(tr(key) % name, UiStyle.MUTED))
		if not fallen:
			var off: Button = UiStyle.button("ui.inventory.unequip")
			off.pressed.connect(unequip.bind(id))
			actions.append(off)
	var card: PanelContainer = ItemFormat.card(ItemFormat.icon_rect(content, def), lines, actions)
	card.set_meta("item", id)
	return card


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
