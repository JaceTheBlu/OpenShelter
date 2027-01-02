class_name CrateReveal
extends CenterContainer
## The cards of an opened crate, shown one after the other (docs/ROADMAP.md T5.17). The results
## are those of the `crate_opened` event of the core: the display only chooses when to show them.

const CARD_SIZE: Vector2 = Vector2(180, 120)
const COLUMNS: int = 4
## Scale of a card when it appears, and duration of its growth in seconds.
const FLIP_FROM: float = 0.2
const FLIP: float = 0.22

var _content: Content
var _screens: ScreenManager
var _cards: Array = []
var _revealed: int = 0
var _title: Label = ItemFormat.text_label("", UiStyle.TITLE)
var _count: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _grid: GridContainer = GridContainer.new()
var _next: Button = UiStyle.button("ui.crates.next", UiStyle.PRIMARY)
var _all: Button = UiStyle.button("ui.crates.all")
var _done: Button = UiStyle.button("ui.common.close", UiStyle.PRIMARY)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	column.add_child(_title)
	column.add_child(_count)
	_grid.columns = COLUMNS
	_grid.add_theme_constant_override("h_separation", 10)
	_grid.add_theme_constant_override("v_separation", 10)
	column.add_child(_grid)
	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_END
	row.add_theme_constant_override("separation", 12)
	_all.pressed.connect(reveal_all)
	_next.pressed.connect(reveal_next)
	_done.pressed.connect(_close)
	for button: Button in [_all, _next, _done]:
		button.custom_minimum_size = Vector2(140, 56)
		row.add_child(button)
	column.add_child(row)
	panel.add_child(column)
	add_child(panel)


## Opens the reveal of `cards` (`[[result, …], …]`) of the crate type `supply`, first card shown.
func show_cards(content: Content, screens: ScreenManager, supply: String, cards: Array) -> void:
	_content = content
	_screens = screens
	_cards = cards
	_title.text = content.display_name(content.def_of("crates", supply))
	for index: int in cards.size():
		_grid.add_child(_card_back())
	screens.open(self)
	reveal_next()


## Turns the next card over.
func reveal_next() -> void:
	if _revealed >= _cards.size():
		return
	var card: PanelContainer = _grid.get_child(_revealed)
	var lines: PackedStringArray = []
	var results: Array = _cards[_revealed]
	for loot: Dictionary in results:
		lines.append(LootFormat.line(_content, loot))
	var label: Label = card.get_child(0)
	label.text = "\n".join(lines)
	label.theme_type_variation = &""
	_add_icon(card, results)
	_revealed += 1
	_update()
	_flip(card)


## Turns every card over.
func reveal_all() -> void:
	while _revealed < _cards.size():
		reveal_next()


## Number of cards turned over (for the tests).
func revealed_count() -> int:
	return _revealed


## Texts of the cards, `"?"` for a hidden one (for the tests).
func card_texts() -> Array:
	return _grid.get_children().map(
		func(card: Node) -> String: return (card.get_child(0) as Label).text
	)


## The picture of the first resource of a card, at its top.
func _add_icon(card: PanelContainer, results: Array) -> void:
	for loot: Dictionary in results:
		if loot.get("type", "") == "resource":
			var id: String = loot.get("resource", "")
			var picture: TextureRect = ResourceIcon.rect(ResourceIcon.of(_content, id), 36)
			picture.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
			picture.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
			card.add_child(picture)
			return


func _card_back() -> PanelContainer:
	var card: PanelContainer = PanelContainer.new()
	card.add_theme_stylebox_override("panel", UiStyle.flat(UiStyle.SURFACE, 10))
	card.custom_minimum_size = CARD_SIZE
	var label: Label = ItemFormat.text_label("?", UiStyle.TITLE)
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	card.add_child(label)
	return card


func _update() -> void:
	var left: bool = _revealed < _cards.size()
	_count.text = tr("ui.crates.card") % [_revealed, _cards.size()]
	_next.visible = left
	_all.visible = left
	_done.visible = not left


## The card opens from its middle.
func _flip(card: Control) -> void:
	if Motion.reduced:
		return
	card.pivot_offset = CARD_SIZE / 2.0
	card.scale = Vector2(FLIP_FROM, 1.0)
	var tween: Tween = card.create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	tween.tween_property(card, "scale", Vector2.ONE, FLIP)


func _close() -> void:
	if _screens != null:
		_screens.close(self)
