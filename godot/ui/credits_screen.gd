class_name CreditsScreen
extends PanelContainer
## Credits (docs/ROADMAP.md T1.45): the translated equivalent of `CREDITS.md` (which is not part
## of an exported game), and the licence of the Godot engine, which asks to be shown.

## Per section, the keys `ui.credits.<section>` (title) and `ui.credits.<section>.text`.
const SECTIONS: Array[String] = ["game", "art", "audio", "engine", "bridge", "font"]

var _screens: ScreenManager
var _column: VBoxContainer = VBoxContainer.new()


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
	var scroll: ScrollContainer = ScrollContainer.new()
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
	_add(Engine.get_license_text(), UiStyle.MUTED, false)


## Remembers `screens`, where the screen is opened by the caller.
func show_in(screens: ScreenManager) -> void:
	_screens = screens


func _add(text: String, variation: StringName, translated: bool = true) -> void:
	var label: Label = UiStyle.label(text, variation)
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	if not translated:
		label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_column.add_child(label)


func _close() -> void:
	if _screens != null:
		_screens.close(self)
