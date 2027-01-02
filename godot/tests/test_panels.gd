extends GutTest
## The panels after their review (docs/ROADMAP.md R.63), on the reference shelter: large pictures
## in the preview of an upgrade, and messages above the screens that cover none of their buttons.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const SAVE: String = "res://../crates/core/benches/fixtures/reference_save.json"
const SAVE_PATH: String = "user://test_panels.json"
const MIN_ART: float = 170.0

var _main: Main
var _view: Vector2i


func before_all() -> void:
	_view = get_tree().root.content_scale_size


func before_each() -> void:
	TranslationServer.set_locale("fr")
	get_tree().root.content_scale_size = Vector2i(1280, 720)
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


func after_all() -> void:
	get_tree().root.content_scale_size = _view
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_the_upgrade_preview_draws_the_rooms_large() -> void:
	var dialog: UpgradeDialog = UpgradeDialog.new()
	for id: int in _main.store.rooms.keys():
		if _main.ask("upgrade_preview", {"room": id}) != null:
			assert_true(dialog.show_upgrade(_main, _main.screens(), id))
			break
	await wait_seconds(Motion.SCREEN * 2.0)
	var pictures: int = 0
	for node: Node in dialog.find_children("*", "TextureRect", true, false):
		var picture: TextureRect = node
		# The scroll container has pictures of its own, without a texture.
		if picture.texture != null:
			pictures += 1
			assert_gte(picture.size.y, MIN_ART)
	assert_eq(pictures, 2)
	var view: Rect2 = dialog.get_viewport_rect()
	assert_true(view.encloses(dialog.confirm_button().get_global_rect()))


func test_messages_cover_no_button_of_the_open_screen() -> void:
	for name: String in ["room", "inventory", "list", "confirm"]:
		_open(name)
		await wait_seconds(Motion.SCREEN * 2.0)
		var feed: NotificationFeed = _main.feed()
		feed.push(tr("ui.notify.door_destroyed"), true)
		feed.push(tr("ui.notify.visitor_left"))
		await wait_seconds(NotificationFeed.SLIDE_TIME * 3.0)
		var shown: int = 0
		for node: Node in feed.get_children():
			var message: Control = node
			if not message.visible:
				continue
			shown += 1
			for other: Node in _main.screens().top().find_children("*", "BaseButton", true, false):
				var button: Control = other
				if button.is_visible_in_tree() and not _in_a_list(button):
					assert_false(
						button.get_global_rect().intersects(message.get_global_rect()),
						"%s: %s" % [name, message.get_global_rect()]
					)
		assert_gt(shown, 0, name)
		_main.screens().close_top()
		for node: Node in feed.get_children():
			node.free()


func _open(name: String) -> void:
	match name:
		"room":
			GameEvents.room_selected.emit(_main.store.rooms.keys()[0])
		"inventory":
			InventoryScreen.new().show_inventory(_main, _main.screens())
		"list":
			_main.open_resident_list()
		"confirm":
			ConfirmDialog.new().ask(_main.screens(), tr("ui.title.new_confirm"))


func _in_a_list(node: Node) -> bool:
	var parent: Node = node.get_parent()
	while parent != null:
		if parent is ScrollContainer:
			return true
		parent = parent.get_parent()
	return false
