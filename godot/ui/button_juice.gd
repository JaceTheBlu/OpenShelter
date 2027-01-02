class_name ButtonJuice
extends RefCounted
## Feel of every button (docs/ROADMAP.md R.54): it sinks while held and springs back, and the
## pointer shows it can be clicked. The colours of the states are those of `UiTheme`. Attached
## by `Audio` to each button that enters the tree. A container that sorts again puts the scale
## back to one, which is harmless.

## Pixels a button loses in width while held, and the smallest scale that gives.
const SHRINK: float = 10.0
const MIN_SCALE: float = 0.93
const DOWN: float = 0.06
const UP: float = 0.18


## Binds the feedback to `button`.
static func attach(button: BaseButton) -> void:
	if button.mouse_default_cursor_shape == Control.CURSOR_ARROW:
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	# A switch moves its knob: it does not sink.
	if button is CheckButton or button is CheckBox:
		return
	button.button_down.connect(press.bind(button))
	button.button_up.connect(release.bind(button))


## The button sinks.
static func press(button: BaseButton) -> void:
	if Motion.calm():
		return
	var small: float = maxf(MIN_SCALE, 1.0 - SHRINK / maxf(button.size.x, 1.0))
	_scale(button, small, DOWN, Tween.TRANS_QUAD)


## The button springs back.
static func release(button: BaseButton) -> void:
	if button.scale != Vector2.ONE:
		_scale(button, 1.0, UP, Tween.TRANS_BACK)


static func _scale(
	button: BaseButton, to: float, duration: float, trans: Tween.TransitionType
) -> void:
	if not button.is_inside_tree():
		button.scale = Vector2.ONE * to
		return
	var old: Variant = button.get_meta(&"sink") if button.has_meta(&"sink") else null
	if old is Tween:
		var running: Tween = old
		running.kill()
	button.pivot_offset = button.size / 2.0
	var tween: Tween = button.create_tween().set_trans(trans).set_ease(Tween.EASE_OUT)
	tween.tween_property(button, "scale", Vector2.ONE * to, duration)
	button.set_meta(&"sink", tween)
