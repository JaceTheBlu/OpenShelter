class_name PlacementLayer
extends Node2D
## Valid places of the building being placed (docs/ROADMAP.md T1.22): one framed box per cell
## given by the bridge (`room_build_options` or `elevator_build_options`), `width` cells wide.

const FILL: Color = Color(0.35, 0.9, 0.45, 0.35)
const FRAME: Color = Color(0.6, 1.0, 0.65, 0.95)
const PLUS: Color = Color(1.0, 1.0, 1.0, 0.9)

var _cells: Array = []
var _width: int = 1
var _cell_size: Vector2 = Vector2.ONE


## Shows the boxes of `cells` (`[{"column", "floor"}]`), each `width` cells wide.
func show_cells(cells: Array, width: int, cell_size: Vector2) -> void:
	_cells = cells
	_width = width
	_cell_size = cell_size
	visible = true
	queue_redraw()


## Hides the boxes.
func clear() -> void:
	_cells = []
	visible = false
	queue_redraw()


## Number of boxes shown.
func cell_count() -> int:
	return _cells.size()


## Cell (`{"column", "floor"}`) of the box under `point`, or `{}`.
func cell_at(point: Vector2) -> Dictionary:
	for cell: Dictionary in _cells:
		if _rect(cell).has_point(point):
			return cell
	return {}


func _draw() -> void:
	for cell: Dictionary in _cells:
		var rect: Rect2 = _rect(cell).grow(-4.0)
		draw_rect(rect, FILL)
		draw_rect(rect, FRAME, false, 3.0)
		var center: Vector2 = rect.get_center()
		draw_line(center - Vector2(14, 0), center + Vector2(14, 0), PLUS, 4.0)
		draw_line(center - Vector2(0, 14), center + Vector2(0, 14), PLUS, 4.0)


func _rect(cell: Dictionary) -> Rect2:
	var column: int = cell.get("column", 0)
	var floor_index: int = cell.get("floor", 0)
	var origin: Vector2 = Vector2(column * _cell_size.x, floor_index * _cell_size.y)
	return Rect2(origin, Vector2(_width * _cell_size.x, _cell_size.y))
