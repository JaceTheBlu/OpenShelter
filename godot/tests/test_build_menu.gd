extends GutTest
## Build menu (T1.22, T1.33, carousel since R.15): cards with cost or unlocking, unlocked rooms
## first, panel of the selected room, drag and wheel, valid places, build on click, "back", errors.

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
	var screen: BuildScreen = _main.screens().find(BuildScreen)
	assert_not_null(screen)
	assert_eq(_menu.entry_text("test:generator"), "Generator\n100 cells")
	assert_true(_menu.is_entry_enabled("test:generator"))
	# Storage: unlocked at a population of 10.
	assert_false(_menu.is_entry_enabled("test:storage"))
	assert_eq(_menu.entry_text("test:storage"), "Storage\n10 residents")
	assert_true(screen.card("test:storage").is_locked())
	assert_eq(_menu.entry_text("test:entrance"), "")
	assert_true(_menu.is_entry_enabled("elevator"))


func test_the_unlocked_rooms_come_first_then_the_locked_ones() -> void:
	_menu.open()
	var screen: BuildScreen = _main.screens().find(BuildScreen)
	var locked: Array[bool] = []
	var populations: Array[int] = []
	for id: String in screen.ordered_ids():
		locked.append(screen.card(id).is_locked())
		if screen.card(id).is_locked():
			populations.append(_main.content.room_def(id).get("unlock_population", 0))
	var first_locked: int = locked.find(true)
	assert_gt(first_locked, 0, "some are unlocked, some are not")
	assert_false(locked.slice(first_locked).has(false), str(screen.ordered_ids()))
	var ascending: Array[int] = populations.duplicate()
	ascending.sort()
	assert_eq(populations, ascending)
	# Production first, by cost; the elevator closes the unlocked ones.
	assert_eq(screen.ordered_ids()[0], "test:generator")
	assert_eq(screen.ordered_ids()[first_locked - 1], "elevator")


func test_the_panel_explains_the_selected_room() -> void:
	_menu.open()
	var screen: BuildScreen = _main.screens().find(BuildScreen)
	screen.select("test:generator")
	var text: String = screen.details_text()
	for part: String in ["Generator", "Cost: 100 cells", "Produces: Power", "Vigor", "3 cells"]:
		assert_string_contains(text, part)
	assert_false(screen.build_button().disabled)
	screen.select("test:storage")
	assert_string_contains(screen.details_text(), "Unlocked at 10 residents")
	assert_true(screen.build_button().disabled)
	screen.press("test:storage")
	await wait_process_frames(1)
	assert_not_null(_main.screens().find(BuildScreen), "a locked room is not built")


func test_the_build_button_goes_to_the_places_and_cancel_comes_back() -> void:
	_menu.open()
	var screen: BuildScreen = _main.screens().find(BuildScreen)
	screen.press("test:generator")
	await wait_process_frames(2)
	assert_true(_main.shelter().is_placing())
	assert_null(_main.screens().find(BuildScreen))
	_main.screens().close_top()
	await wait_process_frames(2)
	assert_false(_main.shelter().is_placing())
	var again: BuildScreen = _main.screens().find(BuildScreen)
	assert_not_null(again)
	assert_eq(again.selected_id(), "test:generator")


func test_the_carousel_turns_with_a_drag_the_wheel_and_the_arrows() -> void:
	_menu.open()
	await wait_seconds(Motion.SCREEN * 2.0)
	var screen: BuildScreen = _main.screens().find(BuildScreen)
	var carousel: BuildCarousel = screen.carousel()
	var first: String = screen.selected_id()
	_wheel(carousel, MOUSE_BUTTON_WHEEL_DOWN)
	assert_ne(screen.selected_id(), first)
	await wait_seconds(0.5)
	var middle: float = carousel.get_global_rect().get_center().x
	var card: BuildCard = screen.card(screen.selected_id())
	assert_almost_eq(card.get_global_rect().get_center().x, middle, 2.0)
	_wheel(carousel, MOUSE_BUTTON_WHEEL_UP)
	assert_eq(screen.selected_id(), first)
	await wait_seconds(0.5)
	# A quick drag to the left throws it further, by inertia.
	var start: float = carousel.offset()
	_button(carousel, Vector2(600, 40), true)
	for step: int in 4:
		_motion(carousel, Vector2(600 - 60 * (step + 1), 40))
	var dragged: float = carousel.offset()
	_button(carousel, Vector2(360, 40), false)
	assert_gt(dragged, start)
	assert_true(carousel.is_turning())
	await wait_seconds(2.0)
	assert_false(carousel.is_turning())
	assert_gt(carousel.offset(), dragged)
	assert_ne(screen.selected_id(), first)


func test_a_tap_on_a_card_selects_it_and_rooms_are_not_opened() -> void:
	_menu.open()
	await wait_seconds(Motion.SCREEN * 2.0)
	var screen: BuildScreen = _main.screens().find(BuildScreen)
	var other: String = screen.ordered_ids()[1]
	var carousel: BuildCarousel = screen.carousel()
	var at: Vector2 = (
		carousel.get_global_transform().affine_inverse()
		* screen.card(other).get_global_rect().get_center()
	)
	_button(carousel, at, true)
	_button(carousel, at, false)
	assert_eq(screen.selected_id(), other)
	_main._on_room_clicked(1)
	assert_null(_main.screens().find(RoomPanel))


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


func test_back_returns_to_the_carousel_then_ends_the_build_mode() -> void:
	_menu.open()
	assert_false(_main.hud_buttons().visible)
	_main.screens().close_top()
	assert_false(_menu.is_open())
	_menu.choose("test:generator")
	assert_true(_main.shelter().is_placing())
	# "Back" closes the bar of the placement, which comes back to the carousel.
	_main.screens().close_top()
	assert_false(_main.shelter().is_placing())
	await wait_process_frames(2)
	assert_true(_menu.is_open())
	_main.screens().close_top()
	await wait_process_frames(2)
	assert_false(_menu.is_open())
	assert_true(_main.hud_buttons().visible)


func test_refused_command_shows_the_translated_error() -> void:
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 0})
	assert_eq(_main.feed().last_text, "This place is already taken.")


func _wheel(carousel: BuildCarousel, button: MouseButton) -> void:
	var event: InputEventMouseButton = InputEventMouseButton.new()
	event.button_index = button
	event.pressed = true
	carousel._gui_input(event)


func _button(carousel: BuildCarousel, at: Vector2, pressed: bool) -> void:
	var event: InputEventMouseButton = InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_LEFT
	event.pressed = pressed
	event.position = at
	carousel._gui_input(event)


func _motion(carousel: BuildCarousel, at: Vector2) -> void:
	var event: InputEventMouseMotion = InputEventMouseMotion.new()
	event.position = at
	carousel._gui_input(event)
