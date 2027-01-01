class_name ShelterNameDialog
extends CenterContainer
## Dialog that renames the shelter (docs/ROADMAP.md R.25): sends `rename_shelter`; a refused
## name (`invalid_shelter_name`) leaves it open. It sits in the upper half of the screen so that a
## virtual keyboard does not hide it.

var _game: Main
var _screens: ScreenManager
var _field: LineEdit = LineEdit.new()


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	anchor_bottom = 0.6
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	column.add_child(UiStyle.label("ui.shelter.rename", UiStyle.TITLE))
	_field.custom_minimum_size = Vector2(420, UiStyle.MIN_BUTTON.y)
	_field.text_submitted.connect(func(_text: String) -> void: submit())
	column.add_child(_field)
	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_END
	row.add_theme_constant_override("separation", 12)
	var cancel: Button = UiStyle.button("ui.common.cancel")
	cancel.pressed.connect(_close)
	row.add_child(cancel)
	var confirm: Button = UiStyle.button("ui.common.confirm", UiStyle.PRIMARY)
	confirm.pressed.connect(submit)
	row.add_child(confirm)
	column.add_child(row)
	panel.add_child(column)
	add_child(panel)


## Opens the dialog for the shelter of `game` in `screens`.
func show_for(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens
	var longest: int = game.content.rules.get("max_name_chars", 0)
	_field.max_length = longest
	_field.text = game.store.header.get("shelter_name", "")
	screens.open(self)


## Types `shelter_name` (for the tests).
func type_name(shelter_name: String) -> void:
	_field.text = shelter_name


## Sends the new name; closes the dialog if it is accepted.
func submit() -> void:
	if _game.send_command({"type": "rename_shelter", "name": _field.text}):
		_close()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
