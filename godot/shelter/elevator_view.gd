class_name ElevatorView
extends Node2D
## One elevator cell of the cross-section view: a shaft with its cabin rails (no sprite in the
## packs for it).

const SHAFT: Color = Color(0.13, 0.15, 0.19)
const CABLE: Color = Color(0.45, 0.48, 0.52)
const CABIN: Color = Color(0.62, 0.45, 0.2)
const WINDOW: Color = Color(1.0, 0.88, 0.55)
const RAIL: Color = Color(0.55, 0.58, 0.62)
const BORDER: Color = Color(0.05, 0.06, 0.07)
const RAIL_INSET: float = 10.0

## Draws a still cabin (the thumbnail of the build carousel); in the shelter, `Journeys` draws
## the moving cabin of the shaft.
var with_cabin: bool = true
## Identifier of the elevator shown.
var elevator_id: int = 0
## Size in pixels (one cell).
var size: Vector2 = Vector2.ZERO


## Places the elevator `elevator` (`{"id", "floor", "column"}`), `cell` being the cell size.
func show_elevator(elevator: Dictionary, cell: Vector2) -> void:
	elevator_id = elevator.get("id", 0)
	var column: int = elevator.get("column", 0)
	var floor_index: int = elevator.get("floor", 0)
	position = Vector2(column * cell.x, floor_index * cell.y)
	size = cell
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), SHAFT)
	for x: float in [RAIL_INSET, size.x - RAIL_INSET]:
		draw_line(Vector2(x, 0), Vector2(x, size.y), RAIL, 4.0)
		for step: int in 8:
			var y: float = 8.0 + step * size.y / 8.0
			draw_line(Vector2(x - 4, y), Vector2(x + 4, y), RAIL, 2.0)
	if with_cabin:
		_draw_cabin()
	draw_rect(Rect2(Vector2.ZERO, size), BORDER, false, 2.0)


func _draw_cabin() -> void:
	draw_line(Vector2(size.x / 2.0, 0), Vector2(size.x / 2.0, size.y - 62), CABLE, 2.0)
	var cabin: Rect2 = Rect2(RAIL_INSET + 4, size.y - 62, size.x - 2 * RAIL_INSET - 8, 52)
	draw_rect(cabin, CABIN)
	draw_rect(cabin, BORDER, false, 2.0)
	draw_rect(Rect2(cabin.position + Vector2(6, 8), Vector2(cabin.size.x - 12, 18)), WINDOW)
