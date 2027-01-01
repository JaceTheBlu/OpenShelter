extends GutTest
## Bar of the resources (T1.21): stock and capacity, population, alert during a shortage.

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


func test_bar_shows_stocks_capacities_and_population() -> void:
	var bar: ResourceBar = _main.resource_bar()
	# test_minimal: 50 of food out of 100, 1 000 cells without limit, 6 residents out of 8.
	assert_eq(bar.shown_text("test:food"), "50/100")
	assert_eq(bar.shown_text("test:cells"), "1,000")
	assert_eq(bar.population_text(), "Residents: 6/8")
	assert_false(bar.is_alert("test:food"))


func test_spent_currency_updates_the_bar() -> void:
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	_main._process(0.0)
	assert_eq(_main.resource_bar().shown_text("test:cells"), "900")


func test_empty_resource_is_an_alert() -> void:
	# 6 residents drink 18 water per hour: the 50 units last less than 3 hours.
	_main._process(3.0 * 3600.0)
	var bar: ResourceBar = _main.resource_bar()
	assert_eq(bar.shown_text("test:water"), "0/100")
	assert_true(bar.is_alert("test:water"))
