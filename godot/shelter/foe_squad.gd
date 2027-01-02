class_name FoeSquad
extends Node2D
## The threats of the incident of one room (docs/ROADMAP.md R.58). An incident has a single
## health in the core: the squad shows it as several threats that fall one after the other as
## that health goes down. Positions and timings are display only (docs/QUESTIONS.md Q-340).

const ATTACK_TIME: float = 0.5
const HIT_TIME: float = 0.3
const DEFEAT_TIME: float = 1.1
const WALK_SPEED: float = 90.0
## Threats for each module of the room (humans: for the whole room).
const PER_MODULE: Dictionary = {
	FoePainter.RAIDER: 3,
	FoePainter.GLEANER: 3,
	FoePainter.RAT: 4,
	FoePainter.BEETLE: 4,
	FoePainter.LEECH: 3,
	FoePainter.FLAME: 3,
	FoePainter.SMOKE: 2,
}
const MODULE_WIDTH: float = 192.0

## Kind of the threats (`FoePainter`).
var kind: String = ""

var _foes: Array[Dictionary] = []
var _side: float = -1.0
var _time: float = 0.0
## Seconds before the squad shows up (raiders still in the doorway).
var _wait: float = 0.0


## Fills the squad with threats of `new_kind` that stand between `left` and `right` on the floor
## `floor_y`, looking to `side` (towards the residents). With `from_x`, they walk in from there,
## after `wait` seconds.
func muster(
	new_kind: String,
	left: float,
	right: float,
	floor_y: float,
	side: float,
	from_x: float = NAN,
	wait: float = 0.0
) -> void:
	kind = new_kind
	_side = side
	_wait = wait
	_time = 0.0
	_foes.clear()
	var modules: int = maxi(roundi((right - left) * 2.0 / MODULE_WIDTH), 1)
	var count: int = PER_MODULE.get(kind, 3)
	if kind not in FoePainter.HUMANS:
		count = mini(count * modules, 10)
	for index: int in count:
		var share: float = (index + 0.5) / count
		# The front line is on the side of the residents.
		var x: float = lerpf(right, left, share) if side > 0.0 else lerpf(left, right, share)
		var row: float = -7.0 if kind not in FoePainter.HUMANS and index % 2 == 1 else 0.0
		var home: Vector2 = Vector2(x, floor_y + row)
		var start: Vector2 = (
			home if is_nan(from_x) else Vector2(from_x - index * 14.0 * side, home.y)
		)
		(
			_foes
			. append(
				{
					"home": home,
					"at": start,
					"pose": FoePainter.Pose.IDLE,
					"t": 0.0,
					"seed": index * 0.73,
				}
			)
		)
	visible = _wait <= 0.0
	queue_redraw()


## Number of threats still standing (for the tests).
func standing() -> int:
	return _foes.filter(_is_up).size()


## Number of threats of the squad, fallen included (for the tests).
func size() -> int:
	return _foes.size()


## `true` while the threats still walk to their places.
func is_arriving() -> bool:
	return (
		_wait > 0.0
		or _foes.any(func(foe: Dictionary) -> bool: return foe["pose"] == FoePainter.Pose.WALK)
	)


## Middle of the threats standing, on the floor; `Vector2.INF` if none.
func middle() -> Vector2:
	var total: Vector2 = Vector2.ZERO
	var count: int = 0
	for foe: Dictionary in _foes:
		if _is_up(foe):
			var at: Vector2 = foe["at"]
			total += at
			count += 1
	return Vector2.INF if count == 0 else total / count


## The health left is `ratio` of the health of the incident: the threats of the front fall.
func set_health(ratio: float) -> void:
	var alive: int = clampi(ceili(ratio * _foes.size()), 0, _foes.size())
	for index: int in _foes.size() - alive:
		if _is_up(_foes[index]):
			_set_pose(_foes[index], FoePainter.Pose.DEFEATED)


## The threats strike towards the residents.
func attack() -> void:
	for foe: Dictionary in _foes:
		if _is_up(foe) and foe["pose"] != FoePainter.Pose.WALK:
			_set_pose(foe, FoePainter.Pose.ATTACK)


## The front threat takes the blows of the residents; where it stands, for the number.
func hit() -> Vector2:
	for foe: Dictionary in _foes:
		if _is_up(foe):
			if foe["pose"] != FoePainter.Pose.WALK:
				_set_pose(foe, FoePainter.Pose.HIT)
			return foe["at"]
	return Vector2.INF


## All the threats fall: the incident is over.
func defeat() -> void:
	set_health(0.0)
	_wait = 0.0
	visible = true


## `true` once every threat has fallen and faded.
func is_over() -> bool:
	return _foes.all(
		func(foe: Dictionary) -> bool:
			var t: float = foe["t"]
			return foe["pose"] == FoePainter.Pose.DEFEATED and t >= 1.0
	)


## Moves the threats by `delta` seconds.
func advance(delta: float) -> void:
	_time += delta
	if _wait > 0.0:
		_wait -= delta
		visible = _wait <= 0.0
		return
	for foe: Dictionary in _foes:
		var at: Vector2 = foe["at"]
		var home: Vector2 = foe["home"]
		var pose: FoePainter.Pose = foe["pose"]
		var t: float = foe["t"]
		match pose:
			FoePainter.Pose.IDLE, FoePainter.Pose.WALK:
				foe["at"] = at.move_toward(home, WALK_SPEED * delta)
				var walking: bool = not at.is_equal_approx(home)
				foe["pose"] = FoePainter.Pose.WALK if walking else FoePainter.Pose.IDLE
			FoePainter.Pose.ATTACK:
				foe["t"] = t + delta / ATTACK_TIME
			FoePainter.Pose.HIT:
				foe["t"] = t + delta / HIT_TIME
			FoePainter.Pose.DEFEATED:
				foe["t"] = minf(t + delta / DEFEAT_TIME, 1.0)
		var done: float = foe["t"]
		if pose in [FoePainter.Pose.ATTACK, FoePainter.Pose.HIT] and done >= 1.0:
			foe["pose"] = FoePainter.Pose.IDLE
			foe["t"] = 0.0
	queue_redraw()


func _is_up(foe: Dictionary) -> bool:
	return foe["pose"] != FoePainter.Pose.DEFEATED


func _set_pose(foe: Dictionary, pose: FoePainter.Pose) -> void:
	foe["pose"] = pose
	foe["t"] = 0.0
	queue_redraw()


func _draw() -> void:
	var calm: bool = Motion.calm()
	# The back ones first.
	for index: int in range(_foes.size() - 1, -1, -1):
		var foe: Dictionary = _foes[index]
		var pose: FoePainter.Pose = foe["pose"]
		var t: float = foe["t"]
		if pose == FoePainter.Pose.DEFEATED and t >= 1.0:
			continue
		var at: Vector2 = foe["at"]
		var home: Vector2 = foe["home"]
		var side: float = _side
		if pose == FoePainter.Pose.WALK:
			side = signf(home.x - at.x) if not is_equal_approx(home.x, at.x) else _side
		var flash: float = 0.0
		if pose == FoePainter.Pose.HIT and not calm:
			flash = 0.45 * (1.0 - t)
		var seed_time: float = foe["seed"]
		var time: float = _time + seed_time
		ResidentPainter.shadow(self, at, 10.0, 1.0 if pose != FoePainter.Pose.DEFEATED else 1.0 - t)
		draw_set_transform(Vector2.ZERO)
		FoePainter.paint(self, kind, pose, at, side, t, time, flash)
