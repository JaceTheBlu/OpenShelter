class_name BuildScreen
extends Control
## Build screen (docs/ROADMAP.md R.15), opened by the "Build" button: a carousel at the bottom of
## the screen with a card per room type and the elevator, the unlocked ones first, then the locked
## ones; above it, what the selected type does, its cost and "Build", which emits `chosen`
## (`BuildMenu` then shows its valid places). The shelter stays visible above.
##
## Cost, unlocking and means come from the bridge (`room_build_options`,
## `elevator_build_options`), read when the screen opens, when rooms change, and twice a second
## for the selected type.

## The player chose to build the type `id` (`"elevator"` for an elevator).
signal chosen(id: String)
## Another type is selected.
signal selected(id: String)

const ELEVATOR: String = "elevator"
const DETAILS_WIDTH: float = 900.0
const MARGIN: float = 8.0
const REFRESH_PERIOD: float = 0.5
## Order of the categories of the format (docs/DATA_FORMAT.md); others follow.
const CATEGORY_ORDER: Array[String] = [
	"production", "housing", "storage", "training", "crafting", "special"
]

var _game: Main
var _screens: ScreenManager
var _carousel: BuildCarousel = BuildCarousel.new()
## Per entry identifier, its card.
var _cards: Dictionary = {}
## Per entry identifier, its last build options.
var _options: Dictionary = {}
var _order: Array[String] = []
var _title: Label = _plain_label(UiStyle.TITLE)
var _description: Label = _plain_label()
var _facts: Label = _plain_label(UiStyle.MUTED)
var _reason: Label = _plain_label()
var _build: Button = UiStyle.button("ui.build.confirm", UiStyle.PRIMARY)
var _details: PanelContainer = UiStyle.panel()
var _since_refresh: float = 0.0


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_meta(ScreenManager.SLIDE, Vector2(0, 56))
	var column: VBoxContainer = VBoxContainer.new()
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_theme_constant_override("separation", 6)
	column.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
	column.offset_left = MARGIN
	column.offset_right = -MARGIN
	column.offset_top = -MARGIN
	column.offset_bottom = -MARGIN
	column.grow_vertical = Control.GROW_DIRECTION_BEGIN
	column.add_child(_build_details())
	column.add_child(_build_band())
	add_child(column)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)
	GameEvents.sim_event_received.connect(_on_sim_event)
	_carousel.centered.connect(_on_centered)


## Fills the screen with the types of `game`, `initial` selected, and opens it in `screens`.
func show_for(game: Main, screens: ScreenManager, initial: String = "") -> void:
	_game = game
	_screens = screens
	_cards[ELEVATOR] = BuildCard.new(ELEVATOR, null)
	for def: Dictionary in game.content.room_defs():
		if def.get("buildable", false):
			var id: String = def.get("id", "")
			_cards[id] = BuildCard.new(id, game.content.room_texture(id, 1, 1))
	screens.open(self, false)
	_order.clear()
	refresh(initial)


## Reads the options of every entry again; the locked ones move after the unlocked ones.
func refresh(initial: String = "") -> void:
	var keep: String = initial if not initial.is_empty() else selected_id()
	for id: String in _cards:
		_read(id)
	var order: Array[String] = _sorted_ids()
	if order != _order:
		_order = order
		var cards: Array[BuildCard] = []
		for id: String in order:
			cards.append(_cards[id])
		_carousel.set_cards(cards, maxi(order.find(keep), 0))
	_show_details()


## Top of what covers the bottom of the screen, in the coordinates of the screen.
func panel_top() -> float:
	return _details.get_global_rect().position.y


## Identifiers of the entries in the order shown.
func ordered_ids() -> Array[String]:
	return _order


## Identifier of the selected entry (`""` before the screen is filled).
func selected_id() -> String:
	return "" if _order.is_empty() else _order[_carousel.index()]


## Selects the entry `id` and brings its card to the middle.
func select(id: String) -> void:
	var index: int = _order.find(id)
	if index >= 0:
		_carousel.select(index)
		_show_details()


## `true` if the entry `id` can be built: unlocked and affordable.
func is_entry_enabled(id: String) -> bool:
	var details: Dictionary = _options.get(id, {})
	var unlocked: bool = details.get("unlocked", false)
	var affordable: bool = details.get("affordable", false)
	return unlocked and affordable


## Text of the card of `id`, `""` without one (for the tests).
func entry_text(id: String) -> String:
	var card: BuildCard = _cards.get(id)
	return card.text() if card != null else ""


## Card of the entry `id` (for the tests).
func card(id: String) -> BuildCard:
	return _cards.get(id)


## Every text of the panel of the selected entry (for the tests).
func details_text() -> String:
	var lines: PackedStringArray = [_title.text, _description.text, _facts.text]
	if _reason.visible:
		lines.append(_reason.text)
	return "\n".join(lines)


## The "Build" button of the panel.
func build_button() -> Button:
	return _build


## The carousel (for the tests).
func carousel() -> BuildCarousel:
	return _carousel


## Selects the entry `id` and presses "Build" (for the tests).
func press(id: String) -> void:
	select(id)
	if not _build.disabled:
		_build.pressed.emit()


## Build options of `id` (`room_build_options` or `elevator_build_options`), `null` if unknown.
static func options(game: Main, id: String) -> Variant:
	if id == ELEVATOR:
		return game.ask("elevator_build_options")
	return game.ask("room_build_options", {"def": id})


## Translated name of the entry `id`.
static func entry_name(game: Main, id: String) -> String:
	if id == ELEVATOR:
		return TranslationServer.translate("ui.build.elevator")
	return game.content.display_name(game.content.room_def(id))


func _process(delta: float) -> void:
	_since_refresh += delta
	if _game == null or _since_refresh < REFRESH_PERIOD:
		return
	_since_refresh = 0.0
	var id: String = selected_id()
	if not id.is_empty():
		_read(id)
		_show_details()


func _unhandled_input(event: InputEvent) -> void:
	for turn: Array in [["ui_left", -1], ["ui_right", 1]]:
		var action: String = turn[0]
		if event.is_action_pressed(action):
			var step: int = turn[1]
			_carousel.step(step)
			get_viewport().set_input_as_handled()


static func _plain_label(variation: StringName = &"") -> Label:
	var label: Label = UiStyle.label("", variation)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return label


func _build_details() -> PanelContainer:
	_details.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_details.custom_minimum_size.x = DETAILS_WIDTH
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 16)
	var text: VBoxContainer = VBoxContainer.new()
	text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text.add_theme_constant_override("separation", 4)
	for label: Label in [_title, _description, _facts, _reason]:
		text.add_child(label)
	_reason.add_theme_color_override("font_color", UiStyle.ALERT)
	row.add_child(text)
	var actions: VBoxContainer = VBoxContainer.new()
	actions.add_theme_constant_override("separation", 8)
	actions.alignment = BoxContainer.ALIGNMENT_CENTER
	var close: Button = UiStyle.button("ui.common.close")
	close.pressed.connect(_close)
	actions.add_child(close)
	_build.pressed.connect(_on_build_pressed)
	actions.add_child(_build)
	row.add_child(actions)
	_details.add_child(row)
	return _details


func _build_band() -> PanelContainer:
	var band: PanelContainer = UiStyle.panel()
	var style: StyleBoxFlat = UiStyle.flat(UiStyle.PANEL_COLOR, 10)
	style.set_content_margin_all(6)
	band.add_theme_stylebox_override("panel", style)
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	for arrow: Array in [["<", -1], [">", 1]]:
		var label: String = arrow[0]
		var turn: int = arrow[1]
		var button: Button = UiStyle.button(label)
		button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		button.pressed.connect(_carousel.step.bind(turn))
		row.add_child(button)
	_carousel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(_carousel)
	row.move_child(_carousel, 1)
	band.add_child(row)
	return band


## Reads the options of `id` and writes its card.
func _read(id: String) -> void:
	var answer: Variant = options(_game, id)
	var details: Dictionary = answer if answer is Dictionary else {}
	_options[id] = details
	var unlocked: bool = details.get("unlocked", false)
	var entry: BuildCard = _cards[id]
	var info: String
	if unlocked:
		info = tr("ui.build.card_cost") % _cost_text(details)
	else:
		info = tr("ui.build.card_locked") % _unlock_population(id)
	var coin: Texture2D = ResourceIcon.currency(_game.content) if unlocked else null
	entry.show_entry(entry_name(_game, id), info, not unlocked, coin)


func _cost_text(details: Dictionary) -> String:
	var cost: float = details.get("cost", 0.0)
	return NumberFormat.integer(floori(cost))


func _unlock_population(id: String) -> int:
	return _game.content.room_def(id).get("unlock_population", 0)


## Unlocked entries by category, base cost and identifier; then the locked ones by unlocking
## population, category, cost and identifier.
func _sorted_ids() -> Array[String]:
	var keys: Dictionary = {}
	var ids: Array[String] = []
	for id: String in _cards:
		ids.append(id)
		var def: Dictionary = {} if id == ELEVATOR else _game.content.room_def(id)
		var category: int = CATEGORY_ORDER.find(def.get("category", ""))
		if category < 0:
			category = CATEGORY_ORDER.size() + (1 if id == ELEVATOR else 0)
		var cost: float = def.get("build_cost_base", 0.0)
		var details: Dictionary = _options[id]
		var unlocked: bool = details.get("unlocked", false)
		var population: int = 0 if unlocked else _unlock_population(id)
		keys[id] = [0 if unlocked else 1, population, category, cost, id]
	ids.sort_custom(func(a: String, b: String) -> bool: return keys[a] < keys[b])
	return ids


func _show_details() -> void:
	var id: String = selected_id()
	for other: String in _cards:
		var entry: BuildCard = _cards[other]
		entry.set_selected(other == id)
	if id.is_empty():
		return
	var details: Dictionary = _options.get(id, {})
	_title.text = entry_name(_game, id)
	_description.text = _description_of(id)
	_facts.text = " · ".join(_facts_of(id, details))
	var unlocked: bool = details.get("unlocked", false)
	var affordable: bool = details.get("affordable", false)
	_reason.visible = not (unlocked and affordable)
	if not unlocked:
		_reason.text = tr("ui.build.locked") % _unlock_population(id)
	elif not affordable:
		_reason.text = tr("ui.build.too_expensive")
	_build.disabled = not (unlocked and affordable)


func _description_of(id: String) -> String:
	if id == ELEVATOR:
		return tr("ui.build.elevator_description")
	var key: String = _game.content.room_def(id).get("description_key", "")
	return tr(key)


## Cost, production, useful aptitude and size.
func _facts_of(id: String, details: Dictionary) -> PackedStringArray:
	var facts: PackedStringArray = [tr("ui.build.fact_cost") % _cost_text(details)]
	var columns: int = _game.content.rules.get("module_columns", 1)
	if id == ELEVATOR:
		facts.append(tr("ui.build.fact_size") % 1)
		return facts
	var def: Dictionary = _game.content.room_def(id)
	var production: Variant = def.get("production")
	if production is Dictionary:
		var made: Dictionary = production
		var outputs: Array = [made]
		var more: Array = made.get("extra_outputs", [])
		outputs.append_array(more)
		var names: PackedStringArray = []
		for output: Dictionary in outputs:
			var resource: Dictionary = _game.content.resource_def(str(output.get("resource", "")))
			names.append(_game.content.display_name(resource))
		facts.append(tr("ui.build.fact_produces") % " + ".join(names))
	var bonus: Variant = def.get("population_bonus")
	if bonus is Array:
		var by_level: Array = bonus
		var places: int = by_level[0]
		facts.append(tr("ui.build.fact_population") % places)
	var aptitude: String = _game.content.room_aptitude(id)
	if not aptitude.is_empty():
		var aptitude_def: Dictionary = _game.content.aptitude_def(aptitude)
		facts.append(tr("ui.build.aptitude") % _game.content.display_name(aptitude_def))
	facts.append(tr("ui.build.fact_size") % columns)
	var workers: int = def.get("residents_per_module", 0)
	if workers > 0:
		facts.append(tr("ui.build.fact_places") % workers)
	return facts


func _on_centered(_index: int) -> void:
	var id: String = selected_id()
	_read(id)
	_show_details()
	selected.emit(id)


func _on_build_pressed() -> void:
	chosen.emit.call_deferred(selected_id())


func _on_changes_received(changes: Dictionary) -> void:
	if _game == null:
		return
	var rooms: Array = changes.get("rooms", [])
	var removed: Array = changes.get("removed_rooms", [])
	if not rooms.is_empty() or not removed.is_empty():
		refresh()


func _on_sim_event(event: Dictionary) -> void:
	if _game != null and event.get("type", "") == "room_unlocked":
		refresh()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
