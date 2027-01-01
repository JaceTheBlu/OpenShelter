class_name ExtrasHud
extends Node
## Buttons of the HUD for the phase 5 screens (docs/ROADMAP.md T5.17 and T5.18): robots and
## crates, shown when the shelter owns some, and the objectives at the top right, with the number
## of rewards to claim. It only reads the snapshots.

const BUTTON_SIZE: Vector2 = Vector2(104, 56)
## Top of the button of the objectives, under the resources; lower when the game time is shown
## there (R.37).
const OBJECTIVES_TOP: float = 74.0
const OBJECTIVES_TOP_UNDER_TIME: float = 126.0
const SIDE: float = 8.0
const PULSE: float = 0.25
## Meta of a button of the row: the width it has when there is room.
const WIDE: StringName = &"wide"

var _game: Main
var _robots: Button = UiStyle.button("ui.robots.button")
var _crates: Button = UiStyle.button("")
var _objectives: Button = UiStyle.button("")
var _explorers: Button
var _row: HBoxContainer
var _crate_total: int = -1
var _claimable: int = -1
var _shown: bool = true


## Adds the buttons to `row`, before its last one (the menu), and the one of the objectives to
## `hud`.
func setup(game: Main, row: HBoxContainer, hud: Node) -> void:
	_game = game
	_add_objectives(hud)
	_explorers = row.get_node("OutsideButton")
	GameEvents.sim_event_received.connect(_on_sim_event)
	_robots.name = "RobotsButton"
	_crates.name = "CratesButton"
	_crates.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	for button: Button in [_robots, _crates]:
		_add(row, button)
	_row = row
	for button: Button in row.get_children():
		button.set_meta(WIDE, button.custom_minimum_size.x)
	row.minimum_size_changed.connect(_fit_row, CONNECT_DEFERRED)
	row.get_viewport().size_changed.connect(_fit_row)
	_robots.pressed.connect(open_robots)
	_crates.pressed.connect(open_crates)
	GameEvents.snapshot_received.connect(_on_snapshot)
	GameEvents.changes_received.connect(_show_buttons)


## Shows or hides what is outside the row of buttons (no game on the title screen).
func set_shown(shown: bool) -> void:
	_shown = shown
	_objectives.visible = shown and _has_objectives()


## Button of the objectives (for the tests).
func objectives_button() -> Button:
	return _objectives


## Opens the objectives and achievements.
func open_objectives() -> void:
	if _game.screens().find(ObjectivesScreen) == null:
		ObjectivesScreen.new().show_objectives(_game, _game.screens())


## Opens the list of the robots.
func open_robots() -> void:
	if _game.screens().find(RobotsScreen) == null:
		RobotsScreen.new().show_robots(_game, _game.screens())


## Opens the list of the crates.
func open_crates() -> void:
	if _game.screens().find(CratesScreen) == null:
		CratesScreen.new().show_crates(_game, _game.screens())


func _add_objectives(hud: Node) -> void:
	_objectives.name = "ObjectivesButton"
	_objectives.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_objectives.custom_minimum_size = BUTTON_SIZE
	_objectives.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_objectives.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_objectives.offset_right = -SIDE
	_objectives.offset_left = -SIDE
	_place_objectives("show_play_time")
	Options.changed.connect(_place_objectives)
	_objectives.visible = false
	_objectives.pressed.connect(open_objectives)
	hud.add_child(_objectives)


func _place_objectives(key: String) -> void:
	if key != "show_play_time":
		return
	_objectives.offset_top = OBJECTIVES_TOP_UNDER_TIME if Options.value(key) else OBJECTIVES_TOP
	_objectives.offset_bottom = _objectives.offset_top + BUTTON_SIZE.y
	_objectives.reset_size()


func _has_objectives() -> bool:
	var defs: Array = _game.content.definitions.get("objectives", [])
	return not defs.is_empty()


func _add(row: HBoxContainer, button: Button) -> void:
	button.custom_minimum_size = BUTTON_SIZE
	button.visible = false
	row.add_child(button)
	row.move_child(button, row.get_child_count() - 2)


## With a large text the buttons of the row are only as wide as their text, so that the last one
## stays on the screen (R.08).
func _fit_row() -> void:
	var needed: float = 0.0
	var shown: Array[Button] = []
	for button: Button in _row.get_children():
		if button.visible:
			shown.append(button)
			var wide: float = button.get_meta(WIDE)
			needed += maxf(wide, button.get_minimum_size().x)
	needed += _row.get_theme_constant("separation") * maxi(shown.size() - 1, 0)
	var fits: bool = needed <= _row.get_viewport_rect().size.x - _row.offset_left - SIDE
	for button: Button in _row.get_children():
		var wide: float = button.get_meta(WIDE)
		button.custom_minimum_size.x = wide if fits else UiStyle.MIN_BUTTON.x


## A snapshot may come from another language or another game: every text is written again.
func _on_snapshot(snapshot: Dictionary) -> void:
	_crate_total = -1
	_claimable = -1
	_show_buttons(snapshot)


func _show_buttons(_changes: Dictionary) -> void:
	_robots.visible = not _game.store.robots.is_empty()
	var total: int = 0
	var crates: Dictionary = _game.store.header.get("crates", {})
	for count: int in crates.values():
		total += count
	if total != _crate_total:
		_crate_total = total
		_crates.text = tr("ui.crates.button") % total
		_crates.visible = total > 0
	_show_claimable()


func _show_claimable() -> void:
	var slots: Array = _game.store.header.get("objectives", [])
	var ready: int = 0
	for slot: Dictionary in slots:
		if slot.get("complete", false):
			ready += 1
	_objectives.visible = _shown and _has_objectives()
	if ready == _claimable:
		return
	_claimable = ready
	var text: String = tr("ui.objectives.button")
	_objectives.text = text if ready == 0 else "%s (%d)" % [text, ready]
	_objectives.theme_type_variation = &"" if ready == 0 else UiStyle.PRIMARY


## A round played outside has no message (there are many): the explorers button blinks.
func _on_sim_event(event: Dictionary) -> void:
	if event.get("type", "") != "exploration_round_played" or Motion.reduced:
		return
	var tween: Tween = _explorers.create_tween()
	tween.tween_property(_explorers, "modulate", UiStyle.ACCENT, PULSE)
	tween.tween_property(_explorers, "modulate", Color.WHITE, PULSE)
