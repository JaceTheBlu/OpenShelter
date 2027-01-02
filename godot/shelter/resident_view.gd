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
## Distance walked in a cycle of the legs, in pixels, and most cycles per second on the way.
const STRIDE: float = 24.0
const MAX_CADENCE: float = 3.0
## Time a turn around is seen from the front, in seconds.
const TURN_TIME: float = 0.14
## Last part of the hop of `react`, spent crouching on landing.
const LANDING: float = 0.35
## Idle variations and their weights.
const IDLES: Dictionary = {
	ResidentActions.Act.STAND: 3,
	ResidentActions.Act.LOOK: 2,
	ResidentActions.Act.STRETCH: 1,
	ResidentActions.Act.YAWN: 1,
	ResidentActions.Act.CHAT: 3,
}
## Shortest and longest idle variation, and how close a neighbour must be to chat, in pixels.
const IDLE_TIME: Vector2 = Vector2(1.8, 4.0)
const CHAT_REACH: float = 40.0
## Distance of the short walk of a resident at work, away from its station, in pixels.
const STEP_ASIDE: float = 20.0
const BLANKET: Color = Color(0.4, 0.5, 0.62)
const BLANKET_FOLD: Color = Color(0.56, 0.66, 0.76)
const PILLOW: Color = Color(0.9, 0.88, 0.8)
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
## Time a sleeper takes to get up into its bunk, in seconds.
const CLIMB_TIME: float = 0.45
## How far the back row of a crowded room stands behind the front one, in pixels.
const BACK_ROW: float = 10.0
## Radius of the area that grabs the resident (T1.24).
const GRAB_RADIUS: float = 22.0
## On screen, under this scale the figure is drawn simpler.
const FAR_ZOOM: float = 0.6
## Length of a blow, of the flinch of a blow taken and of the rise of a revived resident.
const STRIKE_TIME: float = 0.6
const HURT_TIME: float = 0.35
const RISE_TIME: float = 0.7
## Speed at which a resident takes its place in a fight.
const RUSH_SPEED: float = 90.0
const HURT_TINT: Color = Color(2.4, 1.5, 1.5)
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
## Gesture of the room of the resident (`ResidentActions.of_room`).
var activity: ResidentActions.Act = ResidentActions.Act.STAND
## It is night in the dormitory: where `activity` is to sleep, the resident goes to bed.
var night: bool = false
## Where its bed is, and how high above the floor: 0 for a mattress on the floor.
var bed_x: float = 0.0
var bed_lift: float = 0.0
## An incident strikes the room of the resident: it keeps its weapon in hand (R.52).
var fighting: bool = false
## On its way out of the shelter, or back in from outside: armed too.
var leaving: bool = false
var returning: bool = false
## A portrait of the sheet or of a fight, which always shows the weapon.
var on_display: bool = false
## In the back row of a crowded room: drawn a little higher, behind the others.
var crowded: bool = false
## Where it works, apart from the others of the room (`NAN`: no place of its own).
var station_x: float = NAN
## Where it stands in the fight of its room (`NAN`: no fight) and the side it faces (R.58).
var battle_x: float = NAN

var _female: bool = false
var _battle_side: float = 1.0
## It does not fight (child, pregnancy): it crouches at the back.
var _cowers: bool = false
## Threat fought (`FoePainter`), which chooses the blow.
var _foe: String = ""
var _strike: float = 0.0
var _strike_wait: float = 0.0
var _hurt: float = 0.0
var _cheer: float = 0.0
var _rise: float = 0.0
## How far below its place the floor it lay on is, in the figure's units.
var _rise_drop: float = 0.0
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
var _react: float = 0.0
var _act: ResidentActions.Act = ResidentActions.Act.STAND
var _frame: int = -1
## Seconds since the start of the action shown.
var _act_time: float = 0.0
## Idle variation chosen for the current pause.
var _idle: ResidentActions.Act = ResidentActions.Act.STAND
## Cycle of the legs, 0 to 1, and abscissa at the last frame.
var _stride: float = 0.0
var _last_x: float = 0.0
## Seconds left of a turn around.
var _turning: float = 0.0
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
	_react = 0.0
	_idle = ResidentActions.Act.STAND
	_act = ResidentActions.Act.STAND
	# A single draw: where the resident walks does not depend on how it is animated.
	var start: float = _rng.randf()
	_act_time = start
	_stride = start
	_next_blink = start * BLINK_EVERY.y
	_turning = 0.0
	activity = ResidentActions.Act.STAND
	night = false
	station_x = NAN
	_blinking = 0.0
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


## `true` if the resident has a weapon (for the tests).
func is_armed() -> bool:
	return _armed


## `true` if the weapon is out: on the way out or back, in an incident or a fight, or on a
## portrait. The rest of the time the hands are free or hold the tool of the room.
func shows_weapon() -> bool:
	return _armed and (fighting or leaving or returning or on_display or _cheer > 0.0)


## Takes its place at `x` in the fight against `foe` (`FoePainter`, `""` while the threat is
## outside), facing `side`; `cowers`: it does not fight.
func join_battle(x: float, side: float, cowers: bool, foe: String) -> void:
	battle_x = clampf(x, walk_left, walk_right)
	_battle_side = side
	_cowers = cowers
	_foe = foe


func leave_battle() -> void:
	battle_x = NAN
	_strike = 0.0
	_strike_wait = 0.0
	_pause = 0.0
	set_crowded(false)


## Strikes once, in `wait` seconds.
func strike(wait: float) -> void:
	if not is_nan(battle_x) and not _cowers:
		_strike = STRIKE_TIME
		_strike_wait = wait


## Takes a blow: a flash and a step back.
func hurt() -> void:
	_hurt = HURT_TIME
	queue_redraw()


## Raises its arms for `time` seconds.
func cheer(time: float) -> void:
	_cheer = time
	queue_redraw()


## Gets up from the floor (a revived resident), in front of those who fight.
func rise(drop: float = 0.0) -> void:
	_rise = RISE_TIME
	_rise_drop = drop
	z_index = 1
	queue_redraw()


## Takes or leaves the weapon, from what happens to the resident.
func set_fighting(value: bool) -> void:
	if value != fighting:
		fighting = value
		queue_redraw()


## Goes to the back row of a crowd, or comes back.
func set_crowded(value: bool) -> void:
	if value == crowded:
		return
	crowded = value
	if value:
		_go_behind()
	queue_redraw()


## Drawn under the others of the layer.
func _go_behind() -> void:
	var parent: Node = get_parent()
	if parent != null:
		parent.move_child(self, 0)


## `true` while the resident stands where it is, and may be nudged aside by a neighbour.
func is_resting() -> bool:
	if not is_nan(battle_x):
		return false
	var still: bool = travel == Travel.NONE and not held and is_nan(_meet_x)
	return still and visible and (_pause > 0.0 or targeted) and not _is_bedtime()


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


## What the resident is seen doing (for the tests).
func current_act() -> ResidentActions.Act:
	return _current_act()


## Frame of the action drawn (for the tests and the captures).
func current_frame() -> int:
	return _frame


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
	_idle = ResidentActions.Act.STAND
	if mode == Travel.NONE:
		returning = false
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
	var up: float = bed_lift + 8.0 if is_sleeping() else BODY_SIZE.y / 2.0
	return point.distance_to(position + Vector2(0, -up))


## A small hop with sparks, when the resident is dropped (T1.42).
func react() -> void:
	_react = REACT_TIME
	queue_redraw()


## `true` during the hop of `react`.
func is_reacting() -> bool:
	return _react > 0.0


## Moves the resident towards its target, then waits and chooses another spot.
func walk(delta: float) -> void:
	if held or targeted or travel != Travel.NONE or _rise > 0.0:
		return
	if not is_nan(battle_x):
		_walk_to_battle(delta)
		return
	if _cheer > 0.0:
		return
	if not is_nan(_meet_x):
		_walk_to_meeting(delta)
		return
	if _is_bedtime():
		_walk_to_bed(delta)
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
			_start_idle()
		_target = _next_target()


## Somewhere in the other half of the room, so that the residents do not all stop at the same
## two places; at work, a step away from its station and back to it.
func _next_target() -> float:
	if working and not is_nan(station_x):
		var away: float = -STEP_ASIDE if is_equal_approx(_target, _station()) else 0.0
		return clampf(_station() + away, walk_left, walk_right)
	var middle: float = (walk_left + walk_right) / 2.0
	if _target > middle:
		return _rng.randf_range(walk_left, middle)
	return _rng.randf_range(middle, walk_right)


func _station() -> float:
	return clampf(station_x, walk_left, walk_right)


## Chooses what the resident does while it waits; a chat needs a neighbour, who answers.
func _start_idle() -> void:
	var total: int = 0
	for weight: int in IDLES.values():
		total += weight
	var pick: int = _rng.randi_range(1, total)
	for act: ResidentActions.Act in IDLES:
		pick -= IDLES[act]
		if pick <= 0:
			_idle = act
			break
	_pause = _rng.randf_range(IDLE_TIME.x, IDLE_TIME.y)
	_act_time = 0.0
	if _idle != ResidentActions.Act.CHAT:
		return
	var other: ResidentView = _neighbour()
	if other == null:
		_idle = ResidentActions.Act.LOOK
		return
	_facing = 1.0 if other.position.x >= position.x else -1.0
	other.answer(position.x, _pause)


## Another resident of the room, close by and idle, or `null`.
func _neighbour() -> ResidentView:
	var parent: Node = get_parent()
	if parent == null:
		return null
	for node: Node in parent.get_children():
		var other: ResidentView = node as ResidentView
		if other == null or other == self or not other.visible or other.room_id != room_id:
			continue
		var apart: float = absf(other.position.x - position.x)
		if apart > 6.0 and apart <= CHAT_REACH and other.is_idle():
			return other
	return null


## `true` while the resident waits with nothing to do.
func is_idle() -> bool:
	return _pause > 0.0 and not working and not held and travel == Travel.NONE


## Turns to the resident at `x` and talks with it for `time` seconds.
func answer(x: float, time: float) -> void:
	_idle = ResidentActions.Act.CHAT
	_pause = time
	# The second speaker starts on the other beat.
	_act_time = 0.2
	_facing = 1.0 if x >= position.x else -1.0


func _walk_to_battle(delta: float) -> void:
	var at: float = clampf(battle_x, walk_left, walk_right)
	if is_equal_approx(position.x, at):
		_facing = _battle_side
		return
	_facing = 1.0 if at >= position.x else -1.0
	position.x = move_toward(position.x, at, RUSH_SPEED * delta)


## `true` if the resident should be asleep or on its way to bed.
func _is_bedtime() -> bool:
	return night and activity == ResidentActions.Act.SLEEP


func _walk_to_bed(delta: float) -> void:
	var bed: float = clampf(bed_x, walk_left, walk_right)
	if is_equal_approx(position.x, bed):
		_pause = 0.01
		return
	_pause = 0.0
	_facing = 1.0 if bed >= position.x else -1.0
	position.x = move_toward(position.x, bed, SPEED * delta)
	if is_equal_approx(position.x, bed):
		_pause = 0.01


## `true` while the resident lies in its bed.
func is_sleeping() -> bool:
	return _current_act() == ResidentActions.Act.SLEEP


func _walk_to_meeting(delta: float) -> void:
	if is_equal_approx(position.x, _meet_x):
		_facing = _meet_facing
		return
	_facing = 1.0 if _meet_x >= position.x else -1.0
	position.x = move_toward(position.x, _meet_x, SPEED * delta)
	if is_equal_approx(position.x, _meet_x):
		_facing = _meet_facing
		queue_redraw()


## What the resident is doing now, from what happens to it.
func _current_act() -> ResidentActions.Act:
	var act: ResidentActions.Act = ResidentActions.Act.WALK
	if held:
		act = ResidentActions.Act.HELD
	elif _react > 0.0:
		var land: bool = _react < REACT_TIME * LANDING
		act = ResidentActions.Act.LAND if land else ResidentActions.Act.HELD
	elif travel != Travel.NONE:
		if travel != Travel.WALK:
			act = ResidentActions.Act.RIDE
	elif targeted:
		act = ResidentActions.Act.RIDE
	elif not is_nan(battle_x):
		act = _act_in_battle()
	elif _cheer > 0.0:
		act = ResidentActions.Act.CHEER
	elif is_meeting():
		act = ResidentActions.Act.CHAT
	elif is_nan(_meet_x) and _pause > 0.0:
		act = _act_at_rest()
	return act


## On its way to its place, crouching, striking or on guard.
func _act_in_battle() -> ResidentActions.Act:
	if not is_equal_approx(position.x, clampf(battle_x, walk_left, walk_right)):
		return ResidentActions.Act.WALK
	if _cowers:
		return ResidentActions.Act.COWER
	if _strike <= 0.0 or _strike_wait > 0.0:
		return ResidentActions.Act.GUARD
	if _foe == FoePainter.FLAME or _foe == FoePainter.SMOKE:
		return ResidentActions.Act.DOUSE
	return ResidentActions.Act.SWING if _armed else ResidentActions.Act.PUNCH


## What the resident does where it stands.
func _act_at_rest() -> ResidentActions.Act:
	if _is_bedtime():
		return ResidentActions.Act.SLEEP
	# No yawning while the room burns.
	if fighting:
		return ResidentActions.Act.STAND
	if not working:
		return _idle
	var busy: bool = not _painter.child and activity != ResidentActions.Act.SLEEP
	return activity if busy else ResidentActions.Act.STAND


## Advances the pose; the view is redrawn only when it changes.
func animate(delta: float) -> void:
	var reacting: bool = _react > 0.0 or _hurt > 0.0 or _rise > 0.0
	reacting = reacting or _strike > 0.0
	_react = maxf(_react - delta, 0.0)
	_advance_battle(delta)
	var changed: bool = _blink(delta) or _advance_turn(delta)
	var moved: float = absf(position.x - _last_x)
	_last_x = position.x
	var act: ResidentActions.Act = _current_act()
	if act != _act:
		_act = act
		_act_time = 0.0
		changed = true
		if act == ResidentActions.Act.SLEEP:
			_go_behind()
	else:
		_act_time += delta
		changed = changed or _is_climbing(delta)
	var frame: int = 0
	if act == ResidentActions.Act.WALK:
		_stride = fposmod(_stride + minf(moved / STRIDE, MAX_CADENCE * delta), 1.0)
		frame = int(_stride * ResidentActions.frame_count(act))
	else:
		frame = ResidentActions.frame_at(act, _act_time)
	if frame != _frame:
		_frame = frame
		changed = true
	var far: bool = _screen_zoom() < FAR_ZOOM
	if far != _painter.far:
		_painter.far = far
		changed = true
	if changed or reacting:
		queue_redraw()


## Runs down the blow, the flinch, the cheer and the rise.
func _advance_battle(delta: float) -> void:
	if _strike_wait > 0.0:
		_strike_wait -= delta
	else:
		_strike = maxf(_strike - delta, 0.0)
	_cheer = maxf(_cheer - delta, 0.0)
	_rise = maxf(_rise - delta, 0.0)
	z_index = 1 if _rise > 0.0 else 0
	_hurt = maxf(_hurt - delta, 0.0)
	var flash: float = 0.0 if Motion.calm() else _hurt / HURT_TIME
	self_modulate = Color.WHITE.lerp(HURT_TINT, flash)


## `true` while a sleeper gets up into its bunk.
func _is_climbing(delta: float) -> bool:
	var climbing: bool = _act == ResidentActions.Act.SLEEP and bed_lift > 0.0
	return climbing and _act_time - delta < CLIMB_TIME


## `true` when a turn around starts or ends.
func _advance_turn(delta: float) -> bool:
	if _facing != _drawn_facing:
		_drawn_facing = _facing
		_turning = TURN_TIME
		return true
	if _turning <= 0.0:
		return false
	_turning -= delta
	return _turning <= 0.0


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
	var lift: float = 0.0
	if _react > REACT_TIME * LANDING:
		var air: float = (_react - REACT_TIME * LANDING) / (REACT_TIME * (1.0 - LANDING))
		lift = sin(PI * air) * REACT_HEIGHT
	var frame: int = maxi(_frame, 0)
	_fill_pose(frame)
	if _act == ResidentActions.Act.SLEEP:
		_draw_asleep(frame)
		return
	var high: float = lift + (7.0 if held else 0.0)
	var floor_at: Vector2 = Vector2.ZERO
	if crowded and not held:
		floor_at.y = -BACK_ROW / scale.y
	ResidentPainter.shadow(self, floor_at, 11.0, 1.0 - high / (2.0 * REACT_HEIGHT))
	if _pet != null:
		_draw_pet()
	# Dragged, the resident hangs and swings from its collar.
	var swing: float = 0.0
	if held:
		swing = [0.12, 0.0, -0.12, 0.0][frame % 4]
	var row: float = BACK_ROW / scale.y if crowded and not held else 0.0
	var at: Vector2 = Vector2(_recoil(), -lift - row)
	if _rise > 0.0:
		# No hop while getting up, and from the floor to its row little by little.
		_draw_rising(Vector2(at.x, -row * (1.0 - _rise / RISE_TIME)))
		return
	if held or targeted:
		draw_set_transform(at)
		draw_circle(Vector2(0, -BODY_SIZE.y / 2.0 - 4.0), GRAB_RADIUS + 2.0, HIGHLIGHT)
	# The painter draws a resident who faces right: mirrored to look left.
	var side: Vector2 = Vector2(_side(), 1.0)
	var top: Vector2 = Vector2(0, ResidentPose.SHOULDER)
	draw_set_transform(at + top - (top * side).rotated(swing), swing, side)
	ResidentProps.behind(self, _act, frame)
	_painter.paint(self, _pose)
	ResidentProps.front(self, _act, frame, _pose)
	if shows_weapon() and _carries_weapon():
		_draw_weapon()
	draw_set_transform(at)
	if _pregnant:
		_draw_pregnancy_badge()
	if _react > 0.0:
		_draw_sparks()


## The step forward of a blow, and back of a blow taken.
func _recoil() -> float:
	if Motion.calm():
		return 0.0
	var offset: float = -_battle_side * 6.0 * _hurt / HURT_TIME
	if _act in [ResidentActions.Act.SWING, ResidentActions.Act.PUNCH]:
		offset += _battle_side * 8.0 * sin(PI * clampf(1.0 - _strike / STRIKE_TIME, 0.0, 1.0))
	return offset


## From the floor back to its feet.
func _draw_rising(at: Vector2) -> void:
	var up: float = 1.0 - _rise / RISE_TIME
	var angle: float = -PI / 2.0 * (1.0 - up)
	var shift: Vector2 = Vector2(20, -11) * (1.0 - up)
	at.y += _rise_drop * (1.0 - up)
	draw_set_transform_matrix(
		Transform2D(0.0, Vector2(_side(), 1.0), 0.0, at) * Transform2D(angle, shift)
	)
	_painter.paint(self, _pose)


## In bed: lying on its back, under a blanket, with its dreams above. On a painted bunk the
## head is on the painted pillow, to the left; on the floor, the resident has its own mattress.
func _draw_asleep(frame: int) -> void:
	var bunk: bool = bed_lift > 0.0
	var side: float = 1.0 if bunk else _side()
	var up: float = 0.0
	if bunk:
		up = bed_lift / scale.y * clampf(_act_time / CLIMB_TIME, 0.0, 1.0)
	var at: Vector2 = Vector2(0, -up)
	if not bunk:
		ResidentPainter.shadow(self, Vector2.ZERO, 24.0, 1.0)
		draw_set_transform(at, 0.0, Vector2(side, 1.0))
		draw_rect(Rect2(-26, -5, 52, 5), OUTLINE)
		draw_rect(Rect2(-25, -4, 50, 3), WOOD)
		draw_rect(Rect2(-25, -10, 13, 6), OUTLINE)
		draw_rect(Rect2(-24, -9, 11, 4), PILLOW)
	var lying: Transform2D = Transform2D(-PI / 2.0, Vector2(20, -11))
	draw_set_transform_matrix(Transform2D(0.0, Vector2(side, 1.0), 0.0, at) * lying)
	_painter.lying = true
	_painter.paint(self, _pose)
	_painter.lying = false
	draw_set_transform(at, 0.0, Vector2(side, 1.0))
	var rise: float = 1.0 if frame >= 2 else 0.0
	var blanket: PackedVector2Array = [
		Vector2(-9, -15 - rise),
		Vector2(6, -17 - rise),
		Vector2(20, -17),
		Vector2(24, -14),
		Vector2(24, -4),
		Vector2(-9, -4)
	]
	draw_colored_polygon(blanket, BLANKET)
	blanket.append(blanket[0])
	draw_polyline(blanket, OUTLINE, 1.3)
	draw_line(Vector2(-9, -12 - rise), Vector2(-9, -5), PILLOW, 2.6)
	# The folds of the cloth, so that it reads as a blanket and not as a box.
	draw_line(Vector2(-6, -12.5 - rise), Vector2(22, -13), BLANKET_FOLD, 1.6)
	draw_line(Vector2(5, -8), Vector2(12, -6), BLANKET_FOLD, 1.2)
	# Not mirrored: a letter reads the same way on both sides.
	draw_set_transform(at)
	for letter: int in 3:
		var step: float = fposmod((frame + letter * 1.4) / 4.0, 1.0)
		var size: float = 2.0 + 2.5 * step
		var corner: Vector2 = Vector2(side * (-16.0 + 10.0 * step), -24.0 - 18.0 * step)
		var line: PackedVector2Array = [
			corner,
			corner + Vector2(size, 0),
			corner + Vector2(0, size),
			corner + Vector2(size, size),
		]
		draw_polyline(line, Color(PILLOW, 1.0 - 0.7 * step), 1.3)


## 1 if the figure is drawn facing right, -1 if mirrored.
func _side() -> float:
	return -1.0 if _facing < 0.0 else 1.0


func _fill_pose(frame: int) -> void:
	ResidentActions.pose(_pose, _act, mini(frame, ResidentActions.frame_count(_act) - 1))
	# A turn around is seen from the front.
	if _turning > 0.0 and _act in [ResidentActions.Act.WALK, ResidentActions.Act.STAND]:
		_pose.reset(true)
	if _blinking > 0.0 and _pose.eyes == ResidentPose.Eyes.OPEN:
		_pose.eyes = ResidentPose.Eyes.CLOSED


## A weapon stays in the hand unless the hands are busy.
func _carries_weapon() -> bool:
	var free: Array = [
		ResidentActions.Act.STAND,
		ResidentActions.Act.LOOK,
		ResidentActions.Act.WALK,
		ResidentActions.Act.RIDE,
		ResidentActions.Act.LAND,
		ResidentActions.Act.GUARD,
		ResidentActions.Act.SWING,
		ResidentActions.Act.CHEER,
	]
	return _act in free


## The animal follows behind, on the floor.
func _draw_pet() -> void:
	var bob: float = 1.0 if _act == ResidentActions.Act.WALK and _frame % 2 == 1 else 0.0
	var at: Vector2 = Vector2(-PET_DISTANCE * _side(), -bob)
	# Drawn mirrored when the resident walks to the left.
	draw_set_transform(at, 0.0, Vector2(_side(), 1.0))
	draw_texture_rect(_pet, Rect2(-PET_SIZE / 2.0, -PET_SIZE, PET_SIZE, PET_SIZE), false)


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
	# Along the arm in a blow, forward and up otherwise.
	var angle: float = -0.45
	if _act == ResidentActions.Act.SWING:
		angle = [-2.2, -2.6, -1.2, -0.1, 0.6, 0.2][mini(maxi(_frame, 0), 5)]
	elif _act == ResidentActions.Act.CHEER:
		angle = -1.35
	elif _act == ResidentActions.Act.GUARD:
		angle = -1.1
	var along: Vector2 = Vector2.from_angle(angle)
	var base: Vector2 = hand - along * 3.0
	var tip: Vector2 = hand + along * 13.0
	draw_line(base, tip, OUTLINE, 5.5)
	draw_line(base, hand + along * 3.0, WOOD, 3.5)
	draw_line(hand + along * 3.0, tip, TOOL, 3.0)
	if _act == ResidentActions.Act.SWING and (_frame == 3 or _frame == 4):
		draw_arc(Vector2(hand.x - 6.0, hand.y), 20.0, -1.3, 0.5, 10, Color(1, 1, 1, 0.75), 2.5)


func _draw_sparks() -> void:
	var spread: float = 1.0 - _react / REACT_TIME
	for index: int in 5:
		var angle: float = -PI * (0.15 + 0.175 * index)
		var at: Vector2 = Vector2(0, -40) + Vector2.from_angle(angle) * (10.0 + 18.0 * spread)
		draw_circle(at, 2.5 * (1.0 - spread), Color(1.0, 0.88, 0.4))
