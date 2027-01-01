class_name Journey
extends RefCounted
## One resident on its way (docs/ROADMAP.md R.16): the legs given by `ShelterPaths`, walked or
## ridden one after the other.

var view: ResidentView
## Legs left to do, the current one first.
var legs: Array = []
## Feet position at the end.
var destination: Vector2
## Speed factor that keeps a long way short.
var boost: float = 1.0
## Seconds since the start.
var age: float = 0.0
## Called at the end (`Callable()`: nothing).
var on_done: Callable


## `true` once every leg is done.
func is_over() -> bool:
	return legs.is_empty()


## `true` if the current leg is a ride.
func is_ride() -> bool:
	return _leg().has("ride")


func ride_from() -> int:
	return _leg().get("from", 0)


func ride_to() -> int:
	return _leg().get("to", 0)


func enter_cabin() -> void:
	view.set_travel(ResidentView.Travel.RIDE)


func leave_cabin() -> void:
	legs.pop_front()
	view.set_travel(ResidentView.Travel.WALK)


## The current leg, `{}` once done.
func _leg() -> Dictionary:
	if legs.is_empty():
		return {}
	var leg: Dictionary = legs[0]
	return leg
