class_name ShelterCamera
extends Camera2D
## Camera of the cross-section view: drag to move, mouse wheel or pinch to zoom, kept inside the
## bounds of the grid (docs/ROADMAP.md T1.19).
##
## A press that does not move more than `DRAG_THRESHOLD` is a click (`clicked`). A press that
## `grab_started` accepts (a resident under the pointer, T1.24) is a grab: its moves and its
## release go to `grab_moved` and `grab_released` instead of moving the camera. A single touch
## arrives as mouse events (Godot's mouse emulation); two touches zoom.
##
## `focus_on` (T1.34) animates the camera to centre and zoom on a rectangle (a room) inside the part
## of the screen left free by a panel; `restore` goes back to the view before the first focus.

## Click (or tap) at `world_point`, without drag.
signal clicked(world_point: Vector2)
## A press on something grabbable was released without moving (a tap on a resident).
signal grab_tapped(world_point: Vector2)

const MIN_ZOOM: float = 0.35
const MAX_ZOOM: float = 2.0
const WHEEL_FACTOR: float = 1.1
## Distance in screen pixels beyond which a press becomes a drag.
const DRAG_THRESHOLD: float = 12.0
## Duration of the animation of `focus_on` and `restore`, in seconds.
const FOCUS_DURATION: float = 0.3
## Part of the free area that the focused rectangle fills at most.
const FOCUS_FILL: float = 0.7
## Speed at which a shake dies out, in screen pixels per second.
const SHAKE_DECAY: float = 24.0

## Area that the camera may show, in world coordinates.
var bounds: Rect2 = Rect2()
## Height of the top of the screen hidden by the HUD, in screen pixels.
var top_inset: float = 0.0
## Highest world point that the camera can always bring below `top_inset`: the airlock.
var keep_top: float = 0.0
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
## View before the first `focus_on` (`{"position", "zoom"}`), `{}` when not focused.
var _saved: Dictionary = {}
var _tween: Tween
## Amplitude of the shake under way, in screen pixels.
var _shake: float = 0.0
## The shake only moves the picture: local noise, never the game's.
var _noise: RandomNumberGenerator = RandomNumberGenerator.new()


func _ready() -> void:
	set_process(false)


## Shakes the view for a short moment, `strength` screen pixels at most; nothing in calm mode.
## A shake under way is not added to: the strongest wins.
func shake(strength: float) -> void:
	if Motion.calm():
		return
	_shake = maxf(_shake, strength)
	set_process(true)


## Amplitude of the shake under way, `0` at rest (for the tests).
func shaking() -> float:
	return _shake


func _process(delta: float) -> void:
	_shake = 0.0 if Motion.calm() else move_toward(_shake, 0.0, SHAKE_DECAY * delta)
	if _shake <= 0.0:
		offset = Vector2.ZERO
		set_process(false)
		return
	var jolt: Vector2 = Vector2(_noise.randf_range(-1, 1), _noise.randf_range(-1, 1))
	offset = jolt * _shake / zoom.x


## Sets the bounds and puts `top_left` (world coordinates) in the top-left corner of the view.
func frame(new_bounds: Rect2, top_left: Vector2) -> void:
	bounds = new_bounds
	zoom = Vector2.ONE
	position = top_left + _view_size() / 2.0
	# The first view shows `keep_top` under the HUD.
	position.y = minf(position.y, _highest_view() + _view_size().y / 2.0)
	_clamp()


## Sets the part of the screen hidden by the HUD at the top.
func set_top_inset(height: float) -> void:
	top_inset = height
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


## Animates the view to centre `rect` (world coordinates) in `free_area` (screen coordinates: the
## part of the screen that no panel hides) and to zoom on it, within the bounds. The view before
## the first focus is kept for `restore`.
func focus_on(rect: Rect2, free_area: Rect2) -> void:
	if _saved.is_empty():
		_saved = {"position": position, "zoom": zoom.x}
	var fill: Vector2 = free_area.size * FOCUS_FILL / rect.size.max(Vector2.ONE)
	var value: float = clampf(minf(fill.x, fill.y), MIN_ZOOM, MAX_ZOOM)
	var screen_center: Vector2 = get_viewport_rect().size / 2.0
	var target: Vector2 = rect.get_center() - (free_area.get_center() - screen_center) / value
	_animate(_clamped(target, value), value)


## Animates the view back to where it was before the first `focus_on`; nothing if not focused.
func restore() -> void:
	if _saved.is_empty():
		return
	var saved_position: Vector2 = _saved["position"]
	var saved_zoom: float = _saved["zoom"]
	_saved = {}
	_animate(saved_position, saved_zoom)


## `true` between `focus_on` and `restore`.
func is_focused() -> bool:
	return not _saved.is_empty()


## Ends the running animation at once (for the tests).
func skip_animation() -> void:
	if _tween != null and _tween.is_valid():
		_tween.custom_step(FOCUS_DURATION * 2.0)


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
	if _tween != null and _tween.is_valid():
		_tween.kill()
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
		if not _dragging and _touches.size() < 2:
			grab_tapped.emit(world)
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


## Top of the view that puts `keep_top` just under the HUD.
func _highest_view() -> float:
	return keep_top - top_inset / zoom.x


func _view_size() -> Vector2:
	return get_viewport_rect().size / zoom


## Keeps the view inside `bounds` (centred on them when they are smaller than the view).
func _clamp() -> void:
	position = _clamped(position, zoom.x)


## `at` moved so that the view at zoom `value` stays inside `bounds`.
func _clamped(at: Vector2, value: float) -> Vector2:
	if bounds.size == Vector2.ZERO:
		return at
	var half: Vector2 = get_viewport_rect().size / value / 2.0
	var result: Vector2 = at
	for axis: int in [0, 1]:
		var low: float = bounds.position[axis] + half[axis]
		# The view may go above the bounds so that the HUD never hides the airlock.
		if axis == 1:
			low = minf(low, keep_top - top_inset / value + half.y)
		var high: float = bounds.end[axis] - half[axis]
		if low > high:
			result[axis] = (bounds.position[axis] + bounds.end[axis]) / 2.0
		else:
			result[axis] = clampf(result[axis], low, high)
	return result


func _animate(target: Vector2, value: float) -> void:
	if _tween != null and _tween.is_valid():
		_tween.kill()
	_tween = create_tween().set_parallel(true)
	_tween.set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	_tween.tween_property(self, "position", target, FOCUS_DURATION)
	_tween.tween_property(self, "zoom", Vector2(value, value), FOCUS_DURATION)
