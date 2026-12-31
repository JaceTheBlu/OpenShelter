class_name BuildMenu
extends Control
## Build menu (docs/ROADMAP.md T1.22): the room types the player can build, with their cost and
## unlocking, and the elevator; choosing one shows its valid places (`room_build_options` or
## `elevator_build_options` of the bridge), a click on one builds it.
##
## Costs, unlocking and valid places come from the bridge: nothing is computed here. A refused
## build is reported by `Main.send_command` (`GameEvents.command_failed`).

const PANEL_WIDTH: float = 360.0
const ELEVATOR: String = "elevator"

var _game: Main
var _shelter: ShelterView
var _toggle: Button = UiStyle.button("ui.build.open")
var _panel: PanelContainer = UiStyle.panel()
var _entries: VBoxContainer = VBoxContainer.new()
var _placing: PanelContainer = UiStyle.panel()
var _hint: Label = UiStyle.label("ui.build.choose_place")
## Room type being placed (`ELEVATOR` for an elevator); empty when nothing is placed.
var _pending: String = ""
## Per entry identifier, its button.
var _buttons: Dictionary = {}


func _ready() -> void:
	_toggle.custom_minimum_size = Vector2(160, 56)
	_toggle.set_anchors_and_offsets_preset(
		Control.PRESET_BOTTOM_LEFT, Control.PRESET_MODE_MINSIZE, 16
	)
	_toggle.pressed.connect(_on_toggle_pressed)
	add_child(_toggle)
	_build_panel()
	_build_placing_bar()
	GameEvents.changes_received.connect(_on_changes_received)


## Binds the menu to `game` and to the view where the places are shown.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	shelter.placement_chosen.connect(_on_placement_chosen)
	for def: Dictionary in game.content.room_defs():
		var buildable: bool = def.get("buildable", false)
		var id: String = def.get("id", "")
		if buildable:
			_add_entry(id)
	_add_entry(ELEVATOR)


## Opens or closes the list.
func toggle() -> void:
	_panel.visible = not _panel.visible
	if _panel.visible:
		_refresh()


## Starts placing room type `id` (`"elevator"` for an elevator): shows its valid places.
func choose(id: String) -> void:
	var options: Variant = _options(id)
	if not options is Dictionary:
		return
	var details: Dictionary = options
	_pending = id
	_panel.hide()
	_placing.show()
	var width: int = 1 if id == ELEVATOR else _game.content.rules.get("module_columns", 1)
	var cells: Array = details.get("cells", [])
	_shelter.show_placements(cells, width)


## Ends the placement without building.
func cancel() -> void:
	_pending = ""
	_placing.hide()
	_shelter.hide_placements()


## `true` if the entry `id` can be chosen (for the tests).
func is_entry_enabled(id: String) -> bool:
	var button: Button = _buttons.get(id)
	return button != null and not button.disabled


## Text of the entry `id` (for the tests).
func entry_text(id: String) -> String:
	var button: Button = _buttons.get(id)
	return button.text if button != null else ""


func _build_panel() -> void:
	_panel.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE)
	_panel.offset_top = 80
	_panel.offset_bottom = -88
	_panel.offset_left = 8
	_panel.custom_minimum_size.x = PANEL_WIDTH
	var column: VBoxContainer = VBoxContainer.new()
	column.add_child(UiStyle.label("ui.build.title", UiStyle.TITLE_SIZE))
	var scroll: ScrollContainer = ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_entries.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_entries)
	column.add_child(scroll)
	_panel.add_child(column)
	_panel.hide()
	add_child(_panel)


func _build_placing_bar() -> void:
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 16)
	row.add_child(_hint)
	var cancel_button: Button = UiStyle.button("ui.common.cancel")
	cancel_button.pressed.connect(cancel)
	row.add_child(cancel_button)
	_placing.add_child(row)
	_placing.set_anchors_and_offsets_preset(
		Control.PRESET_CENTER_BOTTOM, Control.PRESET_MODE_MINSIZE, 16
	)
	_placing.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_placing.hide()
	add_child(_placing)


func _add_entry(id: String) -> void:
	var button: Button = UiStyle.button("")
	button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.pressed.connect(choose.bind(id))
	if id != ELEVATOR:
		button.icon = _game.content.room_texture(id, 1, 1)
		button.expand_icon = false
		button.add_theme_constant_override("icon_max_width", 48)
	_entries.add_child(button)
	_buttons[id] = button


func _refresh() -> void:
	for id: String in _buttons:
		var button: Button = _buttons[id]
		var options: Variant = _options(id)
		if not options is Dictionary:
			button.hide()
			continue
		var details: Dictionary = options
		var cost: float = details.get("cost", 0.0)
		var unlocked: bool = details.get("unlocked", false)
		var affordable: bool = details.get("affordable", false)
		var text: String = tr("ui.build.entry") % [_entry_name(id), floori(cost)]
		if not unlocked:
			var def: Dictionary = _game.content.room_def(id)
			var population: int = def.get("unlock_population", 0)
			text += "\n" + tr("ui.build.locked") % population
		elif not affordable:
			text += "\n" + tr("ui.build.too_expensive")
		button.text = text
		button.disabled = not (unlocked and affordable)


func _entry_name(id: String) -> String:
	if id == ELEVATOR:
		return tr("ui.build.elevator")
	return _game.content.display_name(_game.content.room_def(id))


func _options(id: String) -> Variant:
	if id == ELEVATOR:
		return _game.ask("elevator_build_options")
	return _game.ask("room_build_options", {"def": id})


func _on_toggle_pressed() -> void:
	if not _pending.is_empty():
		cancel()
	toggle()


func _on_placement_chosen(cell: Dictionary) -> void:
	if _pending.is_empty():
		return
	var command: Dictionary = {"floor": cell.get("floor", 0), "column": cell.get("column", 0)}
	if _pending == ELEVATOR:
		command["type"] = "build_elevator"
	else:
		command["type"] = "build_room"
		command["def"] = _pending
	cancel()
	_game.send_command(command)


func _on_changes_received(changes: Dictionary) -> void:
	if not _panel.visible:
		return
	var rooms: Array = changes.get("rooms", [])
	var removed: Array = changes.get("removed_rooms", [])
	if not rooms.is_empty() or not removed.is_empty():
		_refresh()
