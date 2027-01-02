extends GutTest
## The animations of the residents (R.47): the gesture of each room, the walk, the night, the
## drag. Display only.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const ACT = ResidentActions.Act

var _view: ResidentView


func before_each() -> void:
	DisplayClock.fixed_hour = 12
	_view = ResidentView.new()
	add_child_autofree(_view)
	_view.process_mode = Node.PROCESS_MODE_DISABLED
	_view.bind({"id": 5, "sex": "male"})
	_view.place(1, 0.0, 120.0, 100.0)


func after_all() -> void:
	DisplayClock.fixed_hour = 12


## Every room of the base pack has the gesture of its trade, read from its definition.
func test_each_kind_of_room_has_its_gesture() -> void:
	var main: Main = MAIN_SCENE.instantiate()
	main.save_path = ""
	add_child_autofree(main)
	main.set_process(false)
	var expected: Dictionary = {
		"generator": ACT.CRANK,
		"power_station": ACT.CRANK,
		"water_plant": ACT.VALVE,
		"purifier": ACT.VALVE,
		"kitchen": ACT.STIR,
		"greenhouse": ACT.TEND,
		"hydroponics": ACT.TEND,
		"infirmary": ACT.MIX,
		"laboratory": ACT.MIX,
		"weapon_workshop": ACT.HAMMER,
		"outfit_workshop": ACT.SEW,
		"theme_workshop": ACT.PAINT,
		"radio": ACT.BROADCAST,
		"warden_office": ACT.READ,
		"hair_salon": ACT.SNIP,
		"dormitory": ACT.SLEEP,
		"weight_room": ACT.LIFT,
		"cardio_room": ACT.RUN,
		"lounge": ACT.TALK,
		"card_room": ACT.CARDS,
		"games_room": ACT.THROW,
		"lookout": ACT.WATCH,
		"library": ACT.READ,
		"storage": ACT.STAND,
		"entrance": ACT.STAND,
	}
	for name: String in expected:
		var def: Dictionary = main.content.room_def("base:%s" % name)
		var act: ResidentActions.Act = ResidentActions.of_room(
			def, main.content.room_defs(), main.content.rules
		)
		var wanted: ResidentActions.Act = expected[name]
		assert_eq(act, wanted, name)


func test_at_work_it_makes_the_gesture_of_its_room_and_a_child_does_not() -> void:
	_view.activity = ACT.HAMMER
	_view.working = true
	_wait_at_rest()
	assert_eq(_view.current_act(), ACT.HAMMER)
	var frames: Dictionary = {}
	for step: int in 60:
		_view.animate(0.05)
		frames[_view.current_frame()] = true
	assert_eq(frames.size(), ResidentActions.frame_count(ACT.HAMMER))
	_view.show_state({"sex": "male", "stage": "child"})
	assert_eq(_view.current_act(), ACT.STAND)


func test_at_work_it_stays_around_its_station() -> void:
	_view.working = true
	_view.station_x = 60.0
	var seen: Array[float] = []
	for step: int in 600:
		_view.walk(0.1)
		if step > 100:
			seen.append(_view.position.x)
	var nearest: float = seen.min()
	var farthest: float = seen.max()
	assert_between(nearest, 60.0 - ResidentView.STEP_ASIDE, 60.0)
	assert_eq(farthest, 60.0)


func test_the_legs_move_with_the_distance_walked() -> void:
	assert_eq(_view.current_act(), ACT.WALK)
	_view.animate(0.1)
	var start: int = _view.current_frame()
	_view.animate(0.5)
	assert_eq(_view.current_frame(), start, "not moved: same step")
	_view.position.x += ResidentView.STRIDE / 2.0
	_view.animate(0.5)
	var half: int = ResidentActions.frame_count(ACT.WALK) / 2
	assert_eq(absi(_view.current_frame() - start), half)


func test_idle_residents_vary_what_they_do() -> void:
	var seen: Dictionary = {}
	for step: int in 3000:
		_view.walk(0.1)
		_view.animate(0.1)
		seen[_view.current_act()] = true
	for act: ResidentActions.Act in [ACT.WALK, ACT.STAND, ACT.LOOK, ACT.STRETCH, ACT.YAWN]:
		assert_true(seen.has(act), "%s" % ACT.find_key(act))


func test_at_night_it_goes_to_its_bed_and_sleeps_until_morning() -> void:
	_view.activity = ACT.SLEEP
	_view.night = true
	_view.bed_x = 90.0
	for step: int in 100:
		_view.walk(0.1)
	assert_eq(_view.position.x, 90.0)
	assert_true(_view.is_sleeping())
	_view.night = false
	for step: int in 100:
		_view.walk(0.1)
	assert_false(_view.is_sleeping())


func test_the_night_follows_the_hour() -> void:
	var nights: Dictionary = {0: true, 6: true, 7: false, 12: false, 21: false, 22: true}
	for hour: int in nights:
		DisplayClock.fixed_hour = hour
		var wanted: bool = nights[hour]
		assert_eq(DisplayClock.is_night(0), wanted, "hour %d" % hour)


func test_dragged_it_dangles_then_lands_and_in_a_cabin_it_stands_still() -> void:
	_view.held = true
	assert_eq(_view.current_act(), ACT.HELD)
	_view.held = false
	_view.react()
	_view.animate(ResidentView.REACT_TIME * (1.0 - ResidentView.LANDING / 2.0))
	assert_eq(_view.current_act(), ACT.LAND)
	_view.animate(ResidentView.REACT_TIME)
	_view.set_travel(ResidentView.Travel.RIDE)
	assert_eq(_view.current_act(), ACT.RIDE)
	assert_eq(ResidentActions.frame_count(ACT.RIDE), 1)


## R.47: 200 residents on screen, all animated, within the frame budget of
## docs/PERFORMANCE.md (60 images per second: 16.6 ms, of which the PC target is a fifth). The
## bound asserted is wider, for a busy machine; the measured values are printed.
func test_two_hundred_residents_stay_within_the_frame() -> void:
	var views: Array[ResidentView] = []
	var acts: Array = ACT.values()
	for index: int in 200:
		var view: ResidentView = ResidentView.new()
		add_child_autofree(view)
		view.process_mode = Node.PROCESS_MODE_DISABLED
		view.bind({"id": index, "sex": "female" if index % 2 == 0 else "male"})
		var floor_y: float = 100.0 + 60.0 * (index / 20)
		view.place(index % 20, 0.0, 300.0, floor_y)
		view.working = index % 3 != 0
		view.activity = acts[ACT.CRANK + index % (acts.size() - ACT.CRANK)]
		views.append(view)
	await get_tree().process_frame
	var drawn: Array[int] = [0]
	for view: ResidentView in views:
		view.draw.connect(func() -> void: drawn[0] += 1)
	var frames: int = 120
	var spent: int = 0
	var step: Callable = func() -> void:
		for view: ResidentView in views:
			view.walk(1.0 / 60.0)
			view.animate(1.0 / 60.0)
	for frame: int in frames:
		spent += await _frame_time(step)
	var average: float = spent / 1000.0 / frames
	var redraws: float = float(drawn[0]) / frames
	var everyone: Callable = func() -> void:
		for view: ResidentView in views:
			view.queue_redraw()
	var all: float = await _frame_time(everyone) / 1000.0
	var told: String = "200 residents: %.2f ms per frame (%.1f redraws), %.2f ms to redraw all"
	gut.p(told % [average, redraws, all])
	assert_gt(drawn[0], frames * 10, "the views are really redrawn")
	assert_lt(average, 12.0)


## Microseconds of `work` and of the redraws it asks for: they are deferred calls, run between
## the two marks.
func _frame_time(work: Callable) -> int:
	var marks: Array[int] = [0, 0]
	var begin: Callable = func() -> void: marks[0] = Time.get_ticks_usec()
	var end: Callable = func() -> void: marks[1] = Time.get_ticks_usec()
	var start: int = Time.get_ticks_usec()
	begin.call_deferred()
	work.call()
	end.call_deferred()
	var asked: int = Time.get_ticks_usec() - start
	await get_tree().process_frame
	return asked + marks[1] - marks[0]


func _wait_at_rest() -> void:
	for step: int in 200:
		_view.walk(0.1)
		if _view.current_act() != ACT.WALK:
			break
	_view.animate(0.01)
