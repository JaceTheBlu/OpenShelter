extends GutTest
## Display of the incidents and notifications (T1.25).

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	for id: int in [3, 4]:
		_main.send_command({"type": "assign_resident", "resident": id, "room": 9})
	_main._process(1.0)


func test_incident_is_shown_with_its_health_and_notified() -> void:
	assert_true(_start_fire())
	var view: IncidentView = _main.incidents().incident_view(9)
	assert_not_null(view)
	assert_eq(view.def_id, "test:fire")
	assert_almost_eq(view.health_ratio(), 1.0, 0.001)
	assert_eq(view.door_ratio(), -1.0)
	assert_eq(view.sound_path, "")
	assert_null(view.player.stream)
	assert_string_contains(_main.feed().last_text, "Fire")


func test_resolved_incident_disappears() -> void:
	assert_true(_start_fire())
	# Two residents of the generator fight it: it ends in less than ten minutes.
	for step: int in 60:
		_main._process(10.0)
	assert_null(_main.incidents().incident_view(9))
	assert_eq(_main.incidents().shown_count(), 0)


func test_unlocking_a_room_is_notified() -> void:
	GameEvents.sim_event_received.emit({"type": "room_unlocked", "def": "test:storage"})
	assert_eq(_main.feed().last_text, "New room available: Storage.")
	GameEvents.sim_event_received.emit({"type": "storage_full", "resource": "test:food"})
	assert_eq(_main.feed().last_text, "Food storage is full.")


func test_same_message_is_not_repeated() -> void:
	var feed: NotificationFeed = _main.feed()
	var before: int = feed.shown_count()
	feed.push("Hello")
	feed.push("Hello")
	assert_eq(feed.shown_count(), before + 1)


## Rushes the generator until a rush fails and starts a fire (the test commands of the core are
## not in the extension); `false` if no rush failed.
func _start_fire() -> bool:
	for attempt: int in 30:
		_main.send_command({"type": "rush", "room": 9})
		_main._process(0.0)
		if _main.store.incidents.has(9):
			return true
		_main.send_command({"type": "collect", "room": 9})
		_main._process(1.0)
	return false
