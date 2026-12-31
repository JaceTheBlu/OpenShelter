class_name ShelterCamera
extends Camera2D
## Camera of the cross-section view: drag to move, mouse wheel or pinch to zoom, kept inside the
## bounds of the grid (docs/ROADMAP.md T1.19).
##
## A press that does not move more than `DRAG_THRESHOLD` is a click (`clicked`). A press that
## `grab_started` accepts (a resident under the pointer, T1.24) is a grab: its moves and its
## release go to `grab_moved` and `grab_released` instead of moving the camera. A single touch
## arrives as mouse events (Godot's mouse emulation); two touches zoom.

## Click (or tap) at `world_point`, without drag.
signal clicked(world_point: Vector2)

const MIN_ZOOM: float = 0.35
const MAX_ZOOM: float = 2.0
const WHEEL_FACTOR: float = 1.1
## Distance in screen pixels beyond which a press becomes a drag.
const DRAG_THRESHOLD: float = 12.0

## Area that the camera may show, in world coordinates.
var bounds: Rect2 = Rect2()
## `func(world_point: Vector2) -> bool`: `true` if the press starts a grab.
var grab_started: Callable
## `func(world_point: Vector2) -> void`: the grabbed object follows the pointer.
var grab_moved: Callable
## `func(world_point: Vector2) -> void`: the grab ends at `world_point`.
var grab_released: Callable

var _pressed: bool = false
var _dragging: bool = false
var _grabbing: bool = false
var _press_position: Vector2 = Vector2.ZERO
## Screen positions of the current touches, by index.
var _touches: Dictionary = {}


## Sets the bounds and puts `top_left` (world coordinates) in the top-left corner of the view.
func frame(new_bounds: Rect2, top_left: Vector2) -> void:
	bounds = new_bounds
	zoom = Vector2.ONE
	position = top_left + _view_size() / 2.0
	_clamp()


## Moves the view by `screen_delta` pixels of the screen (the content follows the pointer).
func pan_by(screen_delta: Vector2) -> void:
	position -= screen_delta / zoom
	_clamp()


## Multiplies the zoom by `factor` (bounded), keeping the point under `screen_point` in place.
func zoom_at(factor: float, screen_point: Vector2) -> void:
	var before: Vector2 = screen_to_world(screen_point)
	var value: float = clampf(zoom.x * factor, MIN_ZOOM, MAX_ZOOM)
	zoom = Vector2(value, value)
	position += before - screen_to_world(screen_point)
	_clamp()


## World position under the screen point `screen_point`.
func screen_to_world(screen_point: Vector2) -> Vector2:
	return position + (screen_point - get_viewport_rect().size / 2.0) / zoom


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventScreenTouch or event is InputEventScreenDrag:
		_touch_input(event)
	elif event is InputEventMagnifyGesture:
		var gesture: InputEventMagnifyGesture = event
		zoom_at(gesture.factor, gesture.position)
	elif event is InputEventMouseButton:
		var button: InputEventMouseButton = event
		_button_input(button)
	elif event is InputEventMouseMotion:
		var motion: InputEventMouseMotion = event
		_motion_input(motion.position, motion.relative)


func _button_input(button: InputEventMouseButton) -> void:
	if button.button_index == MOUSE_BUTTON_WHEEL_UP and button.pressed:
		zoom_at(WHEEL_FACTOR, button.position)
	elif button.button_index == MOUSE_BUTTON_WHEEL_DOWN and button.pressed:
		zoom_at(1.0 / WHEEL_FACTOR, button.position)
	elif button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			_press(button.position)
		else:
			_release(button.position)


func _press(screen_point: Vector2) -> void:
	_pressed = true
	_dragging = false
	_press_position = screen_point
	var world: Vector2 = screen_to_world(screen_point)
	_grabbing = grab_started.is_valid() and grab_started.call(world)


func _motion_input(screen_point: Vector2, relative: Vector2) -> void:
	if not _pressed or _touches.size() > 1:
		return
	if not _dragging and screen_point.distance_to(_press_position) > DRAG_THRESHOLD:
		_dragging = true
		relative = screen_point - _press_position
	if not _dragging:
		return
	if _grabbing:
		grab_moved.call(screen_to_world(screen_point))
	else:
		pan_by(relative)


func _release(screen_point: Vector2) -> void:
	if not _pressed:
		return
	_pressed = false
	var world: Vector2 = screen_to_world(screen_point)
	if _grabbing:
		_grabbing = false
		grab_released.call(world)
	elif not _dragging and _touches.size() < 2:
		clicked.emit(world)
	_dragging = false


## Two touches zoom by the change of their distance; the emulated mouse cannot pan meanwhile.
func _touch_input(event: InputEvent) -> void:
	var before: float = _touch_distance()
	if event is InputEventScreenTouch:
		var touch: InputEventScreenTouch = event
		if touch.pressed:
			_touches[touch.index] = touch.position
		else:
			_touches.erase(touch.index)
		if _touches.size() > 1:
			_dragging = true
		return
	var drag: InputEventScreenDrag = event
	_touches[drag.index] = drag.position
	var after: float = _touch_distance()
	if before > 0.0 and after > 0.0:
		zoom_at(after / before, _touch_center())


func _touch_distance() -> float:
	if _touches.size() < 2:
		return 0.0
	var points: Array = _touches.values()
	var first: Vector2 = points[0]
	var second: Vector2 = points[1]
	return first.distance_to(second)


func _touch_center() -> Vector2:
	var points: Array = _touches.values()
	var first: Vector2 = points[0]
	var second: Vector2 = points[1]
	return (first + second) / 2.0


func _view_size() -> Vector2:
	return get_viewport_rect().size / zoom


## Keeps the view inside `bounds` (centred on them when they are smaller than the view).
func _clamp() -> void:
	if bounds.size == Vector2.ZERO:
		return
	var half: Vector2 = _view_size() / 2.0
	for axis: int in [0, 1]:
		var low: float = bounds.position[axis] + half[axis]
		var high: float = bounds.end[axis] - half[axis]
		if low > high:
			position[axis] = (bounds.position[axis] + bounds.end[axis]) / 2.0
		else:
			position[axis] = clampf(position[axis], low, high)
