class_name ArrivalScreen
extends CenterContainer
## Card that presents the residents who just arrived: name in the colour of its rarity, where it
## comes from and its aptitudes (T2.16). It does not block the game; several arrivals are listed
## in the same card.

const WIDTH: float = 520.0
const LIST_HEIGHT: float = 300.0
## Width at which the lines of a resident wrap: the list without its scroll bar.
const LINE_WIDTH: float = WIDTH - 24.0

var _game: Main
var _screens: ScreenManager
var _list: VBoxContainer = VBoxContainer.new()
var _lines: Array[String] = []
var _scroll: ScrollContainer = TouchScroll.new()
var _welcome: Button = UiStyle.button("ui.arrival.welcome", UiStyle.PRIMARY)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	column.add_child(UiStyle.label("ui.arrival.title", UiStyle.TITLE))
	_scroll.custom_minimum_size.x = WIDTH
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", 16)
	_scroll.add_child(_list)
	column.add_child(_scroll)
	_welcome.pressed.connect(close_card)
	column.add_child(_welcome)
	panel.add_child(column)
	add_child(panel)


## Binds the card to `game`; it is opened in `screens` by the caller.
func setup(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens


## Adds resident `id`, who comes from `source` (`birth`, `radio`, `wanderer` or `crate`).
func add_arrival(id: int, source: String) -> void:
	var resident: Dictionary = _game.store.residents.get(id, {})
	if resident.is_empty():
		return
	var rarity: String = resident.get("rarity", "")
	var rarity_name: String = _game.content.display_name(_game.content.rarity_def(rarity))
	var box: VBoxContainer = VBoxContainer.new()
	var full_name: String = (
		"%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]
	)
	var sex: String = resident.get("sex", "")
	var heading: HBoxContainer = HBoxContainer.new()
	heading.add_theme_constant_override("separation", 8)
	heading.add_child(SexIcon.rect(sex))
	box.add_child(heading)
	var title: Label = _add_line(
		heading, "%s · %s · %s" % [full_name, SexIcon.word(sex), rarity_name]
	)
	title.custom_minimum_size.x = LINE_WIDTH - SexIcon.SIZE - 8.0
	title.add_theme_color_override("font_color", _game.content.rarity_color(rarity))
	_add_line(box, tr("ui.arrival." + source), UiStyle.MUTED)
	_add_line(box, _aptitudes_text(resident))
	_list.add_child(box)
	var needed: float = _list.get_combined_minimum_size().y
	_scroll.custom_minimum_size.y = minf(needed, LIST_HEIGHT)


## Button that closes the card (the tutorial frames it).
func welcome_button() -> Button:
	return _welcome


## Texts of the card (for the tests).
func shown_text() -> String:
	return "\n".join(_lines)


## Closes the card.
func close_card() -> void:
	if _screens != null:
		_screens.close(self)


func _aptitudes_text(resident: Dictionary) -> String:
	var values: Dictionary = resident.get("aptitudes", {})
	var parts: PackedStringArray = []
	for def: Dictionary in _game.content.aptitude_defs():
		var id: String = def.get("id", "")
		parts.append("%s %d" % [_game.content.aptitude_short(id), values.get(id, 0)])
	return "  ".join(parts)


func _add_line(box: BoxContainer, text: String, variation: StringName = &"") -> Label:
	var label: Label = UiStyle.label(text, variation)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size.x = LINE_WIDTH
	box.add_child(label)
	_lines.append(text)
	return label
