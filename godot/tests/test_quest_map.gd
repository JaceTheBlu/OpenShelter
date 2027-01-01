extends GutTest
## The map of the quests (R.23): no name or badge of the week covers another box, in both
## languages, at the normal and the largest text size; the markers are targets with a large icon;
## a map with many places grows and scrolls.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const SETTINGS: String = "user://test_quest_map_settings.cfg"
const VIEW: Vector2i = Vector2i(1280, 720)
const NORMAL: int = 0
const HUGE: int = 2

var _options_path: String
var _view: Vector2i
var _window: Vector2i


func before_all() -> void:
	_view = get_tree().root.content_scale_size
	_options_path = Options.path
	Options.path = SETTINGS
	_window = get_tree().root.size
	get_tree().root.content_scale_size = VIEW
	get_tree().root.size = VIEW


func before_each() -> void:
	Options.reset()
	Options.set_value("tutorial_done", true)


func after_all() -> void:
	Options.reset()
	Options.path = _options_path
	TranslationServer.set_locale("en")
	get_tree().root.content_scale_size = _view
	get_tree().root.size = _window
	for suffix: String in ["", ".tmp", ".bak", ".corrupt"]:
		if FileAccess.file_exists(SETTINGS + suffix):
			DirAccess.remove_absolute(SETTINGS + suffix)


func test_nothing_overlaps_in_french() -> void:
	await _check("fr", NORMAL)
	await _check("fr", HUGE)


func test_nothing_overlaps_in_english() -> void:
	await _check("en", NORMAL)
	await _check("en", HUGE)


func test_a_map_with_many_places_grows_without_overlap() -> void:
	var places: Dictionary = {}
	var names: Dictionary = {}
	for index: int in 40:
		var id: String = "place_%02d" % index
		places[id] = Vector2((index % 8) / 7.0, (index / 8) / 4.0)
		names[id] = Vector2(180, 28)
	var view: Vector2 = Vector2(1000, 300)
	var layout: MapLayout = MapLayout.of(view, places, names, MapView.MARKER)
	assert_gt(layout.size.x, view.x)
	var boxes: Array = layout.markers.values() + layout.names.values()
	assert_eq(_overlaps(boxes), 0)
	for box: Rect2 in boxes:
		assert_true(Rect2(Vector2.ZERO, layout.size).encloses(box), str(box))


func _check(language: String, text_size: int) -> void:
	Options.set_value("language", language)
	TranslationServer.set_locale(language)
	Options.set_value("text_size", text_size)
	var main: Main = MAIN_SCENE.instantiate()
	main.save_path = ""
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)
	main._process(0.0)
	while main.screens().count() > 0:
		main.screens().close_top()
	QuestMapScreen.open_for(main)
	await wait_seconds(Motion.SCREEN * 2.0)
	var screen: QuestMapScreen = main.screens().find(QuestMapScreen)
	var map: MapView = screen.map_view()
	var where: String = "%s, size %d" % [language, text_size]
	var boxes: Array = []
	var area: Rect2 = Rect2(Vector2.ZERO, map.canvas().size)
	var places: Array = main.content.outside.places()
	assert_eq(places.size(), 10, where)
	for def: Dictionary in places:
		var id: String = def.get("id", "")
		var button: Button = map.marker(id)
		var label: Label = map.name_label(id)
		assert_gte(minf(button.size.x, button.size.y), 48.0, where)
		assert_gte(button.size.x - 2.0 * MapView.ICON_MARGIN, 64.0, where)
		assert_not_null(button.icon, where)
		assert_gte(label.size.x, label.get_combined_minimum_size().x, where)
		for box: Rect2 in [button.get_rect(), label.get_rect()]:
			assert_true(area.encloses(box), "%s: %s outside the map" % [where, id])
			boxes.append(box)
	assert_eq(_overlaps(boxes), 0, where)
	# The ten places of the pack are all in view: nothing to scroll.
	assert_eq(map.canvas().custom_minimum_size, map.size, where)
	screen.set_process(false)
	var ids: Array[String] = []
	for def: Dictionary in places:
		ids.append(str(def.get("id", "")))
	# The two quests of a week of the pack, then the worst case: a badge on every place.
	var week: Array[String] = ["base:dam", "base:rail_yard"]
	map.mark_weekly(week)
	await wait_process_frames(2)
	assert_eq(map.canvas().custom_minimum_size, map.size, where)
	_check_badges(map, ids, week, where)
	map.mark_weekly(ids)
	await wait_process_frames(2)
	_check_badges(map, ids, ids, where)
	main.screens().close_top()
	main.queue_free()
	await wait_process_frames(2)


## Every badge of `marked` is shown next to its marker and covers no marker, name or badge.
func _check_badges(map: MapView, ids: Array[String], marked: Array[String], where: String) -> void:
	var boxes: Array = []
	for id: String in ids:
		boxes.append(map.marker(id).get_rect())
		boxes.append(map.name_label(id).get_rect())
		assert_eq(map.shows_week_badge(id), marked.has(id), "%s: %s" % [where, id])
	var area: Rect2 = Rect2(Vector2.ZERO, map.canvas().custom_minimum_size)
	for id: String in marked:
		var badge: Rect2 = map.week_badge(id).get_rect()
		assert_true(area.encloses(badge), "%s: badge of %s outside" % [where, id])
		var beside: Rect2 = map.marker(id).get_rect().grow(MapLayout.GAP + 1.0)
		assert_true(beside.intersects(badge), "%s: badge of %s away" % [where, id])
		boxes.append(badge)
	assert_eq(_overlaps(boxes), 0, where)


func _overlaps(boxes: Array) -> int:
	var count: int = 0
	for index: int in boxes.size():
		var box: Rect2 = boxes[index]
		for other: int in range(index + 1, boxes.size()):
			var second: Rect2 = boxes[other]
			if box.intersects(second):
				count += 1
	return count
