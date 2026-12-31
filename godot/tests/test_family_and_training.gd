extends GutTest
## Life of the shelter (T2.16): training in the room panel, couple, pregnancy, child, radio,
## arrivals, fallen residents. The state with a family and a fallen resident is the version 2
## save of the core tests.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "res://../crates/core/tests/fixtures/saves/v2_test_minimal.json"
const TEMP_SAVE: String = "user://test_family.json"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")


func after_each() -> void:
	DirAccess.remove_absolute(TEMP_SAVE)
	DirAccess.remove_absolute(TEMP_SAVE + ".bak")


func test_pregnancy_child_and_courtship_are_shown() -> void:
	_start(_family_save())
	var layer: ResidentLayer = _main.residents()
	assert_true(layer.resident_view(4).shows_pregnancy())
	assert_false(layer.resident_view(5).shows_pregnancy())
	assert_lt(layer.resident_view(7).scale.x, 1.0)
	assert_true(_main.shelter().room_view(11).marks().shows_heart())
	assert_false(_main.shelter().room_view(10).marks().shows_heart())
	var panel: RoomPanel = _open(11)
	assert_string_contains(panel.life().shown_text(), "Nora Berg and Bruno Novak")


func test_child_and_pregnant_resident_cannot_be_evicted() -> void:
	_start(_family_save())
	for id: int in [4, 7]:
		var sheet: ResidentSheet = _sheet(id)
		assert_true(sheet.action_button("evict").disabled)
		_main.screens().close(sheet)
	assert_false(_sheet(5).action_button("evict").disabled)


func test_fallen_resident_lies_in_its_room_and_can_be_revived() -> void:
	_start(_family_save())
	var fallen: FallenLayer = _main.get_node("World/Shelter/Fallen")
	var room: RoomView = _main.shelter().room_view(9)
	assert_eq(fallen.body_count(), 1)
	assert_true(room.contains(fallen.body_position(3)))
	var panel: RoomPanel = _open(9)
	var revive: Button = panel.life().fallen_button(3, "revive")
	assert_string_starts_with(revive.text, "Revive (")
	revive.pressed.emit()
	_main._process(0.0)
	assert_true(_main.store.residents.has(3))
	assert_eq(fallen.body_count(), 0)
	assert_null(panel.life().fallen_button(3, "revive"))


func test_removing_a_fallen_resident_asks_a_confirmation() -> void:
	_start(_family_save())
	var panel: RoomPanel = _open(9)
	panel.life().fallen_button(3, "dismiss").pressed.emit()
	var dialog: ConfirmDialog = _main.screens().find(ConfirmDialog)
	assert_true(_main.store.fallen.has(3))
	dialog.press_confirm()
	_main._process(0.0)
	assert_false(_main.store.fallen.has(3))


func test_training_shows_its_progress_in_the_room_panel() -> void:
	_start("")
	_build("test:gym", 4)
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(0.0)
	var panel: RoomPanel = _open(9)
	var text: String = panel.life().shown_text()
	assert_string_contains(text, "Training")
	assert_string_contains(text, "Next point in")


func test_radio_is_not_collected_and_shows_its_call() -> void:
	_start("")
	_build("test:radio", 4)
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(1.0)
	var panel: RoomPanel = _open(9)
	assert_string_contains(panel.life().shown_text(), "Next call in")
	assert_string_contains(panel.life().shown_text(), "Morale bonus")


func test_arrival_opens_a_card_with_the_new_resident() -> void:
	_start("")
	var event: Dictionary = {"type": "resident_arrived", "resident": 3, "source": "radio"}
	GameEvents.sim_event_received.emit(event)
	assert_null(_main.screens().find(ArrivalScreen))
	_main._process(0.0)
	var card: ArrivalScreen = _main.screens().find(ArrivalScreen)
	assert_string_contains(card.shown_text(), "Answered the radio")
	assert_string_contains(_main.feed().last_text, "joins the shelter")
	card.close_card()
	assert_null(_main.screens().find(ArrivalScreen))


func test_events_of_the_residents_have_messages_and_floating_texts() -> void:
	_start(_family_save())
	var events: Array[Dictionary] = [
		{"type": "resident_leveled_up", "resident": 5, "level": 2},
		{"type": "aptitude_trained", "resident": 5, "aptitude": "test:vigor", "value": 4},
		{"type": "couple_formed", "room": 11, "female": 8, "male": 6},
		{"type": "pregnancy_started", "resident": 8, "father": 6},
		{"type": "resident_grew_up", "resident": 7},
		{"type": "resident_revived", "resident": 3, "cost": 1000},
	]
	for event: Dictionary in events:
		GameEvents.sim_event_received.emit(event)
		assert_ne(EventText.floating(_main.content, event), "")
		assert_false(_main.feed().last_text.contains("ui."), _main.feed().last_text)
	assert_eq(_main.feed().last_text, "Ilan Moreau is back on their feet")


func test_offline_report_counts_the_arrivals() -> void:
	_start("")
	var screen: OfflineReportScreen = OfflineReportScreen.new()
	_main.screens().open(screen)
	screen.show_report(_main, _main.screens(), {"arrivals": {"birth": 2, "radio": 1}})
	assert_has(screen.lines, "Births: 2")
	assert_has(screen.lines, "Arrivals by radio: 1")


func test_offline_report_lists_the_ready_crafts() -> void:
	_start("")
	var screen: OfflineReportScreen = OfflineReportScreen.new()
	_main.screens().open(screen)
	screen.show_report(_main, _main.screens(), {"crafts_ready": [1]})
	assert_has(screen.lines, "Crafts ready to collect: Entrance")
	assert_false(screen.lines.has("Nothing happened."))


## Envelope of the family save, dated now so that nothing is caught up.
func _family_save() -> String:
	var envelope: Dictionary = {
		"envelope": 1,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(SAVE)
	}
	return JSON.stringify(envelope)


func _start(envelope: String) -> void:
	if not envelope.is_empty():
		var file: FileAccess = FileAccess.open(TEMP_SAVE, FileAccess.WRITE)
		file.store_string(envelope)
		file.close()
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = "" if envelope.is_empty() else TEMP_SAVE
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_main._process(0.0)


func _build(def: String, column: int) -> void:
	_main.send_command({"type": "build_room", "def": def, "floor": 0, "column": column})
	_main._process(0.0)


func _open(room_id: int) -> RoomPanel:
	GameEvents.room_selected.emit(room_id)
	return _main.screens().find(RoomPanel)


func _sheet(id: int) -> ResidentSheet:
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), id)
	return sheet
