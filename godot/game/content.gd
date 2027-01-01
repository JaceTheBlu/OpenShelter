class_name Content
extends RefCounted
## Loaded content for the display: definitions (`SimulationBridge.get_definitions()`) indexed by
## identifier, textures of the packs and translations of their texts.
##
## The assets are read from the packs directory on the disk (outside `res://`), relative to the
## directory of their pack (`dir` of the definitions). A missing asset gives `null`: the views
## draw a plain placeholder instead. Contains no game rule.

const THEME_ICONS: String = "res://icons/themes"

var definitions: Dictionary = {}
var rules: Dictionary = {}
## Items, recipes and room themes (phase 3).
var equipment: ItemDefs
## Enemies, places and quests (phase 4).
var outside: OutsideDefs

var _packs_dir: String = ""
var _pack_dirs: Dictionary = {}
## Definitions by identifier, for `rooms`, `resources`, `aptitudes`, `incidents`, `rarities`,
## `items`, `recipes` and `themes` (read through `equipment`), `enemies`, `locations` and
## `quests` (read through `outside`).
var _indexes: Dictionary = {}
var _textures: Dictionary = {}
var _translations: Array[Translation] = []


## Indexes `defs` (from `get_definitions()`); `packs_dir` is a file system path.
func _init(defs: Dictionary, packs_dir: String) -> void:
	definitions = defs
	rules = defs.get("rules", {})
	_packs_dir = packs_dir
	for pack: Dictionary in defs.get("packs", []):
		_pack_dirs[pack.get("id", "")] = pack.get("dir", "")
	var kinds: Array[String] = ["rooms", "resources", "aptitudes", "incidents", "rarities"]
	kinds.append_array(["items", "recipes", "themes", "enemies", "locations", "quests"])
	kinds.append_array(["robots", "crates", "objectives", "modes", "seasons", "legends"])
	for kind: String in kinds:
		var index: Dictionary = {}
		for entry: Dictionary in defs.get(kind, []):
			index[entry.get("id", "")] = entry
		_indexes[kind] = index
	equipment = ItemDefs.new(defs, _indexes)
	outside = OutsideDefs.new(defs, _indexes)


## Definition of room type `id` (`{}` if unknown).
func room_def(id: String) -> Dictionary:
	var index: Dictionary = _indexes.get("rooms", {})
	return index.get(id, {})


## Room types, in identifier order.
func room_defs() -> Array:
	return definitions.get("rooms", [])


## `true` if room type `id` is a radio (it calls new residents; it is never collected).
func is_radio(id: String) -> bool:
	return room_def(id).get("recruitment") is Dictionary


## Definition of resource `id` (`{}` if unknown).
func resource_def(id: String) -> Dictionary:
	var index: Dictionary = _indexes.get("resources", {})
	return index.get(id, {})


## Resources, in identifier order.
func resource_defs() -> Array:
	return definitions.get("resources", [])


## Aptitudes, in identifier order.
func aptitude_defs() -> Array:
	return definitions.get("aptitudes", [])


## Definition of aptitude `id` (`{}` if unknown).
func aptitude_def(id: String) -> Dictionary:
	var index: Dictionary = _indexes.get("aptitudes", {})
	return index.get(id, {})


## Translated abbreviation of aptitude `id` (its `short_key`), or `""` if unknown.
func aptitude_short(id: String) -> String:
	var key: String = aptitude_def(id).get("short_key", "")
	return "" if key.is_empty() else TranslationServer.translate(key)


## Main aptitude of room type `id` (`""` if it has none).
func room_aptitude(id: String) -> String:
	var aptitude: Variant = room_def(id).get("aptitude")
	if not aptitude is String:
		return ""
	var text: String = aptitude
	return text


## Definition of rarity `id` (`{}` if unknown).
func rarity_def(id: String) -> Dictionary:
	var index: Dictionary = _indexes.get("rarities", {})
	return index.get(id, {})


## Colour of the names of the residents of rarity `id` (its `color`).
func rarity_color(id: String) -> Color:
	var color: String = rarity_def(id).get("color", "")
	return Color.from_string(color, UiStyle.TEXT)


## Definition `id` of `kind` (`"incidents"`, `"robots"`, `"crates"`, `"objectives"`,
## `"seasons"`); `{}` if
## unknown.
func def_of(kind: String, id: String) -> Dictionary:
	var index: Dictionary = _indexes.get(kind, {})
	return index.get(id, {})


## Translated name of a definition (its `name_key`), or its identifier without a key.
func display_name(def: Dictionary) -> String:
	var key: String = def.get("name_key", "")
	if key.is_empty():
		return def.get("id", "")
	return TranslationServer.translate(key)


## Sprite of room type `id` at `level` (1 to 3) and `modules` (1 to 3), in the look of the theme
## `theme` (`""`: its own); `null` if missing.
func room_texture(id: String, level: int, modules: int, theme: String = "") -> Texture2D:
	var def: Dictionary = room_def(id)
	var by_level: Array = def.get("sprites", [])
	var pack: String = def.get("pack", "")
	var themed: Dictionary = equipment.theme(theme)
	var rooms: Dictionary = themed.get("rooms", {})
	if rooms.has(id):
		by_level = rooms[id]
		pack = themed.get("pack", "")
	if level < 1 or level > by_level.size():
		return null
	var by_width: Array = by_level[level - 1]
	if by_width.is_empty():
		return null
	var path: String = by_width[clampi(modules, 1, by_width.size()) - 1]
	var result: Texture2D = texture(pack, path)
	# A missing sprite of a theme falls back to the one of the room.
	if result == null and not theme.is_empty():
		return room_texture(id, level, modules)
	return result


## Icon of a definition (its `icon` path in its pack, or the one of a theme); `null` if missing.
func icon(def: Dictionary) -> Texture2D:
	if def.has("rooms"):
		return _theme_icon(def)
	var pack: String = def.get("pack", "")
	var path: String = def.get("icon", "")
	return texture(pack, path)


## Icon of the room theme `def`: the one of the interface (`res://icons/themes/`, drawn by
## `tools/art.py`, a theme having no icon in the format of the packs), else the middle of the
## first room it dresses; `null` if neither can be read.
func _theme_icon(def: Dictionary) -> Texture2D:
	var id: String = def.get("id", "")
	var path: String = "%s/%s.png" % [THEME_ICONS, id.replace(":", "/")]
	if ResourceLoader.exists(path):
		var drawn: Texture2D = load(path)
		return drawn
	var rooms: Dictionary = def.get("rooms", {})
	var names: Array = rooms.keys()
	names.sort()
	if names.is_empty():
		return null
	var room: String = names[0]
	var sprite: Texture2D = room_texture(room, 1, 1, id)
	if sprite == null:
		return null
	var side: float = minf(sprite.get_width(), sprite.get_height())
	var middle: AtlasTexture = AtlasTexture.new()
	middle.atlas = sprite
	middle.region = Rect2((sprite.get_size() - Vector2(side, side)) / 2.0, Vector2(side, side))
	return middle


## Asset path `field` of `def` (`""` if absent or `null`).
static func asset_path(def: Dictionary, field: String) -> String:
	var value: Variant = def.get(field)
	return value if value is String else ""


## Sound at `path` (`.ogg` or `.wav`), relative to the directory of pack `pack`; `null` if it
## is missing or cannot be read. No pack has sounds yet (docs/QUESTIONS.md Q-006, point 6).
func sound(pack: String, path: String) -> AudioStream:
	if path.is_empty():
		return null
	var pack_dir: String = _pack_dirs.get(pack, pack)
	var full: String = _packs_dir.path_join(pack_dir).path_join(path)
	if not FileAccess.file_exists(full):
		return null
	match path.get_extension().to_lower():
		"ogg":
			return AudioStreamOggVorbis.load_from_file(full)
		"wav":
			return AudioStreamWAV.load_from_file(full)
	return null


## Texture at `path`, relative to the directory of pack `pack`; `null` if it cannot be read.
func texture(pack: String, path: String) -> Texture2D:
	if path.is_empty():
		return null
	var pack_dir: String = _pack_dirs.get(pack, pack)
	var full: String = _packs_dir.path_join(pack_dir).path_join(path)
	if _textures.has(full):
		return _textures[full]
	var image: Image = Image.load_from_file(full) if FileAccess.file_exists(full) else null
	var result: Texture2D = ImageTexture.create_from_image(image) if image != null else null
	_textures[full] = result
	return result


## Adds the texts of the packs to the `TranslationServer`: `texts` maps each language to the
## `{key: text}` dictionary of the `texts` query.
func install_translations(texts: Dictionary) -> void:
	remove_translations()
	for language: String in texts:
		var translation: Translation = Translation.new()
		translation.locale = language
		var entries: Dictionary = texts[language]
		for key: String in entries:
			var text: String = entries[key]
			translation.add_message(key, text)
		TranslationServer.add_translation(translation)
		_translations.append(translation)


## Removes the translations added by `install_translations`.
func remove_translations() -> void:
	for translation: Translation in _translations:
		TranslationServer.remove_translation(translation)
	_translations.clear()
