class_name RoomAmbience
extends Node2D
## Light and effects of the state of a room (T1.43, R.49, R.50): a warm or cool pool of light
## under its lamps, a golden glow while a production waits, and without power a dark room whose
## lamps flicker, with sparks. It freezes off screen. Display only: local noise.

const FILE: String = "res://effects/room_lights.json"
const MODULE_WIDTH: float = 192.0
const POOL_ALPHA: float = 0.2
const BULB_ALPHA: float = 0.55
const READY_LIGHT: Color = Color(1.0, 0.76, 0.2)
const READY_ALPHA: float = 0.24
const READY_PULSE: float = 3.2
## Seconds between two flickers of a room without power, and length of one.
const FLICKER_WAIT: Vector2 = Vector2(0.5, 2.6)
const FLICKER_TIME: float = 0.36
const BLINK: float = 0.06

static var _lights: Dictionary = {}

var _size: Vector2 = Vector2.ZERO
var _powered: bool = true
var _ready_glow: bool = false
var _tint: Color = Color.WHITE
var _lamps: Node2D
var _glow: Sprite2D
var _shade: CanvasItem
var _sparks: CPUParticles2D
var _burst: CPUParticles2D
var _enabler: VisibleOnScreenEnabler2D
var _time: float = 0.0
## Seconds before the next flicker; negative while one is under way.
var _wait: float = 1.0
var _noise: RandomNumberGenerator = RandomNumberGenerator.new()


## Colour of the lamps of a room of definition `def` (`res://effects/room_lights.json`, by room
## then by category).
static func tint_of(def: Dictionary) -> Color:
	if _lights.is_empty():
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(FILE))
		if parsed is Dictionary:
			_lights = parsed
	var rooms: Dictionary = _lights.get("rooms", {})
	var categories: Dictionary = _lights.get("categories", {})
	var usual: String = categories.get(def.get("category", ""), _lights.get("default", "#ffffff"))
	var code: String = rooms.get(def.get("id", ""), usual)
	return Color.html(code)


## Shows the effects of a room of `size`, powered or not, lit in `tint`; `waiting` adds the glow
## of a ready production. `shade` is the darkening of a room without power, which flickers.
func show_state(
	size: Vector2,
	powered: bool,
	tint: Color = Color.WHITE,
	waiting: bool = false,
	shade: CanvasItem = null
) -> void:
	var lost: bool = _powered and not powered and _lamps != null
	var rebuild: bool = _lamps == null or size != _size or tint != _tint
	_size = size
	_tint = tint
	_powered = powered
	_ready_glow = waiting and powered
	_shade = shade
	if rebuild:
		_build()
	_enabler.rect = Rect2(Vector2.ZERO, size)
	_lamps.visible = powered
	_lamps.modulate.a = 1.0
	if _shade != null:
		_shade.modulate.a = 1.0
	_show_glow()
	_show_sparks()
	if lost and _burst != null:
		_burst.restart()
	set_process(not _powered or _ready_glow)


## `true` while sparks fly (for the tests).
func is_sparking() -> bool:
	return _sparks != null and _sparks.emitting


## `true` while the ready glow is shown (for the tests).
func is_glowing() -> bool:
	return _glow != null and _glow.visible


## `true` while the lamps are lit (for the tests).
func is_lit() -> bool:
	return _lamps != null and _lamps.visible


func _build() -> void:
	if _enabler == null:
		_enabler = VisibleOnScreenEnabler2D.new()
		add_child(_enabler)
	if _lamps != null:
		_lamps.queue_free()
	_lamps = Node2D.new()
	add_child(_lamps)
	var modules: int = maxi(roundi(_size.x / MODULE_WIDTH), 1)
	var width: float = _size.x / modules
	for index: int in modules:
		var x: float = width * (index + 0.5)
		var pool: Vector2 = Vector2(minf(width * 1.1, _size.x), _size.y * 0.9)
		var under: Vector2 = Vector2(x, _size.y * 0.48)
		_lamps.add_child(Particles.light(Color(_tint, POOL_ALPHA), pool, under))
		_lamps.add_child(Particles.light(Color(_tint, BULB_ALPHA), Vector2(54, 22), Vector2(x, 10)))


func _show_glow() -> void:
	if not _ready_glow and _glow == null:
		return
	if _glow == null:
		_glow = Particles.light(Color(READY_LIGHT, READY_ALPHA), Vector2.ONE, Vector2.ZERO)
		add_child(_glow)
	_glow.scale = Vector2(_size.x * 1.08, _size.y * 1.1) / Particles.GLOW_SIZE
	_glow.position = _size / 2.0
	_glow.modulate.a = 1.0
	_glow.visible = _ready_glow
	queue_redraw()


func _show_sparks() -> void:
	if _powered and _sparks == null:
		return
	if _sparks == null:
		_sparks = Particles.sparks()
		add_child(_sparks)
		_burst = Particles.spark_burst()
		add_child(_burst)
		# The first sight of a room already without power bursts too.
		_burst.restart()
	_sparks.position = Vector2(_size.x * 0.5, 16.0)
	_burst.position = _sparks.position
	_sparks.emitting = not _powered
	_sparks.visible = not _powered


func _process(delta: float) -> void:
	_time += delta
	if _ready_glow:
		var beat: float = 0.0 if Motion.calm() else sin(_time * READY_PULSE)
		_glow.modulate.a = 1.0 + 0.45 * beat
		queue_redraw()
	if not _powered:
		_flicker(delta)


## A failing lamp: dark most of the time, then a few short returns of light.
func _flicker(delta: float) -> void:
	var lit: bool = false
	_wait -= delta
	if _wait < 0.0 and not Motion.calm():
		lit = int(-_wait / BLINK) % 2 == 0
		if _wait < -FLICKER_TIME:
			_wait = _noise.randf_range(FLICKER_WAIT.x, FLICKER_WAIT.y)
			lit = false
	_lamps.visible = lit
	_lamps.modulate.a = 0.6
	if _shade != null:
		_shade.modulate.a = 0.55 if lit else 1.0


func _draw() -> void:
	if not _ready_glow:
		return
	var alpha: float = 0.55 * _glow.modulate.a
	draw_rect(Rect2(Vector2(3, 3), _size - Vector2(6, 6)), Color(READY_LIGHT, alpha), false, 3.0)
