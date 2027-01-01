class_name EquipmentSection
extends VBoxContainer
## Weapon, outfit and animal of a resident on its sheet (docs/ROADMAP.md T3.11 and T5.17): each
## slot with the item worn and its effect, a button to choose another one and one to take it off.

const SLOTS: Array[String] = ["weapon", "outfit", "pet"]

var _game: Main
var _screens: ScreenManager
var _resident: int = -1
var _labels: Dictionary = {}
var _rows: Dictionary = {}
var _choose: Dictionary = {}
var _remove: Dictionary = {}


func _init() -> void:
	add_theme_constant_override("separation", 4)
	for slot: String in SLOTS:
		var row: HBoxContainer = HBoxContainer.new()
		row.add_theme_constant_override("separation", 8)
		var label: Label = ItemFormat.text_label("")
		_labels[slot] = label
		row.add_child(label)
		var pick: Button = UiStyle.button("ui.equip.choose")
		pick.pressed.connect(choose.bind(slot))
		_choose[slot] = pick
		row.add_child(pick)
		var off: Button = UiStyle.button("ui.inventory.unequip")
		off.pressed.connect(remove.bind(slot))
		_remove[slot] = off
		row.add_child(off)
		_rows[slot] = row
		add_child(row)
	# The inventory opens above the sheet: an item can be dragged out of it on the sheet.
	var inventory: Button = UiStyle.button("ui.inventory.open")
	inventory.pressed.connect(open_inventory)
	inventory.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	add_child(inventory)


## Opens the inventory (T1.54).
func open_inventory() -> void:
	InventoryScreen.new().show_inventory(_game, _screens)


## Shows the equipment of the resident `resident` of `game`.
func show_for(game: Main, screens: ScreenManager, resident: Dictionary) -> void:
	_game = game
	_screens = screens
	_resident = resident.get("id", -1)
	visible = game.content.equipment.has_items()
	var child: bool = resident.get("stage", "") == "child"
	for slot: String in SLOTS:
		var row: Control = _rows[slot]
		row.visible = slot != "pet" or PetFormat.enabled(game.content)
		var label: Label = _labels[slot]
		var pick: Button = _choose[slot]
		var off: Button = _remove[slot]
		var worn: Variant = resident.get(slot)
		pick.disabled = child
		off.disabled = worn == null
		label.remove_theme_color_override("font_color")
		if worn == null:
			label.text = tr("ui.equip.empty_" + slot)
			continue
		var entry: Dictionary = game.store.items.get(worn, {})
		var def: Dictionary = game.content.equipment.item(str(entry.get("def", "")))
		var effect: String = ItemFormat.effect(game.content, def, entry.get("bonus"))
		label.text = "%s · %s" % [game.content.display_name(def), effect]
		var rarity: String = def.get("rarity", "")
		label.add_theme_color_override("font_color", game.content.rarity_color(rarity))


## Opens the choice of the item of `slot`.
func choose(slot: String) -> EquipDialog:
	var dialog: EquipDialog = EquipDialog.new()
	dialog.show_for_resident(_game, _screens, _resident, slot)
	return dialog


## Takes off the item of `slot`.
func remove(slot: String) -> void:
	_game.send_command({"type": "unequip_item", "resident": _resident, "slot": slot})


## Button `name` (`"choose"` or `"remove"`) of `slot` (for the tests).
func slot_button(name: String, slot: String) -> Button:
	return _choose[slot] if name == "choose" else _remove[slot]


## Text of `slot` (for the tests).
func slot_text(slot: String) -> String:
	var label: Label = _labels[slot]
	return label.text
