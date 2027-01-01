class_name LootScreen
extends CenterContainer
## What an explorer or a team brought back (docs/ROADMAP.md T4.15 and T4.16): a title, some
## lines and the loot with its icons. The explorers who arrive while the game runs get one
## (`ReturnAnnouncer`).

const WIDTH: float = 520.0
const LIST_HEIGHT: float = 300.0

var _screens: ScreenManager
var _game: Main
var _resident: int = -1
var _title: Label = ItemFormat.text_label("", UiStyle.TITLE)
var _column: VBoxContainer = VBoxContainer.new()
var _scroll: ScrollContainer = TouchScroll.new()
var _buttons: HBoxContainer = HBoxContainer.new()
var _journal: Button = UiStyle.button("ui.loot.journal")


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 14)
	column.custom_minimum_size.x = WIDTH
	column.add_child(_title)
	_column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_column.add_theme_constant_override("separation", 8)
	_scroll.add_child(_column)
	column.add_child(_scroll)
	_buttons.alignment = BoxContainer.ALIGNMENT_END
	_buttons.add_theme_constant_override("separation", 12)
	_journal.hide()
	_journal.pressed.connect(open_journal)
	_buttons.add_child(_journal)
	var done: Button = UiStyle.button("ui.loot.done", UiStyle.PRIMARY)
	done.pressed.connect(close_card)
	_buttons.add_child(done)
	column.add_child(_buttons)
	panel.add_child(column)
	add_child(panel)


## Shows what explorer `id` brought back, from the exploration kept in the snapshot.
func show_explorer(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_resident = id
	var expedition: Dictionary = game.store.expeditions.get(id, {})
	var title: String = tr("ui.loot.explorer") % ItemFormat.resident_name(game.store, id)
	var medkits: int = expedition.get("medkits", 0)
	var antirads: int = expedition.get("antirads", 0)
	var lines: Array[String] = []
	if medkits + antirads > 0:
		lines.append(tr("ui.loot.care") % [medkits, antirads])
	_journal.show()
	var loot: Dictionary = expedition.get("loot", {})
	show_loot(game, screens, title, lines, loot)


## Shows `title`, `lines` (already translated) and `loot`, and opens the screen.
func show_loot(
	game: Main, screens: ScreenManager, title: String, lines: Array[String], loot: Dictionary
) -> void:
	_game = game
	_screens = screens
	_title.text = title
	for line: String in lines:
		_column.add_child(ItemFormat.text_label(line))
	var rows: Array[Control] = OutsideFormat.loot_rows(game.content, loot)
	for row: Control in rows:
		_column.add_child(row)
	if rows.is_empty():
		_column.add_child(ItemFormat.text_label(tr("ui.loot.nothing"), UiStyle.MUTED))
	screens.open(self)
	_fit.call_deferred()


## Every text of the screen (for the tests).
func shown_text() -> String:
	var texts: PackedStringArray = [_title.text]
	for node: Node in _column.find_children("*", "Label", true, false):
		var label: Label = node
		texts.append(label.text)
	return "\n".join(texts)


## Opens the journal of the explorer.
func open_journal() -> JournalScreen:
	var journal: JournalScreen = JournalScreen.new()
	journal.show_journal(_game, _screens, _resident)
	return journal


## Closes the screen.
func close_card() -> void:
	if _screens != null:
		_screens.close(self)


func _fit() -> void:
	var needed: float = _column.get_combined_minimum_size().y
	_scroll.custom_minimum_size.y = minf(needed, LIST_HEIGHT)
