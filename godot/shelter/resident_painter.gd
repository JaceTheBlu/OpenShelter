class_name ResidentPainter
extends RefCounted
## Draws a resident from its `ResidentPose` (docs/ROADMAP.md R.46): shadow, legs with shoes,
## arms with hands, torso, head with its haircut and face, each with a dark outline so that the
## figure stands out of the rooms. Far from the camera a simpler figure is drawn. The clothes are
## those of survivors of 1987: a work jacket with a collar and a belt, or a tunic, and boots.

enum Mood { UNHAPPY, NEUTRAL, HAPPY }

const SKIN: Color = Color(0.93, 0.76, 0.6)
const SKIN_SHADE: Color = Color(0.74, 0.56, 0.44)
const OUTLINE: Color = Color(0.06, 0.05, 0.08)
const BOOT: Color = Color(0.2, 0.14, 0.11)
const EYE_WHITE: Color = Color(0.98, 0.97, 0.94)
const MOUTH: Color = Color(0.35, 0.1, 0.1)
const LEATHER: Color = Color(0.36, 0.23, 0.13)
const BUCKLE: Color = Color(0.86, 0.76, 0.45)
const HEAD_RADIUS: float = 7.0
## Morale from which a resident smiles, and under which it frowns (display only, Q-290).
const HAPPY_MORALE: int = 70
const UNHAPPY_MORALE: int = 40

## Colours and shapes of the resident drawn.
var outfit: Color = Color.WHITE
var hair: Color = Color.BLACK
var style: String = ""
var beard: bool = false
var female: bool = false
var child: bool = false
var pregnant: bool = false
var mood: Mood = Mood.NEUTRAL
## Seen from far: fewer shapes.
var far: bool = false
## Lying in bed: the hair does not hang behind.
var lying: bool = false

var _canvas: CanvasItem
var _pose: ResidentPose


## Face of a resident of morale `morale` (0 to 100).
static func mood_of(morale: float) -> Mood:
	if morale >= HAPPY_MORALE:
		return Mood.HAPPY
	return Mood.UNHAPPY if morale < UNHAPPY_MORALE else Mood.NEUTRAL


## The shadow on the floor, `strength` from 0 to 1.
static func shadow(canvas: CanvasItem, at: Vector2, width: float, strength: float) -> void:
	canvas.draw_set_transform(at, 0.0, Vector2(1.0, 0.24))
	canvas.draw_circle(Vector2.ZERO, width, Color(0, 0, 0, 0.22 * strength))
	canvas.draw_circle(Vector2.ZERO, width * 0.65, Color(0, 0, 0, 0.25 * strength))


## Draws `pose` on `canvas`, with the transform already set (feet at the origin, facing right).
func paint(canvas: CanvasItem, pose: ResidentPose) -> void:
	_canvas = canvas
	_pose = pose
	var at: Vector2 = head_center(pose)
	_back_hair(at)
	_arm(false)
	_leg(false)
	_leg(true)
	_torso()
	_head(at)
	_arm(true)
	_canvas = null


## Middle of the head of `pose`.
func head_center(pose: ResidentPose) -> Vector2:
	var forward: float = 0.0 if pose.front else 0.8
	var low: float = 1.0 if child else 0.0
	return Vector2(pose.lean + forward, ResidentPose.HEAD + pose.drop + low) + pose.head


## Radius of the head: a child has a big one.
func head_radius() -> float:
	return HEAD_RADIUS * (1.18 if child else 1.0)


func _trousers() -> Color:
	return outfit.darkened(0.5)


## The middle joint of a limb of two parts of length `part`, bent to the side `bend`.
static func joint(root: Vector2, end: Vector2, part: float, bend: float) -> Vector2:
	var across: Vector2 = end - root
	var half: float = minf(across.length() / 2.0, part - 0.01)
	var out: float = sqrt(part * part - half * half)
	return root + across / 2.0 + across.orthogonal().normalized() * out * bend


func _limb(points: PackedVector2Array, color: Color, width: float) -> void:
	if not far:
		_canvas.draw_polyline(points, OUTLINE, width + 2.4)
		_canvas.draw_circle(points[1], width / 2.0, color)
	_canvas.draw_polyline(points, color, width)


func _leg(near: bool) -> void:
	var foot: Vector2 = _pose.foot_near if near else _pose.foot_far
	var side: float = 1.0 if near else -1.0
	var spread: float = 3.2 if _pose.front else 1.2
	var hip: Vector2 = Vector2(side * spread + _pose.lean * 0.2, ResidentPose.HIP + _pose.drop)
	var ankle: Vector2 = foot + Vector2(0, -2)
	var bend: float = side * 0.35 if _pose.front else 1.0
	var knee: Vector2 = joint(hip, ankle, ResidentPose.LEG, bend)
	var color: Color = _trousers()
	if female:
		color = outfit.darkened(0.62)
	if not near and not _pose.front:
		color = color.darkened(0.25)
	var width: float = 3.6 if female else 4.4
	_limb([hip, knee, ankle], color, width)
	# The boot, pointing forward.
	var shoe: Rect2 = Rect2(foot + Vector2(-2.6, -3.4), Vector2(5.2 if _pose.front else 6.8, 3.6))
	if not far:
		_canvas.draw_rect(shoe.grow(1.1), OUTLINE)
	_canvas.draw_rect(shoe, BOOT)


func _arm(near: bool) -> void:
	var hand: Vector2 = _pose.hand_near if near else _pose.hand_far
	var side: float = 1.0 if near else -1.0
	var wide: float = (5.2 if female else 6.8) if _pose.front else (1.5 if female else 2.0)
	var shoulder: Vector2 = Vector2(
		_pose.lean + side * wide, ResidentPose.SHOULDER + _pose.drop + 2.0
	)
	var bend: float = -side if _pose.front else -1.0
	var elbow: Vector2 = joint(shoulder, hand, ResidentPose.ARM, bend * 0.8)
	var color: Color = outfit.lightened(0.14) if near else outfit.darkened(0.12)
	if _pose.front:
		color = outfit.lightened(0.14)
	_limb([shoulder, elbow, hand], color, 3.0 if female else 3.6)
	if not far:
		_canvas.draw_circle(hand, 2.7, OUTLINE)
	_canvas.draw_circle(hand, 1.9, SKIN if near or _pose.front else SKIN_SHADE)


## Broad shoulders and a straight jacket for a man; narrow shoulders, a marked waist and a
## flared tunic for a woman.
func _torso() -> void:
	var top: float = ResidentPose.SHOULDER + _pose.drop
	var low: float = ResidentPose.HIP + _pose.drop
	var depth: float = 1.0 if _pose.front else 0.8
	var points: PackedVector2Array
	if female:
		var waist: float = top + 8.5
		points = [
			Vector2(-5.6 * depth + _pose.lean, top),
			Vector2(5.6 * depth + _pose.lean, top),
			Vector2(3.8 * depth + _pose.lean * 0.5, waist),
			Vector2(7.6 * depth, low + 4.0),
			Vector2(-7.6 * depth, low + 4.0),
			Vector2(-3.8 * depth + _pose.lean * 0.5, waist),
		]
	else:
		points = [
			Vector2(-8.0 * depth + _pose.lean, top),
			Vector2(8.0 * depth + _pose.lean, top),
			Vector2(5.6 * depth, low + 1.0),
			Vector2(-5.6 * depth, low + 1.0),
		]
	_canvas.draw_colored_polygon(points, outfit)
	var edge: PackedVector2Array = points.duplicate()
	edge.append(points[0])
	_canvas.draw_polyline(edge, OUTLINE, 1.3)
	if not far:
		_clothes(top, low, depth)
	if pregnant:
		_belly()


func _clothes(top: float, low: float, depth: float) -> void:
	var middle: float = _pose.lean + (0.0 if _pose.front else 2.0)
	# Neck and collar.
	var collar: Color = outfit.lightened(0.4)
	_canvas.draw_line(Vector2(middle - 3.4, top + 0.6), Vector2(middle, top + 3.6), collar, 1.6)
	_canvas.draw_line(Vector2(middle + 3.4, top + 0.6), Vector2(middle, top + 3.6), collar, 1.6)
	if female:
		var waist: float = top + 8.5
		_canvas.draw_line(
			Vector2(-3.8 * depth + _pose.lean * 0.5, waist),
			Vector2(3.8 * depth + _pose.lean * 0.5, waist),
			LEATHER,
			2.2
		)
		return
	# The zip of the jacket, the belt and its buckle.
	var belt: float = low - 1.6
	_canvas.draw_line(Vector2(middle, top + 3.6), Vector2(middle * 0.5, belt), OUTLINE, 0.8)
	_canvas.draw_line(Vector2(-5.6 * depth, belt), Vector2(5.6 * depth, belt), LEATHER, 2.4)
	_canvas.draw_rect(Rect2(middle * 0.5 - 1.3, belt - 1.3, 2.6, 2.6), BUCKLE)


func _belly() -> void:
	var at: Vector2 = Vector2(0.0 if _pose.front else 5.0, -19.0 + _pose.drop)
	_canvas.draw_circle(at, 6.4, OUTLINE)
	_canvas.draw_circle(at, 5.2, outfit.lightened(0.12))


func _head(at: Vector2) -> void:
	var radius: float = head_radius()
	if far:
		_canvas.draw_circle(at, radius + 1.3, OUTLINE)
		_canvas.draw_circle(at, radius, SKIN)
		_top_hair(at, radius)
		return
	_canvas.draw_rect(Rect2(at + Vector2(-2.2, radius - 2.0), Vector2(4.4, 4.0)), SKIN_SHADE)
	_canvas.draw_circle(at, radius + 1.2, OUTLINE)
	_canvas.draw_circle(at, radius, SKIN)
	if not _pose.front:
		# Ear behind, nose in front.
		_canvas.draw_circle(at + Vector2(-2.4, 1.0), 1.7, SKIN_SHADE)
		_canvas.draw_circle(at + Vector2(radius, 1.6), 1.7, OUTLINE)
		_canvas.draw_circle(at + Vector2(radius - 0.5, 1.6), 1.3, SKIN)
	_face(at)
	if beard and not female and not child:
		_beard(at, radius)
	_top_hair(at, radius)


func _face(at: Vector2) -> void:
	var shift: float = 0.0 if _pose.front else 2.6
	var left: Vector2 = at + Vector2(shift - 2.6, -0.4)
	var right: Vector2 = at + Vector2(shift + 2.6, -0.4)
	for eye: Vector2 in [left, right]:
		if _pose.eyes == ResidentPose.Eyes.CLOSED:
			_canvas.draw_line(eye + Vector2(-1.4, 0.4), eye + Vector2(1.4, 0.4), OUTLINE, 0.9)
			continue
		var wide: bool = _pose.eyes == ResidentPose.Eyes.WIDE
		_canvas.draw_circle(eye, 2.1 if wide else 1.7, EYE_WHITE)
		_canvas.draw_circle(eye + Vector2(0.3, 0.1), 0.9 if wide else 1.15, OUTLINE)
	# Brows: raised when happy, their inner ends up when unhappy.
	var inner: float = -3.2
	var outer: float = -3.2
	if mood == Mood.HAPPY:
		inner = -3.7
		outer = -3.5
	elif mood == Mood.UNHAPPY:
		inner = -4.2
		outer = -2.4
	var brow: Color = hair.darkened(0.45)
	_canvas.draw_line(left + Vector2(-1.7, outer), left + Vector2(1.4, inner), brow, 1.0)
	_canvas.draw_line(right + Vector2(-1.4, inner), right + Vector2(1.7, outer), brow, 1.0)
	_mouth(at + Vector2(shift, 3.9))


func _mouth(at: Vector2) -> void:
	if _pose.mouth == ResidentPose.Mouth.OPEN:
		_canvas.draw_circle(at + Vector2(0, 0.4), 1.9, MOUTH)
	elif _pose.mouth == ResidentPose.Mouth.TALK:
		_canvas.draw_rect(Rect2(at + Vector2(-1.5, -0.6), Vector2(3.0, 2.0)), MOUTH)
	elif mood == Mood.HAPPY:
		_canvas.draw_arc(at + Vector2(0, -1.4), 2.6, PI * 0.18, PI * 0.82, 6, MOUTH, 1.3)
	elif mood == Mood.UNHAPPY:
		_canvas.draw_arc(at + Vector2(0, 2.6), 2.6, PI * 1.22, PI * 1.78, 6, MOUTH, 1.2)
	else:
		_canvas.draw_line(at + Vector2(-1.5, 0.3), at + Vector2(1.5, 0.3), MOUTH, 1.0)


func _beard(at: Vector2, radius: float) -> void:
	var shift: float = 0.0 if _pose.front else 1.8
	var points: PackedVector2Array = [
		at + Vector2(-radius + 0.6, 1.4),
		at + Vector2(shift - 2.2, 2.8),
		at + Vector2(shift + 2.2, 2.8),
		at + Vector2(radius - 0.4, 1.4),
		at + Vector2(radius - 2.2, radius - 0.4),
		at + Vector2(shift, radius + 1.6),
		at + Vector2(-radius + 2.6, radius - 0.6),
	]
	_canvas.draw_colored_polygon(points, hair.darkened(0.18))
	# The mouth stays visible in the beard.
	_mouth(at + Vector2(shift + (0.0 if _pose.front else 0.8), 3.9))


## The hair of a woman that falls behind her shoulders, according to her haircut.
func _back_hair(at: Vector2) -> void:
	if not female or lying:
		return
	match style:
		"ponytail":
			var root: Vector2 = at + Vector2(-6.0, -2.0)
			var tip: Vector2 = root + Vector2(-5.5, 11.0)
			var bend: Vector2 = root + Vector2(-6.0, 2.0)
			_canvas.draw_polyline([root, bend, tip], OUTLINE, 6.6)
			_canvas.draw_polyline([root, bend, tip], hair, 4.4)
			_canvas.draw_circle(root, 2.0, LEATHER)
		"bun":
			var bun: Vector2 = at + Vector2(-5.2, -6.2)
			_canvas.draw_circle(bun, 4.8, OUTLINE)
			_canvas.draw_circle(bun, 3.7, hair)
		"bob":
			_fall(at, 10.0, 6.0)
		_:
			_fall(at, 10.5, 14.0)


## Hair falling from the head down to `bottom`, `half` wide on each side at its end.
func _fall(at: Vector2, half: float, bottom: float) -> void:
	var back: float = 0.0 if _pose.front else 1.0
	var front_side: float = half if _pose.front else half * 0.45
	var points: PackedVector2Array = [
		at + Vector2(-7.4, -3.0),
		at + Vector2(6.0, -4.0),
		at + Vector2(front_side, bottom - back),
		at + Vector2(-half, bottom),
	]
	_canvas.draw_colored_polygon(points, hair.darkened(0.12))
	points.append(points[0])
	_canvas.draw_polyline(points, OUTLINE, 1.3)


## The hair on the skull and around the face.
func _top_hair(at: Vector2, radius: float) -> void:
	if female:
		_cap(at, radius + 0.9, -1.0, 2.5)
		if style == "bob" or style == "long":
			var low: float = 5.5 if style == "bob" else 8.0
			_canvas.draw_line(
				at + Vector2(-radius + 0.4, -2), at + Vector2(-radius + 0.4, low), hair, 2.8
			)
			if _pose.front:
				_canvas.draw_line(
					at + Vector2(radius - 0.4, -2), at + Vector2(radius - 0.4, low), hair, 2.8
				)
		return
	match style:
		"quiff":
			_cap(at, radius + 0.6, -2.5, 0.5)
			var tuft: PackedVector2Array = [
				at + Vector2(-3.0, -6.5),
				at + Vector2(3.5, -12.5),
				at + Vector2(8.0, -10.0),
				at + Vector2(6.0, -4.5),
			]
			_canvas.draw_colored_polygon(tuft, hair)
			tuft.append(tuft[0])
			if not far:
				_canvas.draw_polyline(tuft.slice(0, 4), OUTLINE, 1.0)
		"curly":
			for curl: Vector2 in [
				Vector2(-6, -1),
				Vector2(-5, -5),
				Vector2(-1.5, -7),
				Vector2(2.5, -6.8),
				Vector2(5.5, -4)
			]:
				if not far:
					_canvas.draw_circle(at + curl, 3.7, OUTLINE)
				_canvas.draw_circle(at + curl, 2.9, hair)
		"shaved":
			_canvas.draw_arc(at, radius - 1.1, PI * 0.98, PI * 1.85, 10, Color(hair, 0.85), 2.6)
		_:
			# Cropped hair: short and flat.
			_cap(at, radius + 0.7, -2.6, 1.0)


## Hair on the top of the head, `fringe` high on the forehead and `nape` low at the back.
func _cap(at: Vector2, radius: float, fringe: float, nape: float) -> void:
	var points: PackedVector2Array = []
	var front_end: float = 0.0 if _pose.front else -0.22
	var back_start: float = PI - (0.0 if _pose.front else 0.35)
	for step: int in 9:
		var angle: float = lerpf(back_start, TAU + front_end, step / 8.0)
		points.append(at + Vector2.from_angle(angle) * radius)
	points.append(at + Vector2(2.0, fringe - 1.6))
	points.append(at + Vector2(-2.0, fringe))
	points.append(at + Vector2(-radius + 2.4, nape))
	_canvas.draw_colored_polygon(points, hair)
	if not far:
		_canvas.draw_polyline(points.slice(0, 9), OUTLINE, 1.2)
