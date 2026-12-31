class_name TitleScreen
extends Control
## Title screen (docs/ROADMAP.md T1.45): Continue (if there is a save), New game, Options,
## Credits, and Quit on desktop, over a drawing of the surface and of rooms of the loaded packs.
## It emits what was chosen; `Main` does it. "Back" does not close it.

signal continue_chosen
signal new_chosen
signal options_chosen
signal credits_chosen
signal quit_chosen

const SKY_TOP: Color = Color(0.09, 0.12, 0.24)
const SKY_LOW: Color = Color(0.86, 0.52, 0.4)
const HILLS: Color = Color(0.17, 0.16, 0.26)
const SURFACE: Color = Color(0.25, 0.36, 0.2)
const GROUND: Color = Color(0.17, 0.12, 0.11)
const GROUND_DEEP: Color = Color(0.07, 0.05, 0.07)
const BUTTON_SIZE: Vector2 = Vector2(300, 54)
const ROOM_SCALE: float = 1.25
## Room types drawn, among those of the packs in identifier order.
const PICKS: Array[int] = [2, 5, 3, 0]

var _content: Content
var _buttons: Dictionary = {}
var _column: VBoxContainer = VBoxContainer.new()
var _message: Label = UiStyle.label("", UiStyle.MUTED)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	set_meta(ScreenManager.STICKY, true)
	var center: CenterContainer = CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	_column.add_theme_constant_override("separation", 10)
	var title: Label = UiStyle.label("OpenShelter", UiStyle.HERO)
	title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	var tagline: Label = UiStyle.label("ui.title.tagline")
	for label: Label in [title, tagline, _message]:
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		_column.add_child(label)
	_message.add_theme_color_override("font_color", UiStyle.ALERT)
	center.add_child(_column)
	add_child(center)


## Shows the menu for the loaded `content`; `has_save` offers to continue, `error` (translated)
## says why the last attempt to do so failed.
func show_menu(content: Content, has_save: bool, error: String = "") -> void:
	_content = content
	_message.text = error
	_message.visible = not error.is_empty()
	if has_save:
		_add_button("continue", continue_chosen, UiStyle.PRIMARY)
	_add_button("new", new_chosen, &"" if has_save else UiStyle.PRIMARY)
	_add_button("options", options_chosen)
	_add_button("credits", credits_chosen)
	if not OS.has_feature("mobile"):
		_add_button("quit", quit_chosen)
	queue_redraw()


## Actions offered, from top to bottom (for the tests).
func actions() -> Array:
	return _buttons.keys()


## Presses the button of `action` (`continue`, `new`, `options`, `credits`, `quit`).
func press(action: String) -> void:
	var button: Button = _buttons.get(action)
	if button != null:
		button.pressed.emit()


func _add_button(action: String, chosen: Signal, variation: StringName = &"") -> void:
	var button: Button = UiStyle.button("ui.title." + action, variation)
	button.custom_minimum_size = BUTTON_SIZE
	button.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	button.pressed.connect(chosen.emit)
	_column.add_child(button)
	_buttons[action] = button


func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED:
		queue_redraw()


func _draw() -> void:
	var horizon: float = size.y * 0.56
	_draw_band(0.0, horizon, SKY_TOP, SKY_LOW)
	var random: RandomNumberGenerator = RandomNumberGenerator.new()
	random.seed = 7
	for index: int in 70:
		var star: Vector2 = Vector2(random.randf() * size.x, random.randf() * horizon * 0.55)
		draw_circle(star, random.randf_range(0.6, 1.8), Color(1, 1, 1, random.randf() * 0.7))
	var hills: PackedVector2Array = [Vector2(0, horizon)]
	for index: int in 12:
		var x: float = size.x * index / 11.0
		hills.append(Vector2(x, horizon - 36.0 - 48.0 * absf(sin(index * 2.3))))
	hills.append(Vector2(size.x, horizon))
	draw_colored_polygon(hills, HILLS)
	_draw_band(horizon, size.y, GROUND, GROUND_DEEP)
	draw_rect(Rect2(0, horizon - 8, size.x, 12), SURFACE)
	_draw_rooms(horizon)


func _draw_band(top: float, bottom: float, from: Color, to: Color) -> void:
	var corners: PackedVector2Array = [
		Vector2(0, top), Vector2(size.x, top), Vector2(size.x, bottom), Vector2(0, bottom)
	]
	draw_polygon(corners, PackedColorArray([from, from, to, to]))


## Lit rooms of the packs on both sides, below the surface, dimmed behind the menu.
func _draw_rooms(horizon: float) -> void:
	if _content == null:
		return
	var textures: Array[Texture2D] = []
	for def: Dictionary in _content.room_defs():
		var id: String = def.get("id", "")
		var texture: Texture2D = _content.room_texture(id, 1, 1)
		if texture != null:
			textures.append(texture)
	if textures.is_empty():
		return
	var room: Vector2 = Vector2(192, 128) * ROOM_SCALE
	for index: int in 4:
		var row: int = index % 2
		var x: float = 32.0 + row * 48.0 if index < 2 else size.x - room.x - 32.0 - row * 48.0
		var at: Vector2 = Vector2(x, horizon + 24.0 + row * (room.y + 8.0))
		draw_texture_rect(
			textures[(index * 2 + 1) % textures.size()],
			Rect2(at, room),
			false,
			Color(0.8, 0.8, 0.85)
		)
