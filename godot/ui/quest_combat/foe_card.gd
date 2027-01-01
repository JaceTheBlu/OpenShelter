class_name FoeCard
extends CombatantCard
## An enemy of a fight: a tap aims the team at it.

## The enemy was tapped.
signal tapped

const WIDTH: float = 136.0
const PICTURE: Vector2 = Vector2(64, 64)
const TAP_DISTANCE: float = 16.0

var _pressed_at: Vector2 = Vector2.INF
var _name: Label


## Builds the card of the enemy type `def` of `game`.
func setup(game: Main, def: Dictionary) -> void:
	custom_minimum_size.x = WIDTH
	var picture: TextureRect = TextureRect.new()
	var pack: String = def.get("pack", "")
	var sprite: String = def.get("sprite", "")
	picture.texture = game.content.texture(pack, sprite)
	picture.custom_minimum_size = PICTURE
	picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	picture.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_name = ItemFormat.text_label(game.content.display_name(def))
	build(picture, _name)
	_ignore_mouse(self)
	mouse_filter = Control.MOUSE_FILTER_STOP
	gui_input.connect(_on_gui_input)


## The card is as wide as the longest word of the name, which is then never split (R.32).
func _ready() -> void:
	var font: Font = _name.get_theme_font("font")
	var font_size: int = _name.get_theme_font_size("font_size")
	for word: String in _name.text.split(" "):
		var size_of: Vector2 = font.get_string_size(word, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size)
		_name.custom_minimum_size.x = maxf(_name.custom_minimum_size.x, ceilf(size_of.x))


## A dead enemy fades and cannot be aimed at.
func set_dead(dead: bool) -> void:
	modulate.a = 0.35 if dead else 1.0


func _ignore_mouse(node: Node) -> void:
	for child: Node in node.get_children():
		if child is Control:
			var control: Control = child
			control.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_ignore_mouse(child)


## A tap is a press and a release at the same place (a touch screen sends them as a mouse).
func _on_gui_input(event: InputEvent) -> void:
	if not event is InputEventMouseButton:
		return
	var button: InputEventMouseButton = event
	if button.button_index != MOUSE_BUTTON_LEFT:
		return
	if button.pressed:
		_pressed_at = button.position
	elif button.position.distance_to(_pressed_at) <= TAP_DISTANCE:
		tapped.emit()
