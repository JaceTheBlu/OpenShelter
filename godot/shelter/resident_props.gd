class_name ResidentProps
extends RefCounted
## The things a resident uses while it works (docs/ROADMAP.md R.47): wheel, anvil, pot, papers,
## microphone... Drawn around a resident who faces right, feet at the origin. Display only.

const OUTLINE: Color = ResidentPainter.OUTLINE
const STEEL: Color = Color(0.6, 0.65, 0.72)
const DARK_STEEL: Color = Color(0.32, 0.35, 0.42)
const RED: Color = Color(0.78, 0.24, 0.2)
const WOOD: Color = Color(0.55, 0.36, 0.2)
const PAPER: Color = Color(0.94, 0.91, 0.8)
const INK: Color = Color(0.3, 0.3, 0.36)
const GLASS: Color = Color(0.72, 0.9, 0.95, 0.85)
const POTION: Color = Color(0.45, 0.85, 0.4)
const SPARK: Color = Color(1.0, 0.86, 0.35)
const LEAF: Color = Color(0.36, 0.66, 0.3)
const LEAF_LIGHT: Color = Color(0.58, 0.84, 0.38)
const WATER: Color = Color(0.6, 0.85, 1.0)
const TIN: Color = Color(0.36, 0.52, 0.6)
const STEAM: Color = Color(0.93, 0.93, 0.95, 0.6)
const CRANK_AT: Vector2 = Vector2(12, -20)
const VALVE_AT: Vector2 = Vector2(13, -23)
const WHEEL: float = 5.5


## What stands behind the figure.
static func behind(canvas: CanvasItem, act: ResidentActions.Act, frame: int) -> void:
	match act:
		ResidentActions.Act.CRANK:
			# The dynamo that the crank turns.
			_box(canvas, Rect2(12, -24, 10, 24), DARK_STEEL)
			var lit: bool = frame % 4 < 2
			canvas.draw_circle(Vector2(17, -27), 2.6, OUTLINE)
			canvas.draw_circle(Vector2(17, -27), 1.8, SPARK if lit else DARK_STEEL)
		ResidentActions.Act.TEND:
			_planter(canvas, frame)
		ResidentActions.Act.VALVE:
			_box(canvas, Rect2(15, -40, 5, 40), DARK_STEEL)
			_box(canvas, Rect2(13, -8, 9, 4), STEEL)
		ResidentActions.Act.PAINT:
			canvas.draw_line(Vector2(14, -14), Vector2(12, 0), WOOD, 2.0)
			canvas.draw_line(Vector2(19, -14), Vector2(22, 0), WOOD, 2.0)
			_box(canvas, Rect2(13, -40, 10, 27), PAPER)
			for index: int in mini(frame + 1, 5):
				var y: float = -36.0 + 5.0 * index
				canvas.draw_line(
					Vector2(15, y), Vector2(21, y + 2), RED if index % 2 == 0 else STEEL, 2.4
				)
		ResidentActions.Act.THROW:
			var board: Vector2 = Vector2(25, -30)
			canvas.draw_circle(board, 6.5, OUTLINE)
			canvas.draw_circle(board, 5.4, PAPER)
			canvas.draw_circle(board, 3.4, RED)
			canvas.draw_circle(board, 1.4, PAPER)


## What is held or stands in front of the figure, once it is drawn; `pose` gives the hands.
static func front(
	canvas: CanvasItem, act: ResidentActions.Act, frame: int, pose: ResidentPose
) -> void:
	var hand: Vector2 = pose.hand_near
	match act:
		ResidentActions.Act.DOUSE:
			_bucket(canvas, frame, hand)
		ResidentActions.Act.PUNCH:
			canvas.draw_circle(hand, 3.4, OUTLINE)
			canvas.draw_circle(hand, 2.5, ResidentPainter.SKIN)
			if frame == 3 or frame == 4:
				_swoosh(canvas, hand + Vector2(-2, 0), 6.0)
		ResidentActions.Act.CRANK:
			canvas.draw_arc(CRANK_AT, 5.5, 0.0, TAU, 14, OUTLINE, 3.2)
			canvas.draw_arc(CRANK_AT, 5.5, 0.0, TAU, 14, STEEL, 1.6)
			canvas.draw_line(CRANK_AT, hand, OUTLINE, 3.6)
			canvas.draw_line(CRANK_AT, hand, STEEL, 2.0)
			canvas.draw_circle(hand, 2.0, ResidentPainter.SKIN)
		ResidentActions.Act.VALVE:
			canvas.draw_arc(VALVE_AT, WHEEL, 0.0, TAU, 16, OUTLINE, 3.8)
			canvas.draw_arc(VALVE_AT, WHEEL, 0.0, TAU, 16, RED, 2.2)
			var turn: float = sin(TAU * frame / 6.0) * 0.9
			for spoke: int in 3:
				var out: Vector2 = Vector2.from_angle(turn + PI * spoke / 3.0) * WHEEL
				canvas.draw_line(VALVE_AT - out, VALVE_AT + out, RED, 1.4)
			canvas.draw_circle(hand, 2.0, ResidentPainter.SKIN)
		ResidentActions.Act.TEND:
			_watering_can(canvas, frame, hand)
		ResidentActions.Act.HAMMER:
			_anvil(canvas, frame)
			var angle: float = [-0.9, -1.3, -1.6, -1.8, 0.5, 0.2][frame]
			var end: Vector2 = hand + Vector2.from_angle(angle) * 7.0
			canvas.draw_line(hand, end, OUTLINE, 4.0)
			canvas.draw_line(hand, end, WOOD, 2.2)
			var across: Vector2 = Vector2.from_angle(angle).orthogonal() * 3.6
			canvas.draw_line(end - across, end + across, OUTLINE, 6.0)
			canvas.draw_line(end - across * 0.75, end + across * 0.75, STEEL, 3.8)
		ResidentActions.Act.STIR:
			canvas.draw_line(hand, Vector2(14.0 + (hand.x - 11.0) * 0.5, -13), WOOD, 2.2)
			_box(canvas, Rect2(10, -6, 12, 6), DARK_STEEL)
			_box(canvas, Rect2(9, -15, 14, 9), STEEL)
			canvas.draw_line(Vector2(8, -15), Vector2(24, -15), OUTLINE, 2.6)
			for puff: int in 3:
				var rise: float = fposmod(frame / 8.0 + puff / 3.0, 1.0)
				var at: Vector2 = Vector2(13.0 + 4.0 * puff, -18.0 - 12.0 * rise)
				canvas.draw_circle(at, 1.5 + 1.8 * rise, Color(STEAM, STEAM.a * (1.0 - rise)))
		ResidentActions.Act.SEW:
			_table(canvas, -15.0)
			_box(canvas, Rect2(10, -19, 11, 3), RED)
			canvas.draw_line(hand, hand + Vector2(2, 4), STEEL, 1.2)
			canvas.draw_line(hand, Vector2(15, -18), PAPER, 0.8)
		ResidentActions.Act.PAINT:
			canvas.draw_line(hand, hand + Vector2(5, -3), WOOD, 2.2)
			canvas.draw_circle(hand + Vector2(5.5, -3.4), 2.0, RED)
		ResidentActions.Act.READ:
			var sheet: Rect2 = Rect2(hand + Vector2(-3, -8), Vector2(9, 11))
			_box(canvas, sheet, PAPER)
			for line: int in 3:
				var y: float = sheet.position.y + 2.5 + 3.0 * line
				canvas.draw_line(
					Vector2(sheet.position.x + 1.5, y), Vector2(sheet.end.x - 1.5, y), INK, 1.0
				)
			if frame == 7:
				_box(canvas, Rect2(sheet.position + Vector2(3, -2), Vector2(5, 10)), PAPER)
			canvas.draw_circle(hand, 1.9, ResidentPainter.SKIN)
		ResidentActions.Act.BROADCAST:
			_microphone(canvas, frame, pose)
		ResidentActions.Act.MIX:
			var flask: PackedVector2Array = [
				hand + Vector2(-1.5, -8),
				hand + Vector2(1.5, -8),
				hand + Vector2(5, 1),
				hand + Vector2(-5, 1)
			]
			canvas.draw_colored_polygon(flask, GLASS)
			canvas.draw_rect(Rect2(hand + Vector2(-3.6, -2.4), Vector2(7.2, 3.0)), POTION)
			flask.append(flask[0])
			canvas.draw_polyline(flask, OUTLINE, 1.2)
			for bubble: int in 2:
				var rise: float = fposmod(frame / 6.0 + bubble / 2.0, 1.0)
				canvas.draw_circle(
					hand + Vector2(2.5 * bubble - 1.0, -10.0 - 8.0 * rise), 1.4, POTION
				)
			canvas.draw_circle(hand + Vector2(0, 1), 1.9, ResidentPainter.SKIN)
		ResidentActions.Act.SNIP:
			var gap: float = 3.0 if frame % 2 == 0 else 0.6
			for side: float in [-1.0, 1.0]:
				canvas.draw_line(hand, hand + Vector2(7, side * gap), OUTLINE, 2.8)
				canvas.draw_line(hand, hand + Vector2(7, side * gap), STEEL, 1.4)
		ResidentActions.Act.LIFT:
			_dumbbell(canvas, pose.hand_near)
			_dumbbell(canvas, pose.hand_far)
		ResidentActions.Act.WATCH:
			_box(canvas, Rect2(hand + Vector2(-4, -3), Vector2(10, 5)), DARK_STEEL)
			canvas.draw_circle(hand + Vector2(6, -0.5), 1.8, GLASS)
			canvas.draw_circle(hand + Vector2(-1, 2), 1.9, ResidentPainter.SKIN)
		ResidentActions.Act.THROW:
			var dart: Vector2 = hand
			if frame >= 4:
				var flight: Array[float] = [17.0, 23.0, 24.0, 24.0]
				dart = Vector2(flight[frame - 4], -30.0)
			canvas.draw_line(dart + Vector2(-3, 0), dart + Vector2(2, 0), OUTLINE, 2.4)
			canvas.draw_line(dart + Vector2(-4, -1.5), dart + Vector2(-2, 0), RED, 1.6)
		ResidentActions.Act.CARDS:
			_table(canvas, -15.0)
			for card: int in 1 + frame / 2:
				_box(canvas, Rect2(9.0 + 4.5 * card, -17.5, 3.5, 2.5), PAPER)
			if frame in [1, 2, 3]:
				_box(canvas, Rect2(hand + Vector2(-1, -4), Vector2(4, 5.5)), PAPER)


static func _box(canvas: CanvasItem, rect: Rect2, color: Color) -> void:
	canvas.draw_rect(rect.grow(1.0), OUTLINE)
	canvas.draw_rect(rect, color)


## A planter on the floor, with its young plants.
static func _planter(canvas: CanvasItem, frame: int) -> void:
	for plant: int in 3:
		var root: Vector2 = Vector2(14.0 + 5.5 * plant, -9.0)
		var sway: float = 0.6 if frame % 4 < 2 else -0.6
		var top: Vector2 = root + Vector2(sway, -6.0 - 2.5 * (plant % 2))
		canvas.draw_line(root, top, OUTLINE, 2.6)
		canvas.draw_line(root, top, LEAF, 1.4)
		for side: float in [-1.0, 1.0]:
			canvas.draw_circle(top + Vector2(2.4 * side, 0.6), 2.9, OUTLINE)
			canvas.draw_circle(top + Vector2(2.4 * side, 0.6), 2.1, LEAF_LIGHT)
	_box(canvas, Rect2(10, -9, 20, 9), WOOD)


## A watering can in the hand, its spout over the planter, pouring when tipped.
static func _watering_can(canvas: CanvasItem, frame: int, hand: Vector2) -> void:
	var pouring: bool = frame >= 2 and frame <= 6
	var tilt: float = 0.45 if pouring else 0.0
	var body: Vector2 = hand + Vector2(1.5, 2.5)
	var spout: Vector2 = body + Vector2.from_angle(tilt - 0.35) * 9.0
	canvas.draw_line(body, spout, OUTLINE, 3.6)
	canvas.draw_line(body, spout, TIN, 2.0)
	_box(canvas, Rect2(body + Vector2(-3.5, -2.5), Vector2(7, 6)), TIN)
	canvas.draw_arc(hand + Vector2(1.0, 0.5), 3.2, PI, TAU, 8, OUTLINE, 1.6)
	canvas.draw_circle(hand, 1.9, ResidentPainter.SKIN)
	if pouring:
		for drop: int in 4:
			var fall: float = fposmod(frame / 5.0 + drop / 4.0, 1.0)
			var at: Vector2 = spout + Vector2(3.5 * fall, 1.0 + 8.0 * fall)
			canvas.draw_circle(at, 1.1, WATER)


static func _table(canvas: CanvasItem, top: float) -> void:
	canvas.draw_line(Vector2(11, top), Vector2(11, 0), OUTLINE, 3.0)
	canvas.draw_line(Vector2(22, top), Vector2(22, 0), OUTLINE, 3.0)
	_box(canvas, Rect2(8, top, 17, 2.5), WOOD)


static func _anvil(canvas: CanvasItem, frame: int) -> void:
	_box(canvas, Rect2(12, -10, 8, 10), WOOD)
	_box(canvas, Rect2(8, -15, 15, 4), DARK_STEEL)
	if frame != 4:
		return
	for ray: int in 5:
		var out: Vector2 = Vector2.from_angle(-PI * (0.1 + 0.2 * ray))
		canvas.draw_line(Vector2(14, -17) + out * 4.0, Vector2(14, -17) + out * 9.0, SPARK, 1.6)


static func _dumbbell(canvas: CanvasItem, hand: Vector2) -> void:
	canvas.draw_line(hand + Vector2(-3.5, 0), hand + Vector2(3.5, 0), OUTLINE, 2.4)
	for side: float in [-3.5, 3.5]:
		_box(canvas, Rect2(hand + Vector2(side - 1.0, -2.5), Vector2(2, 5)), DARK_STEEL)


## A microphone on its stand, and the headphones of the speaker.
static func _microphone(canvas: CanvasItem, frame: int, pose: ResidentPose) -> void:
	_box(canvas, Rect2(11, -17, 14, 17), WOOD)
	canvas.draw_line(Vector2(17, -18), Vector2(15, -31), OUTLINE, 2.2)
	canvas.draw_circle(Vector2(14.5, -32.5), 3.6, OUTLINE)
	canvas.draw_circle(Vector2(14.5, -32.5), 2.5, STEEL)
	var head: Vector2 = Vector2(pose.lean + 0.8, ResidentPose.HEAD + pose.drop) + pose.head
	canvas.draw_arc(head, 8.6, PI * 1.08, PI * 1.72, 8, DARK_STEEL, 2.4)
	_box(canvas, Rect2(head + Vector2(-5.5, -1.5), Vector2(3, 4.5)), DARK_STEEL)
	# Waves of the voice on the air.
	for wave: int in 2:
		if (frame + wave) % 3 != 0:
			canvas.draw_arc(Vector2(14.5, -32.5), 6.0 + 3.0 * wave, -0.7, 0.7, 6, SPARK, 1.2)


## A bucket swung with both hands, and the water that flies from it.
static func _bucket(canvas: CanvasItem, frame: int, hand: Vector2) -> void:
	var tilt: float = [0.0, -0.4, 0.4, 1.4, 1.6, 0.6][frame]
	var body: PackedVector2Array = []
	for corner: Vector2 in [Vector2(-4, -4), Vector2(5, -4), Vector2(3.5, 5), Vector2(-2.5, 5)]:
		body.append(hand + corner.rotated(tilt))
	canvas.draw_colored_polygon(body, TIN)
	body.append(body[0])
	canvas.draw_polyline(body, OUTLINE, 1.4)
	if frame < 3:
		return
	var far: float = [0.0, 0.0, 0.0, 0.4, 0.75, 1.0][frame]
	for drop: int in 14:
		var t: float = far * (0.35 + 0.65 * drop / 13.0)
		var at: Vector2 = hand + Vector2(5.0 + 52.0 * t, -4.0 - 18.0 * t + 34.0 * t * t)
		at.y += (drop % 3 - 1) * 2.5
		canvas.draw_circle(at, 2.6 - 1.2 * t, WATER)


## The trail of a fast blow.
static func _swoosh(canvas: CanvasItem, at: Vector2, radius: float) -> void:
	canvas.draw_arc(at, radius, -1.2, 1.2, 8, Color(1, 1, 1, 0.8), 2.0)
