extends GutTest
## Room panel (T1.23): detail of the room, buttons that send the commands, destroy confirmation.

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


func test_selecting_a_room_opens_its_panel() -> void:
	var panel: RoomPanel = _open(9)
	assert_eq(panel.room_id, 9)
	assert_eq(panel.status_text(), "Paused: no resident")
	assert_eq(panel.button_text("upgrade"), "Upgrade (400 cells)")
	# Risk of 40 % without resident; refund of 62 cells.
	assert_eq(panel.button_text("rush"), "Rush (risk 40 %)")
	assert_eq(panel.button_text("destroy"), "Destroy (+62 cells)")


func test_the_entrance_has_no_destroy_button() -> void:
	var panel: RoomPanel = _open(1)
	assert_false(panel.open_button_visible("destroy"))


func test_panel_follows_the_room() -> void:
	var panel: RoomPanel = _open(9)
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(0.0)
	assert_eq(panel.status_text(), "Producing")


func test_upgrade_button_sends_the_command() -> void:
	var panel: RoomPanel = _open(9)
	panel.press("upgrade")
	_main._process(0.0)
	var room: Dictionary = _main.store.rooms[9]
	var level: int = room.get("level")
	assert_eq(level, 2)
	assert_eq(panel.button_text("upgrade"), "Upgrade (1,200 cells)")


func test_destroy_asks_a_confirmation_then_closes_the_panel() -> void:
	var panel: RoomPanel = _open(9)
	panel.press("destroy")
	var dialog: ConfirmDialog = _main.screens().top()
	assert_not_null(dialog)
	assert_true(_main.store.rooms.has(9))
	dialog.press_confirm()
	_main._process(0.0)
	assert_false(_main.store.rooms.has(9))
	assert_null(_main.screens().find(RoomPanel))


func test_panel_shows_the_aptitude_of_the_room_and_of_each_resident() -> void:
	_main.send_command({"type": "assign_resident", "resident": 3, "room": 9})
	_main._process(0.0)
	var panel: RoomPanel = _open(9)
	var vigor: int = _main.ask("effective_aptitude", {"resident": 3, "aptitude": "test:vigor"})
	var lines: Array[String] = panel.resident_lines()
	assert_eq(lines.size(), 1)
	assert_string_contains(lines[0], "VIG %d" % vigor)
	var fit: Dictionary = _main.aptitude_fit(3, 9)
	var aptitude: String = fit.get("aptitude")
	var value: int = fit.get("value")
	assert_eq(aptitude, "test:vigor")
	assert_eq(value, vigor)


func test_clicking_a_room_zooms_on_it_beside_its_panel_then_back() -> void:
	var camera: ShelterCamera = _main.camera()
	var before_position: Vector2 = camera.position
	var before_zoom: float = camera.zoom.x
	_main.shelter().room_clicked.emit(9)
	camera.skip_animation()
	assert_true(camera.is_focused())
	var panel: RoomPanel = _main.screens().find(RoomPanel)
	assert_eq(panel.room_id, 9)
	assert_gt(camera.zoom.x, before_zoom)
	# The room is shown whole, left of the panel.
	var view: RoomView = _main.shelter().room_view(9)
	var screen: Vector2 = camera.get_viewport_rect().size
	var left: Vector2 = _to_screen(camera, view.position)
	var right: Vector2 = _to_screen(camera, view.position + view.size)
	assert_gte(left.x, 0.0)
	assert_lte(right.x, screen.x - RoomPanel.WIDTH)
	assert_gte(left.y, 0.0)
	assert_lte(right.y, screen.y)
	# Closing the panel brings the view back.
	_main.screens().close(panel)
	await wait_process_frames(1)
	camera.skip_animation()
	assert_false(camera.is_focused())
	assert_almost_eq(camera.zoom.x, before_zoom, 0.001)
	assert_almost_eq(camera.position, before_position, Vector2(0.5, 0.5))


func test_selecting_another_room_keeps_the_view_to_come_back_to() -> void:
	_main.send_command({"type": "build_room", "def": "test:generator", "floor": 0, "column": 7})
	_main._process(0.0)
	var camera: ShelterCamera = _main.camera()
	var before_zoom: float = camera.zoom.x
	_main.shelter().room_clicked.emit(9)
	camera.skip_animation()
	_main.shelter().room_clicked.emit(1)
	await wait_process_frames(1)
	camera.skip_animation()
	assert_true(camera.is_focused())
	_main.screens().close_top()
	await wait_process_frames(1)
	camera.skip_animation()
	assert_almost_eq(camera.zoom.x, before_zoom, 0.001)


func _to_screen(camera: ShelterCamera, world: Vector2) -> Vector2:
	return (world - camera.position) * camera.zoom + camera.get_viewport_rect().size / 2.0


func _open(room_id: int) -> RoomPanel:
	GameEvents.room_selected.emit(room_id)
	var panel: RoomPanel = _main.screens().find(RoomPanel)
	return panel
