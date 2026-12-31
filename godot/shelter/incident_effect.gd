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
}
const FLOOR_OFFSET: float = 14.0
const CRITTERS_PER_MODULE: int = 6
const PULSE_SPEED: float = 4.0

## Style shown (`IncidentStyle`).
var style: String = ""

var _size: Vector2 = Vector2.ZERO
var _time: float = 0.0
var _enabler: VisibleOnScreenEnabler2D


## Replaces the effect by `new_style` over a room of `size`; `""` removes it.
func show_style(new_style: String, size: Vector2) -> void:
	if new_style == style and size == _size:
		return
	style = new_style
	_size = size
	for child: Node in get_children():
		remove_child(child)
		child.queue_free()
	visible = not style.is_empty()
	if style.is_empty():
		return
	_enabler = VisibleOnScreenEnabler2D.new()
	_enabler.rect = Rect2(Vector2.ZERO, size)
	add_child(_enabler)
	var floor_center: Vector2 = Vector2(size.x / 2.0, size.y - FLOOR_OFFSET)
	match style:
		IncidentStyle.FIRE:
			_add(Particles.smoke(size.x), floor_center + Vector2(0, -40))
			_add(Particles.flames(size.x), floor_center)
		IncidentStyle.SMOKE:
			_add(Particles.smoke(size.x), floor_center)
		IncidentStyle.COMBAT:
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
	queue_redraw()


func _draw() -> void:
	if style.is_empty():
		return
	var tint: Color = TINTS.get(style, TINTS["smoke"])
	var pulse: float = 0.0 if Motion.reduced else 0.07 * sin(_time * PULSE_SPEED)
	draw_rect(Rect2(Vector2.ZERO, _size), Color(tint, 0.2 + pulse))
	if style == IncidentStyle.SWARM:
		_draw_swarm()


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
