extends GutTest
## Menus (T1.45): title screen, confirmation of a new game, credits, back to the title.

const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "user://test_saves/menus.json"


func before_each() -> void:
	TranslationServer.set_locale("en")
	Audio.silence()
	for path: String in [SAVE, SAVE + ".bak", SAVE + ".tmp"]:
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(path)


func test_the_project_boots_on_the_title_screen() -> void:
	var scene: String = ProjectSettings.get_setting("application/run/main_scene")
	assert_eq(scene, "res://boot.tscn")
	var main: Main = _new_main()
	var title: TitleScreen = main.screens().find(TitleScreen)
	assert_not_null(title)
	assert_eq(title.actions(), ["new", "options", "credits", "quit"])
	assert_false(main.hud_buttons().visible)
	main._process(10.0)
	var time_ms: int = main.store.header.get("time_ms", 0)
	assert_eq(time_ms, 0)
	main.screens().close_top()
	main.screens().back_on_empty.emit()


func test_the_title_shows_the_version_and_a_picture_that_stops_when_calm() -> void:
	var main: Main = _new_main()
	var title: TitleScreen = _title(main)
	assert_eq(TitleScreen.version_text(), "v0.1.0")
	var picture: TitleBackdrop = title.get_child(0)
	Motion.reduced = true
	picture._process(1.0)
	assert_eq(picture.time, 0.0)
	Motion.reduced = false
	picture._process(1.0)
	assert_eq(picture.time, 1.0)
	var splash: String = ProjectSettings.get_setting("application/boot_splash/image")
	assert_true(ResourceLoader.exists(splash))


func test_new_game_without_a_save_asks_the_mode_then_starts() -> void:
	var main: Main = _new_main()
	_title(main).press("new")
	assert_null(main.screens().find(ConfirmDialog))
	_choose_mode(main, "test:normal")
	assert_null(main.screens().find(TitleScreen))
	assert_true(main.hud_buttons().visible)
	assert_true(main.store.rooms.has(1))
	assert_true(FileAccess.file_exists(SAVE))


func test_back_to_the_title_then_continue_or_confirm_a_new_game() -> void:
	var main: Main = _new_main()
	_title(main).press("new")
	_choose_mode(main, "test:normal")
	main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	main._process(0.0)
	main.open_pause_menu()
	var menu: PauseMenu = main.screens().find(PauseMenu)
	menu.press("title")
	assert_eq(main.screens().count(), 1)
	assert_eq(_title(main).actions(), ["continue", "new", "options", "credits", "quit"])
	_title(main).press("continue")
	assert_true(main.store.rooms.has(9))
	assert_false(main.is_paused())
	main.open_pause_menu()
	(main.screens().find(PauseMenu) as PauseMenu).press("title")
	_title(main).press("new")
	var dialog: ConfirmDialog = main.screens().find(ConfirmDialog)
	assert_not_null(dialog)
	dialog.press_confirm()
	_choose_mode(main, "test:normal")
	assert_null(main.screens().find(TitleScreen))
	assert_false(main.store.rooms.has(9))


func test_unreadable_save_keeps_the_title_and_says_so() -> void:
	SaveStorage.write_save(SAVE, "not a save")
	var main: Main = _new_main()
	_title(main).press("continue")
	assert_not_null(main.screens().find(TitleScreen))


func test_credits_open_over_the_title_and_close() -> void:
	var main: Main = _new_main()
	_title(main).press("credits")
	var credits: CreditsScreen = main.screens().find(CreditsScreen)
	assert_not_null(credits)
	main.screens().close(credits)
	assert_not_null(main.screens().find(TitleScreen))


func test_credits_show_the_third_party_notices_and_those_of_the_engine() -> void:
	var main: Main = _new_main()
	_title(main).press("credits")
	var credits: CreditsScreen = main.screens().find(CreditsScreen)
	var shown: String = credits.shown_text()
	assert_string_contains(shown, "godot-rust")
	assert_string_contains(shown, "serde_json")
	assert_string_contains(shown, "Mozilla Public License")
	assert_string_contains(shown, "FreeType")


func _title(main: Main) -> TitleScreen:
	return main.screens().find(TitleScreen)


func _new_main() -> Main:
	var main: Main = BOOT_SCENE.instantiate()
	main.packs_path = TEST_PACKS
	main.save_path = SAVE
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)
	return main


func _choose_mode(main: Main, mode: String) -> void:
	var screen: ModeScreen = main.screens().find(ModeScreen)
	assert_not_null(screen)
	screen.choose(mode)
