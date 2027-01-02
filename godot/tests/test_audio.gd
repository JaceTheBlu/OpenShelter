extends GutTest
## Sounds and music (T1.44): buses, pool limit, sounds of the events, incident loops.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"


func before_each() -> void:
	Audio.silence()


func test_buses_exist_and_the_music_loops() -> void:
	assert_gte(AudioServer.get_bus_index("Music"), 0)
	assert_gte(AudioServer.get_bus_index("Effects"), 0)
	var music: AudioStreamPlayer = Audio.music()
	assert_eq(music.bus, &"Music")
	var stream: AudioStreamWAV = music.stream
	assert_eq(stream.loop_mode, AudioStreamWAV.LOOP_FORWARD)
	assert_between(stream.get_length(), 60.0, 120.0)


func test_music_crossfades_between_title_shelter_and_combat() -> void:
	Audio.set_mood(Audio.TITLE)
	Audio.fade_music(1.0)
	assert_eq(Audio.level("title"), 1.0)
	assert_eq(Audio.level("music"), 0.0)
	assert_false(Audio.music().playing)
	GameEvents.game_started.emit()
	Audio.fade_music(0.5)
	assert_eq(Audio.level("title"), 0.5)
	assert_eq(Audio.level("music"), 0.5)
	Audio.fade_music(1.0)
	assert_true(Audio.music().playing)
	Audio.set_loops(["fire_loop"])
	Audio.fade_music(1.0)
	assert_eq(Audio.mood(), Audio.COMBAT)
	assert_eq(Audio.level("combat"), 1.0)
	assert_eq(Audio.level("music"), 0.0)
	Audio.set_loops([])
	Audio.fade_music(1.0)
	assert_eq(Audio.mood(), Audio.SHELTER)
	assert_eq(Audio.level("music"), 1.0)


func test_every_event_sound_exists() -> void:
	for name: String in Audio.EVENT_SOUNDS.values():
		assert_true(ResourceLoader.exists(Audio.PATH % name), name)


func test_voices_are_limited_and_a_sound_is_not_stacked() -> void:
	assert_true(Audio.play("death"))
	assert_false(Audio.play("death"))
	var started: int = 1
	for name: String in Audio.EVENT_SOUNDS.values() + ["click", "open", "close", "error"]:
		if Audio.play(name):
			started += 1
	assert_eq(started, Audio.VOICES)


func test_events_refusals_and_buttons_make_their_sound() -> void:
	var main: Main = _new_main()
	Audio.silence()
	watch_signals(Audio)
	main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	main._process(0.0)
	assert_signal_emitted_with_parameters(Audio, "played", ["build"])
	main.send_command({"type": "collect", "room": 9})
	assert_signal_emitted_with_parameters(Audio, "played", ["error"])
	var button: Button = main.hud_buttons().get_child(2)
	button.pressed.emit()
	assert_signal_emit_count(Audio, "played", 4)
	GameEvents.sim_event_received.emit({"type": "resident_died", "resident": 3})
	assert_signal_emitted_with_parameters(Audio, "played", ["death"])


func test_incident_loop_runs_while_the_incident_lasts() -> void:
	var main: Main = _new_main()
	main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	for id: int in [3, 4]:
		main.send_command({"type": "assign_resident", "resident": id, "room": 9})
	main._process(1.0)
	for attempt: int in 30:
		main.send_command({"type": "rush", "room": 9})
		main._process(0.0)
		if main.store.incidents.has(9):
			break
		main.send_command({"type": "collect", "room": 9})
		main._process(1.0)
	assert_eq(Audio.running_loops().size(), 1)
	for step: int in 60:
		main._process(10.0)
	assert_eq(Audio.running_loops().size(), 0)


func _new_main() -> Main:
	var main: Main = MAIN_SCENE.instantiate()
	main.packs_path = TEST_PACKS
	main.save_path = ""
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)
	return main
