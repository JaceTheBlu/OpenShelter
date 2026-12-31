class_name RoomMarks
extends Node2D
## Marks of the life of a room over its view (T2.16): a heart at its ceiling while two residents
## court, and a badge while a radio waits for a free place.

const HEART: Color = Color(1.0, 0.42, 0.55)
const OUTLINE: Color = Color(0.08, 0.02, 0.05)
const HEART_RADIUS: float = 4.0
const FONT_SIZE: int = 14
const BADGE_TOP: float = 42.0

var _width: float = 0.0
var _courting: bool = false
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


## Shows the marks of a room `width` pixels wide.
func show_marks(width: float, courting: bool, waiting: bool) -> void:
	_width = width
	_courting = courting
	_badge.visible = waiting
	_badge.text = tr("ui.radio.badge")
	_badge.position = Vector2(0, BADGE_TOP)
	_badge.size = Vector2(width, FONT_SIZE + 6)
	queue_redraw()


## `true` while the heart is shown (for the tests).
func shows_heart() -> bool:
	return _courting


## Text of the waiting badge, `""` when hidden (for the tests).
func badge_text() -> String:
	return _badge.text if _badge.visible else ""


func _draw() -> void:
	if not _courting:
		return
	var center: Vector2 = Vector2(_width / 2.0, HEART_RADIUS + 2.0)
	_draw_heart(center, HEART_RADIUS + 2.0, OUTLINE)
	_draw_heart(center, HEART_RADIUS, HEART)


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
