class_name ElevatorView
extends Node2D
## One elevator cell of the cross-section view: a shaft with its cabin rails (no sprite in the
## packs for it).

const SHAFT: Color = Color(0.22, 0.24, 0.27)
const RAIL: Color = Color(0.55, 0.58, 0.62)
const BORDER: Color = Color(0.05, 0.06, 0.07)
const RAIL_INSET: float = 10.0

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
	draw_line(Vector2(RAIL_INSET, 0), Vector2(RAIL_INSET, size.y), RAIL, 3.0)
	draw_line(Vector2(size.x - RAIL_INSET, 0), Vector2(size.x - RAIL_INSET, size.y), RAIL, 3.0)
	draw_rect(Rect2(Vector2.ZERO, size), BORDER, false, 2.0)
