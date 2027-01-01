extends GutTest
## Drag and drop of the residents and list of the residents (T1.24).

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 4})
	_main._process(0.0)


func test_dropping_a_resident_on_a_room_assigns_it() -> void:
	var layer: ResidentLayer = _main.residents()
	var view: ResidentView = layer.resident_view(3)
	assert_true(layer.begin_drag(view.position + Vector2(0, -10)))
	var target: Vector2 = Vector2(5.5, 0.5) * ShelterView.CELL
	layer.drag_to(target)
	layer.end_drag(target)
	_main._process(0.0)
	var resident: Dictionary = _main.store.residents[3]
	var room: int = resident.get("room")
	assert_eq(room, 9)
	assert_eq(view.room_id, 9)


func test_drag_through_the_camera_assigns_the_resident() -> void:
	var camera: ShelterCamera = _main.camera()
	var view: ResidentView = _main.residents().resident_view(4)
	var start: Vector2 = _to_screen(camera, view.position + Vector2(0, -10))
	var end: Vector2 = _to_screen(camera, Vector2(5.5, 0.5) * ShelterView.CELL)
	_button(camera, true, start)
	var motion: InputEventMouseMotion = InputEventMouseMotion.new()
	motion.position = end
	motion.relative = end - start
	camera._unhandled_input(motion)
	_button(camera, false, end)
	_main._process(0.0)
	var resident: Dictionary = _main.store.residents[4]
	var room: int = resident.get("room")
	assert_eq(room, 9)


func test_drop_on_a_full_room_swaps_with_the_least_fit_resident() -> void:
	var layer: ResidentLayer = _main.residents()
	for id: int in [3, 4]:
		_main.send_command({"type": "assign_resident", "resident": id, "room": 9})
	_main._process(0.0)
	layer.finish_journeys()
	var swap: Dictionary = SwapFormat.preview(_main, 5, 9)
	var evicted: int = swap.get("evicted", -1)
	assert_true(evicted in [3, 4])
	var view: ResidentView = layer.resident_view(5)
	layer.begin_drag(view.position + Vector2(0, -10))
	var target: Vector2 = Vector2(5.5, 0.5) * ShelterView.CELL
	layer.drag_to(target)
	# The card names the resident who would leave, and where it would go (the entrance).
	assert_eq(
		layer.card.extra_text(),
		"Swaps with %s, who goes to: entrance" % SwapFormat.resident_name(_main, evicted)
	)
	layer.end_drag(target)
	_main._process(0.0)
	var moved: Dictionary = _main.store.residents[5]
	var room: int = moved.get("room")
	assert_eq(room, 9)
	var left: Dictionary = _main.store.residents[evicted]
	assert_true(left.get("room") == null)


func test_drop_outside_a_room_puts_the_resident_back() -> void:
	var layer: ResidentLayer = _main.residents()
	var view: ResidentView = layer.resident_view(5)
	layer.begin_drag(view.position + Vector2(0, -10))
	layer.drag_to(Vector2(-500, -500))
	layer.end_drag(Vector2(-500, -500))
	assert_eq(view.room_id, -1)
	assert_true(view.visible)


func test_list_shows_every_resident_and_sorts() -> void:
	_main.open_resident_list()
	var list: ResidentList = _main.screens().find(ResidentList)
	var names: Array[String] = list.shown_names()
	assert_eq(names.size(), 6)
	var sorted: Array[String] = names.duplicate()
	sorted.sort()
	assert_eq(names, sorted)
	list.sort_by(ResidentList.COLUMN_NAME)
	sorted.reverse()
	assert_eq(list.shown_names(), sorted)


func test_drag_over_a_room_shows_the_aptitude_it_uses() -> void:
	var layer: ResidentLayer = _main.residents()
	var view: ResidentView = layer.resident_view(3)
	layer.begin_drag(view.position + Vector2(0, -10))
	layer.drag_to(Vector2(5.5, 0.5) * ShelterView.CELL)
	var vigor: int = _main.ask("effective_aptitude", {"resident": 3, "aptitude": "test:vigor"})
	assert_eq(layer.hovered_room(), 9)
	assert_string_starts_with(_main.shelter().room_view(9).drop_hint(), "VIG %d" % vigor)
	assert_string_starts_with(layer.card.fit_text(), "VIG %d" % vigor)
	layer.end_drag(Vector2(-500, -500))
	assert_eq(_main.shelter().room_view(9).drop_hint(), "")
	assert_false(layer.card.visible)


func test_list_highlights_the_aptitude_of_the_room_and_sorts_by_work() -> void:
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(0.0)
	_main.open_resident_list()
	var list: ResidentList = _main.screens().find(ResidentList)
	var vigor: int = _main.ask("effective_aptitude", {"resident": 3, "aptitude": "test:vigor"})
	assert_eq(list.highlighted_columns(3), [list.aptitude_column("test:vigor")])
	assert_eq(list.highlighted_columns(4), [])
	assert_string_starts_with(list.cell_text(3, list.fit_column()), "VIG %d" % vigor)
	# Sorted by work: the residents without a room (no value) come first, then resident 3.
	list.sort_by(list.fit_column())
	var last: int = list.shown_ids().back()
	assert_eq(last, 3)


func test_selecting_a_resident_in_the_list_reassigns_it() -> void:
	_main.open_resident_list()
	var list: ResidentList = _main.screens().find(ResidentList)
	var sheet: ResidentSheet = list.select_resident(3)
	var dialog: AssignDialog = sheet.change_room()
	# The generator (vigor), then the entrance (no aptitude).
	assert_eq(dialog.offered_rooms(), [9, 1])
	var vigor: int = _main.ask("effective_aptitude", {"resident": 3, "aptitude": "test:vigor"})
	assert_string_contains(dialog.room_text(9), "0/2")
	assert_string_contains(dialog.room_text(9), "VIG %d" % vigor)
	dialog.press(9)
	_main._process(0.0)
	var resident: Dictionary = _main.store.residents[3]
	var room: int = resident.get("room")
	assert_eq(room, 9)
	assert_eq(_main.screens().top(), sheet)
	dialog = sheet.change_room()
	assert_eq(dialog.offered_rooms(), [1])
	dialog.press(-1)
	_main._process(0.0)
	resident = _main.store.residents[3]
	assert_true(resident.get("room") == null)


func test_dialog_offers_a_swap_with_a_full_room() -> void:
	for id: int in [3, 4]:
		_main.send_command({"type": "assign_resident", "resident": id, "room": 9})
	_main._process(0.0)
	_main.open_resident_list()
	var list: ResidentList = _main.screens().find(ResidentList)
	var dialog: AssignDialog = list.select_resident(5).change_room()
	# The entrance has places; the full generator comes after, as a swap.
	assert_eq(dialog.offered_rooms(), [1, 9])
	var evicted: int = SwapFormat.preview(_main, 5, 9).get("evicted", -1)
	assert_string_contains(
		dialog.room_text(9), "Swaps with %s" % SwapFormat.resident_name(_main, evicted)
	)
	dialog.press(9)
	_main._process(0.0)
	var moved: Dictionary = _main.store.residents[5]
	var room: int = moved.get("room")
	assert_eq(room, 9)


func _to_screen(camera: ShelterCamera, world: Vector2) -> Vector2:
	return (world - camera.position) * camera.zoom + camera.get_viewport_rect().size / 2.0


func _button(camera: ShelterCamera, pressed: bool, at: Vector2) -> void:
	var event: InputEventMouseButton = InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_LEFT
	event.pressed = pressed
	event.position = at
	camera._unhandled_input(event)
