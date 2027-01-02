class_name AirlockExit
extends Node2D
## The way out of the shelter (docs/ROADMAP.md R.41): the airlock opens in a cliff on the left of
## the grid, onto the open ground where residents leave and arrive. Drawn in code.
##
## Display only, from the incidents of the snapshot: while raiders hit the door, the shutter is
## down and they stand in front of it; once it gives way they go in.

const ROCK: Color = Color(0.38, 0.29, 0.25)
const ROCK_LIGHT: Color = Color(0.52, 0.42, 0.34)
const ROCK_DARK: Color = Color(0.24, 0.18, 0.17)
const GRASS: Color = Color(0.36, 0.5, 0.24)
const CONCRETE: Color = Color(0.62, 0.62, 0.6)
const STEEL: Color = Color(0.45, 0.5, 0.56)
const DARK: Color = Color(0.07, 0.07, 0.09)
const HAZARD: Color = Color(0.95, 0.74, 0.18)
const LAMP: Color = Color(1.0, 0.82, 0.42)
const RAIDER: Color = Color(0.36, 0.12, 0.12)
## Highest point of the cliff, with its grass: the camera can show it under the HUD (R.42).
const TOP: float = -ShelterView.SURFACE_HEIGHT - 8.0
## Top of the doorway.
const LINTEL: float = 52.0
## The doorway, from the outer side of the cliff to the inside of the entrance.
const DOOR_LEFT: float = -24.0
const DOOR_RIGHT: float = 12.0
## Where the raiders stand while the door holds, and where they come from.
const SIEGE_X: float = -46.0
const AWAY_X: float = -210.0
## Time the raiders take to reach the door, or to go through it, in seconds.
const CHARGE_TIME: float = 1.5
const RAIDERS: int = 3

var _game: Main
var _besieged: bool = false
## Raiders drawn: `x` of the first one, `NAN` for none.
var _raiders_x: float = NAN
var _charge: Tween


## Binds the exit to `game` and to the view of the rooms, which it follows.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	shelter.rooms_updated.connect(_on_rooms_updated)


## `true` while raiders hit the door: the shutter is down (for the tests).
func is_besieged() -> bool:
	return _besieged


## `x` of the first raider drawn outside, `NAN` for none (for the tests).
func raiders_x() -> float:
	return _raiders_x


func _on_rooms_updated(_changes: Dictionary, full: bool) -> void:
	var besieged: bool = false
	var inside: bool = false
	for incident: Dictionary in _game.store.incidents.values():
		if incident.get("raid") is Dictionary:
			besieged = besieged or incident.get("at_door", false)
			inside = true
	if besieged == _besieged:
		return
	_besieged = besieged
	var animate: bool = not full and not Motion.reduced
	if besieged:
		_move_raiders(AWAY_X if animate else SIEGE_X, SIEGE_X)
	elif animate and not is_nan(_raiders_x):
		# Through the door, or back where they came from.
		_move_raiders(_raiders_x, DOOR_RIGHT if inside else AWAY_X)
		_charge.tween_callback(_set_raiders.bind(NAN))
	else:
		_set_raiders(NAN)
	queue_redraw()


func _move_raiders(from: float, to: float) -> void:
	if _charge != null and _charge.is_valid():
		_charge.kill()
	_set_raiders(from)
	_charge = create_tween()
	_charge.tween_method(_set_raiders, from, to, CHARGE_TIME)


func _set_raiders(x: float) -> void:
	_raiders_x = x
	queue_redraw()


func _draw() -> void:
	var ground: float = ShelterView.OUTSIDE_GROUND
	_draw_cliff(ground)
	_draw_doorway(ground)
	_draw_path(ground)
	if not is_nan(_raiders_x):
		for index: int in RAIDERS:
			_draw_raider(Vector2(_raiders_x - index * 24.0, ground))


## The rock face that holds the door, with grass on top.
func _draw_cliff(ground: float) -> void:
	var top: float = -ShelterView.SURFACE_HEIGHT
	var face: PackedVector2Array = [
		Vector2(2, top),
		Vector2(-30, top + 2),
		Vector2(-46, 10),
		Vector2(-34, 28),
		Vector2(-52, LINTEL - 6),
		Vector2(-40, ground),
		Vector2(2, ground),
	]
	draw_colored_polygon(face, ROCK)
	draw_polyline(face.slice(1, 6), ROCK_LIGHT, 3.0)
	for crack: Vector2 in [Vector2(-30, 4), Vector2(-40, 24), Vector2(-18, 30)]:
		draw_line(crack, crack + Vector2(12, 5), ROCK_DARK, 2.0)
	draw_line(Vector2(-31, top + 1), Vector2(2, top), GRASS, 6.0)
	for tuft: float in [-28.0, -16.0, -3.0]:
		draw_line(Vector2(tuft, top), Vector2(tuft - 3, top - 7), GRASS, 2.0)


## A square doorway: concrete frame and awning, a lamp, and the shutter rolled up or down.
func _draw_doorway(ground: float) -> void:
	var width: float = DOOR_RIGHT - DOOR_LEFT
	var opening: Rect2 = Rect2(DOOR_LEFT, LINTEL, width, ground - LINTEL)
	draw_rect(opening, DARK)
	draw_rect(Rect2(DOOR_LEFT - 5, LINTEL, 5, ground - LINTEL), CONCRETE)
	draw_rect(Rect2(DOOR_LEFT - 18, LINTEL - 9, width + 22, 9), CONCRETE)
	draw_rect(Rect2(DOOR_LEFT - 18, LINTEL - 9, width + 22, 3), CONCRETE.lightened(0.3))
	var shutter: float = ground - LINTEL if _besieged else 9.0
	draw_rect(Rect2(DOOR_LEFT, LINTEL, width, shutter), STEEL)
	var slat: float = LINTEL + 4.0
	while slat < LINTEL + shutter:
		draw_line(Vector2(DOOR_LEFT, slat), Vector2(DOOR_RIGHT, slat), STEEL.darkened(0.35), 1.5)
		slat += 7.0
	for index: int in 4:
		var x: float = DOOR_LEFT + index * 10.0
		draw_line(Vector2(x, LINTEL - 1), Vector2(x + 5, LINTEL - 8), HAZARD, 3.0)
	var lamp: Vector2 = Vector2(DOOR_LEFT - 13, LINTEL + 7)
	draw_circle(lamp, 11.0, Color(LAMP, 0.25))
	draw_circle(lamp, 4.0, LAMP)


## A concrete step at the door and stepping stones leading away, by a marker post.
func _draw_path(ground: float) -> void:
	draw_rect(Rect2(DOOR_LEFT - 12, ground, -DOOR_LEFT + 12, 5), CONCRETE.darkened(0.15))
	var x: float = -60.0
	while x > -260.0:
		draw_rect(Rect2(x, ground + 1, 18, 4), CONCRETE.darkened(0.3))
		x -= 34.0
	var post: Vector2 = Vector2(-182, ground)
	draw_line(post, post + Vector2(0, -34), ROCK_DARK, 4.0)
	draw_rect(Rect2(post + Vector2(-9, -44), Vector2(18, 11)), HAZARD)
	draw_line(post + Vector2(-5, -38), post + Vector2(5, -38), DARK, 2.0)


## A hooded raider with a club, looking at the door.
func _draw_raider(at: Vector2) -> void:
	var body: PackedVector2Array = [
		at + Vector2(-9, 0), at + Vector2(-8, -28), at + Vector2(8, -28), at + Vector2(9, 0)
	]
	draw_colored_polygon(body, RAIDER)
	draw_circle(at + Vector2(0, -34), 8.0, RAIDER.darkened(0.3))
	draw_circle(at + Vector2(3, -34), 4.5, DARK)
	draw_circle(at + Vector2(5, -35), 1.2, LAMP)
	draw_line(at + Vector2(3, -20), at + Vector2(15, -34), ROCK_LIGHT, 4.0)
