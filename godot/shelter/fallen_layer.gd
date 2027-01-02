class_name FallenLayer
extends Node2D
## The fallen residents lying on the floor of their room, or of the entrance (T2.16). They are
## revived or removed from the panel of the room. One node draws them all: each one lies on its
## back, in its clothes, and the one who has just fallen lays down (R.58).

const MAT: Color = Color(0.0, 0.0, 0.0, 0.3)
## Time a resident takes to fall, in seconds.
const FALL_TIME: float = 0.7
const SPACING: float = 52.0
const FIRST_OFFSET: float = 44.0
const FLOOR_OFFSET: float = 11.0

var _game: Main
var _shelter: ShelterView
## Per fallen identifier, the floor position of its body.
var _bodies: Dictionary = {}
## Per identifier of those falling, the seconds left.
var _falls: Dictionary = {}
var _painter: ResidentPainter = ResidentPainter.new()
var _pose: ResidentPose = ResidentPose.new()


## Binds the layer to `game` and to the view of the rooms, which it follows.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	shelter.rooms_updated.connect(_on_rooms_updated)
	# In front of those who still fight.
	z_index = 1
	set_process(false)


## Position of the body of the fallen `id`, `Vector2.INF` if it is not shown (for the tests).
func body_position(id: int) -> Vector2:
	return _bodies.get(id, Vector2.INF)


## Number of bodies shown.
func body_count() -> int:
	return _bodies.size()


## `true` while the resident `id` is still falling (for the tests).
func is_falling(id: int) -> bool:
	return _falls.has(id)


func _on_rooms_updated(changes: Dictionary, full: bool) -> void:
	if not full:
		for entry: Dictionary in changes.get("fallen", []):
			var id: int = entry.get("id", -1)
			if not _bodies.has(id) and entry.get("away") == null:
				_falls[id] = FALL_TIME
				set_process(true)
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


func _process(delta: float) -> void:
	for id: int in _falls.keys():
		var left: float = _falls[id] - delta
		_falls[id] = left
		if left <= 0.0:
			_falls.erase(id)
	set_process(not _falls.is_empty())
	queue_redraw()


func _draw() -> void:
	for id: int in _bodies:
		var at: Vector2 = _bodies[id]
		var down: float = 1.0
		if _falls.has(id) and not Motion.calm():
			var left: float = _falls[id]
			down = 1.0 - left / FALL_TIME
		# It gives way first, then lays down.
		var fallen: Dictionary = _game.store.fallen.get(id, {})
		_dress(fallen)
		ResidentPainter.shadow(self, at, 26.0, down)
		var turn: Transform2D = Transform2D(-PI / 2.0 * down * down, Vector2(20, -10) * down)
		draw_set_transform_matrix(Transform2D(0.0, at) * turn)
		_painter.lying = down >= 1.0
		_painter.paint(self, _pose)
	draw_set_transform(Vector2.ZERO)


## Gives the painter the look of the fallen `resident`.
func _dress(resident: Dictionary) -> void:
	var look: Dictionary = resident.get("look", {})
	_painter.outfit = (
		Color.from_string(str(look.get("outfit", "")), ResidentView.DEFAULT_OUTFIT).darkened(0.18)
	)
	_painter.hair = Color.from_string(str(look.get("hair", "")), ResidentView.DEFAULT_HAIR)
	_painter.style = str(look.get("style", ""))
	_painter.beard = look.get("beard", false)
	_painter.female = resident.get("sex", "") == "female"
	_pose.reset(false)
	_pose.eyes = ResidentPose.Eyes.CLOSED
	_pose.hand_near = Vector2(3, -17)
