class_name MapView
extends TouchScroll
## The places of the map (docs/ROADMAP.md T4.16 and R.23): one button per location at its
## position of the packs (`map`, from 0 to 100) with its name beside it (`MapLayout`); the map
## scrolls when it is larger than its view. Choosing a place keeps its quests only; choosing it
## again shows them all.

## The chosen place changed (`""`: every place).
signal place_chosen(location: String)

const WEEK_BADGE: String = "WeekBadge"
const BADGE_FONT: int = 16
const MARKER: Vector2 = Vector2(76, 76)
## Room between the edge of a marker and its icon.
const ICON_MARGIN: int = 4
const GROUND: Color = Color(0.17, 0.14, 0.11)
const GRID: Color = Color(1.0, 0.92, 0.75, 0.07)
const GRID_STEP: float = 48.0

var chosen: String = ""

var _canvas: Control = Control.new()
var _buttons: Dictionary = {}
var _labels: Dictionary = {}
## Badge of the week of the places that ever showed one.
var _badges: Dictionary = {}
var _positions: Dictionary = {}


func _init() -> void:
	super()
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
	_canvas.mouse_filter = Control.MOUSE_FILTER_PASS
	_canvas.draw.connect(_draw_ground)
	add_child(_canvas)
	resized.connect(_place_markers)


func _notification(what: int) -> void:
	if what == NOTIFICATION_THEME_CHANGED and is_inside_tree():
		_place_markers.call_deferred()


## One marker per location of `game`.
func show_places(game: Main) -> void:
	for def: Dictionary in game.content.outside.places():
		var id: String = def.get("id", "")
		var button: Button = _marker_button(game.content.icon(def))
		button.pressed.connect(choose.bind(id))
		_canvas.add_child(button)
		_buttons[id] = button
		var label: Label = UiStyle.label(game.content.display_name(def), UiStyle.MUTED)
		label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		_canvas.add_child(label)
		_labels[id] = label
		var at: Array = def.get("map", [50, 50])
		var across: float = at[0]
		var down: float = at[1]
		_positions[id] = Vector2(across, down) / 100.0
	_place_markers()


## Chooses the place `location`, or every place if it was already chosen.
func choose(location: String) -> void:
	chosen = "" if chosen == location else location
	for id: String in _buttons:
		var button: Button = _buttons[id]
		button.set_pressed_no_signal(id == chosen)
		var label: Label = _labels[id]
		label.add_theme_color_override(
			"font_color", UiStyle.ACCENT if id == chosen else UiStyle.TEXT_MUTED
		)
	place_chosen.emit(chosen)


## Marker of `location`, or `null` (for the tests).
func marker(location: String) -> Button:
	return _buttons.get(location)


## Puts a badge next to the markers of `locations`, where a quest of the week waits (R.27),
## and takes it off the others. The badge has a place of its own on the map (R.31).
func mark_weekly(locations: Array[String]) -> void:
	var changed: bool = false
	for id: String in _buttons:
		var wanted: bool = locations.has(id)
		if wanted == shows_week_badge(id):
			continue
		if not _badges.has(id):
			var created: Label = _week_badge()
			_canvas.add_child(created)
			_badges[id] = created
		var badge: Label = _badges[id]
		badge.visible = wanted
		changed = true
	if changed:
		_place_markers()


## `true` if the place `location` shows the badge of the week (for the tests).
func shows_week_badge(location: String) -> bool:
	var badge: Label = _badges.get(location)
	return badge != null and badge.visible


## Badge of `location`, or `null` (for the tests).
func week_badge(location: String) -> Label:
	return _badges.get(location)


## Name of `location`, or `null` (for the tests).
func name_label(location: String) -> Label:
	return _labels.get(location)


## The drawing the markers and the names are on (for the tests).
func canvas() -> Control:
	return _canvas


func _week_badge() -> Label:
	var badge: Label = UiStyle.label("ui.quest.week_badge")
	badge.name = WEEK_BADGE
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	badge.add_theme_color_override("font_color", UiStyle.TEXT)
	var back: StyleBoxFlat = UiStyle.flat(UiStyle.ALERT, 8)
	back.content_margin_left = 6.0
	back.content_margin_right = 6.0
	badge.add_theme_stylebox_override("normal", back)
	badge.add_theme_font_size_override("font_size", BADGE_FONT)
	return badge


func _marker_button(icon: Texture2D) -> Button:
	var button: Button = UiStyle.button("")
	button.custom_minimum_size = MARKER
	button.icon = icon
	button.expand_icon = true
	button.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	button.toggle_mode = true
	# The margins of the theme would leave the icon a third of the marker.
	var colors: Dictionary = {
		"normal": UiStyle.SURFACE,
		"hover": UiStyle.SURFACE.lightened(0.12),
		"pressed": UiStyle.ACCENT,
		"hover_pressed": UiStyle.ACCENT,
	}
	for state: String in colors:
		var color: Color = colors[state]
		var style: StyleBoxFlat = UiStyle.flat(color, UiTheme.RADIUS)
		style.set_content_margin_all(ICON_MARGIN)
		button.add_theme_stylebox_override(state, style)
	return button


func _place_markers() -> void:
	if _buttons.is_empty() or size.x <= 0.0 or size.y <= 0.0:
		return
	var name_sizes: Dictionary = {}
	for id: String in _labels:
		var label: Label = _labels[id]
		name_sizes[id] = label.get_combined_minimum_size()
	var badge_sizes: Dictionary = {}
	for id: String in _badges:
		if shows_week_badge(id):
			var badge: Label = _badges[id]
			badge_sizes[id] = badge.get_combined_minimum_size()
	var layout: MapLayout = MapLayout.of(size, _positions, name_sizes, MARKER, badge_sizes)
	_canvas.custom_minimum_size = layout.size
	for id: String in _buttons:
		var button: Button = _buttons[id]
		var at: Rect2 = layout.markers[id]
		button.position = at.position
		button.size = at.size
		var label: Label = _labels[id]
		var box: Rect2 = layout.names[id]
		label.position = box.position
		label.size = box.size
		if layout.badges.has(id):
			var badge: Label = _badges[id]
			var spot: Rect2 = layout.badges[id]
			badge.position = spot.position
			badge.size = spot.size
	_canvas.queue_redraw()


func _draw_ground() -> void:
	var area: Vector2 = _canvas.size
	_canvas.draw_rect(Rect2(Vector2.ZERO, area), GROUND)
	var x: float = GRID_STEP
	while x < area.x:
		_canvas.draw_line(Vector2(x, 0), Vector2(x, area.y), GRID)
		x += GRID_STEP
	var y: float = GRID_STEP
	while y < area.y:
		_canvas.draw_line(Vector2(0, y), Vector2(area.x, y), GRID)
		y += GRID_STEP
