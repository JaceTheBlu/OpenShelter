class_name MapView
extends Control
## The places of the map (docs/ROADMAP.md T4.16): one button per location at its position of the
## packs (`map`, from 0 to 100). Choosing a place keeps its quests only; choosing it again
## shows them all.

## The chosen place changed (`""`: every place).
signal place_chosen(location: String)

const MARKER: Vector2 = Vector2(56, 56)
const GROUND: Color = Color(0.17, 0.14, 0.11)
const GRID: Color = Color(1.0, 0.92, 0.75, 0.07)
const GRID_STEP: float = 48.0
const NAME_SIZE: int = 15

var chosen: String = ""

var _buttons: Dictionary = {}
var _positions: Dictionary = {}
var _names: Dictionary = {}


func _init() -> void:
	clip_contents = true


## One marker per location of `game`.
func show_places(game: Main) -> void:
	for def: Dictionary in game.content.outside.places():
		var id: String = def.get("id", "")
		var button: Button = UiStyle.button("")
		button.custom_minimum_size = MARKER
		button.size = MARKER
		button.icon = game.content.icon(def)
		button.expand_icon = true
		button.toggle_mode = true
		button.pressed.connect(choose.bind(id))
		add_child(button)
		_buttons[id] = button
		var at: Array = def.get("map", [50, 50])
		var across: float = at[0]
		var down: float = at[1]
		_positions[id] = Vector2(across, down) / 100.0
		_names[id] = game.content.display_name(def)
	resized.connect(_place_markers)
	_place_markers()


## Chooses the place `location`, or every place if it was already chosen.
func choose(location: String) -> void:
	chosen = "" if chosen == location else location
	for id: String in _buttons:
		var button: Button = _buttons[id]
		button.set_pressed_no_signal(id == chosen)
	queue_redraw()
	place_chosen.emit(chosen)


## Marker of `location`, or `null` (for the tests).
func marker(location: String) -> Button:
	return _buttons.get(location)


func _place_markers() -> void:
	# The names are written under the markers, inside the map.
	var room: Vector2 = size - MARKER - Vector2(72, NAME_SIZE + 10)
	for id: String in _buttons:
		var button: Button = _buttons[id]
		var at: Vector2 = _positions[id]
		button.position = Vector2(36, 4) + at * room.max(Vector2.ZERO)
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), GROUND)
	var x: float = GRID_STEP
	while x < size.x:
		draw_line(Vector2(x, 0), Vector2(x, size.y), GRID)
		x += GRID_STEP
	var y: float = GRID_STEP
	while y < size.y:
		draw_line(Vector2(0, y), Vector2(size.x, y), GRID)
		y += GRID_STEP
	var font: Font = get_theme_default_font()
	for id: String in _buttons:
		var button: Button = _buttons[id]
		var text: String = _names[id]
		var width: float = font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_SIZE).x
		var at: Vector2 = button.position + Vector2((MARKER.x - width) / 2.0, MARKER.y + NAME_SIZE)
		var color: Color = UiStyle.ACCENT if id == chosen else UiStyle.TEXT_MUTED
		draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_SIZE, color)
