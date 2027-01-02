class_name BedSpots
extends RefCounted
## Where the beds painted in the rooms are (docs/ROADMAP.md R.52), read from
## `res://effects/room_beds.json`: per room type, the places of one module, in pixels from its
## top left corner. A room type without an entry has no painted bed. Display only; the file
## follows the drawings of `tools/art.py` (a test compares them).

const FILE: String = "res://effects/room_beds.json"
const MODULE_WIDTH: float = 192.0

static var _rooms: Dictionary = {}


## The places of the beds of a room of type `def_id` and `modules` modules: the first bed of
## every module, then the second ones…
static func in_room(def_id: String, modules: int) -> Array[Vector2]:
	var beds: Array = _all().get(def_id, [])
	var spots: Array[Vector2] = []
	for bed: Array in beds:
		var x: float = bed[0]
		var y: float = bed[1]
		for module: int in modules:
			spots.append(Vector2(x + module * MODULE_WIDTH, y))
	return spots


static func _all() -> Dictionary:
	if _rooms.is_empty():
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(FILE))
		if parsed is Dictionary:
			var file: Dictionary = parsed
			_rooms = file.get("rooms", {})
	return _rooms
