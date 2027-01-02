class_name EmptyState
extends VBoxContainer
## What a list shows when it holds nothing (docs/ROADMAP.md R.63): an empty shelf, drawn here,
## the reason in a sentence and, below it, what would fill it.

const ART: Vector2 = Vector2(120, 84)
const LINE: Color = UiStyle.PANEL_BORDER
## Space above the shelf.
const ABOVE: float = 24.0


## Shows `text` (already translated), and `hint` below it when there is one.
func _init(text: String, hint: String = "") -> void:
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 10)
	var shelf: Control = Control.new()
	shelf.custom_minimum_size = ART + Vector2(0, ABOVE)
	shelf.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	shelf.mouse_filter = Control.MOUSE_FILTER_IGNORE
	shelf.draw.connect(_draw_shelf.bind(shelf))
	add_child(shelf)
	if not text.is_empty():
		add_child(_line(text, &""))
	if not hint.is_empty():
		add_child(_line(hint, UiStyle.MUTED))


static func _line(text: String, variation: StringName) -> Label:
	var label: Label = ItemFormat.text_label(text, variation)
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	return label


## Two bare shelves, an open box on the lower one.
static func _draw_shelf(on: Control) -> void:
	var at: Vector2 = Vector2(0, ABOVE)
	for x: float in [8.0, ART.x - 12.0]:
		on.draw_rect(Rect2(at + Vector2(x, 0), Vector2(4, ART.y)), LINE)
	for y: float in [30.0, ART.y - 12.0]:
		on.draw_rect(Rect2(at + Vector2(0, y), Vector2(ART.x, 6)), LINE)
	var box: Rect2 = Rect2(at + Vector2(38, 46), Vector2(44, 26))
	on.draw_rect(box, UiStyle.SURFACE)
	on.draw_rect(box, LINE, false, 2.0)
	var flap: Color = UiStyle.TEXT_MUTED
	on.draw_line(box.position, box.position + Vector2(-10, -10), flap, 3.0, true)
	var corner: Vector2 = Vector2(box.end.x, box.position.y)
	on.draw_line(corner, corner + Vector2(10, -10), flap, 3.0, true)
