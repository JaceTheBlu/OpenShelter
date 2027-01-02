class_name UpgradeDialog
extends CenterContainer
## Preview of the next level of a room before it is paid (docs/ROADMAP.md R.44): the room drawn
## now and after, its figures "now → after" with the gains highlighted, the price. Every value
## comes from the query `upgrade_preview` of the core, read again while the dialog is open; the
## upgrade is only asked with `confirmed`.

## The player confirmed the upgrade.
signal confirmed

const WIDTH: float = 780.0
## Height of the pictures of the room, and the width both share at most.
const ART_HEIGHT: float = 96.0
const ART_WIDTH: float = 640.0
## Free height kept above and below the dialog.
const EDGE: float = 16.0
## Room for the scroll bar beside the figures.
const BAR_GAP: int = 16
## Time between two readings of the preview, in seconds.
const PERIOD: float = 0.5

var _game: Main
var _screens: ScreenManager
var _room_id: int = -1
var _shown: Dictionary = {}
var _since: float = 0.0
var _title: Label = UiStyle.label("", UiStyle.TITLE)
var _scroll: TouchScroll = TouchScroll.new()
var _content: VBoxContainer = VBoxContainer.new()
var _panel: PanelContainer = UiStyle.panel()
var _art: HBoxContainer = HBoxContainer.new()
var _rows: GridContainer = GridContainer.new()
var _merge: Label = UiStyle.label("ui.upgrade.merges", UiStyle.MUTED)
var _reason: Label = UiStyle.label("")
var _confirm: Button = UiStyle.button("", UiStyle.PRIMARY)
var _cancel: Button = UiStyle.button("ui.common.cancel")


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	column.custom_minimum_size.x = WIDTH
	for label: Label in [_title, _merge, _reason]:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	for label: Label in [_title, _reason]:
		label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_reason.add_theme_color_override("font_color", UiStyle.ALERT)
	column.add_child(_title)
	_art.alignment = BoxContainer.ALIGNMENT_CENTER
	_art.add_theme_constant_override("separation", 16)
	_rows.columns = 4
	_rows.add_theme_constant_override("h_separation", 16)
	_rows.add_theme_constant_override("v_separation", 6)
	_content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_content.add_theme_constant_override("separation", 12)
	for node: Control in [_art, _merge, _rows]:
		_content.add_child(node)
	_content.minimum_size_changed.connect(_fit_height)
	var margin: MarginContainer = MarginContainer.new()
	margin.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	margin.add_theme_constant_override("margin_right", BAR_GAP)
	margin.add_child(_content)
	_scroll.add_child(margin)
	column.add_child(_scroll)
	column.add_child(_reason)
	var buttons: HBoxContainer = HBoxContainer.new()
	buttons.alignment = BoxContainer.ALIGNMENT_END
	buttons.add_theme_constant_override("separation", 12)
	_cancel.pressed.connect(_close)
	buttons.add_child(_cancel)
	_confirm.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_confirm.pressed.connect(_on_confirm_pressed)
	buttons.add_child(_confirm)
	column.add_child(buttons)
	_panel.add_child(column)
	add_child(_panel)


## Opens the preview of room `room_id` of `game` in `screens`; `false` (and nothing opened) for
## a room that has no next level.
func show_upgrade(game: Main, screens: ScreenManager, room_id: int) -> bool:
	_game = game
	_screens = screens
	_room_id = room_id
	var preview: Variant = game.ask("upgrade_preview", {"room": room_id})
	if not preview is Dictionary:
		return false
	var found: Dictionary = preview
	_show(found)
	screens.open(self)
	return true


## Figures shown, one line each: name, now, after (for the tests).
func rows() -> Array[String]:
	var lines: Array[String] = []
	var cells: Array[Node] = _rows.get_children()
	for at: int in range(0, cells.size(), _rows.columns):
		var parts: PackedStringArray = []
		for offset: int in [0, 1, 3]:
			parts.append((cells[at + offset] as Label).text)
		lines.append(" | ".join(parts))
	return lines


## Why the upgrade is refused, `""` if it is allowed (for the tests).
func reason() -> String:
	return _reason.text if _reason.visible else ""


## Confirm button (for the tests).
func confirm_button() -> Button:
	return _confirm


## Presses the confirm button (for the tests).
func press_confirm() -> void:
	_confirm.pressed.emit()


## Presses the cancel button (for the tests).
func press_cancel() -> void:
	_cancel.pressed.emit()


func _process(delta: float) -> void:
	_since += delta
	if _since < PERIOD or _game == null:
		return
	_since = 0.0
	var preview: Variant = _game.ask("upgrade_preview", {"room": _room_id})
	if not preview is Dictionary:
		_close()
	elif preview != _shown:
		var found: Dictionary = preview
		_show(found)


func _show(preview: Dictionary) -> void:
	_shown = preview
	var detail: Dictionary = _game.room_detail(_room_id)
	var def_id: String = detail.get("def", "")
	var def: Dictionary = _game.content.room_def(def_id)
	var level: int = preview.get("level", 1)
	var next_level: int = preview.get("next_level", 1)
	var type_name: String = _game.content.display_name(def)
	_title.text = tr("ui.upgrade.title") % [type_name, level, next_level]
	_show_art(def_id, detail, preview)
	var modules: int = preview.get("modules", 1)
	var next_modules: int = preview.get("next_modules", 1)
	_merge.visible = next_modules > modules
	_clear(_rows)
	for stat: Dictionary in preview.get("stats", []):
		_add_row(stat)
	var error: Variant = preview.get("error")
	_reason.visible = error != null
	_reason.text = "" if error == null else tr("error.%s" % error)
	var cost: float = preview.get("cost", 0.0)
	_confirm.text = tr("ui.upgrade.confirm") % NumberFormat.integer(floori(cost))
	_confirm.disabled = error != null
	_fit_height.call_deferred()


## The room as the shelter draws it, now and at its next level.
func _show_art(def_id: String, detail: Dictionary, preview: Dictionary) -> void:
	_clear(_art)
	var themed: Variant = detail.get("theme")
	var theme: String = themed if themed is String else ""
	var textures: Array[Texture2D] = []
	var aspects: float = 0.0
	for keys: Array in [["level", "modules"], ["next_level", "next_modules"]]:
		var level: int = preview.get(keys[0], 1)
		var modules: int = preview.get(keys[1], 1)
		var texture: Texture2D = _game.content.room_texture(def_id, level, modules, theme)
		textures.append(texture)
		if texture != null:
			aspects += texture.get_size().aspect()
	var height: float = ART_HEIGHT if aspects == 0.0 else minf(ART_HEIGHT, ART_WIDTH / aspects)
	var level_now: int = preview.get("level", 1)
	var level_next: int = preview.get("next_level", 1)
	_art.add_child(_picture(textures[0], height, tr("ui.upgrade.now") % level_now))
	var arrow: Label = UiStyle.label("→", UiStyle.TITLE)
	arrow.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_art.add_child(arrow)
	_art.add_child(_picture(textures[1], height, tr("ui.upgrade.after") % level_next))


func _picture(texture: Texture2D, height: float, caption: String) -> VBoxContainer:
	var column: VBoxContainer = VBoxContainer.new()
	var picture: TextureRect = TextureRect.new()
	picture.texture = texture
	picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	var aspect: float = 1.5 if texture == null else texture.get_size().aspect()
	picture.custom_minimum_size = Vector2(height * aspect, height)
	picture.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_child(picture)
	var label: Label = _cell(caption, UiStyle.TEXT_MUTED)
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	column.add_child(label)
	return column


func _add_row(stat: Dictionary) -> void:
	var change: String = stat.get("change", "same")
	var color: Color = UiStyle.TEXT_MUTED
	if change == "better":
		color = UiStyle.GOOD
	elif change == "worse":
		color = UiStyle.ALERT
	var name_cell: Label = _cell(_stat_name(stat), UiStyle.TEXT)
	name_cell.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	name_cell.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rows.add_child(name_cell)
	var now: Label = _cell(_value(stat, stat.get("now")), UiStyle.TEXT)
	now.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_rows.add_child(now)
	_rows.add_child(_cell("→", UiStyle.TEXT_MUTED))
	var after: String = _value(stat, stat.get("next"))
	var gain: String = _difference(stat)
	if not gain.is_empty():
		after = "%s (%s)" % [after, gain]
	_rows.add_child(_cell(after, color))


func _stat_name(stat: Dictionary) -> String:
	var kind: String = stat.get("stat", "")
	var text: String = tr("ui.upgrade.stat_%s" % kind)
	var resource: Variant = stat.get("resource")
	if resource is String:
		var id: String = resource
		text = text % _game.content.display_name(_game.content.resource_def(id))
	return text


## A value of the preview written for its figure.
func _value(stat: Dictionary, value: Variant) -> String:
	match str(stat.get("stat", "")):
		"cycle", "training_time":
			var duration: int = value
			return TimeFormat.duration(duration)
		"craft_rarity":
			if not value is String:
				return "—"
			var id: String = value
			return _game.content.display_name(_game.content.rarity_def(id))
	var amount: float = value
	return NumberFormat.integer(floori(amount))


## The signed difference of a figure that changes (`""` for a rarity or no change).
func _difference(stat: Dictionary) -> String:
	var now: Variant = stat.get("now")
	var next: Variant = stat.get("next")
	if stat.get("change") == "same" or now is String or next is String:
		return ""
	var before: float = now
	var after: float = next
	var sign_text: String = "+" if after > before else "−"
	var gap: float = absf(after - before)
	if str(stat.get("stat", "")) in ["cycle", "training_time"]:
		# "−9 s" rather than "−0 min 09 s".
		var seconds: int = ceili(gap / 1000.0)
		return sign_text + ("%d s" % seconds if seconds < 60 else TimeFormat.duration(int(gap)))
	return sign_text + NumberFormat.integer(floori(gap))


static func _cell(text: String, color: Color) -> Label:
	var label: Label = UiStyle.label(text)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.add_theme_color_override("font_color", color)
	return label


static func _clear(container: Container) -> void:
	for child: Node in container.get_children():
		container.remove_child(child)
		child.queue_free()


## The scrolled part takes the height of its content, as far as the screen allows.
func _fit_height() -> void:
	if not is_inside_tree():
		return
	var chrome: float = _panel.get_combined_minimum_size().y - _scroll.get_combined_minimum_size().y
	var room: float = get_viewport_rect().size.y - chrome - 2.0 * EDGE
	_scroll.custom_minimum_size.y = minf(_content.get_combined_minimum_size().y, room)


func _on_confirm_pressed() -> void:
	if _confirm.disabled:
		return
	confirmed.emit()
	_close()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
