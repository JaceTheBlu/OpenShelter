class_name WearersDialog
extends ListScreen
## The residents who wear the items of one type, opened from the card "×N" of the inventory
## (docs/ROADMAP.md T1.50), to take one off. A fallen resident keeps its equipment.

var _def: String = ""


## Opens the wearers of the items of type `def` of `game` in `screens`.
func show_wearers(game: Main, screens: ScreenManager, def: String) -> void:
	_def = def
	_open(game, screens)


## Takes the item `item` off the resident `resident`.
func take_off(resident: int, slot: String) -> void:
	_game.send_command({"type": "unequip_item", "resident": resident, "slot": slot})


func _refresh() -> void:
	var def: Dictionary = _game.content.equipment.item(_def)
	_title.text = tr("ui.inventory.wearers_of") % _game.content.display_name(def)
	var keys: Array = []
	for id: int in _game.store.items:
		var entry: Dictionary = _game.store.items[id]
		if entry.get("def", "") == _def and entry.get("equipped_by") != null:
			keys.append(id)
	keys.sort()
	_list.show_cards(keys, _signature, _card)
	if keys.is_empty():
		_list.add_child(ItemFormat.text_label(tr("ui.inventory.empty"), UiStyle.MUTED))


func _wearer_of(id: int) -> int:
	var entry: Dictionary = _game.store.items[id]
	return entry.get("equipped_by")


func _signature(id: int) -> String:
	var wearer: int = _wearer_of(id)
	return "%d %s" % [wearer, _game.store.fallen.has(wearer)]


func _card(id: int) -> PanelContainer:
	var wearer: int = _wearer_of(id)
	var fallen: bool = _game.store.fallen.has(wearer)
	var name: String = ItemFormat.resident_name(_game.store, wearer)
	var key: String = "ui.inventory.held_by_fallen" if fallen else "ui.inventory.worn_by"
	var lines: Array = [ItemFormat.text_label(tr(key) % name)]
	var actions: Array = []
	if not fallen:
		var off: Button = UiStyle.button("ui.inventory.unequip")
		var slot: String = _game.content.equipment.item(_def).get("kind", "")
		off.pressed.connect(take_off.bind(wearer, slot))
		actions.append(off)
	return ItemFormat.card(null, lines, actions)


func _concerns(changes: Dictionary) -> bool:
	for key: String in ["items", "removed_items", "fallen", "removed_fallen"]:
		var entries: Array = changes.get(key, [])
		if not entries.is_empty():
			return true
	return false
