class_name ListScreen
extends CenterContainer
## A screen with a title, a close button, fixed rows and a scrolling list: the base of the
## screens of the items, recipes, plans and themes (docs/ROADMAP.md T3.11 and T3.12).

const WIDTH: float = 760.0
## Space left above and below the panel.
const SCREEN_MARGIN: float = 16.0
## Smallest height of the list.
const MIN_LIST: float = 120.0
## Distance from the end of the list at which the next cards are built.
const GROW_MARGIN: float = 300.0
## Game time after which a screen that shows countdowns or counters asks the core again, without
## a change of what it watches.
const SLOW_PERIOD_MS: int = 1000

## `true` for a long list: the frame that opens the screen builds no card (R.07).
var _spread: bool = false
var _game: Main
var _screens: ScreenManager
## Game time of the last refresh asked by the opening or by changes.
var _refreshed_ms: int = 0
## Refreshes asked so far (for the tests).
var _refreshes: int = 0
var _panel: PanelContainer = UiStyle.panel()
var _title: Label = ItemFormat.text_label("", UiStyle.TITLE)
var _top: VBoxContainer = VBoxContainer.new()
var _list: CardList = CardList.new()
var _scroll: ScrollContainer = TouchScroll.new()


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	column.custom_minimum_size.x = WIDTH
	var header: HBoxContainer = HBoxContainer.new()
	header.add_child(_title)
	var close: Button = UiStyle.button("ui.common.close")
	close.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	close.pressed.connect(_close)
	header.add_child(close)
	column.add_child(header)
	_top.add_theme_constant_override("separation", 8)
	column.add_child(_top)
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", 8)
	_scroll.add_child(_list)
	_scroll.get_v_scroll_bar().value_changed.connect(_on_scrolled)
	column.add_child(_scroll)
	_panel.add_child(column)
	add_child(_panel)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)
	get_viewport().size_changed.connect(_fit_height)
	_top.resized.connect(_fit_height, CONNECT_DEFERRED)
	_fit_height.call_deferred()


## The panel stays inside the screen: the list takes what the title and the fixed rows leave.
func _fit_height() -> void:
	var chrome: float = _panel.get_combined_minimum_size().y - _scroll.get_combined_minimum_size().y
	var height: float = get_viewport_rect().size.y - chrome - SCREEN_MARGIN
	_scroll.custom_minimum_size.y = maxf(height, MIN_LIST)


## Every text of the screen, one per line (for the tests).
func shown_text() -> String:
	_list.flush()
	var lines: PackedStringArray = []
	for node: Node in find_children("*", "Label", true, false):
		var label: Label = node
		if label.visible:
			lines.append(label.atr(label.text))
	return "\n".join(lines)


## The buttons of the list whose translated text is `text`, in order (for the tests).
func buttons(text: String) -> Array[Button]:
	var found: Array[Button] = []
	_list.flush()
	for node: Node in _list.find_children("*", "Button", true, false):
		var button: Button = node
		if button.atr(button.text) == text:
			found.append(button)
	return found


## The list of the cards (for the tests).
func card_list() -> CardList:
	return _list


## Binds the screen to `game` and opens it in `screens`.
func _open(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens
	# Open first: a card costs when it enters the tree, and the time budget of `CardList`
	# must see that cost.
	screens.open(self)
	if _spread:
		_list.hold()
	_update()


## How many times the opening or the changes have refreshed the screen (for the tests).
func refresh_count() -> int:
	return _refreshes


func _update() -> void:
	_refreshed_ms = _now_ms()
	_refreshes += 1
	_refresh()


## `true` once `SLOW_PERIOD_MS` of game time has passed since the last update.
func _is_stale() -> bool:
	return absi(_now_ms() - _refreshed_ms) >= SLOW_PERIOD_MS


func _now_ms() -> int:
	return _game.store.header.get("time_ms", 0)


## Shows the last values; each screen fills `_list` here.
func _refresh() -> void:
	pass


## `true` if `changes` may change what the screen shows.
func _concerns(_changes: Dictionary) -> bool:
	return false


func _on_changes_received(changes: Dictionary) -> void:
	if _game != null and _concerns(changes):
		_update()


## Builds the next cards when the end of the list comes into view.
func _on_scrolled(value: float) -> void:
	var bar: VScrollBar = _scroll.get_v_scroll_bar()
	if value + bar.page >= bar.max_value - GROW_MARGIN:
		_list.grow()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
