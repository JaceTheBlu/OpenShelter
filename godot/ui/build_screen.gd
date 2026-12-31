class_name BuildScreen
extends PanelContainer
## Build screen (docs/ROADMAP.md T1.33): a drawer on the left of the screen, opened by the "Build"
## button, with the room types the player can build, grouped by category, each with its sprite,
## cost, aptitude and unlocking, and the elevator. Choosing an available entry emits `chosen`
## (`BuildMenu` then shows its valid places).
##
## Cost, unlocking and means come from the bridge (`room_build_options`,
## `elevator_build_options`), read when the screen opens and when rooms change.

## The player chose the type `id` (`"elevator"` for an elevator).
signal chosen(id: String)

const WIDTH: float = 480.0
const ELEVATOR: String = "elevator"
## Order of the categories of the format (docs/DATA_FORMAT.md); others follow.
const CATEGORY_ORDER: Array[String] = [
	"production", "housing", "storage", "training", "crafting", "special"
]

var _game: Main
var _screens: ScreenManager
var _entries: VBoxContainer = VBoxContainer.new()
## Per entry identifier, its button.
var _buttons: Dictionary = {}


func _init() -> void:
	add_theme_stylebox_override("panel", UiStyle.panel_style())
	set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE)
	offset_left = 8
	offset_top = 8
	offset_bottom = -8
	offset_right = 8 + WIDTH
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	var header: HBoxContainer = HBoxContainer.new()
	var title: Label = UiStyle.label("ui.build.title", UiStyle.TITLE_SIZE)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	var close: Button = UiStyle.button("ui.common.close")
	close.pressed.connect(_close)
	header.add_child(close)
	column.add_child(header)
	var scroll: ScrollContainer = ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_entries.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_entries.add_theme_constant_override("separation", 8)
	scroll.add_child(_entries)
	column.add_child(scroll)
	add_child(column)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)


## Fills the screen with the types of `game` and opens it in `screens`.
func show_for(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens
	var by_category: Dictionary = {}
	for def: Dictionary in game.content.room_defs():
		if def.get("buildable", false):
			var category: String = def.get("category", "special")
			if not by_category.has(category):
				by_category[category] = []
			var ids: Array = by_category[category]
			ids.append(def.get("id", ""))
	var categories: Array[String] = CATEGORY_ORDER.duplicate()
	for category: String in by_category:
		if not categories.has(category):
			categories.append(category)
	for category: String in categories:
		if by_category.has(category):
			var ids: Array = by_category[category]
			_add_section("ui.build.category.%s" % category, ids)
	_add_section("ui.build.category.circulation", [ELEVATOR])
	refresh()
	screens.open(self)


## Reads the options of every entry again.
func refresh() -> void:
	for id: String in _buttons:
		var button: Button = _buttons[id]
		var options: Variant = options(_game, id)
		if not options is Dictionary:
			button.hide()
			continue
		var details: Dictionary = options
		var unlocked: bool = details.get("unlocked", false)
		var affordable: bool = details.get("affordable", false)
		var cost: float = details.get("cost", 0.0)
		var lines: PackedStringArray = [
			tr("ui.build.entry") % [entry_name(_game, id), floori(cost)]
		]
		var aptitude: String = "" if id == ELEVATOR else _game.content.room_aptitude(id)
		if not aptitude.is_empty():
			lines.append(tr("ui.build.aptitude") % _game.content.aptitude_short(aptitude))
		if not unlocked:
			var population: int = _game.content.room_def(id).get("unlock_population", 0)
			lines.append(tr("ui.build.locked") % population)
		elif not affordable:
			lines.append(tr("ui.build.too_expensive"))
		button.text = "\n".join(lines)
		button.disabled = not (unlocked and affordable)


## `true` if the entry `id` can be chosen (for the tests).
func is_entry_enabled(id: String) -> bool:
	var button: Button = _buttons.get(id)
	return button != null and button.visible and not button.disabled


## Text of the entry `id` (for the tests).
func entry_text(id: String) -> String:
	var button: Button = _buttons.get(id)
	return button.text if button != null else ""


## Presses the entry `id` (for the tests).
func press(id: String) -> void:
	var button: Button = _buttons.get(id)
	if button != null and not button.disabled:
		button.pressed.emit()


## Build options of `id` (`room_build_options` or `elevator_build_options`), `null` if unknown.
static func options(game: Main, id: String) -> Variant:
	if id == ELEVATOR:
		return game.ask("elevator_build_options")
	return game.ask("room_build_options", {"def": id})


## Translated name of the entry `id`.
static func entry_name(game: Main, id: String) -> String:
	if id == ELEVATOR:
		return TranslationServer.translate("ui.build.elevator")
	return game.content.display_name(game.content.room_def(id))


func _add_section(title_key: String, ids: Array) -> void:
	var title: Label = UiStyle.label(title_key)
	title.add_theme_color_override("font_color", UiStyle.TEXT_MUTED)
	_entries.add_child(title)
	for id: String in ids:
		_add_entry(id)


func _add_entry(id: String) -> void:
	var button: Button = UiStyle.button("")
	button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.custom_minimum_size.y = 72
	button.pressed.connect(_on_entry_pressed.bind(id))
	if id != ELEVATOR:
		button.icon = _game.content.room_texture(id, 1, 1)
		button.expand_icon = false
		button.add_theme_constant_override("icon_max_width", 72)
	_entries.add_child(button)
	_buttons[id] = button


func _on_entry_pressed(id: String) -> void:
	chosen.emit.call_deferred(id)


func _on_changes_received(changes: Dictionary) -> void:
	if _game == null:
		return
	var rooms: Array = changes.get("rooms", [])
	var removed: Array = changes.get("removed_rooms", [])
	if not rooms.is_empty() or not removed.is_empty():
		refresh()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
