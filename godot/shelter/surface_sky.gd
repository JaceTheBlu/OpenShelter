class_name SurfaceSky
extends Node2D
## Sky above the shelter, drawn behind the ground (docs/ROADMAP.md R.50): its colour follows a
## day that lasts `DAY_MS` of the game time already shown by the HUD, with a sun, a moon, stars
## at night, far hills and the ruins of 1987. A display clock only: no rule depends on it.

## Length of a day on screen, in milliseconds of game time (docs/QUESTIONS.md Q-300).
const DAY_MS: int = 720000
## Part of the day at which a game starts: 0 midnight, 0.5 noon. Late morning.
const START: float = 0.42
## Game time between two drawings.
const STEP_MS: int = 400
const DAY_TOP: Color = Color(0.33, 0.49, 0.64)
const DAY_LOW: Color = Color(0.81, 0.77, 0.66)
const DUSK_TOP: Color = Color(0.24, 0.3, 0.52)
const DUSK_LOW: Color = Color(0.96, 0.58, 0.36)
const NIGHT_TOP: Color = Color(0.025, 0.035, 0.09)
const NIGHT_LOW: Color = Color(0.12, 0.13, 0.25)
const DAY_HILLS: Color = Color(0.45, 0.43, 0.48)
const DUSK_HILLS: Color = Color(0.27, 0.23, 0.33)
const NIGHT_HILLS: Color = Color(0.07, 0.07, 0.13)
const STARS: int = 260
const SUN: Color = Color(1.0, 0.88, 0.6)
const MOON: Color = Color(0.86, 0.9, 1.0)
const BEACON: Color = Color(1.0, 0.2, 0.15)

var _game: Main
var _shelter: ShelterView
var _time_ms: int = 0
## Game time of the drawing on screen; negative: none yet.
var _drawn_ms: int = -1


## Binds the sky to `game` and to the view of the shelter, whose surface it covers.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	show_behind_parent = true
	GameEvents.snapshot_received.connect(_on_changes)
	GameEvents.changes_received.connect(_on_changes)


## Part of the day at `time_ms`: 0 midnight, 0.25 sunrise, 0.5 noon, 0.75 sunset.
static func phase_at(time_ms: int) -> float:
	return fposmod(float(time_ms % DAY_MS) / DAY_MS + START, 1.0)


## How dark it is at `time_ms`, from 0 (day) to 1 (night).
static func night_at(time_ms: int) -> float:
	return 1.0 - smoothstep(-0.3, 0.2, _height(phase_at(time_ms)))


## Colour of the top and of the horizon of the sky at `time_ms`.
static func colours_at(time_ms: int) -> Array[Color]:
	var night: float = night_at(time_ms)
	var dusk: float = _dusk_at(time_ms)
	var top: Color = DAY_TOP.lerp(NIGHT_TOP, night).lerp(DUSK_TOP, dusk)
	var low: Color = DAY_LOW.lerp(NIGHT_LOW, night).lerp(DUSK_LOW, dusk)
	return [top, low]


## Draws the sky of `time_ms` (called as the game time advances).
func show_time(time_ms: int) -> void:
	_time_ms = time_ms
	if _drawn_ms < 0 or absi(time_ms - _drawn_ms) >= STEP_MS:
		_drawn_ms = time_ms
		queue_redraw()


## Game time of the sky drawn (for the tests).
func drawn_ms() -> int:
	return _drawn_ms


## Height of the sun, from -1 (midnight) to 1 (noon).
static func _height(phase: float) -> float:
	return -cos(TAU * phase)


## How much of a sunrise or sunset there is, from 0 to 1.
static func _dusk_at(time_ms: int) -> float:
	return clampf(1.0 - absf(_height(phase_at(time_ms))) / 0.55, 0.0, 1.0)


func _on_changes(_changes: Dictionary) -> void:
	var time_ms: int = _game.store.header.get("time_ms", 0)
	show_time(time_ms)


func _draw() -> void:
	var grid: Rect2 = _shelter.grid_rect()
	var left: float = grid.position.x - ShelterView.MARGIN * 4.0
	var right: float = grid.end.x + ShelterView.MARGIN * 4.0
	var top: float = -ShelterView.SKY_HEIGHT * 3.0
	var low: float = ShelterView.OUTSIDE_GROUND
	var colours: Array[Color] = colours_at(_time_ms)
	var high: Color = colours[0]
	var horizon: Color = colours[1]
	# The gradient ends just above the shelter, where it can be seen.
	var fade: float = -ShelterView.SKY_HEIGHT * 1.25
	draw_rect(Rect2(left, top, right - left, fade - top), high)
	draw_polygon(
		PackedVector2Array(
			[Vector2(left, fade), Vector2(right, fade), Vector2(right, 0), Vector2(left, 0)]
		),
		PackedColorArray([high, high, horizon, horizon])
	)
	draw_rect(Rect2(left, 0, -left, low), horizon)
	_draw_stars(left, right)
	_draw_sun_and_moon(grid)
	_draw_horizon(left, right, low)


func _draw_stars(left: float, right: float) -> void:
	var night: float = night_at(_time_ms)
	if night <= 0.05:
		return
	var random: RandomNumberGenerator = RandomNumberGenerator.new()
	random.seed = 1987
	var twinkle: float = 0.0 if Motion.calm() else _time_ms / 900.0
	for index: int in STARS:
		var at: Vector2 = Vector2(
			random.randf_range(left, right), random.randf_range(-440.0, -48.0)
		)
		var size: float = random.randf_range(1.0, 2.8)
		var shine: float = 0.75 + 0.25 * sin(twinkle + index * 2.3)
		draw_rect(Rect2(at, Vector2(size, size)), Color(0.93, 0.95, 1.0, night * shine))


## Each crosses the sky above the shelter, from its left to its right, during its half of the day.
func _draw_sun_and_moon(grid: Rect2) -> void:
	var phase: float = phase_at(_time_ms)
	for body: Array in [[SUN, 0.25, 22.0], [MOON, 0.75, 16.0]]:
		var rise: float = body[1]
		var across: float = fposmod(phase - rise, 1.0) * 2.0
		if across > 1.0:
			continue
		var color: Color = body[0]
		var radius: float = body[2]
		var at: Vector2 = Vector2(
			lerpf(-ShelterView.OUTSIDE_WIDTH, grid.end.x, across), 20.0 - 230.0 * sin(PI * across)
		)
		draw_circle(at, radius * 2.4, Color(color, 0.08))
		draw_circle(at, radius * 1.5, Color(color, 0.16))
		draw_circle(at, radius, color)
		if color == MOON:
			draw_circle(at + Vector2(7, -4), radius * 0.85, colours_at(_time_ms)[0])


## Far hills, and on them what the war left: a broken chimney, pylons, a lone red beacon.
func _draw_horizon(left: float, right: float, low: float) -> void:
	var night: float = night_at(_time_ms)
	var far: Color = DAY_HILLS.lerp(NIGHT_HILLS, night).lerp(DUSK_HILLS, _dusk_at(_time_ms))
	var ruin: Color = far.darkened(0.18)
	var x: float = left + 230.0
	var count: int = 0
	while x < right:
		if count % 3 == 0:
			_draw_chimney(Vector2(x, -30), ruin)
		else:
			_draw_pylon(Vector2(x, -34), ruin, 0.14 if count % 3 == 2 else 0.0)
		x += 430.0
		count += 1
	var hills: PackedVector2Array = [Vector2(left, low)]
	x = left
	var index: int = 0
	while x < right:
		hills.append(Vector2(x, -36.0 - 34.0 * absf(sin(index * 1.7))))
		x += 140.0
		index += 1
	hills.append(Vector2(right, -40.0))
	hills.append(Vector2(right, 0))
	hills.append(Vector2(0, 0))
	hills.append(Vector2(0, low))
	draw_colored_polygon(hills, far)


func _draw_chimney(base: Vector2, color: Color) -> void:
	var tower: PackedVector2Array = [
		base + Vector2(-13, 0),
		base + Vector2(-8, -88),
		base + Vector2(-2, -78),
		base + Vector2(4, -94),
		base + Vector2(9, -86),
		base + Vector2(13, 0),
	]
	draw_colored_polygon(tower, color)
	draw_rect(Rect2(base + Vector2(22, -52), Vector2(30, 52)), color)
	draw_rect(Rect2(base + Vector2(28, -66), Vector2(8, 14)), color)


## A pylon, leaning by `lean` radians; the upright ones keep a red light that blinks at night.
func _draw_pylon(base: Vector2, color: Color, lean: float) -> void:
	var head: Vector2 = base + Vector2(0, -96).rotated(lean)
	draw_line(base + Vector2(-15, 0), head, color, 3.0)
	draw_line(base + Vector2(15, 0), head, color, 3.0)
	for part: float in [0.3, 0.55, 0.78]:
		var at: Vector2 = base.lerp(head, part)
		var half: float = 15.0 * (1.0 - part) + 2.0
		draw_line(at + Vector2(-half, 0), at + Vector2(half, 0), color, 2.0)
	draw_line(head + Vector2(-16, 8), head + Vector2(16, 8), color, 2.0)
	var blink: bool = Motion.calm() or (_time_ms / 800) % 2 == 0
	if lean == 0.0 and night_at(_time_ms) > 0.4 and blink:
		draw_circle(head, 7.0, Color(BEACON, 0.25))
		draw_circle(head, 2.5, BEACON)
