class_name TitleScreen
extends Control
## Title screen (docs/ROADMAP.md T1.45, R.60): Continue (if there is a save), New game,
## Options, Credits, and Quit on desktop, beside the stencil wordmark, over the living picture
## of `TitleBackdrop`, with the version in a corner.
## It emits what was chosen; `Main` does it. "Back" does not close it.

signal continue_chosen
signal new_chosen
signal options_chosen
signal credits_chosen
signal quit_chosen

const BUTTON_SIZE: Vector2 = Vector2(300, 54)
## Distance of the menu from the left edge.
const MENU_LEFT: int = 48
const WORDMARK: Texture2D = preload("res://icons/wordmark.png")
## Colour of the boot splash, from which the title and a new game come out.
const CURTAIN: Color = Color(0.055, 0.067, 0.118)
const CURTAIN_TIME: float = 0.6

var _buttons: Dictionary = {}
var _backdrop: TitleBackdrop = TitleBackdrop.new()
var _column: VBoxContainer = VBoxContainer.new()
var _message: Label = UiStyle.label("", UiStyle.MUTED)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	set_meta(ScreenManager.STICKY, true)
	add_child(_backdrop)
	add_child(_shade())
	var margin: MarginContainer = MarginContainer.new()
	margin.set_anchors_preset(Control.PRESET_FULL_RECT)
	margin.add_theme_constant_override("margin_left", MENU_LEFT)
	margin.add_theme_constant_override("margin_top", 28)
	margin.add_theme_constant_override("margin_bottom", 12)
	_column.add_theme_constant_override("separation", 10)
	var title: TextureRect = TextureRect.new()
	title.texture = WORDMARK
	title.stretch_mode = TextureRect.STRETCH_KEEP
	title.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_column.add_child(title)
	var tagline: Label = UiStyle.label("ui.title.tagline")
	for label: Label in [tagline, _message]:
		label.add_theme_color_override("font_outline_color", UiStyle.DARK_TEXT)
		label.add_theme_constant_override("outline_size", 6)
		_column.add_child(label)
	_message.add_theme_color_override("font_color", UiStyle.ALERT)
	margin.add_child(_column)
	add_child(margin)
	var version: Label = UiStyle.label(version_text(), UiStyle.MUTED)
	version.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	version.set_anchors_and_offsets_preset(
		Control.PRESET_BOTTOM_LEFT, Control.PRESET_MODE_MINSIZE, 12
	)
	version.grow_vertical = Control.GROW_DIRECTION_BEGIN
	add_child(version)


## The version of the game, as shown in the corner.
static func version_text() -> String:
	var version: String = ProjectSettings.get_setting("application/config/version", "")
	return "v" + version


## Fades out of the colour of the boot splash, over what `parent` shows (not when calm).
static func reveal(parent: Node) -> void:
	if Motion.calm():
		return
	var curtain: ColorRect = ColorRect.new()
	curtain.color = CURTAIN
	curtain.set_anchors_preset(Control.PRESET_FULL_RECT)
	curtain.mouse_filter = Control.MOUSE_FILTER_IGNORE
	parent.add_child(curtain)
	var tween: Tween = curtain.create_tween()
	tween.tween_property(curtain, "modulate:a", 0.0, CURTAIN_TIME).set_ease(Tween.EASE_IN)
	tween.tween_callback(curtain.queue_free)


## Darkens the left of the picture, behind the menu.
static func _shade() -> TextureRect:
	var gradient: Gradient = Gradient.new()
	gradient.set_color(0, Color(CURTAIN, 0.78))
	gradient.set_color(1, Color(CURTAIN, 0.0))
	var texture: GradientTexture2D = GradientTexture2D.new()
	texture.gradient = gradient
	var shade: TextureRect = TextureRect.new()
	shade.texture = texture
	shade.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	shade.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	shade.offset_right = 520
	shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return shade


## Shows the menu for the loaded `content`; `has_save` offers to continue, `error` (translated)
## says why the last attempt to do so failed.
func show_menu(content: Content, has_save: bool, error: String = "") -> void:
	_backdrop.show_rooms(content)
	_message.text = error
	_message.visible = not error.is_empty()
	if has_save:
		_add_button("continue", continue_chosen, UiStyle.PRIMARY)
	_add_button("new", new_chosen, &"" if has_save else UiStyle.PRIMARY)
	_add_button("options", options_chosen)
	_add_button("credits", credits_chosen)
	if not OS.has_feature("mobile"):
		_add_button("quit", quit_chosen)


## Actions offered, from top to bottom (for the tests).
func actions() -> Array:
	return _buttons.keys()


## Presses the button of `action` (`continue`, `new`, `options`, `credits`, `quit`).
func press(action: String) -> void:
	var button: Button = _buttons.get(action)
	if button != null:
		button.pressed.emit()


func _add_button(action: String, chosen: Signal, variation: StringName = &"") -> void:
	var button: Button = UiStyle.button("ui.title." + action, variation)
	button.custom_minimum_size = BUTTON_SIZE
	button.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	button.pressed.connect(chosen.emit)
	_column.add_child(button)
	_buttons[action] = button
