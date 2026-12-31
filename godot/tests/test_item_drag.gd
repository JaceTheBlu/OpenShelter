extends GutTest
## Drag and drop of an item of the inventory on a resident (T1.54), on the version 3 saved game
## of the core tests: a coverall (14) stored, resident 5 with a vigor of 3.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "res://../crates/core/tests/fixtures/saves/v3_test_minimal.json"
const SAVE_PATH: String = "user://test_item_drag.json"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	var envelope: Dictionary = {
		"envelope": 1,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(ProjectSettings.globalize_path(SAVE)),
	}
	var file: FileAccess = FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = SAVE_PATH
	add_child_autofree(_main)
	_main.set_process(false)
	_main._process(0.0)


func after_all() -> void:
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_a_press_without_moving_does_nothing() -> void:
	var screen: InventoryScreen = _inventory()
	var drag: ItemDrag = _main.item_drag
	drag.press(14, screen, Vector2(100, 100))
	drag.move(Vector2(105, 100))
	assert_false(drag.is_dragging())
	drag.release(Vector2(105, 100))
	assert_true(_item(14).get("equipped_by") == null)


func test_dropping_on_a_resident_of_the_shelter_equips_it() -> void:
	var screen: InventoryScreen = _inventory()
	# Once the screen has faded in.
	await wait_seconds(Motion.SCREEN * 2.0)
	assert_eq(screen.modulate.a, 1.0)
	var drag: ItemDrag = _main.item_drag
	var at: Vector2 = _screen_point(5)
	drag.press(14, screen, Vector2(10, 10))
	drag.move(at)
	assert_true(drag.is_dragging())
	assert_eq(screen.modulate.a, 0.0)
	# The residents of a room may overlap: whoever is aimed at is shown and takes the item.
	var aimed: int = drag.target()
	assert_gt(aimed, 0)
	assert_true(_main.residents().resident_view(aimed).targeted)
	assert_string_contains(drag.preview_text(), "Vigor")
	drag.release(at)
	_main._process(0.0)
	assert_eq(screen.modulate.a, 1.0)
	assert_false(_main.residents().resident_view(aimed).targeted)
	var owner: int = _item(14).get("equipped_by")
	assert_eq(owner, aimed)


func test_a_drop_on_nobody_changes_nothing() -> void:
	var screen: InventoryScreen = _inventory()
	var drag: ItemDrag = _main.item_drag
	drag.press(14, screen, Vector2(10, 10))
	drag.move(Vector2(1270, 10))
	assert_eq(drag.target(), -1)
	assert_string_contains(drag.preview_text(), "Drop it on a resident")
	drag.release(Vector2(1270, 10))
	assert_true(_item(14).get("equipped_by") == null)
	assert_eq(drag.preview_text(), "")


func test_dropping_on_the_sheet_equips_its_resident() -> void:
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), 5)
	sheet.equipment().open_inventory()
	var screen: InventoryScreen = _main.screens().top()
	await wait_process_frames(2)
	var drag: ItemDrag = _main.item_drag
	var at: Vector2 = sheet.panel_rect().get_center()
	drag.press(14, screen, Vector2(10, 10))
	drag.move(at)
	assert_eq(drag.target(), 5)
	assert_string_contains(drag.preview_text(), "Vigor 3 → 6")
	await wait_process_frames(2)
	assert_lt(drag.card_height(), 150.0)
	drag.release(at)
	_main._process(0.0)
	var owner: int = _item(14).get("equipped_by")
	assert_eq(owner, 5)


func test_the_icon_of_a_stored_item_starts_the_drag() -> void:
	var screen: InventoryScreen = _inventory()
	await wait_process_frames(2)
	var handles: Array = screen.card_list().find_children("*", "CenterContainer", true, false)
	assert_eq(handles.size(), 1)
	var handle: ItemDragHandle = handles[0]
	assert_eq(handle.item, 14)
	assert_true(handle.size.x >= 44.0 and handle.size.y >= 44.0)
	var press: InputEventMouseButton = InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = handle.size / 2.0
	handle._gui_input(press)
	var motion: InputEventMouseMotion = InputEventMouseMotion.new()
	motion.position = handle.get_global_rect().get_center() + Vector2(60, 0)
	_main.item_drag._input(motion)
	assert_true(_main.item_drag.is_dragging())
	var release: InputEventMouseButton = InputEventMouseButton.new()
	release.button_index = MOUSE_BUTTON_LEFT
	release.position = Vector2(1270, 10)
	_main.item_drag._input(release)
	assert_false(_main.item_drag.is_dragging())


func _item(id: int) -> Dictionary:
	return _main.store.items[id]


func _inventory() -> InventoryScreen:
	InventoryScreen.new().show_inventory(_main, _main.screens())
	return _main.screens().find(InventoryScreen)


func _screen_point(resident: int) -> Vector2:
	var view: ResidentView = _main.residents().resident_view(resident)
	var body: Vector2 = view.position + Vector2(0, -ResidentView.BODY_SIZE.y / 2.0)
	var world: Vector2 = _main.shelter().to_global(body)
	var camera: ShelterCamera = _main.camera()
	var centre: Vector2 = camera.get_viewport_rect().size / 2.0
	return (world - camera.position) * camera.zoom + centre
