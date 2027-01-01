class_name RobotFormat
extends RefCounted
## Texts of the service robots (docs/ROADMAP.md T5.17), from the snapshots and the definitions.


## Translated name of the robot `id`.
static func name_of(game: Main, id: int) -> String:
	var robot: Dictionary = game.store.robots.get(id, {})
	var def_id: String = robot.get("def", "")
	return game.content.display_name(game.content.def_of("robots", def_id))


## Where the robot is and what it does; `returns_in_ms` is the one of `robot_status`.
static func state_line(robot: Dictionary, returns_in_ms: int) -> String:
	var place: String = robot.get("place", "")
	var text: String = TranslationServer.translate("ui.robots." + place)
	var cells: float = robot.get("cells", 0.0) if robot.get("cells") != null else 0.0
	match place:
		"floor":
			var floor_index: int = robot.get("floor", 0)
			return text % (floor_index + 1)
		"exploring":
			var found: String = NumberFormat.integer(floori(cells))
			return text % [robot.get("rounds", 0), found]
		"returning":
			var carried: String = NumberFormat.integer(floori(cells))
			return text % [TimeFormat.duration(returns_in_ms), carried]
	return text
