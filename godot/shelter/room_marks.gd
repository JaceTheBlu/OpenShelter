class_name RoomMarks
extends Node2D
## Marks of the life of a room over its view (T2.16): hearts that rise between two residents
## who court (R.14; a still one in reduced mode), and a badge while a radio waits for a free place.

const HEART: Color = Color(1.0, 0.42, 0.55)
const OUTLINE: Color = Color(0.08, 0.02, 0.05)
const HEART_RADIUS: float = 4.0
## Hearts rising at once, the height they rise and the time they take.
const HEARTS: int = 3
const RISE: float = 34.0
const RISE_SECONDS: float = 2.4
## Height above the bottom of the room where the hearts start (over the heads).
const START_ABOVE_FLOOR: float = 66.0
const FONT_SIZE: int = 14
const BADGE_TOP: float = 42.0

var _width: float = 0.0
var _height: float = 0.0
var _courting: bool = false
var _clock: float = 0.0
var _badge: Label = Label.new()


func _init() -> void:
	_badge.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_badge.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_badge.add_theme_font_size_override("font_size", FONT_SIZE)
	_badge.add_theme_color_override("font_color", UiStyle.ACCENT)
	_badge.add_theme_color_override("font_outline_color", Color.BLACK)
	_badge.add_theme_constant_override("outline_size", 6)
	_badge.clip_text = true
	_badge.hide()
	add_child(_badge)
	set_process(false)


## Shows the marks of a room of `room_size` pixels.
func show_marks(room_size: Vector2, courting: bool, waiting: bool) -> void:
	var width: float = room_size.x
	_width = width
	_height = room_size.y
	_courting = courting
	_badge.visible = waiting
	_badge.text = tr("ui.radio.badge")
	_badge.position = Vector2(0, BADGE_TOP)
	_badge.size = Vector2(width, FONT_SIZE + 6)
	set_process(courting and not Motion.reduced)
	queue_redraw()


## `true` while the heart is shown (for the tests).
func shows_heart() -> bool:
	return _courting


## Text of the waiting badge, `""` when hidden (for the tests).
func badge_text() -> String:
	return _badge.text if _badge.visible else ""


func _process(delta: float) -> void:
	_clock = fmod(_clock + delta / RISE_SECONDS, 1.0)
	queue_redraw()


func _draw() -> void:
	if not _courting:
		return
	var start: Vector2 = Vector2(_width / 2.0, _height - START_ABOVE_FLOOR)
	var count: int = 1 if Motion.reduced else HEARTS
	for index: int in count:
		var age: float = 0.35 if Motion.reduced else fmod(_clock + float(index) / HEARTS, 1.0)
		var sway: float = sin(age * TAU + index) * 7.0
		var at: Vector2 = start + Vector2(sway, -RISE * age)
		var fade: float = 1.0 - age * age
		var radius: float = HEART_RADIUS * (0.7 + 0.5 * age)
		_draw_heart(at, radius + 1.5, Color(OUTLINE, fade))
		_draw_heart(at, radius, Color(HEART, fade))


func _draw_heart(center: Vector2, radius: float, color: Color) -> void:
	var side: float = radius * 0.72
	draw_circle(center + Vector2(-side, 0), radius, color)
	draw_circle(center + Vector2(side, 0), radius, color)
	var tip: Vector2 = center + Vector2(0, radius * 2.0)
	var points: PackedVector2Array = [
		center + Vector2(-side - radius * 0.86, radius * 0.5),
		center + Vector2(side + radius * 0.86, radius * 0.5),
		tip,
	]
	draw_colored_polygon(points, color)
