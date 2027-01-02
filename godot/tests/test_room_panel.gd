extends GutTest
## Room panel (T1.23): detail of the room, buttons that send the commands, destroy confirmation.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const REFERENCE: String = "res://../crates/core/benches/fixtures/reference_save.json"
const SAVE_PATH: String = "user://test_room_panel.json"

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


func test_upgrade_button_shows_a_preview_and_sends_nothing() -> void:
	var panel: RoomPanel = _open(9)
	panel.press("upgrade")
	_main._process(0.0)
	var dialog: UpgradeDialog = _main.screens().top()
	assert_not_null(dialog)
	assert_eq(_level(9), 1)
	assert_eq(dialog.confirm_button().text, "Confirm (400 cells)")
	assert_false(dialog.confirm_button().disabled)
	assert_eq(dialog.reason(), "")
	var shown: String = "\n".join(dialog.rows())
	assert_string_contains(shown, "per cycle | 10 | 13 (+3)")
	assert_string_contains(shown, "Cycle duration")


func test_cancel_sends_no_upgrade() -> void:
	var panel: RoomPanel = _open(9)
	var dialog: UpgradeDialog = panel.open_upgrade()
	dialog.press_cancel()
	_main._process(0.0)
	assert_eq(_level(9), 1)
	assert_null(_main.screens().find(UpgradeDialog))


func test_an_upgrade_too_expensive_is_previewed_but_not_confirmed() -> void:
	var spend: Dictionary = {"type": "build_room", "def": "test:generator", "floor": 0}
	var panel: RoomPanel = _open(9)
	# Builds until the cells left cannot pay 400 for one module.
	for column: int in [7, 10, 13, 16]:
		spend["column"] = column
		_main.send_command(spend)
	_main._process(0.0)
	var dialog: UpgradeDialog = panel.open_upgrade()
	assert_gt(dialog.rows().size(), 0)
	assert_true(dialog.confirm_button().disabled)
	assert_eq(dialog.reason(), "Not enough cells.")


func test_the_highest_level_has_no_upgrade() -> void:
	var main: Main = _reference_shelter()
	var id: int = -1
	for room: Dictionary in main.store.rooms.values():
		if room.get("def") == "base:dormitory" and room.get("level") == 3:
			id = room.get("id", -1)
	assert_gt(id, 0)
	GameEvents.room_selected.emit(id)
	var panel: RoomPanel = main.screens().find(RoomPanel)
	assert_eq(panel.button_text("upgrade"), "Highest level")
	var preview: Variant = main.ask("upgrade_preview", {"room": id})
	assert_true(preview == null)
	assert_null(panel.open_upgrade())
	assert_null(main.screens().find(UpgradeDialog))


func test_confirming_the_preview_sends_the_command() -> void:
	var panel: RoomPanel = _open(9)
	panel.open_upgrade().press_confirm()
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


func _level(room_id: int) -> int:
	var room: Dictionary = _main.store.rooms[room_id]
	return room.get("level")


## The reference shelter of the benchmarks: it has rooms at the highest level.
func _reference_shelter() -> Main:
	var envelope: Dictionary = {
		"envelope": 1,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(ProjectSettings.globalize_path(REFERENCE)),
	}
	var file: FileAccess = FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()
	var main: Main = MAIN_SCENE.instantiate()
	main.save_path = SAVE_PATH
	add_child_autofree(main)
	main.save_path = ""
	main.set_process(false)
	main._process(0.0)
	while main.screens().count() > 0:
		main.screens().close_top()
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))
	return main
