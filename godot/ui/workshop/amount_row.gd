class_name AmountRow
extends HFlowContainer
## A row of amounts of a recipe, "owned / needed" (docs/ROADMAP.md T1.53): green when there is
## enough, red else. The amounts are updated in place, so the card stays.

## Per identifier, its label and what is needed.
var _labels: Dictionary = {}
var _needed: Dictionary = {}
var _names: Dictionary = {}


func _init(caption: String) -> void:
	add_theme_constant_override("h_separation", 16)
	add_child(_label(caption, UiStyle.MUTED))


## Adds the amount `id`, named `name`, of which `needed` units are asked.
func add_amount(id: String, name: String, needed: int) -> void:
	var label: Label = _label("")
	_labels[id] = label
	_needed[id] = needed
	_names[id] = name
	add_child(label)


## Identifiers of the amounts of the row.
func ids() -> Array:
	return _labels.keys()


## Shows that `owned` units of `id` are there.
func show_owned(id: String, owned: int) -> void:
	var label: Label = _labels[id]
	var needed: int = _needed[id]
	var have: String = NumberFormat.integer(owned)
	label.text = tr("ui.workshop.amount") % [_names[id], have, NumberFormat.integer(needed)]
	label.add_theme_color_override("font_color", UiStyle.GOOD if owned >= needed else UiStyle.ALERT)


static func _label(text: String, variation: StringName = &"") -> Label:
	var label: Label = UiStyle.label(text, variation)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	return label
