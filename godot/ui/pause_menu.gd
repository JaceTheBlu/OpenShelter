class_name PauseMenu
extends CenterContainer
## Pause menu (docs/ROADMAP.md T1.26): resume, save, quit. The game does not advance while it
## is open (`Main.is_paused`); "back" (`ui_cancel`) closes it like "resume".

var _game: Main
var _screens: ScreenManager
var _buttons: Dictionary = {}


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 14)
	var title: Label = UiStyle.label("ui.pause.title", UiStyle.TITLE_SIZE)
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	column.add_child(title)
	for action: String in ["resume", "save", "quit"]:
		var button: Button = UiStyle.button("ui.pause." + action)
		button.custom_minimum_size = Vector2(280, 56)
		button.pressed.connect(press.bind(action))
		column.add_child(button)
		_buttons[action] = button
	panel.add_child(column)
	add_child(panel)


## Binds the menu to `game`; the menu is opened in `screens` by the caller.
func show_menu(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens


## Does what the button `action` (`resume`, `save`, `quit`) does.
func press(action: String) -> void:
	match action:
		"resume":
			_screens.close(self)
		"save":
			var saved: bool = _game.save_now()
			_game.feed().push(tr("ui.pause.saved" if saved else "ui.pause.save_failed"), not saved)
		"quit":
			_game.quit()
