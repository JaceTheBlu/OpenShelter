class_name IncidentEffect
extends Node2D
## Animated effect of an incident over a room (T1.43): particles of its style and a pulsing
## tint. It freezes off screen. The threats themselves are drawn by `CombatLayer` (R.58).

const TINTS: Dictionary = {
	"fire": Color(1.0, 0.36, 0.08),
	"smoke": Color(0.6, 0.6, 0.65),
	"swarm": Color(0.55, 0.42, 0.2),
	"combat": Color(1.0, 0.12, 0.1),
	"plunder": Color(0.95, 0.65, 0.1),
	"burrow": Color(0.35, 0.5, 0.15),
	"ooze": Color(0.45, 0.2, 0.6),
}
const FLOOR_OFFSET: float = 14.0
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
