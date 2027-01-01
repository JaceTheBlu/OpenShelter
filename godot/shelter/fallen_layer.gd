class_name FallenLayer
extends Node2D
## The fallen residents lying on the floor of their room, or of the entrance (T2.16). They are
## revived or removed from the panel of the room. One node draws them all.

const BODY: Color = Color(0.52, 0.55, 0.62)
const SKIN: Color = Color(0.72, 0.66, 0.6)
const OUTLINE: Color = Color(0.05, 0.05, 0.08)
const SPACING: float = 40.0
const FIRST_OFFSET: float = 34.0
const FLOOR_OFFSET: float = 16.0

var _game: Main
var _shelter: ShelterView
## Per fallen identifier, the floor position of its body.
var _bodies: Dictionary = {}


## Binds the layer to `game` and to the view of the rooms, which it follows.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	shelter.rooms_updated.connect(_on_rooms_updated)


## Position of the body of the fallen `id`, `Vector2.INF` if it is not shown (for the tests).
func body_position(id: int) -> Vector2:
	return _bodies.get(id, Vector2.INF)


## Number of bodies shown.
func body_count() -> int:
	return _bodies.size()


func _on_rooms_updated(changes: Dictionary, full: bool) -> void:
	var changed: bool = full
	for key: String in ["fallen", "removed_fallen", "rooms", "removed_rooms"]:
		var entries: Array = changes.get(key, [])
		changed = changed or not entries.is_empty()
	if changed:
		_place_bodies()


func _place_bodies() -> void:
	_bodies.clear()
	var taken: Dictionary = {}
	var ids: Array = _game.store.fallen.keys()
	ids.sort()
	for id: int in ids:
		var fallen: Dictionary = _game.store.fallen[id]
		# Those who fell outside are shown with their expedition or team.
		if fallen.get("away") != null:
			continue
		var place: Variant = fallen.get("place")
		var room_id: int = place if place is int else _entrance_id()
		var room: RoomView = _shelter.room_view(room_id)
		if room == null:
			continue
		var index: int = taken.get(room_id, 0)
		taken[room_id] = index + 1
		var columns: int = maxi(floori((room.size.x - FIRST_OFFSET) / SPACING), 1)
		var x: float = room.position.x + FIRST_OFFSET + SPACING * (index % columns)
		_bodies[id] = Vector2(x, room.position.y + room.size.y - FLOOR_OFFSET)
	queue_redraw()


func _entrance_id() -> int:
	for room: Dictionary in _game.store.rooms.values():
		var def_id: String = room.get("def", "")
		if _game.content.room_def(def_id).get("category", "") == "entrance":
			return room.get("id", -1)
	return -1


func _draw() -> void:
	for id: int in _bodies:
		var at: Vector2 = _bodies[id]
		draw_rect(Rect2(at + Vector2(-13, -11), Vector2(24, 12)), OUTLINE)
		draw_rect(Rect2(at + Vector2(-11.5, -9.5), Vector2(21, 9)), BODY)
		draw_circle(at + Vector2(-19, -6), 7.5, OUTLINE)
		draw_circle(at + Vector2(-19, -6), 6.0, SKIN)
		draw_line(at + Vector2(10, -5), at + Vector2(19, -2), BODY.darkened(0.4), 5.0)
