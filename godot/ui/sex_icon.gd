class_name SexIcon
extends RefCounted
## The symbol of the sex of a resident (docs/ROADMAP.md R.14): a ring with a cross below for a
## woman, a ring with an arrow up to the right for a man, each in its own colour. Drawn in code,
## so that it does not depend on the glyphs of the font; the shape differs, not only the colour.

const SIZE: int = 22
const FEMALE: Color = Color(1.0, 0.56, 0.74)
const MALE: Color = Color(0.45, 0.75, 1.0)
## Width of the stroke, as a part of the size.
const STROKE: float = 0.13

static var _textures: Dictionary = {}


## Symbol of `sex` (`"female"` or `"male"`), `SIZE` pixels wide.
static func texture(sex: String) -> Texture2D:
	if not _textures.has(sex):
		_textures[sex] = _draw_symbol(sex)
	return _textures[sex]


## A control that shows the symbol of `sex`, named for the tests and the reader.
static func rect(sex: String) -> TextureRect:
	var result: TextureRect = TextureRect.new()
	result.texture = texture(sex)
	result.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
	result.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	result.mouse_filter = Control.MOUSE_FILTER_IGNORE
	result.set_meta("sex", sex)
	return result


## Translated word for `sex`.
static func word(sex: String) -> String:
	return TranslationServer.translate("ui.sex." + sex)


## Segments of the symbol, in parts of the size.
static func _segments(sex: String) -> Array[PackedVector2Array]:
	if sex == "female":
		return [
			PackedVector2Array([Vector2(0.5, 0.62), Vector2(0.5, 0.94)]),
			PackedVector2Array([Vector2(0.34, 0.79), Vector2(0.66, 0.79)]),
		]
	return [
		PackedVector2Array([Vector2(0.58, 0.42), Vector2(0.9, 0.1)]),
		PackedVector2Array([Vector2(0.64, 0.1), Vector2(0.9, 0.1)]),
		PackedVector2Array([Vector2(0.9, 0.1), Vector2(0.9, 0.36)]),
	]


static func _draw_symbol(sex: String) -> Texture2D:
	var image: Image = Image.create_empty(SIZE, SIZE, false, Image.FORMAT_RGBA8)
	var color: Color = FEMALE if sex == "female" else MALE
	var ring: Vector2 = Vector2(0.5, 0.34) if sex == "female" else Vector2(0.4, 0.6)
	var radius: float = 0.27
	var segments: Array[PackedVector2Array] = _segments(sex)
	for y: int in SIZE:
		for x: int in SIZE:
			var at: Vector2 = Vector2(x + 0.5, y + 0.5) / SIZE
			var distance: float = absf(at.distance_to(ring) - radius)
			for segment: PackedVector2Array in segments:
				var near: Vector2 = Geometry2D.get_closest_point_to_segment(
					at, segment[0], segment[1]
				)
				distance = minf(distance, at.distance_to(near))
			var alpha: float = clampf((STROKE / 2.0 - distance) * SIZE + 0.5, 0.0, 1.0)
			image.set_pixel(x, y, Color(color, alpha))
	return ImageTexture.create_from_image(image)
