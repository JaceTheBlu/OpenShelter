extends GutTest
## Cross-section view (T1.18): rooms drawn at their place, updated by the incremental snapshots.
##
## `test_minimal`: the entrance (1) on columns 0 to 2 of floor 0, the elevator (2) in column 3,
## residents 3 to 8; the first room built is 9.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)


func test_new_game_shows_the_entrance_and_the_first_elevator() -> void:
	var shelter: ShelterView = _main.shelter()
	assert_eq(shelter.room_count(), 1)
	assert_eq(shelter.elevator_count(), 1)
	var entrance: RoomView = shelter.room_view(1)
	assert_eq(entrance.position, Vector2.ZERO)
	assert_eq(entrance.size, Vector2(3, 1) * ShelterView.CELL)
	assert_eq(entrance.title(), "Entrance  L1")


func test_built_room_appears_at_its_cell() -> void:
	_build_generator(4)
	var room: RoomView = _main.shelter().room_view(9)
	assert_not_null(room)
	assert_eq(room.position, Vector2(4 * ShelterView.CELL.x, 0))
	assert_eq(room.title(), "Generator  L1")


func test_merged_room_widens_and_the_absorbed_one_disappears() -> void:
	_build_generator(4)
	_build_generator(7)
	var shelter: ShelterView = _main.shelter()
	assert_eq(shelter.room_count(), 2)
	assert_eq(shelter.room_view(9).size.x, 6 * ShelterView.CELL.x)


func test_upgraded_room_shows_its_level_and_destroyed_room_goes() -> void:
	_build_generator(4)
	assert_true(_main.send_command({"type": "upgrade_room", "room": 9}))
	_main._process(0.0)
	assert_eq(_main.shelter().room_view(9).title(), "Generator  L2")
	assert_true(_main.send_command({"type": "destroy_room", "room": 9}))
	_main._process(0.0)
	assert_null(_main.shelter().room_view(9))


func test_click_on_a_ready_room_collects_it() -> void:
	_build_generator(4)
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(0.0)
	var room: RoomView = _main.shelter().room_view(9)
	_main._process(10.0)
	assert_false(room.is_ready_shown())
	# Base cycle of 30 s, shortened by the resident: ready within 30 s.
	_main._process(30.0)
	assert_true(room.is_ready_shown())
	watch_signals(GameEvents)
	_main.shelter().click_at(room.position + room.size / 2.0)
	_main._process(0.0)
	assert_false(room.is_ready_shown())
	assert_signal_not_emitted(GameEvents.command_failed)


func test_click_on_another_room_selects_it() -> void:
	watch_signals(GameEvents)
	_main.shelter().click_at(Vector2(10, 10))
	assert_signal_emitted_with_parameters(GameEvents.room_selected, [1])


func _build_generator(column: int) -> void:
	var command: Dictionary = {"type": "build_room", "def": "test:generator", "floor": 0}
	command["column"] = column
	assert_true(_main.send_command(command))
	_main._process(0.0)
