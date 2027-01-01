class_name DragCard
extends PanelContainer
## Card shown while a resident is dragged (docs/ROADMAP.md T1.30): its name and, over a room, the
## name of the room with the aptitude it uses and the value of the resident (`aptitude_fit` of
## the bridge); `extra` adds a line (the resident that a drop would swap, T1.32).

## Space between the card and the bottom of the screen (above the buttons of the HUD), in pixels.
const BOTTOM_MARGIN: float = 96.0

var _name: Label = UiStyle.label("")
var _sex: TextureRect = SexIcon.rect("female")
var _room: Label = UiStyle.label("")
var _fit: Label = UiStyle.label("")
var _extra: Label = UiStyle.label("")


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var column: VBoxContainer = VBoxContainer.new()
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var heading: HBoxContainer = HBoxContainer.new()
	heading.mouse_filter = Control.MOUSE_FILTER_IGNORE
	heading.add_child(_name)
	heading.add_child(_sex)
	column.add_child(heading)
	for label: Label in [_name, _room, _fit, _extra]:
		label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		if label != _name:
			column.add_child(label)
	_room.theme_type_variation = UiStyle.MUTED
	_extra.theme_type_variation = UiStyle.MUTED
	add_child(column)
	hide()


## Shows the card of resident `resident_id` of `game` over room `room_id` (`-1`: none), with an
## `extra` line if it is not empty.
func show_for(game: Main, resident_id: int, room_id: int, extra: String = "") -> void:
	var resident: Dictionary = game.store.residents.get(resident_id, {})
	_name.text = "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]
	_sex.texture = SexIcon.texture(str(resident.get("sex", "")))
	var rarity: String = resident.get("rarity", "")
	_name.add_theme_color_override("font_color", game.content.rarity_color(rarity))
	var room: Dictionary = game.store.rooms.get(room_id, {})
	_room.visible = not room.is_empty()
	_fit.visible = false
	if not room.is_empty():
		var def_id: String = room.get("def", "")
		_room.text = game.content.display_name(game.content.room_def(def_id))
		var fit: Dictionary = game.aptitude_fit(resident_id, room_id)
		_fit.text = FitFormat.text(game.content, fit)
		_fit.visible = not _fit.text.is_empty()
		_fit.add_theme_color_override("font_color", FitFormat.color(fit))
	_extra.text = extra
	_extra.visible = not extra.is_empty()
	reset_size()
	show()


## Keeps the card at the bottom centre of the screen, where it hides neither the dragged resident
## nor the room under it; `_screen_point` (the pointer) is not used for now.
func follow(_screen_point: Vector2) -> void:
	var screen: Vector2 = get_viewport_rect().size
	position = Vector2((screen.x - size.x) / 2.0, screen.y - size.y - BOTTOM_MARGIN)


## Text of the fit line, `""` when hidden (for the tests).
func fit_text() -> String:
	return _fit.text if visible and _fit.visible else ""


## Text of the extra line, `""` when hidden (for the tests).
func extra_text() -> String:
	return _extra.text if visible and _extra.visible else ""
