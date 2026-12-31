class_name ConfirmDialog
extends CenterContainer
## Dialog that asks the player to confirm an action (destroying a room…): `confirmed` is emitted
## by the confirm button; both buttons close the dialog through the `ScreenManager`.

## The player confirmed.
signal confirmed

var _screens: ScreenManager
var _message: Label = UiStyle.label("")
var _confirm: Button = UiStyle.button("ui.common.confirm", UiStyle.PRIMARY)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 16)
	_message.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_message.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_message.custom_minimum_size.x = 420
	column.add_child(_message)
	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_END
	row.add_theme_constant_override("separation", 12)
	var cancel: Button = UiStyle.button("ui.common.cancel")
	cancel.pressed.connect(_close)
	row.add_child(cancel)
	_confirm.pressed.connect(_on_confirm_pressed)
	row.add_child(_confirm)
	column.add_child(row)
	panel.add_child(column)
	add_child(panel)


## Opens the dialog with `message` (already translated) in `screens`.
func ask(screens: ScreenManager, message: String) -> void:
	_screens = screens
	_message.text = message
	screens.open(self)


## Presses the confirm button (for the tests).
func press_confirm() -> void:
	_confirm.pressed.emit()


func _on_confirm_pressed() -> void:
	confirmed.emit()
	_close()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
