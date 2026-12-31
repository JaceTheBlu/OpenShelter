class_name PlacementBar
extends PanelContainer
## Bar of the build mode while the valid places of a type are shown (docs/ROADMAP.md T1.33): what
## is placed, "Other room" (back to the build screen) and "Cancel". It is a screen of the
## `ScreenManager` (not modal: the shelter stays clickable), so "back" closes it too; `BuildMenu`
## ends the placement when it is closed.

## The player wants to choose another type.
signal other_pressed

var _screens: ScreenManager
var _hint: Label = UiStyle.label("")


func _init() -> void:
	add_theme_stylebox_override("panel", UiStyle.panel_style())
	set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM, Control.PRESET_MODE_MINSIZE, 16)
	grow_horizontal = Control.GROW_DIRECTION_BOTH
	grow_vertical = Control.GROW_DIRECTION_BEGIN
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 16)
	_hint.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_hint.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	row.add_child(_hint)
	var other: Button = UiStyle.button("ui.build.other")
	other.pressed.connect(_on_other_pressed)
	row.add_child(other)
	var cancel: Button = UiStyle.button("ui.common.cancel")
	cancel.pressed.connect(_close)
	row.add_child(cancel)
	add_child(row)


## Opens the bar in `screens` for the type named `type_name` (already translated).
func show_for(screens: ScreenManager, type_name: String) -> void:
	_screens = screens
	_hint.text = tr("ui.build.choose_place_of") % type_name
	screens.open(self, false)
	reset_size()
	set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM, Control.PRESET_MODE_MINSIZE, 16)


## Text of the bar (for the tests).
func hint_text() -> String:
	return _hint.text


func _on_other_pressed() -> void:
	other_pressed.emit.call_deferred()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
