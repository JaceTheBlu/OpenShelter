class_name ResourceBar
extends PanelContainer
## Bar of the resources at the top of the screen: stock and capacity of each resource shown in
## the HUD (`shown_in_hud`), and the population (docs/ROADMAP.md T1.21).
##
## A limited resource at 0 (a shortage, GAME_RULES § 2.4) is shown in red and blinks, except
## the medkits, anti-rads and accelerators. Labels are
## rewritten only when their text changes (docs/PERFORMANCE.md § 6).

const ICON_SIZE: Vector2 = Vector2(28, 28)
const GAUGE_SIZE: Vector2 = Vector2(58, 8)
const BLINK_PERIOD: float = 0.5
## Space above and below the items in the panel of the bar.
const PANEL_MARGIN: float = 6.0
## Scale of the pop of a resource that is gained.
const POP_SCALE: float = 1.15

var _game: Main
## Per resource identifier: `{"label": Label, "gauge": ProgressBar, "item": Control}`.
var _items: Dictionary = {}
var _population: Label
var _row: HBoxContainer = HBoxContainer.new()
var _blinks: Dictionary = {}
## Per resource identifier, the stock shown (it counts up to a gain, T1.42) and its tween.
var _values: Dictionary = {}
var _counts: Dictionary = {}


func _ready() -> void:
	_row.add_theme_constant_override("separation", 4)
	add_child(_row)
	# Low enough to stay above the game time under it, at every text size (R.08).
	var style: StyleBox = get_theme_stylebox("panel").duplicate()
	style.content_margin_top = PANEL_MARGIN
	style.content_margin_bottom = PANEL_MARGIN
	add_theme_stylebox_override("panel", style)
	GameEvents.snapshot_received.connect(_on_changes)
	GameEvents.changes_received.connect(_on_changes)


## Builds one item per resource of `game.content` shown in the HUD, and the population.
func setup(game: Main) -> void:
	_game = game
	for resource: Dictionary in game.content.resource_defs():
		var shown: bool = resource.get("shown_in_hud", false)
		if shown:
			_add_item(resource)
	_population = UiStyle.label("")
	_population.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_row.add_child(_population)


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


func _add_item(resource: Dictionary) -> void:
	var item: HBoxContainer = HBoxContainer.new()
	item.tooltip_text = _game.content.display_name(resource)
	var icon: TextureRect = TextureRect.new()
	icon.texture = _game.content.icon(resource)
	icon.custom_minimum_size = ICON_SIZE
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	item.add_child(icon)
	var column: VBoxContainer = VBoxContainer.new()
	var label: Label = UiStyle.label("")
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	column.add_child(label)
	var gauge: ProgressBar = ProgressBar.new()
	gauge.show_percentage = false
	gauge.custom_minimum_size = GAUGE_SIZE
	column.add_child(gauge)
	item.add_child(column)
	var frame: PanelContainer = PanelContainer.new()
	frame.add_theme_stylebox_override("panel", _frame_style(false))
	frame.add_child(item)
	frame.custom_minimum_size = UiStyle.MIN_BUTTON
	# What a mouse reads on hover, a tap shows.
	frame.gui_input.connect(_on_item_input.bind(resource))
	_row.add_child(frame)
	var id: String = resource.get("id", "")
	_items[id] = {"label": label, "gauge": gauge, "item": item, "frame": frame}


func _on_item_input(event: InputEvent, resource: Dictionary) -> void:
	if not event is InputEventMouseButton:
		return
	var button: InputEventMouseButton = event
	if button.button_index == MOUSE_BUTTON_LEFT and button.pressed:
		_game.feed().push(_game.content.display_name(resource))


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
	gauge.visible = limited
	if limited:
		gauge.max_value = maxf(capacity, 1.0)
	item["capacity"] = capacity
	_count_to(id, stock)
	_set_alert(id, item, limited and stock <= 0.0 and not _is_reserve(id))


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
	var item: Dictionary = _items[id]
	var node: Control = item["item"]
	node.pivot_offset = node.size / 2.0
	var pop: Tween = node.create_tween()
	pop.tween_property(node, "scale", Vector2.ONE * POP_SCALE, 0.12)
	pop.tween_property(node, "scale", Vector2.ONE, 0.25)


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
	frame.add_theme_stylebox_override("panel", _frame_style(alert))
	if alert:
		label.add_theme_color_override("font_color", UiStyle.ALERT)
		var tween: Tween = create_tween().set_loops()
		tween.tween_property(node, "modulate:a", 0.35, BLINK_PERIOD)
		tween.tween_property(node, "modulate:a", 1.0, BLINK_PERIOD)
		_blinks[id] = tween
	else:
		label.add_theme_color_override("font_color", UiStyle.TEXT)
		var tween: Tween = _blinks[id]
		tween.kill()
		_blinks.erase(id)
		node.modulate.a = 1.0


## Frame of a resource: red during a shortage, else invisible (same margins).
func _frame_style(alert: bool) -> StyleBoxFlat:
	var style: StyleBoxFlat = UiStyle.flat(Color(UiStyle.ALERT, 0.22 if alert else 0.0), 8)
	style.border_color = Color(UiStyle.ALERT, 1.0 if alert else 0.0)
	style.set_border_width_all(2)
	style.content_margin_left = 6
	style.content_margin_right = 6
	return style


func _set_text(label: Label, text: String) -> void:
	if label.text != text:
		label.text = text
