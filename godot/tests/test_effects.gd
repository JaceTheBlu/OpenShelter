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
	assert_eq(emitters.size(), 3)
	var smoke: CPUParticles2D = emitters[0]
	var flames: CPUParticles2D = emitters[1]
	var embers: CPUParticles2D = emitters[2]
	var full: int = flames.amount
	assert_true(smoke.visible)
	Motion.reduced = true
	Particles.apply_detail(get_tree())
	assert_lt(flames.amount, full)
	assert_false(smoke.visible)
	assert_false(embers.visible)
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


func test_collection_sends_icons_to_the_bar_and_they_land() -> void:
	var effects: EffectsLayer = _main.get_node("World/Shelter/Effects")
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(40.0)
	await wait_process_frames(3)
	assert_true(_main.shelter().room_view(9).ambience().is_glowing())
	_main.send_command({"type": "collect", "room": 9})
	_main._process(0.0)
	assert_false(_main.shelter().room_view(9).ambience().is_glowing())
	var burst: CollectBurst = effects.collect_burst()
	assert_between(burst.flying_count(), EffectsLayer.ICONS.x, CollectBurst.CAPACITY)
	watch_signals(burst)
	burst._process(CollectBurst.FLIGHT * 2.0)
	assert_eq(burst.flying_count(), 0)
	assert_signal_emitted(burst, "arrived")


func test_flying_icons_are_capped() -> void:
	var burst: CollectBurst = CollectBurst.new()
	add_child_autofree(burst)
	burst.launch("test:food", Particles.dot(), Vector2.ZERO, Vector2.ONE, 100)
	assert_eq(burst.flying_count(), CollectBurst.CAPACITY)


func test_camera_shakes_at_an_incident_unless_effects_are_reduced() -> void:
	var camera: ShelterCamera = _main.camera()
	GameEvents.sim_event_received.emit({"type": "incident_started", "room": -1})
	assert_gt(camera.shaking(), 0.0)
	camera._process(5.0)
	assert_eq(camera.shaking(), 0.0)
	assert_eq(camera.offset, Vector2.ZERO)
	Motion.effects_reduced = true
	GameEvents.sim_event_received.emit({"type": "incident_started", "room": -1})
	assert_eq(camera.shaking(), 0.0)
	Motion.effects_reduced = false


func test_destruction_and_fire_out_use_pooled_emitters() -> void:
	var effects: EffectsLayer = _main.get_node("World/Shelter/Effects")
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	_main._process(0.0)
	assert_eq(effects.debris_counts(), Vector2i(1, 0))
	for index: int in 10:
		GameEvents.sim_event_received.emit(
			{"type": "incident_resolved", "room": 9, "incident": "test:fire"}
		)
		GameEvents.sim_event_received.emit({"type": "room_destroyed", "room": 9})
	assert_eq(
		effects.debris_counts(), Vector2i(EffectsLayer.DUST_POOL, EffectsLayer.AFTERMATH_POOL)
	)


func test_room_lamps_go_out_without_power() -> void:
	var ambience: RoomAmbience = RoomAmbience.new()
	add_child_autofree(ambience)
	var shade: ColorRect = ColorRect.new()
	add_child_autofree(shade)
	ambience.show_state(Vector2(192, 128), true, Color.WHITE, false, shade)
	assert_true(ambience.is_lit())
	ambience.show_state(Vector2(192, 128), false, Color.WHITE, false, shade)
	assert_false(ambience.is_lit())
	Motion.effects_reduced = true
	for index: int in 40:
		ambience._process(0.1)
		assert_false(ambience.is_lit())
	Motion.effects_reduced = false
	var usual: Color = RoomAmbience.tint_of({"id": "mod:room", "category": "production"})
	var cool: Color = RoomAmbience.tint_of({"id": "base:water_plant", "category": "production"})
	assert_ne(usual, cool)


func test_the_day_follows_the_game_time() -> void:
	var day: int = SurfaceSky.DAY_MS
	var noon: int = roundi((0.5 - SurfaceSky.START) * day)
	var midnight: int = noon + day / 2
	assert_almost_eq(SurfaceSky.night_at(noon), 0.0, 0.01)
	assert_almost_eq(SurfaceSky.night_at(midnight), 1.0, 0.01)
	assert_almost_eq(SurfaceSky.night_at(midnight + day), 1.0, 0.01)
	assert_gt(SurfaceSky.colours_at(noon)[0].v, SurfaceSky.colours_at(midnight)[0].v)
	var lights: SurfaceLights = _main.shelter().surface_lights()
	lights.show_time(noon)
	assert_eq(lights.lit_count(), 0)
	lights.show_time(midnight)
	assert_eq(lights.lit_count(), lights.lamp_count())
	var sky: SurfaceSky = _main.shelter().sky()
	sky.show_time(midnight)
	sky.show_time(midnight + 10)
	assert_eq(sky.drawn_ms(), midnight)
