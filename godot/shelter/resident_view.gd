# gdlint: disable=max-public-methods
class_name ResidentView
extends Node2D
## One resident of the cross-section view, walking from one end of its room to the other.
##
## The walk, the working posture and the reactions are only display effects (a local random
## generator chooses the pauses): they have no effect on the game. The view is reused by
## `ResidentLayer` (object pool, docs/PERFORMANCE.md § 6), redraws only when its pose changes and
## stops animating off screen.

## On the way to another room (R.16): walking, waiting for a cabin or riding it.
enum Travel { NONE, WALK, WAIT, RIDE }

const FADE: float = 0.25
const BODY_SIZE: Vector2 = Vector2(16, 30)
const HEAD_RADIUS: float = 7.0
const SKIN: Color = Color(0.93, 0.78, 0.62)
const OUTLINE: Color = Color(0.05, 0.05, 0.08)
const HIGHLIGHT: Color = Color(1.0, 0.9, 0.3, 0.45)
const SHADOW: Color = Color(0.0, 0.0, 0.0, 0.35)
const TOOL: Color = Color(0.78, 0.82, 0.88)
const WOOD: Color = Color(0.55, 0.34, 0.18)
## Colours of a resident whose pack gives no appearance.
const DEFAULT_OUTFIT: Color = Color(0.27, 0.55, 0.85)
const DEFAULT_HAIR: Color = Color(0.2, 0.13, 0.09)
const SPEED: float = 40.0
const MAX_PAUSE: float = 2.5
## Shortest and longest stay at a work spot, in seconds.
const WORK_PAUSE: Vector2 = Vector2(2.5, 6.0)
## Poses per second and poses of a cycle of walk or work.
const POSE_RATE: float = 9.0
const POSES: int = 4
## Duration and height of the hop of `react`.
const REACT_TIME: float = 0.55
const REACT_HEIGHT: float = 14.0
## Size of a child.
const CHILD_SCALE: float = 0.65
## Lowest point of the tunic of a woman, above the floor.
const TUNIC_HEM: float = -7.0
## Badge of a pregnancy, above the head.
const BADGE_BACK: Color = Color(1.0, 0.94, 0.96)
const HEART: Color = Color(0.95, 0.3, 0.5)
const PET_SIZE: float = 22.0
const PET_DISTANCE: float = 17.0
## Radius of the area that grabs the resident (T1.24).
const GRAB_RADIUS: float = 22.0

## Identifier of the resident shown; `-1` when the view is in the pool.
var resident_id: int = -1
## Room of the resident (`-1`: no room, shown in the entrance).
var room_id: int = -1
## Horizontal range of the walk and the floor line, in the coordinates of the parent.
var walk_left: float = 0.0
var walk_right: float = 0.0
## The resident is being dragged (T1.24): it does not walk.
var held: bool = false
## An item is carried over the resident (T1.54): it stands still and is circled.
var targeted: bool = false
## The room of the resident is producing: it works between two walks (T1.42).
var working: bool = false
## What the resident does on its way (`Journeys` moves it then).
var travel: Travel = Travel.NONE

var _female: bool = false
var _pregnant: bool = false
## Where the resident goes to meet its partner (`NAN`: nowhere) and where it then looks.
var _meet_x: float = NAN
var _meet_facing: float = 1.0
## The resident holds a weapon (T3.11).
var _armed: bool = false
## Sprite of the animal of the resident (T5.17), drawn behind its feet.
var _pet: Texture2D
var _color: Color = DEFAULT_OUTFIT
var _hair: Color = DEFAULT_HAIR
## Shape of the haircut (`id` of the pack) and beard.
var _style: String = ""
var _beard: bool = false
var _target: float = 0.0
var _pause: float = 0.0
var _time: float = 0.0
var _react: float = 0.0
var _pose: int = -1
var _facing: float = 1.0
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _notifier: VisibleOnScreenNotifier2D = VisibleOnScreenNotifier2D.new()
var _fade: Tween


func _init() -> void:
	_notifier.rect = Rect2(-GRAB_RADIUS, -BODY_SIZE.y - 2 * HEAD_RADIUS, 2 * GRAB_RADIUS, 48)
	_notifier.screen_entered.connect(set_process.bind(true))
	_notifier.screen_exited.connect(set_process.bind(false))
	add_child(_notifier)


## Binds the view to `resident` (a `Résident` dictionary of the snapshot).
func bind(resident: Dictionary) -> void:
	resident_id = resident.get("id", 0)
	_show_look(resident)
	_female = resident.get("sex", "") == "female"
	_meet_x = NAN
	_rng.seed = resident_id
	_time = _rng.randf()
	_react = 0.0
	queue_redraw()


## Shows what changes during the life of `resident`: a child is smaller, a pregnancy shows.
func show_state(resident: Dictionary) -> void:
	var child: bool = resident.get("stage", "") == "child"
	var pregnant: bool = resident.get("pregnancy") != null
	var size_scale: Vector2 = Vector2.ONE * (CHILD_SCALE if child else 1.0)
	var armed: bool = resident.get("weapon") != null
	var female: bool = resident.get("sex", "") == "female"
	_show_look(resident)
	if pregnant != _pregnant or size_scale != scale or armed != _armed or female != _female:
		_female = female
		_pregnant = pregnant
		_armed = armed
		scale = size_scale
		queue_redraw()


## Takes the haircut and the colours of `resident` (`look` of the snapshot).
func _show_look(resident: Dictionary) -> void:
	var look: Dictionary = resident.get("look", {})
	var outfit: Color = _color_of(look.get("outfit"), DEFAULT_OUTFIT)
	var hair: Color = _color_of(look.get("hair"), DEFAULT_HAIR)
	var style: String = str(look.get("style", ""))
	var beard: bool = look.get("beard", false)
	if outfit != _color or hair != _hair or style != _style or beard != _beard:
		_color = outfit
		_hair = hair
		_style = style
		_beard = beard
		queue_redraw()


static func _color_of(html: Variant, fallback: Color) -> Color:
	if not html is String:
		return fallback
	var text: String = html
	return Color.from_string(text, fallback)


## Colour of the clothes (for the tests).
func outfit_color() -> Color:
	return _color


## Colour of the hair (for the tests).
func hair_color() -> Color:
	return _hair


## Shape of the haircut (for the tests).
func hair_style() -> String:
	return _style


## `true` if a beard is drawn (for the tests).
func shows_beard() -> bool:
	return _beard


## `true` if a weapon is drawn in the hand of the resident (for the tests).
func shows_weapon() -> bool:
	return _armed


## `true` if the resident is drawn as a woman (for the tests).
func shows_female() -> bool:
	return _female


## The resident walks to `x` and stays there, looking to `facing` (1: right, -1: left).
func meet(x: float, facing: float) -> void:
	_meet_x = clampf(x, walk_left, walk_right)
	_meet_facing = facing


## The resident goes back to its own walk.
func part() -> void:
	if not is_nan(_meet_x):
		_meet_x = NAN
		_pause = 0.0


## `true` if the resident has reached its partner.
func is_meeting() -> bool:
	return not is_nan(_meet_x) and is_equal_approx(position.x, _meet_x)


## Where the resident looks: 1 to the right, -1 to the left (for the tests).
func facing() -> float:
	return _facing


## `true` if the pregnancy of the resident is drawn (for the tests).
func shows_pregnancy() -> bool:
	return _pregnant


## Shows the animal of the resident (`null`: none).
func show_pet(texture: Texture2D) -> void:
	if texture != _pet:
		_pet = texture
		queue_redraw()


## Sprite of the animal drawn next to the resident, or `null` (for the tests).
func shown_pet() -> Texture2D:
	return _pet


## Puts the resident in the walk range `left`…`right` on the floor line `floor_y`; it is placed
## at a random point of it if it comes from another room. A resident on its way only takes the
## new range.
func place(new_room: int, left: float, right: float, floor_y: float) -> void:
	var moved: bool = new_room != room_id or not visible
	set_home(new_room, left, right)
	if travel != Travel.NONE:
		return
	if moved:
		position = spot(floor_y)
		_pause = 0.0
	else:
		position = Vector2(clampf(position.x, walk_left, walk_right), floor_y)
	_target = _rng.randf_range(walk_left, walk_right)
	show()


## Takes room `new_room` and its walk range, without moving.
func set_home(new_room: int, left: float, right: float) -> void:
	room_id = new_room
	walk_left = left
	walk_right = maxf(left, right)


## A random point of the walk range on the floor line `floor_y`.
func spot(floor_y: float) -> Vector2:
	return Vector2(_rng.randf_range(walk_left, walk_right), floor_y)


## Starts or ends a way to another room.
func set_travel(mode: Travel) -> void:
	if mode == travel:
		return
	travel = mode
	if mode == Travel.NONE:
		_pause = 0.0
		_target = clampf(position.x, walk_left, walk_right)
	queue_redraw()


## Looks towards `x`.
func head_to(x: float) -> void:
	if not is_equal_approx(x, position.x):
		_facing = signf(x - position.x)


## Appears softly (a move without a way, R.16).
func fade_in() -> void:
	reset_fade()
	modulate.a = 0.0
	_fade = create_tween()
	_fade.tween_property(self, "modulate:a", 1.0, FADE)


func reset_fade() -> void:
	if _fade != null:
		_fade.kill()
		_fade = null
	modulate.a = 1.0


## `true` if `point` (coordinates of the parent) is on the resident.
func is_under(point: Vector2) -> bool:
	return distance_to_body(point) <= GRAB_RADIUS


## Distance from `point` (coordinates of the parent) to the middle of the body.
func distance_to_body(point: Vector2) -> float:
	return point.distance_to(position + Vector2(0, -BODY_SIZE.y / 2.0))


## A small hop with sparks, when the resident is dropped (T1.42).
func react() -> void:
	_react = REACT_TIME
	queue_redraw()


## `true` during the hop of `react`.
func is_reacting() -> bool:
	return _react > 0.0


## Moves the resident towards its target, then waits and chooses another spot.
func walk(delta: float) -> void:
	if held or targeted or travel != Travel.NONE:
		return
	if not is_nan(_meet_x):
		_walk_to_meeting(delta)
		return
	if _pause > 0.0:
		_pause -= delta
		return
	_facing = 1.0 if _target >= position.x else -1.0
	position.x = move_toward(position.x, _target, SPEED * delta)
	if is_equal_approx(position.x, _target):
		if working:
			_pause = _rng.randf_range(WORK_PAUSE.x, WORK_PAUSE.y)
		else:
			_pause = _rng.randf_range(0.0, MAX_PAUSE)
		var middle: float = (walk_left + walk_right) / 2.0
		_target = walk_left if _target > middle else walk_right


func _walk_to_meeting(delta: float) -> void:
	if is_equal_approx(position.x, _meet_x):
		_facing = _meet_facing
		return
	_facing = 1.0 if _meet_x >= position.x else -1.0
	position.x = move_toward(position.x, _meet_x, SPEED * delta)
	if is_equal_approx(position.x, _meet_x):
		_facing = _meet_facing
		queue_redraw()


## Advances the pose; the view is redrawn only when it changes.
func animate(delta: float) -> void:
	_time += delta
	var reacting: bool = _react > 0.0
	_react = maxf(_react - delta, 0.0)
	var pose: int = int(_time * POSE_RATE) % POSES
	if pose != _pose or reacting:
		_pose = pose
		queue_redraw()


func _process(delta: float) -> void:
	walk(delta)
	animate(delta)


func _draw() -> void:
	var walking: bool = _pause <= 0.0 and not held and not targeted and not is_meeting()
	if travel != Travel.NONE and not held:
		walking = travel == Travel.WALK
	var lift: float = 0.0
	if _react > 0.0:
		lift = sin(PI * _react / REACT_TIME) * REACT_HEIGHT
	elif walking and _pose % 2 == 1:
		lift = 2.0
	draw_set_transform(Vector2.ZERO, 0.0, Vector2(1.0, 0.3))
	draw_circle(Vector2.ZERO, 11.0, SHADOW)
	if _pet != null:
		_draw_pet(walking)
	draw_set_transform(Vector2(0, -lift))
	if held or targeted:
		draw_circle(Vector2(0, -BODY_SIZE.y / 2.0), GRAB_RADIUS, HIGHLIGHT)
	if _female:
		_draw_long_hair()
	_draw_legs(walking)
	_draw_body()
	if _pregnant:
		_draw_belly()
	_draw_arms(walking)
	if _armed and not held and not _is_working(walking):
		_draw_weapon(walking)
	_draw_head()
	if _pregnant:
		_draw_pregnancy_badge()
	if _react > 0.0:
		_draw_sparks()


func _is_working(walking: bool) -> bool:
	return working and not walking and travel == Travel.NONE


## The animal follows behind, on the floor.
func _draw_pet(walking: bool) -> void:
	var bob: float = 1.0 if walking and _pose % 2 == 1 else 0.0
	var at: Vector2 = Vector2(-PET_DISTANCE * _facing, -bob)
	# Drawn mirrored when the resident walks to the left.
	draw_set_transform(at, 0.0, Vector2(_facing, 1.0))
	draw_texture_rect(_pet, Rect2(-PET_SIZE / 2.0, -PET_SIZE, PET_SIZE, PET_SIZE), false)


func _draw_legs(walking: bool) -> void:
	var swing: float = [0.0, 5.0, 0.0, -5.0][maxi(_pose, 0)] if walking else 0.0
	if held:
		swing = 3.0 if _pose % 2 == 0 else -3.0
	var trousers: Color = _color.darkened(0.55)
	var width: float = 3.5 if _female else 5.5
	draw_line(Vector2(-3, -12), Vector2(-4 - swing, -1), trousers, width)
	draw_line(Vector2(3, -12), Vector2(4 + swing, -1), trousers, width)


## Broad shoulders and a narrow waist for a man; narrow shoulders and a flared tunic for a
## woman: the silhouettes differ, not only their colours.
func _draw_body() -> void:
	var top: float = -BODY_SIZE.y
	var shoulder: float = 6.0 if _female else BODY_SIZE.x / 2.0 + 2.0
	var hem: float = TUNIC_HEM if _female else -11.0
	var low: float = 10.5 if _female else 6.0
	var outline: PackedVector2Array = [
		Vector2(-shoulder - 1.5, top - 1.5),
		Vector2(shoulder + 1.5, top - 1.5),
		Vector2(low + 1.5, hem + 1.5),
		Vector2(-low - 1.5, hem + 1.5),
	]
	draw_colored_polygon(outline, OUTLINE)
	var torso: PackedVector2Array = [
		Vector2(-shoulder, top),
		Vector2(shoulder, top),
		Vector2(low, hem),
		Vector2(-low, hem),
	]
	draw_colored_polygon(torso, _color)
	if _female:
		draw_line(Vector2(-6.5, -18), Vector2(6.5, -18), _color.darkened(0.35), 2.0)
	else:
		draw_rect(Rect2(-low, hem - 3.0, 2.0 * low, 3.0), _color.darkened(0.45))


## The hair of a woman that falls behind her shoulders, according to her haircut.
func _draw_long_hair() -> void:
	var head: Vector2 = Vector2(0, -BODY_SIZE.y - HEAD_RADIUS + 1)
	var back: float = -_facing
	match _style:
		"ponytail":
			var tail: Vector2 = head + Vector2(back * 8.0, -1.0)
			draw_line(tail, tail + Vector2(back * 5.0, 12.0), OUTLINE, 7.5)
			draw_line(tail, tail + Vector2(back * 5.0, 12.0), _hair, 5.0)
		"bun":
			var bun: Vector2 = head + Vector2(back * 5.0, -7.0)
			draw_circle(bun, 5.0, OUTLINE)
			draw_circle(bun, 3.8, _hair)
		"bob":
			_draw_hair_fall(head, 10.5, 6.0)
		_:
			_draw_hair_fall(head, 11.0, 13.0)


## Hair falling from the head down to `bottom`, `half` wide on each side at its end.
func _draw_hair_fall(head: Vector2, half: float, bottom: float) -> void:
	var fall: PackedVector2Array = [
		head + Vector2(-8.0, -3.0),
		head + Vector2(8.0, -3.0),
		head + Vector2(half, bottom),
		head + Vector2(-half, bottom),
	]
	draw_colored_polygon(fall, OUTLINE)
	var hair: PackedVector2Array = [
		head + Vector2(-7.0, -2.0),
		head + Vector2(7.0, -2.0),
		head + Vector2(half - 1.5, bottom - 1.0),
		head + Vector2(1.5 - half, bottom - 1.0),
	]
	draw_colored_polygon(hair, _hair)


func _draw_belly() -> void:
	var at: Vector2 = Vector2(6.0 * _facing, -16)
	draw_circle(at, 8.0, OUTLINE)
	draw_circle(at, 6.5, _color.lightened(0.12))


## A small heart in a light disc above the head of a pregnant woman.
func _draw_pregnancy_badge() -> void:
	var at: Vector2 = Vector2(0, -BODY_SIZE.y - 2.0 * HEAD_RADIUS - 8.0)
	draw_circle(at, 7.5, OUTLINE)
	draw_circle(at, 6.0, BADGE_BACK)
	draw_circle(at + Vector2(-1.8, -1.0), 2.2, HEART)
	draw_circle(at + Vector2(1.8, -1.0), 2.2, HEART)
	var tip: PackedVector2Array = [
		at + Vector2(-3.9, -0.2), at + Vector2(3.9, -0.2), at + Vector2(0, 4.2)
	]
	draw_colored_polygon(tip, HEART)


func _draw_arms(walking: bool) -> void:
	var shoulder: Vector2 = Vector2(0, -BODY_SIZE.y + 4)
	var sleeve: Color = _color.lightened(0.18)
	if held:
		draw_line(shoulder + Vector2(-7, 0), shoulder + Vector2(-13, -10), sleeve, 4.0)
		draw_line(shoulder + Vector2(7, 0), shoulder + Vector2(13, -10), sleeve, 4.0)
		return
	if _is_working(walking):
		# Hammering: the arm in front goes up and down with a tool.
		var hand: Vector2 = shoulder + Vector2(14 * _facing, -6 + 6 * absi(_pose - 2))
		draw_line(shoulder + Vector2(5 * _facing, 0), hand, sleeve, 4.0)
		draw_line(hand, hand + Vector2(3 * _facing, -7), TOOL, 3.0)
		draw_circle(hand, 2.5, SKIN)
		return
	var swing: float = [0.0, 4.0, 0.0, -4.0][maxi(_pose, 0)] if walking else 0.0
	draw_line(shoulder + Vector2(-9, 0), shoulder + Vector2(-9 + swing, 11), sleeve, 3.5)
	draw_line(shoulder + Vector2(9, 0), shoulder + Vector2(9 - swing, 11), sleeve, 3.5)


## A weapon held in the hand in front, following the swing of the arm.
func _draw_weapon(walking: bool) -> void:
	var swing: float = [0.0, 4.0, 0.0, -4.0][maxi(_pose, 0)] if walking else 0.0
	var side: float = _facing
	var hand: Vector2 = Vector2(9 * side - swing * side, -BODY_SIZE.y + 15)
	draw_line(hand + Vector2(-3 * side, 3), hand + Vector2(9 * side, -3), OUTLINE, 5.5)
	draw_line(hand + Vector2(-3 * side, 3), hand + Vector2(1 * side, 1), WOOD, 3.5)
	draw_line(hand + Vector2(1 * side, 1), hand + Vector2(9 * side, -3), TOOL, 3.0)


func _draw_head() -> void:
	var head: Vector2 = Vector2(0, -BODY_SIZE.y - HEAD_RADIUS + 1)
	draw_circle(head, HEAD_RADIUS + 1.5, OUTLINE)
	draw_circle(head, HEAD_RADIUS, SKIN)
	if _female:
		_draw_woman_hair(head)
	else:
		_draw_man_hair(head)
		if _beard:
			draw_rect(Rect2(head + Vector2(-4.5, 3), Vector2(9, 3)), _hair.darkened(0.2))
	draw_circle(head + Vector2(3 * _facing - 2, 1), 1.0, OUTLINE)
	draw_circle(head + Vector2(3 * _facing + 2, 1), 1.0, OUTLINE)


## The hair around the face of a woman.
func _draw_woman_hair(head: Vector2) -> void:
	draw_circle(head + Vector2(0, -3), HEAD_RADIUS - 0.5, _hair)
	draw_rect(Rect2(head + Vector2(-7, -3), Vector2(14, 3)), _hair)
	if _style == "bun":
		return
	var low: float = 7.0 if _style == "bob" else 5.0
	draw_line(head + Vector2(-6.5, -2), head + Vector2(-6.5, low), _hair, 2.5)
	draw_line(head + Vector2(6.5, -2), head + Vector2(6.5, low), _hair, 2.5)


func _draw_man_hair(head: Vector2) -> void:
	match _style:
		"quiff":
			draw_rect(Rect2(head + Vector2(-6, -7), Vector2(12, 4)), _hair)
			var tuft: PackedVector2Array = [
				head + Vector2(-4.0 * _facing, -7.0),
				head + Vector2(6.0 * _facing, -12.0),
				head + Vector2(7.0 * _facing, -5.0),
			]
			draw_colored_polygon(tuft, _hair)
		"curly":
			for at: Vector2 in [Vector2(-5, -4), Vector2(-2, -7), Vector2(2, -7), Vector2(5, -4)]:
				draw_circle(head + at, 3.2, _hair)
		"shaved":
			draw_arc(head, HEAD_RADIUS - 1.0, PI * 1.15, PI * 1.85, 8, Color(_hair, 0.5), 2.0)
		_:
			# Cropped hair: a flat top.
			draw_rect(Rect2(head + Vector2(-6, -7), Vector2(12, 4)), _hair)


func _draw_sparks() -> void:
	var spread: float = 1.0 - _react / REACT_TIME
	for index: int in 5:
		var angle: float = -PI * (0.15 + 0.175 * index)
		var at: Vector2 = Vector2(0, -34) + Vector2.from_angle(angle) * (10.0 + 18.0 * spread)
		draw_circle(at, 2.5 * (1.0 - spread), Color(1.0, 0.88, 0.4))
