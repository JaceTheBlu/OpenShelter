extends GutTest
## Build menu (T1.22, separate build mode since T1.33): entries by category with cost, aptitude
## and unlocking, valid places, build on click, "back" ends the mode, errors.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main
var _menu: BuildMenu


func before_each() -> void:
	TranslationServer.set_locale("en")
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_menu = _main.build_menu()


func test_entries_show_cost_and_unlocking() -> void:
	_menu.toggle()
	assert_not_null(_main.screens().find(BuildScreen))
	assert_eq(_menu.entry_text("test:generator"), "Generator — 100 cells\nAptitude: VIG")
	assert_true(_menu.is_entry_enabled("test:generator"))
	# Storage: unlocked at a population of 10.
	assert_false(_menu.is_entry_enabled("test:storage"))
	assert_string_contains(_menu.entry_text("test:storage"), "Unlocked at 10 residents")
	assert_eq(_menu.entry_text("test:entrance"), "")
	assert_true(_menu.is_entry_enabled("elevator"))


func test_choosing_a_room_shows_its_places_and_a_click_builds_it() -> void:
	_menu.open()
	_menu.choose("test:generator")
	var shelter: ShelterView = _main.shelter()
	assert_true(shelter.is_placing())
	assert_eq(shelter.placement_count(), 1)
	# The build screen is closed; the bar of the placement is open.
	assert_null(_main.screens().find(BuildScreen))
	var bar: PlacementBar = _main.screens().find(PlacementBar)
	assert_eq(bar.hint_text(), "Choose a place: Generator")
	# The only place: columns 4 to 6 of floor 0.
	shelter.click_at(Vector2(5.5, 0.5) * ShelterView.CELL)
	_main._process(0.0)
	assert_false(shelter.is_placing())
	assert_not_null(shelter.room_view(9))


func test_elevator_places_and_cancel() -> void:
	_menu.choose("elevator")
	assert_eq(_main.shelter().placement_count(), 2)
	_menu.cancel()
	assert_false(_main.shelter().is_placing())
	assert_null(_main.screens().find(PlacementBar))


func test_back_ends_the_build_mode() -> void:
	_menu.open()
	assert_false(_main.hud_buttons().visible)
	_main.screens().close_top()
	assert_false(_menu.is_open())
	_menu.choose("test:generator")
	assert_true(_main.shelter().is_placing())
	# "Back" closes the bar of the placement, which ends it.
	_main.screens().close_top()
	assert_false(_main.shelter().is_placing())
	assert_false(_menu.is_placing())
	await wait_process_frames(1)
	assert_true(_main.hud_buttons().visible)


func test_refused_command_shows_the_translated_error() -> void:
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 0})
	assert_eq(_main.feed().last_text, "This place is already taken.")
