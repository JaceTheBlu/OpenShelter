class_name ResourceIcon
extends RefCounted
## The icon of a resource beside its amounts (docs/ROADMAP.md R.63): on the buttons that carry a
## price and at the head of lines. Which resource and which picture come from the packs.

const SIZE: int = 24


## Icon of the resource `id` of `content`; `null` without one.
static func of(content: Content, id: String) -> Texture2D:
	return content.icon(content.resource_def(id))


## Icon of the currency of the rules; `null` without one.
static func currency(content: Content) -> Texture2D:
	var id: String = content.rules.get("currency", "")
	return of(content, id)


## Icon of the resource that ends a wait at once; `null` without one.
static func accelerator(content: Content) -> Texture2D:
	var rules: Variant = content.rules.get("accelerator")
	if not rules is Dictionary:
		return null
	var found: Dictionary = rules
	return of(content, str(found.get("resource", "")))


## Shows `icon` before the text of `button`, at the size of a line.
static func on_button(button: Button, icon: Texture2D) -> void:
	button.icon = icon
	button.add_theme_constant_override("icon_max_width", SIZE)


## A picture of `icon` for a row, `side` pixels square.
static func rect(icon: Texture2D, side: int = SIZE) -> TextureRect:
	var picture: TextureRect = TextureRect.new()
	picture.texture = icon
	picture.custom_minimum_size = Vector2(side, side)
	picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	picture.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return picture
