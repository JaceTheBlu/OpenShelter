extends GutTest
## Explorers in the interface (docs/ROADMAP.md T4.15): departure with the care chosen, list of
## explorers, journal, recall, acceleration, loot on return, and the residents outside.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")

var _main: Main


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.save_path = ""
	add_child_autofree(_main)


func _explorer() -> int:
	var ids: Array = _main.store.residents.keys()
	ids.sort()
	return ids[0]


func _send(id: int) -> void:
	var dialog: SendDialog = SendDialog.new()
	dialog.show_for(_main, _main.screens(), id)
	dialog.submit()
	_confirm_risk()
	_main._process(0.0)


## A new explorer without care runs a high risk, which the player confirms.
func _confirm_risk() -> void:
	var confirm: ConfirmDialog = _main.screens().top() as ConfirmDialog
	assert_not_null(confirm)
	confirm.press_confirm()


func _screen() -> ExplorersScreen:
	ExplorersScreen.open_for(_main)
	return _main.screens().find(ExplorersScreen)


func test_the_dialog_carries_what_is_chosen_within_the_stock() -> void:
	var id: int = _explorer()
	var dialog: SendDialog = SendDialog.new()
	dialog.show_for(_main, _main.screens(), id)
	var medkits: CareStepper = dialog.stepper("medkit")
	for i: int in 99:
		medkits.step(1)
	var healing: Dictionary = _main.content.rules.get("healing")
	var resource: String = healing.get("medkit_resource")
	assert_eq(medkits.value, floori(_main.store.stock(resource)))
	medkits.step(-99)
	assert_eq(medkits.value, 0)
	dialog.submit()
	_confirm_risk()
	_main._process(0.0)
	assert_null(_main.screens().find(SendDialog))
	var expeditions: Array = _main.store.expeditions.keys()
	assert_eq(expeditions, [id])
	var resident: Dictionary = _main.store.residents[id]
	var away: String = resident.get("away")
	assert_eq(away, "exploring")


func test_explorers_are_listed_followed_and_recalled() -> void:
	var id: int = _explorer()
	var screen: ExplorersScreen = _screen()
	assert_string_contains(screen.shown_text(), tr("ui.explore.nobody_outside"))
	_send(id)
	screen.refresh_now()
	var card: ExpeditionCard = screen.card(id)
	assert_not_null(card)
	assert_not_null(card.button("recall"))
	assert_null(card.button("clear"))
	_main._process(30.0)
	screen.refresh_now()
	assert_string_contains(screen.shown_text(), ItemFormat.resident_name(_main.store, id))
	card.button("recall").pressed.emit()
	_main._process(0.0)
	screen.refresh_now()
	var expedition: Dictionary = _main.store.expeditions[id]
	var phase: String = expedition.get("phase")
	assert_eq(phase, "returning")
	card = screen.card(id)
	assert_null(card.button("recall"))
	assert_not_null(card.button("accelerate"))


func test_the_journal_is_made_of_the_sentences_of_the_pack() -> void:
	var id: int = _explorer()
	_send(id)
	var journal: Dictionary = _main.ask("expedition_journal", {"resident": id})
	var entries: Array = journal.get("entries")
	assert_false(entries.is_empty())
	var first: Dictionary = entries[0]
	var sentence: String = OutsideFormat.journal_text(first)
	var key: String = first.get("key")
	assert_ne(sentence, key)
	assert_false(sentence.contains("{"), sentence)
	var screen: JournalScreen = _screen().open_journal(id)
	screen.card_list().flush()
	assert_string_contains(screen.shown_text(), sentence)


func test_every_sentence_of_the_journal_can_be_filled() -> void:
	# Every model of the pack, in each language, uses only the values the bridge can give.
	var known: Array[String] = ["resident", "hours", "enemy", "item", "resource", "amount"]
	var marker: RegEx = RegEx.create_from_string("\\{([a-z_]+)\\}")
	for language: String in ["en", "fr"]:
		var texts: Dictionary = _main.ask("texts", {"language": language})
		for key: String in texts:
			if not key.begins_with("journal."):
				continue
			var model: String = texts[key]
			for found: RegExMatch in marker.search_all(model):
				assert_has(known, found.get_string(1), key)


func test_the_loot_is_shown_on_return_and_collected() -> void:
	var id: int = _explorer()
	_send(id)
	_main._process(60.0)
	_main.send_command({"type": "recall_explorer", "resident": id})
	_main._process(60.0)
	var loot: LootScreen = _main.screens().find(LootScreen)
	assert_not_null(loot)
	if loot == null:
		return
	assert_string_contains(loot.shown_text(), ItemFormat.resident_name(_main.store, id))
	loot.close_card()
	var screen: ExplorersScreen = _screen()
	var card: ExpeditionCard = screen.card(id)
	card.button("clear").pressed.emit()
	_main._process(0.0)
	screen.refresh_now()
	assert_null(screen.card(id))
	assert_true(_main.store.expeditions.is_empty())


func test_a_resident_outside_leaves_the_shelter_and_keeps_its_sheet() -> void:
	var id: int = _explorer()
	var layer: ResidentLayer = _main.get_node("World/Shelter/Residents")
	assert_not_null(layer.resident_view(id))
	_send(id)
	await wait_process_frames(1)
	# It walks to the door first (R.16), and cannot be taken there any more.
	var way_out: ResidentView = layer.resident_view(id)
	if way_out != null:
		assert_ne(layer.resident_at(way_out.position + Vector2(0, -10)), id)
	layer.finish_journeys()
	assert_null(layer.resident_view(id))
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), id)
	assert_false(sheet.action_button("room").visible)
	assert_false(sheet.action_button("explore").visible)
	assert_true(sheet.action_button("expedition").visible)


func test_the_picker_lists_those_who_can_leave() -> void:
	var id: int = _explorer()
	_send(id)
	var picker: ExplorerPicker = _screen().open_picker()
	picker.card_list().flush()
	var keys: Array = picker.card_list().shown_keys()
	assert_false(keys.has(id))
	assert_eq(keys.size(), _main.store.residents.size() - 1)
	var other: int = keys[0]
	var dialog: SendDialog = picker.choose(other)
	assert_eq(dialog.resident_id, other)
