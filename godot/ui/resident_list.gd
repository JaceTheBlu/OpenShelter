class_name ResidentList
extends PanelContainer
## List of the residents (docs/ROADMAP.md T1.24): name, level, aptitudes, morale, health, room and
## work (aptitude of the room and value, T1.30), sortable by clicking a column title (again:
## reverse order). The aptitude used by the room of a resident is highlighted in its row, green
## when it is its best aptitude (`aptitude_fit` of the bridge). The values are those of the last
## snapshots (`SnapshotStore`); the list is rebuilt when residents change while it is open.
## The name takes the colour of the rarity of the resident (T2.15).
## Selecting a resident opens its sheet (`ResidentSheet`). The list never scrolls sideways
## (R.39): when its texts are too wide for the screen, names, rarities and rooms take two lines,
## then, if that is not enough, the text of the list alone gets smaller, down to the normal size.

const COLUMN_NAME: int = 0
const COLUMN_LEVEL: int = 1
const COLUMN_RARITY: int = 2
const FIRST_APTITUDE: int = 3
## Shortest time between two rebuilds while residents change, in seconds.
const REBUILD_PERIOD: float = 0.5
## Background of the aptitude used by the room of the resident (the text takes `FitFormat`).
const HIGHLIGHT_BACK: Color = Color(1.0, 1.0, 1.0, 0.12)
## Space between two rows, so that a row is 48 px high at least.
const ROW_SEPARATION: int = 20
## Distance a finger moves before a press on a row is a scroll, in pixels.
const TAP_DISTANCE: float = 12.0
## Width of the numeric columns, in pixels.
const NARROW_WIDTH: int = 52
## Space of a cell around its text.
const CELL_PADDING: float = 14.0
## Room of the vertical scroll bar of the list.
const SCROLL_ROOM: float = 16.0

var _game: Main
## Sex shown in the list (`""`: everybody).
var _sex_filter: String = ""
var _filter: Button = UiStyle.button("ui.residents.filter_all")
var _screens: ScreenManager
var _tree: Tree = Tree.new()
var _aptitudes: Array[String] = []
var _sort_column: int = COLUMN_NAME
var _ascending: bool = true
var _dirty: bool = false
var _since_rebuild: float = 0.0
## Where the press on the list started.
var _pressed_at: Vector2
## Per resident with a room, its fit for that room (`Main.aptitude_fit`), read at each rebuild.
var _fits: Dictionary = {}
## Per text of a cell or title, its width at the size `_widths_size`; and per column, its width
## without its texts.
var _widths: Dictionary = {}
var _widths_size: int = 0
var _base_widths: Array[float] = []


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	offset_left = 16
	offset_top = 80
	offset_right = -16
	offset_bottom = -32
	var column: VBoxContainer = VBoxContainer.new()
	var header: HBoxContainer = HBoxContainer.new()
	var title: Label = UiStyle.label("ui.residents.title", UiStyle.TITLE)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	_filter.pressed.connect(_cycle_filter)
	header.add_child(_filter)
	var close: Button = UiStyle.button("ui.common.close")
	close.pressed.connect(_close)
	header.add_child(close)
	column.add_child(header)
	_tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_tree.hide_root = true
	_tree.column_titles_visible = true
	_tree.select_mode = Tree.SELECT_ROW
	_tree.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_tree.add_theme_constant_override("v_separation", ROW_SEPARATION)
	_tree.column_title_clicked.connect(_on_column_title_clicked)
	_tree.gui_input.connect(_on_tree_input)
	_tree.item_activated.connect(_on_item_activated)
	_tree.resized.connect(_fit_columns, CONNECT_DEFERRED)
	column.add_child(_tree)
	var legend: Label = UiStyle.label("ui.residents.legend", UiStyle.MUTED)
	legend.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(legend)
	var hint: Label = UiStyle.label("ui.residents.hint", UiStyle.MUTED)
	column.add_child(hint)
	add_child(column)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)


func _process(delta: float) -> void:
	_since_rebuild += delta
	if _dirty and _since_rebuild >= REBUILD_PERIOD:
		rebuild()


## Shows the residents of `game`; the list is opened in `screens` by the caller.
func show_list(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens
	_aptitudes.clear()
	for aptitude: Dictionary in game.content.aptitude_defs():
		_aptitudes.append(aptitude.get("id", ""))
	_tree.columns = FIRST_APTITUDE + _aptitudes.size() + 4
	_tree.set_column_title(COLUMN_NAME, tr("ui.residents.name"))
	_tree.set_column_title(COLUMN_LEVEL, tr("ui.residents.level"))
	_tree.set_column_title(COLUMN_RARITY, tr("ui.residents.rarity"))
	for index: int in _aptitudes.size():
		var aptitude: Dictionary = game.content.aptitude_defs()[index]
		var short_key: String = aptitude.get("short_key", "")
		_tree.set_column_title(FIRST_APTITUDE + index, tr(short_key))
	_tree.set_column_title(_morale_column(), tr("ui.residents.morale"))
	_tree.set_column_title(_morale_column() + 1, tr("ui.residents.health"))
	_tree.set_column_title(_morale_column() + 2, tr("ui.residents.room"))
	_tree.set_column_title(fit_column(), tr("ui.residents.fit"))
	rebuild()


## Shows only the residents of `sex` (`"female"` or `"male"`), or everybody with `""`.
func filter_sex(sex: String) -> void:
	_sex_filter = sex
	_filter.text = "ui.residents.filter_" + (sex if not sex.is_empty() else "all")
	rebuild()


func _cycle_filter() -> void:
	var order: Array[String] = ["", "female", "male"]
	filter_sex(order[(order.find(_sex_filter) + 1) % order.size()])


func _is_listed(resident: Dictionary) -> bool:
	return _sex_filter.is_empty() or resident.get("sex", "") == _sex_filter


## Sex of the icon in the row of resident `resident_id` (for the tests).
func shown_sex(resident_id: int) -> Texture2D:
	var row: int = shown_ids().find(resident_id)
	if row < 0:
		return null
	return _tree.get_root().get_child(row).get_icon(COLUMN_NAME)


## Sorts by `column` (ascending, or reversed if it is already the sort column).
func sort_by(column: int) -> void:
	_ascending = not _ascending if column == _sort_column else true
	_sort_column = column
	rebuild()


## Rebuilds the rows from the snapshots, in the sort order.
func rebuild() -> void:
	_dirty = false
	_since_rebuild = 0.0
	_tree.clear()
	# The fixed widths follow the text size, which the fit may then lower.
	_tree.remove_theme_font_size_override("font_size")
	_tree.remove_theme_font_size_override("title_button_font_size")
	_size_columns()
	var root: TreeItem = _tree.create_item()
	var residents: Array = _game.store.residents.values().filter(_is_listed)
	_fits.clear()
	for resident: Dictionary in residents:
		if resident.get("room") != null:
			var id: int = resident.get("id", 0)
			var room: int = resident.get("room")
			_fits[id] = _game.aptitude_fit(id, room)
	residents.sort_custom(_before)
	for resident: Dictionary in residents:
		var item: TreeItem = _tree.create_item(root)
		for column: int in _tree.columns:
			item.set_text(column, str(_cell(resident, column)))
		item.set_icon(COLUMN_NAME, SexIcon.texture(str(resident.get("sex", ""))))
		_highlight(item, resident)
	_fit_columns()


## No cell nor title is cut, and the list is no wider than the screen.
func _fit_columns() -> void:
	if _tree.get_root() == null or _base_widths.is_empty():
		return
	_tree.remove_theme_font_size_override("font_size")
	_tree.remove_theme_font_size_override("title_button_font_size")
	var size: int = _tree.get_theme_default_font_size()
	var compact: bool = false
	_break_lines(false)
	var widths: Array[float] = _column_widths(size, false)
	var room: float = _room()
	if _sum(widths) > room:
		compact = true
		widths = _column_widths(size, true)
	# Two lines only when one line does not fit even without the fixed widths.
	if _sum(widths) > room:
		_break_lines(true)
		widths = _column_widths(size, true)
	while _sum(widths) > room and size > UiTheme.FONT_SIZE:
		size -= 1
		_tree.add_theme_font_size_override("font_size", size)
		_tree.add_theme_font_size_override("title_button_font_size", size)
		widths = _column_widths(size, compact)
	for column: int in _tree.columns:
		_tree.set_column_custom_minimum_width(column, ceili(widths[column]))


## Width each column needs for its texts drawn at `size`; `compact` drops the fixed widths.
func _column_widths(size: int, compact: bool) -> Array[float]:
	if size != _widths_size:
		_widths.clear()
		_widths_size = size
	var font: Font = _tree.get_theme_font("font")
	var rows: Array[TreeItem] = _tree.get_root().get_children()
	var widths: Array[float] = []
	for column: int in _tree.columns:
		var texts: Dictionary = {}
		for row: TreeItem in rows:
			texts[row.get_text(column)] = true
		texts[_tree.get_column_title(column)] = true
		var widest: float = 0.0 if compact else _base_widths[column]
		for text: String in texts:
			if not _widths.has(text):
				var drawn: float = 0.0
				for line: String in text.split("\n"):
					var line_size: Vector2 = font.get_string_size(
						line, HORIZONTAL_ALIGNMENT_LEFT, -1, size
					)
					drawn = maxf(drawn, line_size.x)
				_widths[text] = drawn
			var needed: float = _widths[text]
			var icon: float = SexIcon.SIZE + CELL_PADDING if column == COLUMN_NAME else 0.0
			widest = maxf(widest, needed + icon + CELL_PADDING)
		widths.append(widest)
	return widths


## Width of the list, without its borders and its scroll bar.
func _room() -> float:
	var width: float = _tree.size.x
	if width <= 0.0:
		width = get_viewport_rect().size.x - offset_left + offset_right
	var border: StyleBox = _tree.get_theme_stylebox("panel")
	return width - border.get_margin(SIDE_LEFT) - border.get_margin(SIDE_RIGHT) - SCROLL_ROOM


func _sum(widths: Array[float]) -> float:
	var total: float = 0.0
	for width: float in widths:
		total += width
	return total


## Writes names, rarities and rooms on two lines (`broken`), cut at the space nearest their
## middle, or on one.
func _break_lines(broken: bool) -> void:
	var columns: Array[int] = [COLUMN_NAME, COLUMN_RARITY, _morale_column() + 2]
	for row: TreeItem in _tree.get_root().get_children():
		for column: int in columns:
			var text: String = row.get_text(column).replace("\n", " ")
			row.set_text(column, _on_two_lines(text) if broken else text)


func _on_two_lines(text: String) -> String:
	var middle: int = text.length() / 2
	var best: int = -1
	for index: int in text.length():
		if text[index] == " " and (best < 0 or absi(index - middle) < absi(best - middle)):
			best = index
	return text if best < 0 else text.left(best) + "\n" + text.substr(best + 1)


## Column of the work: aptitude of the room of the resident and its value.
func fit_column() -> int:
	return _morale_column() + 3


## Column of the aptitude `id` (`-1` if unknown).
func aptitude_column(id: String) -> int:
	var index: int = _aptitudes.find(id)
	return -1 if index < 0 else FIRST_APTITUDE + index


## Columns highlighted in the row of resident `resident_id` (for the tests).
func highlighted_columns(resident_id: int) -> Array[int]:
	var columns: Array[int] = []
	var root: TreeItem = _tree.get_root()
	if root == null:
		return columns
	var row: int = shown_ids().find(resident_id)
	if row < 0:
		return columns
	var item: TreeItem = root.get_child(row)
	for column: int in _tree.columns:
		if item.get_custom_bg_color(column) == HIGHLIGHT_BACK:
			columns.append(column)
	return columns


## Identifiers of the residents in the order shown (for the tests).
func shown_ids() -> Array[int]:
	var ids: Array[int] = []
	var root: TreeItem = _tree.get_root()
	if root == null:
		return ids
	for item: TreeItem in root.get_children():
		var id: int = item.get_metadata(COLUMN_NAME)
		ids.append(id)
	return ids


## Text of `column` in the row of resident `resident_id` (for the tests).
func cell_text(resident_id: int, column: int) -> String:
	var row: int = shown_ids().find(resident_id)
	if row < 0:
		return ""
	return _tree.get_root().get_child(row).get_text(column).replace("\n", " ")


## Marks the aptitude used by the room of `resident` and colours its work.
func _highlight(item: TreeItem, resident: Dictionary) -> void:
	item.set_metadata(COLUMN_NAME, resident.get("id", 0))
	var rarity: String = resident.get("rarity", "")
	item.set_custom_color(COLUMN_NAME, _game.content.rarity_color(rarity))
	item.set_custom_color(COLUMN_RARITY, _game.content.rarity_color(rarity))
	var fit: Dictionary = _fits.get(resident.get("id", 0), {})
	if not fit.get("aptitude") is String:
		return
	var aptitude: String = fit.get("aptitude")
	var color: Color = FitFormat.color(fit)
	var column: int = aptitude_column(aptitude)
	if column >= 0:
		item.set_custom_bg_color(column, HIGHLIGHT_BACK)
		item.set_custom_color(column, color)
	item.set_custom_color(fit_column(), color)


## Names of the residents in the order shown (for the tests).
func shown_names() -> Array[String]:
	var names: Array[String] = []
	var root: TreeItem = _tree.get_root()
	if root == null:
		return names
	for item: TreeItem in root.get_children():
		names.append(item.get_text(COLUMN_NAME).replace("\n", " "))
	return names


## Widths of the columns: the name and the room take the remaining space. The texts may widen
## them (`_fit_columns`).
func _size_columns() -> void:
	# The fixed widths follow the text size of the options.
	var narrow: int = NARROW_WIDTH * _tree.get_theme_default_font_size() / UiTheme.FONT_SIZE
	_widths.clear()
	_base_widths.clear()
	for column: int in _tree.columns:
		var wide: bool = column in [COLUMN_NAME, _morale_column() + 2]
		_tree.set_column_expand(column, wide)
		var factor: float = 1.0
		if column == COLUMN_NAME:
			factor = 3.0
		elif column == _morale_column() + 2:
			factor = 2.5
		elif column == COLUMN_RARITY:
			factor = 2.0
		elif column in [_morale_column() + 1, fit_column()]:
			factor = 1.5
		_base_widths.append(narrow * factor)
	_tree.set_column_expand_ratio(COLUMN_NAME, 3)
	_tree.set_column_expand_ratio(_morale_column() + 2, 2)


## Column of the morale (the health and the room follow it).
func _morale_column() -> int:
	return FIRST_APTITUDE + _aptitudes.size()


## Value of `resident` in `column`: a number for the numeric columns, else a text.
func _cell(resident: Dictionary, column: int) -> Variant:
	if column == COLUMN_NAME:
		return "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]
	if column == COLUMN_LEVEL:
		return resident.get("level", 0)
	if column == COLUMN_RARITY:
		var rarity: String = resident.get("rarity", "")
		return _game.content.display_name(_game.content.rarity_def(rarity))
	if column < _morale_column():
		var aptitudes: Dictionary = resident.get("aptitudes", {})
		return aptitudes.get(_aptitudes[column - FIRST_APTITUDE], 0)
	if column == _morale_column():
		return resident.get("morale", 0)
	return _text_cell(resident, column)


## Text of the health, room and work columns of `resident`.
func _text_cell(resident: Dictionary, column: int) -> String:
	if column == _morale_column() + 1:
		var health: float = resident.get("health", 0.0)
		var max_health: float = resident.get("max_health", 0.0)
		return "%d/%d" % [ceili(health), ceili(max_health)]
	if column == fit_column():
		var fit: Dictionary = _fits.get(resident.get("id", 0), {})
		return FitFormat.text(_game.content, fit, false)
	var away: Variant = resident.get("away")
	if away != null:
		return tr("ui.residents.away_%s" % away)
	return _room_name(resident.get("room"))


func _sort_value(resident: Dictionary) -> Variant:
	if _sort_column == COLUMN_RARITY:
		var rarity: String = resident.get("rarity", "")
		return _game.content.rarity_def(rarity).get("rank", 0)
	if _sort_column == _morale_column() + 1:
		return resident.get("health", 0.0)
	if _sort_column == fit_column():
		var fit: Dictionary = _fits.get(resident.get("id", 0), {})
		var value: Variant = fit.get("value")
		return value if value is int else -1
	return _cell(resident, _sort_column)


func _before(first: Dictionary, second: Dictionary) -> bool:
	var a: Variant = _sort_value(first)
	var b: Variant = _sort_value(second)
	if a == b:
		var first_id: int = first.get("id", 0)
		var second_id: int = second.get("id", 0)
		return first_id < second_id
	var less: bool = a < b
	return less if _ascending else not less


func _room_name(room: Variant) -> String:
	if room == null:
		return tr("ui.residents.no_room")
	var detail: Dictionary = _game.store.rooms.get(room, {})
	var def_id: String = detail.get("def", "")
	return _game.content.display_name(_game.content.room_def(def_id))


## Opens the sheet of resident `id`.
func select_resident(id: int) -> ResidentSheet:
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_game, _screens, id)
	return sheet


## A row opens on release, where it was pressed: a finger that scrolls the list opens nothing.
func _on_tree_input(event: InputEvent) -> void:
	if not event is InputEventMouseButton:
		return
	var button: InputEventMouseButton = event
	if button.button_index != MOUSE_BUTTON_LEFT:
		return
	if button.pressed:
		_pressed_at = button.position
	elif button.position.distance_to(_pressed_at) <= TAP_DISTANCE:
		_open_row(_tree.get_item_at_position(button.position))


## The keyboard opens the selected row.
func _on_item_activated() -> void:
	if _screens.find(ResidentSheet) == null:
		_open_row(_tree.get_selected())


func _open_row(item: TreeItem) -> void:
	if item == null:
		return
	var id: int = item.get_metadata(COLUMN_NAME)
	_tree.deselect_all()
	select_resident(id)


func _on_column_title_clicked(column: int, _mouse_button: int) -> void:
	sort_by(column)


func _on_changes_received(changes: Dictionary) -> void:
	if _game == null:
		return
	var residents: Array = changes.get("residents", [])
	var removed: Array = changes.get("removed_residents", [])
	if not residents.is_empty() or not removed.is_empty():
		_dirty = true


func _close() -> void:
	if _screens != null:
		_screens.close(self)
