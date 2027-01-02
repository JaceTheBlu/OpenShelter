class_name TitleBackdrop
extends Control
## The picture behind the title screen (docs/ROADMAP.md R.60): the ruins of 1987 at dusk and,
## below the ground, a cut through a small lit shelter whose residents walk and work. The rooms
## are the sprites of the loaded packs and the residents are drawn by `ResidentPainter`, as in
## the shelter view. Display only; nothing moves with `Motion.calm()`.

const SKY: Array[Color] = [
	Color(0.07, 0.08, 0.19),
	Color(0.25, 0.18, 0.34),
	Color(0.74, 0.34, 0.31),
	Color(0.99, 0.66, 0.36),
]
const SKY_STOPS: Array[float] = [0.0, 0.45, 0.82, 1.0]
const FAR_RUINS: Color = Color(0.4, 0.21, 0.33)
const NEAR_RUINS: Color = Color(0.2, 0.11, 0.2)
const LIT: Color = Color(1.0, 0.72, 0.34)
const GROUND: Color = Color(0.2, 0.13, 0.12)
const GROUND_DEEP: Color = Color(0.07, 0.05, 0.08)
const EARTH_LIP: Color = Color(0.45, 0.3, 0.2)
const CONCRETE: Color = Color(0.55, 0.52, 0.48)
const CONCRETE_DARK: Color = Color(0.3, 0.28, 0.28)
const OUTLINE: Color = Color(0.06, 0.04, 0.07)
const DUST: Color = Color(1.0, 0.86, 0.62)
## Height of the ground, as a part of the height of the screen.
const HORIZON: float = 0.485
const ROOM: Vector2 = Vector2(240, 160)
const SHAFT: float = 56.0
const GAP: float = 6.0
const MARGIN_RIGHT: float = 22.0
## Rooms of the two floors, from the shaft outwards; the first ones found in the packs.
const FLOORS: Array[Array] = [
	["generator", "kitchen", "dormitory"], ["water_plant", "radio", "greenhouse"]
]
const OUTFITS: Array[Color] = [
	Color(0.27, 0.52, 0.72),
	Color(0.74, 0.38, 0.22),
	Color(0.35, 0.55, 0.36),
	Color(0.68, 0.56, 0.24),
	Color(0.55, 0.36, 0.6),
	Color(0.62, 0.24, 0.26),
]
## Per resident: floor (0 surface), first and last place from the left of the shelter, speed in
## pixels per second (0: at work), action at work, hair style, female, outfit.
const PEOPLE: Array[Array] = [
	[0, 96.0, 430.0, 24.0, ResidentActions.Act.WALK, "quiff", false, 1],
	[1, 92.0, 92.0, 0.0, ResidentActions.Act.CRANK, "cropped", false, 0],
	[1, 340.0, 500.0, 26.0, ResidentActions.Act.WALK, "ponytail", true, 2],
	[1, 670.0, 670.0, 0.0, ResidentActions.Act.TALK, "bun", true, 3],
	[2, 110.0, 250.0, 20.0, ResidentActions.Act.WALK, "curly", false, 5],
	[2, 400.0, 400.0, 0.0, ResidentActions.Act.BROADCAST, "bob", true, 4],
	[2, 610.0, 745.0, 16.0, ResidentActions.Act.WALK, "long", true, 1],
]
const MOTES: int = 90

## Seconds shown; only moves while the effects are not calm (public for the captures).
var time: float = 0.0

var _textures: Array = []
var _live: Control = Control.new()
var _painter: ResidentPainter = ResidentPainter.new()
var _pose: ResidentPose = ResidentPose.new()


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true
	_live.set_anchors_preset(Control.PRESET_FULL_RECT)
	_live.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_live.draw.connect(_draw_live)
	add_child(_live)
	resized.connect(queue_redraw)


## Takes the rooms of `content`.
func show_rooms(content: Content) -> void:
	_textures.clear()
	var spare: Array[Texture2D] = []
	var by_name: Dictionary = {}
	for def: Dictionary in content.room_defs():
		var id: String = def.get("id", "")
		var texture: Texture2D = content.room_texture(id, 2, 1)
		if texture != null:
			by_name[id.get_slice(":", 1)] = texture
			spare.append(texture)
	var next: int = 0
	for names: Array in FLOORS:
		var floor_textures: Array[Texture2D] = []
		for wanted: String in names:
			if by_name.has(wanted):
				floor_textures.append(by_name[wanted])
			elif not spare.is_empty():
				floor_textures.append(spare[next % spare.size()])
				next += 1
		_textures.append(floor_textures)
	queue_redraw()


func _process(delta: float) -> void:
	if Motion.calm():
		return
	time += delta
	_live.queue_redraw()


func _left() -> float:
	return size.x - MARGIN_RIGHT - SHAFT - 3.0 * (ROOM.x + GAP)


func _horizon() -> float:
	return roundf(size.y * HORIZON)


## Floor on which the residents of `level` stand.
func _floor_y(level: int) -> float:
	if level == 0:
		return _horizon()
	return _horizon() + 18.0 + level * (ROOM.y + GAP) - GAP - 7.0


func _draw() -> void:
	var horizon: float = _horizon()
	_draw_sky(horizon)
	_draw_skyline(horizon)
	_draw_ground(horizon)
	_draw_shelter(horizon)
	_live.queue_redraw()


func _draw_sky(horizon: float) -> void:
	for index: int in SKY.size() - 1:
		_band(
			horizon * SKY_STOPS[index], horizon * SKY_STOPS[index + 1], SKY[index], SKY[index + 1]
		)
	var random: RandomNumberGenerator = RandomNumberGenerator.new()
	random.seed = 1987
	for index: int in 110:
		var star: Vector2 = Vector2(random.randf() * size.x, random.randf() * horizon * 0.5)
		var side: float = random.randf_range(1.0, 2.4)
		draw_rect(Rect2(star, Vector2(side, side)), Color(1, 1, 1, random.randf_range(0.15, 0.7)))
	var sun: Vector2 = Vector2(size.x * 0.62, horizon - 44.0)
	for ring: Array in [[74.0, 0.08], [52.0, 0.14], [34.0, 1.0]]:
		var radius: float = ring[0]
		var alpha: float = ring[1]
		draw_circle(sun, radius, Color(1.0, 0.85, 0.55, alpha))


func _band(top: float, bottom: float, from: Color, to: Color) -> void:
	var corners: PackedVector2Array = [
		Vector2(0, top), Vector2(size.x, top), Vector2(size.x, bottom), Vector2(0, bottom)
	]
	draw_polygon(corners, PackedColorArray([from, from, to, to]))


## Two rows of broken tower blocks, a chimney, a church spire, pylons and a dead crane.
func _draw_skyline(horizon: float) -> void:
	var random: RandomNumberGenerator = RandomNumberGenerator.new()
	random.seed = 12
	var x: float = -10.0
	while x < size.x:
		var width: float = random.randf_range(44.0, 92.0)
		var height: float = random.randf_range(28.0, 88.0)
		_block(Vector2(x, horizon), Vector2(width, height), FAR_RUINS, random, 0.04)
		x += width + random.randf_range(2.0, 30.0)
	# A church without its cross, a chimney and a crane.
	var spire: float = size.x * 0.46
	_shape(
		[[-22, 0], [-22, -62], [-9, -70], [0, -132], [5, -104], [9, -70], [22, -62], [22, 0]],
		Vector2(spire, horizon),
		NEAR_RUINS
	)
	var stack: float = size.x * 0.79
	_shape(
		[[-15, 0], [-9, -128], [-3, -116], [3, -138], [9, -124], [15, 0]],
		Vector2(stack, horizon),
		NEAR_RUINS
	)
	var crane: Vector2 = Vector2(size.x * 0.92, horizon)
	draw_line(crane, crane + Vector2(0, -150), NEAR_RUINS, 6.0)
	draw_line(crane + Vector2(-96, -138), crane + Vector2(30, -150), NEAR_RUINS, 5.0)
	draw_line(crane + Vector2(0, -172), crane + Vector2(-96, -138), NEAR_RUINS, 2.0)
	draw_line(crane + Vector2(0, -172), crane + Vector2(0, -150), NEAR_RUINS, 4.0)
	draw_line(crane + Vector2(-70, -140), crane + Vector2(-70, -96), NEAR_RUINS, 1.5)
	x = 24.0
	while x < size.x:
		var width: float = random.randf_range(54.0, 110.0)
		var height: float = random.randf_range(20.0, 62.0)
		_block(Vector2(x, horizon), Vector2(width, height), NEAR_RUINS, random, 0.09)
		x += width + random.randf_range(60.0, 150.0)


## A tower block standing on `foot`, its top broken, a few windows still lit.
func _block(
	foot: Vector2, block: Vector2, color: Color, random: RandomNumberGenerator, lit: float
) -> void:
	var roof: PackedVector2Array = [foot]
	for step: int in 5:
		var at: float = block.x * step / 4.0
		roof.append(foot + Vector2(at, -block.y + random.randf_range(-9.0, 9.0)))
	roof.append(foot + Vector2(block.x, 0))
	draw_colored_polygon(roof, color)
	var y: float = 20.0
	while y < block.y - 10.0:
		var x: float = 8.0
		while x < block.x - 10.0:
			var window: Rect2 = Rect2(foot + Vector2(x, -y), Vector2(5, 7))
			var shine: float = random.randf()
			if shine < lit:
				draw_rect(window, Color(LIT, 0.85))
			elif shine < 0.6:
				draw_rect(window, Color(OUTLINE, 0.45))
			x += 13.0
		y += 16.0


func _shape(points: Array, at: Vector2, color: Color) -> void:
	var polygon: PackedVector2Array = PackedVector2Array()
	for point: Array in points:
		var x: float = point[0]
		var y: float = point[1]
		polygon.append(at + Vector2(x, y))
	draw_colored_polygon(polygon, color)


func _draw_ground(horizon: float) -> void:
	_band(horizon, size.y, GROUND, GROUND_DEEP)
	draw_rect(Rect2(0, horizon - 3, size.x, 8), EARTH_LIP)
	draw_rect(Rect2(0, horizon - 3, size.x, 2), EARTH_LIP.lightened(0.3))
	var random: RandomNumberGenerator = RandomNumberGenerator.new()
	random.seed = 3
	for index: int in 260:
		var at: Vector2 = Vector2(random.randf() * size.x, random.randf_range(horizon + 12, size.y))
		draw_circle(at, random.randf_range(2.0, 5.0), Color(1.0, 0.86, 0.68, 0.07))


func _draw_shelter(horizon: float) -> void:
	var left: float = _left()
	var depth: float = 2.0 * (ROOM.y + GAP)
	var cut: Rect2 = Rect2(left - 8, horizon + 10, size.x - MARGIN_RIGHT - left + 16, depth + 10)
	draw_rect(cut.grow(4.0), OUTLINE)
	draw_rect(cut, CONCRETE_DARK)
	# The shaft of the lift and its ladder.
	var shaft: Rect2 = Rect2(left, horizon + 10, SHAFT - GAP, depth + 4)
	draw_rect(shaft, Color(0.1, 0.08, 0.1))
	for side: float in [12.0, 38.0]:
		draw_line(
			shaft.position + Vector2(side, 0), Vector2(left + side, shaft.end.y), CONCRETE, 3.0
		)
	var rung: float = shaft.position.y + 8.0
	while rung < shaft.end.y:
		draw_line(Vector2(left + 12, rung), Vector2(left + 38, rung), CONCRETE, 2.0)
		rung += 14.0
	for level: int in _textures.size():
		var floor_textures: Array = _textures[level]
		for index: int in floor_textures.size():
			var texture: Texture2D = floor_textures[index]
			var at: Vector2 = Vector2(
				left + SHAFT + index * (ROOM.x + GAP), horizon + 18.0 + level * (ROOM.y + GAP)
			)
			draw_texture_rect(texture, Rect2(at, ROOM), false)
			draw_rect(Rect2(at, ROOM), OUTLINE, false, 3.0)
	_draw_hut(Vector2(left + 23.0, horizon))


## The blockhouse over the shaft, with its door, its lamp and its vent.
func _draw_hut(foot: Vector2) -> void:
	var body: PackedVector2Array = [
		foot + Vector2(-44, 0),
		foot + Vector2(-38, -50),
		foot + Vector2(-22, -66),
		foot + Vector2(40, -66),
		foot + Vector2(54, -50),
		foot + Vector2(60, 0),
	]
	draw_colored_polygon(body, CONCRETE)
	body.append(body[0])
	draw_polyline(body, OUTLINE, 3.0)
	draw_rect(Rect2(foot + Vector2(-16, -44), Vector2(30, 44)), OUTLINE)
	draw_rect(Rect2(foot + Vector2(-13, -41), Vector2(24, 41)), LIT)
	draw_rect(Rect2(foot + Vector2(24, -44), Vector2(22, 12)), Color(0.94, 0.75, 0.2))
	for stripe: float in [28.0, 36.0]:
		draw_line(foot + Vector2(stripe, -44), foot + Vector2(stripe - 4, -32), OUTLINE, 4.0)
	draw_rect(Rect2(foot + Vector2(28, -92), Vector2(9, 26)), CONCRETE_DARK)
	draw_rect(Rect2(foot + Vector2(24, -96), Vector2(17, 7)), OUTLINE)
	draw_circle(foot + Vector2(-1, -54), 12.0, Color(LIT, 0.25))
	draw_circle(foot + Vector2(-1, -54), 4.5, LIT)


func _draw_live() -> void:
	var left: float = _left()
	for index: int in PEOPLE.size():
		_draw_person(left, index, PEOPLE[index])
	_draw_dust()


func _draw_person(left: float, index: int, person: Array) -> void:
	var level: int = person[0]
	var from: float = person[1]
	var to: float = person[2]
	var speed: float = person[3]
	var act: ResidentActions.Act = person[4]
	var x: float = from
	var side: float = 1.0
	var frame: int = 0
	if speed > 0.0:
		# To and fro, the stride following the distance walked.
		var span: float = to - from
		var walked: float = time * speed + index * 137.0
		var turn: float = fposmod(walked, 2.0 * span)
		x = from + (turn if turn < span else 2.0 * span - turn)
		side = 1.0 if turn < span else -1.0
		var frames: int = ResidentActions.frame_count(act)
		frame = int(walked / ResidentView.STRIDE * frames) % frames
	else:
		frame = ResidentActions.frame_at(act, time + index)
		side = -1.0 if index % 2 == 0 else 1.0
	var at: Vector2 = Vector2(left + x, _floor_y(level))
	var outfit: int = person[7]
	var style: String = person[5]
	var female: bool = person[6]
	_painter.outfit = OUTFITS[outfit]
	_painter.hair = Color(0.22, 0.13, 0.08) if index % 2 == 0 else Color(0.72, 0.47, 0.2)
	_painter.style = style
	_painter.female = female
	_painter.beard = index == 1
	_painter.mood = ResidentPainter.Mood.HAPPY
	ResidentActions.pose(_pose, act, frame)
	var grown: Vector2 = Vector2(1.5, 1.5)
	_live.draw_set_transform(at, 0.0, Vector2(grown.x, 0.24 * grown.y))
	_live.draw_circle(Vector2.ZERO, 11.0, Color(0, 0, 0, 0.35))
	_live.draw_set_transform(at, 0.0, Vector2(side * grown.x, grown.y))
	ResidentProps.behind(_live, act, frame)
	_painter.paint(_live, _pose)
	ResidentProps.front(_live, act, frame, _pose)
	_live.draw_set_transform(Vector2.ZERO)


## Slow motes of dust drifting in the evening light.
func _draw_dust() -> void:
	var random: RandomNumberGenerator = RandomNumberGenerator.new()
	random.seed = 41
	for index: int in MOTES:
		var speed: float = random.randf_range(4.0, 22.0)
		var x: float = fposmod(random.randf() * size.x + time * speed, size.x)
		var y: float = random.randf() * (_horizon() + 40.0) + sin(time * 0.6 + index) * 7.0
		var alpha: float = random.randf_range(0.12, 0.45) * (0.75 + 0.25 * sin(time * 1.7 + index))
		_live.draw_circle(Vector2(x, y), random.randf_range(0.8, 2.2), Color(DUST, alpha))
