extends GutTest
## System notifications (docs/ROADMAP.md T5.19) with a fake plugin, on the base pack.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const BASE_PACKS: String = "res://../packs"
const FILE: String = "user://test_settings.cfg"


## Records what the Android plugin would be asked.
class FakePlugin:
	extends RefCounted
	var scheduled: Array[Dictionary] = []
	var cancels: int = 0
	var requests: int = 0
	var granted: bool = false

	func schedule(id: int, delay_s: int, title: String, text: String, channel: String) -> void:
		var entry: Dictionary = {"id": id, "delay_s": delay_s, "title": title}
		entry.merge({"text": text, "channel": channel})
		scheduled.append(entry)

	func cancel_all() -> void:
		cancels += 1
		scheduled.clear()

	func has_permission() -> bool:
		return granted

	func request_permission() -> void:
		requests += 1


var _plugin: FakePlugin


func before_each() -> void:
	if FileAccess.file_exists(FILE):
		DirAccess.remove_absolute(FILE)
	Options.path = FILE
	Options.reset()
	TranslationServer.set_locale("en")
	_plugin = FakePlugin.new()
	Notifications.fake = _plugin


func after_all() -> void:
	Notifications.fake = null
	Options.path = Options.PATH
	Options.reset()
	TranslationServer.set_locale("en")


func test_the_plan_groups_the_production_and_keeps_a_minimum_delay() -> void:
	var forecast: Array = [
		{"kind": "production_ready", "delay_ms": 5000, "subject": 3},
		{"kind": "craft_ready", "delay_ms": 30000, "subject": 4},
		{"kind": "production_ready", "delay_ms": 200500, "subject": 5},
		{"kind": "birth", "delay_ms": 7200000, "subject": 6},
		{"kind": "unknown", "delay_ms": 1, "subject": null},
	]
	var planned: Array[Dictionary] = Notifications.plan(
		forecast, func(kind: String) -> bool: return kind != "birth"
	)
	assert_eq(
		planned,
		[{"kind": "production_ready", "delay_s": 201}, {"kind": "craft_ready", "delay_s": 60}]
	)


func test_going_to_the_background_schedules_the_forecast_and_the_return_cancels() -> void:
	var main: Main = _new_working_game()
	var forecast: Array = main.ask("notification_forecast")
	assert_false(forecast.is_empty())
	_pause()
	assert_eq(_plugin.scheduled.size(), 1)
	var entry: Dictionary = _plugin.scheduled[0]
	var title: String = entry["title"]
	var text: String = entry["text"]
	var delay_s: int = entry["delay_s"]
	assert_eq(title, "OpenShelter")
	assert_eq(text, "Your rooms have production to collect.")
	assert_true(delay_s >= Notifications.MIN_DELAY_S)
	_resume()
	assert_true(_plugin.scheduled.is_empty())


func test_the_texts_follow_the_language() -> void:
	_new_working_game()
	Options.set_value("language", "fr")
	_pause()
	var text: String = _plugin.scheduled[0]["text"]
	assert_eq(text, "Vos salles ont de la production à ramasser.")
	for kind: String in Notifications.KINDS:
		assert_ne(tr("ui.notifications." + kind), "ui.notifications." + kind, kind)


func test_nothing_is_scheduled_when_turned_off() -> void:
	_new_working_game()
	Options.set_value("notifications", false)
	_pause()
	assert_true(_plugin.scheduled.is_empty())
	_resume()
	assert_eq(_plugin.requests, 0)
	Options.set_value("notifications", true)
	Options.set_value("notify_production_ready", false)
	_pause()
	assert_true(_plugin.scheduled.is_empty())


func test_nothing_is_scheduled_on_the_title_screen() -> void:
	var main: Main = BOOT_SCENE.instantiate()
	_add(main)
	_pause()
	assert_true(_plugin.scheduled.is_empty())


func test_the_permission_is_asked_once_after_the_first_departure_not_at_start() -> void:
	_new_working_game()
	assert_eq(_plugin.requests, 0)
	_pause()
	assert_eq(_plugin.requests, 0)
	_resume()
	assert_eq(_plugin.requests, 1)
	_pause()
	_resume()
	assert_eq(_plugin.requests, 1)


func test_turning_the_option_on_asks_for_the_permission() -> void:
	_new_working_game()
	Options.set_value("notifications", false)
	Options.set_value("notifications", true)
	assert_eq(_plugin.requests, 1)
	_plugin.granted = true
	Options.set_value("notifications", false)
	Options.set_value("notifications", true)
	assert_eq(_plugin.requests, 1)


func test_the_options_screen_offers_the_switches_only_with_the_plugin() -> void:
	var screen: OptionsScreen = autofree(OptionsScreen.new())
	assert_not_null(screen.control("notifications"))
	assert_not_null(screen.control("notify_birth"))
	Notifications.fake = null
	var without: OptionsScreen = autofree(OptionsScreen.new())
	assert_null(without.control("notifications"))


## A game whose generator has a worker: its production is forecast.
func _new_working_game() -> Main:
	var main: Main = MAIN_SCENE.instantiate()
	_add(main)
	var build: Dictionary = {"type": "build_room", "def": "base:generator", "floor": 0, "column": 4}
	assert_true(main.send_command(build))
	# The store sees the new room with the next frame.
	main._process(0.2)
	var room: int = 0
	for id: int in main.store.rooms:
		var data: Dictionary = main.store.rooms[id]
		if data.get("def") == "base:generator":
			room = id
	var resident: int = main.store.residents.keys()[0]
	assert_true(main.send_command({"type": "assign_resident", "resident": resident, "room": room}))
	main._process(0.2)
	return main


func _add(main: Main) -> void:
	main.packs_path = BASE_PACKS
	main.save_path = ""
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)


func _pause() -> void:
	get_tree().root.propagate_notification(Node.NOTIFICATION_APPLICATION_PAUSED)


func _resume() -> void:
	get_tree().root.propagate_notification(Node.NOTIFICATION_APPLICATION_RESUMED)
