class_name CollectBurst
extends Node2D
## Icons of a collected resource that fly from the room to its place in the top bar
## (docs/ROADMAP.md R.49), in screen coordinates. One node draws them all; their number is capped.
## The scatter is local noise: nothing of the game depends on it.

## An icon of `resource` reached the bar.
signal arrived(resource: String)

const CAPACITY: int = 32
const ICON_SIZE: float = 30.0
const FLIGHT: float = 0.75
const STAGGER: float = 0.05
const SCATTER: float = 110.0
const RING_DURATION: float = 0.3
const RING: Color = Color(1.0, 0.9, 0.55)
## Ghosts drawn behind a flying icon, and the time between two of them.
const TRAIL: int = 3
const TRAIL_STEP: float = 0.06

## Per flying icon: `{"resource", "texture", "from", "bend", "to", "age"}`.
var _flying: Array[Dictionary] = []
## Per ring of an arrival: `{"at", "age"}`.
var _rings: Array[Dictionary] = []
var _noise: RandomNumberGenerator = RandomNumberGenerator.new()


func _ready() -> void:
	set_process(false)


## Sends `count` icons `texture` of `resource` from `from` to `to`; beyond `CAPACITY` flying
## icons, the rest is dropped. Returns the number of icons sent.
func launch(resource: String, texture: Texture2D, from: Vector2, to: Vector2, count: int) -> int:
	var sent: int = maxi(mini(count, CAPACITY - _flying.size()), 0)
	for index: int in sent:
		var aside: Vector2 = Vector2(
			_noise.randf_range(-SCATTER, SCATTER), _noise.randf_range(-SCATTER, SCATTER * 0.4)
		)
		var icon: Dictionary = {
			"resource": resource,
			"texture": texture,
			"from": from,
			"bend": from + aside,
			"to": to,
			"age": -index * STAGGER,
		}
		_flying.append(icon)
	set_process(not _flying.is_empty())
	queue_redraw()
	return sent


## Number of icons in flight (for the tests).
func flying_count() -> int:
	return _flying.size()


func _process(delta: float) -> void:
	for index: int in range(_rings.size() - 1, -1, -1):
		_rings[index]["age"] += delta
		if _rings[index]["age"] >= RING_DURATION:
			_rings.remove_at(index)
	var landed: Array[String] = []
	var left: Array[Dictionary] = []
	for icon: Dictionary in _flying:
		icon["age"] += delta
		if icon["age"] < FLIGHT:
			left.append(icon)
		else:
			_rings.append({"at": icon["to"], "age": 0.0})
			landed.append(icon["resource"])
	_flying = left
	for resource: String in landed:
		arrived.emit(resource)
	set_process(not _flying.is_empty() or not _rings.is_empty())
	queue_redraw()


func _draw() -> void:
	for ring: Dictionary in _rings:
		var done: float = ring["age"] / RING_DURATION
		var at: Vector2 = ring["at"]
		draw_arc(at, 10.0 + 22.0 * done, 0.0, TAU, 24, Color(RING, 1.0 - done), 3.0)
	for icon: Dictionary in _flying:
		var age: float = icon["age"]
		if age < 0.0:
			continue
		for ghost: int in range(TRAIL, 0, -1):
			var past: float = age - ghost * TRAIL_STEP
			if past > 0.0:
				_draw_icon(icon, past, 0.35 / ghost, 0.7)
		_draw_icon(icon, age, 1.0, 1.0)


## `icon` where it is `age` seconds after its start: it pops out, then speeds up to the bar.
func _draw_icon(icon: Dictionary, age: float, alpha: float, shrink: float) -> void:
	var done: float = clampf(age / FLIGHT, 0.0, 1.0)
	var eased: float = done * done * (2.0 - done)
	var from: Vector2 = icon["from"]
	var bend: Vector2 = icon["bend"]
	var to: Vector2 = icon["to"]
	var at: Vector2 = from.lerp(bend, eased).lerp(bend.lerp(to, eased), eased)
	var pop: float = minf(age / 0.12, 1.0)
	var side: float = ICON_SIZE * pop * shrink * lerpf(1.3, 0.85, done)
	var texture: Texture2D = icon["texture"]
	var area: Rect2 = Rect2(at - Vector2(side, side) / 2.0, Vector2(side, side))
	draw_texture_rect(texture, area, false, Color(1, 1, 1, alpha))
