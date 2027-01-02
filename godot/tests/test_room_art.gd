extends GutTest
## Art of the rooms of the `base` pack (R.56): each level and width has its own picture, and at
## night the rooms that sleep dim while the others keep their lamps.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")

var _main: Main


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)


func test_every_level_of_every_room_has_its_own_picture() -> void:
	var content: Content = _main.content
	var rooms: Array = content.room_defs()
	assert_gt(rooms.size(), 20)
	for def: Dictionary in rooms:
		var id: String = def.get("id", "")
		var by_level: Array = def.get("sprites", [])
		var widths: Array = by_level[0]
		for modules: int in range(1, widths.size() + 1):
			var seen: Array[PackedByteArray] = []
			for level: int in range(1, by_level.size() + 1):
				var texture: Texture2D = content.room_texture(id, level, modules)
				var size: Vector2 = Vector2(192 * modules, 128)
				assert_eq(texture.get_size(), size, "%s L%d x%d" % [id, level, modules])
				var pixels: PackedByteArray = texture.get_image().get_data()
				assert_false(seen.has(pixels), "%s L%d x%d" % [id, level, modules])
				seen.append(pixels)


func test_only_the_rooms_that_sleep_dim_at_night() -> void:
	var content: Content = _main.content
	assert_gt(RoomAmbience.dimming_of(content.room_def("base:dormitory")), 0.0)
	assert_eq(RoomAmbience.dimming_of(content.room_def("base:generator")), 0.0)
	assert_gt(RoomAmbience.dimming_of({"id": "mod:bunks", "category": "housing"}), 0.0)


func test_night_light_follows_the_night_and_the_power() -> void:
	var ambience: RoomAmbience = RoomAmbience.new()
	add_child_autofree(ambience)
	ambience.show_state(Vector2(384, 128), true)
	ambience.show_night(0.0)
	assert_false(ambience.is_night_light())
	ambience.show_night(1.0)
	assert_true(ambience.is_night_light())
	assert_true(ambience.is_lit())
	ambience.show_state(Vector2(384, 128), false)
	assert_false(ambience.is_night_light(), "without power, the flicker rules")
	ambience.show_state(Vector2(384, 128), true)
	assert_true(ambience.is_night_light())
	ambience.show_night(0.0)
	assert_false(ambience.is_night_light())


func test_the_shelter_dims_its_dormitory_when_the_night_falls() -> void:
	_main.send_command({"type": "build_room", "def": "base:dormitory", "floor": 0, "column": 4})
	_main._process(0.0)
	var shelter: ShelterView = _main.shelter()
	var dormitory: RoomView = null
	for room: Dictionary in _main.store.rooms.values():
		if room.get("def", "") == "base:dormitory":
			var id: int = room.get("id", 0)
			dormitory = shelter.room_view(id)
	assert_not_null(dormitory)
	var midnight: int = int((1.0 - SurfaceSky.START) * SurfaceSky.DAY_MS)
	assert_false(dormitory.ambience().is_night_light())
	_main.store.header["time_ms"] = midnight
	shelter._on_changes_received({})
	assert_true(dormitory.ambience().is_night_light())
