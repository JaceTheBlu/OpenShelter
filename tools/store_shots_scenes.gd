extends Node
## Scenes of `store_shots.gd`.

const SIZE: Vector2i = Vector2i(1280, 720)
## The feature graphic is drawn larger, then reduced to 1024 x 500.
const FEATURE: Vector2i = Vector2i(1380, 674)
const REFERENCE: String = "res://../crates/core/benches/fixtures/reference_save.json"
const SAVE: String = "user://store_shots/save.json"
const DAY_MS: int = 720000

var _store_dir: String
var _main: Main
var _locale: String


func _ready() -> void:
	_store_dir = ProjectSettings.globalize_path("res://").path_join("../store")
	var options: Node = get_tree().root.get_node("Options")
	options.set("path", "user://store_shots/options.cfg")
	options.call("reset")
	options.call("set_value", "tutorial_done", true)
	for locale: String in ["fr", "en"]:
		_locale = locale
		options.call("set_value", "language", locale)
		DirAccess.make_dir_recursive_absolute("%s/screenshots/%s" % [_store_dir, locale])
		await _title()
		await _game()
	get_tree().quit()


func _title() -> void:
	var main: Main = _new_main(true)
	await _wait(1.5)
	await _shot("1_title")
	await _feature(main)
	await _remove(main)


func _feature(main: Main) -> void:
	var view: SubViewport = SubViewport.new()
	view.size = FEATURE
	view.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	get_tree().root.add_child(view)
	var picture: TitleBackdrop = TitleBackdrop.new()
	view.add_child(picture)
	picture.show_rooms(main.content)
	picture.time = 6.0
	picture.set_process(false)
	var mark: TextureRect = TextureRect.new()
	mark.texture = TitleScreen.WORDMARK
	mark.position = Vector2(48, 44)
	view.add_child(mark)
	var line: Label = UiStyle.label("ui.title.tagline", UiStyle.TITLE)
	line.position = Vector2(54, 168)
	line.add_theme_color_override("font_color", UiStyle.TEXT)
	line.add_theme_color_override("font_outline_color", UiStyle.DARK_TEXT)
	line.add_theme_constant_override("outline_size", 8)
	view.add_child(line)
	await _wait(0.5)
	var image: Image = view.get_texture().get_image()
	image.convert(Image.FORMAT_RGB8)
	image.resize(1024, 500, Image.INTERPOLATE_LANCZOS)
	image.save_png("%s/feature_graphic_%s.png" % [_store_dir, _locale])
	view.queue_free()


func _game() -> void:
	_write_save()
	var main: Main = _new_main(false)
	await _wait(0.5)
	main.set_process(false)
	_close_all()
	# The messages of the load are not part of the pictures.
	main.feed().visible = false
	await _time(0.08)
	# The deep floors hold the widest choice of rooms.
	_look(Vector2(200, 20 * 128 - 80), 1.15)
	await _shot("2_shelter")
	_look(Vector2(-150, -190), 0.82)
	await _time(0.58)
	await _shot("6_night")
	await _time(0.08)
	await _build_carousel()
	await _upgrade()
	await _map()
	await _incident()
	await _fight()
	await _remove(main)


func _build_carousel() -> void:
	_look(Vector2(-150, -190), 0.82)
	_main.build_menu().open()
	await _shot("3_build")
	_close_all()
	_main.build_menu().cancel()


func _upgrade() -> void:
	for room: Dictionary in _main.store.rooms.values():
		var def_id: String = room.get("def", "")
		var level: int = room.get("level", 0)
		if def_id == "base:generator" and level < 3:
			var dialog: UpgradeDialog = UpgradeDialog.new()
			var id: int = room.get("id", 0)
			if dialog.show_upgrade(_main, _main.screens(), id):
				await _shot("4_upgrade")
				_close_all()
				return
	printerr("no room to upgrade")


func _map() -> void:
	QuestMapScreen.open_for(_main)
	await _shot("5_map")
	_close_all()


func _incident() -> void:
	var ids: Array = _main.store.incidents.keys()
	if ids.is_empty():
		printerr("no incident")
		return
	var id: int = ids[0]
	for other: int in ids:
		var incident: Dictionary = _main.store.incidents[other]
		var def_id: String = incident.get("def", "")
		if def_id == "base:fire":
			id = other
	var view: RoomView = _main.shelter().room_view(id)
	if view == null:
		return
	var centre: Vector2 = _main.shelter().to_global(view.position) + view.size / 2.0
	_look(centre - Vector2(SIZE) / 2.0 / 2.0, 2.0)
	# A moment of the fight, so that flames, sparks and blows are on screen.
	for step: int in 20:
		_main._process(0.05)
		await get_tree().process_frame
	await _shot("7_incident")


func _fight() -> void:
	for id: int in _main.store.teams:
		var team: Dictionary = _main.store.teams[id]
		if not team.get("combat") is Dictionary:
			continue
		QuestScreen.open_for(_main, id)
		await _shot("8_fight")
		_close_all()
		return
	printerr("no fight")


func _new_main(title: bool) -> Main:
	var scene: PackedScene = load("res://main.tscn")
	_main = scene.instantiate()
	_main.show_title = title
	_main.save_path = SAVE
	_main.game_seed = 1987
	get_tree().root.add_child(_main)
	return _main


func _remove(main: Main) -> void:
	# Nothing is saved on the way out.
	main.save_path = ""
	main.queue_free()
	await _wait(0.3)


func _write_save() -> void:
	DirAccess.make_dir_recursive_absolute(SAVE.get_base_dir())
	var path: String = ProjectSettings.globalize_path("res://").path_join(
		REFERENCE.trim_prefix("res://")
	)
	var envelope: Dictionary = {
		"envelope": Main.SAVE_ENVELOPE,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(path)
	}
	var file: FileAccess = FileAccess.open(SAVE, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()


## Shows the shelter at `part` of a day of the display clock, counted from the start of one.
func _time(part: float) -> void:
	var header: Dictionary = _main.store.header
	var now: int = header.get("time_ms", 0)
	header["time_ms"] = now - now % DAY_MS + int(part * DAY_MS)
	var nothing: Dictionary = {}
	_main.shelter()._on_changes_received(nothing)
	GameEvents.changes_received.emit(nothing)
	await _wait(0.3)


func _look(top_left: Vector2, zoom: float) -> void:
	var camera: ShelterCamera = _main.camera()
	camera.zoom = Vector2(zoom, zoom)
	camera.position = top_left + Vector2(SIZE) / 2.0 / zoom


func _close_all() -> void:
	while _main.screens().count() > 0:
		_main.screens().close_top()


func _wait(seconds: float) -> void:
	await get_tree().create_timer(seconds).timeout


func _shot(name: String) -> void:
	await _wait(1.2)
	await RenderingServer.frame_post_draw
	var image: Image = get_viewport().get_texture().get_image()
	image.convert(Image.FORMAT_RGB8)
	image.save_png("%s/screenshots/%s/%s.png" % [_store_dir, _locale, name])
	printerr("shot ", _locale, " ", name)
