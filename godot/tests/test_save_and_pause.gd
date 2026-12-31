extends GutTest
## Automatic save, offline report and pause menu (T1.26).

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "user://test_saves/shelter.json"


func before_each() -> void:
	TranslationServer.set_locale("en")
	for path: String in [SAVE, SAVE + ".bak", SAVE + ".tmp"]:
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(path)


func test_game_is_saved_every_minute_of_game_time() -> void:
	var main: Main = _new_main()
	main._process(30.0)
	assert_false(FileAccess.file_exists(SAVE))
	main._process(31.0)
	assert_true(FileAccess.file_exists(SAVE))


func test_saved_game_is_loaded_and_the_time_away_reported() -> void:
	var first: Main = _new_main()
	first.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	assert_true(first.save_now())
	first.free()
	# Pretend the save was written two hours ago.
	var envelope: Dictionary = JSON.parse_string(SaveStorage.read_save(SAVE))
	envelope["saved_at"] = Time.get_unix_time_from_system() - 7200.0
	SaveStorage.write_save(SAVE, JSON.stringify(envelope))
	var main: Main = _new_main()
	assert_true(main.store.rooms.has(9))
	var report: OfflineReportScreen = main.screens().find(OfflineReportScreen)
	assert_not_null(report)
	assert_has(report.lines, "Time away: 2 h 00 min")
	assert_has(report.lines, "Consumed:")


func test_short_time_away_shows_no_report() -> void:
	var first: Main = _new_main()
	first.save_now()
	first.free()
	var main: Main = _new_main()
	assert_null(main.screens().find(OfflineReportScreen))


func test_pause_menu_stops_the_game_and_resumes() -> void:
	var main: Main = _new_main()
	main.open_pause_menu()
	assert_true(main.is_paused())
	var time_before: int = main.store.header.get("time_ms", 0)
	main._process(5.0)
	var time_after: int = main.store.header.get("time_ms", 0)
	assert_eq(time_after, time_before)
	var menu: PauseMenu = main.screens().find(PauseMenu)
	menu.press("save")
	assert_true(FileAccess.file_exists(SAVE))
	assert_eq(main.feed().last_text, "Game saved.")
	menu.press("resume")
	await wait_process_frames(1)
	assert_false(main.is_paused())


func test_back_with_no_screen_opens_the_pause_menu() -> void:
	var main: Main = _new_main()
	main.screens().back_on_empty.emit()
	assert_not_null(main.screens().find(PauseMenu))


func _new_main() -> Main:
	var main: Main = MAIN_SCENE.instantiate()
	main.packs_path = TEST_PACKS
	main.save_path = SAVE
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)
	return main
