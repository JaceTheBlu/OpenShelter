extends GutTest
## Effects (T1.43): incident particles, sparks without power, ready pulse, glitter, shortage
## alert and reduced mode.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	Motion.reduced = false
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)


func after_each() -> void:
	Motion.reduced = false


func test_incident_styles_come_from_the_display_data_then_from_the_kind() -> void:
	assert_eq(IncidentStyle.of({"id": "base:fire", "kind": "room"}), IncidentStyle.FIRE)
	assert_eq(IncidentStyle.of({"id": "base:rats", "kind": "room"}), IncidentStyle.SWARM)
	assert_eq(IncidentStyle.of({"id": "mod:ghost", "kind": "invader"}), IncidentStyle.COMBAT)
	assert_eq(IncidentStyle.of({"id": "mod:leak", "kind": "room"}), IncidentStyle.SMOKE)


func test_incident_effect_emits_and_is_thinned_in_reduced_mode() -> void:
	var effect: IncidentEffect = IncidentEffect.new()
	add_child_autofree(effect)
	effect.show_style(IncidentStyle.FIRE, Vector2(192, 128))
	var emitters: Array[CPUParticles2D] = effect.emitters()
	assert_eq(emitters.size(), 2)
	var smoke: CPUParticles2D = emitters[0]
	var flames: CPUParticles2D = emitters[1]
	var full: int = flames.amount
	assert_true(smoke.visible)
	Motion.reduced = true
	Particles.apply_detail(get_tree())
	assert_lt(flames.amount, full)
	assert_false(smoke.visible)
	effect.show_style("", Vector2.ZERO)
	assert_eq(effect.emitters().size(), 0)


func test_room_without_power_sparks() -> void:
	var ambience: RoomAmbience = RoomAmbience.new()
	add_child_autofree(ambience)
	ambience.show_state(Vector2(192, 128), true)
	assert_false(ambience.is_sparking())
	ambience.show_state(Vector2(192, 128), false)
	assert_true(ambience.is_sparking())
	ambience.show_state(Vector2(192, 128), true)
	assert_false(ambience.is_sparking())


func test_ready_room_beats_and_a_collection_glitters_with_pooled_emitters() -> void:
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(40.0)
	await wait_process_frames(3)
	var room: RoomView = _main.shelter().room_view(9)
	assert_true(room.is_pulsing())
	_main.send_command({"type": "collect", "room": 9})
	_main._process(0.0)
	assert_false(room.is_pulsing())
	var effects: EffectsLayer = _main.get_node("World/Shelter/Effects")
	assert_eq(effects.glitter_count(), 1)
	for index: int in 10:
		effects.sparkle(Vector2.ZERO)
	assert_eq(effects.glitter_count(), EffectsLayer.GLITTER_POOL)
