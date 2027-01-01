class_name ReadyMarkers
extends Panel
## The marker of a ready production or craft over a room: a round badge with the icon of what
## waits. A room of two resources (R.21) gets a second badge beside the first.

const SIZE: float = 34.0
const GAP: float = 4.0
const MARGIN: float = 5.0

var _style: StyleBoxFlat = StyleBoxFlat.new()
var _icon: TextureRect = _icon_rect()
var _second: Panel = Panel.new()
var _second_icon: TextureRect = _icon_rect()


func _init(color: Color, border: Color) -> void:
	_style.bg_color = color
	_style.set_corner_radius_all(int(SIZE / 2.0))
	_style.set_border_width_all(2)
	_style.border_color = border
	for badge: Panel in [self, _second]:
		badge.add_theme_stylebox_override("panel", _style)
		badge.size = Vector2(SIZE, SIZE)
		badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_icon)
	_second.position = Vector2(SIZE + GAP, 0)
	_second.add_child(_second_icon)
	_second.visible = false
	add_child(_second)
	pivot_offset = size / 2.0


## Shows `icons` (one or two textures, `null` for a plain badge), centred on `center`.
func show_icons(icons: Array[Texture2D], center: Vector2) -> void:
	_icon.texture = icons[0] if not icons.is_empty() else null
	_second.visible = icons.size() > 1
	_second_icon.texture = icons[1] if icons.size() > 1 else null
	var width: float = SIZE * 2.0 + GAP if _second.visible else SIZE
	position = center - Vector2(width, SIZE) / 2.0
	pivot_offset = Vector2(width, SIZE) / 2.0


## Badges shown (for the tests).
func count() -> int:
	return 2 if _second.visible else 1


static func _icon_rect() -> TextureRect:
	var icon: TextureRect = TextureRect.new()
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	icon.position = Vector2(MARGIN, MARGIN)
	icon.size = Vector2(SIZE - 2.0 * MARGIN, SIZE - 2.0 * MARGIN)
	icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return icon
