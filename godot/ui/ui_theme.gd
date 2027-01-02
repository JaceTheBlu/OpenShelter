class_name UiTheme
extends RefCounted
## The single theme of the interface (docs/ROADMAP.md T1.41): font sizes, colours, rounded
## panels and buttons with shadows, touch targets of 48 px at least.
##
## `apply` merges it into the default theme of the engine, so that it reaches every control, also
## below a `CanvasLayer` or a `Node2D`, where a theme set on the window would not.

const FONT_SIZE: int = 19
const TITLE_SIZE: int = 26
const HERO_SIZE: int = 68
const RADIUS: int = 10


## Builds the theme, the font sizes being multiplied by `text_scale`.
static func build(text_scale: float = 1.0) -> Theme:
	var theme: Theme = Theme.new()
	theme.default_font_size = roundi(FONT_SIZE * text_scale)
	_panels(theme)
	_labels(theme, text_scale)
	_buttons(theme)
	_gauges(theme)
	_inputs(theme)
	_lists(theme)
	return theme


## Installs the theme with `text_scale` and refreshes the controls of `tree`.
static func apply(tree: SceneTree, text_scale: float = 1.0) -> void:
	var theme: Theme = ThemeDB.get_default_theme()
	theme.merge_with(build(text_scale))
	theme.default_font_size = roundi(FONT_SIZE * text_scale)
	tree.root.propagate_notification(Control.NOTIFICATION_THEME_CHANGED)


static func _box(
	color: Color, border: Color, margin_x: int = 16, margin_y: int = 10
) -> StyleBoxFlat:
	var style: StyleBoxFlat = UiStyle.flat(color, RADIUS)
	style.border_color = border
	style.set_border_width_all(2 if border.a > 0.0 else 0)
	style.content_margin_left = margin_x
	style.content_margin_right = margin_x
	style.content_margin_top = margin_y
	style.content_margin_bottom = margin_y
	style.anti_aliasing = true
	return style


static func _shadow(style: StyleBoxFlat, size: int) -> StyleBoxFlat:
	style.shadow_color = Color(0.0, 0.0, 0.0, 0.4)
	style.shadow_size = size
	style.shadow_offset = Vector2(0, size / 2.0)
	return style


static func _panels(theme: Theme) -> void:
	var panel: StyleBoxFlat = _box(
		UiStyle.PANEL_COLOR, UiStyle.PANEL_BORDER, UiStyle.MARGIN, UiStyle.MARGIN
	)
	theme.set_stylebox("panel", "PanelContainer", _shadow(panel, 8))
	theme.set_stylebox("panel", "Panel", panel)
	var popup: StyleBoxFlat = panel.duplicate()
	theme.set_stylebox("panel", "PopupMenu", _shadow(popup, 6))
	theme.set_stylebox("panel", "TooltipPanel", _box(UiStyle.PANEL_COLOR, UiStyle.PANEL_BORDER))
	theme.set_color("font_color", "TooltipLabel", UiStyle.TEXT)


static func _labels(theme: Theme, text_scale: float) -> void:
	theme.set_color("font_color", "Label", UiStyle.TEXT)
	for variation: StringName in [UiStyle.TITLE, UiStyle.HERO, UiStyle.MUTED, UiStyle.PILL]:
		theme.set_type_variation(variation, "Label")
	var bold: FontVariation = FontVariation.new()
	bold.base_font = ThemeDB.fallback_font
	bold.variation_embolden = 0.7
	theme.set_font("font", UiStyle.TITLE, bold)
	theme.set_font_size("font_size", UiStyle.TITLE, roundi(TITLE_SIZE * text_scale))
	theme.set_color("font_color", UiStyle.TITLE, UiStyle.ACCENT)
	theme.set_font("font", UiStyle.HERO, bold)
	theme.set_font_size("font_size", UiStyle.HERO, roundi(HERO_SIZE * text_scale))
	theme.set_color("font_color", UiStyle.HERO, UiStyle.ACCENT)
	theme.set_color("font_outline_color", UiStyle.HERO, UiStyle.DARK_TEXT)
	theme.set_constant("outline_size", UiStyle.HERO, 14)
	theme.set_color("font_color", UiStyle.MUTED, UiStyle.TEXT_MUTED)
	var pill: StyleBoxFlat = _box(UiStyle.PANEL_COLOR, UiStyle.PANEL_BORDER, 14, 8)
	theme.set_stylebox("normal", UiStyle.PILL, _shadow(pill, 4))


static func _button_type(
	theme: Theme, type: StringName, color: Color, border: Color, text: Color
) -> void:
	var states: Dictionary = {
		"normal": color,
		"hover": color.lightened(0.12),
		"pressed": color.darkened(0.25),
		"hover_pressed": color.darkened(0.18),
		"disabled": Color(color.darkened(0.45), 0.85),
	}
	for state: String in states:
		var fill: Color = states[state]
		var edge: Color = border if state != "disabled" else border.darkened(0.5)
		var style: StyleBoxFlat = _box(fill, edge)
		if state == "normal" or state == "hover":
			_shadow(style, 3)
		theme.set_stylebox(state, type, style)
	var focus: StyleBoxFlat = _box(Color(0, 0, 0, 0), UiStyle.ACCENT)
	focus.draw_center = false
	theme.set_stylebox("focus", type, focus)
	for item: String in [
		"font_color",
		"font_hover_color",
		"font_pressed_color",
		"font_focus_color",
		"font_hover_pressed_color"
	]:
		theme.set_color(item, type, text)
	theme.set_color("font_disabled_color", type, Color(0.62, 0.66, 0.72))
	theme.set_color("icon_disabled_color", type, Color(1.0, 1.0, 1.0, 0.4))


static func _buttons(theme: Theme) -> void:
	_button_type(theme, "Button", UiStyle.SURFACE, UiStyle.PANEL_BORDER, UiStyle.TEXT)
	theme.set_type_variation(UiStyle.PRIMARY, "Button")
	_button_type(theme, UiStyle.PRIMARY, UiStyle.ACCENT, Color(1.0, 0.88, 0.55), UiStyle.DARK_TEXT)
	theme.set_type_variation(UiStyle.DANGER, "Button")
	_button_type(
		theme, UiStyle.DANGER, Color(0.55, 0.17, 0.17), Color(0.9, 0.42, 0.38), UiStyle.TEXT
	)
	_button_type(theme, "OptionButton", UiStyle.SURFACE, UiStyle.PANEL_BORDER, UiStyle.TEXT)


static func _gauges(theme: Theme) -> void:
	theme.set_stylebox("background", "ProgressBar", UiStyle.flat(UiStyle.GAUGE_BACK, 6))
	theme.set_stylebox("fill", "ProgressBar", UiStyle.flat(UiStyle.GOOD, 6))


static func _inputs(theme: Theme) -> void:
	var field: StyleBoxFlat = _box(UiStyle.GAUGE_BACK, UiStyle.PANEL_BORDER, 12, 10)
	theme.set_stylebox("normal", "LineEdit", field)
	var active: StyleBoxFlat = _box(Color(0, 0, 0, 0), UiStyle.ACCENT, 12, 10)
	active.draw_center = false
	theme.set_stylebox("focus", "LineEdit", active)
	theme.set_color("font_color", "LineEdit", UiStyle.TEXT)
	var track: StyleBoxFlat = UiStyle.flat(UiStyle.GAUGE_BACK, 6)
	track.content_margin_top = 6
	track.content_margin_bottom = 6
	theme.set_stylebox("slider", "HSlider", track)
	theme.set_stylebox("grabber_area", "HSlider", UiStyle.flat(UiStyle.ACCENT, 6))
	theme.set_stylebox("grabber_area_highlight", "HSlider", UiStyle.flat(UiStyle.ACCENT, 6))
	theme.set_icon("grabber", "HSlider", _knob(UiStyle.TEXT))
	theme.set_icon("grabber_highlight", "HSlider", _knob(UiStyle.ACCENT))
	for type: String in ["CheckButton", "CheckBox"]:
		theme.set_color("font_color", type, UiStyle.TEXT)
		theme.set_color("font_pressed_color", type, UiStyle.TEXT)
		theme.set_color("font_hover_color", type, UiStyle.TEXT)
		theme.set_color("font_hover_pressed_color", type, UiStyle.TEXT)
	theme.set_constant("v_separation", "PopupMenu", 26)
	for state: String in ["checked", "checked_disabled"]:
		theme.set_icon(state, "CheckButton", _switch(true))
	for state: String in ["unchecked", "unchecked_disabled"]:
		theme.set_icon(state, "CheckButton", _switch(false))


## The pill of a switch, 64 × 32 px: the knob on the right over the accent colour when on.
static func _switch(on: bool) -> Texture2D:
	var image: Image = Image.create_empty(64, 32, false, Image.FORMAT_RGBA8)
	var back: Color = UiStyle.ACCENT if on else UiStyle.PANEL_BORDER
	var knob: Vector2 = Vector2(47.5 if on else 15.5, 15.5)
	for y: int in 32:
		for x: int in 64:
			var at: Vector2 = Vector2(x, y)
			var nearest: Vector2 = Vector2(clampf(x, 15.5, 47.5), 15.5)
			var color: Color = Color(back, clampf(16.0 - at.distance_to(nearest), 0.0, 1.0))
			var on_knob: float = clampf(12.5 - at.distance_to(knob), 0.0, 1.0)
			image.set_pixel(x, y, color.blend(Color(UiStyle.TEXT, on_knob)))
	return ImageTexture.create_from_image(image)


## A round slider grabber of 30 px.
static func _knob(color: Color) -> Texture2D:
	var image: Image = Image.create_empty(30, 30, false, Image.FORMAT_RGBA8)
	for y: int in 30:
		for x: int in 30:
			var distance: float = Vector2(x - 14.5, y - 14.5).length()
			image.set_pixel(x, y, Color(color, clampf(15.0 - distance, 0.0, 1.0)))
	return ImageTexture.create_from_image(image)


static func _lists(theme: Theme) -> void:
	var back: StyleBoxFlat = _box(Color(0.05, 0.065, 0.09, 0.9), UiStyle.PANEL_BORDER, 8, 8)
	theme.set_stylebox("panel", "Tree", back)
	var title: StyleBoxFlat = _box(UiStyle.SURFACE, UiStyle.PANEL_BORDER, 6, 10)
	for state: String in ["title_button_normal", "title_button_hover", "title_button_pressed"]:
		theme.set_stylebox(state, "Tree", title)
	theme.set_color("font_color", "Tree", UiStyle.TEXT)
	theme.set_color("title_button_color", "Tree", UiStyle.ACCENT)
	for type: String in ["VScrollBar", "HScrollBar"]:
		var lane: StyleBoxFlat = UiStyle.flat(UiStyle.GAUGE_BACK, 5)
		lane.set_content_margin_all(5)
		theme.set_stylebox("scroll", type, lane)
		theme.set_stylebox("grabber", type, UiStyle.flat(UiStyle.PANEL_BORDER, 5))
		theme.set_stylebox("grabber_highlight", type, UiStyle.flat(UiStyle.TEXT_MUTED, 5))
		theme.set_stylebox("grabber_pressed", type, UiStyle.flat(UiStyle.ACCENT, 5))
