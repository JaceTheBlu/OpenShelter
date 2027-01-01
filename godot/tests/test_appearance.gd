extends GutTest
## The appearance of the residents (R.26): given by the core, drawn by the views, changed at the
## hair salon.

const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "user://test_saves/appearance.json"
const SUFFIXES: Array[String] = ["", ".tmp", ".bak", ".corrupt"]

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	Audio.silence()
	_remove_save()
	_main = BOOT_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = SAVE
	_main.game_seed = 1
	add_child_autofree(_main)
	_main.set_process(false)
	var title: TitleScreen = _main.screens().find(TitleScreen)
	title.press("new")
	(_main.screens().find(ModeScreen) as ModeScreen).choose("test:normal")
	_main._process(0.0)
	while _main.screens().count() > 0:
		_main.screens().close_top()


func after_all() -> void:
	_remove_save()


func test_the_snapshot_gives_the_shape_and_the_colours_of_a_resident() -> void:
	var resident: Dictionary = _client()
	var look: Dictionary = resident["look"]
	assert_true(str(look["hair"]).begins_with("#"))
	assert_true(str(look["outfit"]).begins_with("#"))
	assert_ne(str(look["style"]), "")
	var view: ResidentView = autofree(ResidentView.new())
	view.bind(resident)
	assert_eq(view.hair_style(), str(look["style"]))
	assert_eq(view.outfit_color(), Color.from_string(str(look["outfit"]), Color.BLACK))


func test_without_a_salon_nothing_can_be_confirmed() -> void:
	var dialog: AppearanceDialog = _open(_client_id())
	dialog.choose_outfit(1 if dialog.chosen()["outfit_color"] != 1 else 2)
	assert_true(dialog.confirm_button().disabled)


func test_the_preview_follows_the_choices_and_the_salon_applies_them() -> void:
	_build_salon()
	var id: int = _client_id()
	var dialog: AppearanceDialog = _open(id)
	assert_true(dialog.confirm_button().disabled, "nothing changed yet")
	var before: Dictionary = dialog.chosen()
	dialog.change_style(1)
	var worn: int = before["outfit_color"]
	dialog.choose_outfit((worn + 1) % 6)
	assert_false(dialog.confirm_button().disabled)
	var shown: ResidentView = dialog.preview()
	var colors: Array = _main.content.definitions["appearance"]["outfit_colors"]
	var wanted: Color = Color.from_string(str(colors[dialog.chosen()["outfit_color"]]), Color.BLACK)
	assert_eq(shown.outfit_color(), wanted)
	var money: float = _main.store.header["stocks"]["test:cells"]
	dialog.submit()
	assert_null(_main.screens().find(AppearanceDialog))
	_main._process(0.1)
	var after: Dictionary = _main.store.residents[id]["look"]
	var worn_now: int = after["outfit_color"]
	assert_ne(worn_now, worn)
	var left: float = _main.store.header["stocks"]["test:cells"]
	assert_eq(left, money - 40.0)
	assert_eq(_main.residents().resident_view(id).outfit_color(), wanted)


func test_the_sheet_and_the_salon_panel_open_the_dialog() -> void:
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), _client_id())
	assert_false(sheet.action_button("salon").visible)
	var salon: int = _build_salon()
	sheet.refresh()
	assert_true(sheet.action_button("salon").visible)
	sheet.action_button("salon").pressed.emit()
	assert_not_null(_main.screens().find(AppearanceDialog))
	while _main.screens().count() > 0:
		_main.screens().close_top()
	GameEvents.room_selected.emit(salon)
	var panel: RoomPanel = _main.screens().find(RoomPanel)
	panel.press("salon")
	var dialog: AppearanceDialog = _main.screens().find(AppearanceDialog)
	var first: int = dialog.resident_id
	dialog.turn(1)
	assert_ne(dialog.resident_id, first)
	dialog.turn(-1)
	assert_eq(dialog.resident_id, first)


func test_the_salon_panel_tells_what_it_does_and_its_price() -> void:
	GameEvents.room_selected.emit(_build_salon())
	var panel: RoomPanel = _main.screens().find(RoomPanel)
	var text: String = panel.about_text()
	assert_string_contains(text, "Changes the looks.")
	assert_string_contains(text, "costs 40 cells")
	assert_string_contains(text, "At the next level")
	assert_string_contains(text, str(AppearanceDialog.clients(_main).size()))


func _client_id() -> int:
	return AppearanceDialog.clients(_main)[0]


func _client() -> Dictionary:
	return _main.store.residents[_client_id()]


func _open(id: int) -> AppearanceDialog:
	var dialog: AppearanceDialog = AppearanceDialog.new()
	dialog.show_for(_main, _main.screens(), id)
	return dialog


## Builds the salon of the test pack, unlocked from the start; returns its identifier.
func _build_salon() -> int:
	var built: bool = _main.send_command(
		{"type": "build_room", "def": "test:salon", "floor": 0, "column": 4}
	)
	assert_true(built, "salon built")
	_main._process(0.1)
	for id: int in _main.store.rooms:
		var room: Dictionary = _main.store.rooms[id]
		if room.get("def") == "test:salon":
			return id
	return -1


func _remove_save() -> void:
	for suffix: String in SUFFIXES:
		DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE + suffix))
