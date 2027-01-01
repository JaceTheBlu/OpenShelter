extends GutTest
## Journeys of the residents (R.16): a change of room is walked, by an elevator between floors,
## and ends at its place; reduced animations move at once. Display only.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main
var _layer: ResidentLayer
var _journeys: Journeys


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_layer = _main.residents()
	_journeys = _layer.journeys()
	# The elevator of column 3 goes one floor down, with a generator beside it.
	_send({"type": "build_elevator", "floor": 1, "column": 3})
	_send({"type": "build_room", "def": "test:generator", "floor": 1, "column": 4})
	_journeys.set_process(false)


func after_each() -> void:
	Motion.reduced = false


func test_a_change_of_floor_goes_by_the_elevator() -> void:
	var view: ResidentView = _layer.resident_view(3)
	var start: Vector2 = view.position
	_assign_downstairs()
	assert_true(_journeys.is_travelling(3))
	assert_eq(view.position, start, "no teleport")
	var rides: Array = _journeys.legs_of(3).filter(
		func(leg: Dictionary) -> bool: return leg.has("ride")
	)
	assert_eq(rides, [{"ride": 3, "from": 0, "to": 1}])
	var ridden: bool = false
	var between: bool = false
	for step: int in 200:
		_journeys.advance(0.05)
		if view.travel == ResidentView.Travel.RIDE:
			ridden = true
			var feet: float = view.position.y
			between = between or (feet > 128.0 and feet < 240.0)
			assert_eq(_layer.resident_at(view.position + Vector2(0, -10)), 3, "selectable")
		if not _journeys.is_travelling(3):
			break
	assert_true(ridden and between, "in the cabin between the two floors")
	assert_false(_journeys.is_travelling(3))
	var room: RoomView = _main.shelter().room_view(view.room_id)
	assert_true(Rect2(room.position, room.size).has_point(view.position))
	assert_eq(view.travel, ResidentView.Travel.NONE)


func test_a_drop_walks_from_where_the_resident_was_taken() -> void:
	var view: ResidentView = _layer.resident_view(3)
	var start: Vector2 = view.position
	var target: RoomView = _room_downstairs()
	assert_true(_layer.begin_drag(start + Vector2(0, -10)))
	var drop: Vector2 = target.position + target.size / 2.0
	_layer.drag_to(drop)
	_layer.end_drag(drop)
	_main._process(0.0)
	assert_eq(view.position, start)
	assert_true(_journeys.is_travelling(3))


func test_a_resident_can_be_taken_on_its_way() -> void:
	_assign_downstairs()
	_journeys.advance(0.2)
	var view: ResidentView = _layer.resident_view(3)
	assert_true(_layer.begin_drag(view.position + Vector2(0, -10)))
	assert_false(_journeys.is_travelling(3))
	# Dropped nowhere: it goes on to its room.
	_layer.end_drag(Vector2(-500, 500))
	assert_true(_journeys.is_travelling(3))


func test_reduced_animations_move_at_once() -> void:
	Motion.reduced = true
	_assign_downstairs()
	assert_false(_journeys.is_travelling(3))
	var view: ResidentView = _layer.resident_view(3)
	var room: RoomView = _main.shelter().room_view(view.room_id)
	assert_true(Rect2(room.position, room.size).has_point(view.position))


func test_without_a_way_the_resident_appears_in_its_room() -> void:
	var paths: ShelterPaths = ShelterPaths.new(
		[{"floor": 0, "column": 0, "width": 3}, {"floor": 1, "column": 0, "width": 3}],
		[],
		ShelterView.CELL
	)
	var none: bool = paths.route(Vector2(30, 114), Vector2(30, 242)) == null
	var walk: String = str(paths.route(Vector2(30, 114), Vector2(150, 114)))
	assert_true(none, "no way between two floors without an elevator")
	assert_eq(walk, str([{"walk": 150.0}]))


func _send(command: Dictionary) -> void:
	assert_true(_main.send_command(command), str(command))
	_main._process(0.0)


func _room_downstairs() -> RoomView:
	for room: Dictionary in _main.store.rooms.values():
		if room.get("floor") == 1:
			var id: int = room.get("id", 0)
			return _main.shelter().room_view(id)
	return null


func _assign_downstairs() -> void:
	_send({"type": "assign_resident", "resident": 3, "room": _room_downstairs().room_id})
