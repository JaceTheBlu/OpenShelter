extends GutTest
## The airlock opens outside (R.41): residents leave and arrive by the open ground on the left of
## the grid, and raiders stand at the door while it holds. Display only.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")

var _main: Main
var _layer: ResidentLayer
var _airlock: AirlockExit


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_layer = _main.residents()
	_layer.journeys().set_process(false)
	_airlock = _main.shelter().get_node("Airlock")


func after_each() -> void:
	Motion.reduced = false


func test_the_camera_shows_the_outside_of_the_airlock() -> void:
	var bounds: Rect2 = _main.shelter().view_bounds()
	assert_lt(bounds.position.x, ResidentLayer.OUTSIDE_X)
	assert_lt(_main.shelter().start_corner().x, ResidentLayer.OUTSIDE_X)


func test_an_explorer_walks_out_by_the_airlock() -> void:
	var id: int = _main.store.residents.keys()[0]
	var view: ResidentView = _layer.resident_view(id)
	_send({"type": "start_exploration", "resident": id, "medkits": 0, "antirads": 0})
	var legs: Array = _layer.journeys().legs_of(id)
	var last: Dictionary = legs.back()
	assert_eq(last, {"walk": ResidentLayer.OUTSIDE_X}, "on foot, not a fade")
	var left: float = view.position.x
	for step: int in 200:
		_layer.journeys().advance(0.05)
		if not _layer.journeys().is_travelling(id):
			break
		left = view.position.x
	assert_lt(left, 0.0, "seen outside")
	assert_null(_layer.resident_view(id))


func test_a_newcomer_walks_in_from_outside() -> void:
	var known: Array = _main.store.residents.keys()
	_send({"type": "tutorial_arrival"})
	var newcomers: Array = _main.store.residents.keys().filter(
		func(id: int) -> bool: return not known.has(id)
	)
	assert_eq(newcomers.size(), 1)
	var newcomer: int = newcomers[0]
	var view: ResidentView = _layer.resident_view(newcomer)
	assert_eq(view.position, Vector2(ResidentLayer.OUTSIDE_X, ShelterView.OUTSIDE_GROUND))
	_layer.finish_journeys()
	assert_gt(view.position.x, 0.0)


func test_raiders_stand_at_the_door_then_go_in() -> void:
	assert_false(_airlock.is_besieged())
	_raid(true)
	assert_true(_airlock.is_besieged())
	assert_false(is_nan(_airlock.raiders_x()))
	assert_lt(_airlock.raiders_x(), 0.0)
	Motion.reduced = true
	_raid(false)
	assert_false(_airlock.is_besieged())
	assert_true(is_nan(_airlock.raiders_x()))


## A raid of the snapshot, at the door or inside.
func _raid(at_door: bool) -> void:
	var raid: Dictionary = {
		"room": 1,
		"def": "base:raiders",
		"at_door": at_door,
		"health": 10.0,
		"max_health": 10.0,
		"raid": {"door": 5.0, "door_max": 10.0},
	}
	_main.store.incidents[1] = raid
	_main.shelter().rooms_updated.emit({"incidents": [raid]}, false)


func _send(command: Dictionary) -> void:
	assert_true(_main.send_command(command), str(command))
	_main._process(0.0)
