class_name CreditsScreen
extends PanelContainer
## Credits (docs/ROADMAP.md T1.45): the translated equivalent of `CREDITS.md` (which is not part
## of an exported game), then the third-party notices (R.11): `NOTICES`, written by
## `tools/make_notices.py`, and what the Godot engine says about itself. These are long: they
## are added a few blocks per frame, so that opening the screen stays short.

## Per section, the keys `ui.credits.<section>` (title) and `ui.credits.<section>.text`.
const SECTIONS: Array[String] = ["game", "license", "art", "audio", "engine", "bridge", "font"]
const NOTICES: String = "res://legal/notices.txt"
## Lines of a block of notices, and blocks added per frame (2 would make the worst frame
## 22 ms instead of 16).
const BLOCK_LINES: int = 24
const BLOCKS_PER_FRAME: int = 1

var _screens: ScreenManager
var _column: VBoxContainer = VBoxContainer.new()
## Blocks of the notices not shown yet.
var _pending: PackedStringArray = PackedStringArray()
var _next: int = 0


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	offset_left = 120
	offset_top = 32
	offset_right = -120
	offset_bottom = -32
	var box: VBoxContainer = VBoxContainer.new()
	box.add_theme_constant_override("separation", 10)
	var header: HBoxContainer = HBoxContainer.new()
	var title: Label = UiStyle.label("ui.credits.title", UiStyle.TITLE)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	var close: Button = UiStyle.button("ui.common.close")
	close.pressed.connect(_close)
	header.add_child(close)
	box.add_child(header)
	var scroll: ScrollContainer = TouchScroll.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_column.add_theme_constant_override("separation", 6)
	scroll.add_child(_column)
	box.add_child(scroll)
	add_child(box)
	for section: String in SECTIONS:
		_add("ui.credits." + section, UiStyle.TITLE)
		_add("ui.credits.%s.text" % section, &"")
	_add("ui.credits.licences", UiStyle.TITLE)
	_add("ui.credits.licences.text", &"")
	_add(Engine.get_license_text(), UiStyle.MUTED, false)


func _ready() -> void:
	_pending = _blocks(_notices())


func _process(_delta: float) -> void:
	for block: int in BLOCKS_PER_FRAME:
		if _next >= _pending.size():
			set_process(false)
			return
		_add(_pending[_next], UiStyle.MUTED, false)
		_next += 1


## Shows what is left of the notices now.
func flush() -> void:
	while _next < _pending.size():
		_add(_pending[_next], UiStyle.MUTED, false)
		_next += 1


## Every text of the screen, the notices included.
func shown_text() -> String:
	flush()
	var lines: PackedStringArray = PackedStringArray()
	for child: Node in _column.get_children():
		var label: Label = child
		lines.append(tr(label.text) if label.can_auto_translate() else label.text)
	return "\n".join(lines)


## Remembers `screens`, where the screen is opened by the caller.
func show_in(screens: ScreenManager) -> void:
	_screens = screens


func _add(text: String, variation: StringName, translated: bool = true) -> void:
	var label: Label = UiStyle.label(text, variation)
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	if not translated:
		label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_column.add_child(label)


## The notices file, then the components of the engine and the texts of their licences.
static func _notices() -> String:
	var lines: PackedStringArray = PackedStringArray([FileAccess.get_file_as_string(NOTICES)])
	lines.append("GODOT ENGINE COMPONENTS")
	lines.append("")
	for component: Dictionary in Engine.get_copyright_info():
		var component_name: String = component["name"]
		var holders: PackedStringArray = PackedStringArray()
		var licences: PackedStringArray = PackedStringArray()
		var parts: Array = component["parts"]
		for part: Dictionary in parts:
			var licence: String = part["license"]
			if not licence in licences:
				licences.append(licence)
			var copyright: PackedStringArray = part["copyright"]
			holders.append_array(copyright)
		var names: String = ", ".join(licences)
		lines.append("%s (%s): %s" % [component_name, names, "; ".join(holders)])
	var texts: Dictionary = Engine.get_license_info()
	for licence: String in texts:
		var text: String = texts[licence]
		lines.append("")
		lines.append("--- " + licence)
		lines.append("")
		lines.append(text)
	return "\n".join(lines)


## `text` cut into blocks of about `BLOCK_LINES` lines, at blank lines where possible.
static func _blocks(text: String) -> PackedStringArray:
	var blocks: PackedStringArray = PackedStringArray()
	var block: PackedStringArray = PackedStringArray()
	for line: String in text.split("\n"):
		var end: bool = line.strip_edges().is_empty() and block.size() >= BLOCK_LINES / 2
		if end or block.size() >= BLOCK_LINES:
			blocks.append("\n".join(block))
			block = PackedStringArray()
			if end:
				continue
		block.append(line)
	blocks.append("\n".join(block))
	return blocks


func _close() -> void:
	if _screens != null:
		_screens.close(self)
