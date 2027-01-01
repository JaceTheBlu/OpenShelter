extends GutTest
## The name of the shelter (R.25): proposed on the screen of a new game, shown and changed from
## the pause menu.

const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "user://test_saves/shelter_name.json"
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


func after_all() -> void:
	_remove_save()


func test_a_new_game_proposes_a_name_of_the_packs_and_keeps_the_typed_one() -> void:
	var screen: ModeScreen = _new_game_screen()
	assert_eq(screen.typed_name(), "Cairn")
	screen.type_name("   ")
	screen.choose("test:normal")
	assert_not_null(_main.screens().find(ModeScreen))
	screen.type_name("Les Glycines")
	screen.choose("test:normal")
	assert_null(_main.screens().find(ModeScreen))
	var shown: String = _main.store.header.get("shelter_name", "")
	assert_eq(shown, "Les Glycines")


func test_the_pause_menu_shows_the_name_and_renames_the_shelter() -> void:
	_new_game_screen().choose("test:normal")
	_main.open_pause_menu()
	var menu: PauseMenu = _main.screens().find(PauseMenu)
	assert_eq(menu.shown_name(), "Cairn")
	menu.press("rename")
	var dialog: ShelterNameDialog = _main.screens().find(ShelterNameDialog)
	watch_signals(GameEvents)
	dialog.type_name(" ")
	dialog.submit()
	assert_signal_emitted_with_parameters(GameEvents, "command_failed", ["invalid_shelter_name"])
	assert_not_null(_main.screens().find(ShelterNameDialog))
	dialog.type_name("Solstice")
	dialog.submit()
	assert_null(_main.screens().find(ShelterNameDialog))
	_main.set_process(false)
	_main._paused = false
	_main._process(0.0)
	assert_eq(menu.shown_name(), "Solstice")


func _new_game_screen() -> ModeScreen:
	var title: TitleScreen = _main.screens().find(TitleScreen)
	title.press("new")
	return _main.screens().find(ModeScreen)


func _remove_save() -> void:
	for suffix: String in SUFFIXES:
		if FileAccess.file_exists(SAVE + suffix):
			DirAccess.remove_absolute(SAVE + suffix)
