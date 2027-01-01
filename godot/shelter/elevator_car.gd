class_name ElevatorCar
extends RefCounted
## The cabin of an elevator shaft (docs/ROADMAP.md R.16): it goes where its first passenger
## wants, else to the first resident who waits for it, stops on the way for those who wait or get
## off there, and takes on board all those waiting on the floor where it stops. Display only.

## Floors per second at normal speed, and longest time to cross the whole shaft, in seconds
## (the cabin of a deep shelter is faster).
const SPEED: float = 3.0
const CROSSING: float = 3.0
## Time the doors stay open at a stop, in seconds.
const DOORS: float = 0.2

var column: int = 0
var top: int = 0
var bottom: int = 0
## Floor of the cabin, between two floors while it moves.
var at: float = 0.0
## Journeys waiting for the cabin and journeys inside it, in order of arrival.
var waiting: Array[Journey] = []
var riders: Array[Journey] = []
var _doors: float = 0.0


func _init(shaft_column: int, shaft: Vector2i) -> void:
	column = shaft_column
	top = shaft.x
	bottom = shaft.y
	at = top


## `true` while the cabin has something to do.
func is_busy() -> bool:
	return _doors > 0.0 or not waiting.is_empty() or not riders.is_empty()


## `true` while the doors are open at a stop.
func is_open() -> bool:
	return _doors > 0.0


## Floors per second without hurry.
func speed() -> float:
	return maxf(SPEED, (bottom - top) / CROSSING)


## Moves for `delta` seconds, `boost` times faster than normal.
func step(delta: float, boost: float) -> void:
	if _doors > 0.0:
		_doors -= delta * boost
		return
	var goal: int
	if not riders.is_empty():
		goal = riders[0].ride_to()
	elif not waiting.is_empty():
		goal = waiting[0].ride_from()
	else:
		return
	var stop: int = _next_stop(goal)
	at = move_toward(at, stop, speed() * boost * delta)
	if is_equal_approx(at, stop):
		at = stop
		_stop(stop)


## First floor on the way to `goal` where somebody gets on or off, `goal` without one.
func _next_stop(goal: int) -> int:
	var floors: Array[int] = []
	for journey: Journey in riders:
		floors.append(journey.ride_to())
	for journey: Journey in waiting:
		floors.append(journey.ride_from())
	var stop: int = goal
	for floor_index: int in floors:
		var ahead: bool = (floor_index - at) * (goal - at) > 0.0
		if ahead and absf(floor_index - at) < absf(stop - at):
			stop = floor_index
	return stop


func _stop(floor_index: int) -> void:
	for journey: Journey in riders.duplicate():
		if journey.ride_to() == floor_index:
			riders.erase(journey)
			journey.leave_cabin()
	for journey: Journey in waiting.duplicate():
		if journey.ride_from() == floor_index:
			waiting.erase(journey)
			riders.append(journey)
			journey.enter_cabin()
	_doors = DOORS
