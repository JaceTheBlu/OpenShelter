class_name AssignDialog
extends CenterContainer
## Choice of the room of a resident, opened from the list of the residents (docs/ROADMAP.md
## T1.31): one button per room where the assignment is possible now (`assignment_options` of the
## bridge, best fit first), with its places, the aptitude it uses and the value of the resident;
## "Unassign" if the resident has a room. A choice sends `assign_resident` and closes the dialog.
## The full rooms where a swap is possible follow (T1.32, `swap_preview`), with the resident who
## would leave, best fit first; a choice sends `swap_resident`.

## Most room buttons shown at once (the list scrolls beyond).
const LIST_HEIGHT: float = 380.0

var resident_id: int = -1

var _game: Main
var _screens: ScreenManager
var _title: Label = UiStyle.label("", UiStyle.TITLE)
var _sex_icon: TextureRect = SexIcon.rect("female")
var _rooms: VBoxContainer = VBoxContainer.new()
var _unassign: Button = UiStyle.button("ui.assign.unassign")
## Per room identifier, its button (for the tests).
var _buttons: Dictionary = {}


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	var heading: HBoxContainer = HBoxContainer.new()
	heading.add_theme_constant_override("separation", 10)
	heading.add_child(_title)
	heading.add_child(_sex_icon)
	column.add_child(heading)
	column.add_child(UiStyle.label("ui.assign.choose"))
	var scroll: ScrollContainer = TouchScroll.new()
	scroll.custom_minimum_size = Vector2(560, LIST_HEIGHT)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_rooms.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rooms.add_theme_constant_override("separation", 8)
	scroll.add_child(_rooms)
	column.add_child(scroll)
	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_END
	row.add_theme_constant_override("separation", 12)
	_unassign.pressed.connect(_choose.bind(-1, false))
	row.add_child(_unassign)
	var cancel: Button = UiStyle.button("ui.common.cancel")
	cancel.pressed.connect(_close)
	row.add_child(cancel)
	column.add_child(row)
	panel.add_child(column)
	add_child(panel)


## Opens the choice for resident `id` of `game` in `screens`.
func show_for(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_screens = screens
	resident_id = id
	var resident: Dictionary = game.store.residents.get(id, {})
	_title.text = "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]
	_sex_icon.texture = SexIcon.texture(str(resident.get("sex", "")))
	_unassign.visible = resident.get("room") != null
	var options: Variant = game.ask("assignment_options", {"resident": id})
	if options is Array:
		var entries: Array = options
		for option: Dictionary in entries:
			_add_room(option)
	_add_swaps()
	if _buttons.is_empty():
		_rooms.add_child(UiStyle.label("ui.assign.no_room"))
	screens.open(self)


## Rooms offered, in the order shown (for the tests).
func offered_rooms() -> Array[int]:
	var rooms: Array[int] = []
	for id: int in _buttons:
		rooms.append(id)
	return rooms


## Text of the button of room `room_id` (for the tests).
func room_text(room_id: int) -> String:
	var button: Button = _buttons.get(room_id)
	return button.text if button != null else ""


## Presses the button of room `room_id`, `-1`: "Unassign" (for the tests).
func press(room_id: int) -> void:
	if room_id < 0:
		_unassign.pressed.emit()
		return
	var button: Button = _buttons.get(room_id)
	if button != null:
		button.pressed.emit()


## Adds the full rooms where `swap_resident` would be accepted, best fit first.
func _add_swaps() -> void:
	var swaps: Array[Dictionary] = []
	for room_id: int in _game.store.rooms:
		if _buttons.has(room_id):
			continue
		var swap: Dictionary = SwapFormat.preview(_game, resident_id, room_id)
		if swap.is_empty():
			continue
		var option: Dictionary = _game.aptitude_fit(resident_id, room_id)
		option["room"] = room_id
		option["swap"] = swap
		var room: Dictionary = _game.store.rooms[room_id]
		var residents: Array = room.get("residents", [])
		option["residents"] = residents.size()
		option["capacity"] = room.get("capacity", 0)
		swaps.append(option)
	swaps.sort_custom(_better_fit)
	for option: Dictionary in swaps:
		_add_room(option)


func _better_fit(first: Dictionary, second: Dictionary) -> bool:
	var a: Variant = first.get("value")
	var b: Variant = second.get("value")
	var value_a: int = a if a is int else -1
	var value_b: int = b if b is int else -1
	if value_a != value_b:
		return value_a > value_b
	var room_a: int = first.get("room", 0)
	var room_b: int = second.get("room", 0)
	return room_a < room_b


func _add_room(option: Dictionary) -> void:
	var room_id: int = option.get("room", -1)
	var room: Dictionary = _game.store.rooms.get(room_id, {})
	var def_id: String = room.get("def", "")
	var floor_index: int = room.get("floor", 0)
	var text: String = (
		tr("ui.assign.room")
		% [_game.content.display_name(_game.content.room_def(def_id)), floor_index + 1]
	)
	var residents: int = option.get("residents", 0)
	var capacity: int = option.get("capacity", 0)
	text += "  " + tr("ui.assign.places") % [residents, capacity]
	var fit_text: String = FitFormat.text(_game.content, option)
	if not fit_text.is_empty():
		text += "  —  " + fit_text
	var swap: Dictionary = option.get("swap", {})
	if not swap.is_empty():
		text += "\n" + SwapFormat.text(_game, swap)
	var button: Button = UiStyle.button("")
	button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.text = text
	if not fit_text.is_empty():
		button.add_theme_color_override("font_color", FitFormat.color(option))
		button.add_theme_color_override("font_hover_color", FitFormat.color(option))
	button.pressed.connect(_choose.bind(room_id, not swap.is_empty()))
	_rooms.add_child(button)
	_buttons[room_id] = button


func _choose(room_id: int, swap: bool = false) -> void:
	var command: Dictionary = {"type": "assign_resident", "resident": resident_id, "room": null}
	if swap:
		command["type"] = "swap_resident"
	if room_id >= 0:
		command["room"] = room_id
	_game.send_command(command)
	_close()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
