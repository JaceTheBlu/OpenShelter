extends GutTest
## The English pass (T1.55): every text of the interface is translated in both languages, and no
## room name or list screen is cut off.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const CSV: String = "res://localization/ui.csv"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	_main = MAIN_SCENE.instantiate()
	_main.save_path = ""
	add_child_autofree(_main)
	_main.set_process(false)


func test_every_key_has_an_english_and_a_french_text() -> void:
	var file: FileAccess = FileAccess.open(CSV, FileAccess.READ)
	file.get_csv_line()
	var keys: int = 0
	while not file.eof_reached():
		var line: PackedStringArray = file.get_csv_line()
		if line.size() < 2:
			continue
		assert_eq(line.size(), 3, line[0])
		assert_ne(line[1], "", line[0])
		assert_ne(line[2], "", line[0])
		keys += 1
	assert_gt(keys, 250)


func test_no_screen_of_the_interface_writes_a_text_without_translation() -> void:
	var literal: RegEx = RegEx.new()
	# A text set in code, or given to a factory, that is not a key of the interface.
	# The name of the game and line breaks are the same in every language.
	(
		literal
		. compile(
			'(\\.text = |UiStyle\\.(button|label)\\()"(?!ui\\.|error\\.|OpenShelter"|\\\\n|")[^"%]*[a-z]'
		)
	)
	for path: String in _scripts("res://ui") + _scripts("res://shelter"):
		var found: RegExMatch = literal.search(FileAccess.get_file_as_string(path))
		assert_null(found, "%s: %s" % [path, "" if found == null else found.get_string()])


func test_room_names_are_written_whole_in_both_languages() -> void:
	for language: String in ["en", "fr"]:
		TranslationServer.set_locale(language)
		for def: Dictionary in _main.content.room_defs():
			var view: RoomView = RoomView.new()
			add_child_autofree(view)
			var room: Dictionary = {"id": 1, "def": def.get("id"), "width": 3, "level": 3}
			view.show_room(room, _main.content, ShelterView.CELL)
			assert_true(view.is_name_whole(), "%s %s" % [language, view.title()])


func test_the_list_screens_stay_inside_the_screen() -> void:
	InventoryScreen.new().show_inventory(_main, _main.screens())
	var screen: InventoryScreen = _main.screens().find(InventoryScreen)
	await wait_process_frames(4)
	var panel: Control = screen.get_child(0)
	assert_lte(panel.size.y, screen.get_viewport_rect().size.y)
	assert_gte(panel.global_position.y, 0.0)


func _scripts(folder: String) -> PackedStringArray:
	var found: PackedStringArray = []
	for name: String in DirAccess.get_files_at(folder):
		if name.ends_with(".gd"):
			found.append(folder.path_join(name))
	for sub: String in DirAccess.get_directories_at(folder):
		found.append_array(_scripts(folder.path_join(sub)))
	return found
