class_name Portrait
extends Control
## A still picture of a resident, drawn like in the shelter.

const SIZE: Vector2 = Vector2(48, 64)
const ZOOM: float = 1.5


## Shows `resident` (a `Résident` of the snapshot).
func show_resident(resident: Dictionary, zoom: float = ZOOM) -> void:
	custom_minimum_size = SIZE * (zoom / ZOOM)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var view: ResidentView = ResidentView.new()
	view.bind(resident)
	view.show_state(resident)
	view.process_mode = Node.PROCESS_MODE_DISABLED
	view.position = Vector2(custom_minimum_size.x / 2.0, custom_minimum_size.y - 4.0)
	view.scale *= zoom
	add_child(view)
