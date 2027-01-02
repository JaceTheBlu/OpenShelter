extends GutTest
## Animations (T1.42): screen transitions, construction, residents, counters, floating numbers.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	Motion.reduced = false
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)


func test_screen_fades_in_and_out_and_takes_no_input_while_leaving() -> void:
	_main.open_resident_list()
	var list: Control = _main.screens().top()
	assert_eq(list.modulate.a, 0.0)
	await wait_seconds(Motion.SCREEN * 2.0)
	assert_eq(list.modulate.a, 1.0)
	_main.screens().close(list)
	assert_eq(_main.screens().count(), 0)
	assert_eq(list.mouse_behavior_recursive, Control.MOUSE_BEHAVIOR_DISABLED)
	await wait_seconds(Motion.SCREEN * 2.0)
	assert_false(is_instance_valid(list))


func test_built_and_upgraded_rooms_play_an_effect() -> void:
	assert_false(_main.shelter().room_view(1).is_building())
	_build_generator()
	var room: RoomView = _main.shelter().room_view(9)
	assert_true(room.is_building())
	await wait_seconds(BuildEffect.DURATION + 0.2)
	assert_false(room.is_building())
	_main.send_command({"type": "upgrade_room", "room": 9})
	_main._process(0.0)
	assert_true(room.is_building())


func test_residents_work_in_a_producing_room_and_hop_when_dropped() -> void:
	_build_generator()
	var view: ResidentView = _main.residents().resident_view(3)
	assert_false(view.working)
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(0.1)
	assert_true(view.working)
	assert_true(_main.residents().begin_drag(view.position + Vector2(0, -10)))
	_main.residents().end_drag(Vector2(-500, -500))
	assert_true(view.is_reacting())
	view.animate(ResidentView.REACT_TIME)
	assert_false(view.is_reacting())


func test_collection_floats_a_number_and_counts_the_stock_up() -> void:
	_build_generator()
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(40.0)
	var before: String = _main.resource_bar().shown_text("test:power")
	assert_true(_main.send_command({"type": "collect", "room": 9}))
	_main._process(0.0)
	var texts: Array[String] = _effects().floating_texts()
	assert_gt(texts.size(), 0)
	assert_string_starts_with(texts[0], "+")
	await wait_seconds(_flight_time() + Motion.COUNT)
	var after: String = _main.resource_bar().shown_text("test:power")
	assert_gt(after.to_int(), before.to_int())
	await wait_seconds(EffectsLayer.DURATION)
	assert_eq(_effects().floating_texts().size(), 0)


func test_counter_waits_for_the_flying_icons() -> void:
	_build_generator()
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(40.0)
	await wait_process_frames(3)
	var bar: ResourceBar = _main.resource_bar()
	var before: String = bar.shown_text("test:power")
	assert_true(_main.send_command({"type": "collect", "room": 9}))
	_main._process(0.0)
	assert_gt(_effects().collect_burst().flying_count(), 0)
	await wait_seconds(CollectBurst.FLIGHT * 0.5)
	assert_eq(bar.shown_text("test:power"), before)
	await wait_seconds(_flight_time())
	var capacity: float = _main.store.capacity("test:power")
	var stock: float = _main.store.stock("test:power")
	var held: Array = [NumberFormat.integer(floori(stock)), NumberFormat.integer(floori(capacity))]
	assert_eq(bar.shown_text("test:power"), tr("ui.hud.stock_of") % held)


func test_screens_open_and_close_at_once_when_effects_are_reduced() -> void:
	Motion.effects_reduced = true
	_main.open_resident_list()
	var list: Control = _main.screens().top()
	assert_eq(list.modulate.a, 1.0)
	assert_eq(list.scale, Vector2.ONE)
	_main.screens().close(list)
	assert_true(list.is_queued_for_deletion())
	Motion.effects_reduced = false


func test_buttons_sink_while_held_and_name_their_sound() -> void:
	var button: Button = UiStyle.button("ui.common.cancel")
	add_child_autofree(button)
	button.size = Vector2(160, 48)
	button.button_down.emit()
	await wait_seconds(ButtonJuice.DOWN * 3.0)
	assert_lt(button.scale.x, 1.0)
	button.button_up.emit()
	await wait_seconds(ButtonJuice.UP * 2.0)
	assert_eq(button.scale, Vector2.ONE)
	assert_eq(Audio.sound_of(button), "cancel")
	var main_action: Button = UiStyle.button("ui.common.confirm", UiStyle.PRIMARY)
	autofree(main_action)
	assert_eq(Audio.sound_of(main_action), "confirm")
	for name: String in ["confirm", "cancel"]:
		assert_true(ResourceLoader.exists(Audio.PATH % name), name)


## From a collection to the end of the count of its last icon.
func _flight_time() -> float:
	var last: float = EffectsLayer.ICONS.y * CollectBurst.STAGGER
	return CollectBurst.FLIGHT + last + ResourceBar.LAND + 0.15


func _effects() -> EffectsLayer:
	return _main.get_node("World/Shelter/Effects")


func _build_generator() -> void:
	var command: Dictionary = {"type": "build_room", "def": "test:generator", "floor": 0}
	command["column"] = 4
	assert_true(_main.send_command(command))
	_main._process(0.0)
