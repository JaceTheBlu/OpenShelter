class_name ExtrasHud
extends Node
## Buttons of the HUD for the phase 5 screens (docs/ROADMAP.md T5.17): robots and crates, shown
## when the shelter owns some. It only reads the snapshots.

const BUTTON_SIZE: Vector2 = Vector2(104, 56)

var _game: Main
var _robots: Button = UiStyle.button("ui.robots.button")
var _crates: Button = UiStyle.button("")
var _crate_total: int = -1


## Adds the buttons to `row`, before its last one (the menu).
func setup(game: Main, row: HBoxContainer) -> void:
	_game = game
	_robots.name = "RobotsButton"
	_crates.name = "CratesButton"
	_crates.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	for button: Button in [_robots, _crates]:
		_add(row, button)
	_robots.pressed.connect(open_robots)
	_crates.pressed.connect(open_crates)
	GameEvents.snapshot_received.connect(_on_snapshot)
	GameEvents.changes_received.connect(_show_buttons)


## Opens the list of the robots.
func open_robots() -> void:
	if _game.screens().find(RobotsScreen) == null:
		RobotsScreen.new().show_robots(_game, _game.screens())


## Opens the list of the crates.
func open_crates() -> void:
	if _game.screens().find(CratesScreen) == null:
		CratesScreen.new().show_crates(_game, _game.screens())


func _add(row: HBoxContainer, button: Button) -> void:
	button.custom_minimum_size = BUTTON_SIZE
	button.visible = false
	row.add_child(button)
	row.move_child(button, row.get_child_count() - 2)


## A snapshot may come from another language or another game: every text is written again.
func _on_snapshot(snapshot: Dictionary) -> void:
	_crate_total = -1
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
