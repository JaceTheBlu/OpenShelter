class_name ExplorerPicker
extends ListScreen
## The residents who can leave to explore (`departure_check`): choosing one opens its
## `SendDialog` (docs/ROADMAP.md T4.15).

var _ids: Array = []


func _init() -> void:
	super()
	_title.text = tr("ui.explore.picker")


## Opens the choice in `screens`.
func show_picker(game: Main, screens: ScreenManager) -> void:
	_game = game
	for id: int in game.store.residents.keys():
		var check: Variant = game.ask("departure_check", {"resident": id})
		var refusals: Dictionary = check if check is Dictionary else {"explore": "unknown"}
		if refusals.get("explore") == null:
			_ids.append(id)
	# The toughest first: they last longest outside.
	_ids.sort_custom(
		func(a: int, b: int) -> bool:
			var left: Dictionary = game.store.residents[a]
			var right: Dictionary = game.store.residents[b]
			var first: float = left.get("max_health", 0.0)
			var second: float = right.get("max_health", 0.0)
			return a < b if first == second else first > second
	)
	_open(game, screens)


## Opens the dialog that sends resident `id`, in place of this list.
func choose(id: int) -> SendDialog:
	_close()
	var dialog: SendDialog = SendDialog.new()
	dialog.show_for(_game, _screens, id)
	return dialog


func _refresh() -> void:
	if _ids.is_empty() and _top.get_child_count() == 0:
		# The core says when it is the shelter, not the residents, that keeps them in.
		var code: Variant = _game.ask("exploration_refusal")
		var reason: String = tr("ui.explore.nobody") if code == null else tr("error.%s" % code)
		_top.add_child(ItemFormat.text_label(reason, UiStyle.MUTED))
	_list.show_cards(_ids, func(id: int) -> String: return str(id), _card)


func _card(id: int) -> Control:
	var resident: Dictionary = _game.store.residents.get(id, {})
	var health: float = resident.get("health", 0.0)
	var max_health: float = resident.get("max_health", 0.0)
	var level: int = resident.get("level", 0)
	var aptitudes: Dictionary = resident.get("aptitudes", {})
	var parts: PackedStringArray = []
	for def: Dictionary in _game.content.aptitude_defs():
		var aptitude: String = def.get("id", "")
		parts.append("%s %d" % [_game.content.aptitude_short(aptitude), aptitudes.get(aptitude, 0)])
	var condition: String = tr("ui.explore.condition") % [level, ceili(health), ceili(max_health)]
	var choice: Button = UiStyle.button("ui.explore.choose", UiStyle.PRIMARY)
	choice.pressed.connect(choose.bind(id))
	var lines: Array = [
		OutsideFormat.resident_label(_game, id),
		ItemFormat.text_label(condition),
		ItemFormat.text_label("  ".join(parts), UiStyle.MUTED),
	]
	return ItemFormat.card(null, lines, [choice])
