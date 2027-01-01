extends GutTest
## Options (T1.46): applied, saved in the settings file and loaded from it.

const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const BASE_PACKS: String = "res://../packs"
const FILE: String = "user://test_settings.cfg"


func before_each() -> void:
	if FileAccess.file_exists(FILE):
		DirAccess.remove_absolute(FILE)
	Options.path = FILE
	Options.reset()
	TranslationServer.set_locale("en")


func after_all() -> void:
	Options.path = Options.PATH
	Options.reset()
	TranslationServer.set_locale("en")


func test_volumes_set_the_buses_and_are_saved_and_reloaded() -> void:
	Options.set_value("music_volume", 0.5)
	Options.set_value("effects_volume", 0.0)
	var music: int = AudioServer.get_bus_index("Music")
	var effects: int = AudioServer.get_bus_index("Effects")
	assert_almost_eq(AudioServer.get_bus_volume_db(music), linear_to_db(0.5), 0.01)
	assert_true(AudioServer.is_bus_mute(effects))
	Options.reset()
	assert_false(AudioServer.is_bus_mute(effects))
	Options.load_file()
	var volume: float = Options.value("music_volume")
	assert_eq(volume, 0.5)
	assert_true(AudioServer.is_bus_mute(effects))


func test_wrong_values_are_ignored() -> void:
	var file: ConfigFile = ConfigFile.new()
	file.set_value("options", "text_size", "huge")
	file.save(FILE)
	Options.load_file()
	Options.set_value("power_saving", 3)
	var size: int = Options.value("text_size")
	var saving: bool = Options.value("power_saving")
	assert_eq(size, 0)
	assert_false(saving)


func test_power_saving_limits_the_frames_and_reduces_the_effects() -> void:
	Options.set_value("power_saving", true)
	assert_eq(Engine.max_fps, Options.SAVING_FPS)
	assert_true(Motion.reduced)
	Options.set_value("power_saving", false)
	assert_eq(Engine.max_fps, 0)
	assert_false(Motion.reduced)


func test_language_is_applied_to_the_running_game() -> void:
	# The base pack has both languages.
	var main: Main = _new_game(BASE_PACKS)
	var room: RoomView = main.shelter().room_view(1)
	assert_eq(room.title(), "Entrance  L1")
	Options.set_value("language", "fr")
	assert_eq(main.shelter().room_view(1).title(), "Sas  N1")
	var label: Label = main.get_node("Hud/GameTimeLabel")
	assert_eq(label.text, "Temps de jeu : 00:00:00")


func test_the_game_time_is_hidden_unless_asked() -> void:
	var main: Main = _new_game(BASE_PACKS)
	var label: Label = main.get_node("Hud/GameTimeLabel")
	var objectives: Button = main.get_node("Hud/ObjectivesButton")
	var shown: bool = Options.value("show_play_time")
	assert_false(shown, "off by default")
	assert_false(label.visible)
	assert_eq(objectives.offset_top, ExtrasHud.OBJECTIVES_TOP)
	Options.set_value("show_play_time", true)
	assert_true(label.visible)
	await wait_process_frames(3)
	var time_rect: Rect2 = label.get_global_rect()
	assert_false(time_rect.intersects(objectives.get_global_rect()), str(time_rect))
	Options.set_value("show_play_time", false)
	assert_false(label.visible)
	var bar: Control = main.get_node("Hud/ResourceBar")
	assert_false(bar.get_global_rect().intersects(objectives.get_global_rect()))


func test_text_size_scales_the_theme() -> void:
	Options.set_value("text_size", 2)
	assert_eq(ThemeDB.get_default_theme().default_font_size, roundi(UiTheme.FONT_SIZE * 1.3))


func test_vibration_follows_its_option() -> void:
	watch_signals(Options)
	Options.vibrate()
	Options.set_value("vibration", false)
	Options.vibrate()
	assert_signal_emit_count(Options, "vibrated", 1)


func test_screen_opens_from_the_title_and_the_pause_menu_and_changes_options() -> void:
	var main: Main = _new_main()
	(main.screens().find(TitleScreen) as TitleScreen).press("options")
	var screen: OptionsScreen = main.screens().find(OptionsScreen)
	(screen.control("music_volume") as HSlider).value = 0.25
	var volume: float = Options.value("music_volume")
	assert_eq(volume, 0.25)
	assert_true(FileAccess.file_exists(FILE))
	main.screens().close(screen)
	_start(main)
	main.open_pause_menu()
	(main.screens().find(PauseMenu) as PauseMenu).press("options")
	screen = main.screens().find(OptionsScreen)
	(screen.control("power_saving") as CheckButton).button_pressed = true
	assert_true(Motion.reduced)


func _new_main(packs: String = TEST_PACKS) -> Main:
	var main: Main = BOOT_SCENE.instantiate()
	main.packs_path = packs
	main.save_path = ""
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)
	return main


func _new_game(packs: String) -> Main:
	var main: Main = _new_main(packs)
	_start(main)
	return main


## Chooses "New game", then the default mode of the packs when they offer a choice.
func _start(main: Main) -> void:
	(main.screens().find(TitleScreen) as TitleScreen).press("new")
	var modes: ModeScreen = main.screens().find(ModeScreen)
	if modes != null:
		modes.choose("")
