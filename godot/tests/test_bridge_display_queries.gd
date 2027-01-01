extends GutTest
## The queries and definitions added for the interface (task T1.17b), on `test_minimal`.

const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _bridge: SimulationBridge


func before_each() -> void:
	_bridge = SimulationBridge.new()
	_bridge.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	_bridge.new_game(42, "", "")


func test_room_build_options_give_cost_and_valid_cells() -> void:
	var answer: Dictionary = _bridge.query("room_build_options", {"def": "test:generator"})
	var options: Dictionary = answer.get("value")
	var cost: float = options.get("cost")
	var affordable: bool = options.get("affordable")
	var cells: Array = options.get("cells")
	assert_almost_eq(cost, 100.0, 0.001)
	assert_true(affordable)
	assert_eq(cells, [{"column": 4, "floor": 0}])
	var locked: Dictionary = _bridge.query("room_build_options", {"def": "test:storage"})
	var locked_options: Dictionary = locked.get("value")
	var unlocked: bool = locked_options.get("unlocked")
	assert_false(unlocked)


func test_bars_and_cycle_status_come_from_the_core() -> void:
	_bridge.apply({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	var status: Dictionary = _bridge.query("cycle_status", {"room": 9})
	var status_name: String = status.get("value")
	assert_eq(status_name, "no_resident")
	var health: Dictionary = _bridge.query("resident_max_health", {"resident": 3})
	var max_health: float = health.get("value")
	assert_almost_eq(max_health, 100.0, 0.001)
	var snapshot: Dictionary = _bridge.get_snapshot()
	var residents: Array = snapshot.get("residents")
	var resident: Dictionary = residents[0]
	assert_true(resident.has("max_health"))
	var detail: Dictionary = _bridge.get_room(9)
	var collect: Dictionary = detail.get("collect")
	var amount: float = collect.get("amount")
	assert_almost_eq(amount, 10.0, 0.001)


func test_definitions_give_the_pack_directory_and_the_buildable_rooms() -> void:
	var definitions: Dictionary = _bridge.get_definitions()
	var packs: Array = definitions.get("packs")
	var pack: Dictionary = packs[0]
	var directory: String = pack.get("dir")
	assert_eq(directory, "test")
	var buildable: Array = []
	for room: Dictionary in definitions.get("rooms"):
		var can_build: bool = room.get("buildable")
		if not can_build:
			buildable.append(room.get("id"))
	assert_eq(buildable, ["test:entrance"])


func test_texts_list_the_keys_of_a_language() -> void:
	var answer: Dictionary = _bridge.query("texts", {"language": "en"})
	var texts: Dictionary = answer.get("value")
	var food: String = texts.get("resource.food.name")
	assert_eq(food, "Food")
