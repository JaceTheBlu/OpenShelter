class_name TouchScroll
extends ScrollContainer
## A list scrolled with the finger (docs/ROADMAP.md T1.56): what is put in it lets the drag go
## up to the container (a button still presses on a tap: it is released as soon as the list
## moves). Sliders, fields and the drag handles of the items keep their own gesture.

## Distance a finger moves before the list scrolls, so that a tap stays a tap.
const DEADZONE: int = 12


func _init() -> void:
	scroll_deadzone = DEADZONE
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED


func _enter_tree() -> void:
	get_tree().node_added.connect(_on_node_added)
	for node: Node in find_children("*", "Control", true, false):
		_let_through(node)


func _exit_tree() -> void:
	get_tree().node_added.disconnect(_on_node_added)


## `true` if `control` keeps the gesture it is given.
static func keeps_gesture(control: Control) -> bool:
	return control is Slider or control is LineEdit or control is ItemDragHandle


func _on_node_added(node: Node) -> void:
	if is_ancestor_of(node):
		_let_through(node)


func _let_through(node: Node) -> void:
	if not node is Control or node is ScrollBar:
		return
	var control: Control = node
	if control.mouse_filter == Control.MOUSE_FILTER_STOP and not keeps_gesture(control):
		control.mouse_filter = Control.MOUSE_FILTER_PASS
