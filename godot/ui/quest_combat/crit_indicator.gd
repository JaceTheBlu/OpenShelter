class_name CritIndicator
extends Control
## The critical indicator (GAME_RULES § 11.8): a ring closes on the target ring over each cycle
## of `critical_window`; it is on it, and the strike the strongest, at mid-cycle. The perfect
## band is drawn around the target. Drawing only: the core measures the timing.

const BAND: Color = Color(0.43, 0.87, 0.55, 0.35)
const REDUCED_STEPS: int = 12

## Place of the present instant in the cycle, from 0 to 1.
var phase: float = 0.0
## Half width of the perfect band, as a part of the cycle.
var perfect: float = 0.0


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Shows the instant `now` of the window `window` (`{"ready_ms", "cycle_ms", "perfect_ms"}`).
func show_window(window: Dictionary, now: int) -> void:
	var cycle: int = window.get("cycle_ms", 0)
	if cycle <= 0:
		return
	var ready: int = window.get("ready_ms", 0)
	var half: int = window.get("perfect_ms", 0)
	phase = float(posmod(now - ready, cycle)) / cycle
	perfect = float(half) / cycle
	queue_redraw()


## `true` while the ring is in the perfect band.
func is_perfect() -> bool:
	return absf(phase - 0.5) <= perfect


func _draw() -> void:
	var center: Vector2 = size / 2.0
	var outer: float = minf(size.x, size.y) / 2.0 - 4.0
	var target: float = outer / 2.0
	var width: float = maxf(perfect * outer * 2.0, 3.0)
	draw_arc(center, target, 0.0, TAU, 48, BAND, width)
	draw_arc(center, target, 0.0, TAU, 48, UiStyle.GOOD, 2.0)
	var color: Color = UiStyle.GOOD if is_perfect() else UiStyle.ACCENT
	draw_arc(center, maxf(outer * (1.0 - phase), 1.0), 0.0, TAU, 48, color, 4.0)
