extends GutTest
## Smoke test of the bridge: the compiled library loads and answers (docs/QUALITY.md § 2).

const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const INVALID_PACKS: String = "res://../crates/core/tests/fixtures/packs/invalid_json"

var _bridge: SimulationBridge


func before_each() -> void:
	_bridge = SimulationBridge.new()


func test_the_bridge_class_is_registered() -> void:
	assert_true(ClassDB.class_exists("SimulationBridge"))


func test_one_second_of_a_new_game_gives_the_expected_snapshot() -> void:
	var errors: Array = _bridge.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	assert_eq(errors.size(), 0)
	_bridge.new_game(42, "", "")
	_bridge.advance(1000)
	var snapshot: Dictionary = _bridge.get_snapshot()
	var time_ms: int = snapshot.get("time_ms")
	assert_eq(time_ms, 1000)
	var stocks: Dictionary = snapshot.get("stocks")
	# test_minimal: 50 units of food at the start, 1000 cells; in 1 s, 6 residents eat
	# 6 × 3 per hour × 1 / 3600 = 0.005 unit.
	var food: float = stocks.get("test:food")
	var cells: float = stocks.get("test:cells")
	assert_almost_eq(food, 49.995, 0.0001)
	assert_almost_eq(cells, 1000.0, 0.001)
	assert_eq(_bridge.drain_events().size(), 0)


func test_a_malformed_command_is_refused() -> void:
	_bridge.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	_bridge.new_game(42, "", "")
	var answer: Dictionary = _bridge.apply({"type": "nothing", "floor": 2})
	var ok: bool = answer.get("ok")
	var error: String = answer.get("error")
	assert_false(ok)
	assert_eq(error, "malformed_command")


func test_invalid_packs_are_listed() -> void:
	var errors: Array = _bridge.load_packs(ProjectSettings.globalize_path(INVALID_PACKS))
	assert_gt(errors.size(), 0)
	var first: Dictionary = errors[0]
	assert_true(first.has("file") and first.has("field") and first.has("message"))
