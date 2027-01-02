class_name ResourceBar
extends PanelContainer
## Bar of the resources at the top of the screen: stock and capacity of each resource shown in
## the HUD (`shown_in_hud`), in one frame per group of the packs (`hud_groups`, R.42), and the
## population at the right end (docs/ROADMAP.md T1.21).
##
## A limited resource at 0 of a group with `alert_on_empty` (a shortage, GAME_RULES § 2.4) is
## shown in red and blinks. When no group of the packs has it (a third-party pack without
## `hud_groups`), every limited resource alerts but the reserves.
## A `prominent` group (the currency) stands out and has no gauge.
## Labels are rewritten only when their text changes (docs/PERFORMANCE.md § 6). When the bar is
## wider than the screen, it uses the next smaller layout of `LAYOUTS`.

const BLINK_PERIOD: float = 0.5
## Layouts from the widest to the narrowest: sizes of the icons and gauges, space between the
## groups and margins of the items.
const LAYOUTS: Array[Dictionary] = [
	{"icon": 28, "gauge": 58, "gap": 10, "margin": 6},
	{"icon": 24, "gauge": 44, "gap": 8, "margin": 3},
	{"icon": 20, "gauge": 32, "gap": 6, "margin": 2},
	{"icon": 16, "gauge": 24, "gap": 4, "margin": 0},
]
const GAUGE_HEIGHT: int = 8
## Space above and below the items in the frame of a group.
const GROUP_MARGIN: float = 3.0
## Space added to the icon of a prominent group.
const PROMINENT_ICON: int = 6
## Scale of the pop of a resource that is gained.
const POP_SCALE: float = 1.15

var _game: Main
## Per resource identifier: `{"label", "gauge", "icon", "item", "frame", "alerts", "prominent"}`.
var _items: Dictionary = {}
## Frames of the groups by identifier (`""`: the resources without a group), left to right.
var _groups: Dictionary = {}
var _layout: int = 0
var _population: Label
## `true` when no group of the packs says which shortages alert.
var _alerts_by_default: bool = false
var _row: HBoxContainer = HBoxContainer.new()
var _blinks: Dictionary = {}
## Per resource identifier, the stock shown (it counts up to a gain, T1.42) and its tween.
var _values: Dictionary = {}
var _counts: Dictionary = {}


func _ready() -> void:
	add_child(_row)
	# Only the groups are framed; the shelter shows, and is dragged, between them.
	add_theme_stylebox_override("panel", StyleBoxEmpty.new())
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row.minimum_size_changed.connect(_fit, CONNECT_DEFERRED)
	get_viewport().size_changed.connect(_fit)
	GameEvents.snapshot_received.connect(_on_changes)
	GameEvents.changes_received.connect(_on_changes)


## Builds the groups of `game.content`, one item per resource shown in the HUD, and the
## population.
func setup(game: Main) -> void:
	_game = game
	var groups: Array = game.content.definitions.get("hud_groups", [])
	var known: Array = groups.map(func(group: Dictionary) -> String: return group.get("id", ""))
	var shown: Dictionary = {}
	for resource: Dictionary in game.content.resource_defs():
		if resource.get("shown_in_hud", false):
			var group: Variant = resource.get("hud_group")
			var id: String = group if group is String and known.has(group) else ""
			var members: Array = shown.get_or_add(id, [])
			members.append(resource)
	_alerts_by_default = not groups.any(
		func(group: Dictionary) -> bool: return group.get("alert_on_empty", false)
	)
	# The groups of the definitions are already in the order of the bar.
	for group: Dictionary in groups:
		var grouped: Array = shown.get(group.get("id", ""), [])
		_add_group(group, grouped)
	var ungrouped: Array = shown.get("", [])
	_add_group({}, ungrouped)
	_population = UiStyle.label("")
	_population.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	var frame: PanelContainer = _group_panel(false)
	frame.add_child(_population)
	_row.add_child(frame)
	_apply_layout(0)
	_fit()


## Identifiers of the groups shown, left to right (`""`: ungrouped), for the tests.
func group_ids() -> Array:
	return _groups.keys()


## The frame of group `group`, or `null` (for the tests).
func group_frame(group: String) -> Control:
	return _groups.get(group)


## Resources of group `group`, left to right (for the tests).
func group_resources(group: String) -> Array:
	var result: Array = []
	for id: String in _items:
		var frame: Control = _items[id]["frame"]
		if frame.get_parent().get_parent() == group_frame(group):
			result.append(id)
	return result


## Index in `LAYOUTS` of the layout used (for the tests).
func layout() -> int:
	return _layout


## Text shown for `resource` (for the tests).
func shown_text(resource: String) -> String:
	var item: Dictionary = _items.get(resource, {})
	var label: Label = item.get("label")
	return label.text if label != null else ""


## Text of the population (for the tests).
func population_text() -> String:
	return _population.text


## `true` if `resource` is shown as a shortage.
func is_alert(resource: String) -> bool:
	return _blinks.has(resource)


## Adds the frame of `group` (`{}`: the resources without one) with `resources`, if any.
func _add_group(group: Dictionary, resources: Array) -> void:
	if resources.is_empty():
		return
	resources.sort_custom(_comes_before)
	var prominent: bool = group.get("prominent", false)
	var key: String = group.get("name_key", "ui.hud.group_other")
	var frame: PanelContainer = _group_panel(prominent)
	frame.tooltip_text = key
	frame.gui_input.connect(_on_group_input.bind(key))
	var items: HBoxContainer = HBoxContainer.new()
	items.add_theme_constant_override("separation", 0)
	items.mouse_filter = Control.MOUSE_FILTER_PASS
	frame.add_child(items)
	_row.add_child(frame)
	_groups[group.get("id", "")] = frame
	for resource: Dictionary in resources:
		_add_item(resource, group, items)


static func _comes_before(first: Dictionary, second: Dictionary) -> bool:
	var a: int = first.get("hud_order", 0)
	var b: int = second.get("hud_order", 0)
	if a != b:
		return a < b
	return str(first.get("id", "")) < str(second.get("id", ""))


func _group_panel(prominent: bool) -> PanelContainer:
	var frame: PanelContainer = PanelContainer.new()
	var style: StyleBoxFlat = UiStyle.flat(UiStyle.PANEL_COLOR, 10)
	style.border_color = UiStyle.ACCENT if prominent else UiStyle.PANEL_BORDER
	style.set_border_width_all(2)
	style.set_content_margin_all(GROUP_MARGIN)
	frame.add_theme_stylebox_override("panel", style)
	return frame


func _add_item(resource: Dictionary, group: Dictionary, row: HBoxContainer) -> void:
	var prominent: bool = group.get("prominent", false)
	var item: HBoxContainer = HBoxContainer.new()
	var icon: TextureRect = TextureRect.new()
	icon.texture = _game.content.icon(resource)
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	item.add_child(icon)
	var column: VBoxContainer = VBoxContainer.new()
	column.alignment = BoxContainer.ALIGNMENT_CENTER
	var label: Label = UiStyle.label("")
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	if prominent:
		label.add_theme_color_override("font_color", UiStyle.ACCENT)
	column.add_child(label)
	var gauge: ProgressBar = ProgressBar.new()
	gauge.show_percentage = false
	column.add_child(gauge)
	item.add_child(column)
	var frame: PanelContainer = PanelContainer.new()
	frame.add_child(item)
	frame.custom_minimum_size = UiStyle.MIN_BUTTON
	var key: String = resource.get("name_key", "")
	frame.tooltip_text = key
	# What a mouse reads on hover, a tap shows.
	frame.gui_input.connect(_on_item_input.bind(resource, group.get("name_key", "")))
	row.add_child(frame)
	var id: String = resource.get("id", "")
	_items[id] = {
		"label": label,
		"gauge": gauge,
		"icon": icon,
		"item": item,
		"frame": frame,
		"alerts": group.get("alert_on_empty", false) or _alerts_by_default and not _is_reserve(id),
		"prominent": prominent,
	}


## A medkit, an anti-rad or an accelerator: an empty reserve is not a shortage.
func _is_reserve(id: String) -> bool:
	var accelerator: Variant = _game.content.rules.get("accelerator")
	if accelerator is Dictionary:
		var speeding: Dictionary = accelerator
		if id == speeding.get("resource"):
			return true
	var healing: Variant = _game.content.rules.get("healing")
	if not healing is Dictionary:
		return false
	var rules: Dictionary = healing
	return id == rules.get("medkit_resource") or id == rules.get("antirad_resource")


func _on_item_input(event: InputEvent, resource: Dictionary, group_key: String) -> void:
	if not _is_tap(event):
		return
	var text: String = _game.content.display_name(resource)
	if not group_key.is_empty():
		text = tr("ui.hud.resource_in_group") % [text, tr(group_key)]
	_game.feed().push(text)


func _on_group_input(event: InputEvent, key: String) -> void:
	if _is_tap(event):
		_game.feed().push(tr(key))


static func _is_tap(event: InputEvent) -> bool:
	if not event is InputEventMouseButton:
		return false
	var button: InputEventMouseButton = event
	return button.button_index == MOUSE_BUTTON_LEFT and button.pressed


## Uses the widest layout that fits the screen.
func _fit() -> void:
	if _items.is_empty() and _population == null:
		return
	var available: float = get_viewport_rect().size.x - 2.0 * position.x
	var index: int = 0
	_apply_layout(index)
	while index < LAYOUTS.size() - 1 and _row.get_combined_minimum_size().x > available:
		index += 1
		_apply_layout(index)
	reset_size()


func _apply_layout(index: int) -> void:
	_layout = index
	var sizes: Dictionary = LAYOUTS[index]
	var gap: int = sizes["gap"]
	_row.add_theme_constant_override("separation", gap)
	var margin: int = sizes["margin"]
	for id: String in _items:
		var item: Dictionary = _items[id]
		var side: int = sizes["icon"]
		if item["prominent"]:
			side += PROMINENT_ICON
		var icon: TextureRect = item["icon"]
		icon.custom_minimum_size = Vector2(side, side)
		var gauge: ProgressBar = item["gauge"]
		var width: int = sizes["gauge"]
		gauge.custom_minimum_size = Vector2(width, GAUGE_HEIGHT)
		var box: HBoxContainer = item["item"]
		box.add_theme_constant_override("separation", mini(margin, 4))
		var frame: PanelContainer = item["frame"]
		frame.add_theme_stylebox_override("panel", _frame_style(_blinks.has(id), margin))


## The frame of `resource`, to tap it (for the tests).
func item_frame(resource: String) -> Control:
	var item: Dictionary = _items.get(resource, {})
	return item.get("frame")


func _on_changes(_changes: Dictionary) -> void:
	if _game == null:
		return
	var store: SnapshotStore = _game.store
	for id: String in _items:
		var item: Dictionary = _items[id]
		_show_resource(id, item, store.stock(id), store.capacity(id))
	var population: int = store.header.get("population", 0)
	var capacity: int = store.header.get("population_capacity", 0)
	_set_text(_population, tr("ui.hud.population") % [population, capacity])


func _show_resource(id: String, item: Dictionary, stock: float, capacity: float) -> void:
	var limited: bool = capacity >= 0.0
	var gauge: ProgressBar = item["gauge"]
	gauge.visible = limited and not item["prominent"]
	if limited:
		gauge.max_value = maxf(capacity, 1.0)
	item["capacity"] = capacity
	_count_to(id, stock)
	var alerts: bool = item["alerts"]
	_set_alert(id, item, alerts and limited and stock <= 0.0)


## A gain of at least one unit counts up with a pop; a spending is shown at once.
func _count_to(id: String, stock: float) -> void:
	var target: float = _values.get(id, [stock, stock])[1]
	var shown: float = _values.get(id, [stock, stock])[0]
	var count: Tween = _counts.get(id)
	if is_equal_approx(stock, target) and count != null and count.is_running():
		return
	var gain: bool = _values.has(id) and floori(stock) > floori(target) and not Motion.reduced
	_values[id] = [shown, stock]
	if count != null:
		count.kill()
	if not gain:
		_show_value(stock, id)
		return
	count = create_tween()
	count.tween_method(_show_value.bind(id), shown, stock, Motion.COUNT)
	_counts[id] = count
	pop(id)


## Screen position of the icon of `resource`, or `Vector2.INF` if the bar does not show it.
func icon_position(resource: String) -> Vector2:
	var item: Dictionary = _items.get(resource, {})
	var icon: TextureRect = item.get("icon")
	if icon == null or not is_visible_in_tree():
		return Vector2.INF
	return icon.get_global_rect().get_center()


## The item of `resource` swells for a moment (a gain, or a flying icon that lands, R.49).
func pop(resource: String) -> void:
	var item: Dictionary = _items.get(resource, {})
	if item.is_empty() or Motion.reduced:
		return
	var node: Control = item["item"]
	node.pivot_offset = node.size / 2.0
	var swell: Tween = node.create_tween()
	swell.tween_property(node, "scale", Vector2.ONE * POP_SCALE, 0.12)
	swell.tween_property(node, "scale", Vector2.ONE, 0.25)


func _show_value(value: float, id: String) -> void:
	var item: Dictionary = _items[id]
	var label: Label = item["label"]
	var gauge: ProgressBar = item["gauge"]
	var capacity: float = item["capacity"]
	_values[id][0] = value
	if capacity >= 0.0:
		var held: String = NumberFormat.integer(floori(value))
		var most: String = NumberFormat.integer(floori(capacity))
		_set_text(label, tr("ui.hud.stock_of") % [held, most])
		gauge.value = value
	else:
		_set_text(label, NumberFormat.integer(floori(value)))


func _set_alert(id: String, item: Dictionary, alert: bool) -> void:
	if alert == _blinks.has(id):
		return
	var label: Label = item["label"]
	var node: Control = item["item"]
	var frame: PanelContainer = item["frame"]
	var margin: int = LAYOUTS[_layout]["margin"]
	frame.add_theme_stylebox_override("panel", _frame_style(alert, margin))
	if alert:
		label.add_theme_color_override("font_color", UiStyle.ALERT)
		var tween: Tween = create_tween().set_loops()
		tween.tween_property(node, "modulate:a", 0.35, BLINK_PERIOD)
		tween.tween_property(node, "modulate:a", 1.0, BLINK_PERIOD)
		_blinks[id] = tween
	else:
		var usual: Color = UiStyle.ACCENT if item["prominent"] else UiStyle.TEXT
		label.add_theme_color_override("font_color", usual)
		var tween: Tween = _blinks[id]
		tween.kill()
		_blinks.erase(id)
		node.modulate.a = 1.0


## Frame of a resource: red during a shortage, else invisible (same margins).
func _frame_style(alert: bool, margin: int) -> StyleBoxFlat:
	var style: StyleBoxFlat = UiStyle.flat(Color(UiStyle.ALERT, 0.22 if alert else 0.0), 8)
	style.border_color = Color(UiStyle.ALERT, 1.0 if alert else 0.0)
	style.set_border_width_all(2)
	style.content_margin_left = margin
	style.content_margin_right = margin
	return style


func _set_text(label: Label, text: String) -> void:
	if label.text != text:
		label.text = text
