extends GutTest
## Camera of the shelter view (T1.19): drag, wheel and pinch zoom, bounds of the grid, click.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main
var _camera: ShelterCamera


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_camera = _main.camera()


func test_camera_starts_inside_the_bounds_of_the_grid() -> void:
	var bounds: Rect2 = _main.shelter().view_bounds()
	assert_eq(_camera.bounds, bounds)
	assert_true(bounds.has_point(_camera.position))
	assert_eq(_camera.zoom, Vector2.ONE)


func test_drag_moves_the_view_and_stays_in_the_bounds() -> void:
	var start: Vector2 = _camera.position
	_button(MOUSE_BUTTON_LEFT, true, Vector2(600, 400))
	_motion(Vector2(500, 300), Vector2(-100, -100))
	_button(MOUSE_BUTTON_LEFT, false, Vector2(500, 300))
	assert_gt(_camera.position.x, start.x)
	assert_gt(_camera.position.y, start.y)
	_camera.pan_by(Vector2(100000, 100000))
	var half: Vector2 = _camera.get_viewport_rect().size / 2.0 / _camera.zoom
	assert_almost_eq(_camera.position.x, _camera.bounds.position.x + half.x, 0.01)
	assert_almost_eq(_camera.position.y, _camera.bounds.position.y + half.y, 0.01)


func test_wheel_and_pinch_zoom_within_limits() -> void:
	_button(MOUSE_BUTTON_WHEEL_UP, true, Vector2(300, 300))
	assert_almost_eq(_camera.zoom.x, ShelterCamera.WHEEL_FACTOR, 0.001)
	for i: int in 50:
		_camera.zoom_at(2.0, Vector2(300, 300))
	assert_almost_eq(_camera.zoom.x, ShelterCamera.MAX_ZOOM, 0.001)
	var gesture: InputEventMagnifyGesture = InputEventMagnifyGesture.new()
	gesture.factor = 0.5
	gesture.position = Vector2(300, 300)
	_camera._unhandled_input(gesture)
	assert_almost_eq(_camera.zoom.x, ShelterCamera.MAX_ZOOM / 2.0, 0.001)
	_touch(0, true, Vector2(100, 100))
	_touch(1, true, Vector2(200, 100))
	var drag: InputEventScreenDrag = InputEventScreenDrag.new()
	drag.index = 1
	drag.position = Vector2(150, 100)
	_camera._unhandled_input(drag)
	assert_almost_eq(_camera.zoom.x, ShelterCamera.MAX_ZOOM / 4.0, 0.001)


func test_press_without_drag_is_a_click_on_a_room() -> void:
	watch_signals(GameEvents)
	# The entrance is in the top-left corner of the grid, the world origin.
	var screen: Vector2 = (Vector2(20, 20) - _camera.position) * _camera.zoom
	screen += _camera.get_viewport_rect().size / 2.0
	_button(MOUSE_BUTTON_LEFT, true, screen)
	_button(MOUSE_BUTTON_LEFT, false, screen)
	assert_signal_emitted_with_parameters(GameEvents.room_selected, [1])


func _button(index: MouseButton, pressed: bool, at: Vector2) -> void:
	var event: InputEventMouseButton = InputEventMouseButton.new()
	event.button_index = index
	event.pressed = pressed
	event.position = at
	_camera._unhandled_input(event)


func _motion(at: Vector2, relative: Vector2) -> void:
	var event: InputEventMouseMotion = InputEventMouseMotion.new()
	event.position = at
	event.relative = relative
	_camera._unhandled_input(event)


func _touch(index: int, pressed: bool, at: Vector2) -> void:
	var event: InputEventScreenTouch = InputEventScreenTouch.new()
	event.index = index
	event.pressed = pressed
	event.position = at
	_camera._unhandled_input(event)
