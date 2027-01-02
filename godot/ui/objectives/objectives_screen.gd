class_name ObjectivesScreen
extends ListScreen
## Daily objectives and achievements (docs/ROADMAP.md T5.18): progress, reward, claim and new
## draw. The season and the mode of the game are told at the top.

const ACTION: Vector2 = Vector2(150, 56)
const BAR_HEIGHT: float = 10.0

var _achievements: bool = false
var _tabs: Array[Button] = []
var _context: Label = ItemFormat.text_label("", UiStyle.MUTED)
## Entries of the tab shown, by key.
var _entries: Dictionary = {}
var _delay: int = 0


func _init() -> void:
	super()
	_title.text = "ui.objectives.title"
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_ALWAYS
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	var group: ButtonGroup = ButtonGroup.new()
	for key: String in ["ui.objectives.daily", "ui.objectives.achievements"]:
		var button: Button = UiStyle.button(key)
		button.custom_minimum_size = ACTION
		button.toggle_mode = true
		button.button_group = group
		button.pressed.connect(show_tab.bind(_tabs.size() == 1))
		_tabs.append(button)
		row.add_child(button)
	_top.add_child(row)
	_top.add_child(_context)


## Opens the objectives of `game` in `screens`.
func show_objectives(game: Main, screens: ScreenManager) -> void:
	_game = game
	_style_tabs()
	_open(game, screens)


## Shows the achievements (`true`) or the daily objectives.
func show_tab(achievements: bool) -> void:
	_achievements = achievements
	_style_tabs()
	_list.reset()
	_refresh()


## Takes the reward of the slot `slot`.
func claim(slot: int) -> void:
	_game.send_command({"type": "claim_objective", "slot": slot})


## Draws another objective in the slot `slot`.
func reroll(slot: int) -> void:
	_game.send_command({"type": "reroll_objective", "slot": slot})


func _style_tabs() -> void:
	for index: int in _tabs.size():
		var shown: bool = (index == 1) == _achievements
		_tabs[index].set_pressed_no_signal(shown)
		_tabs[index].theme_type_variation = UiStyle.PRIMARY if shown else &""


func _refresh() -> void:
	_context.text = _context_text()
	_entries = _read_entries()
	var delay: Variant = _game.ask("objective_reroll_delay")
	_delay = delay if delay is int else 0
	_list.show_cards(_entries.keys(), _signature, _card)


func _read_entries() -> Dictionary:
	var entries: Dictionary = {}
	if _achievements:
		var answer: Variant = _game.ask("achievements")
		var list: Array = answer if answer is Array else []
		for entry: Dictionary in list:
			entries[entry.get("id", "")] = entry
	else:
		var slots: Array = _game.store.header.get("objectives", [])
		for entry: Dictionary in slots:
			entries[entry.get("slot", 0)] = entry
	return entries


## The season running and the mode of the game.
func _context_text() -> String:
	var lines: PackedStringArray = []
	var seasons: Array = _game.store.header.get("active_seasons", [])
	for id: String in seasons:
		var season: String = _game.content.display_name(_game.content.def_of("seasons", id))
		lines.append(tr("ui.objectives.season") % season)
	var mode: Variant = _game.store.header.get("mode")
	if mode is String:
		var modes: Array = _game.content.definitions.get("modes", [])
		for def: Dictionary in modes:
			if def.get("id") == mode:
				lines.append(tr("ui.objectives.mode") % _game.content.display_name(def))
	return "\n".join(lines)


func _signature(key: Variant) -> String:
	var wait: String = "" if _achievements or _delay <= 0 else TimeFormat.duration(_delay)
	return "%s %s" % [_entries[key], wait]


func _card(key: Variant) -> PanelContainer:
	var entry: Dictionary = _entries[key]
	if _achievements:
		return _achievement_card(entry)
	var id: Variant = entry.get("objective")
	if not id is String:
		var empty: Label = ItemFormat.text_label(tr("ui.objectives.none"), UiStyle.MUTED)
		return ItemFormat.card(null, [empty], [])
	var objective: String = id
	var target: int = entry.get("target", 0)
	var lines: Array = [
		ItemFormat.text_label(ObjectiveFormat.text(_game.content, objective, target)),
	]
	lines.append_array(_progress_lines(entry, objective))
	var slot: int = entry.get("slot", 0)
	var complete: bool = entry.get("complete", false)
	return ItemFormat.card(null, lines, _slot_buttons(slot, complete))


func _achievement_card(entry: Dictionary) -> PanelContainer:
	var id: String = entry.get("id", "")
	var target: int = entry.get("target", 0)
	var obtained: bool = entry.get("obtained", false)
	var title: Label = ItemFormat.text_label(ObjectiveFormat.text(_game.content, id, target))
	if obtained:
		title.add_theme_color_override("font_color", UiStyle.GOOD)
	var lines: Array = [title]
	lines.append_array(_progress_lines(entry, id))
	if obtained:
		lines.append(ItemFormat.text_label(tr("ui.objectives.obtained"), UiStyle.MUTED))
	return ItemFormat.card(null, lines, [])


## Count, bar and reward of the objective or achievement `id`.
func _progress_lines(entry: Dictionary, id: String) -> Array:
	var progress: int = entry.get("progress", 0)
	var target: int = entry.get("target", 0)
	var bar: ProgressBar = ProgressBar.new()
	bar.show_percentage = false
	bar.custom_minimum_size.y = BAR_HEIGHT
	bar.max_value = maxi(target, 1)
	bar.value = progress
	var resources: Dictionary = entry.get("reward", {})
	var reward: Control = ItemFormat.text_label(
		ObjectiveFormat.reward(_game.content, id, resources), UiStyle.MUTED
	)
	if not resources.is_empty():
		var row: HBoxContainer = HBoxContainer.new()
		var first: String = resources.keys()[0]
		row.add_child(ResourceIcon.rect(ResourceIcon.of(_game.content, first)))
		row.add_child(reward)
		reward = row
	return [ItemFormat.text_label(_count_text(progress, target), UiStyle.MUTED), bar, reward]


func _count_text(progress: int, target: int) -> String:
	return "%s / %s" % [NumberFormat.integer(progress), NumberFormat.integer(target)]


func _slot_buttons(slot: int, complete: bool) -> Array:
	var buttons: Array = []
	if complete:
		var take: Button = UiStyle.button("ui.objectives.claim", UiStyle.PRIMARY)
		take.custom_minimum_size = ACTION
		take.pressed.connect(claim.bind(slot))
		buttons.append(take)
	var other: Button = UiStyle.button("ui.objectives.reroll")
	other.custom_minimum_size = ACTION
	other.disabled = _delay > 0
	if _delay > 0:
		other.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		other.text = tr("ui.objectives.reroll_in") % TimeFormat.duration(_delay)
	other.pressed.connect(reroll.bind(slot))
	buttons.append(other)
	return buttons


## The objectives are only sent when they change; the counters of the achievements and the
## delay of a new draw are read at a low frequency.
func _concerns(changes: Dictionary) -> bool:
	return changes.has("objectives") or _is_stale()
