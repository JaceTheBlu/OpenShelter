class_name CareStepper
extends HBoxContainer
## A number of medkits or anti-rads to carry, chosen with − and + between 0 and `maximum`.

## The number changed.
signal changed(value: int)

var value: int = 0
var maximum: int = 0

var _name: Label = ItemFormat.text_label("")
var _count: Label = ItemFormat.text_label("")
var _less: Button = UiStyle.button("")
var _more: Button = UiStyle.button("")


func _init() -> void:
	add_theme_constant_override("separation", 12)
	add_child(_name)
	_less.text = "−"
	_more.text = "+"
	for button: Button in [_less, _more]:
		button.custom_minimum_size = Vector2(56, 48)
		button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_count.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_count.custom_minimum_size.x = 48
	_count.autowrap_mode = TextServer.AUTOWRAP_OFF
	_count.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(_less)
	add_child(_count)
	add_child(_more)
	_less.pressed.connect(step.bind(-1))
	_more.pressed.connect(step.bind(1))


## Shows `title` (already translated) and allows `limit` at most.
func setup(title: String, limit: int) -> void:
	_name.text = title
	maximum = maxi(limit, 0)
	value = mini(value, maximum)
	_show()


## Adds `delta` to the number, within the bounds.
func step(delta: int) -> void:
	var next: int = clampi(value + delta, 0, maximum)
	if next == value:
		return
	value = next
	_show()
	changed.emit(value)


func _show() -> void:
	_count.text = str(value)
	_less.disabled = value <= 0
	_more.disabled = value >= maximum
