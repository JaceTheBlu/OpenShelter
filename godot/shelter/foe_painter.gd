class_name FoePainter
extends RefCounted
## Draws the threats of the incidents (docs/ROADMAP.md R.58): raiders, gleaners, rats,
## beetles, leeches, flames and smoke, each idle, walking, striking, hit and defeated.
## A threat is drawn facing right with its feet at the origin; the caller mirrors it with a
## transform. Display only.

enum Pose { IDLE, WALK, ATTACK, HIT, DEFEATED }

const RAIDER: String = "raider"
const GLEANER: String = "gleaner"
const RAT: String = "rat"
const BEETLE: String = "beetle"
const LEECH: String = "leech"
const FLAME: String = "flame"
const SMOKE: String = "smoke"

const OUTLINE: Color = ResidentPainter.OUTLINE
const FLASH_TINT: Color = Color(1.0, 0.93, 0.7)
const RAIDER_COAT: Color = Color(0.5, 0.18, 0.15)
const GLEANER_COAT: Color = Color(0.46, 0.36, 0.16)
const SACK: Color = Color(0.72, 0.6, 0.38)
const LEATHER: Color = Color(0.3, 0.2, 0.13)
const WOOD: Color = Color(0.62, 0.42, 0.24)
const IRON: Color = Color(0.66, 0.68, 0.74)
const GOGGLE: Color = Color(1.0, 0.82, 0.42)
const FUR: Color = Color(0.3, 0.23, 0.22)
const EAR: Color = Color(0.72, 0.45, 0.45)
const EYE: Color = Color(1.0, 0.25, 0.2)
const SHELL: Color = Color(0.17, 0.36, 0.24)
const SHEEN: Color = Color(0.55, 0.85, 0.45)
const SLIME: Color = Color(0.46, 0.2, 0.58)
const SLIME_LIGHT: Color = Color(0.74, 0.46, 0.9)
const FLAME_OUT: Color = Color(1.0, 0.38, 0.06)
const FLAME_IN: Color = Color(1.0, 0.86, 0.3)
const ASH: Color = Color(0.66, 0.66, 0.7)

## Kinds that stand on two legs and are the size of a resident.
const HUMANS: Array[String] = [RAIDER, GLEANER]

static var _flash: float = 0.0
static var _fade: float = 1.0


## Kind of threat drawn for the effect style `style` (`IncidentStyle`).
static func kind_of(style: String) -> String:
	var kinds: Dictionary = {
		IncidentStyle.FIRE: FLAME,
		IncidentStyle.SWARM: RAT,
		IncidentStyle.COMBAT: RAIDER,
		IncidentStyle.PLUNDER: GLEANER,
		IncidentStyle.BURROW: BEETLE,
		IncidentStyle.OOZE: LEECH,
	}
	return kinds.get(style, SMOKE)


## Height of a threat of `kind`, for its health bar.
static func height_of(kind: String) -> float:
	if kind in HUMANS:
		return 46.0
	return 40.0 if kind == FLAME or kind == SMOKE else 18.0


## Draws one threat at `at`, looking to `side` (1: right, -1: left). `progress` goes from 0 to
## 1 in an attack, a hit or a defeat; `time` moves the idle and walking cycles; `flash` from 0
## to 1 whitens a threat that is hit.
static func paint(
	canvas: CanvasItem,
	kind: String,
	pose: Pose,
	at: Vector2,
	side: float,
	progress: float,
	time: float,
	flash: float = 0.0
) -> void:
	_flash = flash
	_fade = 1.0
	var reach: float = 0.0
	if pose == Pose.ATTACK:
		reach = sin(PI * progress) * 9.0
	elif pose == Pose.HIT and not Motion.calm():
		reach = -6.0 * (1.0 - progress)
	var place: Vector2 = at + Vector2(side * reach, 0)
	var turn: float = 0.0
	var squash: Vector2 = Vector2(side, 1.0)
	if pose == Pose.DEFEATED:
		_fade = clampf(2.0 * (1.0 - progress), 0.0, 1.0)
		var fall: float = minf(progress * 2.0, 1.0)
		if kind in HUMANS:
			turn = -PI / 2.0 * fall * side
			place.x -= side * 8.0 * fall
			place.y -= 6.0 * fall
		elif kind == RAT or kind == BEETLE:
			squash.y = 1.0 - 2.0 * fall
			place.y -= 12.0 * fall
		else:
			squash = Vector2(side * (1.0 + fall), 1.0 - 0.8 * fall)
	canvas.draw_set_transform(place, turn, squash)
	match kind:
		RAIDER, GLEANER:
			_human(canvas, kind, pose, progress, time)
		RAT:
			_rat(canvas, pose, progress, time)
		BEETLE:
			_beetle(canvas, pose, progress, time)
		LEECH:
			_leech(canvas, pose, progress, time)
		FLAME:
			_flames(canvas, pose, progress, time)
		_:
			_smoke(canvas, time)
	canvas.draw_set_transform(Vector2.ZERO)
	_flash = 0.0
	_fade = 1.0


static func _tone(color: Color) -> Color:
	var shown: Color = color.lerp(FLASH_TINT, _flash)
	shown.a = color.a * _fade
	return shown


static func _dot(canvas: CanvasItem, at: Vector2, radius: float, color: Color) -> void:
	canvas.draw_circle(at, radius, _tone(color))


static func _stroke(
	canvas: CanvasItem, points: PackedVector2Array, color: Color, width: float
) -> void:
	canvas.draw_polyline(points, _tone(OUTLINE), width + 2.4)
	canvas.draw_polyline(points, _tone(color), width)


static func _shape(canvas: CanvasItem, points: PackedVector2Array, color: Color) -> void:
	canvas.draw_colored_polygon(points, _tone(color))
	var edge: PackedVector2Array = points.duplicate()
	edge.append(points[0])
	canvas.draw_polyline(edge, _tone(OUTLINE), 1.4)


## A hooded raider with goggles, a scarf and a nailed club; a gleaner carries a sack instead
## and a short hook.
static func _human(
	canvas: CanvasItem, kind: String, pose: Pose, progress: float, time: float
) -> void:
	var coat: Color = RAIDER_COAT if kind == RAIDER else GLEANER_COAT
	var swing: float = sin(time * 10.0) * 6.0 if pose == Pose.WALK else 0.0
	var breath: float = 0.6 * sin(time * 3.0) if pose == Pose.IDLE else 0.0
	var lift: float = maxf(sin(time * 20.0), 0.0) * 1.5 if pose == Pose.WALK else 0.0
	_stroke(canvas, [Vector2(-2, -15), Vector2(-4 - swing, -2)], coat.darkened(0.55), 4.2)
	_stroke(canvas, [Vector2(2, -15), Vector2(4 + swing, -2 - lift)], coat.darkened(0.4), 4.2)
	for foot: float in [-4.0 - swing, 4.0 + swing]:
		canvas.draw_rect(Rect2(foot - 3.0, -3.5, 7.5, 3.5), _tone(OUTLINE))
	var top: float = -29.0 + breath
	if kind == GLEANER:
		_dot(canvas, Vector2(-9, top + 6), 9.5, OUTLINE)
		_dot(canvas, Vector2(-9, top + 6), 8.0, SACK)
		_stroke(canvas, [Vector2(-8, top - 2), Vector2(-4, top - 7)], SACK, 2.4)
	_shape(canvas, [Vector2(-8, top), Vector2(8, top), Vector2(7, -12), Vector2(-9, -11)], coat)
	_stroke(canvas, [Vector2(-6.5, -15), Vector2(6.5, -15)], LEATHER, 2.4)
	# Hood, face in the shadow, goggles and scarf.
	var head: Vector2 = Vector2(0.8, top - 8.0)
	_dot(canvas, head, 9.4, OUTLINE)
	_dot(canvas, head, 8.2, coat.darkened(0.2))
	_dot(canvas, head + Vector2(2.6, 0.6), 5.4, Color(0.1, 0.07, 0.08))
	_dot(canvas, head + Vector2(2.4, -0.8), 1.7, GOGGLE)
	_dot(canvas, head + Vector2(6.2, -0.8), 1.5, GOGGLE)
	_stroke(canvas, [head + Vector2(-2, 5.5), head + Vector2(7, 4.5)], LEATHER, 2.8)
	# Arm and weapon: raised, then swung down.
	var angle: float = -1.25 + breath * 0.08
	if pose == Pose.ATTACK:
		angle = lerpf(-2.4, 0.35, clampf((progress - 0.2) / 0.45, 0.0, 1.0))
	elif pose == Pose.HIT:
		angle = -2.0
	var shoulder: Vector2 = Vector2(2, top + 3)
	var hand: Vector2 = shoulder + Vector2.from_angle(angle + 0.7) * 10.0
	_stroke(canvas, [shoulder, hand], coat.lightened(0.15), 3.8)
	var tip: Vector2 = hand + Vector2.from_angle(angle) * (16.0 if kind == RAIDER else 9.0)
	_stroke(canvas, [hand, tip], WOOD, 3.0)
	if kind == RAIDER:
		_dot(canvas, tip, 4.0, OUTLINE)
		_dot(canvas, tip, 2.8, WOOD)
		for spike: float in [-1.6, 0.0, 1.6]:
			var out: Vector2 = Vector2.from_angle(angle + spike)
			canvas.draw_line(tip + out * 2.0, tip + out * 6.0, _tone(IRON), 1.4)
	else:
		canvas.draw_arc(
			tip + Vector2.from_angle(angle + PI / 2.0) * 3.0,
			3.0,
			angle - PI,
			angle,
			8,
			_tone(IRON),
			1.8
		)
	_dot(canvas, hand, 2.4, ResidentPainter.SKIN_SHADE)


static func _rat(canvas: CanvasItem, pose: Pose, progress: float, time: float) -> void:
	var hop: float = 0.0
	if pose == Pose.ATTACK:
		hop = -sin(PI * progress) * 12.0
	var step: float = sin(time * 18.0) * 2.5 if pose == Pose.WALK else 0.0
	var at: Vector2 = Vector2(0, -5 + hop)
	_stroke(
		canvas,
		[at + Vector2(-7, 0), at + Vector2(-13, -2 + sin(time * 6.0) * 2.0), at + Vector2(-18, -5)],
		EAR,
		1.4
	)
	for leg: float in [-5.0, 4.0]:
		canvas.draw_line(
			at + Vector2(leg, 2), Vector2(leg + step * signf(leg), hop), _tone(OUTLINE), 2.4
		)
	_shape(
		canvas,
		[
			at + Vector2(-9, 1),
			at + Vector2(-6, -5),
			at + Vector2(2, -6),
			at + Vector2(7, -3),
			at + Vector2(13, 1),
			at + Vector2(6, 4),
			at + Vector2(-5, 4)
		],
		FUR
	)
	_dot(canvas, at + Vector2(4, -6), 2.8, OUTLINE)
	_dot(canvas, at + Vector2(4, -6), 1.9, EAR)
	_dot(canvas, at + Vector2(8, -1.5), 1.4, EYE)
	if pose == Pose.ATTACK:
		canvas.draw_line(at + Vector2(11, 2), at + Vector2(13, 5), _tone(Color.WHITE), 1.4)


static func _beetle(canvas: CanvasItem, pose: Pose, progress: float, time: float) -> void:
	var rear: float = sin(PI * progress) * 5.0 if pose == Pose.ATTACK else 0.0
	var step: float = sin(time * 14.0) * 2.0 if pose == Pose.WALK else 0.0
	var at: Vector2 = Vector2(0, -7)
	for leg: int in 3:
		var x: float = -6.0 + 6.0 * leg
		var shift: float = step if leg % 2 == 0 else -step
		_stroke(canvas, [at + Vector2(x, 2), Vector2(x + shift + 2.0, 0)], SHELL, 1.2)
	var shell: PackedVector2Array = [
		at + Vector2(-11, 3),
		at + Vector2(-9, -4),
		at + Vector2(-3, -7),
		at + Vector2(3, -6 - rear * 0.5),
		at + Vector2(6, 2 - rear),
		at + Vector2(0, 4)
	]
	_shape(canvas, shell, SHELL)
	canvas.draw_line(at + Vector2(-8, -3), at + Vector2(2, -5 - rear * 0.5), _tone(SHEEN), 1.6)
	var head: Vector2 = at + Vector2(9, -rear)
	_dot(canvas, head, 4.6, OUTLINE)
	_dot(canvas, head, 3.4, SHELL.lightened(0.15))
	var bite: float = 1.0 + rear * 0.5
	_stroke(canvas, [head + Vector2(2, -1), head + Vector2(7, -bite - 1)], IRON, 1.4)
	_stroke(canvas, [head + Vector2(2, 2), head + Vector2(7, bite + 1)], IRON, 1.4)
	_dot(canvas, head + Vector2(1.5, -1), 1.1, EYE)


static func _leech(canvas: CanvasItem, pose: Pose, progress: float, time: float) -> void:
	var stretch: float = 1.0 + 0.2 * sin(time * 3.5)
	var rear: float = sin(PI * progress) * 13.0 if pose == Pose.ATTACK else 0.0
	var spine: PackedVector2Array = [
		Vector2(-11 * stretch, -3),
		Vector2(-4, -6 - 2.0 * (stretch - 1.0) * 10.0),
		Vector2(4, -5),
		Vector2(9 * stretch, -5 - rear)
	]
	# A fat body of rings, thinner towards the tail.
	var rings: Array[Array] = []
	for part: int in 3:
		for step: int in 3:
			var t: float = step / 3.0
			var size: float = 3.0 + 0.7 * (part * 3 + step) * 0.55
			rings.append([spine[part].lerp(spine[part + 1], t), size])
	rings.append([spine[3], 5.6])
	for ring: Array in rings:
		var center: Vector2 = ring[0]
		var radius: float = ring[1]
		_dot(canvas, center, radius + 1.3, OUTLINE)
	for index: int in rings.size():
		var color: Color = SLIME.darkened(0.15) if index % 2 == 0 else SLIME
		var center: Vector2 = rings[index][0]
		var radius: float = rings[index][1]
		_dot(canvas, center, radius, color)
	_dot(canvas, spine[3], 3.6, SLIME_LIGHT)
	_dot(canvas, spine[3] + Vector2(1.6, 0.4), 1.6, OUTLINE)
	_dot(canvas, spine[2] + Vector2(-1, -3), 1.6, SLIME_LIGHT)


static func _flames(canvas: CanvasItem, pose: Pose, progress: float, time: float) -> void:
	var flare: float = 1.0
	if pose == Pose.ATTACK:
		flare = 1.0 + 0.45 * sin(PI * progress)
	elif pose == Pose.HIT:
		flare = 0.6 + 0.4 * progress
	var calm: bool = Motion.calm()
	for tongue: int in 3:
		var x: float = (tongue - 1) * 9.0
		var flicker: float = 0.0 if calm else sin(time * (9.0 + tongue * 2.0) + tongue * 2.1)
		var high: float = (22.0 if tongue != 1 else 34.0) * flare * (1.0 + 0.16 * flicker)
		var tip: Vector2 = Vector2(x + flicker * 3.0, -high)
		var outer: PackedVector2Array = [
			Vector2(x - 8, -2),
			Vector2(x - 6, -high * 0.45),
			tip,
			Vector2(x + 6, -high * 0.4),
			Vector2(x + 8, -2),
			Vector2(x, 1)
		]
		canvas.draw_colored_polygon(outer, _tone(FLAME_OUT))
		canvas.draw_colored_polygon(
			[
				Vector2(x - 4, -2),
				Vector2(x + flicker * 2.0, -high * 0.6),
				Vector2(x + 4, -2),
				Vector2(x, 0)
			],
			_tone(FLAME_IN)
		)
	if pose == Pose.HIT or pose == Pose.DEFEATED:
		# Steam where the water lands.
		for puff: int in 3:
			var rise: float = fposmod(progress + puff * 0.31, 1.0)
			var at: Vector2 = Vector2((puff - 1) * 10.0, -12.0 - 28.0 * rise)
			canvas.draw_circle(at, 4.0 + 6.0 * rise, Color(ASH, 0.7 * (1.0 - rise)))


static func _smoke(canvas: CanvasItem, time: float) -> void:
	for puff: int in 4:
		var at: Vector2 = Vector2((puff - 1.5) * 9.0, -10.0 - 6.0 * (puff % 2))
		at.y += sin(time * 2.0 + puff) * 3.0
		_dot(canvas, at, 10.0, Color(0.35, 0.35, 0.4, 0.75))
