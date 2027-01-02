class_name RobotsScreen
extends ListScreen
## The service robots (docs/ROADMAP.md T5.17): health, place, and the actions that the core
## accepts (`robot_status`): choose the floor, send outside, call back, repair.

const ACTION: Vector2 = Vector2(150, 56)

## Per robot, its last `robot_status`.
var _status: Dictionary = {}


func _init() -> void:
	super()
	_title.text = "ui.robots.title"
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_ALWAYS


## Opens the robots of `game` in `screens`.
func show_robots(game: Main, screens: ScreenManager) -> void:
	_open(game, screens)


## Opens the choice of the floor of the robot `robot`.
func choose_floor(robot: int) -> RobotFloorDialog:
	var dialog: RobotFloorDialog = RobotFloorDialog.new()
	dialog.show_for(_game, _screens, robot)
	return dialog


## Sends the command `type` (`send_robot`, `recall_robot`, `repair_robot`) for `robot`.
func order(type: String, robot: int) -> void:
	_game.send_command({"type": type, "robot": robot})


func _refresh() -> void:
	var ids: Array = _game.store.robots.keys()
	ids.sort()
	for id: int in ids:
		var status: Variant = _game.ask("robot_status", {"robot": id})
		_status[id] = status if status is Dictionary else {}
	_list.show_cards(ids, _signature, _card)
	if ids.is_empty():
		_list.add_child(EmptyState.new(tr("ui.robots.empty"), tr("ui.empty.robots_hint")))


func _status_of(id: int) -> Dictionary:
	return _status.get(id, {})


func _robot(id: int) -> Dictionary:
	return _game.store.robots.get(id, {})


func _signature(id: int) -> String:
	return "%s %s %s" % [_line(id), _health(id), _actions_of(id)]


func _line(id: int) -> String:
	var returns: Variant = _status_of(id).get("returns_in_ms")
	var ms: int = returns if returns is int else 0
	return RobotFormat.state_line(_robot(id), ms)


func _health(id: int) -> String:
	var health: float = _robot(id).get("health", 0.0)
	var most: float = _status_of(id).get("max_health", 0.0)
	return tr("ui.robots.health") % [ceili(health), ceili(most)]


## The actions shown for a robot: `[[type, enabled]]`.
func _actions_of(id: int) -> Array:
	var status: Dictionary = _status_of(id)
	var place: String = _robot(id).get("place", "")
	match place:
		"broken":
			return [["repair_robot", status.get("repair") == null]]
		"exploring":
			return [["recall_robot", status.get("recall") == null]]
		"returning":
			return []
	var floors: Array = status.get("floors", [])
	return [
		["place_robot", not floors.is_empty() or status.get("store") == null],
		["send_robot", status.get("explores", false) and status.get("send") == null],
	]


func _card(id: int) -> PanelContainer:
	var content: Content = _game.content
	var def_id: String = _robot(id).get("def", "")
	var def: Dictionary = content.def_of("robots", def_id)
	var lines: Array = [
		ItemFormat.name_label(content, def),
		ItemFormat.text_label(_line(id)),
		ItemFormat.text_label(_health(id), UiStyle.MUTED),
	]
	var buttons: Array = []
	for action: Array in _actions_of(id):
		var type: String = action[0]
		var button: Button = _action_button(type, id)
		button.disabled = not action[1]
		buttons.append(button)
	var picture: TextureRect = ItemFormat.icon_rect(content, def)
	var pack: String = def.get("pack", "")
	picture.texture = content.texture(pack, Content.asset_path(def, "sprite"))
	return ItemFormat.card(picture, lines, buttons)


func _action_button(type: String, id: int) -> Button:
	var keys: Dictionary = {
		"place_robot": "ui.robots.place",
		"send_robot": "ui.robots.send",
		"recall_robot": "ui.robots.recall",
		"repair_robot": "ui.robots.repair",
	}
	var key: String = keys[type]
	var button: Button = UiStyle.button(key, UiStyle.PRIMARY)
	button.custom_minimum_size = ACTION
	if type == "repair_robot":
		var cost: float = _status_of(id).get("repair_cost", 0.0)
		button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		button.text = tr(key) % NumberFormat.integer(ceili(cost))
		ResourceIcon.on_button(button, ResourceIcon.currency(_game.content))
	if type == "place_robot":
		button.pressed.connect(choose_floor.bind(id))
	else:
		button.pressed.connect(order.bind(type, id))
	return button


## A robot that changed is shown at once; the countdowns and what the stocks allow are asked
## at a low frequency.
func _concerns(changes: Dictionary) -> bool:
	var changed: Array = changes.get("robots", [])
	var removed: Array = changes.get("removed_robots", [])
	if not changed.is_empty() or not removed.is_empty():
		return true
	return not _game.store.robots.is_empty() and _is_stale()
