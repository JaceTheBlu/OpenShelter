class_name BuildMenu
extends Control
## Build mode (docs/ROADMAP.md T1.22, carousel since R.15): `open` shows `BuildScreen`, the
## carousel of the room types and the elevator; "Build" closes it and shows the valid places of the
## type (`room_build_options` or `elevator_build_options` of the bridge) with `PlacementBar`; a
## click on a place builds it. Cancelling the placement (or "back", `ui_cancel`) returns to the
## carousel; "back" on the carousel ends the mode.
##
## Costs, unlocking and valid places come from the bridge: nothing is computed here. A refused
## build is reported by `Main.send_command` (`GameEvents.command_failed`).

## The build mode started (`active`: the build screen or the bar of a placement is open) or
## ended; the HUD hides its buttons meanwhile.
signal mode_changed(active: bool)

const ELEVATOR: String = "elevator"

var _game: Main
var _shelter: ShelterView
var _screens: ScreenManager
## Room type being placed (`ELEVATOR` for an elevator); empty when nothing is placed.
var _pending: String = ""
var _bar: PlacementBar
## Entry selected in the carousel, selected again when it comes back.
var _selected: String = ""


## Binds the menu to `game` and to the view where the places are shown.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	_screens = game.screens()
	shelter.placement_chosen.connect(_on_placement_chosen)
	_screens.screen_closed.connect(_on_screen_closed)


## Opens the build screen (ends a placement in progress).
func open() -> void:
	if is_open():
		return
	cancel()
	var screen: BuildScreen = BuildScreen.new()
	screen.chosen.connect(choose)
	screen.selected.connect(func(id: String) -> void: _selected = id)
	screen.show_for(_game, _screens, _selected)
	mode_changed.emit(true)


## Opens the build screen, or closes it if it is open.
func toggle() -> void:
	if is_open():
		_screens.close(_screens.find(BuildScreen))
	else:
		open()


## `true` while the build screen is open.
func is_open() -> bool:
	return _screens != null and _screens.find(BuildScreen) != null


## `true` while valid places are shown.
func is_placing() -> bool:
	return not _pending.is_empty()


## Starts placing room type `id` (`"elevator"` for an elevator): closes the build screen and
## shows the valid places.
func choose(id: String) -> void:
	var options: Variant = BuildScreen.options(_game, id)
	if not options is Dictionary:
		return
	var details: Dictionary = options
	var screen: Control = _screens.find(BuildScreen)
	if screen != null:
		_screens.close(screen)
	cancel()
	_selected = id
	_pending = id
	var width: int = 1 if id == ELEVATOR else _game.content.rules.get("module_columns", 1)
	var cells: Array = details.get("cells", [])
	_shelter.show_placements(cells, width)
	_bar = PlacementBar.new()
	_bar.show_for(_screens, BuildScreen.entry_name(_game, id))
	mode_changed.emit(true)


## Ends the placement without building.
func cancel() -> void:
	var bar: PlacementBar = _bar
	_end_placement()
	if bar != null:
		_screens.close(bar)


## `true` if the entry `id` of the open build screen can be chosen (for the tests).
func is_entry_enabled(id: String) -> bool:
	var screen: BuildScreen = _screens.find(BuildScreen)
	return screen != null and screen.is_entry_enabled(id)


## Text of the card `id` of the open build screen (for the tests).
func entry_text(id: String) -> String:
	var screen: BuildScreen = _screens.find(BuildScreen)
	return screen.entry_text(id) if screen != null else ""


func _end_placement() -> void:
	_pending = ""
	_bar = null
	_shelter.hide_placements()


func _on_screen_closed(screen: Control) -> void:
	# The bar closed by the player (`cancel` forgets it first): back to the carousel.
	if screen == _bar:
		_end_placement()
		_reopen.call_deferred()
	if screen is PlacementBar or screen is BuildScreen:
		_emit_mode.call_deferred()


## Opens the carousel again, unless the player left the game or opened something else.
func _reopen() -> void:
	if is_inside_tree() and _screens.count() == 0 and not is_placing():
		open()


## Reports the mode once the screens have settled (a choice closes the screen, then opens the bar).
func _emit_mode() -> void:
	mode_changed.emit(is_open() or is_placing())


func _on_placement_chosen(cell: Dictionary) -> void:
	if _pending.is_empty():
		return
	var command: Dictionary = {"floor": cell.get("floor", 0), "column": cell.get("column", 0)}
	if _pending == ELEVATOR:
		command["type"] = "build_elevator"
	else:
		command["type"] = "build_room"
		command["def"] = _pending
	cancel()
	_game.send_command(command)
