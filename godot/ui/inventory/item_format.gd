class_name ItemFormat
extends RefCounted
## Texts and widgets shared by the views of the items (docs/ROADMAP.md T3.11): names in the
## colour of their rarity, effect of an item, comparison of aptitudes. Every value comes from the
## definitions, the snapshots and the queries of the core.

const ICON_SIZE: Vector2 = Vector2(48, 48)
## Width that a wrapped label of a card starts with: without one, its text is first wrapped
## letter by letter when the card enters the tree, which costs (R.07).
const WRAP_WIDTH: float = 240.0
## Widest column a card of `flow_card` asks for its texts before they wrap.
const WIDE_WIDTH: float = 520.0


## Effect of the item type `def`: its damage, its aptitude bonuses, or the bonus of an animal
## (`bonus`: the value of the item; `null`: the range of the type).
static func effect(content: Content, def: Dictionary, bonus: Variant = null) -> String:
	if def.get("kind", "") == "pet":
		return PetFormat.effect(def, bonus)
	var damage: Variant = def.get("damage")
	if damage is Array:
		var bounds: Array = damage
		return TranslationServer.translate("ui.item.damage") % [bounds[0], bounds[1]]
	var aptitudes: Variant = def.get("aptitude_bonus")
	if not aptitudes is Dictionary:
		return TranslationServer.translate("ui.item.junk")
	var values: Dictionary = aptitudes
	var ids: Array = values.keys()
	ids.sort()
	var parts: PackedStringArray = []
	for id: String in ids:
		var name: String = content.display_name(content.aptitude_def(id))
		parts.append("%s +%d" % [name, values[id]])
	return ", ".join(parts)


## Name of the rarity of the item or theme type `def`.
static func rarity_name(content: Content, def: Dictionary) -> String:
	var rarity: String = def.get("rarity", "")
	return content.display_name(content.rarity_def(rarity))


## The aptitudes that `after` changes from `before`: `"Vigor 2 → 5"`, one per part.
static func comparison(content: Content, before: Dictionary, after: Dictionary) -> String:
	var parts: PackedStringArray = []
	for def: Dictionary in content.aptitude_defs():
		var id: String = def.get("id", "")
		var old: int = before.get(id, 0)
		var new: int = after.get(id, old)
		if new != old:
			parts.append("%s %d → %d" % [content.display_name(def), old, new])
	return ", ".join(parts)


## `true` if `craft` (the `craft` of a room of the snapshot) waits to be collected.
static func is_craft_ready(craft: Variant) -> bool:
	if not craft is Dictionary:
		return false
	var made: Dictionary = craft
	return made.get("ready", false)


## Full name of the resident `id`, alive or fallen.
static func resident_name(store: SnapshotStore, id: int) -> String:
	var resident: Dictionary = store.residents.get(id, store.fallen.get(id, {}))
	return "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]


## A label showing `text` as it is (already translated), wrapped.
static func text_label(text: String, variation: StringName = &"") -> Label:
	var label: Label = UiStyle.label(text, variation)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return label


## The name of `def` in the colour of its rarity, followed by the rarity.
static func name_label(content: Content, def: Dictionary) -> Label:
	var rarity: String = def.get("rarity", "")
	var label: Label = text_label(
		"%s · %s" % [content.display_name(def), rarity_name(content, def)]
	)
	label.add_theme_color_override("font_color", content.rarity_color(rarity))
	return label


## The icon of `def` (an empty box without one).
static func icon_rect(content: Content, def: Dictionary) -> TextureRect:
	var icon: TextureRect = TextureRect.new()
	icon.texture = content.icon(def)
	icon.custom_minimum_size = ICON_SIZE
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	icon.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	return icon


## A card of a list: `icon`, the lines of `lines` and the `buttons`.
static func card(icon: Control, lines: Array, buttons: Array) -> PanelContainer:
	var frame: PanelContainer = PanelContainer.new()
	frame.add_theme_stylebox_override("panel", _card_style())
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	if icon != null:
		row.add_child(icon)
	var column: VBoxContainer = VBoxContainer.new()
	column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	column.add_theme_constant_override("separation", 2)
	for line: Control in lines:
		line.custom_minimum_size.x = maxf(line.custom_minimum_size.x, WRAP_WIDTH)
		column.add_child(line)
	row.add_child(column)
	for button: Button in buttons:
		button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		row.add_child(button)
	frame.add_child(row)
	return frame


## Like `card`, for a card with several actions (R.28): its texts keep their own width, and the
## buttons go on a line of their own when they do not fit beside them, as with very large texts.
static func flow_card(icon: Control, lines: Array, buttons: Array) -> PanelContainer:
	var frame: PanelContainer = card(icon, lines, [])
	var body: HBoxContainer = frame.get_child(0)
	frame.remove_child(body)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var flow: HFlowContainer = HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 12)
	flow.add_theme_constant_override("v_separation", 8)
	flow.add_child(body)
	var actions: HBoxContainer = HBoxContainer.new()
	actions.add_theme_constant_override("separation", 12)
	actions.alignment = BoxContainer.ALIGNMENT_END
	actions.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for button: Button in buttons:
		button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		actions.add_child(button)
	flow.add_child(actions)
	frame.add_child(flow)
	var first: Control = lines[0]
	var column: Control = first.get_parent()
	column.ready.connect(_keep_text_width.bind(column))
	return frame


## Asks for the width of the longest text of `column`, once its theme is known.
static func _keep_text_width(column: Control) -> void:
	var widest: float = WRAP_WIDTH
	for label: Label in column.get_children():
		var font: Font = label.get_theme_font("font")
		var size: int = label.get_theme_font_size("font_size")
		var text: String = label.atr(label.text)
		var length: float = font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
		widest = maxf(widest, ceilf(length) + 2.0)
	column.custom_minimum_size.x = minf(widest, WIDE_WIDTH)


## Removes and frees the children of `node`.
static func clear(node: Node) -> void:
	for child: Node in node.get_children():
		node.remove_child(child)
		child.queue_free()


static func _card_style() -> StyleBoxFlat:
	var style: StyleBoxFlat = UiStyle.flat(UiStyle.SURFACE, 8)
	style.set_content_margin_all(8)
	return style
