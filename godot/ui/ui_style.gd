class_name UiStyle
extends RefCounted
## Shared look of the interface: panel style, sizes and colours (docs/QUALITY.md § 5: buttons
## of 44 px at least, contrast of 4.5:1 at least: white text on dark panels).

const PANEL_COLOR: Color = Color(0.08, 0.1, 0.13, 0.92)
const PANEL_BORDER: Color = Color(0.35, 0.4, 0.46)
const TEXT: Color = Color(1.0, 1.0, 1.0)
const TEXT_MUTED: Color = Color(0.78, 0.82, 0.86)
const ALERT: Color = Color(1.0, 0.42, 0.38)
const GOOD: Color = Color(0.45, 0.88, 0.52)
const GAUGE_BACK: Color = Color(0.25, 0.28, 0.32)
const MIN_BUTTON: Vector2 = Vector2(44, 44)
const FONT_SIZE: int = 20
const TITLE_SIZE: int = 26
const MARGIN: int = 12


## Flat dark style of the panels.
static func panel_style() -> StyleBoxFlat:
	var style: StyleBoxFlat = StyleBoxFlat.new()
	style.bg_color = PANEL_COLOR
	style.border_color = PANEL_BORDER
	style.set_border_width_all(2)
	style.set_corner_radius_all(8)
	style.set_content_margin_all(MARGIN)
	return style


## A plain box of `color` (gauges).
static func flat(color: Color) -> StyleBoxFlat:
	var style: StyleBoxFlat = StyleBoxFlat.new()
	style.bg_color = color
	style.set_corner_radius_all(3)
	return style


## A panel with the shared style.
static func panel() -> PanelContainer:
	var container: PanelContainer = PanelContainer.new()
	container.add_theme_stylebox_override("panel", panel_style())
	return container


## A button of at least 44 × 44 px showing the translation of `key`.
static func button(key: String) -> Button:
	var result: Button = Button.new()
	result.text = key
	result.custom_minimum_size = MIN_BUTTON
	result.add_theme_font_size_override("font_size", FONT_SIZE)
	return result


## A label of the shared size; `text` is translated by Godot when it is a key.
static func label(text: String, size: int = FONT_SIZE) -> Label:
	var result: Label = Label.new()
	result.text = text
	result.add_theme_font_size_override("font_size", size)
	result.add_theme_color_override("font_color", TEXT)
	return result
