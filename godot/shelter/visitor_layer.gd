class_name VisitorLayer
extends Node2D
## The rare visitor of the snapshot, in its room (docs/ROADMAP.md T5.18): a hooded traveller
## with a lantern, drawn in code, that the player taps to catch. Catching is decided by the core
## (`catch_visitor`).

## Smallest radius of the area to tap, in units of the shelter (the figure).
const RADIUS: float = 30.0
const FLOOR_OFFSET: float = 14.0
const CLOAK: Color = Color(0.2, 0.52, 0.56)
const CLOAK_DARK: Color = Color(0.11, 0.31, 0.36)
const FACE: Color = Color(0.06, 0.07, 0.1)
const GLOW: Color = Color(1.0, 0.8, 0.35)
const PULSE_RATE: float = 4.0
## Time the visitor takes to slip in by the airlock, in seconds (R.41).
const ENTER_TIME: float = 1.5

var _game: Main
var _shelter: ShelterView
var _room: int = -1
var _time: float = 0.0
var _walk: Tween
var _goal: Vector2


## Binds the layer to `game` and to the view of the rooms, which it follows.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	shelter.rooms_updated.connect(_on_rooms_updated)
	set_process(false)


## Room of the visitor shown, or `-1`.
func visitor_room() -> int:
	return _room


## Middle of the visitor, in the coordinates of the shelter.
func visitor_position() -> Vector2:
	return position + Vector2(0, -RADIUS)


## Catches the visitor if `point` (coordinates of the shelter) is within `radius` of it;
## `true` if the tap was for the visitor.
func try_catch(point: Vector2, radius: float) -> bool:
	if _room < 0 or point.distance_to(visitor_position()) > maxf(radius, RADIUS):
		return false
	_game.send_command({"type": "catch_visitor", "room": _room})
	return true


func _on_rooms_updated(_changes: Dictionary, full: bool) -> void:
	var visitor: Variant = _game.store.header.get("visitor")
	var room: int = -1
	if visitor is Dictionary:
		var values: Dictionary = visitor
		room = values.get("room", -1)
	var view: RoomView = _shelter.room_view(room) if room >= 0 else null
	var appears: bool = _room < 0 and view != null and not full
	_room = room if view != null else -1
	visible = view != null
	set_process(view != null and not Motion.reduced)
	if view != null:
		_show_at(view, appears)
		queue_redraw()


## Puts the visitor in `view`. Appearing on the floor of the entrance, it slips in from outside;
## deeper, it is simply there (its stay is short).
func _show_at(view: RoomView, appears: bool) -> void:
	var at: Vector2 = Vector2(
		view.position.x + view.size.x * 0.68, view.position.y + view.size.y - FLOOR_OFFSET
	)
	if _walk != null and _walk.is_valid():
		if at == _goal:
			return
		_walk.kill()
	_goal = at
	position = at
	if appears and view.position.y == 0.0 and not Motion.reduced:
		position.x = ResidentLayer.OUTSIDE_X
		_walk = create_tween()
		_walk.tween_property(self, "position", at, ENTER_TIME)


func _process(delta: float) -> void:
	_time += delta
	queue_redraw()


func _draw() -> void:
	var pulse: float = 0.5 + 0.5 * sin(_time * PULSE_RATE)
	var middle: Vector2 = Vector2(0, -RADIUS)
	draw_arc(middle, RADIUS + 4.0 * pulse, 0.0, TAU, 40, Color(GLOW, 0.75), 2.5)
	var cloak: PackedVector2Array = [
		Vector2(-14, 0), Vector2(-8, -32), Vector2(8, -32), Vector2(14, 0)
	]
	draw_colored_polygon(cloak, CLOAK)
	draw_line(Vector2(0, -30), Vector2(0, -1), CLOAK_DARK, 3.0)
	draw_circle(Vector2(0, -39), 11.0, CLOAK_DARK)
	draw_circle(Vector2(1, -37), 7.0, FACE)
	draw_circle(Vector2(-1, -38), 1.4, GLOW)
	draw_circle(Vector2(5, -38), 1.4, GLOW)
	# The lantern held out on the side.
	draw_line(Vector2(9, -24), Vector2(21, -20), CLOAK_DARK, 3.0)
	draw_circle(Vector2(21, -13), 8.0 + 2.0 * pulse, Color(GLOW, 0.25))
	draw_rect(Rect2(17, -18, 8, 10), GLOW)
