extends GutTest
## The phase 5 methods of the bridge (docs/ARCHITECTURE.md § 6, docs/ROADMAP.md T5.16), on the
## `test_minimal` pack. A new game has the entrance (1) and 6 residents.

const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _bridge: SimulationBridge


func before_each() -> void:
	_bridge = SimulationBridge.new()
	var errors: Array = _bridge.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	assert_eq(errors.size(), 0)
	_bridge.new_game(42, "", "")


func test_new_game_takes_a_mode_and_keeps_the_game_on_an_unknown_one() -> void:
	var started: bool = _bridge.new_game(1, "test:hard", "")
	assert_true(started)
	var mode: String = _bridge.get_snapshot().get("mode")
	assert_eq(mode, "test:hard")
	var refused: bool = _bridge.new_game(1, "test:nothing", "")
	assert_false(refused)
	assert_engine_error("new_game")
	var kept: String = _bridge.get_snapshot().get("mode")
	assert_eq(kept, "test:hard")


func test_phase_five_commands_answer_their_error_codes() -> void:
	var cases: Array[Array] = [
		[{"type": "place_robot", "robot": 99, "floor": null}, "unknown_robot"],
		[{"type": "send_robot", "robot": 99}, "unknown_robot"],
		[{"type": "recall_robot", "robot": 99}, "unknown_robot"],
		[{"type": "repair_robot", "robot": 99}, "unknown_robot"],
		[{"type": "open_crate", "crate": "test:box"}, "no_crate"],
		[{"type": "claim_objective", "slot": 0}, "objective_not_complete"],
		[{"type": "reroll_objective", "slot": 9}, "unknown_slot"],
		[{"type": "catch_visitor", "room": 1}, "no_visitor"],
		[{"type": "set_calendar_date", "year": 2027, "month": 2, "day": 30}, "invalid_date"],
	]
	for case: Array in cases:
		var command: Dictionary = case[0]
		var expected: String = case[1]
		var answer: Dictionary = _bridge.apply(command)
		var error: String = answer.get("error", "")
		assert_eq(error, expected, str(command))
		assert_ne(tr("error." + error), "error." + error, error)


func test_the_date_starts_a_season_with_its_decorations() -> void:
	var answer: Dictionary = _bridge.apply(
		{"type": "set_calendar_date", "year": 2027, "month": 1, "day": 1}
	)
	var ok: bool = answer.get("ok")
	assert_true(ok)
	var types: Array = []
	for event: Dictionary in _bridge.drain_events():
		types.append(event.get("type"))
	assert_has(types, "season_started")
	assert_has(types, "crate_received")
	var snapshot: Dictionary = _bridge.get_snapshot()
	var active: Array = snapshot.get("active_seasons")
	var crates: Dictionary = snapshot.get("crates")
	var date: Dictionary = snapshot.get("calendar")
	assert_eq(active, ["test:winter"])
	assert_false(crates.is_empty())
	var year: int = date.get("year")
	assert_eq(year, 2027)


func test_phase_five_snapshot_definitions_and_queries_have_their_shape() -> void:
	var snapshot: Dictionary = _bridge.get_snapshot()
	for key: String in ["crates", "objectives", "achievements", "robots", "removed_robots"]:
		assert_true(snapshot.has(key), key)
	var definitions: Dictionary = _bridge.get_definitions()
	for key: String in ["robots", "crates", "objectives", "modes", "seasons"]:
		var list: Array = definitions.get(key)
		assert_false(list.is_empty(), key)
	for name: String in ["objectives", "achievements", "notification_forecast"]:
		var answer: Dictionary = _bridge.query(name, {})
		var ok: bool = answer.get("ok")
		assert_true(ok, name)
	var delay: int = _bridge.query("objective_reroll_delay", {}).get("value")
	assert_eq(delay, 0)
	var robot: Dictionary = _bridge.query("robot_status", {"robot": 1})
	var nothing: bool = robot.get("value") == null
	assert_true(nothing)
