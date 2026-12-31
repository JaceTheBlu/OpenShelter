extends GutTest
## Sheet of a resident (T2.15): values, care, new name, eviction, level and rarity in the list,
## tap on a resident of the shelter view.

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


func test_sheet_shows_the_values_of_the_resident() -> void:
	var sheet: ResidentSheet = _sheet(3)
	var resident: Dictionary = _main.store.residents[3]
	var text: String = sheet.shown_text()
	assert_string_contains(text, "%s %s" % [resident.get("first_name"), resident.get("last_name")])
	assert_string_contains(text, "Level %d" % resident.get("level"))
	assert_string_contains(text, "Health 100 / 100")
	assert_string_contains(text, "Radiation 0")
	assert_string_contains(text, "Not assigned")
	var rarity: String = resident.get("rarity")
	assert_string_contains(text, _main.content.display_name(_main.content.rarity_def(rarity)))


func test_care_buttons_are_disabled_when_they_would_do_nothing() -> void:
	var sheet: ResidentSheet = _sheet(3)
	assert_string_starts_with(sheet.action_button("medkit").text, "Medkit: +0 health")
	assert_true(sheet.action_button("medkit").disabled)
	assert_true(sheet.action_button("antirad").disabled)


func test_renaming_applies_the_name_and_a_refusal_keeps_the_dialog() -> void:
	var sheet: ResidentSheet = _sheet(3)
	var dialog: RenameDialog = sheet.rename()
	watch_signals(GameEvents)
	dialog.type_names("", "Dune")
	dialog.submit()
	assert_signal_emitted_with_parameters(GameEvents, "command_failed", ["invalid_name"])
	assert_eq(_main.screens().top(), dialog)
	dialog.type_names("Ada", "Dune")
	dialog.submit()
	_main._process(0.0)
	assert_eq(_main.screens().top(), sheet)
	assert_string_contains(sheet.shown_text(), "Ada Dune")


func test_eviction_asks_a_confirmation_then_closes_the_sheet() -> void:
	var sheet: ResidentSheet = _sheet(3)
	assert_false(sheet.action_button("evict").disabled)
	var dialog: ConfirmDialog = sheet.evict()
	assert_true(_main.store.residents.has(3))
	dialog.press_confirm()
	_main._process(0.0)
	assert_false(_main.store.residents.has(3))
	assert_null(_main.screens().top())


func test_change_room_opens_the_choice_of_the_room() -> void:
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	_main._process(0.0)
	var sheet: ResidentSheet = _sheet(3)
	var dialog: AssignDialog = sheet.change_room()
	dialog.press(9)
	_main._process(0.0)
	assert_eq(_main.screens().top(), sheet)
	var resident: Dictionary = _main.store.residents[3]
	var room: int = resident.get("room")
	assert_eq(room, 9)


func test_list_shows_rarity_in_its_colour_and_sorts_by_it() -> void:
	_main.open_resident_list()
	var list: ResidentList = _main.screens().find(ResidentList)
	var resident: Dictionary = _main.store.residents[3]
	var rarity: String = resident.get("rarity")
	var name: String = _main.content.display_name(_main.content.rarity_def(rarity))
	assert_eq(list.cell_text(3, ResidentList.COLUMN_RARITY), name)
	list.sort_by(ResidentList.COLUMN_RARITY)
	var ranks: Array = []
	for id: int in list.shown_ids():
		var shown: Dictionary = _main.store.residents[id]
		var other: String = shown.get("rarity")
		ranks.append(_main.content.rarity_def(other).get("rank"))
	var sorted: Array = ranks.duplicate()
	sorted.sort()
	assert_eq(ranks, sorted)
	list.sort_by(ResidentList.COLUMN_LEVEL)
	assert_eq(list.shown_ids().size(), _main.store.residents.size())


func test_tapping_a_resident_of_the_view_opens_its_sheet() -> void:
	var camera: ShelterCamera = _main.camera()
	var view: ResidentView = _main.residents().resident_view(3)
	var world: Vector2 = _main.shelter().to_global(view.position + Vector2(0, -15))
	var at: Vector2 = (
		(world - camera.position) * camera.zoom + camera.get_viewport_rect().size / 2.0
	)
	for pressed: bool in [true, false]:
		var event: InputEventMouseButton = InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = pressed
		event.position = at
		camera._unhandled_input(event)
	var sheet: ResidentSheet = _main.screens().find(ResidentSheet)
	assert_not_null(sheet)


func _sheet(id: int) -> ResidentSheet:
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), id)
	return sheet
