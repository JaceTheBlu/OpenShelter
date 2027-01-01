class_name RobotFloorDialog
extends ListScreen
## Choice of the floor served by a robot (docs/ROADMAP.md T5.17): the floors that the core
## accepts (`robot_status`), and storing the robot.

const FLOOR_BUTTON: Vector2 = Vector2(120, 56)

var _robot: int = -1


## Opens the floors of the robot `robot`.
func show_for(game: Main, screens: ScreenManager, robot: int) -> void:
	_robot = robot
	_open(game, screens)


## Places the robot on `floor_index` (`-1`: stores it), and closes the dialog if accepted.
func choose(floor_index: int) -> void:
	var at: Variant = null if floor_index < 0 else floor_index
	if _game.send_command({"type": "place_robot", "robot": _robot, "floor": at}):
		_close()


func _refresh() -> void:
	_title.text = tr("ui.robots.floor_title") % RobotFormat.name_of(_game, _robot)
	ItemFormat.clear(_list)
	var status: Variant = _game.ask("robot_status", {"robot": _robot})
	if not status is Dictionary:
		return
	var values: Dictionary = status
	var grid: HFlowContainer = HFlowContainer.new()
	grid.add_theme_constant_override("h_separation", 10)
	grid.add_theme_constant_override("v_separation", 10)
	if values.get("store") == null:
		grid.add_child(_button(tr("ui.robots.store"), -1))
	for floor_index: int in values.get("floors", []):
		grid.add_child(_button(tr("ui.robots.floor_button") % (floor_index + 1), floor_index))
	_list.add_child(grid)


func _button(text: String, floor_index: int) -> Button:
	var button: Button = UiStyle.button(text, UiStyle.PRIMARY if floor_index < 0 else &"")
	button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	button.custom_minimum_size = FLOOR_BUTTON
	button.pressed.connect(choose.bind(floor_index))
	return button
