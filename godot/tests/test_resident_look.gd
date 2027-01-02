extends GutTest
## The figure of a resident (R.46): face from its morale, blink, simpler figure seen from far.

var _view: ResidentView


func before_each() -> void:
	_view = ResidentView.new()
	add_child_autofree(_view)
	_view.set_process(false)
	_view.bind({"id": 7, "sex": "female"})


func test_the_face_follows_the_morale() -> void:
	var expected: Dictionary = {
		100.0: ResidentPainter.Mood.HAPPY,
		70.0: ResidentPainter.Mood.HAPPY,
		55.0: ResidentPainter.Mood.NEUTRAL,
		40.0: ResidentPainter.Mood.NEUTRAL,
		39.0: ResidentPainter.Mood.UNHAPPY,
		0.0: ResidentPainter.Mood.UNHAPPY,
	}
	for morale: float in expected:
		_view.show_state({"sex": "female", "morale": morale})
		var wanted: int = expected[morale]
		assert_eq(_view.mood(), wanted, "morale %s" % morale)


func test_the_eyes_blink_and_open_again() -> void:
	var closed: int = 0
	var changes: int = 0
	var before: bool = false
	for step: int in 600:
		_view.animate(0.05)
		closed += 1 if _view.is_blinking() else 0
		changes += 1 if _view.is_blinking() != before else 0
		before = _view.is_blinking()
	assert_between(changes, 10, 32, "a blink every few seconds over 30 s")
	assert_lt(closed, 60, "open most of the time")


func test_far_from_the_camera_the_figure_is_simpler() -> void:
	var camera: Camera2D = Camera2D.new()
	add_child_autofree(camera)
	camera.make_current()
	camera.force_update_scroll()
	_view.animate(0.1)
	assert_false(_view.shows_far())
	camera.zoom = Vector2.ONE * ShelterCamera.MIN_ZOOM
	camera.force_update_scroll()
	_view.animate(0.1)
	assert_true(_view.shows_far())
	# The small size of a child does not make it far.
	camera.zoom = Vector2.ONE * 0.8
	camera.force_update_scroll()
	_view.show_state({"sex": "female", "stage": "child"})
	_view.animate(0.1)
	assert_false(_view.shows_far())
