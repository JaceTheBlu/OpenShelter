extends GutTest
## Animals, robots and crates (docs/ROADMAP.md T5.17), on the version 5 saved game of the core
## tests: a robot on floor 0, one exploring, two crates of boxes, a pet in the inventory.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "res://../crates/core/tests/fixtures/saves/v5_test_minimal.json"
const SAVE_PATH: String = "user://test_saves/phase5_items.json"
const HOUND: int = 12
const FLOOR_ROBOT: int = 10
const AWAY_ROBOT: int = 11

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	var envelope: Dictionary = {
		"envelope": 1,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(ProjectSettings.globalize_path(SAVE)),
	}
	DirAccess.make_dir_recursive_absolute(SAVE_PATH.get_base_dir())
	var file: FileAccess = FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = SAVE_PATH
	add_child_autofree(_main)
	_main.save_path = ""
	_main.set_process(false)
	_main._process(0.0)
	while _main.screens().count() > 0:
		_main.screens().close_top()


func after_all() -> void:
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_the_hud_offers_the_robots_and_counts_the_crates() -> void:
	var row: HBoxContainer = _main.hud_buttons()
	var robots: Button = row.get_node("RobotsButton")
	var crates: Button = row.get_node("CratesButton")
	assert_true(robots.visible)
	assert_true(crates.visible)
	assert_eq(crates.text, "Crates (3)")


func test_a_robot_is_drawn_on_its_floor_until_it_is_stored() -> void:
	var layer: RobotLayer = _main.shelter().get_node("Robots")
	assert_eq(layer.shown_count(), 1)
	var sprite: Sprite2D = layer.sprite_of(FLOOR_ROBOT)
	assert_between(sprite.position.y, 0.0, ShelterView.CELL.y)
	var screen: RobotsScreen = _open_robots()
	var dialog: RobotFloorDialog = screen.choose_floor(FLOOR_ROBOT)
	dialog.choose(-1)
	_main._process(0.0)
	assert_eq(layer.shown_count(), 0)
	assert_null(_main.screens().find(RobotFloorDialog))


func test_an_exploring_robot_is_called_back() -> void:
	var screen: RobotsScreen = _open_robots()
	screen.card_list().flush()
	var recall: Array[Button] = screen.buttons("Call back")
	assert_eq(recall.size(), 1)
	assert_false(recall[0].disabled)
	recall[0].pressed.emit()
	_main._process(0.0)
	var robot: Dictionary = _main.store.robots[AWAY_ROBOT]
	var place: String = robot.get("place")
	assert_eq(place, "returning")
	assert_string_contains(screen.shown_text(), "Back in")
	assert_eq(screen.buttons("Call back").size(), 0)


func test_a_crate_is_opened_card_by_card_with_the_results_of_the_core() -> void:
	var screen: CratesScreen = CratesScreen.new()
	screen.show_crates(_main, _main.screens())
	screen.card_list().flush()
	assert_eq(screen.buttons("Open").size(), 2)
	screen.open_crate("test:box")
	_main._process(0.0)
	var reveal: CrateReveal = _main.screens().find(CrateReveal)
	assert_not_null(reveal)
	var cards: Array = reveal.card_texts()
	assert_eq(reveal.revealed_count(), 1)
	var first: String = cards[0]
	assert_ne(first, "?")
	var hidden: Array = cards.slice(1)
	assert_eq(hidden.count("?"), hidden.size())
	reveal.reveal_all()
	assert_eq(reveal.revealed_count(), cards.size())
	assert_does_not_have(reveal.card_texts(), "?")
	var crates: Button = _main.hud_buttons().get_node("CratesButton")
	assert_eq(crates.text, "Crates (2)")


func test_no_screen_offers_to_buy_anything() -> void:
	var screen: CratesScreen = CratesScreen.new()
	screen.show_crates(_main, _main.screens())
	screen.card_list().flush()
	var offer: RegEx = RegEx.create_from_string("(?i)\\b(buy|purchase|shop|price)\\b")
	for node: Node in screen.find_children("*", "Button", true, false):
		var button: Button = node
		assert_null(offer.search(button.atr(button.text)))


func test_an_animal_is_given_to_a_resident_and_released() -> void:
	var resident: int = _resident_without_pet()
	var inventory: InventoryScreen = InventoryScreen.new()
	inventory.show_inventory(_main, _main.screens())
	inventory.filter_kind("pet")
	assert_eq(inventory.listed_items(), [HOUND] as Array[int])
	inventory.card_list().flush()
	assert_eq(inventory.buttons("Release").size(), 1)
	var dialog: EquipDialog = inventory.equip(HOUND)
	assert_has(dialog.listed_residents(), resident)
	dialog.choose(resident, HOUND)
	_main._process(0.0)
	var wearer: Dictionary = _main.store.residents[resident]
	var worn: int = wearer.get("pet")
	assert_eq(worn, HOUND)
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), resident)
	assert_string_contains(sheet.equipment().slot_text("pet"), "%")
	sheet.equipment().remove("pet")
	_main._process(0.0)
	var released: Dictionary = _main.store.residents[resident]
	var nothing: bool = released.get("pet") == null
	assert_true(nothing)


func test_the_robot_and_crate_events_have_a_message_and_a_sound() -> void:
	var events: Array[Dictionary] = [
		{"type": "crate_received", "crate": "test:box", "count": 2, "source": "quest"},
		{"type": "robot_returned", "robot": FLOOR_ROBOT, "cells": 5000},
		{"type": "robot_broken", "robot": FLOOR_ROBOT},
		{"type": "robot_repaired", "robot": FLOOR_ROBOT},
		{"type": "robot_sent", "robot": FLOOR_ROBOT},
		{"type": "robot_recalled", "robot": FLOOR_ROBOT, "arrives_at": 0},
		{"type": "robot_placed", "robot": FLOOR_ROBOT, "floor": 0},
	]
	for event: Dictionary in events:
		var type: String = event["type"]
		GameEvents.sim_event_received.emit(event)
		assert_false(_main.feed().last_text.is_empty(), type)
		assert_false(_main.feed().last_text.begins_with("ui."), type)
		assert_true(Audio.EVENT_SOUNDS.has(type), type)


func _open_robots() -> RobotsScreen:
	var screen: RobotsScreen = RobotsScreen.new()
	screen.show_robots(_main, _main.screens())
	return screen


func _resident_without_pet() -> int:
	var ids: Array = _main.store.residents.keys()
	ids.sort()
	for id: int in ids:
		var resident: Dictionary = _main.store.residents[id]
		if resident.get("stage", "") == "adult" and resident.get("pet") == null:
			return id
	return -1
