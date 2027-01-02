extends GutTest
## Touch and small screens (T1.56): targets of 48 px at least, lists scrolled with the finger,
## nothing that only a hover shows, and 30 frames per second after 30 s without input.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const SAVE: String = "res://../crates/core/benches/fixtures/reference_save.json"
const SAVE_PATH: String = "user://test_touch.json"
const MIN_TARGET: float = 48.0
const SIZES: Array[Vector2i] = [Vector2i(1280, 720), Vector2i(1600, 720)]

var _main: Main
var _max_fps: int
var _view: Vector2i


func before_all() -> void:
	_max_fps = Engine.max_fps
	_view = get_tree().root.content_scale_size


func before_each() -> void:
	TranslationServer.set_locale("fr")
	var envelope: Dictionary = {
		"envelope": 1,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(ProjectSettings.globalize_path(SAVE)),
	}
	var file: FileAccess = FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()
	_main = MAIN_SCENE.instantiate()
	_main.save_path = SAVE_PATH
	add_child_autofree(_main)
	# Nothing a test does is written back over the save of the next one.
	_main.save_path = ""
	_main.set_process(false)
	_main._process(0.0)
	while _main.screens().count() > 0:
		_main.screens().close_top()


func after_all() -> void:
	Options.idle_saving = OS.has_feature("mobile")
	Engine.max_fps = _max_fps
	get_tree().root.content_scale_size = _view
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_every_target_of_every_screen_is_48_px_at_least() -> void:
	for name: String in _openers():
		await _open(name)
		for node: Node in _main.find_children("*", "Control", true, false):
			var control: Control = node
			if _is_target(control) and control.is_visible_in_tree():
				var size: Vector2 = control.size
				assert_true(
					size.x >= MIN_TARGET and size.y >= MIN_TARGET,
					"%s: %s %s %s" % [name, control.get_class(), _text(control), size]
				)
		_close_all()


func test_the_rows_of_the_resident_list_are_targets_too() -> void:
	await _open("list")
	var list: ResidentList = _main.screens().top()
	var tree: Tree = list.find_children("*", "Tree", true, false)[0]
	var row: TreeItem = tree.get_root().get_child(0)
	assert_gte(tree.get_item_area_rect(row).size.y, MIN_TARGET)
	# A finger that scrolls opens no sheet; a tap does.
	var at: Vector2 = tree.get_item_area_rect(row).get_center()
	_press(tree, at, true)
	_press(tree, at + Vector2(0, 80), false)
	assert_null(_main.screens().find(ResidentSheet))
	_press(tree, at, true)
	_press(tree, at, false)
	assert_not_null(_main.screens().find(ResidentSheet))


func test_a_finger_catches_a_resident_on_a_small_view() -> void:
	var layer: ResidentLayer = _main.residents()
	var view: ResidentView = layer.resident_view(_inside())
	var beside: Vector2 = view.position + Vector2(40, -ResidentView.BODY_SIZE.y / 2.0)
	# 24 px on the screen are 65 units of the shelter at the smallest zoom.
	var radius: float = MIN_TARGET / 2.0 / ShelterCamera.MIN_ZOOM
	assert_gt(layer.resident_near(beside, radius), 0)


func test_every_list_scrolls_with_the_finger() -> void:
	for name: String in _openers():
		await _open(name)
		for node: Node in _main.find_children("*", "ScrollContainer", true, false):
			var scroll: ScrollContainer = node
			# The menu of a drop-down list is the engine's own: it scrolls by itself.
			if _in_popup(scroll):
				continue
			assert_true(scroll is TouchScroll, "%s: %s" % [name, scroll.get_path()])
			for child: Node in scroll.find_children("*", "Control", true, false):
				var control: Control = child
				if control is ScrollBar or TouchScroll.keeps_gesture(control):
					continue
				assert_ne(
					control.mouse_filter,
					Control.MOUSE_FILTER_STOP,
					"%s: %s blocks the finger" % [name, _text(control)]
				)
		_close_all()


func test_no_information_needs_a_hover() -> void:
	var food: Control = _main.resource_bar().item_frame("base:food")
	var press: InputEventMouseButton = InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	food.gui_input.emit(press)
	# The tap names the resource and its group (R.42).
	var named: String = _main.content.display_name(_main.content.resource_def("base:food"))
	var expected: String = tr("ui.hud.resource_in_group") % [named, tr("hud_group.shelter.name")]
	assert_eq(_main.feed().last_text, expected)
	for name: String in _openers():
		await _open(name)
		for node: Node in _main.find_children("*", "Control", true, false):
			var control: Control = node
			# The only tooltips are those of the resources, shown on tap too.
			if not control.tooltip_text.is_empty():
				assert_true(_main.resource_bar().is_ancestor_of(control), control.tooltip_text)
		_close_all()


func test_screens_stay_inside_a_small_and_a_wide_screen() -> void:
	for size: Vector2i in SIZES:
		get_tree().root.content_scale_size = size
		for name: String in _openers():
			await _open(name)
			var screen: Control = _main.screens().top()
			var view: Rect2 = screen.get_viewport_rect() if screen != null else Rect2()
			for node: Node in _main.screens().find_children("*", "Button", true, false):
				var button: Button = node
				if button.is_visible_in_tree() and not _in_a_list(button):
					assert_true(
						view.encloses(button.get_global_rect()),
						"%s %s: %s %s" % [size, name, _text(button), button.get_global_rect()]
					)
			_close_all()


func test_a_long_offline_report_stays_on_the_screen() -> void:
	var report: Dictionary = {"duration_ms": 3600000, "deaths": []}
	var quests: Array = []
	for index: int in 40:
		quests.append({"quest": "base:first_steps", "result": "completed"})
	report["quests"] = quests
	var screen: OfflineReportScreen = OfflineReportScreen.new()
	screen.show_report(_main, _main.screens(), report)
	_main.screens().open(screen)
	await wait_seconds(Motion.SCREEN * 2.0)
	var view: Rect2 = screen.get_viewport_rect()
	var buttons: Array[Node] = screen.find_children("*", "Button", true, false)
	var close: Button = buttons[-1]
	assert_true(view.encloses(close.get_global_rect()), str(close.get_global_rect()))


func test_thirty_frames_per_second_after_thirty_seconds_without_input() -> void:
	Options.idle_saving = true
	var touch: InputEventScreenTouch = InputEventScreenTouch.new()
	Options._input(touch)
	Options._process(29.0)
	assert_eq(Engine.max_fps, 0)
	Options._process(2.0)
	assert_eq(Engine.max_fps, Options.SAVING_FPS)
	Options._input(touch)
	assert_eq(Engine.max_fps, 0)
	Options.idle_saving = false
	Options._process(60.0)
	assert_eq(Engine.max_fps, 0)


func _press(control: Control, at: Vector2, pressed: bool) -> void:
	var event: InputEventMouseButton = InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_LEFT
	event.pressed = pressed
	event.position = at
	control.gui_input.emit(event)


func _openers() -> Array[String]:
	return [
		"hud",
		"room",
		"upgrade",
		"list",
		"sheet",
		"assign",
		"rename",
		"inventory",
		"who",
		"plans",
		"workshop",
		"themes",
		"build",
		"pause",
		"options",
		"credits",
		"explorers",
		"send",
		"picker",
		"journal",
		"loot",
		"quest_map",
		"team",
		"quest",
		"offline",
		"robots",
		"robot_floor",
		"crates",
		"crate_reveal",
		"objectives",
		"achievements",
		"modes",
		"shelter_name",
		"appearance",
		"title",
	]


func _open(name: String) -> void:
	var screens: ScreenManager = _main.screens()
	var resident: int = _inside()
	match name:
		"room":
			GameEvents.room_selected.emit(_room("base:dormitory"))
		"upgrade":
			for id: int in _main.store.rooms.keys():
				if _main.ask("upgrade_preview", {"room": id}) != null:
					UpgradeDialog.new().show_upgrade(_main, screens, id)
					break
		"list":
			_main.open_resident_list()
		"appearance":
			AppearanceDialog.new().show_for(_main, screens, resident)
		"sheet", "assign", "rename":
			var sheet: ResidentSheet = ResidentSheet.new()
			sheet.show_for(_main, screens, resident)
			if name == "assign":
				sheet.change_room()
			elif name == "rename":
				sheet.rename()
		"inventory", "who":
			InventoryScreen.new().show_inventory(_main, screens)
			if name == "who":
				var item: int = _main.store.items.keys()[0]
				(screens.top() as InventoryScreen).equip(item)
		"plans":
			PlansScreen.new().show_plans(_main, screens)
		"workshop":
			WorkshopScreen.new().show_workshop(_main, screens, _room("base:weapon_workshop"))
		"themes":
			ThemeScreen.new().show_themes(_main, screens, _room("base:dormitory"))
		"build":
			_main.build_menu().open()
		"pause":
			_main.open_pause_menu()
		"options":
			_main._open_options()
		"credits":
			_main._open_credits()
		"explorers", "journal", "loot":
			_main.send_command(
				{"type": "start_exploration", "resident": resident, "medkits": 0, "antirads": 0}
			)
			_main._process(1.0)
			ExplorersScreen.open_for(_main)
			var explorers: ExplorersScreen = screens.find(ExplorersScreen)
			if name == "journal":
				explorers.open_journal(resident)
			elif name == "loot":
				explorers.open_loot(resident)
		"send":
			SendDialog.open_for(_main, resident)
		"picker":
			ExplorersScreen.open_for(_main)
			(screens.find(ExplorersScreen) as ExplorersScreen).open_picker()
		"quest_map", "team":
			QuestMapScreen.open_for(_main)
			if name == "team":
				(screens.find(QuestMapScreen) as QuestMapScreen).open_team("base:first_steps")
		"quest":
			# The reference save may already have a team on a quest.
			if _main.store.teams.is_empty():
				_main.send_command(
					{
						"type": "start_quest",
						"quest": "base:first_steps",
						"team": [resident],
						"medkits": 0
					}
				)
				_main._process(0.0)
			if not _main.store.teams.is_empty():
				var team: int = _main.store.teams.keys()[0]
				QuestScreen.open_for(_main, team)
		"offline":
			_main.catch_up(3600000)
		"robots", "robot_floor":
			RobotsScreen.new().show_robots(_main, screens)
			if name == "robot_floor":
				var robot: int = _main.store.robots.keys()[0]
				(screens.top() as RobotsScreen).choose_floor(robot)
		"crates", "crate_reveal":
			CratesScreen.new().show_crates(_main, screens)
			if name == "crate_reveal":
				(screens.top() as CratesScreen).open_crate("base:supply_crate")
				_main._process(0.0)
		"objectives", "achievements":
			var objectives: ObjectivesScreen = ObjectivesScreen.new()
			objectives.show_objectives(_main, screens)
			if name == "achievements":
				objectives.show_tab(true)
		"modes":
			ModeScreen.new().show_modes(_main, screens)
		"shelter_name":
			ShelterNameDialog.new().show_for(_main, screens)
		"title":
			_main._open_title()
	await wait_seconds(Motion.SCREEN * 2.0)


## The first resident who is in the shelter (the reference save has explorers).
func _inside() -> int:
	for resident: Dictionary in _main.store.residents.values():
		if resident.get("away") == null:
			return resident.get("id", -1)
	fail_test("every resident is outside")
	return -1


func _close_all() -> void:
	_main.build_menu().cancel()
	while _main.screens().count() > 0:
		_main.screens().close_top()
	await wait_seconds(Motion.SCREEN * 2.0)


func _room(def: String) -> int:
	for room: Dictionary in _main.store.rooms.values():
		if room.get("def") == def:
			return room.get("id", -1)
	fail_test("no room " + def)
	return -1


func _is_target(control: Control) -> bool:
	return control is BaseButton or control is Slider or control is LineEdit


func _in_a_list(node: Node) -> bool:
	var parent: Node = node.get_parent()
	while parent != null:
		if parent is ScrollContainer:
			return true
		parent = parent.get_parent()
	return false


func _in_popup(node: Node) -> bool:
	var parent: Node = node.get_parent()
	while parent != null:
		if parent is Popup:
			return true
		parent = parent.get_parent()
	return false


func _text(control: Control) -> String:
	if control is Button:
		return (control as Button).text
	return str(control.name)
