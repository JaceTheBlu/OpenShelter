extends GutTest
## Smoke test of the main scene: packs loaded at start, game time shown, errors listed.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const INVALID_PACKS: String = "res://../crates/core/tests/fixtures/packs/invalid_several_errors"


func before_each() -> void:
	TranslationServer.set_locale("en")


func test_valid_packs_start_a_game_that_advances_each_frame() -> void:
	watch_signals(GameEvents)
	var main: Main = _start_main(TEST_PACKS)
	assert_true(main.is_game_running())
	assert_signal_emitted(GameEvents.game_started)
	assert_null(main.get_node_or_null("Hud/DataErrorScreen"))
	# Frames are driven by hand so that the elapsed time is exact.
	main.set_process(false)
	main._process(1.0)
	main._process(0.25)
	var label: Label = main.get_node("Hud/GameTimeLabel")
	assert_eq(label.text, "Game time: 00:00:01")
	main._process(60.0)
	assert_eq(label.text, "Game time: 00:01:01")


func test_invalid_packs_show_the_data_error_screen() -> void:
	watch_signals(GameEvents)
	var main: Main = _start_main(INVALID_PACKS)
	assert_false(main.is_game_running())
	assert_signal_emitted(GameEvents.packs_load_failed)
	var screen: DataErrorScreen = main.get_node("Hud/DataErrorScreen")
	assert_gt(screen.error_count(), 1)
	var label: Label = main.get_node("Hud/GameTimeLabel")
	assert_false(label.visible)


func test_game_time_is_translated() -> void:
	TranslationServer.set_locale("fr")
	var main: Main = _start_main(TEST_PACKS)
	var label: Label = main.get_node("Hud/GameTimeLabel")
	assert_eq(label.text, "Temps de jeu : 00:00:00")


func _start_main(packs: String) -> Main:
	var main: Main = MAIN_SCENE.instantiate()
	main.packs_path = packs
	add_child_autofree(main)
	return main
