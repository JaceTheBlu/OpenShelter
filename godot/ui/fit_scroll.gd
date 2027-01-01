class_name FitScroll
extends TouchScroll
## The part of a dialog that scrolls when the screen is too low for it (R.08, large text sizes):
## as high as its content, as long as the panel around it stays inside the screen.

## Space left above and below the panel.
const SCREEN_MARGIN: float = 16.0
## Smallest height of the scrolled part.
const MIN_HEIGHT: float = 120.0

var _panel: Control
var _content: Control


## Scrolls `content`, inside `panel`.
func _init(panel: Control, content: Control) -> void:
	super()
	_panel = panel
	_content = content
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(content)


func _ready() -> void:
	_content.minimum_size_changed.connect(fit, CONNECT_DEFERRED)
	_panel.minimum_size_changed.connect(fit, CONNECT_DEFERRED)
	get_viewport().size_changed.connect(fit)
	fit.call_deferred()


## Takes the height of the content, or what the rest of the panel leaves of the screen.
func fit() -> void:
	var chrome: float = _panel.get_combined_minimum_size().y - get_combined_minimum_size().y
	var room: float = get_viewport_rect().size.y - chrome - SCREEN_MARGIN
	var wanted: float = _content.get_combined_minimum_size().y
	var height: float = maxf(minf(wanted, room), MIN_HEIGHT)
	if not is_equal_approx(custom_minimum_size.y, height):
		custom_minimum_size.y = height
