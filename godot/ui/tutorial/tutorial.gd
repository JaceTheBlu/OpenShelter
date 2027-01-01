class_name Tutorial
extends Control
## The welcome tutorial (docs/ROADMAP.md R.05): a short list of steps, each with a bubble and a
## frame around what it talks about. A step ends on the real event of the game, or with "Skip";
## nothing of the game is decided here. "Done" is kept in the options (`user://settings.cfg`).
##
## The step "arrival" asks the core for its newcomer (`tutorial_arrival`, R.38) once the screens
## are closed, and ends when the card of the arrival is closed. The core says when nobody can
## come: the bubble tells why.

const STEPS: Array[String] = ["build", "assign", "collect", "objectives", "arrival"]
## Arrivals that knock at the door (a birth does not).
const DOOR_SOURCES: Array[String] = ["radio", "wanderer", "crate"]
const WIDTH: float = 460.0
## Top right, under the button of the objectives: a new shelter is on the left, and the places
## of a first room must stay free. Lower when the game time is shown above that button (R.37).
const TOP: float = 140.0
const TOP_UNDER_TIME: float = 192.0
## Higher and wider while the carousel of the build mode is open, with a shorter text, so that
## the bubble stays above the panel of the carousel, even with the largest texts.
const BUILD_TOP: float = 80.0
const BUILD_WIDTH: float = 760.0
## Narrow, beside the card of the arrival.
const CARD_WIDTH: float = 320.0
const SIDE: float = 8.0
const FRAME_WIDTH: float = 4.0
const FRAME_MARGIN: float = 4.0
## Pulses of the frame per second.
const PULSE: float = 1.5

var _game: Main
var _column: VBoxContainer = VBoxContainer.new()
var _panel: PanelContainer = UiStyle.panel()
var _count: Label = UiStyle.label("", UiStyle.MUTED)
var _text: Label = UiStyle.label("")
var _skip: Button = UiStyle.button("ui.tutorial.skip", UiStyle.PRIMARY)
var _quit: Button = UiStyle.button("ui.tutorial.quit")
var _active: bool = false
var _row: HBoxContainer = HBoxContainer.new()
## The newcomer of the step "arrival": asked for, at the door, or refused (error code).
var _asked: bool = false
var _at_the_door: bool = false
var _refusal: String = ""
## Steps already done, in any order: a player may be ahead of the bubble.
var _done: Dictionary = {}
var _clock: float = 0.0


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	visible = false
	_column.add_theme_constant_override("separation", 8)
	_column.custom_minimum_size.x = WIDTH
	_count.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_column.add_child(_count)
	_text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_column.add_child(_text)
	_row.alignment = BoxContainer.ALIGNMENT_END
	_row.add_theme_constant_override("separation", 12)
	_row.add_child(_quit)
	_row.add_child(_skip)
	_column.add_child(_row)
	_panel.add_child(_column)
	_panel.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_panel.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_panel.offset_right = -SIDE
	_panel.offset_left = -SIDE
	_panel.offset_top = TOP
	add_child(_panel)
	# The height of the wrapped text is only known once it has its width.
	_panel.minimum_size_changed.connect(_panel.reset_size, CONNECT_DEFERRED)
	_skip.pressed.connect(skip)
	_quit.pressed.connect(finish)


## Binds the tutorial to `game`.
func setup(game: Main) -> void:
	_game = game
	GameEvents.sim_event_received.connect(_on_sim_event)
	GameEvents.command_failed.connect(_on_command_failed)
	game.screens().screen_closed.connect(_on_screen_closed)


## Starts from the first step.
func start() -> void:
	_active = true
	_done.clear()
	_asked = false
	_at_the_door = false
	_refusal = ""
	var objectives: Array = _game.content.definitions.get("objectives", [])
	if objectives.is_empty():
		_done["objectives"] = true
	_show_step()


## Hides without marking anything (the game is left).
func stop() -> void:
	_active = false
	visible = false


## Ends the tutorial for good: the core will bring nobody for it any more.
func finish() -> void:
	if _active:
		_game.send_command({"type": "end_tutorial"})
	stop()
	Options.set_value("tutorial_replay", false)
	Options.set_value("tutorial_done", true)


## Leaves the current step.
func skip() -> void:
	_complete(step())


## Step shown, `""` when the tutorial is not running.
func step() -> String:
	if not _active:
		return ""
	for id: String in STEPS:
		if not _done.has(id):
			return id
	return ""


## Rectangle of the bubble (for the tests).
func bubble_rect() -> Rect2:
	return _panel.get_global_rect()


## Rectangle of the screen that the current step points at; empty if nothing is to be shown.
func target_rect() -> Rect2:
	match step():
		"build":
			return _build_rect()
		"arrival":
			return _arrival_rect()
		"assign":
			return _room_rect("entrance")
		"collect":
			return _room_rect("production")
		"objectives":
			return _hud_rect("Hud/ObjectivesButton")
	return Rect2()


func _process(delta: float) -> void:
	if not _active:
		return
	if step() == "objectives" and _game.screens().find(ObjectivesScreen) != null:
		_complete("objectives")
		return
	if step() == "arrival" and not _asked and _game.screens().count() == 0:
		_ask_arrival()
	_place()
	if visible:
		_clock += delta
		queue_redraw()


## A screen over the game hides the bubble, which must not cover what the player reads; the
## carousel is what the step "build" talks about, and the card of the newcomer the step
## "arrival": the bubble stays beside it.
func _place() -> void:
	var building: bool = step() == "build" and _game.screens().top() is BuildScreen
	var welcoming: bool = _card() != null
	visible = _game.screens().count() == 0 or building or welcoming
	var under_time: bool = Options.value("show_play_time")
	var top: float = TOP_UNDER_TIME if under_time else TOP
	var width: float = WIDTH
	var text: String = "ui.tutorial.step_" + step()
	if building:
		top = BUILD_TOP
		width = BUILD_WIDTH
		text = "ui.tutorial.step_build_pick"
	elif step() == "arrival":
		width = CARD_WIDTH if welcoming else WIDTH
		if _at_the_door:
			text = "ui.tutorial.step_arrival_welcome"
		elif _refusal == "shelter_full":
			text = "ui.tutorial.step_arrival_full"
		elif not _refusal.is_empty():
			text = "ui.tutorial.step_arrival_none"
	# Beside the card there is nothing to skip: its button ends the step.
	_row.visible = not welcoming
	if (
		not is_equal_approx(_panel.offset_top, top)
		or not is_equal_approx(_column.custom_minimum_size.x, width)
		or _text.text != text
	):
		_text.text = text
		_column.custom_minimum_size.x = width
		_panel.offset_top = top
		_panel.reset_size()


## Card of the newcomer, when the step "arrival" shows it on top.
func _card() -> ArrivalScreen:
	if step() != "arrival" or not _at_the_door:
		return null
	return _game.screens().top() as ArrivalScreen


func _ask_arrival() -> void:
	_asked = true
	_game.send_command({"type": "tutorial_arrival"})


func _draw() -> void:
	var rect: Rect2 = target_rect()
	if not rect.has_area():
		return
	var color: Color = UiStyle.ACCENT
	if not Motion.reduced:
		color.a = 0.65 + 0.35 * sin(_clock * TAU * PULSE)
	draw_rect(rect.grow(FRAME_MARGIN), color, false, FRAME_WIDTH)


func _on_sim_event(event: Dictionary) -> void:
	if not _active:
		return
	match event.get("type", ""):
		"room_built":
			_complete("build")
		"resident_assigned":
			if event.get("room") != null:
				_complete("assign")
		"residents_swapped":
			_complete("assign")
		"production_collected":
			_complete("collect")
		"resident_arrived":
			if event.get("source", "") not in DOOR_SOURCES:
				return
			# At its step, the newcomer is to be welcomed first.
			if step() == "arrival":
				_at_the_door = true
			else:
				_complete("arrival")


## The core refused the newcomer: the bubble says why, and "Skip" ends the step.
func _on_command_failed(code: String) -> void:
	if _active and _asked and code in ["shelter_full", "tutorial_over"]:
		_refusal = code


func _on_screen_closed(screen: Control) -> void:
	if screen is ArrivalScreen and _at_the_door and step() == "arrival":
		_complete("arrival")


func _complete(id: String) -> void:
	if not _active or id.is_empty() or _done.has(id):
		return
	var shown: bool = id == step()
	_done[id] = true
	if step().is_empty():
		finish()
	elif shown:
		_show_step()


func _show_step() -> void:
	var id: String = step()
	var number: int = STEPS.find(id) + 1
	_count.text = tr("ui.tutorial.count") % [number, STEPS.size()]
	_place()
	# The bubble shrinks back to the new text.
	_panel.reset_size()
	queue_redraw()


func _hud_rect(path: String) -> Rect2:
	var control: Control = _game.get_node(path)
	return control.get_global_rect() if control.is_visible_in_tree() else Rect2()


## The button of the carousel, else the one of the HUD.
func _build_rect() -> Rect2:
	var screen: BuildScreen = _game.screens().find(BuildScreen)
	if screen != null:
		return screen.build_button().get_global_rect()
	return _hud_rect("Hud/Buttons/BuildButton")


## The button of the card of the newcomer, else the airlock.
func _arrival_rect() -> Rect2:
	var card: ArrivalScreen = _card()
	if card != null:
		return card.welcome_button().get_global_rect()
	return _room_rect("entrance")


## First room of `category` on screen that the HUD and the bubble leave clear, so that its
## frame crosses nothing (R.37); else the first one.
func _room_rect(category: String) -> Rect2:
	var first: Rect2 = Rect2()
	var covers: Array[Rect2] = _covers()
	var ids: Array = _game.store.rooms.keys()
	ids.sort()
	for id: int in ids:
		var room: Dictionary = _game.store.rooms[id]
		var def_id: String = room.get("def", "")
		if _game.content.room_def(def_id).get("category", "") != category:
			continue
		var view: RoomView = _game.shelter().room_view(id)
		if view == null:
			continue
		var rect: Rect2 = view.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, view.size)
		if _is_clear(rect.grow(FRAME_MARGIN + FRAME_WIDTH), covers):
			return rect
		if not first.has_area():
			first = rect
	return first


## What is drawn over the shelter: the HUD, its messages and the bubble.
func _covers() -> Array[Rect2]:
	var covers: Array[Rect2] = [bubble_rect()]
	for path: String in [
		"Hud/ResourceBar", "Hud/GameTimeLabel", "Hud/ObjectivesButton", "Hud/Buttons"
	]:
		covers.append(_hud_rect(path))
	for message: Node in _game.feed().get_children():
		var control: Control = message as Control
		if control != null and control.is_visible_in_tree():
			covers.append(control.get_global_rect())
	return covers


func _is_clear(rect: Rect2, covers: Array[Rect2]) -> bool:
	if not _game.get_viewport().get_visible_rect().encloses(rect):
		return false
	for cover: Rect2 in covers:
		if cover.has_area() and cover.intersects(rect):
			return false
	return true
