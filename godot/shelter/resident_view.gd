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
const HEAD_RADIUS: float = ResidentPainter.HEAD_RADIUS
const OUTLINE: Color = Color(0.05, 0.05, 0.08)
const HIGHLIGHT: Color = Color(1.0, 0.9, 0.3, 0.45)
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
## Badge of a pregnancy, above the head.
const BADGE_BACK: Color = Color(1.0, 0.94, 0.96)
const HEART: Color = Color(0.95, 0.3, 0.5)
const PET_SIZE: float = 22.0
const PET_DISTANCE: float = 17.0
## Radius of the area that grabs the resident (T1.24).
const GRAB_RADIUS: float = 22.0
## On screen, under this scale the figure is drawn simpler.
const FAR_ZOOM: float = 0.6
## Shortest and longest time between two blinks, and time the eyes stay closed, in seconds.
const BLINK_EVERY: Vector2 = Vector2(2.0, 5.5)
const BLINK_TIME: float = 0.14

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
var _frame: int = -1
var _pose: ResidentPose = ResidentPose.new()
var _painter: ResidentPainter = ResidentPainter.new()
## Seconds before the next blink and seconds the eyes stay closed.
var _next_blink: float = 1.0
var _blinking: float = 0.0
## Side the figure was last drawn facing.
var _drawn_facing: float = 1.0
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
	_blinking = 0.0
	_next_blink = _rng.randf_range(0.0, BLINK_EVERY.y)
	_painter.female = _female
	queue_redraw()


## Shows what changes during the life of `resident`: a child is smaller, a pregnancy shows.
func show_state(resident: Dictionary) -> void:
	var child: bool = resident.get("stage", "") == "child"
	var pregnant: bool = resident.get("pregnancy") != null
	var size_scale: Vector2 = Vector2.ONE * (CHILD_SCALE if child else 1.0)
	var armed: bool = resident.get("weapon") != null
	var female: bool = resident.get("sex", "") == "female"
	_show_look(resident)
	var mood: ResidentPainter.Mood = ResidentPainter.mood_of(_morale_of(resident))
	if mood != _painter.mood or child != _painter.child:
		_painter.mood = mood
		_painter.child = child
		queue_redraw()
	if pregnant != _pregnant or size_scale != scale or armed != _armed or female != _female:
		_female = female
		_pregnant = pregnant
		_armed = armed
		scale = size_scale
		_painter.female = female
		_painter.pregnant = pregnant
		queue_redraw()


static func _morale_of(resident: Dictionary) -> float:
	var morale: float = resident.get("morale", 50.0)
	return morale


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
		_painter.outfit = outfit
		_painter.hair = hair
		_painter.style = style
		_painter.beard = beard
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


## Face of the resident, from its morale (for the tests).
func mood() -> ResidentPainter.Mood:
	return _painter.mood


## `true` while the eyes are closed (for the tests).
func is_blinking() -> bool:
	return _blinking > 0.0


## `true` if the resident is drawn simpler, seen from far (for the tests).
func shows_far() -> bool:
	return _painter.far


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
	var changed: bool = _blink(delta)
	var frame: int = int(_time * POSE_RATE) % POSES
	if frame != _frame or _facing != _drawn_facing:
		_frame = frame
		_drawn_facing = _facing
		changed = true
	var far: bool = _screen_zoom() < FAR_ZOOM
	if far != _painter.far:
		_painter.far = far
		changed = true
	if changed or reacting:
		queue_redraw()


## `true` when the eyes close or open.
func _blink(delta: float) -> bool:
	if _blinking > 0.0:
		_blinking -= delta
		return _blinking <= 0.0
	_next_blink -= delta
	if _next_blink > 0.0:
		return false
	_next_blink = _rng.randf_range(BLINK_EVERY.x, BLINK_EVERY.y)
	_blinking = BLINK_TIME
	return true


## Scale of the figure on the screen, without its own size (a child is not seen from farther).
func _screen_zoom() -> float:
	if not is_inside_tree():
		return 1.0
	return get_global_transform_with_canvas().get_scale().x / maxf(absf(scale.x), 0.01)


func _process(delta: float) -> void:
	walk(delta)
	animate(delta)


func _draw() -> void:
	var walking: bool = _is_walking()
	var lift: float = 0.0
	if _react > 0.0:
		lift = sin(PI * _react / REACT_TIME) * REACT_HEIGHT
	_fill_pose(walking)
	ResidentPainter.shadow(self, Vector2.ZERO, 11.0, 1.0 - lift / (2.0 * REACT_HEIGHT))
	if _pet != null:
		_draw_pet(walking)
	draw_set_transform(Vector2(0, -lift))
	if held or targeted:
		draw_circle(Vector2(0, -BODY_SIZE.y / 2.0 - 4.0), GRAB_RADIUS + 2.0, HIGHLIGHT)
	# The painter draws a resident who faces right: mirrored to look left.
	draw_set_transform(Vector2(0, -lift), 0.0, Vector2(_side(), 1.0))
	_painter.paint(self, _pose)
	if _armed and not held and not _is_working(walking):
		_draw_weapon()
	draw_set_transform(Vector2(0, -lift))
	if _pregnant:
		_draw_pregnancy_badge()
	if _react > 0.0:
		_draw_sparks()


func _is_walking() -> bool:
	if held:
		return false
	if travel != Travel.NONE:
		return travel == Travel.WALK
	return _pause <= 0.0 and not targeted and not is_meeting()


## 1 if the figure is drawn facing right, -1 if mirrored.
func _side() -> float:
	return -1.0 if _facing < 0.0 else 1.0


func _fill_pose(walking: bool) -> void:
	var front: bool = held or targeted or travel == Travel.WAIT or travel == Travel.RIDE
	_pose.reset(front)
	if _blinking > 0.0:
		_pose.eyes = ResidentPose.Eyes.CLOSED
	var step: int = maxi(_frame, 0)
	if held:
		var kick: float = 3.0 if step % 2 == 0 else -3.0
		_pose.hand_far = Vector2(-11, -42)
		_pose.hand_near = Vector2(11, -42)
		_pose.foot_far = Vector2(-4 - kick, -1)
		_pose.foot_near = Vector2(4 - kick, -1)
		_pose.eyes = ResidentPose.Eyes.WIDE
		_pose.mouth = ResidentPose.Mouth.OPEN
	elif walking:
		var swing: float = [0.0, 5.0, 0.0, -5.0][step % 4]
		_pose.drop = -1.5 if step % 2 == 1 else 0.0
		_pose.foot_far = Vector2(-swing, 0)
		_pose.foot_near = Vector2(swing, 0)
		_pose.hand_far = Vector2(-1 + swing, -17)
		_pose.hand_near = Vector2(1 - swing, -17)
	elif _is_working(walking):
		# Hammering: the arm in front goes up and down.
		_pose.hand_near = Vector2(12, -34 + 6 * absi(step % 4 - 2))


## The animal follows behind, on the floor.
func _draw_pet(walking: bool) -> void:
	var bob: float = 1.0 if walking and _frame % 2 == 1 else 0.0
	var at: Vector2 = Vector2(-PET_DISTANCE * _side(), -bob)
	# Drawn mirrored when the resident walks to the left.
	draw_set_transform(at, 0.0, Vector2(_side(), 1.0))
	draw_texture_rect(_pet, Rect2(-PET_SIZE / 2.0, -PET_SIZE, PET_SIZE, PET_SIZE), false)


func _is_working(walking: bool) -> bool:
	return working and not walking and travel == Travel.NONE


## A small heart in a light disc above the head of a pregnant woman.
func _draw_pregnancy_badge() -> void:
	var at: Vector2 = Vector2(0, ResidentPose.HEAD - 2.0 * ResidentPainter.HEAD_RADIUS - 2.0)
	draw_circle(at, 7.5, OUTLINE)
	draw_circle(at, 6.0, BADGE_BACK)
	draw_circle(at + Vector2(-1.8, -1.0), 2.2, HEART)
	draw_circle(at + Vector2(1.8, -1.0), 2.2, HEART)
	var tip: PackedVector2Array = [
		at + Vector2(-3.9, -0.2), at + Vector2(3.9, -0.2), at + Vector2(0, 4.2)
	]
	draw_colored_polygon(tip, HEART)


## A weapon held in the hand in front, following the arm.
func _draw_weapon() -> void:
	var hand: Vector2 = _pose.hand_near
	draw_line(hand + Vector2(-3, 3), hand + Vector2(9, -3), OUTLINE, 5.5)
	draw_line(hand + Vector2(-3, 3), hand + Vector2(1, 1), WOOD, 3.5)
	draw_line(hand + Vector2(1, 1), hand + Vector2(9, -3), TOOL, 3.0)


func _draw_sparks() -> void:
	var spread: float = 1.0 - _react / REACT_TIME
	for index: int in 5:
		var angle: float = -PI * (0.15 + 0.175 * index)
		var at: Vector2 = Vector2(0, -40) + Vector2.from_angle(angle) * (10.0 + 18.0 * spread)
		draw_circle(at, 2.5 * (1.0 - spread), Color(1.0, 0.88, 0.4))
