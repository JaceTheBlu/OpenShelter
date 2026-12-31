class_name BuildEffect
extends Node2D
## Construction or upgrade of a room (T1.42): a cover that lifts from the floor to the ceiling
## behind a scaffold, then a flash that fades. The room itself is not moved. Frees itself.

const DURATION: float = 0.9
const COVER: Color = Color(0.09, 0.08, 0.09, 0.95)
const POLE: Color = Color(0.93, 0.68, 0.24)
const PLANK: Color = Color(0.62, 0.45, 0.26)
const FLASH: Color = Color(1.0, 0.95, 0.7)
## Part of the duration during which the scaffold is up; the flash takes the rest.
const BUILDING: float = 0.75
const POLE_SPACING: float = 48.0

var _size: Vector2
var _progress: float = 0.0


func _init(size: Vector2 = Vector2.ZERO) -> void:
	_size = size


func _process(delta: float) -> void:
	_progress += delta / DURATION
	if _progress >= 1.0:
		queue_free()
	queue_redraw()


func _draw() -> void:
	if _progress >= BUILDING:
		var alpha: float = 0.7 * (1.0 - _progress) / (1.0 - BUILDING)
		draw_rect(Rect2(Vector2.ZERO, _size), Color(FLASH, maxf(alpha, 0.0)))
		return
	var ratio: float = _progress / BUILDING
	var edge: float = _size.y * (1.0 - ratio)
	draw_rect(Rect2(0, 0, _size.x, edge), COVER)
	var x: float = 6.0
	while x < _size.x:
		draw_line(Vector2(x, 0), Vector2(x, _size.y), POLE, 3.0)
		draw_line(Vector2(x, _size.y), Vector2(x + POLE_SPACING, edge), Color(POLE, 0.6), 2.0)
		x += POLE_SPACING
	for y: float in [edge, edge + 40.0]:
		if y < _size.y:
			draw_rect(Rect2(0, y, _size.x, 5), PLANK)
