class_name BuildCarousel
extends TouchScroll
## Horizontal carousel of cards (docs/ROADMAP.md R.15): dragged with the finger or the mouse,
## with inertia, turned with the wheel or `step`; it comes to rest with a card in the middle.
## `centered` says which one, while it turns too. The same code moves it on a phone and on a
## computer (the engine's own drag only exists on touch screens).

## The card of index `index` is now the selected one.
signal centered(index: int)

const SEPARATION: int = 10
## Part of the speed lost per second of inertia.
const FRICTION: float = 5.0
## Speed under which the inertia stops, in pixels per second.
const REST_SPEED: float = 90.0
const MAX_SPEED: float = 3000.0
## Part of the remaining way covered per second when a card settles.
const SNAP_RATE: float = 14.0

var _row: HBoxContainer = HBoxContainer.new()
var _lead: Control = Control.new()
var _tail: Control = Control.new()
var _cards: Array[BuildCard] = []
var _index: int = 0
var _offset: float = 0.0
var _velocity: float = 0.0
var _pressed: bool = false
var _dragging: bool = false
var _settling: bool = false
var _press_x: float = 0.0
var _last_x: float = 0.0
var _last_usec: int = 0


func _init() -> void:
	super()
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_SHOW_NEVER
	vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_row.add_theme_constant_override("separation", SEPARATION)
	_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for spacer: Control in [_lead, _tail]:
		spacer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row.add_child(_lead)
	_row.add_child(_tail)
	add_child(_row)
	resized.connect(_fit_spacers)
	_row.sort_children.connect(_keep_centered, CONNECT_DEFERRED)
	set_process(false)


## Shows `cards`, in this order, `selected` in the middle.
func set_cards(cards: Array[BuildCard], selected: int) -> void:
	for card: BuildCard in _cards:
		_row.remove_child(card)
		if not cards.has(card):
			card.queue_free()
	_cards = cards
	for card: BuildCard in cards:
		_row.add_child(card)
	_row.move_child(_tail, _row.get_child_count() - 1)
	_index = clampi(selected, 0, maxi(cards.size() - 1, 0))
	_fit_spacers()
	_keep_centered()


## Number of the selected card.
func index() -> int:
	return _index


## Selects card `target` and brings it to the middle.
func select(target: int) -> void:
	if _cards.is_empty():
		return
	_velocity = 0.0
	_choose(clampi(target, 0, _cards.size() - 1))
	_settle()


## Selects the card `delta` cards further.
func step(delta: int) -> void:
	select(_index + delta)


## `true` while it turns by itself (inertia or settling).
func is_turning() -> bool:
	return _velocity != 0.0 or _settling


## Position of the scroll, in pixels (for the tests).
func offset() -> float:
	return _offset


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		_on_button(event as InputEventMouseButton)
	elif event is InputEventMouseMotion and _pressed:
		_on_motion((event as InputEventMouseMotion).position.x)
		accept_event()


func _on_button(event: InputEventMouseButton) -> void:
	var wheel: Dictionary = {
		MOUSE_BUTTON_WHEEL_UP: -1,
		MOUSE_BUTTON_WHEEL_LEFT: -1,
		MOUSE_BUTTON_WHEEL_DOWN: 1,
		MOUSE_BUTTON_WHEEL_RIGHT: 1,
	}
	if wheel.has(event.button_index):
		if event.pressed:
			var turn: int = wheel[event.button_index]
			step(turn)
		accept_event()
		return
	if event.button_index != MOUSE_BUTTON_LEFT:
		return
	accept_event()
	if event.pressed:
		_pressed = true
		_dragging = false
		_settling = false
		_velocity = 0.0
		_offset = scroll_horizontal
		_press_x = event.position.x
		_last_x = event.position.x
		_last_usec = Time.get_ticks_usec()
		set_process(false)
	elif _pressed:
		_release(event.position)


func _on_motion(x: float) -> void:
	if not _dragging:
		if absf(x - _press_x) < TouchScroll.DEADZONE:
			return
		_dragging = true
	var now: int = Time.get_ticks_usec()
	var elapsed: float = maxf((now - _last_usec) / 1000000.0, 0.001)
	var moved: float = _last_x - x
	_velocity = clampf(moved / elapsed, -MAX_SPEED, MAX_SPEED)
	_last_x = x
	_last_usec = now
	_move_to(_offset + moved)
	_choose(_nearest())


func _release(at: Vector2) -> void:
	_pressed = false
	if not _dragging:
		var tapped: int = _card_at(at)
		if tapped >= 0:
			Audio.play("click")
			select(tapped)
		return
	_dragging = false
	# A finger that stopped before it left gives no push.
	if Time.get_ticks_usec() - _last_usec > 80000 or absf(_velocity) < REST_SPEED:
		_velocity = 0.0
		_settle()
	else:
		set_process(true)


func _process(delta: float) -> void:
	if _velocity != 0.0:
		var before: float = _offset
		_move_to(_offset + _velocity * delta)
		_velocity *= exp(-FRICTION * delta)
		_choose(_nearest())
		if absf(_velocity) < REST_SPEED or is_equal_approx(before, _offset):
			_velocity = 0.0
			_settle()
		return
	var target: float = _offset_of(_index)
	_move_to(lerpf(_offset, target, minf(SNAP_RATE * delta, 1.0)))
	if absf(_offset - target) < 1.0:
		_move_to(target)
		_settling = false
		set_process(false)


func _settle() -> void:
	_settling = true
	if Motion.reduced:
		_settling = false
		_move_to(_offset_of(_index))
		set_process(false)
		return
	set_process(true)


## Keeps the selected card in the middle when the cards move (a text size, a new screen size).
func _keep_centered() -> void:
	if not _pressed and _velocity == 0.0 and not _cards.is_empty():
		if _settling:
			return
		_move_to(_offset_of(_index))


func _choose(target: int) -> void:
	if target == _index or target < 0:
		return
	_index = target
	centered.emit(_index)


func _move_to(value: float) -> void:
	var last: float = _offset_of(_cards.size() - 1)
	_offset = clampf(value, 0.0, maxf(last, 0.0))
	scroll_horizontal = roundi(_offset)


## Scroll that puts card `target` in the middle.
func _offset_of(target: int) -> float:
	if target < 0 or target >= _cards.size():
		return 0.0
	var card: BuildCard = _cards[target]
	return card.position.x + card.size.x / 2.0 - size.x / 2.0


func _nearest() -> int:
	var found: int = _index
	var best: float = INF
	for target: int in _cards.size():
		var distance: float = absf(_offset_of(target) - _offset)
		if distance < best:
			best = distance
			found = target
	return found


func _card_at(at: Vector2) -> int:
	var point: Vector2 = get_global_transform() * at
	for target: int in _cards.size():
		if _cards[target].get_global_rect().has_point(point):
			return target
	return -1


## The first and last cards can reach the middle.
func _fit_spacers() -> void:
	var width: float = maxf((size.x - BuildCard.WIDTH) / 2.0 - SEPARATION, 0.0)
	_lead.custom_minimum_size.x = width
	_tail.custom_minimum_size.x = width
