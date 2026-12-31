class_name RenameDialog
extends CenterContainer
## Dialog that renames a resident (docs/ROADMAP.md T2.15): sends `rename_resident`; a refused
## name (`invalid_name`) leaves it open. It sits in the upper half of the screen so that a virtual
## keyboard does not hide it.

var _game: Main
var _screens: ScreenManager
var _resident: int = -1
var _first: LineEdit = LineEdit.new()
var _last: LineEdit = LineEdit.new()


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	anchor_bottom = 0.6
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	column.add_child(UiStyle.label("ui.rename.title", UiStyle.TITLE))
	_add_field(column, "ui.rename.first", _first)
	_add_field(column, "ui.rename.last", _last)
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


## Opens the dialog for resident `id` of `game` in `screens`.
func show_for(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_screens = screens
	_resident = id
	var resident: Dictionary = game.store.residents.get(id, {})
	var longest: int = game.content.rules.get("max_name_chars", 0)
	_first.max_length = longest
	_last.max_length = longest
	_first.text = resident.get("first_name", "")
	_last.text = resident.get("last_name", "")
	screens.open(self)


## Types `first_name` and `last_name` (for the tests).
func type_names(first_name: String, last_name: String) -> void:
	_first.text = first_name
	_last.text = last_name


## Sends the new name; closes the dialog if it is accepted.
func submit() -> void:
	var command: Dictionary = {
		"type": "rename_resident",
		"resident": _resident,
		"first_name": _first.text,
		"last_name": _last.text
	}
	if _game.send_command(command):
		_close()


func _add_field(column: VBoxContainer, key: String, field: LineEdit) -> void:
	column.add_child(UiStyle.label(key, UiStyle.MUTED))
	field.custom_minimum_size = Vector2(420, UiStyle.MIN_BUTTON.y)
	field.text_submitted.connect(func(_text: String) -> void: submit())
	column.add_child(field)


func _close() -> void:
	if _screens != null:
		_screens.close(self)
