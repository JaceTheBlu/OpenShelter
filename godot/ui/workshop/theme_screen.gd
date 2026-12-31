class_name ThemeScreen
extends ListScreen
## Choice of the theme of a room (docs/ROADMAP.md T3.12): the default look and each theme made
## for the room type, with a preview of the room at its level and width; only a theme owned can
## be applied (`set_room_theme`).

const PREVIEW_SIZE: Vector2 = Vector2(384, 128)

var _room: int = -1


## `true` if a theme is made for the room type `def_id`.
static func applies(content: Content, def_id: String) -> bool:
	for theme: Dictionary in content.equipment.themes():
		var rooms: Dictionary = theme.get("rooms", {})
		if rooms.has(def_id):
			return true
	return false


## Opens the themes of the room `room` of `game` in `screens`.
func show_themes(game: Main, screens: ScreenManager, room: int) -> void:
	_room = room
	_open(game, screens)


## Applies the theme `theme` (`""`: the default look).
func choose(theme: String) -> void:
	var value: Variant = null if theme.is_empty() else theme
	_game.send_command({"type": "set_room_theme", "room": _room, "theme": value})


func _refresh() -> void:
	var room: Dictionary = _game.store.rooms.get(_room, {})
	if room.is_empty():
		_close()
		return
	var def_id: String = room.get("def", "")
	var def: Dictionary = _game.content.room_def(def_id)
	_title.text = tr("ui.theme.title") % _game.content.display_name(def)
	var themed: Variant = room.get("theme")
	var current: String = themed if themed is String else ""
	var owned: Array = _game.store.header.get("themes_owned", [])
	ItemFormat.clear(_list)
	var plain: Label = ItemFormat.text_label(tr("ui.theme.default"))
	_add(room, "", plain, true, current)
	for theme: Dictionary in _game.content.equipment.themes():
		var rooms: Dictionary = theme.get("rooms", {})
		if rooms.has(def_id):
			var id: String = theme.get("id", "")
			var label: Label = ItemFormat.name_label(_game.content, theme)
			_add(room, id, label, owned.has(id), current)


func _add(room: Dictionary, theme: String, name: Label, owned: bool, current: String) -> void:
	var def_id: String = room.get("def", "")
	var level: int = room.get("level", 1)
	var modules: int = room.get("modules", 1)
	var preview: TextureRect = TextureRect.new()
	preview.texture = _game.content.room_texture(def_id, level, modules, theme)
	preview.custom_minimum_size = PREVIEW_SIZE
	preview.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	preview.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	var key: String = "ui.theme.use"
	if not owned:
		key = "ui.theme.locked"
	elif theme == current:
		key = "ui.theme.current"
	var use: Button = UiStyle.button(key, UiStyle.PRIMARY)
	use.disabled = not owned or theme == current
	use.pressed.connect(choose.bind(theme))
	preview.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_list.add_child(ItemFormat.card(null, [name, preview], [use]))


func _concerns(changes: Dictionary) -> bool:
	for entry: Dictionary in changes.get("rooms", []):
		if entry.get("id", -1) == _room:
			return true
	var removed: Array = changes.get("removed_rooms", [])
	return removed.has(_room)
