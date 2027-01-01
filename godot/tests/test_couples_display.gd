extends GutTest
## Sexes and couples (R.14): the silhouettes and symbols, the couple of a dormitory of the `base`
## pack from the courtship to the birth to come, and why nothing happens.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const DORMITORY: String = "base:dormitory"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	Audio.silence()
	_main = MAIN_SCENE.instantiate()
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	var command: Dictionary = {"type": "build_room", "def": DORMITORY, "floor": 0, "column": 4}
	assert_true(_main.send_command(command))
	_main._process(0.0)


func test_women_and_men_are_drawn_differently() -> void:
	for sex: String in ["female", "male"]:
		var id: int = _resident(sex)
		assert_eq(_main.residents().resident_view(id).shows_female(), sex == "female")
	assert_ne(SexIcon.texture("female"), SexIcon.texture("male"))


func test_the_sheet_the_list_and_the_dialogs_show_the_sex() -> void:
	var woman: int = _resident("female")
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), woman)
	assert_string_contains(sheet.shown_text(), "Woman")
	var dialog: AssignDialog = sheet.change_room()
	assert_true(_has_symbol(dialog, "female"))
	while _main.screens().count() > 0:
		_main.screens().close_top()
	_main.open_resident_list()
	var list: ResidentList = _main.screens().find(ResidentList)
	assert_eq(list.shown_sex(woman), SexIcon.texture("female"))
	var everybody: int = list.shown_ids().size()
	list.filter_sex("female")
	var women: Array[int] = list.shown_ids()
	list.filter_sex("male")
	assert_eq(women.size() + list.shown_ids().size(), everybody)
	assert_has(women, woman)
	assert_does_not_have(list.shown_ids(), woman)
	var card: ArrivalScreen = ArrivalScreen.new()
	card.setup(_main, _main.screens())
	_main.screens().open(card, false)
	card.add_arrival(woman, "wanderer")
	assert_true(_has_symbol(card, "female"))
	assert_string_contains(card.shown_text(), "Woman")


func test_an_empty_or_single_sex_dormitory_says_why() -> void:
	var panel: RoomPanel = _open_dormitory()
	assert_string_contains(panel.life().shown_text(), "Nobody here")
	var women: Array[int] = _residents_of("female")
	_assign(women[0])
	panel.refresh()
	assert_string_contains(panel.life().shown_text(), "Only one adult")
	_assign(women[1])
	panel.refresh()
	assert_string_contains(panel.life().shown_text(), "same sex")


func test_a_woman_and_a_man_meet_then_form_a_couple_and_expect_a_child() -> void:
	var woman: int = _resident("female")
	var man: int = _resident("male")
	_assign(woman)
	_assign(man)
	_main._process(20.0)
	var room: RoomView = _main.shelter().room_view(_dormitory())
	assert_true(room.marks().shows_heart())
	var first: ResidentView = _main.residents().resident_view(woman)
	var second: ResidentView = _main.residents().resident_view(man)
	for step: int in 100:
		first.walk(0.1)
		second.walk(0.1)
	assert_true(first.is_meeting() and second.is_meeting())
	assert_lt(first.position.x, second.position.x)
	assert_eq([first.facing(), second.facing()], [1.0, -1.0], "they face each other")
	var panel: RoomPanel = _open_dormitory()
	assert_string_contains(panel.life().shown_text(), "are getting to know each other")
	assert_string_contains(panel.life().shown_text(), "% · ")
	# Charm 1 at least each: 20 + 2 × 6 = 32 bp/s, 312.5 s at most.
	watch_signals(Audio)
	_main._process(300.0)
	assert_false(room.marks().shows_heart())
	assert_true(first.shows_pregnancy())
	assert_false(first.is_meeting())
	assert_signal_emitted_with_parameters(Audio, "played", ["couple"], 0)
	panel.refresh()
	assert_string_contains(panel.life().shown_text(), "are a couple")
	assert_string_contains(panel.life().shown_text(), "is expecting: birth in")
	assert_string_contains(panel.life().shown_text(), "No one is free")


func test_a_birth_has_its_own_sound() -> void:
	watch_signals(Audio)
	GameEvents.sim_event_received.emit(
		{"type": "resident_arrived", "resident": 3, "source": "birth"}
	)
	assert_signal_emitted_with_parameters(Audio, "played", ["birth"])


func _residents_of(sex: String) -> Array[int]:
	var ids: Array[int] = []
	for resident: Dictionary in _main.store.residents.values():
		if resident.get("sex") == sex:
			ids.append(resident.get("id", 0))
	ids.sort()
	return ids


func _resident(sex: String) -> int:
	return _residents_of(sex)[0]


func _dormitory() -> int:
	for room: Dictionary in _main.store.rooms.values():
		if room.get("def") == DORMITORY:
			return room.get("id", -1)
	return -1


func _assign(resident: int) -> void:
	var command: Dictionary = {
		"type": "assign_resident", "resident": resident, "room": _dormitory()
	}
	assert_true(_main.send_command(command))
	_main._process(0.0)
	_main.residents().finish_journeys()


func _open_dormitory() -> RoomPanel:
	GameEvents.room_selected.emit(_dormitory())
	return _main.screens().find(RoomPanel)


func _has_symbol(screen: Control, sex: String) -> bool:
	for node: Node in screen.find_children("*", "TextureRect", true, false):
		if node.get_meta("sex", "") != "" and (node as TextureRect).texture == SexIcon.texture(sex):
			return true
	return false
