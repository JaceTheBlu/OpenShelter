extends GutTest
## Objectives, achievements, visitor, seasons, door and mode (docs/ROADMAP.md T5.18), on the
## version 5 saved game of the core tests (a visitor in room 9) and on new games.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "res://../crates/core/tests/fixtures/saves/v5_test_minimal.json"
const SAVE_PATH: String = "user://test_saves/phase5_ui.json"
const BASE_PACKS: String = "res://../packs"
const ENTRANCE: int = 1
const VISITED: int = 9
const OUTSIDE_SEASONS: Dictionary = {"year": 2027, "month": 7, "day": 15}
const WINTER: Dictionary = {"year": 2027, "month": 12, "day": 24}

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	CalendarClock.fixed_date = OUTSIDE_SEASONS
	if FileAccess.file_exists(SAVE_PATH):
		DirAccess.remove_absolute(SAVE_PATH)


func after_all() -> void:
	CalendarClock.fixed_date = OUTSIDE_SEASONS
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_the_date_is_sent_at_start_and_when_the_day_changes() -> void:
	var main: Main = _new_game()
	assert_eq(_calendar(main), OUTSIDE_SEASONS)
	CalendarClock.fixed_date = WINTER
	main._process(CalendarClock.CHECK_PERIOD)
	main._process(0.0)
	assert_eq(_calendar(main), WINTER)
	var seasons: Array = main.store.header.get("active_seasons", [])
	assert_eq(seasons, ["test:winter"])


func test_the_date_is_sent_after_a_catch_up() -> void:
	var main: Main = _new_game()
	CalendarClock.fixed_date = WINTER
	main.catch_up(1000)
	main._process(0.0)
	assert_eq(_calendar(main), WINTER)


func test_a_season_draws_its_decorations() -> void:
	var main: Main = _loaded()
	var decor: SeasonDecor = main.shelter().get_node("Decor")
	assert_eq(decor.shown_keys(), [])
	main.store.header["decor"] = ["longest_night", "unknown"]
	main.shelter().rooms_updated.emit({}, false)
	assert_eq(decor.shown_keys(), ["longest_night"])


## On the `base` pack, which has the rules of the visitor: a new game with a visitor at the
## entrance.
func test_the_visitor_is_caught_by_a_tap_in_its_room() -> void:
	var main: Main = _visited()
	var layer: VisitorLayer = main.shelter().get_node("Visitor")
	assert_eq(layer.visitor_room(), ENTRANCE)
	assert_false(layer.try_catch(layer.visitor_position() + Vector2(500, 0), 22.0))
	var cells: float = main.store.stock("base:cells")
	main._on_world_clicked(main.shelter().to_global(layer.visitor_position()))
	main._process(0.0)
	assert_eq(layer.visitor_room(), -1)
	assert_false(layer.visible)
	assert_gt(main.store.stock("base:cells"), cells)


func test_an_objective_shows_its_progress_and_its_reward_is_claimed() -> void:
	var main: Main = _loaded()
	main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 7})
	main._process(0.0)
	var extras_button: Button = main.get_node("Hud/ObjectivesButton")
	assert_true(extras_button.visible)
	assert_eq(extras_button.text, "Objectives (1)")
	var screen: ObjectivesScreen = _open_objectives(main)
	screen.card_list().flush()
	assert_eq(screen.buttons("Claim").size(), 1)
	assert_string_contains(screen.shown_text(), "1 / 1")
	assert_string_contains(screen.shown_text(), "Reward: ")
	screen.buttons("Claim")[0].pressed.emit()
	main._process(0.0)
	assert_eq(extras_button.text, "Objectives")


func test_another_objective_waits_for_its_delay() -> void:
	var main: Main = _loaded()
	var screen: ObjectivesScreen = _open_objectives(main)
	screen.card_list().flush()
	screen.reroll(0)
	main._process(0.0)
	screen.card_list().flush()
	var delay: int = main.ask("objective_reroll_delay")
	assert_gt(delay, 0)
	assert_eq(screen.buttons("Change").size(), 0)
	var buttons: Array[Node] = screen.card_list().get_child(0).find_children(
		"*", "Button", true, false
	)
	var last: Button = buttons[-1]
	assert_string_contains(last.text, "Change in")


func test_the_objectives_are_not_asked_again_at_every_frame() -> void:
	var main: Main = _loaded()
	main.set_process(false)
	var screen: ObjectivesScreen = _open_objectives(main)
	var count: int = screen.refresh_count()
	for frame: int in 30:
		main._process(1.0 / 60.0)
	assert_eq(screen.refresh_count(), count, "half a second without any change")
	for frame: int in 60:
		main._process(1.0 / 60.0)
	assert_eq(screen.refresh_count(), count + 1, "then once a second")


func test_the_achievements_show_their_progress() -> void:
	var main: Main = _loaded()
	var screen: ObjectivesScreen = _open_objectives(main)
	screen.show_tab(true)
	screen.card_list().flush()
	assert_string_contains(screen.shown_text(), "/ 30")
	assert_eq(screen.card_list().shown_keys(), ["test:builder"])


func test_the_objective_and_season_events_have_a_message_and_a_sound() -> void:
	var main: Main = _loaded()
	var events: Array[Dictionary] = [
		{"type": "objective_completed", "slot": 0},
		{"type": "objective_claimed", "slot": 0, "objective": "test:build"},
		{"type": "achievement_unlocked", "achievement": "test:builder"},
		{"type": "visitor_appeared", "room": VISITED},
		{"type": "visitor_caught", "cells": 5000, "crate": null},
		{"type": "visitor_left"},
		{"type": "season_started", "season": "test:winter"},
		{"type": "season_ended", "season": "test:winter"},
	]
	for event: Dictionary in events:
		var type: String = event["type"]
		GameEvents.sim_event_received.emit(event)
		var shown: String = main.feed().last_text
		assert_false(shown.is_empty() or shown.begins_with("ui."), type)
		assert_false(shown.contains("%"), type)
		assert_true(Audio.EVENT_SOUNDS.has(type), type)


func test_the_panel_of_the_entrance_shows_the_door() -> void:
	var main: Main = _new_game()
	GameEvents.room_selected.emit(1)
	var panel: RoomPanel = main.screens().find(RoomPanel)
	assert_string_contains(panel.door_text(), "Door: 300 health")
	assert_string_contains(panel.door_text(), "After upgrade: 600")
	panel.open_upgrade().press_confirm()
	main._process(0.0)
	panel.refresh()
	assert_string_contains(panel.door_text(), "Door: 600 health")


func test_the_new_game_is_started_in_the_chosen_mode_and_keeps_one_save() -> void:
	var main: Main = BOOT_SCENE.instantiate()
	main.packs_path = TEST_PACKS
	main.game_seed = 1
	main.save_path = SAVE_PATH
	add_child_autofree(main)
	main.set_process(false)
	var title: TitleScreen = main.screens().find(TitleScreen)
	# Nothing loads an older game: the only save is continued.
	assert_false(title.actions().has("load"))
	title.press("new")
	var modes: ModeScreen = main.screens().find(ModeScreen)
	assert_not_null(modes)
	modes.choose("test:hard")
	var mode: String = main.store.header.get("mode")
	assert_eq(mode, "test:hard")
	assert_true(FileAccess.file_exists(SAVE_PATH))
	var screen: ObjectivesScreen = _open_objectives(main)
	assert_string_contains(screen.shown_text(), "Game mode: ")


func _calendar(main: Main) -> Dictionary:
	var date: Dictionary = main.store.header.get("calendar", {})
	return date


func _open_objectives(main: Main) -> ObjectivesScreen:
	var screen: ObjectivesScreen = ObjectivesScreen.new()
	screen.show_objectives(main, main.screens())
	return screen


func _visited() -> Main:
	var bridge: SimulationBridge = SimulationBridge.new()
	var errors: Array = bridge.load_packs(ProjectSettings.globalize_path(BASE_PACKS))
	assert_eq(errors.size(), 0)
	bridge.new_game(1, "", "")
	var saved: String = bridge.save()
	var visitor: String = '"visitor":{"room":%d,"leaves_at":100000}' % ENTRANCE
	assert_string_contains(saved, '"visitor":null')
	_write_save(saved.replace('"visitor":null', visitor))
	var main: Main = _main_of(SAVE_PATH, BASE_PACKS)
	main.save_path = ""
	return main


func _write_save(game: String) -> void:
	var envelope: Dictionary = {
		"envelope": 1, "saved_at": Time.get_unix_time_from_system(), "game": game
	}
	DirAccess.make_dir_recursive_absolute(SAVE_PATH.get_base_dir())
	var file: FileAccess = FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()


func _new_game() -> Main:
	return _main_of("")


func _loaded() -> Main:
	_write_save(FileAccess.get_file_as_string(ProjectSettings.globalize_path(SAVE)))
	var main: Main = _main_of(SAVE_PATH)
	main.save_path = ""
	return main


func _main_of(save: String, packs: String = TEST_PACKS) -> Main:
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = packs
	_main.game_seed = 1
	_main.save_path = save
	add_child_autofree(_main)
	_main.set_process(false)
	_main._process(0.0)
	while _main.screens().count() > 0:
		_main.screens().close_top()
	return _main
