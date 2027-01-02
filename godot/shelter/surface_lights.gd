class_name SurfaceLights
extends Node2D
## The surface at night (docs/ROADMAP.md R.50): a blue veil over the grass, and lamp posts whose
## lamps light one after the other as it gets dark, with the one of the airlock. It also dims
## what stands outside. Follows the clock of `SurfaceSky`.

const POST: Color = Color(0.17, 0.15, 0.17)
const LAMP_OFF: Color = Color(0.42, 0.42, 0.4)
const LAMP_ON: Color = Color(1.0, 0.86, 0.5)
const VEIL: Color = Color(0.02, 0.03, 0.14)
const DIMMED: Color = Color(0.56, 0.6, 0.82)
const SPACING: float = 448.0
const HEIGHT: float = 52.0
## Darkness at which the first lamp lights, and the step to the next ones.
const SWITCH: float = 0.25
const SWITCH_STEP: float = 0.04
## Place of the lamp of the airlock (`AirlockExit`).
const DOOR_LAMP: Vector2 = Vector2(-37, 59)

var _game: Main
var _shelter: ShelterView
## Nodes dimmed as the night falls.
var _outside: Array[CanvasItem] = []
## Foot of each lamp post.
var _posts: Array[Vector2] = []
## Per lamp (the posts, then the airlock), its lights.
var _lights: Array[Node2D] = []
var _night: float = -1.0


## Binds the lamps to `game`; `outside` are the nodes that darken with the night.
func setup(game: Main, shelter: ShelterView, outside: Array[CanvasItem]) -> void:
	_game = game
	_shelter = shelter
	_outside = outside
	_place()
	GameEvents.snapshot_received.connect(_on_changes)
	GameEvents.changes_received.connect(_on_changes)


## Shows the surface at `time_ms` of game time.
func show_time(time_ms: int) -> void:
	# In steps: redrawn only when the light changes visibly.
	var night: float = snappedf(SurfaceSky.night_at(time_ms), 0.02)
	if night == _night:
		return
	_night = night
	for index: int in _lights.size():
		_lights[index].visible = _is_lit(index)
	for node: CanvasItem in _outside:
		node.modulate = Color.WHITE.lerp(DIMMED, night)
	queue_redraw()


## Number of lamps lit (for the tests).
func lit_count() -> int:
	return _lights.filter(func(light: Node2D) -> bool: return light.visible).size()


## Number of lamps (for the tests).
func lamp_count() -> int:
	return _lights.size()


func _is_lit(index: int) -> bool:
	return _night >= SWITCH + SWITCH_STEP * (index % 5)


func _place() -> void:
	_posts.append(Vector2(-250.0, ShelterView.OUTSIDE_GROUND))
	var x: float = 96.0
	while x < _shelter.grid_rect().end.x:
		_posts.append(Vector2(x, -ShelterView.SURFACE_HEIGHT))
		x += SPACING
	for foot: Vector2 in _posts:
		var head: Vector2 = foot + Vector2(0, -HEIGHT)
		_add_lamp(head, Vector2(190, HEIGHT * 2.4), foot + Vector2(0, -HEIGHT * 0.4))
	_add_lamp(DOOR_LAMP, Vector2(110, 110), DOOR_LAMP + Vector2(0, 14))


## The lights of one lamp: a halo at `head` and the pool it throws, of `area` at `under`.
func _add_lamp(head: Vector2, area: Vector2, under: Vector2) -> void:
	var lamp: Node2D = Node2D.new()
	# Above the airlock and the decorations that it lights.
	lamp.z_index = 1
	lamp.add_child(Particles.light(Color(LAMP_ON, 0.3), area, under))
	lamp.add_child(Particles.light(Color(LAMP_ON, 0.7), Vector2(44, 40), head))
	lamp.visible = false
	add_child(lamp)
	_lights.append(lamp)


func _on_changes(_changes: Dictionary) -> void:
	var time_ms: int = _game.store.header.get("time_ms", 0)
	show_time(time_ms)


func _draw() -> void:
	var grid: Rect2 = _shelter.grid_rect()
	var right: float = grid.end.x + ShelterView.MARGIN * 4.0
	var left: float = grid.position.x - ShelterView.MARGIN * 4.0
	var band: float = ShelterView.SURFACE_HEIGHT
	var veil: Color = Color(VEIL, 0.55 * maxf(_night, 0.0))
	draw_rect(Rect2(0, -band, right, band), veil)
	draw_rect(Rect2(left, ShelterView.OUTSIDE_GROUND, -left, band), veil)
	for index: int in _posts.size():
		var foot: Vector2 = _posts[index]
		var head: Vector2 = foot + Vector2(0, -HEIGHT)
		draw_line(foot, head, POST, 3.0)
		draw_line(head + Vector2(-7, -4), head + Vector2(7, -4), POST, 3.0)
		draw_circle(head, 4.0, LAMP_ON if _is_lit(index) else LAMP_OFF)
