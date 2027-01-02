class_name Journeys
extends Node2D
## Residents going from one room to another (docs/ROADMAP.md R.16): they walk to the elevator,
## wait for its cabin, ride it and walk to their place. Also draws the cabins of the shafts,
## below the residents.
##
## Display only: the core moves a resident at once. A way is computed once, when it starts;
## only the residents on their way are touched each frame (docs/PERFORMANCE.md § 6). In reduced
## mode, or without a way, the resident fades in at its destination.

## Walking speed, in pixels per second.
const WALK_SPEED: float = 130.0
## A longer way is sped up to last about this long, in seconds.
const TARGET_TIME: float = 4.0
## A resident still on its way after this long fades in at the end, in seconds.
const MAX_TIME: float = 8.0
## Beyond this many residents on their way, everybody hurries.
const CALM_CROWD: int = 4
const CROWD_STEP: float = 8.0
const CABIN: Vector2 = Vector2(36, 52)
const CABLE: Color = Color(0.45, 0.48, 0.52)
const WALLS: Color = Color(0.62, 0.45, 0.2)
const LIGHT: Color = Color(1.0, 0.88, 0.55)
const INSIDE: Color = Color(0.25, 0.18, 0.1)
const BORDER: Color = Color(0.05, 0.06, 0.07)
## Places of those who wait for a cabin, from the middle of the shaft, in pixels, and speed at
## which they take them.
const QUEUE: Array[float] = [0.0, -14.0, 14.0, -27.0, 27.0, -40.0, 40.0]
const QUEUE_SPEED: float = 40.0
## Height of the feet above the bottom of their floor, in pixels.
const FEET: float = 14.0

var _game: Main
var _cell: Vector2 = ShelterView.CELL
var _paths: ShelterPaths
## Per resident identifier, its journey.
var _journeys: Dictionary = {}
## Per `Vector2i(column, top floor)`, its cabin.
var _cars: Dictionary = {}


func _ready() -> void:
	set_process(false)


## Binds to `game`, whose store gives the rooms and elevators.
func setup(game: Main) -> void:
	_game = game
	layout_changed()


## The rooms or elevators changed: the grid is read again and the cabins follow the shafts.
func layout_changed() -> void:
	var elevators: Array = _game.store.elevators.values()
	# The open ground in front of the airlock is walked like a room on its left (R.41).
	var outside: Dictionary = {
		"column": -ShelterView.OUTSIDE_COLUMNS, "floor": 0, "width": ShelterView.OUTSIDE_COLUMNS
	}
	_paths = ShelterPaths.new(_game.store.rooms.values() + [outside], elevators, _cell)
	var cars: Dictionary = {}
	for elevator: Dictionary in elevators:
		var column: int = elevator.get("column", 0)
		var floor_index: int = elevator.get("floor", 0)
		var shaft: Vector2i = _paths.shaft_of(Vector2i(column, floor_index))
		var key: Vector2i = Vector2i(column, shaft.x)
		if cars.has(key):
			continue
		var car: ElevatorCar = _cars.get(key)
		if car == null:
			car = ElevatorCar.new(column, shaft)
		car.bottom = shaft.y
		cars[key] = car
	_cars = cars
	queue_redraw()


## Sends `view` to the feet position `to`; `on_done` is called when it is there. Returns `false`
## if it went there at once (reduced animations or no way).
func travel(view: ResidentView, to: Vector2, on_done: Callable = Callable()) -> bool:
	cancel(view.resident_id)
	var legs: Variant = null if Motion.reduced else _paths.route(view.position, to)
	if legs == null:
		view.position = to
		view.fade_in()
		if on_done.is_valid():
			on_done.call()
		return false
	var journey: Journey = Journey.new()
	journey.view = view
	journey.legs = legs
	journey.destination = to
	journey.on_done = on_done
	journey.boost = maxf(_duration(view.position, journey.legs) / TARGET_TIME, 1.0)
	_journeys[view.resident_id] = journey
	view.set_travel(ResidentView.Travel.WALK)
	set_process(true)
	return true


## Forgets the journey of resident `id`, who stays where it is.
func cancel(id: int) -> void:
	var journey: Journey = _journeys.get(id)
	if journey == null:
		return
	_journeys.erase(id)
	for car: ElevatorCar in _cars.values():
		car.waiting.erase(journey)
		car.riders.erase(journey)
	journey.view.set_travel(ResidentView.Travel.NONE)


## Forgets every journey (a new snapshot).
func clear() -> void:
	for id: int in _journeys.keys():
		cancel(id)


## `true` while resident `id` is on its way.
func is_travelling(id: int) -> bool:
	return _journeys.has(id)


## Number of residents on their way.
func count() -> int:
	return _journeys.size()


## Legs left to do of resident `id` (for the tests).
func legs_of(id: int) -> Array:
	var journey: Journey = _journeys.get(id)
	return journey.legs.duplicate() if journey != null else []


## Cabins of the shafts (for the tests).
func cars() -> Array:
	return _cars.values()


## Puts every resident on its way at its destination (for the tests).
func finish_all() -> void:
	for id: int in _journeys.keys():
		_finish(id)


## One frame of `delta` seconds.
func advance(delta: float) -> void:
	var crowd: float = 1.0 + maxf(_journeys.size() - CALM_CROWD, 0.0) / CROWD_STEP
	for id: int in _journeys.keys():
		var journey: Journey = _journeys[id]
		journey.age += delta
		if journey.age > MAX_TIME:
			journey.view.fade_in()
			_finish(id)
		elif not journey.is_ride():
			_walk(id, journey, delta * journey.boost * crowd)
	var moved: bool = false
	for car: ElevatorCar in _cars.values():
		if not car.is_busy():
			continue
		_queue_up(car, delta)
		var boost: float = crowd
		for journey: Journey in car.riders + car.waiting:
			boost = maxf(boost, journey.boost * crowd)
		car.step(delta, boost)
		_carry(car)
		moved = true
	if moved:
		queue_redraw()


func _process(delta: float) -> void:
	advance(delta)
	var busy: bool = not _journeys.is_empty()
	for car: ElevatorCar in _cars.values():
		busy = busy or car.is_busy()
	set_process(busy)


func _walk(id: int, journey: Journey, delta: float) -> void:
	if journey.is_over():
		_finish(id)
		return
	var leg: Dictionary = journey.legs[0]
	var view: ResidentView = journey.view
	var x: float = leg.get("walk", view.position.x)
	view.head_to(x)
	view.position.x = move_toward(view.position.x, x, WALK_SPEED * delta)
	if not is_equal_approx(view.position.x, x):
		return
	journey.legs.pop_front()
	if journey.is_over():
		_finish(id)
	elif journey.is_ride():
		_call_cabin(id, journey)


func _call_cabin(id: int, journey: Journey) -> void:
	var leg: Dictionary = journey.legs[0]
	var column: int = leg.get("ride", 0)
	var shaft: Vector2i = _paths.shaft_of(Vector2i(column, journey.ride_from()))
	var car: ElevatorCar = _cars.get(Vector2i(column, shaft.x))
	if car == null:
		_finish(id)
		return
	journey.view.set_travel(ResidentView.Travel.WAIT)
	car.waiting.append(journey)


## Those who wait on a floor stand side by side instead of on one another.
func _queue_up(car: ElevatorCar, delta: float) -> void:
	var taken: Dictionary = {}
	for journey: Journey in car.waiting:
		var floor_index: int = journey.ride_from()
		var place: int = taken.get(floor_index, 0)
		taken[floor_index] = place + 1
		var x: float = (car.column + 0.5) * _cell.x + QUEUE[place % QUEUE.size()]
		var view: ResidentView = journey.view
		view.position.x = move_toward(view.position.x, x, QUEUE_SPEED * delta)


## The passengers stand in their cabin.
func _carry(car: ElevatorCar) -> void:
	for index: int in car.riders.size():
		var offset: float = (index % 3 - 1) * 8.0
		var x: float = (car.column + 0.5) * _cell.x + offset
		car.riders[index].view.position = Vector2(x, (car.at + 1.0) * _cell.y - FEET)


func _finish(id: int) -> void:
	var journey: Journey = _journeys.get(id)
	if journey == null:
		return
	cancel(id)
	journey.view.position = journey.destination
	if journey.on_done.is_valid():
		journey.on_done.call()


## Rough time of `legs` from `from` at normal speed, in seconds.
func _duration(from: Vector2, legs: Array) -> float:
	var x: float = from.x
	var time: float = 0.0
	for leg: Dictionary in legs:
		if leg.has("walk"):
			var to: float = leg["walk"]
			time += absf(to - x) / WALK_SPEED
			x = to
		else:
			var start: int = leg["from"]
			var end: int = leg["to"]
			time += absi(end - start) / ElevatorCar.SPEED
	return time


func _draw() -> void:
	for car: ElevatorCar in _cars.values():
		var middle: float = (car.column + 0.5) * _cell.x
		var floor_line: float = (car.at + 1.0) * _cell.y - 10.0
		var cabin: Rect2 = Rect2(middle - CABIN.x / 2.0, floor_line - CABIN.y, CABIN.x, CABIN.y)
		draw_line(Vector2(middle, car.top * _cell.y), Vector2(middle, cabin.position.y), CABLE, 2.0)
		draw_rect(cabin, WALLS)
		if car.is_open():
			draw_rect(cabin.grow(-4.0), INSIDE)
		else:
			draw_rect(Rect2(cabin.position + Vector2(6, 8), Vector2(CABIN.x - 12, 18)), LIGHT)
		draw_rect(cabin, BORDER, false, 2.0)
