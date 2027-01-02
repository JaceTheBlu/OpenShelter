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


func test_resources_are_framed_by_group_in_order() -> void:
	var bar: ResourceBar = _main.resource_bar()
	# test_minimal hides scrap and accelerators: no frame for the materials.
	assert_eq(bar.group_ids(), ["test:shelter", "test:credits", "test:supplies"])
	assert_eq(bar.group_resources("test:shelter"), ["test:power", "test:water", "test:food"])
	assert_eq(bar.group_resources("test:credits"), ["test:cells"])
	assert_eq(bar.group_resources("test:supplies"), ["test:medkit", "test:antirad"])


func test_empty_reserve_is_not_an_alert() -> void:
	var bar: ResourceBar = _main.resource_bar()
	assert_eq(bar.shown_text("test:medkit"), "0/10")
	assert_false(bar.is_alert("test:medkit"))
	assert_false(bar.is_alert("test:antirad"))


func test_tap_on_a_frame_names_its_group() -> void:
	var press: InputEventMouseButton = InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	_main.resource_bar().group_frame("test:credits").gui_input.emit(press)
	assert_eq(_main.feed().last_text, "Credits")


func test_bar_compacts_to_fit_a_narrow_screen() -> void:
	var bar: ResourceBar = _main.resource_bar()
	var view: Vector2i = get_tree().root.content_scale_size
	var window: Vector2i = get_tree().root.size
	get_tree().root.content_scale_size = Vector2i(1280, 720)
	get_tree().root.size = Vector2i(1280, 720)
	await wait_process_frames(3)
	assert_eq(bar.layout(), 0)
	get_tree().root.content_scale_size = Vector2i(640, 720)
	get_tree().root.size = Vector2i(640, 720)
	await wait_process_frames(3)
	assert_gt(bar.layout(), 0)
	get_tree().root.content_scale_size = view
	get_tree().root.size = window


func test_the_airlock_can_be_shown_under_the_bar_at_any_zoom() -> void:
	var camera: ShelterCamera = _main.camera()
	var bar: ResourceBar = _main.resource_bar()
	await wait_process_frames(3)
	for zoom: float in [1.0, ShelterCamera.MIN_ZOOM, ShelterCamera.MAX_ZOOM]:
		camera.zoom_at(zoom / camera.zoom.x, Vector2.ZERO)
		camera.pan_by(Vector2(0, 100000))
		var height: float = camera.get_viewport_rect().size.y
		var screen_y: float = (AirlockExit.TOP - camera.position.y) * camera.zoom.x + height / 2.0
		assert_gt(screen_y, bar.get_global_rect().end.y - 0.5, "zoom %s" % zoom)


func test_packs_without_alerting_group_still_warn_of_shortages() -> void:
	var bar: ResourceBar = ResourceBar.new()
	_main.get_node("Hud").add_child(bar)
	_main.content.definitions["hud_groups"] = []
	bar.setup(_main)
	_main._process(3.0 * 3600.0)
	assert_true(bar.is_alert("test:water"))
	assert_false(bar.is_alert("test:medkit"))
	assert_false(bar.is_alert("test:cells"))
