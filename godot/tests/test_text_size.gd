extends GutTest
## The largest text size (R.08): on representative screens, in both languages, no text leaves its
## container, is cut or hides a line, and the parts of the HUD do not cover each other.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const SAVE: String = "res://../crates/core/benches/fixtures/reference_save.json"
const SAVE_PATH: String = "user://test_text_size.json"
const SETTINGS: String = "user://test_text_size_settings.cfg"
const VIEW: Vector2i = Vector2i(1280, 720)
const HUGE: int = 2
## Rounding of the layout.
const SLACK: float = 1.5
const SCREENS: Array[String] = [
	"hud",
	"room",
	"upgrade",
	"list",
	"sheet",
	"child",
	"inventory",
	"confirm",
	"arrival",
	"offline",
	"options",
	"credits",
	"build",
	"dormitory",
	"quests",
	"appearance",
]

var _main: Main
var _options_path: String
var _view: Vector2i
var _window: Vector2i


func before_all() -> void:
	_view = get_tree().root.content_scale_size
	_options_path = Options.path
	Options.path = SETTINGS
	_window = get_tree().root.size
	get_tree().root.content_scale_size = VIEW
	# The headless window is square: without its size the screen would be 1280 px high.
	get_tree().root.size = VIEW


func before_each() -> void:
	Options.reset()
	Options.set_value("tutorial_done", true)
	# Hidden by default (R.37): shown here so that the HUD is checked at its fullest.
	Options.set_value("show_play_time", true)


func after_all() -> void:
	Options.reset()
	Options.path = _options_path
	TranslationServer.set_locale("en")
	get_tree().root.content_scale_size = _view
	get_tree().root.size = _window
	for path: String in [SETTINGS, SAVE_PATH]:
		for suffix: String in ["", ".tmp", ".bak", ".corrupt"]:
			if FileAccess.file_exists(path + suffix):
				DirAccess.remove_absolute(path + suffix)


func test_the_screen_is_the_one_of_the_game() -> void:
	_start("en")
	assert_eq(_main.screens().get_viewport_rect().size, Vector2(VIEW))


func test_no_text_leaves_its_container_in_french() -> void:
	await _check_every_screen("fr")


func test_no_text_leaves_its_container_in_english() -> void:
	await _check_every_screen("en")


func test_the_carousel_covers_a_third_of_the_screen_at_most() -> void:
	for language: String in ["fr", "en"]:
		_start(language)
		_open("build")
		await wait_seconds(Motion.SCREEN * 2.0)
		var screen: BuildScreen = _main.screens().find(BuildScreen)
		var band: Control = screen.carousel().get_parent().get_parent()
		assert_lte(band.size.y, VIEW.y / 3.0, "%s: %s" % [language, band.size])
		_main.build_menu().cancel()
		_main.screens().close_top()


func test_the_messages_stay_below_the_top_of_the_screen() -> void:
	_start("fr")
	for index: int in 6:
		_main.feed().push("%d %s" % [index, tr("ui.title.backup_offer")])
	await wait_process_frames(3)
	var objectives: Control = _main.get_node("Hud/ObjectivesButton")
	var feed: NotificationFeed = _main.feed()
	var first: Control = feed.get_child(0)
	assert_gte(first.get_global_rect().position.y, objectives.get_global_rect().end.y)


func _check_every_screen(language: String) -> void:
	_start(language)
	for screen: String in SCREENS:
		_open(screen)
		await wait_seconds(Motion.SCREEN * 2.0)
		var problems: PackedStringArray = _problems()
		assert_eq("\n".join(problems), "", "%s in %s" % [screen, language])
		_main.build_menu().cancel()
		while _main.screens().count() > 0:
			_main.screens().close_top()
		await wait_seconds(Motion.SCREEN * 2.0)


func test_the_lines_of_the_inventory_cards_stay_whole_with_very_large_texts() -> void:
	for language: String in ["fr", "en"]:
		_start(language)
		_open("inventory")
		var screen: InventoryScreen = _main.screens().find(InventoryScreen)
		screen.card_list().flush()
		await wait_seconds(Motion.SCREEN * 2.0)
		var broken: PackedStringArray = []
		for card: Node in screen.card_list().get_children():
			for node: Node in card.find_children("*", "Label", true, false):
				var label: Label = node
				if label.get_line_count() > 1:
					broken.append(label.text)
		assert_eq("\n".join(broken), "", language)
		_main.screens().close_top()


func test_a_room_of_two_resources_shows_its_residents_without_scrolling() -> void:
	for language: String in ["fr", "en"]:
		_start(language)
		var garden: int = _build_garden()
		GameEvents.room_selected.emit(garden)
		await wait_seconds(Motion.SCREEN * 2.0)
		var panel: RoomPanel = _main.screens().find(RoomPanel)
		assert_eq(panel.resident_lines().size(), 2, language)
		var scroll: ScrollContainer = panel.find_children("*", "ScrollContainer", true, false)[0]
		var content: Control = scroll.get_child(0)
		assert_lte(content.size.y, scroll.size.y + SLACK, language)
		_main.screens().close_top()


func test_a_fight_shows_its_actions_and_whole_names_with_very_large_texts() -> void:
	for language: String in ["fr", "en"]:
		_start(language)
		var teams: Array = _main.store.teams.keys()
		assert_gt(teams.size(), 0)
		for team: int in teams:
			QuestScreen.open_for(_main, team)
			await wait_seconds(Motion.SCREEN * 2.0)
			var screen: QuestScreen = _main.screens().find(QuestScreen)
			var scroll: ScrollContainer = (
				screen.find_children("*", "ScrollContainer", true, false)[0]
			)
			var shown: Rect2 = scroll.get_global_rect()
			for member: int in _main.store.teams[team]["members"]:
				var button: Button = screen.fighter_card(member).button("medkit")
				var where: String = "%s, team %d" % [language, team]
				assert_true(shown.grow(SLACK).encloses(button.get_global_rect()), where)
			for card: FoeCard in screen.foe_cards():
				for node: Node in card.find_children("*", "Label", true, false):
					var label: Label = node
					var words: int = label.text.split(" ").size()
					assert_lte(label.get_line_count(), words, "%s: %s" % [language, label.text])
			_main.screens().close_top()
			await wait_seconds(Motion.SCREEN * 2.0)


func test_the_messages_stay_below_the_bubble_of_the_tutorial() -> void:
	for language: String in ["fr", "en"]:
		_start(language)
		_main.tutorial.start()
		for index: int in 4:
			_main.tutorial.skip()
		assert_eq(_main.tutorial.step(), "arrival")
		await wait_process_frames(3)
		for count: int in 3:
			_main.feed().push(tr("ui.notify.crate_received") % [tr("ui.crates.title"), count])
		await wait_process_frames(5)
		var bubble: Rect2 = _main.tutorial.bubble_rect()
		assert_gt(_main.feed().shown_count(), 0, language)
		for node: Node in _main.feed().get_children():
			var message: Control = node
			assert_false(bubble.intersects(message.get_global_rect()), language)
		_main.tutorial.stop()


## Builds a hydroponic garden with two residents.
func _build_garden() -> int:
	var cells: Dictionary = {"type": "test_adjust_stock", "resource": "base:cells"}
	cells["amount"] = 100000.0
	_main.send_command(cells)
	var options: Dictionary = _main.ask("room_build_options", {"def": "base:hydroponics"})
	var free: Dictionary = options["cells"][0]
	var build: Dictionary = {"type": "build_room", "def": "base:hydroponics"}
	build.merge({"floor": free["floor"], "column": free["column"]})
	assert_true(_main.send_command(build))
	_main._process(0.0)
	var garden: int = _room("base:hydroponics")
	var left: int = 2
	for resident: Dictionary in _main.store.residents.values():
		if left > 0 and resident.get("away") == null and resident.get("stage") != "child":
			var id: int = resident["id"]
			var move: Dictionary = {"type": "assign_resident", "resident": id, "room": garden}
			if _main.send_command(move):
				left -= 1
	_main._process(0.0)
	return garden


func _room(def: String) -> int:
	for room: Dictionary in _main.store.rooms.values():
		if room.get("def") == def:
			return room.get("id", -1)
	fail_test("no " + def)
	return -1


func _start(language: String) -> void:
	Options.set_value("language", language)
	TranslationServer.set_locale(language)
	Options.set_value("text_size", HUGE)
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
	_main.save_path = ""
	_main.set_process(false)
	_main._process(0.0)
	while _main.screens().count() > 0:
		_main.screens().close_top()


func _open(screen: String) -> void:
	var screens: ScreenManager = _main.screens()
	match screen:
		"room":
			GameEvents.room_selected.emit(_main.store.rooms.keys()[0])
		"upgrade":
			for id: int in _main.store.rooms.keys():
				if _main.ask("upgrade_preview", {"room": id}) != null:
					UpgradeDialog.new().show_upgrade(_main, screens, id)
					break
		"list":
			_main.open_resident_list()
		"sheet", "child", "confirm":
			var sheet: ResidentSheet = ResidentSheet.new()
			sheet.show_for(_main, screens, _resident(screen == "child"))
			if screen == "confirm":
				sheet.evict()
		"inventory":
			InventoryScreen.new().show_inventory(_main, screens)
		"appearance":
			var client: int = AppearanceDialog.clients(_main)[0]
			AppearanceDialog.new().show_for(_main, screens, client)
		"arrival":
			var arrival: ArrivalScreen = ArrivalScreen.new()
			arrival.setup(_main, screens)
			screens.open(arrival, false)
			arrival.add_arrival(_resident(false), "wanderer")
		"offline":
			_main.catch_up(3600000)
		"options":
			_main._open_options()
		"credits":
			_main._open_credits()
		"build":
			_main.build_menu().open()
		"quests":
			QuestMapScreen.open_for(_main)
		"dormitory":
			GameEvents.room_selected.emit(_room("base:dormitory"))


func _resident(child: bool) -> int:
	for resident: Dictionary in _main.store.residents.values():
		if resident.get("away") == null and (resident.get("stage", "") == "child") == child:
			return resident.get("id", -1)
	fail_test("no resident")
	return -1


## What is wrong with the texts and the boxes shown, one line each.
func _problems() -> PackedStringArray:
	var problems: PackedStringArray = []
	for parent: Node in [_main.get_node("Hud"), _main.screens()]:
		for node: Node in parent.find_children("*", "Control", true, false):
			var control: Control = node
			if control.is_visible_in_tree() and not control is ScrollBar:
				_check_box(control, problems)
				_check_text(control, problems)
	if _main.screens().count() == 0:
		_check_hud(problems)
	return problems


## A box is on the screen, or inside the width of its list (which scrolls downwards).
func _check_box(control: Control, problems: PackedStringArray) -> void:
	var rect: Rect2 = control.get_global_rect()
	var parent: Node = control.get_parent()
	while parent != null and not parent is ScrollContainer:
		parent = parent.get_parent()
	# A carousel is wider than the screen: its cards only have to fit its height.
	# The map scrolls both ways; test_quest_map.gd checks what is on it.
	if parent is MapView:
		return
	if parent is BuildCarousel:
		var shown: Rect2 = (parent as ScrollContainer).get_global_rect()
		if rect.position.y < shown.position.y - SLACK or rect.end.y > shown.end.y + SLACK:
			problems.append("taller than its carousel: %s %s" % [_name(control), rect])
	elif parent != null:
		var area: Rect2 = (parent as ScrollContainer).get_global_rect()
		if rect.position.x < area.position.x - SLACK or rect.end.x > area.end.x + SLACK:
			problems.append("wider than its list: %s %s" % [_name(control), rect])
	elif control is Label or control is BaseButton or control is PanelContainer:
		if not control.get_viewport_rect().grow(SLACK).encloses(rect):
			problems.append("outside the screen: %s %s" % [_name(control), rect])


func _check_text(control: Control, problems: PackedStringArray) -> void:
	if control is Label:
		var label: Label = control
		if label.get_visible_line_count() < label.get_line_count():
			problems.append("hidden lines: " + _name(control))
	if control is Tree:
		var tree: Tree = control
		_check_tree(tree, problems)


func _check_tree(tree: Tree, problems: PackedStringArray) -> void:
	var font: Font = tree.get_theme_font("font")
	var font_size: int = tree.get_theme_font_size("font_size")
	var rows: Array[TreeItem] = tree.get_root().get_children()
	# The list never scrolls sideways (R.39).
	var total: float = 0.0
	for column: int in tree.columns:
		total += tree.get_column_width(column)
	if total > tree.size.x:
		problems.append("the list is %d wide in %d" % [total, tree.size.x])
	for column: int in tree.columns:
		var texts: Array[String] = [tree.get_column_title(column)]
		for row: TreeItem in rows:
			texts.append(row.get_text(column))
		for text: String in texts:
			var needed: float = 0.0
			for line: String in text.split("\n"):
				var drawn: Vector2 = font.get_string_size(
					line, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size
				)
				needed = maxf(needed, drawn.x)
			if needed > tree.get_column_width(column):
				problems.append("column %d cuts %s" % [column, text])
				break


func _check_hud(problems: PackedStringArray) -> void:
	var parts: Array[Control] = []
	for path: String in ["ResourceBar", "GameTimeLabel", "ObjectivesButton", "Buttons"]:
		var part: Control = _main.get_node("Hud/" + path)
		parts.append(part)
	for index: int in parts.size():
		for other: int in range(index + 1, parts.size()):
			var shared: Rect2 = parts[index].get_global_rect().intersection(
				parts[other].get_global_rect()
			)
			if shared.size.x > SLACK and shared.size.y > SLACK:
				problems.append("%s covers %s" % [parts[index].name, parts[other].name])


func _name(control: Control) -> String:
	var text: String = ""
	if control is Label:
		text = (control as Label).text
	elif control is Button:
		text = (control as Button).text
	return "%s '%s'" % [control.get_class(), text]
