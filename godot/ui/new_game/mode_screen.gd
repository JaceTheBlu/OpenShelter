class_name ModeScreen
extends ListScreen
## The screen of a new game (docs/ROADMAP.md T5.18 and R.25): the name of the shelter, prefilled
## with one of the packs, then the mode, among those of the packs.

## The player started a game in the mode `mode` for the shelter `shelter_name`.
signal chosen(mode: String, shelter_name: String)

const START: Vector2 = Vector2(150, 56)

var _name_field: LineEdit = LineEdit.new()
var _error: Label = ItemFormat.text_label("")


func _init() -> void:
	super()
	_title.text = "ui.new_game.title"
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_ALWAYS
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	row.add_child(UiStyle.label("ui.shelter.name"))
	_name_field.custom_minimum_size = Vector2(320, UiStyle.MIN_BUTTON.y)
	_name_field.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(_name_field)
	_top.add_child(row)
	_error.add_theme_color_override("font_color", UiStyle.ALERT)
	_error.visible = false
	_top.add_child(_error)


## Opens the screen in `screens`; `seed_value` is the seed of the game to come, which chooses
## the proposed name.
func show_modes(game: Main, screens: ScreenManager, seed_value: int = 0) -> void:
	var longest: int = game.content.rules.get("max_name_chars", 0)
	_name_field.max_length = longest
	var proposed: Variant = game.ask("default_shelter_name", {"seed": seed_value})
	_name_field.text = proposed if proposed is String else ""
	_open(game, screens)


## Types the name of the shelter (for the tests).
func type_name(shelter_name: String) -> void:
	_name_field.text = shelter_name


## The name in the field (for the tests).
func typed_name() -> String:
	return _name_field.text


## Closes the screen and announces `mode` and the name; a name the core refuses is said, and
## the screen stays. An empty name lets the packs choose.
func choose(mode: String) -> void:
	var shelter_name: String = _name_field.text
	if not shelter_name.is_empty():
		var valid: Variant = _game.ask("is_valid_shelter_name", {"name": shelter_name})
		if valid != true:
			_error.text = tr("error.invalid_shelter_name")
			_error.visible = true
			return
	_close()
	chosen.emit(mode, shelter_name)


func _refresh() -> void:
	ItemFormat.clear(_list)
	var modes: Array = _game.content.definitions.get("modes", [])
	if modes.is_empty():
		var only: Button = UiStyle.button("ui.mode.start", UiStyle.PRIMARY)
		only.custom_minimum_size = START
		only.pressed.connect(choose.bind(""))
		_list.add_child(only)
	var default_mode: Variant = _game.content.definitions.get("default_mode")
	for def: Dictionary in modes:
		var id: String = def.get("id", "")
		var key: String = def.get("description_key", "")
		var lines: Array = [
			ItemFormat.text_label(_game.content.display_name(def)),
			ItemFormat.text_label(tr(key), UiStyle.MUTED),
		]
		var variation: StringName = UiStyle.PRIMARY if id == default_mode else &""
		var start: Button = UiStyle.button("ui.mode.start", variation)
		start.custom_minimum_size = START
		start.pressed.connect(choose.bind(id))
		var card: PanelContainer = ItemFormat.card(null, lines, [start])
		card.set_meta("mode", id)
		_list.add_child(card)
