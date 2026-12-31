class_name RoomAmbience
extends Node2D
## Effects of the state of a room (T1.43): sparks while it has no power. Created on the first
## need; it freezes off screen.

var _sparks: CPUParticles2D
var _enabler: VisibleOnScreenEnabler2D


## Shows the effects of a room of `size`, powered or not.
func show_state(size: Vector2, powered: bool) -> void:
	if powered and _sparks == null:
		return
	if _sparks == null:
		_enabler = VisibleOnScreenEnabler2D.new()
		add_child(_enabler)
		_sparks = Particles.sparks()
		add_child(_sparks)
	_enabler.rect = Rect2(Vector2.ZERO, size)
	_sparks.position = Vector2(size.x * 0.5, 16.0)
	_sparks.emitting = not powered
	_sparks.visible = not powered


## `true` while sparks fly (for the tests).
func is_sparking() -> bool:
	return _sparks != null and _sparks.emitting
