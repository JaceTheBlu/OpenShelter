class_name ScreenManager
extends Control
## Opens and closes the screens of the interface (docs/ARCHITECTURE.md § 7): panels, dialogs,
## menus. Screens are stacked; a modal screen dims and blocks what is below it. The "back"
## action (`ui_cancel`: Escape, back button of Android) closes the top screen, or emits
## `back_on_empty` when no screen is open.

## A screen was closed.
signal screen_closed(screen: Control)
## The "back" action was used with no screen open.
signal back_on_empty

## Meta of a screen that "back" does not close (the title screen): back leaves the application
## there, as expected on Android.
const STICKY: StringName = &"sticky"
## Meta of a docked screen (`Vector2`): it slides in from this offset instead of growing.
const SLIDE: StringName = &"slide"
const DIM: Color = Color(0.02, 0.03, 0.06, 0.62)
## Scale of a screen when it starts to open.
const OPEN_SCALE: float = 0.96
const CLOSE_SCALE: float = 0.97

## Screens open, from the bottom one to the top one.
var _stack: Array[Control] = []
## Dim background of each modal screen.
var _dims: Dictionary = {}


func _ready() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Opens `screen` on top of the others; a `modal` screen dims and blocks what is below.
func open(screen: Control, modal: bool = true) -> void:
	if modal:
		var dim: ColorRect = ColorRect.new()
		dim.color = DIM
		dim.set_anchors_preset(Control.PRESET_FULL_RECT)
		dim.mouse_filter = Control.MOUSE_FILTER_STOP
		add_child(dim)
		_dims[screen] = dim
		if not Motion.calm():
			_fade(dim, 0.0, 1.0)
	add_child(screen)
	_stack.append(screen)
	Audio.play("open")
	if not Motion.calm():
		_fade(screen, 0.0, 1.0)
		_move_in(screen)


## Closes `screen` (and frees it) if it is open.
func close(screen: Control) -> void:
	if not _stack.has(screen):
		return
	_stack.erase(screen)
	var dim: Control = _dims.get(screen)
	if dim != null:
		_dims.erase(screen)
		_fade_out(dim)
	_fade_out(screen)
	Audio.play("close")
	screen_closed.emit(screen)


## Lets what is below `screen` be seen (an item is dragged out of it, T1.54), or shows it again.
## The screen still takes the input.
func see_through(screen: Control, through: bool) -> void:
	var alpha: float = 0.0 if through else 1.0
	var dim: Control = _dims.get(screen)
	for node: Control in [screen, dim]:
		if node != null and _stack.has(screen):
			node.modulate.a = alpha


## Closes the top screen, if any.
func close_top() -> void:
	var screen: Control = top()
	if screen != null:
		close(screen)


## Top screen, or `null`.
func top() -> Control:
	if _stack.is_empty():
		return null
	return _stack[_stack.size() - 1]


## Number of open screens.
func count() -> int:
	return _stack.size()


## First open screen whose script is `type` (a `class_name`), or `null`.
func find(type: Script) -> Control:
	for screen: Control in _stack:
		if screen.get_script() == type:
			return screen
	return null


## Opening transition: a docked screen slides in, the others grow slightly into place (the
## layout ends as it was).
func _move_in(screen: Control) -> void:
	if screen.has_meta(SLIDE):
		var from: Vector2 = screen.get_meta(SLIDE)
		_slide(screen, from, Vector2.ZERO, Tween.EASE_OUT)
		return
	_grow(screen, OPEN_SCALE, 1.0, Tween.EASE_OUT)


## Offsets rather than the position: a new layout during the slide keeps it right.
func _slide(screen: Control, from: Vector2, to: Vector2, ease_type: Tween.EaseType) -> void:
	var tween: Tween = screen.create_tween().set_trans(Tween.TRANS_CUBIC).set_parallel(true)
	for side: String in ["offset_left", "offset_top", "offset_right", "offset_bottom"]:
		var axis: int = 0 if side in ["offset_left", "offset_right"] else 1
		var rest: float = screen.get(side)
		screen.set(side, rest + from[axis])
		var step: PropertyTweener = tween.tween_property(
			screen, side, rest + to[axis], Motion.SCREEN
		)
		step.set_ease(ease_type)


func _grow(screen: Control, from: float, to: float, ease_type: Tween.EaseType) -> void:
	screen.pivot_offset = get_viewport_rect().size / 2.0 - screen.position
	screen.scale = Vector2.ONE * from
	var tween: Tween = screen.create_tween().set_trans(Tween.TRANS_CUBIC)
	tween.tween_property(screen, "scale", Vector2.ONE * to, Motion.SCREEN).set_ease(ease_type)


func _fade(node: Control, from: float, to: float) -> Tween:
	node.modulate.a = from
	var tween: Tween = node.create_tween()
	tween.tween_property(node, "modulate:a", to, Motion.SCREEN)
	return tween


## Fades a closed screen (or dim) out, then frees it; it takes no more input meanwhile.
func _fade_out(node: Control) -> void:
	node.mouse_behavior_recursive = Control.MOUSE_BEHAVIOR_DISABLED
	node.focus_behavior_recursive = Control.FOCUS_BEHAVIOR_DISABLED
	if Motion.calm():
		node.queue_free()
		return
	_fade(node, node.modulate.a, 0.0).tween_callback(node.queue_free)
	if node is ColorRect:
		return
	if node.has_meta(SLIDE):
		var to: Vector2 = node.get_meta(SLIDE)
		_slide(node, Vector2.ZERO, to, Tween.EASE_IN)
	else:
		_grow(node, 1.0, CLOSE_SCALE, Tween.EASE_IN)


func _unhandled_input(event: InputEvent) -> void:
	if not event.is_action_pressed("ui_cancel"):
		return
	get_viewport().set_input_as_handled()
	_back()


## The back button of Android (`application/config/quit_on_go_back` is off).
func _notification(what: int) -> void:
	if what != NOTIFICATION_WM_GO_BACK_REQUEST:
		return
	if top() != null and top().has_meta(STICKY):
		get_tree().quit()
	else:
		_back()


func _back() -> void:
	if _stack.is_empty():
		back_on_empty.emit()
	elif not top().has_meta(STICKY):
		close_top()
