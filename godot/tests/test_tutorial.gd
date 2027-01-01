extends GutTest
## The welcome tutorial (docs/ROADMAP.md R.05): it starts with the first new game, each step ends
## on the event of the game, it can be skipped and played again.

const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const SAVE_PATH: String = "user://test_saves/tutorial.json"
const OPTIONS_PATH: String = "user://test_tutorial_settings.cfg"

var _main: Main
var _path: String


func before_each() -> void:
	TranslationServer.set_locale("fr")
	_path = Options.path
	Options.path = OPTIONS_PATH
	Options.reset()
	_forget_files()
	_main = BOOT_SCENE.instantiate()
	_main.save_path = SAVE_PATH
	_main.game_seed = 1
	add_child_autofree(_main)
	_main.set_process(false)


func after_each() -> void:
	get_tree().root.content_scale_size = Vector2i.ZERO
	_forget_files()
	Options.reset()
	Options.path = _path


func test_a_first_new_game_starts_the_tutorial() -> void:
	assert_eq(_main.tutorial.step(), "", "not on the title screen")
	_new_game()
	assert_eq(_main.tutorial.step(), "build")
	assert_true(_main.tutorial.visible)
	assert_true(_main.tutorial.target_rect().has_area(), "the Build button is framed")


func test_the_bubble_is_no_taller_than_its_text() -> void:
	get_tree().root.content_scale_size = Vector2i(1280, 720)
	_new_game()
	await wait_process_frames(5)
	var bubble: Rect2 = _main.tutorial.bubble_rect()
	assert_lt(bubble.size.y, 220.0, str(bubble))
	var view: Rect2 = _main.get_viewport().get_visible_rect()
	assert_true(view.encloses(bubble), "%s in %s" % [bubble, view])


func test_each_step_ends_on_the_event_of_the_game() -> void:
	_new_game()
	var tutorial: Tutorial = _main.tutorial
	assert_true(
		_main.send_command({"type": "build_room", "def": "base:generator", "floor": 0, "column": 4})
	)
	_main._process(0.0)
	assert_eq(tutorial.step(), "assign")
	assert_true(tutorial.target_rect().has_area(), "the airlock is framed")
	var room: int = _room("base:generator")
	var resident: int = _main.store.residents.keys()[0]
	assert_true(_main.send_command({"type": "assign_resident", "resident": resident, "room": room}))
	_main._process(0.0)
	assert_eq(tutorial.step(), "collect")
	GameEvents.sim_event_received.emit({"type": "production_collected", "room": room})
	assert_eq(tutorial.step(), "objectives")
	var objectives: Button = _main.get_node("Hud/ObjectivesButton")
	objectives.pressed.emit()
	tutorial._process(0.0)
	assert_eq(tutorial.step(), "arrival")
	GameEvents.sim_event_received.emit({"type": "resident_arrived", "source": "birth"})
	assert_eq(tutorial.step(), "arrival", "a birth does not knock at the door")
	GameEvents.sim_event_received.emit({"type": "resident_arrived", "source": "wanderer"})
	assert_eq(tutorial.step(), "arrival", "the newcomer is to be welcomed")
	_main.screens().close(_main.screens().find(ObjectivesScreen))
	var card: ArrivalScreen = ArrivalScreen.new()
	card.setup(_main, _main.screens())
	_main.screens().open(card, false)
	card.close_card()
	await wait_seconds(Motion.SCREEN * 2.0)
	assert_eq(tutorial.step(), "")
	var done: bool = Options.value("tutorial_done")
	assert_true(done)
	assert_false(tutorial.visible)


func test_the_build_step_points_at_the_button_of_the_carousel() -> void:
	_new_game()
	_main.build_menu().open()
	await wait_seconds(Motion.SCREEN * 2.0)
	var tutorial: Tutorial = _main.tutorial
	tutorial._process(0.0)
	assert_true(tutorial.visible)
	var screen: BuildScreen = _main.screens().find(BuildScreen)
	assert_eq(tutorial.target_rect(), screen.build_button().get_global_rect())
	assert_true(tutorial.target_rect().has_area())
	var bubble: Rect2 = tutorial.bubble_rect()
	var panel: Control = screen.build_button().get_parent().get_parent().get_parent()
	assert_false(bubble.intersects(panel.get_global_rect()), "the bubble leaves the panel read")
	Options.set_value("text_size", 2)
	await wait_seconds(Motion.SCREEN * 2.0)
	bubble = tutorial.bubble_rect()
	assert_false(bubble.intersects(panel.get_global_rect()), "%s %s" % [bubble, panel])
	Options.set_value("text_size", 0)


func test_the_bubble_follows_the_game_time_option() -> void:
	get_tree().root.content_scale_size = Vector2i(1280, 720)
	_new_game()
	var objectives: Button = _main.get_node("Hud/ObjectivesButton")
	for shown: bool in [false, true]:
		Options.set_value("show_play_time", shown)
		_main.tutorial._process(0.0)
		await wait_process_frames(3)
		var bubble: Rect2 = _main.tutorial.bubble_rect()
		assert_false(bubble.intersects(objectives.get_global_rect()), "%s %s" % [shown, bubble])
		assert_lt(bubble.position.y - objectives.get_global_rect().end.y, 24.0, str(shown))


func test_the_frame_of_a_room_crosses_nothing_of_the_hud() -> void:
	get_tree().root.content_scale_size = Vector2i(1280, 720)
	_new_game()
	var tutorial: Tutorial = _main.tutorial
	# A first generator under the bubble and the button, a second one in the clear.
	assert_true(
		_main.send_command({"type": "build_room", "def": "base:generator", "floor": 0, "column": 4})
	)
	_main._process(0.0)
	tutorial.skip()
	assert_eq(tutorial.step(), "collect")
	for shown: bool in [false, true]:
		Options.set_value("show_play_time", shown)
		tutorial._process(0.0)
		await wait_process_frames(3)
		var frame: Rect2 = tutorial.target_rect()
		assert_true(frame.has_area())
		for path: String in ["Hud/GameTimeLabel", "Hud/ObjectivesButton", "Hud/ResourceBar"]:
			var control: Control = _main.get_node(path)
			if control.is_visible_in_tree():
				assert_false(frame.intersects(control.get_global_rect()), "%s %s" % [shown, path])


func test_the_arrival_step_brings_someone_to_the_door_at_once() -> void:
	get_tree().root.content_scale_size = Vector2i(1280, 720)
	_new_game()
	var tutorial: Tutorial = _main.tutorial
	var before: int = _main.store.residents.size()
	_to_the_arrival()
	tutorial._process(0.0)
	_main._process(0.0)
	_main._process(0.0)
	tutorial._process(0.0)
	assert_eq(_main.store.residents.size(), before + 1)
	var card: ArrivalScreen = _main.screens().find(ArrivalScreen)
	assert_not_null(card, "the newcomer is presented")
	assert_true(tutorial.visible, "the bubble stays beside the card")
	assert_eq(tutorial.target_rect(), card.welcome_button().get_global_rect())
	for size: int in [0, 2]:
		Options.set_value("text_size", size)
		await wait_seconds(Motion.SCREEN * 2.0)
		var panel: Control = card.get_child(0)
		var bubble: Rect2 = tutorial.bubble_rect()
		assert_false(bubble.intersects(panel.get_global_rect()), "%s %s" % [size, bubble])
	Options.set_value("text_size", 0)
	card.welcome_button().pressed.emit()
	await wait_seconds(Motion.SCREEN * 2.0)
	assert_eq(tutorial.step(), "")
	var done: bool = Options.value("tutorial_done")
	assert_true(done)
	# Played again, the core brings nobody more, and the bubble says so.
	tutorial.start()
	_to_the_arrival()
	tutorial._process(0.0)
	_main._process(0.0)
	tutorial._process(0.0)
	assert_eq(_main.store.residents.size(), before + 1)
	assert_eq(_text(), "ui.tutorial.step_arrival_none")
	tutorial.skip()
	assert_eq(tutorial.step(), "")


func test_a_full_shelter_is_told_and_passed() -> void:
	_new_game()
	var tutorial: Tutorial = _main.tutorial
	# The core refuses: the refusal it would send for a full shelter.
	_to_the_arrival()
	tutorial._asked = true
	GameEvents.command_failed.emit("shelter_full")
	tutorial._process(0.0)
	assert_eq(_text(), "ui.tutorial.step_arrival_full")
	assert_true(tutorial.visible)
	tutorial.skip()
	assert_eq(tutorial.step(), "")


func test_a_step_done_early_is_not_asked_again() -> void:
	_new_game()
	var tutorial: Tutorial = _main.tutorial
	GameEvents.sim_event_received.emit({"type": "resident_assigned", "room": 9})
	assert_eq(tutorial.step(), "build")
	tutorial.skip()
	assert_eq(tutorial.step(), "collect")


func test_skipping_every_step_ends_the_tutorial_for_good() -> void:
	_new_game()
	var tutorial: Tutorial = _main.tutorial
	for index: int in Tutorial.STEPS.size():
		tutorial.skip()
	assert_eq(tutorial.step(), "")
	var file: ConfigFile = ConfigFile.new()
	assert_eq(file.load(OPTIONS_PATH), OK)
	var kept: bool = file.get_value(Options.SECTION, "tutorial_done", false)
	assert_true(kept)


func test_the_options_play_it_again() -> void:
	Options.set_value("tutorial_done", true)
	_new_game()
	assert_eq(_main.tutorial.step(), "", "finished once: not shown again")
	_main._open_options()
	var screen: OptionsScreen = _main.screens().find(OptionsScreen)
	var button: Button = screen.control("tutorial")
	button.pressed.emit()
	assert_eq(_main.tutorial.step(), "build")
	var again: bool = Options.value("tutorial_done")
	assert_false(again)


func _new_game() -> void:
	var title: TitleScreen = _main.screens().find(TitleScreen)
	title.press("new")
	var modes: ModeScreen = _main.screens().find(ModeScreen)
	if modes != null:
		modes.choose("base:normal")
		_main.screens().close(modes)
	_main._process(0.0)
	_main.tutorial._process(0.0)


func _to_the_arrival() -> void:
	while _main.tutorial.step() != "arrival":
		_main.tutorial.skip()


## Key of the text of the bubble.
func _text() -> String:
	var tutorial: Tutorial = _main.tutorial
	return tutorial._text.text


func _room(def: String) -> int:
	for room: Dictionary in _main.store.rooms.values():
		if room.get("def") == def:
			return room.get("id", -1)
	return -1


func _forget_files() -> void:
	var paths: Array[String] = [OPTIONS_PATH]
	for suffix: String in ["", ".tmp", ".bak", ".corrupt"]:
		paths.append(SAVE_PATH + suffix)
	for path: String in paths:
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
