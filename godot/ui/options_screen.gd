class_name OptionsScreen
extends PanelContainer
## Options screen (docs/ROADMAP.md T1.46): volumes, language, text size, vibration (mobile), energy
## saving, full screen (desktop). Every change goes to `Options` at once.

const WIDTH: float = 720.0
const SLIDER_SIZE: Vector2 = Vector2(280, 48)
const TEXT_SIZES: Array[String] = [
	"ui.options.text_normal", "ui.options.text_large", "ui.options.text_huge"
]
const LANGUAGE_NAMES: Dictionary = {"fr": "Français", "en": "English"}

var _screens: ScreenManager
var _rows: VBoxContainer = VBoxContainer.new()
## Per option key, its control.
var _controls: Dictionary = {}


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	offset_left = 160
	offset_top = 32
	offset_right = -160
	offset_bottom = -32
	var box: VBoxContainer = VBoxContainer.new()
	box.add_theme_constant_override("separation", 12)
	var header: HBoxContainer = HBoxContainer.new()
	var title: Label = UiStyle.label("ui.options.title", UiStyle.TITLE)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	var close: Button = UiStyle.button("ui.common.close")
	close.pressed.connect(_close)
	header.add_child(close)
	box.add_child(header)
	var scroll: ScrollContainer = TouchScroll.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_rows.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rows.add_theme_constant_override("separation", 10)
	scroll.add_child(_rows)
	box.add_child(scroll)
	add_child(box)
	_add_slider("music_volume")
	_add_slider("effects_volume")
	_add_language()
	_add_text_size()
	_add_switch("show_play_time")
	if OS.has_feature("mobile"):
		_add_switch("vibration")
	_add_switch("power_saving")
	_add_switch("reduced_motion")
	_add_switch("reduce_effects")
	if not OS.has_feature("mobile"):
		_add_switch("fullscreen")
	_add_notifications()
	_add_tutorial()


## Remembers `screens`, where the screen is opened by the caller.
func show_in(screens: ScreenManager) -> void:
	_screens = screens


## Control of the option `key`, `null` if it is not offered here (for the tests).
func control(key: String) -> Control:
	return _controls.get(key)


func _add_row(key: String, widget: Control) -> void:
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 16)
	var label: Label = UiStyle.label("ui.options." + key)
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	row.add_child(label)
	widget.custom_minimum_size = widget.custom_minimum_size.max(UiStyle.MIN_BUTTON)
	row.add_child(widget)
	_rows.add_child(row)
	_controls[key] = widget


func _add_slider(key: String) -> void:
	var slider: HSlider = HSlider.new()
	slider.custom_minimum_size = SLIDER_SIZE
	slider.max_value = 1.0
	slider.step = 0.05
	slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var current: float = Options.value(key)
	slider.value = current
	slider.value_changed.connect(func(volume: float) -> void: Options.set_value(key, volume))
	# A sample of the new volume once the grabber is released.
	slider.drag_ended.connect(func(_moved: bool) -> void: Audio.play("notify"))
	_add_row(key, slider)


func _add_language() -> void:
	var list: OptionButton = OptionButton.new()
	list.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	list.custom_minimum_size = SLIDER_SIZE
	for code: String in Options.LANGUAGES:
		var language_name: String = LANGUAGE_NAMES[code]
		list.add_item(language_name)
	list.selected = Options.LANGUAGES.find(Options.language())
	list.item_selected.connect(
		func(index: int) -> void: Options.set_value("language", Options.LANGUAGES[index])
	)
	_add_row("language", list)


func _add_text_size() -> void:
	var list: OptionButton = OptionButton.new()
	list.custom_minimum_size = SLIDER_SIZE
	for key: String in TEXT_SIZES:
		list.add_item(key)
	var current: int = Options.value("text_size")
	list.selected = current
	list.item_selected.connect(func(index: int) -> void: Options.set_value("text_size", index))
	_add_row("text_size", list)


func _add_switch(key: String) -> void:
	var switch: CheckButton = CheckButton.new()
	var current: bool = Options.value(key)
	switch.button_pressed = current
	switch.toggled.connect(func(on: bool) -> void: Options.set_value(key, on))
	_add_row(key, switch)


## Only where the system can notify (the Android plugin, T5.19).
func _add_notifications() -> void:
	if Notifications.plugin() == null:
		return
	_add_switch("notifications")
	for kind: String in Notifications.KINDS:
		_add_switch("notify_" + kind)


## Asks for the tutorial again: at once in a game, else at the next one.
func _add_tutorial() -> void:
	var button: Button = UiStyle.button("ui.options.tutorial_replay")
	button.pressed.connect(
		func() -> void:
			Options.set_value("tutorial_done", false)
			Options.set_value("tutorial_replay", true)
			_close()
	)
	_add_row("tutorial", button)


func _close() -> void:
	if _screens != null:
		_screens.close(self)
