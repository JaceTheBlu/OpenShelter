class_name UiStyle
extends RefCounted
## Palette, sizes and widget factories of the interface. The look itself is the single theme of
## `UiTheme` (docs/ROADMAP.md T1.41): the widgets only name a theme type variation (docs/QUALITY.md
## § 5: buttons of 48 px at least, contrast of 4.5:1 at least).

const PANEL_COLOR: Color = Color(0.082, 0.102, 0.137, 0.97)
const PANEL_BORDER: Color = Color(0.29, 0.35, 0.45)
const SURFACE: Color = Color(0.165, 0.204, 0.267)
const ACCENT: Color = Color(0.98, 0.75, 0.29)
const DARK_TEXT: Color = Color(0.11, 0.08, 0.02)
const TEXT: Color = Color(0.96, 0.97, 0.98)
const TEXT_MUTED: Color = Color(0.72, 0.77, 0.84)
const ALERT: Color = Color(1.0, 0.45, 0.4)
const GOOD: Color = Color(0.43, 0.87, 0.55)
const GAUGE_BACK: Color = Color(0.04, 0.05, 0.07, 0.9)
const MIN_BUTTON: Vector2 = Vector2(48, 48)
const MARGIN: int = 14

## Theme type variations (`UiTheme`).
const TITLE: StringName = &"TitleLabel"
const HERO: StringName = &"HeroLabel"
const MUTED: StringName = &"MutedLabel"
const PILL: StringName = &"PillLabel"
const PRIMARY: StringName = &"PrimaryButton"
const DANGER: StringName = &"DangerButton"


## A plain box of `color` with rounded corners.
static func flat(color: Color, radius: int = 4) -> StyleBoxFlat:
	var style: StyleBoxFlat = StyleBoxFlat.new()
	style.bg_color = color
	style.set_corner_radius_all(radius)
	return style


## A panel of the theme.
static func panel() -> PanelContainer:
	return PanelContainer.new()


## A button of at least 48 × 48 px showing the translation of `key`.
static func button(key: String, variation: StringName = &"") -> Button:
	var result: Button = Button.new()
	result.text = key
	result.theme_type_variation = variation
	result.custom_minimum_size = MIN_BUTTON
	return result


## A label of the theme; `text` is translated by Godot when it is a key.
static func label(text: String, variation: StringName = &"") -> Label:
	var result: Label = Label.new()
	result.text = text
	result.theme_type_variation = variation
	return result
