class_name AirlockExit
extends Node2D
## The way out of the shelter (docs/ROADMAP.md R.41): the airlock opens in a cliff on the left of
## the grid, onto the open ground where residents leave and arrive. Drawn in code.
##
## Display only, from the incidents of the snapshot: while raiders hit the door, the shutter is
## down and they bang on it; it shakes, takes dents and shows its health. Once it gives way
## they go in, through the torn shutter (R.58).

const ROCK: Color = Color(0.38, 0.29, 0.25)
const ROCK_LIGHT: Color = Color(0.52, 0.42, 0.34)
const ROCK_DARK: Color = Color(0.24, 0.18, 0.17)
const GRASS: Color = Color(0.36, 0.5, 0.24)
const CONCRETE: Color = Color(0.62, 0.62, 0.6)
const STEEL: Color = Color(0.45, 0.5, 0.56)
const DARK: Color = Color(0.07, 0.07, 0.09)
const HAZARD: Color = Color(0.95, 0.74, 0.18)
const LAMP: Color = Color(1.0, 0.82, 0.42)
const DOOR_HEALTH: Color = Color(0.75, 0.8, 0.9)
const DENT: Color = Color(0.22, 0.24, 0.28)
## Duration of a blow on the door, in seconds.
const BANG_TIME: float = 0.55
## Places of the dents, in the order they show, from the top left of the doorway.
const DENTS: Array[Vector2] = [
	Vector2(25, 38),
	Vector2(12, 22),
	Vector2(28, 14),
	Vector2(8, 48),
	Vector2(22, 54),
	Vector2(16, 9)
]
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
## Room between two raiders, in pixels.
const SPACING: float = 26.0

var _game: Main
var _besieged: bool = false
## Raiders drawn: `x` of the first one, `NAN` for none.
var _raiders_x: float = NAN
var _charge: Tween
## Health of the door from 0 to 1, and raid inside with the door broken.
var _door: float = 1.0
var _broken: bool = false
## Seconds left of the blow on the door, and number of blows.
var _bang: float = 0.0
var _time: float = 0.0
var _kind: String = FoePainter.RAIDER


## Binds the exit to `game` and to the view of the rooms, which it follows.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	shelter.rooms_updated.connect(_on_rooms_updated)
	set_process(false)


## `true` while raiders hit the door: the shutter is down (for the tests).
func is_besieged() -> bool:
	return _besieged


## `x` of the first raider drawn outside, `NAN` for none (for the tests).
func raiders_x() -> float:
	return _raiders_x


## Health of the door shown, from 0 to 1 (for the tests).
func door_ratio() -> float:
	return _door


## `true` once the raiders inside have torn the door down (for the tests).
func is_broken() -> bool:
	return _broken


## `true` during the blow of the raiders on the door (for the tests).
func is_banging() -> bool:
	return _bang > 0.0


func _on_rooms_updated(_changes: Dictionary, full: bool) -> void:
	var besieged: bool = false
	var inside: bool = false
	var door: float = 1.0
	for incident: Dictionary in _game.store.incidents.values():
		var raid: Variant = incident.get("raid")
		if raid is Dictionary:
			var at_door: bool = incident.get("at_door", false)
			besieged = besieged or at_door
			inside = true
			var def: Dictionary = _game.content.def_of("incidents", str(incident.get("def", "")))
			_kind = FoePainter.kind_of(IncidentStyle.of(def))
			if at_door:
				var details: Dictionary = raid
				var left: float = details.get("door", 0.0)
				var most: float = details.get("door_max", 0.0)
				door = left / most if most > 0.0 else 0.0
	if besieged and _besieged and door < _door - 0.0001 and not full:
		_knock()
	_door = door if besieged else 1.0
	var broken: bool = inside and not besieged
	if broken != _broken:
		_broken = broken
		queue_redraw()
	set_process(besieged or inside or _bang > 0.0)
	if besieged == _besieged:
		return
	_besieged = besieged
	var animate: bool = not full and not Motion.reduced
	if besieged:
		_move_raiders(AWAY_X if animate else SIEGE_X, SIEGE_X)
	elif animate and not is_nan(_raiders_x):
		# Through the door, or back where they came from.
		_move_raiders(_raiders_x, DOOR_RIGHT + RAIDERS * SPACING if inside else AWAY_X)
		_charge.tween_callback(_set_raiders.bind(NAN))
	else:
		_set_raiders(NAN)
	queue_redraw()


## A blow of the raiders on the door.
func _knock() -> void:
	_bang = BANG_TIME
	var screen: Vector2 = get_global_transform_with_canvas() * Vector2(DOOR_LEFT, LINTEL)
	if get_viewport_rect().has_point(screen):
		Audio.play("hit")
	queue_redraw()


func _process(delta: float) -> void:
	_time += delta
	_bang = maxf(_bang - delta, 0.0)
	if not is_nan(_raiders_x) or _bang > 0.0:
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
		_draw_raiders(ground)
	if _besieged:
		_draw_door_health()


func _draw_raiders(ground: float) -> void:
	var walking: bool = _charge != null and _charge.is_valid() and _charge.is_running()
	var progress: float = 1.0 - _bang / BANG_TIME
	for index: int in range(RAIDERS - 1, -1, -1):
		var at: Vector2 = Vector2(_raiders_x - index * SPACING, ground - (index % 2) * 2.0)
		# Gone through the doorway.
		if at.x > DOOR_LEFT + 20.0:
			continue
		var pose: FoePainter.Pose = FoePainter.Pose.WALK if walking else FoePainter.Pose.IDLE
		# The one at the door bangs first, the others follow.
		var blow: float = progress - 0.15 * index
		if _bang > 0.0 and not walking and blow >= 0.0:
			pose = FoePainter.Pose.ATTACK
		ResidentPainter.shadow(self, at, 10.0, 1.0)
		draw_set_transform(Vector2.ZERO)
		FoePainter.paint(
			self, _kind, pose, at, 1.0, clampf(blow * 1.3, 0.0, 1.0), _time + index * 0.6
		)


func _draw_door_health() -> void:
	var bar: Rect2 = Rect2(DOOR_LEFT - 16, LINTEL - 22, 54, 6)
	draw_rect(bar.grow(1.5), DARK)
	var color: Color = DOOR_HEALTH if _door > 0.35 else HAZARD
	draw_rect(Rect2(bar.position, Vector2(bar.size.x * _door, bar.size.y)), color)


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
	# The shutter shakes under a blow.
	var shake: float = 0.0
	if _bang > 0.0 and not Motion.calm():
		shake = sin(_bang * 70.0) * 2.5 * _bang / BANG_TIME
	draw_rect(Rect2(DOOR_LEFT + shake, LINTEL, width, shutter), STEEL)
	var slat: float = LINTEL + 4.0
	while slat < LINTEL + shutter:
		var at: Vector2 = Vector2(DOOR_LEFT + shake, slat)
		draw_line(at, at + Vector2(width, 0), STEEL.darkened(0.35), 1.5)
		slat += 7.0
	if _besieged:
		_draw_dents(shake)
	if _broken:
		_draw_torn(ground)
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


## One dent for each sixth of the health the door has lost, and sparks at the blow.
func _draw_dents(shake: float) -> void:
	var count: int = clampi(ceili((1.0 - _door) * DENTS.size()), 0, DENTS.size())
	for index: int in count:
		var at: Vector2 = Vector2(DOOR_LEFT + shake, LINTEL) + DENTS[index]
		draw_circle(at, 4.5, DENT)
		draw_arc(at, 4.5, 0.2, PI - 0.2, 8, STEEL.lightened(0.45), 1.5)
		draw_line(at, at + Vector2(-7, 5 - index % 3 * 4), DENT, 1.4)
	if _bang <= BANG_TIME * 0.4 or _bang > BANG_TIME * 0.75 or Motion.calm():
		return
	var hit: Vector2 = Vector2(DOOR_LEFT - 2, LINTEL + 30)
	for ray: int in 5:
		var out: Vector2 = Vector2.from_angle(PI * (0.6 + 0.2 * ray))
		draw_line(hit + out * 4.0, hit + out * 11.0, LAMP, 1.8)


## What is left of the shutter once it gave way: torn strips and plates on the floor.
func _draw_torn(ground: float) -> void:
	var strips: Array[float] = [DOOR_LEFT, DOOR_LEFT + 9.0, DOOR_RIGHT - 10.0]
	var lengths: Array[float] = [34.0, 18.0, 26.0]
	for index: int in strips.size():
		var x: float = strips[index]
		var low: float = LINTEL + lengths[index]
		var points: PackedVector2Array = [
			Vector2(x, LINTEL), Vector2(x + 9, LINTEL), Vector2(x + 7, low - 7), Vector2(x + 2, low)
		]
		draw_colored_polygon(points, STEEL.darkened(0.1))
		draw_polyline(points, DENT, 1.3)
	for plate: int in 3:
		var at: Vector2 = Vector2(DOOR_LEFT - 16.0 + 15.0 * plate, ground - 2.0 - plate % 2)
		draw_line(at, at + Vector2(12, -3 + plate * 2), DENT, 6.0)
		draw_line(at, at + Vector2(12, -3 + plate * 2), STEEL, 3.5)
