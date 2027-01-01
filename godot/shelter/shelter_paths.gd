class_name ShelterPaths
extends RefCounted
## Way of a resident across the shelter shown on screen (docs/ROADMAP.md R.16): walks along a
## floor through adjacent rooms and elevators, and rides in the elevator shafts between floors.
##
## Presentation only: it reads the rooms and elevators of the snapshots, and no rule of the game
## depends on it (the core moves a resident at once).

## Cost of one floor in a cabin, in pixels of walk, to prefer the nearest elevator.
const FLOOR_COST: float = 32.0

var _cell: Vector2
## Per cell `Vector2i(column, floor)` that can be walked, the number of its run: cells side by
## side on a floor share one.
var _runs: Dictionary = {}
var _shafts: Dictionary = {}


## Reads the grid: `rooms` (`{"floor", "column", "width"}`) and `elevators`
## (`{"floor", "column"}`) of the snapshots, `cell` being the size of a cell in pixels.
func _init(rooms: Array, elevators: Array, cell: Vector2) -> void:
	_cell = cell
	var cells: Dictionary = {}
	for room: Dictionary in rooms:
		var column: int = room.get("column", 0)
		var floor_index: int = room.get("floor", 0)
		var width: int = room.get("width", 1)
		for offset: int in width:
			cells[Vector2i(column + offset, floor_index)] = true
	for elevator: Dictionary in elevators:
		var column: int = elevator.get("column", 0)
		var floor_index: int = elevator.get("floor", 0)
		cells[Vector2i(column, floor_index)] = true
		_shafts[Vector2i(column, floor_index)] = true
	var sorted: Array = cells.keys()
	sorted.sort_custom(
		func(a: Vector2i, b: Vector2i) -> bool: return a.y < b.y if a.y != b.y else a.x < b.x
	)
	var run: int = 0
	var previous: Vector2i = Vector2i(-9, -9)
	for at: Vector2i in sorted:
		if at.y != previous.y or at.x != previous.x + 1:
			run += 1
		_runs[at] = run
		previous = at


## Cell of a resident whose feet are at `point`.
func cell_of(point: Vector2) -> Vector2i:
	return Vector2i(floori(point.x / _cell.x), floori((point.y - 1.0) / _cell.y))


## Top and bottom floors of the shaft that holds the elevator cell `at`.
func shaft_of(at: Vector2i) -> Vector2i:
	var top: int = at.y
	while _shafts.has(Vector2i(at.x, top - 1)):
		top -= 1
	var bottom: int = at.y
	while _shafts.has(Vector2i(at.x, bottom + 1)):
		bottom += 1
	return Vector2i(top, bottom)


## Legs from `from` to `to` (feet positions): `{"walk": x}` and `{"ride": column, "from": floor,
## "to": floor}`. `null` if the rooms do not connect them.
func route(from: Vector2, to: Vector2) -> Variant:
	var start: Vector2i = cell_of(from)
	var goal: Vector2i = cell_of(to)
	if not _runs.has(start) or not _runs.has(goal):
		return null
	if _runs[start] == _runs[goal]:
		return [{"walk": to.x}]
	var costs: Dictionary = {}
	var before: Dictionary = {}
	var open: Dictionary = {}
	for at: Vector2i in _shafts:
		if _runs[at] == _runs[start]:
			costs[at] = absf(_middle(at.x) - from.x)
			open[at] = true
	while not open.is_empty():
		var at: Vector2i = _cheapest(open, costs)
		open.erase(at)
		for next: Vector2i in _shafts:
			var step: float = _step(at, next)
			if step < 0.0:
				continue
			var cost: float = costs[at] + step
			if not costs.has(next) or cost < costs[next]:
				costs[next] = cost
				before[next] = at
				open[next] = true
	var last: Variant = null
	var best: float = INF
	for at: Vector2i in costs:
		var total: float = costs[at] + absf(_middle(at.x) - to.x)
		if _runs[at] == _runs[goal] and total < best:
			best = total
			last = at
	if last == null:
		return null
	var end: Vector2i = last
	return _legs(before, end, to.x)


## Cost from the elevator cell `at` to `next` in one move, `-1.0` if it is not one.
func _step(at: Vector2i, next: Vector2i) -> float:
	if at.x == next.x and absi(at.y - next.y) == 1:
		return FLOOR_COST
	if at != next and _runs[at] == _runs[next]:
		return absf(_middle(at.x) - _middle(next.x))
	return -1.0


func _cheapest(open: Dictionary, costs: Dictionary) -> Vector2i:
	var found: Vector2i
	var best: float = INF
	for at: Vector2i in open:
		if costs[at] < best:
			best = costs[at]
			found = at
	return found


func _legs(before: Dictionary, last: Vector2i, to_x: float) -> Array:
	var cells: Array[Vector2i] = [last]
	while before.has(cells[0]):
		var previous: Vector2i = before[cells[0]]
		cells.push_front(previous)
	var legs: Array = []
	var index: int = 0
	while index < cells.size() - 1:
		var at: Vector2i = cells[index]
		var end: int = index
		while end + 1 < cells.size() and cells[end + 1].x == at.x:
			end += 1
		if end == index:
			index += 1
			continue
		legs.append({"walk": _middle(at.x)})
		legs.append({"ride": at.x, "from": at.y, "to": cells[end].y})
		index = end
	legs.append({"walk": to_x})
	return legs


func _middle(column: int) -> float:
	return (column + 0.5) * _cell.x
