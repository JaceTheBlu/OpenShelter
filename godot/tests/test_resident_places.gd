extends GutTest
## R.52: weapons put away at home, one display clock, sleepers on the painted bunks, residents
## who leave each other room, portraits tall enough for the hair. Display only.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const ACT = ResidentActions.Act


func after_each() -> void:
	DisplayClock.fixed_hour = 12


func test_one_clock_for_the_sky_and_the_dormitory() -> void:
	DisplayClock.fixed_hour = -1
	assert_eq(SurfaceSky.phase_at(1000), DisplayClock.phase_at(1000))
	var day: int = DisplayClock.DAY_MS
	var midnight: int = roundi((1.0 - DisplayClock.START) * day)
	var noon: int = roundi((0.5 - DisplayClock.START) * day)
	assert_true(DisplayClock.is_night(midnight))
	assert_false(DisplayClock.is_night(noon))
	assert_gt(SurfaceSky.night_at(midnight), 0.9)
	assert_false(DisplayClock.is_night(0), "a game starts in the morning")


func test_the_weapon_is_out_on_the_way_out_and_back_and_on_a_portrait() -> void:
	var view: ResidentView = ResidentView.new()
	add_child_autofree(view)
	view.bind({"id": 4, "sex": "male"})
	view.show_state({"sex": "male", "weapon": 7})
	view.place(1, 0.0, 120.0, 100.0)
	assert_false(view.shows_weapon())
	view.leaving = true
	assert_true(view.shows_weapon())
	view.leaving = false
	view.returning = true
	view.set_travel(ResidentView.Travel.WALK)
	assert_true(view.shows_weapon())
	view.set_travel(ResidentView.Travel.NONE)
	assert_false(view.shows_weapon(), "home again: put away")
	view.on_display = true
	assert_true(view.shows_weapon())


func test_sleepers_take_the_painted_beds_of_their_level_and_width() -> void:
	var spots: Array[Vector2] = BedSpots.in_room("base:dormitory", 2, 2)
	assert_eq(spots.size(), 4)
	assert_eq(spots[0].y, spots[1].y)
	assert_lt(spots[2].y, spots[0].y, "the upper bunks after the lower ones")
	assert_eq(BedSpots.in_room("base:dormitory", 1, 3).size(), 5, "one mattress in the annex")
	var highest: Array[Vector2] = BedSpots.in_room("base:dormitory", 3, 1)
	assert_true(BedSpots.in_room("base:dormitory", 9, 1) == highest, "the level below")
	var single: Array[Vector2] = BedSpots.in_room("base:dormitory", 2, 1)
	var wide: Array[Vector2] = BedSpots.in_room("base:dormitory", 2, 4)
	assert_eq(wide.size(), single.size() * 4, "an unlisted width repeats one module")
	assert_eq(wide[3].x, single[0].x + 3 * BedSpots.MODULE_WIDTH)
	assert_eq(BedSpots.in_room("base:kitchen", 1, 1).size(), 0)


## The places of `room_beds.json` are on a pillow of every drawing of the dormitory, at every
## level and width: a change of the art that moves the beds fails here.
func test_the_bunks_are_where_the_drawings_paint_them() -> void:
	var main: Main = MAIN_SCENE.instantiate()
	main.save_path = ""
	add_child_autofree(main)
	main.set_process(false)
	var beds: Dictionary = {1: [2, 3, 5], 2: [2, 4, 6], 3: [2, 4, 6]}
	var pillows: Dictionary = {1: Color8(190, 182, 160), 2: Color8(246, 246, 240)}
	pillows[3] = pillows[2]
	for level: int in [1, 2, 3]:
		for modules: int in [1, 2, 3]:
			var image: Image = (
				main.content.room_texture("base:dormitory", level, modules, "").get_image()
			)
			var spots: Array[Vector2] = BedSpots.in_room("base:dormitory", level, modules)
			var counts: Array = beds[level]
			var count: int = counts[modules - 1]
			assert_eq(spots.size(), count, "level %d, %d" % [level, modules])
			for spot: Vector2 in spots:
				# The middle of the pillow is 21 pixels left of the place, above the mattress.
				var pixel: Color = image.get_pixel(int(spot.x) - 21, int(spot.y) - 5)
				var pillow: Color = pillows[level]
				var off: float = (
					absf(pixel.r - pillow.r) + absf(pixel.g - pillow.g) + absf(pixel.b - pillow.b)
				)
				assert_lt(off, 0.05, "level %d, %d modules, %s" % [level, modules, spot])
				assert_between(spot.x, ResidentLayer.WALL_MARGIN, image.get_width() - 18.0)


func test_a_sleeper_climbs_into_its_bunk_and_is_grabbed_there() -> void:
	var view: ResidentView = ResidentView.new()
	add_child_autofree(view)
	view.process_mode = Node.PROCESS_MODE_DISABLED
	view.bind({"id": 4, "sex": "female"})
	view.place(1, 0.0, 190.0, 114.0)
	view.activity = ACT.SLEEP
	view.night = true
	view.bed_x = 52.0
	view.bed_lift = 51.0
	for step: int in 100:
		view.walk(0.1)
		view.animate(0.1)
	assert_true(view.is_sleeping())
	assert_true(view.is_under(Vector2(52, 114 - 59)))
	assert_false(view.is_under(Vector2(52, 110)))


func test_residents_at_rest_move_apart_without_jumping() -> void:
	var layer: ResidentLayer = ResidentLayer.new()
	add_child_autofree(layer)
	layer.set_process(false)
	var views: Array[ResidentView] = []
	for id: int in [1, 2, 3]:
		var view: ResidentView = layer._take(id)
		view.process_mode = Node.PROCESS_MODE_DISABLED
		view.bind({"id": id, "sex": "male"})
		view.place(9, 0.0, 150.0, 100.0)
		view.position.x = 70.0
		view.targeted = true
		views.append(view)
	var before: float = views[0].position.x
	layer.separate(0.05)
	var longest: float = ResidentLayer.SEPARATE_SPEED * 0.05
	assert_lt(absf(views[0].position.x - before), longest + 0.01, "a step, not a jump")
	for step: int in 200:
		layer.separate(0.05)
	var at: Array[float] = []
	for view: ResidentView in views:
		at.append(view.position.x)
	at.sort()
	assert_gt(at[1] - at[0], ResidentLayer.PERSONAL_SPACE - 1.0)
	assert_gt(at[2] - at[1], ResidentLayer.PERSONAL_SPACE - 1.0)
	assert_between(at[0], 0.0, 150.0)
	assert_between(at[2], 0.0, 150.0)


func test_a_crowd_stands_in_two_rows() -> void:
	var layer: ResidentLayer = ResidentLayer.new()
	add_child_autofree(layer)
	layer.set_process(false)
	var views: Array[ResidentView] = []
	for id: int in range(1, 11):
		var view: ResidentView = layer._take(id)
		view.bind({"id": id, "sex": "female"})
		view.place(9, 0.0, 150.0, 100.0)
		views.append(view)
	layer._crowd_rows()
	var behind: int = views.filter(func(view: ResidentView) -> bool: return view.crowded).size()
	assert_eq(behind, 5)


## The highest point of a figure (a quiff) stays inside its portrait.
func test_a_portrait_holds_the_whole_haircut() -> void:
	var top: float = -ResidentPose.HEAD + 12.5
	assert_gte(Portrait.SIZE.y - 2.0, top * Portrait.ZOOM)


func test_a_room_of_a_pack_may_name_its_gesture() -> void:
	var trade: Dictionary = {"production": {"resource": "food"}}
	var rules: Dictionary = {"food_resource": "food"}
	assert_eq(ResidentActions.of_room(trade, [], rules), ACT.STIR)
	trade["work_gesture"] = "tend"
	assert_eq(ResidentActions.of_room(trade, [], rules), ACT.TEND)
	trade["work_gesture"] = null
	assert_eq(ResidentActions.of_room(trade, [], rules), ACT.STIR)
