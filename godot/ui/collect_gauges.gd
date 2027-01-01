class_name CollectGauges
extends GridContainer
## The two gauges of a room of two resources (R.21): for each one, its icon, the quantity of the
## next collection and how far the common cycle is. Hidden for a room of one resource.

const ICON_SIZE: Vector2 = Vector2(28, 28)
const GAUGE_HEIGHT: float = 12.0

var _bars: Array[ProgressBar] = []
var _shown: String = ""


## Builds the rows from `preview` (the `collect` of the detail of a room, or `null`).
func show_preview(content: Content, preview: Variant) -> void:
	# Side by side, so that the residents stay in sight with very large texts (R.28).
	columns = 2
	add_theme_constant_override("h_separation", 16)
	var outputs: Array = []
	if preview is Dictionary:
		var details: Dictionary = preview
		var extra: Array = details.get("extra", [])
		if not extra.is_empty():
			outputs = [details]
			outputs.append_array(extra)
	visible = not outputs.is_empty()
	var text: String = JSON.stringify(outputs)
	if text == _shown:
		return
	_shown = text
	for child: Node in get_children():
		remove_child(child)
		child.queue_free()
	_bars.clear()
	for output: Dictionary in outputs:
		add_child(_row(content, output))


## Fills every gauge up to `ratio` (0 to 1).
func set_ratio(ratio: float) -> void:
	for bar: ProgressBar in _bars:
		bar.value = ratio


## Gauges shown (for the tests).
func count() -> int:
	return _bars.size()


func _row(content: Content, output: Dictionary) -> HBoxContainer:
	var def: Dictionary = content.resource_def(str(output.get("resource", "")))
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var icon: TextureRect = TextureRect.new()
	icon.texture = content.icon(def)
	icon.custom_minimum_size = ICON_SIZE
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	row.add_child(icon)
	var amount: float = output.get("amount", 0.0)
	var made: String = NumberFormat.integer(floori(amount))
	var label: Label = UiStyle.label("")
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.text = "%s %s" % [made, content.display_name(def)]
	row.add_child(label)
	var bar: ProgressBar = ProgressBar.new()
	bar.show_percentage = false
	bar.max_value = 1.0
	bar.step = 0.0
	bar.custom_minimum_size.y = GAUGE_HEIGHT
	bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.add_child(bar)
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_bars.append(bar)
	return row
