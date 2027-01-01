class_name PauseMenu
extends CenterContainer
## Pause menu (docs/ROADMAP.md T1.26, T1.45, T1.46): resume, save, options, back to the title
## screen, and quit on desktop. The game does not advance while it is open (`Main.is_paused`);
## "back" (`ui_cancel`) closes it like "resume".

## The player wants to go back to the title screen.
signal title_requested
## The player wants the options.
signal options_requested

const BUTTON_SIZE: Vector2 = Vector2(300, 52)

var _game: Main
var _screens: ScreenManager
var _buttons: Dictionary = {}
var _shelter_name: Label = UiStyle.label("", UiStyle.MUTED)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	var title: Label = UiStyle.label("ui.pause.title", UiStyle.TITLE)
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	column.add_child(title)
	_shelter_name.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_shelter_name.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_shelter_name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(_shelter_name)
	var actions: Array[String] = ["resume", "save", "rename", "options", "title"]
	if not OS.has_feature("mobile"):
		actions.append("quit")
	for action: String in actions:
		var variation: StringName = UiStyle.PRIMARY if action == "resume" else &""
		var button: Button = UiStyle.button(
			"ui.pause.title_screen" if action == "title" else "ui.pause." + action, variation
		)
		button.custom_minimum_size = BUTTON_SIZE
		button.pressed.connect(press.bind(action))
		column.add_child(button)
		_buttons[action] = button
	panel.add_child(column)
	add_child(panel)


## Binds the menu to `game`; the menu is opened in `screens` by the caller.
func show_menu(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens
	_show_name()
	GameEvents.changes_received.connect(func(_changes: Dictionary) -> void: _show_name())


## The name of the shelter, as the menu shows it (for the tests).
func shown_name() -> String:
	return _shelter_name.text


func _show_name() -> void:
	var shelter_name: String = _game.store.header.get("shelter_name", "")
	_shelter_name.text = shelter_name if not shelter_name.is_empty() else tr("ui.shelter.unnamed")


## Does what the button `action` (`resume`, `save`, `rename`, `options`, `title`, `quit`) does.
func press(action: String) -> void:
	match action:
		"resume":
			_screens.close(self)
		"save":
			var saved: bool = _game.save_now()
			_game.feed().push(tr("ui.pause.saved" if saved else "ui.pause.save_failed"), not saved)
		"rename":
			ShelterNameDialog.new().show_for(_game, _screens)
		"options":
			options_requested.emit()
		"title":
			title_requested.emit()
		"quit":
			_game.quit()
