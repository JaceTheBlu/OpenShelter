extends GutTest
## Workshops, plans and room themes (T3.12), on the version 3 saved game of the core tests: a
## craft of coverall in the workshop 9, the theme `test:calm` on the dormitory 10, the plan of
## the blade.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "res://../crates/core/tests/fixtures/saves/v3_test_minimal.json"
const SAVE_PATH: String = "user://test_workshop.json"
const WORKSHOP: int = 9
const DORMITORY: int = 10

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	var envelope: Dictionary = {
		"envelope": 1,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(ProjectSettings.globalize_path(SAVE)),
	}
	var file: FileAccess = FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = SAVE_PATH
	add_child_autofree(_main)
	_main.set_process(false)


func after_all() -> void:
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_room_panel_opens_the_workshop_and_shows_its_craft() -> void:
	var panel: RoomPanel = _panel(WORKSHOP)
	assert_eq(panel.button_text("workshop"), "ui.workshop.open")
	var screen: WorkshopScreen = panel.open_workshop()
	var text: String = screen.shown_text()
	assert_string_contains(text, "Making: Coverall")
	assert_true(screen.craft_button("collect").disabled)
	assert_string_contains(text, "Wire: 0 / 2")
	assert_string_contains(text, "Gear: 0 / 1")
	assert_string_contains(text, " / 100")
	assert_string_contains(text, tr("error.craft_in_progress"))
	for button: Button in screen.buttons("Make"):
		assert_true(button.disabled)


func test_amounts_are_green_when_owned_and_red_when_missing() -> void:
	var screen: WorkshopScreen = _panel(WORKSHOP).open_workshop()
	var wire: Label = _label(screen, "Wire: 0 / 2")
	assert_eq(wire.get_theme_color("font_color"), UiStyle.ALERT)
	var cells: String = _main.content.display_name(_main.content.resource_def("test:cells"))
	var owned: int = floori(_main.store.stock("test:cells"))
	var enough: Label = _label(screen, "%s: %d / 100" % [cells, owned])
	assert_eq(enough.get_theme_color("font_color"), UiStyle.GOOD)
	assert_string_contains(screen.shown_text(), "Cannot make: ")


func test_cancel_asks_a_confirmation_and_frees_the_workshop() -> void:
	var screen: WorkshopScreen = _panel(WORKSHOP).open_workshop()
	var dialog: ConfirmDialog = screen.cancel()
	dialog.press_confirm()
	_main._process(0.0)
	assert_false(_room(WORKSHOP).get("craft") is Dictionary)
	assert_string_contains(screen.shown_text(), "No craft in progress.")


func test_a_finished_craft_is_marked_and_collected() -> void:
	_main.catch_up(3600000)
	_main.screens().close_top()
	assert_true(_main.shelter().room_view(WORKSHOP).is_ready_shown())
	var screen: WorkshopScreen = _panel(WORKSHOP).open_workshop()
	assert_string_contains(screen.shown_text(), "Ready: Coverall")
	var before: int = _main.store.items.size()
	screen.collect()
	_main._process(0.0)
	assert_eq(_main.store.items.size(), before + 1)
	assert_false(_main.shelter().room_view(WORKSHOP).is_ready_shown())


func test_a_click_on_a_workshop_with_a_ready_craft_collects_it() -> void:
	_main.catch_up(3600000)
	_main.screens().close_top()
	_main.shelter().room_clicked.emit(WORKSHOP)
	_main._process(0.0)
	assert_false(_room(WORKSHOP).get("craft") is Dictionary)


func test_plans_show_what_is_known() -> void:
	var screen: PlansScreen = PlansScreen.new()
	screen.show_plans(_main, _main.screens())
	var text: String = screen.shown_text()
	assert_string_contains(text, "Plans known: 1 / 1")
	assert_string_contains(text, "Blade")
	assert_string_contains(text, "Plan known")


func test_theme_of_a_room_is_chosen_with_a_preview() -> void:
	var panel: RoomPanel = _panel(DORMITORY)
	var screen: ThemeScreen = panel.open_themes()
	assert_string_contains(screen.shown_text(), "Default look")
	assert_string_contains(screen.shown_text(), "Calm")
	assert_eq(screen.buttons("In use").size(), 1)
	screen.buttons("Apply")[0].pressed.emit()
	_main._process(0.0)
	assert_false(_room(DORMITORY).get("theme") is String)
	screen.choose("test:calm")
	_main._process(0.0)
	var applied: String = _room(DORMITORY).get("theme")
	assert_eq(applied, "test:calm")


func test_workshop_and_theme_buttons_only_where_they_apply() -> void:
	var panel: RoomPanel = _panel(1)
	assert_false(panel.open_button_visible("workshop"))
	assert_false(panel.open_button_visible("theme"))


func _room(id: int) -> Dictionary:
	return _main.store.rooms[id]


func _panel(room: int) -> RoomPanel:
	var panel: RoomPanel = RoomPanel.new()
	_main.screens().open(panel, false)
	panel.show_room(_main, _main.screens(), room)
	return panel


func _label(screen: WorkshopScreen, text: String) -> Label:
	for node: Node in screen.find_children("*", "Label", true, false):
		var label: Label = node
		if label.text == text:
			return label
	fail_test("no label %s in %s" % [text, screen.shown_text()])
	return Label.new()
