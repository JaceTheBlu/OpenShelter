extends GutTest
## Residents of the shelter view (T1.20): drawn in their room, walking, taken from a pool.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)


func test_starting_residents_are_in_the_entrance() -> void:
	var layer: ResidentLayer = _main.residents()
	assert_eq(layer.shown_count(), 6)
	var entrance: RoomView = _main.shelter().room_view(1)
	for id: int in range(3, 9):
		var view: ResidentView = layer.resident_view(id)
		assert_true(view.visible)
		assert_true(Rect2(entrance.position, entrance.size).has_point(view.position))


func test_assigned_resident_moves_to_its_room_and_walks_inside() -> void:
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(0.0)
	_main.residents().finish_journeys()
	var view: ResidentView = _main.residents().resident_view(3)
	var room: RoomView = _main.shelter().room_view(9)
	assert_eq(view.room_id, 9)
	var rect: Rect2 = Rect2(room.position, room.size)
	assert_true(rect.has_point(view.position))
	var start: float = view.position.x
	for i: int in 60:
		view.walk(0.1)
	assert_ne(view.position.x, start)
	assert_true(rect.has_point(view.position))


func test_views_are_reused_by_a_new_snapshot() -> void:
	_main._send_snapshot()
	assert_eq(_main.residents().created_count(), 6)
	assert_eq(_main.residents().shown_count(), 6)


func test_resident_under_a_point_is_found() -> void:
	var view: ResidentView = _main.residents().resident_view(3)
	var point: Vector2 = view.position + Vector2(0, -10)
	assert_ne(_main.residents().resident_at(point), -1)
	assert_eq(_main.residents().resident_at(Vector2(-500, -500)), -1)
