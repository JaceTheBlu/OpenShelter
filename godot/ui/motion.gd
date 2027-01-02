class_name Motion
extends RefCounted
## Shared settings of the animations and effects (docs/ROADMAP.md T1.42, T1.43). `reduced` (energy
## saving, T1.46) keeps the feedback but drops the ornamental movement.

## Duration of the transition of a screen, in seconds.
const SCREEN: float = 0.18
## Duration of the count-up of a number, in seconds.
const COUNT: float = 0.6
## Duration of the move of a gauge to a new value, in seconds.
const GAUGE: float = 0.3
## Tint of a text that just changed (above 1: brighter than usual).
const FLASH: Color = Color(1.9, 1.6, 0.7)

static var reduced: bool = false
## The player asked for fewer effects: no camera shake, no flicker, fewer particles (R.49).
static var effects_reduced: bool = false


## `true` if the effects are to be calm (reduced animations or reduced effects).
static func calm() -> bool:
	return reduced or effects_reduced


## Moves `gauge` to `value`, smoothly once it was already filled and on screen.
static func gauge_to(gauge: Range, value: float) -> void:
	var running: Variant = gauge.get_meta(&"motion") if gauge.has_meta(&"motion") else null
	var smooth: bool = gauge.is_visible_in_tree() and gauge.has_meta(&"target") and not calm()
	var target: float = gauge.get_meta(&"target", value)
	gauge.set_meta(&"target", value)
	if smooth and is_equal_approx(target, value):
		return
	if running is Tween:
		var old: Tween = running
		old.kill()
	if not smooth:
		gauge.value = value
		return
	var tween: Tween = gauge.create_tween()
	tween.tween_property(gauge, "value", value, GAUGE)
	gauge.set_meta(&"motion", tween)


## Writes `text` in `label`; a text that replaces another one on screen flashes.
static func write(label: Label, text: String) -> void:
	if label.text == text:
		return
	var changed: bool = not label.text.is_empty() and label.is_visible_in_tree()
	label.text = text
	if changed and not calm():
		label.self_modulate = FLASH
		label.create_tween().tween_property(label, "self_modulate", Color.WHITE, COUNT)
