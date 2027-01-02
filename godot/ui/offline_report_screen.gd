class_name OfflineReportScreen
extends CenterContainer
## Report shown on return after a time away (docs/ROADMAP.md T1.26): time away, resources
## produced and consumed, explorers back or lost, quests ended, residents who arrived or
## died, crafts waiting to be collected. Every value comes from the report of `catch_up`
## (`{"duration_ms", "produced", "consumed", "arrivals", "deaths",
## "crafts_ready"}`).

const WIDTH: float = 460.0
## Height of the screen that the title, the button and the margins of the panel take.
const CHROME: float = 190.0

## Lines of the report (for the tests).
var lines: Array[String] = []

var _game: Main
var _screens: ScreenManager
var _column: VBoxContainer = VBoxContainer.new()
var _list: VBoxContainer = VBoxContainer.new()
var _scroll: ScrollContainer = TouchScroll.new()


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	_column.add_theme_constant_override("separation", 8)
	_column.custom_minimum_size.x = WIDTH
	_column.add_child(UiStyle.label("ui.offline.title", UiStyle.TITLE))
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", 8)
	_scroll.add_child(_list)
	_column.add_child(_scroll)
	panel.add_child(_column)
	add_child(panel)
	# The height of a wrapped line is only known once it has its width.
	_list.minimum_size_changed.connect(_fit_height)


func _ready() -> void:
	get_viewport().size_changed.connect(_fit_height)
	_fit_height()


## The report scrolls when it is longer than the screen.
func _fit_height() -> void:
	if not is_inside_tree():
		return
	var room: float = get_viewport_rect().size.y - CHROME
	_scroll.custom_minimum_size.y = minf(_list.get_combined_minimum_size().y, room)


## Shows `report`; the screen is opened in `screens` by the caller.
func show_report(game: Main, screens: ScreenManager, report: Dictionary) -> void:
	_game = game
	_screens = screens
	var duration: int = report.get("duration_ms", 0)
	_add_line(tr("ui.offline.duration") % _duration_text(duration))
	var produced: Dictionary = report.get("produced", {})
	var consumed: Dictionary = report.get("consumed", {})
	_add_amounts("ui.offline.produced", produced, "+")
	_add_amounts("ui.offline.consumed", consumed, "−")
	var arrivals: Dictionary = report.get("arrivals", {})
	_add_arrivals(arrivals)
	var crafts: Array = report.get("crafts_ready", [])
	_add_crafts(crafts)
	var returned: Array = report.get("explorers_returned", [])
	_add_returned(returned)
	var lost: Array = report.get("explorers_fallen", [])
	for id: int in lost:
		_add_line(tr("ui.offline.fell") % ItemFormat.resident_name(game.store, id), true)
	var quests: Array = report.get("quests", [])
	_add_quests(quests)
	var deaths: Array = report.get("deaths", [])
	for death: Dictionary in deaths:
		var full_name: String = "%s %s" % [death.get("first_name", ""), death.get("last_name", "")]
		_add_line(tr("ui.notify.resident_died") % full_name, true)
	var nothing: bool = produced.is_empty() and consumed.is_empty() and arrivals.is_empty()
	var quiet: bool = (
		deaths.is_empty() and returned.is_empty() and lost.is_empty() and quests.is_empty()
	)
	if nothing and quiet and crafts.is_empty():
		_add_line(tr("ui.offline.nothing"))
	var close: Button = UiStyle.button("ui.offline.close", UiStyle.PRIMARY)
	close.pressed.connect(_close)
	_column.add_child(close)


## One line per quest ended while away.
func _add_quests(quests: Array) -> void:
	for ended: Dictionary in quests:
		var id: String = ended.get("quest", "")
		var result: String = ended.get("result", "")
		var quest_name: String = QuestFormat.quest_name(_game.content, id)
		var line: Label = _add_line(
			tr("ui.offline.quest_" + result) % quest_name, result == "failed"
		)
		if result == "completed":
			line.add_theme_color_override("font_color", UiStyle.GOOD)


## One line per explorer who came home, with what it brought.
func _add_returned(explorers: Array) -> void:
	for explorer: Dictionary in explorers:
		var id: int = explorer.get("resident", -1)
		var cells: float = explorer.get("cells", 0.0)
		var items: Array = explorer.get("items", [])
		var name: String = ItemFormat.resident_name(_game.store, id)
		var found: String = NumberFormat.integer(floori(cells))
		_add_line(tr("ui.offline.returned") % [name, found, items.size()])


## One line per source of arrival (`birth`, `radio`, `wanderer`).
func _add_arrivals(arrivals: Dictionary) -> void:
	for source: String in ["birth", "radio", "wanderer"]:
		var count: int = arrivals.get(source, 0)
		if count > 0:
			_add_line(tr("ui.offline.arrivals_" + source) % count)


## The workshops whose craft waits to be collected.
func _add_crafts(rooms: Array) -> void:
	if rooms.is_empty():
		return
	var names: PackedStringArray = []
	for room: int in rooms:
		var state: Dictionary = _game.store.rooms.get(room, {})
		var def_id: String = state.get("def", "")
		names.append(_game.content.display_name(_game.content.room_def(def_id)))
	_add_line(tr("ui.offline.crafts_ready") % ", ".join(names))


func _add_amounts(title_key: String, amounts: Dictionary, sign: String) -> void:
	if amounts.is_empty():
		return
	_add_line(tr(title_key)).add_theme_color_override("font_color", UiStyle.TEXT_MUTED)
	var color: Color = UiStyle.GOOD if sign == "+" else UiStyle.ALERT
	var ids: Array = amounts.keys()
	ids.sort()
	for id: String in ids:
		var amount: float = amounts[id]
		var resource: String = _game.content.display_name(_game.content.resource_def(id))
		var units: String = NumberFormat.integer(floori(amount))
		_add_amount(ResourceIcon.of(_game.content, id), "%s%s %s" % [sign, units, resource], color)


## A line of an amount: the icon of its resource, then the amount in the colour of its sense.
func _add_amount(icon: Texture2D, text: String, color: Color) -> void:
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var label: Label = _add_line(text)
	_list.remove_child(label)
	label.add_theme_color_override("font_color", color)
	row.add_child(ResourceIcon.rect(icon))
	row.add_child(label)
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_child(row)


func _add_line(text: String, alert: bool = false) -> Label:
	lines.append(text)
	var label: Label = UiStyle.label(text)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	if alert:
		label.add_theme_color_override("font_color", UiStyle.ALERT)
	_list.add_child(label)
	return label


func _duration_text(duration_ms: int) -> String:
	var minutes: int = duration_ms / 60000
	return tr("ui.offline.hours_minutes") % [minutes / 60, minutes % 60]


func _close() -> void:
	if _screens != null:
		_screens.close(self)
