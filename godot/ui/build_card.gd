class_name BuildCard
extends PanelContainer
## Card of the build carousel (docs/ROADMAP.md R.15): the room drawn as in the shelter, its name
## and its cost, or the population that unlocks it (the card is then greyed). It takes no input
## itself: the carousel finds the card under a tap.

const WIDTH: float = 176.0
## Thumbnail of a one-module room (192 × 128 sprites), three quarters of its size.
const THUMB: Vector2 = Vector2(144, 96)
const LOCKED_TINT: Color = Color(0.38, 0.4, 0.46)
const SELECTED_BACK: Color = Color(0.25, 0.3, 0.4)

## Identifier of the room type (`"elevator"` for the elevator).
var id: String = ""

var _thumb: Control
var _name: Label = _label("")
var _info: Label = _label(UiStyle.MUTED)
## The cost line: the picture of the currency beside the amount.
var _cost: HBoxContainer = HBoxContainer.new()
var _coin: TextureRect = ResourceIcon.rect(null, 20)
var _selected: bool = false
var _locked: bool = false


func _init(type_id: String, texture: Texture2D) -> void:
	id = type_id
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	custom_minimum_size.x = WIDTH
	var column: VBoxContainer = VBoxContainer.new()
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_theme_constant_override("separation", 2)
	_thumb = _elevator_thumb() if type_id == BuildScreen.ELEVATOR else _room_thumb(texture)
	_thumb.custom_minimum_size = THUMB
	_thumb.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_thumb.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_child(_thumb)
	column.add_child(_name)
	_cost.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_cost.alignment = BoxContainer.ALIGNMENT_CENTER
	_cost.add_child(_coin)
	_cost.add_child(_info)
	column.add_child(_cost)
	add_child(column)
	_restyle()


## Writes the name and the cost or unlocking; a locked card is greyed.
func show_entry(type_name: String, info: String, locked: bool, coin: Texture2D = null) -> void:
	_name.text = type_name
	_info.text = info
	# An amount is short: it does not wrap, and stands beside its coin.
	_coin.texture = coin
	_coin.visible = coin != null
	_info.autowrap_mode = (
		TextServer.AUTOWRAP_OFF if coin != null else TextServer.AUTOWRAP_WORD_SMART
	)
	_fit_width()
	_locked = locked
	_thumb.modulate = LOCKED_TINT if locked else Color.WHITE
	_name.modulate = Color(1, 1, 1, 0.6) if locked else Color.WHITE
	_restyle()


## A card is as wide as its longest word needs (large text sizes): no word is cut in two.
func _fit_width() -> void:
	var width: float = WIDTH - 12.0
	for label: Label in [_name, _info]:
		var font: Font = label.get_theme_font("font")
		var font_size: int = label.get_theme_font_size("font_size")
		for word: String in label.text.split(" ", false):
			var size_of_word: Vector2 = font.get_string_size(
				word, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size
			)
			width = maxf(width, ceilf(size_of_word.x))
	_name.custom_minimum_size.x = width
	_info.custom_minimum_size.x = 0.0 if _coin.visible else width
	custom_minimum_size.x = width + 12.0


## Frames the card of the selected entry.
func set_selected(selected: bool) -> void:
	if selected != _selected:
		_selected = selected
		_restyle()


## `true` if the card is greyed (for the tests).
func is_locked() -> bool:
	return _locked


## Name and cost or unlocking, one per line (for the tests).
func text() -> String:
	return "%s\n%s" % [_name.text, _info.text]


func _restyle() -> void:
	var back: Color = SELECTED_BACK if _selected else UiStyle.SURFACE
	var style: StyleBoxFlat = UiStyle.flat(back, 10)
	style.border_color = UiStyle.ACCENT if _selected else UiStyle.PANEL_BORDER
	style.set_border_width_all(3 if _selected else 1)
	style.set_content_margin_all(6)
	add_theme_stylebox_override("panel", style)


static func _label(variation: StringName) -> Label:
	var label: Label = UiStyle.label("", variation)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	label.custom_minimum_size.x = WIDTH - 12.0
	return label


static func _room_thumb(texture: Texture2D) -> TextureRect:
	var thumb: TextureRect = TextureRect.new()
	thumb.texture = texture
	thumb.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	thumb.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	return thumb


## The elevator has no sprite: it is drawn by its view of the shelter.
static func _elevator_thumb() -> Control:
	var thumb: Control = Control.new()
	var view: ElevatorView = ElevatorView.new()
	view.show_elevator({}, ShelterView.CELL)
	var factor: float = THUMB.y / ShelterView.CELL.y
	view.scale = Vector2.ONE * factor
	view.position = Vector2((THUMB.x - ShelterView.CELL.x * factor) / 2.0, 0)
	thumb.add_child(view)
	return thumb
