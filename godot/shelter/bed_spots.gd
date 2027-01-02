class_name BedSpots
extends RefCounted
## Where the beds painted in the rooms are (docs/ROADMAP.md R.52), read from
## `res://effects/room_beds.json`: per room type, level and width in modules, the places of the
## beds, in pixels from the top left corner of the room. A level without an entry takes the one
## below it; a width without an entry repeats the beds of one module. A room type without an
## entry has no painted bed. Display only; `tools/room_art.py` writes the file from its
## drawings.

const FILE: String = "res://effects/room_beds.json"
const MODULE_WIDTH: float = 192.0

static var _rooms: Dictionary = {}


## The places of the beds of a room of type `def_id`, `level` and `modules` modules, the lowest
## ones first.
static func in_room(def_id: String, level: int, modules: int) -> Array[Vector2]:
	var levels: Dictionary = _all().get(def_id, {})
	var widths: Dictionary = {}
	for at: int in range(level, 0, -1):
		if levels.has(str(at)):
			widths = levels[str(at)]
			break
	var width: String = str(modules)
	var repeats: int = 1
	if not widths.has(width):
		width = "1"
		repeats = modules
	var spots: Array[Vector2] = []
	var beds: Array = widths.get(width, [])
	for bed: Array in beds:
		var x: float = bed[0]
		var y: float = bed[1]
		for module: int in repeats:
			spots.append(Vector2(x + module * MODULE_WIDTH, y))
	return spots


static func _all() -> Dictionary:
	if _rooms.is_empty():
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(FILE))
		if parsed is Dictionary:
			var file: Dictionary = parsed
			_rooms = file.get("rooms", {})
	return _rooms
