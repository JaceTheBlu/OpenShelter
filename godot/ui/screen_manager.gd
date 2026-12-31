class_name ScreenManager
extends Control
## Opens and closes the screens of the interface (docs/ARCHITECTURE.md § 7): panels, dialogs,
## menus. Screens are stacked; a modal screen dims and blocks what is below it. The "back"
## action (`ui_cancel`: Escape, back button of Android) closes the top screen, or emits
## `back_on_empty` when no screen is open.

## A screen was closed.
signal screen_closed(screen: Control)
## The "back" action was used with no screen open.
signal back_on_empty

const DIM: Color = Color(0.0, 0.0, 0.0, 0.5)

## Screens open, from the bottom one to the top one.
var _stack: Array[Control] = []
## Dim background of each modal screen.
var _dims: Dictionary = {}


func _ready() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Opens `screen` on top of the others; a `modal` screen dims and blocks what is below.
func open(screen: Control, modal: bool = true) -> void:
	if modal:
		var dim: ColorRect = ColorRect.new()
		dim.color = DIM
		dim.set_anchors_preset(Control.PRESET_FULL_RECT)
		dim.mouse_filter = Control.MOUSE_FILTER_STOP
		add_child(dim)
		_dims[screen] = dim
	add_child(screen)
	_stack.append(screen)


## Closes `screen` (and frees it) if it is open.
func close(screen: Control) -> void:
	if not _stack.has(screen):
		return
	_stack.erase(screen)
	var dim: Node = _dims.get(screen)
	if dim != null:
		dim.queue_free()
		_dims.erase(screen)
	remove_child(screen)
	screen.queue_free()
	screen_closed.emit(screen)


## Closes the top screen, if any.
func close_top() -> void:
	var screen: Control = top()
	if screen != null:
		close(screen)


## Top screen, or `null`.
func top() -> Control:
	if _stack.is_empty():
		return null
	return _stack[_stack.size() - 1]


## Number of open screens.
func count() -> int:
	return _stack.size()


## First open screen whose script is `type` (a `class_name`), or `null`.
func find(type: Script) -> Control:
	for screen: Control in _stack:
		if screen.get_script() == type:
			return screen
	return null


func _unhandled_input(event: InputEvent) -> void:
	if not event.is_action_pressed("ui_cancel"):
		return
	get_viewport().set_input_as_handled()
	if _stack.is_empty():
		back_on_empty.emit()
	else:
		close_top()
