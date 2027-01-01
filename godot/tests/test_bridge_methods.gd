extends GutTest
## One test per method of the bridge (docs/ARCHITECTURE.md § 6), on the `test_minimal` pack.
##
## The library is built without the test commands: only the commands of the game are sent.
## In `test_minimal`, a new game has the entrance (1), the first elevator (2, column 3 of
## floor 0) and 6 residents (3 to 8); the first room built gets the identifier 9.

const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const BUILD_GENERATOR: Dictionary = {
	"type": "build_room", "def": "test:generator", "floor": 0, "column": 4
}

var _bridge: SimulationBridge


func before_each() -> void:
	_bridge = SimulationBridge.new()
	var errors: Array = _bridge.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	assert_eq(errors.size(), 0)
	_bridge.new_game(42, "")


func test_new_game_starts_with_the_starting_shelter() -> void:
	var snapshot: Dictionary = _bridge.get_snapshot()
	var rooms: Array = snapshot.get("rooms")
	var residents: Array = snapshot.get("residents")
	var population: int = snapshot.get("population")
	assert_eq(rooms.size(), 1)
	assert_eq(residents.size(), 6)
	assert_eq(population, 6)


func test_advance_moves_the_game_time() -> void:
	_bridge.advance(250)
	_bridge.advance(250)
	var changes: Dictionary = _bridge.get_changes()
	var time_ms: int = changes.get("time_ms")
	assert_eq(time_ms, 500)


func test_apply_answers_ok_or_the_error_code() -> void:
	var built: Dictionary = _bridge.apply(BUILD_GENERATOR)
	var ok: bool = built.get("ok")
	assert_true(ok)
	var refused: Dictionary = _bridge.apply(BUILD_GENERATOR)
	var refused_ok: bool = refused.get("ok")
	var error: String = refused.get("error")
	assert_false(refused_ok)
	assert_eq(error, "cell_occupied")


func test_drain_events_gives_each_event_once() -> void:
	_bridge.apply(BUILD_GENERATOR)
	var events: Array = _bridge.drain_events()
	assert_eq(events.size(), 1)
	var event: Dictionary = events[0]
	var type: String = event.get("type")
	var room: int = event.get("room")
	assert_eq(type, "room_built")
	assert_eq(room, 9)
	assert_eq(_bridge.drain_events().size(), 0)


func test_get_snapshot_describes_rooms_residents_and_stocks() -> void:
	var snapshot: Dictionary = _bridge.get_snapshot()
	for key: String in [
		"time_ms",
		"stocks",
		"capacities",
		"population",
		"population_capacity",
		"max_population_reached",
		"rooms",
		"elevators",
		"residents",
		"incidents",
		"progress",
		"removed_rooms",
		"removed_elevators",
		"removed_residents",
		"removed_incidents"
	]:
		assert_true(snapshot.has(key), key)
	var rooms: Array = snapshot.get("rooms")
	var entrance: Dictionary = rooms[0]
	var def: String = entrance.get("def")
	var width: int = entrance.get("width")
	var state: String = entrance.get("state")
	assert_eq(def, "test:entrance")
	assert_eq(width, 3)
	assert_eq(state, "idle")
	var residents: Array = snapshot.get("residents")
	var resident: Dictionary = residents[0]
	var aptitudes: Dictionary = resident.get("aptitudes")
	var health: float = resident.get("health")
	assert_eq(aptitudes.size(), 7)
	assert_almost_eq(health, 100.0, 0.001)
	var capacities: Dictionary = snapshot.get("capacities")
	var food_capacity: float = capacities.get("test:food")
	assert_almost_eq(food_capacity, 100.0, 0.001)


func test_get_changes_lists_only_what_changed() -> void:
	_bridge.get_snapshot()
	var unchanged: Dictionary = _bridge.get_changes()
	var no_room: Array = unchanged.get("rooms")
	assert_eq(no_room.size(), 0)
	_bridge.apply(BUILD_GENERATOR)
	var built: Dictionary = _bridge.get_changes()
	var rooms: Array = built.get("rooms")
	assert_eq(rooms.size(), 1)
	var room: Dictionary = rooms[0]
	var id: int = room.get("id")
	assert_eq(id, 9)
	_bridge.apply({"type": "destroy_room", "room": 9})
	var destroyed: Dictionary = _bridge.get_changes()
	var removed: Array = destroyed.get("removed_rooms")
	assert_eq(removed, [9])


func test_get_room_gives_the_detail_of_a_room() -> void:
	var entrance: Dictionary = _bridge.get_room(1)
	var def: String = entrance.get("def")
	var upgrade_cost: float = entrance.get("upgrade_cost")
	assert_eq(def, "test:entrance")
	# Level 2 of the entrance: 400 per module.
	assert_almost_eq(upgrade_cost, 400.0, 0.001)
	assert_eq(_bridge.get_room(99).size(), 0)


func test_query_calls_the_queries_of_the_core() -> void:
	var cost: Dictionary = _bridge.query("build_cost", {"def": "test:generator"})
	var ok: bool = cost.get("ok")
	var value: float = cost.get("value")
	assert_true(ok)
	assert_almost_eq(value, 100.0, 0.001)
	var placements: Dictionary = _bridge.query("room_placements", {})
	var cells: Array = placements.get("value")
	var found: bool = false
	for cell: Dictionary in cells:
		var column: int = cell.get("column")
		var floor_index: int = cell.get("floor")
		found = found or (column == 4 and floor_index == 0)
	assert_true(found)
	var unknown: Dictionary = _bridge.query("nothing", {})
	var unknown_error: String = unknown.get("error")
	assert_eq(unknown_error, "unknown_query")
	var missing: Dictionary = _bridge.query("upgrade_cost", {})
	var missing_error: String = missing.get("error")
	assert_eq(missing_error, "invalid_argument")


func test_get_definitions_lists_the_content() -> void:
	var definitions: Dictionary = _bridge.get_definitions()
	var rooms: Array = definitions.get("rooms")
	var rules: Dictionary = definitions.get("rules")
	var columns: int = rules.get("grid_columns")
	assert_eq(rooms.size(), 11)
	assert_eq(columns, 27)


func test_catch_up_returns_the_offline_report() -> void:
	var report: Dictionary = _bridge.catch_up(3600000)
	var duration: int = report.get("duration_ms")
	var consumed: Dictionary = report.get("consumed")
	# One hour: 6 residents × 3 food per hour, plus the wanderer who arrives at 2 400 s.
	var food: float = consumed.get("test:food")
	assert_eq(duration, 3600000)
	assert_almost_eq(food, 19.0, 0.001)


func test_save_then_load_save_resumes_the_game() -> void:
	_bridge.apply(BUILD_GENERATOR)
	var text: String = _bridge.save()
	assert_ne(text, "")
	var other: SimulationBridge = SimulationBridge.new()
	other.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	var answer: Dictionary = other.load_save(text)
	var ok: bool = answer.get("ok")
	assert_true(ok)
	var room: Dictionary = other.get_room(9)
	var def: String = room.get("def")
	assert_eq(def, "test:generator")
	var invalid: Dictionary = other.load_save("{")
	var error: String = invalid.get("error")
	assert_eq(error, "invalid_save")


func test_queries_without_packs_answer_an_error() -> void:
	var fresh: SimulationBridge = SimulationBridge.new()
	var answer: Dictionary = fresh.query("elevator_cost", {})
	var error: String = answer.get("error")
	assert_eq(error, "no_packs")


func test_phase_two_values_cross_the_bridge() -> void:
	var definitions: Dictionary = _bridge.get_definitions()
	var rarities: Array = definitions.get("rarities")
	var default_rarity: String = definitions.get("default_rarity")
	assert_eq(rarities.size(), 3)
	assert_eq(default_rarity, "test:common")
	var snapshot: Dictionary = _bridge.get_snapshot()
	var fallen: Array = snapshot.get("fallen")
	var residents: Array = snapshot.get("residents")
	assert_eq(fallen.size(), 0)
	var resident: Dictionary = residents[0]
	var rarity: String = resident.get("rarity")
	var stage: String = resident.get("stage")
	var next: int = resident.get("xp_next")
	assert_eq(rarity, "test:common")
	assert_eq(stage, "adult")
	assert_eq(next, 100)
	var id: int = resident.get("id")
	for name: String in ["medkit_preview", "antirad_preview"]:
		var preview: Dictionary = _bridge.query(name, {"resident": id})
		var value: float = preview.get("value")
		assert_almost_eq(value, 0.0, 0.001)
	var progress: Dictionary = _bridge.query("xp_progress", {"resident": id})
	var experience: Dictionary = progress.get("value")
	var level: int = experience.get("level")
	assert_eq(level, 1)


func test_phase_two_commands_are_applied() -> void:
	var renamed: Dictionary = _bridge.apply(
		{"type": "rename_resident", "resident": 3, "first_name": "Ada", "last_name": "Roy"}
	)
	var renamed_ok: bool = renamed.get("ok")
	assert_true(renamed_ok)
	for command: Array in [
		[{"type": "use_medkit", "resident": 3}, "not_injured"],
		[{"type": "use_antirad", "resident": 3}, "not_irradiated"],
		[{"type": "revive_resident", "resident": 3}, "not_fallen"],
		[{"type": "dismiss_fallen", "resident": 3}, "not_fallen"],
		[
			{"type": "rename_resident", "resident": 3, "first_name": " ", "last_name": "A"},
			"invalid_name"
		],
	]:
		var sent: Dictionary = command[0]
		var expected: String = command[1]
		var answer: Dictionary = _bridge.apply(sent)
		var error: String = answer.get("error")
		assert_eq(error, expected)
	var evicted: Dictionary = _bridge.apply({"type": "evict_resident", "resident": 4})
	var evicted_ok: bool = evicted.get("ok")
	assert_true(evicted_ok)


func test_equipment_values_and_commands_cross_the_bridge() -> void:
	_load_equipment_save()
	var snapshot: Dictionary = _bridge.get_snapshot()
	var items: Array = snapshot.get("items")
	var capacity: int = snapshot.get("inventory_capacity")
	assert_eq(items.size(), 3)
	assert_eq(capacity, 4)
	var stored: Dictionary = _bridge.query("inventory", {})
	var inventory: Array = stored.get("value")
	assert_eq(inventory.size(), 1)
	var equipped: Dictionary = _bridge.apply({"type": "equip_item", "resident": 5, "item": 14})
	var ok: bool = equipped.get("ok")
	assert_true(ok)
	var changes: Dictionary = _bridge.get_changes()
	var changed: Array = changes.get("items")
	var item: Dictionary = changed[0]
	var owner: int = item.get("equipped_by")
	assert_eq(owner, 5)
	var events: Array = _bridge.drain_events()
	var event: Dictionary = events[0]
	var type: String = event.get("type")
	assert_eq(type, "item_equipped")


func test_equip_candidates_answers_for_every_resident_at_once() -> void:
	_load_equipment_save()
	var answer: Dictionary = _bridge.query("equip_candidates", {"item": 14})
	var ok: bool = answer.get("ok")
	assert_true(ok)
	var candidates: Array = answer.get("value")
	var snapshot: Dictionary = _bridge.get_snapshot()
	var residents: Array = snapshot.get("residents")
	assert_eq(candidates.size(), residents.size())
	var first: Dictionary = candidates[0]
	var id: int = first.get("resident")
	var single: Dictionary = _bridge.query("equip_preview", {"resident": id, "item": 14})
	var aptitudes: Dictionary = first.get("aptitudes")
	var expected: Dictionary = single.get("value")
	assert_eq_deep(aptitudes, expected)


func test_catch_up_reports_the_ready_crafts() -> void:
	_load_equipment_save()
	var report: Dictionary = _bridge.catch_up(3600000)
	var crafts: Array = report.get("crafts_ready")
	assert_eq(crafts, [9])


## The version 3 saved game of the core tests: items, a craft in the workshop 9, a theme.
func _load_equipment_save() -> void:
	var path: String = ProjectSettings.globalize_path(
		"res://../crates/core/tests/fixtures/saves/v3_test_minimal.json"
	)
	var answer: Dictionary = _bridge.load_save(FileAccess.get_file_as_string(path))
	var ok: bool = answer.get("ok")
	assert_true(ok)


func test_the_outside_is_followed_through_the_snapshot_and_the_queries() -> void:
	_bridge.get_snapshot()
	var sent: Dictionary = _bridge.apply(
		{"type": "start_exploration", "resident": 3, "medkits": 0, "antirads": 0}
	)
	var sent_ok: bool = sent.get("ok")
	assert_true(sent_ok)
	var changes: Dictionary = _bridge.get_changes()
	var expeditions: Array = changes.get("expeditions")
	assert_eq(expeditions.size(), 1)
	var expedition: Dictionary = expeditions[0]
	var phase: String = expedition.get("phase")
	var resident: int = expedition.get("resident")
	assert_eq(phase, "outbound")
	assert_eq(resident, 3)
	var journal: Dictionary = _bridge.query("expedition_journal", {"resident": 3}).get("value")
	var entries: Array = journal.get("entries")
	assert_eq(entries.size(), 1)
	var check: Dictionary = _bridge.query("departure_check", {"resident": 3}).get("value")
	var refusal: String = check.get("explore")
	assert_eq(refusal, "resident_away")
	var cost: Dictionary = _bridge.query("accelerator_cost", {"target": {"expedition": 3}})
	var cost_ok: bool = cost.get("ok")
	var nothing: bool = cost.get("value") == null
	assert_true(cost_ok)
	assert_true(nothing)
	var definitions: Dictionary = _bridge.get_definitions()
	for key: String in ["enemies", "locations", "quests"]:
		var list: Array = definitions.get(key)
		assert_false(list.is_empty(), key)
	_bridge.apply({"type": "recall_explorer", "resident": 3})
	var report: Dictionary = _bridge.catch_up(60000)
	var returned: Array = report.get("explorers_returned")
	assert_eq(returned.size(), 1)


func test_a_typed_array_is_accepted_in_a_command() -> void:
	var team: Array[int] = [3]
	var answer: Dictionary = _bridge.apply(
		{"type": "start_quest", "quest": "test:first", "team": team, "medkits": 0}
	)
	var error: String = answer.get("error", "")
	# No office in this new game: the command was read, the core judges it.
	assert_eq(error, "no_quest_office")


func test_new_game_takes_a_mode_and_keeps_the_game_on_an_unknown_one() -> void:
	var started: bool = _bridge.new_game(1, "test:hard")
	assert_true(started)
	var mode: String = _bridge.get_snapshot().get("mode")
	assert_eq(mode, "test:hard")
	var refused: bool = _bridge.new_game(1, "test:nothing")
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
