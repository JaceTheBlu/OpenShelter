class_name ModeScreen
extends ListScreen
## Choice of the mode of a new game (docs/ROADMAP.md T5.18), among those of the packs.

## The player chose the mode `mode`.
signal chosen(mode: String)

const START: Vector2 = Vector2(150, 56)


func _init() -> void:
	super()
	_title.text = "ui.mode.title"
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_ALWAYS


## Opens the modes of `game` in `screens`.
func show_modes(game: Main, screens: ScreenManager) -> void:
	_open(game, screens)


## Closes the screen and announces `mode`.
func choose(mode: String) -> void:
	_close()
	chosen.emit(mode)


func _refresh() -> void:
	ItemFormat.clear(_list)
	var modes: Array = _game.content.definitions.get("modes", [])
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
