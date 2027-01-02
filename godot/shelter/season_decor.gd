class_name SeasonDecor
extends Node2D
## Decorations of the active seasons on the surface (docs/ROADMAP.md T5.18), drawn in code from
## the keys `decor` of the snapshot: props along the ground and pieces falling from the sky.
## An unknown key draws nothing.

const HARVEST: String = "harvest_festival"
const NIGHT: String = "longest_night"
const SPRING: String = "spring_return"
## Per decoration, the colour of the falling pieces.
const FALLING: Dictionary = {
	HARVEST: Color(0.93, 0.55, 0.2),
	NIGHT: Color(0.95, 0.97, 1.0),
	SPRING: Color(1.0, 0.72, 0.82),
}
const PIECES: int = 48
const FALL_SPEED: float = 22.0
const SWAY: float = 10.0
## Seconds between two drawings of the falling pieces.
const FRAME: float = 0.05
const PROP_STEP: float = 150.0

var _game: Main
var _shelter: ShelterView
var _keys: Array = []
var _time: float = 0.0
var _since_draw: float = 0.0


## Binds the decorations to `game` and to the view of the rooms, which they follow.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	shelter.rooms_updated.connect(_on_rooms_updated)
	set_process(false)


## Decorations drawn (for the tests).
func shown_keys() -> Array:
	return _keys


func _on_rooms_updated(_changes: Dictionary, full: bool) -> void:
	var decor: Array = _game.store.header.get("decor", [])
	var keys: Array = decor.filter(func(key: String) -> bool: return FALLING.has(key))
	if not full and keys == _keys:
		return
	_keys = keys
	set_process(not _keys.is_empty() and not Motion.reduced)
	queue_redraw()


func _process(delta: float) -> void:
	_time += delta
	_since_draw += delta
	if _since_draw >= FRAME:
		_since_draw = 0.0
		queue_redraw()


func _draw() -> void:
	if _keys.is_empty():
		return
	var area: Rect2 = _shelter.view_bounds()
	var ground: float = -ShelterView.SURFACE_HEIGHT
	for key: String in _keys:
		var count: int = floori(area.size.x / PROP_STEP)
		for index: int in count:
			var x: float = area.position.x + (index + 0.5) * PROP_STEP
			_draw_prop(key, Vector2(x, _shelter.ground_at(x)))
		_draw_falling(key, area, ground)


func _draw_falling(key: String, area: Rect2, ground: float) -> void:
	var color: Color = FALLING[key]
	var height: float = ground - area.position.y
	for index: int in PIECES:
		var start: float = fposmod(index * 97.0, height)
		var y: float = area.position.y + fposmod(start + _time * FALL_SPEED, height)
		var x: float = area.position.x + fposmod(index * 211.0, area.size.x)
		x += sin(_time + index) * SWAY
		draw_circle(Vector2(x, y), 2.0 + index % 3, Color(color, 0.85))


func _draw_prop(key: String, at: Vector2) -> void:
	match key:
		HARVEST:
			for side: float in [-9.0, 0.0, 9.0]:
				draw_circle(at + Vector2(side, -11), 11.0, Color(0.92, 0.5, 0.13))
			draw_line(at + Vector2(0, -21), at + Vector2(3, -28), Color(0.3, 0.45, 0.15), 3.0)
		NIGHT:
			draw_line(at, at + Vector2(0, -36), Color(0.25, 0.2, 0.2), 3.0)
			draw_circle(at + Vector2(0, -40), 14.0, Color(1.0, 0.82, 0.4, 0.28))
			draw_rect(Rect2(at + Vector2(-5, -47), Vector2(10, 12)), Color(1.0, 0.82, 0.4))
		SPRING:
			for side: float in [-14.0, 0.0, 14.0]:
				var head: Vector2 = at + Vector2(side, -14.0 - absf(side) * -0.3)
				draw_line(at + Vector2(side, 0), head, Color(0.3, 0.55, 0.2), 2.0)
				for petal: int in 5:
					var turn: float = TAU * petal / 5.0
					draw_circle(head + Vector2.from_angle(turn) * 4.0, 3.5, Color(1.0, 0.6, 0.75))
				draw_circle(head, 3.0, Color(1.0, 0.86, 0.35))
