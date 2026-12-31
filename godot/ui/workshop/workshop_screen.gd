class_name WorkshopScreen
extends ListScreen
## A workshop (docs/ROADMAP.md T3.12): its craft with its progress, collection and cancellation,
## then its recipes with their cost and ingredients as "owned / needed" (T1.53) and, when
## `start_craft` would be refused, the reason (`craft_options` of the bridge).

## Time between two readings of the recipes, in seconds.
const PERIOD: float = 0.5

var _room: int = -1
var _since: float = 0.0
## What the list shows, to rebuild it only when it changes.
var _shown: String = ""
## The rows of resources of the recipes shown, updated at each reading.
var _cost_rows: Array[AmountRow] = []
var _status: Label = ItemFormat.text_label("")
var _remaining: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _progress: ProgressBar = ProgressBar.new()
var _collect: Button = UiStyle.button("ui.workshop.collect", UiStyle.PRIMARY)
var _cancel: Button = UiStyle.button("ui.workshop.cancel", UiStyle.DANGER)


func _init() -> void:
	super()
	_progress.show_percentage = false
	_progress.max_value = 1.0
	_progress.custom_minimum_size.y = 12
	_top.add_child(_status)
	_top.add_child(_progress)
	_top.add_child(_remaining)
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	_collect.pressed.connect(collect)
	row.add_child(_collect)
	_cancel.pressed.connect(cancel)
	row.add_child(_cancel)
	var plans: Button = UiStyle.button("ui.plans.open")
	plans.pressed.connect(open_plans)
	row.add_child(plans)
	_top.add_child(row)


func _process(delta: float) -> void:
	_since += delta
	_show_craft()
	if _since >= PERIOD:
		_refresh()


## Opens the workshop `room` of `game` in `screens`.
func show_workshop(game: Main, screens: ScreenManager, room: int) -> void:
	_room = room
	_open(game, screens)


## Starts the recipe `recipe`.
func start(recipe: String) -> void:
	_game.send_command({"type": "start_craft", "room": _room, "recipe": recipe})


## Collects the finished craft.
func collect() -> void:
	_game.send_command({"type": "collect", "room": _room})


## Asks to confirm the cancellation of the craft.
func cancel() -> ConfirmDialog:
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_game.send_command.bind({"type": "cancel_craft", "room": _room}))
	dialog.ask(_screens, tr("ui.workshop.cancel_confirm"))
	return dialog


## Opens the list of the plans.
func open_plans() -> void:
	PlansScreen.new().show_plans(_game, _screens)


## Button `name` (`"collect"` or `"cancel"`) of the craft (for the tests).
func craft_button(name: String) -> Button:
	return _collect if name == "collect" else _cancel


func _refresh() -> void:
	_since = 0.0
	var room: Dictionary = _game.store.rooms.get(_room, {})
	if room.is_empty():
		_close()
		return
	var def_id: String = room.get("def", "")
	var def: Dictionary = _game.content.room_def(def_id)
	_title.text = tr("ui.workshop.title") % _game.content.display_name(def)
	_show_craft()
	var options: Variant = _game.ask("craft_options", {"room": _room})
	var list: Array = options if options is Array else []
	var owned: Dictionary = _owned()
	var signature: String = str([list, owned])
	if signature != _shown:
		_shown = signature
		_cost_rows.clear()
		ItemFormat.clear(_list)
		for option: Dictionary in list:
			_list.add_child(_card(option, owned))
	_show_stocks()


func _show_stocks() -> void:
	for row: AmountRow in _cost_rows:
		for resource: String in row.ids():
			row.show_owned(resource, floori(_game.store.stock(resource)))


## Number of stored items of each type.
func _owned() -> Dictionary:
	var owned: Dictionary = {}
	for entry: Dictionary in _game.store.items.values():
		if entry.get("equipped_by") == null:
			var def: String = entry.get("def", "")
			var count: int = owned.get(def, 0)
			owned[def] = count + 1
	return owned


func _show_craft() -> void:
	var room: Dictionary = _game.store.rooms.get(_room, {})
	var craft: Variant = room.get("craft")
	var busy: bool = craft is Dictionary
	_progress.visible = busy
	_remaining.visible = busy
	_collect.visible = busy
	_cancel.visible = busy
	if not busy:
		_status.text = tr("ui.workshop.idle")
		return
	var made: Dictionary = craft
	var ready: bool = made.get("ready", false)
	var recipe: String = made.get("recipe", "")
	var result: Dictionary = _game.content.equipment.result_of(recipe)
	var key: String = "ui.workshop.ready" if ready else "ui.workshop.making"
	_status.text = tr(key) % _game.content.display_name(result)
	_collect.disabled = not ready
	var entry: Dictionary = _game.store.crafts.get(_room, {})
	var cycle: int = entry.get("cycle_ms", 0)
	var elapsed: int = entry.get("elapsed_ms", 0)
	_progress.value = 1.0 if ready else (float(elapsed) / cycle if cycle > 0 else 0.0)
	_remaining.visible = not ready
	var residents: Array = room.get("residents", [])
	var powered: bool = room.get("powered", true)
	var working: bool = powered and not residents.is_empty()
	if cycle > 0 and working:
		_remaining.text = tr("ui.workshop.remaining") % TimeFormat.duration(cycle - elapsed)
	else:
		_remaining.text = tr("ui.workshop.waiting")


func _card(option: Dictionary, owned: Dictionary) -> PanelContainer:
	var content: Content = _game.content
	var id: String = option.get("recipe", "")
	var recipe: Dictionary = content.equipment.recipe(id)
	var result: Dictionary = content.equipment.result_of(id)
	var lines: Array = [ItemFormat.name_label(content, result)]
	if recipe.get("kind", "") != "theme":
		lines.append(ItemFormat.text_label(ItemFormat.effect(content, result)))
	lines.append(_cost_row(recipe))
	var ingredients: AmountRow = _ingredient_row(recipe, owned)
	if ingredients != null:
		lines.append(ingredients)
	var base_time: int = recipe.get("base_time_ms", 0)
	var duration: String = tr("ui.workshop.duration") % TimeFormat.duration(base_time)
	lines.append(ItemFormat.text_label(duration, UiStyle.MUTED))
	var error: Variant = option.get("error")
	if error is String:
		var why: String = tr("error." + str(error))
		var reason: Label = ItemFormat.text_label(tr("ui.workshop.refused") % why)
		reason.add_theme_color_override("font_color", UiStyle.ALERT)
		lines.append(reason)
	var make: Button = UiStyle.button("ui.workshop.start", UiStyle.PRIMARY)
	make.disabled = error != null
	make.pressed.connect(start.bind(id))
	var icon: TextureRect = ItemFormat.icon_rect(content, result)
	return ItemFormat.card(icon, lines, [make])


## The resources that `recipe` costs.
func _cost_row(recipe: Dictionary) -> AmountRow:
	var row: AmountRow = AmountRow.new(tr("ui.workshop.cost"))
	var cost: Dictionary = recipe.get("cost", {})
	for resource: String in cost:
		var amount: float = cost[resource]
		var name: String = _game.content.display_name(_game.content.resource_def(resource))
		row.add_amount(resource, name, floori(amount))
	_cost_rows.append(row)
	return row


## The items that `recipe` takes (`null` without any).
func _ingredient_row(recipe: Dictionary, owned: Dictionary) -> AmountRow:
	var list: Array = recipe.get("ingredients", [])
	if list.is_empty():
		return null
	var row: AmountRow = AmountRow.new(tr("ui.workshop.ingredients"))
	for ingredient: Dictionary in list:
		var item: String = ingredient.get("item", "")
		var count: int = ingredient.get("count", 0)
		var name: String = _game.content.display_name(_game.content.equipment.item(item))
		row.add_amount(item, name, count)
		var held: int = owned.get(item, 0)
		row.show_owned(item, held)
	return row


func _concerns(changes: Dictionary) -> bool:
	for key: String in ["rooms", "removed_rooms", "items", "removed_items"]:
		var entries: Array = changes.get(key, [])
		if not entries.is_empty():
			return true
	return false
