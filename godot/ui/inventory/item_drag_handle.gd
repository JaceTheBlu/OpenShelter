class_name ItemDragHandle
extends CenterContainer
## The icon of an item of the inventory that can be dragged on a resident (docs/ROADMAP.md
## T1.54). Pressing it, with the mouse or a finger, hands the gesture to `ItemDrag`; the rest of
## the card keeps scrolling the list.

const SIZE: Vector2 = Vector2(56, 56)

var item: int = -1

var _drag: ItemDrag
var _source: Control


func _init(drag: ItemDrag, source: Control, id: int, icon: Control) -> void:
	_drag = drag
	_source = source
	item = id
	custom_minimum_size = SIZE
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_STOP
	mouse_default_cursor_shape = Control.CURSOR_DRAG
	icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(icon)


func _gui_input(event: InputEvent) -> void:
	if not event is InputEventMouseButton:
		return
	var button: InputEventMouseButton = event
	if button.button_index == MOUSE_BUTTON_LEFT and button.pressed:
		_drag.press(item, _source, get_global_transform_with_canvas() * button.position)
		accept_event()
