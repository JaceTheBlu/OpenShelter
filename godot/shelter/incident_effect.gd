class_name IncidentEffect
extends Node2D
## Animated effect of an incident over a room (T1.43): particles of its style, a pulsing tint
## and, for a swarm, small creatures running on the floor. It freezes off screen.

const CRITTER: Color = Color(0.2, 0.15, 0.14)
const EYE: Color = Color(1.0, 0.25, 0.2)
const TINTS: Dictionary = {
	"fire": Color(1.0, 0.36, 0.08),
	"smoke": Color(0.6, 0.6, 0.65),
	"swarm": Color(0.55, 0.42, 0.2),
	"combat": Color(1.0, 0.12, 0.1),
	"plunder": Color(0.95, 0.65, 0.1),
	"burrow": Color(0.35, 0.5, 0.15),
	"ooze": Color(0.45, 0.2, 0.6),
}
const SACK: Color = Color(0.62, 0.5, 0.3)
const SHELL: Color = Color(0.16, 0.3, 0.2)
const SHEEN: Color = Color(0.5, 0.8, 0.4)
const HOLE: Color = Color(0.05, 0.04, 0.03)
const SLIME: Color = Color(0.3, 0.12, 0.38)
const DRIP: Color = Color(0.72, 0.45, 0.9, 0.8)
const FLOOR_OFFSET: float = 14.0
const CRITTERS_PER_MODULE: int = 6
const PULSE_SPEED: float = 4.0
const ALARM: Color = Color(1.0, 0.08, 0.05)
const ALARM_SPEED: float = 3.2
const FIRE_LIGHT: Color = Color(1.0, 0.52, 0.12)

## Style shown (`IncidentStyle`).
var style: String = ""

var _size: Vector2 = Vector2.ZERO
var _time: float = 0.0
var _enabler: VisibleOnScreenEnabler2D
var _alarm: Sprite2D
var _blaze: Sprite2D


## Replaces the effect by `new_style` over a room of `size`; `""` removes it.
func show_style(new_style: String, size: Vector2) -> void:
	if new_style == style and size == _size:
		return
	style = new_style
	_size = size
	for child: Node in get_children():
		remove_child(child)
		child.queue_free()
	_alarm = null
	_blaze = null
	visible = not style.is_empty()
	if style.is_empty():
		return
	_enabler = VisibleOnScreenEnabler2D.new()
	_enabler.rect = Rect2(Vector2.ZERO, size)
	add_child(_enabler)
	var floor_center: Vector2 = Vector2(size.x / 2.0, size.y - FLOOR_OFFSET)
	# The emergency lamp of the room turns red.
	_alarm = Particles.light(
		Color(ALARM, 0.42), Vector2(size.x, size.y * 0.8), Vector2(size.x / 2.0, size.y * 0.35)
	)
	add_child(_alarm)
	match style:
		IncidentStyle.FIRE:
			_add(Particles.smoke(size.x), floor_center + Vector2(0, -40))
			_blaze = Particles.light(
				Color(FIRE_LIGHT, 0.32), Vector2(size.x, size.y), floor_center - Vector2(0, 26)
			)
			add_child(_blaze)
			_add(Particles.flames(size.x), floor_center - Vector2(0, 16))
			_add(Particles.embers(size.x), floor_center - Vector2(0, 30))
		IncidentStyle.SMOKE:
			_add(Particles.smoke(size.x), floor_center)
		IncidentStyle.COMBAT, IncidentStyle.PLUNDER:
			_add(Particles.impacts(size.x), Vector2(size.x / 2.0, size.y * 0.6))
	queue_redraw()


## Emitters of the effect (for the tests).
func emitters() -> Array[CPUParticles2D]:
	var result: Array[CPUParticles2D] = []
	for child: Node in get_children():
		if child is CPUParticles2D:
			result.append(child)
	return result


func _add(emitter: CPUParticles2D, at: Vector2) -> void:
	emitter.position = at
	add_child(emitter)


func _process(delta: float) -> void:
	if style.is_empty() or _enabler == null or not _enabler.is_on_screen():
		return
	_time += delta
	_light()
	queue_redraw()


## The alarm lamp beats and the fire glows unevenly; both steady in calm mode.
func _light() -> void:
	var calm: bool = Motion.calm()
	_alarm.modulate.a = 0.75 if calm else 0.35 + 0.9 * absf(sin(_time * ALARM_SPEED))
	if _blaze != null:
		var waver: float = sin(_time * 13.0) + sin(_time * 7.3 + 1.0)
		_blaze.modulate.a = 1.0 if calm else 1.0 + 0.18 * waver


func _draw() -> void:
	if style.is_empty():
		return
	# The bulb of the alarm, under the ceiling.
	var bulb: Vector2 = Vector2(_size.x / 2.0, 7.0)
	draw_rect(Rect2(bulb - Vector2(9, 5), Vector2(18, 4)), Color(0.2, 0.2, 0.22))
	draw_circle(bulb, 5.0, Color(ALARM, clampf(_alarm.modulate.a, 0.4, 1.0)))
	var tint: Color = TINTS.get(style, TINTS["smoke"])
	var pulse: float = 0.0 if Motion.calm() else 0.07 * sin(_time * PULSE_SPEED)
	draw_rect(Rect2(Vector2.ZERO, _size), Color(tint, 0.2 + pulse))
	match style:
		IncidentStyle.SWARM:
			_draw_swarm()
		IncidentStyle.PLUNDER:
			_draw_sacks()
		IncidentStyle.BURROW:
			_draw_beetles()
		IncidentStyle.OOZE:
			_draw_leeches()


## Sacks carried across the room towards the way out, on the left.
func _draw_sacks() -> void:
	for index: int in maxi(int(_size.x / 192.0), 1) * 2:
		var travel: float = _time * 30.0 + index * 97.0
		var at: Vector2 = Vector2(
			_size.x - 14.0 - fposmod(travel, _size.x - 28.0),
			_size.y - FLOOR_OFFSET - 22.0 - 3.0 * absf(sin(travel * 0.15))
		)
		draw_circle(at, 9.0, SACK)
		draw_line(at + Vector2(0, -8), at + Vector2(3, -14), SACK, 4.0)


## Holes in both side walls and beetles creeping out of them, up and down the walls.
func _draw_beetles() -> void:
	var count: int = maxi(int(_size.x / 192.0), 1) * CRITTERS_PER_MODULE
	var reach: float = _size.x * 0.4
	for side: int in 2:
		draw_circle(Vector2(side * _size.x, _size.y * 0.55), 14.0, HOLE)
	for index: int in count:
		var from_left: bool = index % 2 == 0
		var out: float = fposmod(_time * (16.0 + 5.0 * (index % 3)) + index * 37.0, reach)
		var at: Vector2 = Vector2(
			out if from_left else _size.x - out,
			_size.y * 0.55 + sin(out * 0.07 + index) * _size.y * 0.22
		)
		draw_circle(at, 6.0, SHELL)
		draw_circle(at + Vector2(6 if from_left else -6, 0), 3.5, SHELL)
		draw_line(at + Vector2(-4, -2), at + Vector2(4, -2), SHEEN, 1.5)


## Drips from the ceiling and leeches inching over the floor.
func _draw_leeches() -> void:
	var count: int = maxi(int(_size.x / 192.0), 1) * 4
	for index: int in count:
		var x: float = _size.x * (index + 0.5) / count
		var fall: float = fposmod(_time * 45.0 + index * 53.0, _size.y - FLOOR_OFFSET)
		draw_circle(Vector2(x, fall), 2.5, DRIP)
		var stretch: float = 5.0 + 3.0 * sin(_time * 3.0 + index)
		var at: Vector2 = Vector2(
			12.0 + fposmod(_time * 7.0 + index * 61.0, _size.x - 24.0),
			_size.y - FLOOR_OFFSET - 2.0 - 7.0 * (index % 2)
		)
		draw_line(at - Vector2(stretch, 0), at + Vector2(stretch, 0), SLIME, 6.0)
		draw_circle(at + Vector2(stretch, 0), 3.0, SLIME)


## Creatures running back and forth; their paths are a fixed function of their number.
func _draw_swarm() -> void:
	var count: int = maxi(int(_size.x / 192.0), 1) * CRITTERS_PER_MODULE
	var span: float = _size.x - 24.0
	for index: int in count:
		var travel: float = _time * (38.0 + 11.0 * (index % 4)) + index * 71.0
		var lap: float = fposmod(travel, 2.0 * span)
		var forward: float = 1.0 if lap < span else -1.0
		var at: Vector2 = Vector2(
			12.0 + (lap if lap < span else 2.0 * span - lap),
			_size.y - FLOOR_OFFSET - 4.0 - 9.0 * (index % 3)
		)
		draw_line(at, at - Vector2(13 * forward, 3.0 * sin(travel * 0.2)), CRITTER, 1.5)
		draw_circle(at, 5.0, CRITTER)
		draw_circle(at + Vector2(5 * forward, 0), 3.0, CRITTER)
		draw_circle(at + Vector2(6 * forward, -1), 1.0, EYE)
