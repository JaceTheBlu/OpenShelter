class_name ResidentView
extends Node2D
## One resident of the cross-section view, walking from one end of its room to the other.
##
## The walk is only a display effect (a local random generator chooses the pauses): it has no
## effect on the game. The view is reused by `ResidentLayer` (object pool, docs/PERFORMANCE.md
## § 6) and stops animating off screen.

const BODY_SIZE: Vector2 = Vector2(16, 30)
const HEAD_RADIUS: float = 7.0
const SKIN: Color = Color(0.93, 0.78, 0.62)
const OUTLINE: Color = Color(0.05, 0.05, 0.08)
const HIGHLIGHT: Color = Color(1.0, 0.9, 0.3)
const PALETTE: Array[Color] = [
	Color(0.27, 0.55, 0.85),
	Color(0.85, 0.45, 0.25),
	Color(0.35, 0.7, 0.4),
	Color(0.7, 0.4, 0.75),
	Color(0.85, 0.7, 0.25),
	Color(0.3, 0.7, 0.7),
]
const SPEED: float = 40.0
const MAX_PAUSE: float = 2.5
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

var _color: Color = PALETTE[0]
var _target: float = 0.0
var _pause: float = 0.0
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _notifier: VisibleOnScreenNotifier2D = VisibleOnScreenNotifier2D.new()


func _init() -> void:
	_notifier.rect = Rect2(-GRAB_RADIUS, -BODY_SIZE.y - 2 * HEAD_RADIUS, 2 * GRAB_RADIUS, 48)
	_notifier.screen_entered.connect(set_process.bind(true))
	_notifier.screen_exited.connect(set_process.bind(false))
	add_child(_notifier)


## Binds the view to `resident` (a `Résident` dictionary of the snapshot).
func bind(resident: Dictionary) -> void:
	resident_id = resident.get("id", 0)
	_color = PALETTE[resident_id % PALETTE.size()]
	_rng.seed = resident_id
	queue_redraw()


## Puts the resident in the walk range `left`…`right` on the floor line `floor_y`; it is placed
## at a random point of it if it comes from another room.
func place(new_room: int, left: float, right: float, floor_y: float) -> void:
	var moved: bool = new_room != room_id or not visible
	room_id = new_room
	walk_left = left
	walk_right = maxf(left, right)
	if moved:
		position = Vector2(_rng.randf_range(walk_left, walk_right), floor_y)
	else:
		position = Vector2(clampf(position.x, walk_left, walk_right), floor_y)
	_target = _rng.randf_range(walk_left, walk_right)
	show()


## `true` if `point` (coordinates of the parent) is on the resident.
func is_under(point: Vector2) -> bool:
	return point.distance_to(position + Vector2(0, -BODY_SIZE.y / 2.0)) <= GRAB_RADIUS


## Moves the resident towards its target, then waits and chooses the other end of the room.
func walk(delta: float) -> void:
	if held:
		return
	if _pause > 0.0:
		_pause -= delta
		return
	position.x = move_toward(position.x, _target, SPEED * delta)
	if is_equal_approx(position.x, _target):
		_pause = _rng.randf_range(0.0, MAX_PAUSE)
		var middle: float = (walk_left + walk_right) / 2.0
		_target = walk_left if _target > middle else walk_right


func _process(delta: float) -> void:
	walk(delta)


func _draw() -> void:
	var body: Rect2 = Rect2(Vector2(-BODY_SIZE.x / 2.0, -BODY_SIZE.y), BODY_SIZE)
	if held:
		draw_circle(Vector2(0, -BODY_SIZE.y / 2.0), GRAB_RADIUS, HIGHLIGHT)
	draw_rect(body, _color)
	draw_rect(body, OUTLINE, false, 2.0)
	var head: Vector2 = Vector2(0, -BODY_SIZE.y - HEAD_RADIUS + 2)
	draw_circle(head, HEAD_RADIUS, SKIN)
	draw_circle(head, HEAD_RADIUS, OUTLINE, false, 2.0)
