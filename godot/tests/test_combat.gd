extends GutTest
## Display of the fights (docs/ROADMAP.md R.58). The incidents are written in the store as the
## snapshot would: the fights are what is shown of them, never a rule.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const ENTRANCE: int = 1

var _main: Main
var _combat: CombatLayer
var _residents: ResidentLayer
var _defenders: Array[int] = []


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_residents = _main.residents()
	_residents.journeys().set_process(false)
	_combat = _main.get_node("World/Shelter/Combat")
	_defenders.clear()
	for id: int in _main.store.residents.keys().slice(0, 2):
		_main.send_command({"type": "assign_resident", "resident": id, "room": ENTRANCE})
		_defenders.append(id)
	_main._process(0.0)
	_residents.finish_journeys()


func after_each() -> void:
	Motion.reduced = false
	Motion.effects_reduced = false


func test_the_raiders_at_the_door_are_not_in_the_room_yet() -> void:
	_raid(true, 100.0, 10.0)
	assert_null(_combat.squad(ENTRANCE))
	var airlock: AirlockExit = _main.shelter().get_node("Airlock")
	assert_almost_eq(airlock.door_ratio(), 1.0, 0.001)
	assert_false(airlock.is_banging())
	_raid(true, 100.0, 5.0)
	assert_almost_eq(airlock.door_ratio(), 0.5, 0.001)
	assert_true(airlock.is_banging(), "a blow on the door")
	assert_false(airlock.is_broken())
	_raid(false, 100.0, 0.0)
	assert_true(airlock.is_broken())
	assert_not_null(_combat.squad(ENTRANCE))


func test_the_residents_of_the_room_fight_the_threats() -> void:
	_raid(false, 100.0, 0.0)
	var fighters: Array = _combat.fighters(ENTRANCE)
	assert_eq(fighters, _defenders, "those of the room, not those without one")
	var threats: FoeSquad = _combat.squad(ENTRANCE)
	assert_eq(threats.kind, FoePainter.RAIDER)
	assert_eq(threats.standing(), threats.size())
	var view: ResidentView = _residents.resident_view(_defenders[0])
	assert_gt(view.position.x, threats.middle().x, "the raiders hold the side of the door")


func test_the_threats_fall_with_the_health_of_the_incident() -> void:
	_raid(false, 100.0, 0.0)
	var threats: FoeSquad = _combat.squad(ENTRANCE)
	_combat.advance(5.0)
	_raid(false, 30.0, 0.0)
	assert_eq(threats.standing(), 1)
	_combat.advance(CombatLayer.BLOW_AT + 0.01)
	assert_has(_combat.numbers(), "70")


func test_a_wound_is_shown_after_the_answer_of_the_threats() -> void:
	_raid(false, 100.0, 0.0)
	_combat.advance(5.0)
	var data: Dictionary = _main.store.residents[_defenders[0]]
	var health: float = data["health"]
	data["health"] = health - 7.0
	_raid(false, 100.0, 0.0)
	assert_does_not_have(_combat.numbers(), "7")
	_combat.advance(CombatLayer.HURT_AT + 0.01)
	assert_has(_combat.numbers(), "7")


func test_reduced_effects_show_no_number() -> void:
	Motion.effects_reduced = true
	_raid(false, 100.0, 0.0)
	_combat.advance(5.0)
	_raid(false, 30.0, 0.0)
	_combat.advance(1.0)
	assert_eq(_combat.numbers().size(), 0)


func test_a_victory_ends_the_fight_with_a_cheer() -> void:
	_raid(false, 100.0, 0.0)
	var threats: FoeSquad = _combat.squad(ENTRANCE)
	GameEvents.sim_event_received.emit({"type": "incident_resolved", "room": ENTRANCE})
	_main.store.incidents.erase(ENTRANCE)
	_main.shelter().rooms_updated.emit({}, false)
	assert_null(_combat.squad(ENTRANCE))
	assert_eq(threats.standing(), 0)
	var view: ResidentView = _residents.resident_view(_defenders[0])
	view.animate(0.1)
	assert_eq(view.current_act(), ResidentActions.Act.CHEER)
	for step: int in 40:
		_combat.advance(0.1)
	assert_true(threats.is_over())
	assert_false(threats.visible)


func test_the_squad_walks_in_before_it_stands() -> void:
	var squad: FoeSquad = FoeSquad.new()
	add_child_autofree(squad)
	squad.muster(FoePainter.RAT, 100.0, 180.0, 100.0, -1.0, 10.0, 0.5)
	assert_true(squad.is_arriving())
	assert_false(squad.visible)
	for step: int in 80:
		squad.advance(0.05)
	assert_false(squad.is_arriving())
	assert_true(squad.visible)
	squad.set_health(0.0)
	assert_eq(squad.hit(), Vector2.INF)


func test_every_kind_of_incident_has_its_threats() -> void:
	var names: Array[String] = ["fire", "rats", "borers", "leeches", "raiders", "gleaners"]
	for name: String in names:
		var def: Dictionary = _main.content.def_of("incidents", "base:" + name)
		assert_false(def.is_empty(), name)
		var kind: String = FoePainter.kind_of(IncidentStyle.of(def))
		assert_gt(FoePainter.height_of(kind), 0.0, name)


func test_a_revived_resident_gets_up_from_the_floor() -> void:
	var view: ResidentView = _residents.resident_view(_defenders[0])
	view.rise(10.0)
	assert_eq(view.z_index, 1, "in front of those who fight")
	for step: int in 20:
		view._process(0.1)
	assert_eq(view.z_index, 0)


## The raid of the snapshot, in the entrance.
func _raid(at_door: bool, health: float, door: float) -> void:
	var raid: Dictionary = {
		"room": ENTRANCE,
		"def": "base:raiders",
		"at_door": at_door,
		"health": health,
		"max_health": 100.0,
		"raid": {"door": door, "door_max": 10.0},
	}
	_main.store.incidents[ENTRANCE] = raid
	_main.shelter().rooms_updated.emit({"incidents": [raid]}, false)
