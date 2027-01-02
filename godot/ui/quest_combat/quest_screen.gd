class_name QuestScreen
extends CenterContainer
## A quest followed (docs/ROADMAP.md T4.16): travel and rooms, fights with their targets,
## medkits and critical strikes, dialogues with their options, abandon. Every value comes from
## the snapshots, the definitions and the queries of the core; it closes when the team is gone.

const WIDTH: float = 880.0
const SCREEN_MARGIN: float = 16.0
const LUNGE_ROOM: int = 10
const CARD_GAP: int = 12

var team_id: int = -1

var _game: Main
var _screens: ScreenManager
var _panel: PanelContainer = UiStyle.panel()
var _title: Label = ItemFormat.text_label("", UiStyle.TITLE)
var _status: Label = ItemFormat.text_label("")
var _accelerate: Button = UiStyle.button("", UiStyle.PRIMARY)
var _outcome: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _scroll: ScrollContainer = TouchScroll.new()
var _body: BoxContainer = BoxContainer.new()
var _margin: MarginContainer = MarginContainer.new()
var _foes: HFlowContainer = HFlowContainer.new()
var _dialogue: VBoxContainer = VBoxContainer.new()
var _members: HFlowContainer = HFlowContainer.new()
var _hint: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _foe_cards: Array[FoeCard] = []
var _fighter_cards: Dictionary = {}
var _options: Array[Button] = []
## What the foes and the dialogue were built for.
var _built_foes: String = ""
var _built_dialogue: String = ""


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 8)
	column.custom_minimum_size.x = WIDTH
	var header: HBoxContainer = HBoxContainer.new()
	header.add_child(_title)
	var close: Button = UiStyle.button("ui.common.close")
	close.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	close.pressed.connect(_close)
	header.add_child(close)
	column.add_child(header)
	var line: HBoxContainer = HBoxContainer.new()
	line.add_theme_constant_override("separation", 12)
	_status.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	line.add_child(_status)
	_accelerate.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_accelerate.pressed.connect(accelerate)
	line.add_child(_accelerate)
	column.add_child(line)
	column.add_child(_outcome)
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_body.vertical = true
	_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body.add_theme_constant_override("separation", 10)
	for flow: HFlowContainer in [_foes, _members]:
		flow.alignment = FlowContainer.ALIGNMENT_CENTER
		flow.add_theme_constant_override("h_separation", CARD_GAP)
		flow.add_theme_constant_override("v_separation", 8)
	_dialogue.add_theme_constant_override("separation", 8)
	_body.add_child(_foes)
	_body.add_child(_dialogue)
	_body.add_child(_members)
	# A card that jumps to attack stays whole inside the scroll.
	_margin.add_theme_constant_override("margin_top", LUNGE_ROOM)
	_margin.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_margin.add_child(_body)
	_scroll.add_child(_margin)
	column.add_child(_scroll)
	var footer: HBoxContainer = HBoxContainer.new()
	footer.add_theme_constant_override("separation", 12)
	footer.add_child(_hint)
	var abandon: Button = UiStyle.button("ui.quest.abandon", UiStyle.DANGER)
	abandon.name = "Abandon"
	abandon.pressed.connect(ask_abandon)
	footer.add_child(abandon)
	column.add_child(footer)
	_panel.add_child(column)
	add_child(_panel)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)
	GameEvents.sim_event_received.connect(_on_sim_event)


func _process(_delta: float) -> void:
	# The flows only know their height once laid out.
	_fit_height()
	if _game == null:
		return
	var team: Dictionary = _game.store.teams.get(team_id, {})
	if team.is_empty():
		return
	var now: int = _game.store.header.get("time_ms", 0)
	_status.text = QuestFormat.team_status(_game.content, team, now)
	for card: FighterCard in _fighter_cards.values():
		card.advance(now)
	for card: FoeCard in _foe_cards:
		card.advance_attack(now)


## Follows team `id` of `game` in `screens`.
func show_team(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_screens = screens
	team_id = id
	screens.open(self)
	refresh()


## Follows team `id`, in place of the quest followed.
static func open_for(game: Main, id: int) -> void:
	var shown: QuestScreen = game.screens().find(QuestScreen)
	if shown != null:
		if shown.team_id == id:
			return
		game.screens().close(shown)
	QuestScreen.new().show_team(game, game.screens(), id)


## Reads the team again and shows it.
func refresh() -> void:
	var team: Dictionary = _game.store.teams.get(team_id, {})
	if team.is_empty():
		_close()
		return
	var quest_id: String = team.get("quest", "")
	var now: int = _game.store.header.get("time_ms", 0)
	_title.text = QuestFormat.quest_name(_game.content, quest_id)
	_status.text = QuestFormat.team_status(_game.content, team, now)
	_show_accelerator()
	var combat: Variant = team.get("combat")
	var fight: Dictionary = combat if combat is Dictionary else {}
	_show_foes(fight)
	_show_dialogue(team)
	_show_members(team, fight, now)
	var abandon: Button = _panel.find_child("Abandon", true, false)
	abandon.visible = team.get("phase") != "returning"
	_hint.text = "" if fight.is_empty() else tr("ui.quest.hint")
	_outcome.visible = not _outcome.text.is_empty()


## Aims the team at the enemy `index`.
func target(index: int) -> void:
	_game.send_command({"type": "quest_target", "team": team_id, "enemy": index})


## Chooses the option `index` of the dialogue.
func choose(index: int) -> void:
	_game.send_command({"type": "quest_choose", "team": team_id, "option": index})


## Ends the travel at once for some accelerator.
func accelerate() -> void:
	_game.send_command({"type": "use_accelerator", "target": {"team": team_id}})


## Asks for a confirmation, then turns the team back.
func ask_abandon() -> void:
	var dialog: ConfirmDialog = ConfirmDialog.new()
	var game: Main = _game
	var id: int = team_id
	dialog.confirmed.connect(
		func() -> void: game.send_command({"type": "abandon_quest", "team": id})
	)
	dialog.ask(_screens, tr("ui.quest.abandon_confirm"))


## Cards of the enemies, in their order (for the tests).
func foe_cards() -> Array[FoeCard]:
	return _foe_cards


## Card of member `id`, or `null` (for the tests).
func fighter_card(id: int) -> FighterCard:
	return _fighter_cards.get(id)


## Buttons of the options of the dialogue (for the tests).
func option_buttons() -> Array[Button]:
	return _options


## Text of the state of the team (for the tests).
func status_text() -> String:
	return _status.text


func _show_accelerator() -> void:
	var cost: Variant = _game.ask("accelerator_cost", {"target": {"team": team_id}})
	_accelerate.visible = cost is int
	if cost is int:
		var price: int = cost
		_accelerate.text = tr("ui.outside.accelerate") % NumberFormat.integer(price)
		ResourceIcon.on_button(_accelerate, ResourceIcon.accelerator(_game.content))


func _show_foes(fight: Dictionary) -> void:
	var foes: Array = fight.get("foes", [])
	var signature: String = (
		"" if fight.is_empty() else "%s/%d" % [fight.get("since_ms"), foes.size()]
	)
	if signature != _built_foes:
		_built_foes = signature
		ItemFormat.clear(_foes)
		_foe_cards.clear()
		for index: int in foes.size():
			var foe: Dictionary = foes[index]
			var enemy: String = foe.get("enemy", "")
			var card: FoeCard = FoeCard.new()
			card.setup(_game, _game.content.outside.enemy(enemy))
			card.tapped.connect(target.bind(index))
			_foes.add_child(card)
			_foe_cards.append(card)
	_foes.visible = not _foe_cards.is_empty()
	var now: int = _game.store.header.get("time_ms", 0)
	# The target chosen, else the first enemy standing.
	var chosen: Variant = fight.get("target")
	var aimed: int = chosen if chosen is int else -1
	if aimed < 0 or aimed >= foes.size() or _foe_health(foes, aimed) <= 0.0:
		aimed = -1
		for index: int in foes.size():
			if aimed < 0 and _foe_health(foes, index) > 0.0:
				aimed = index
	for index: int in _foe_cards.size():
		var foe: Dictionary = foes[index]
		var enemy: String = foe.get("enemy", "")
		var full: float = _game.content.outside.enemy(enemy).get("health", 1)
		var card: FoeCard = _foe_cards[index]
		var health: float = foe.get("health", 0.0)
		card.show_health(health, full)
		card.set_dead(health <= 0.0)
		card.set_marked(index == aimed)
		var next: int = foe.get("next_ms", -1)
		card.show_next_attack(next if health > 0.0 else -1, now)


func _foe_health(foes: Array, index: int) -> float:
	var foe: Dictionary = foes[index]
	return foe.get("health", 0.0)


func _show_dialogue(team: Dictionary) -> void:
	var quest_id: String = team.get("quest", "")
	var room: Variant = team.get("room")
	var shown: Dictionary = {}
	if team.get("phase") == "dialogue" and room is int:
		var rooms: Array = _game.content.outside.quest(quest_id).get("rooms", [])
		var index: int = room
		var content: Dictionary = rooms[index]
		var dialogue: Variant = content.get("dialogue")
		if dialogue is Dictionary:
			shown = dialogue
	var signature: String = shown.get("text_key", "")
	_dialogue.visible = not shown.is_empty()
	if signature == _built_dialogue:
		return
	_built_dialogue = signature
	ItemFormat.clear(_dialogue)
	_options.clear()
	if shown.is_empty():
		return
	_dialogue.add_child(ItemFormat.text_label(tr(signature)))
	var options: Array = shown.get("options", [])
	for index: int in options.size():
		var option: Dictionary = options[index]
		var button: Button = UiStyle.button("")
		button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		button.text = _option_text(option)
		button.pressed.connect(choose.bind(index))
		_dialogue.add_child(button)
		_options.append(button)


func _option_text(option: Dictionary) -> String:
	var key: String = option.get("text_key", "")
	var text: String = tr(key)
	var check: Variant = option.get("check")
	if check is Dictionary:
		var test: Dictionary = check
		var aptitude: String = test.get("aptitude", "")
		var name: String = _game.content.display_name(_game.content.aptitude_def(aptitude))
		var difficulty: int = test.get("difficulty", 0)
		text += "  [%s %d]" % [name, difficulty]
	if option.get("default", false):
		text += "  · " + tr("ui.quest.default")
	return text


func _show_members(team: Dictionary, fight: Dictionary, now: int) -> void:
	var fighters: Dictionary = {}
	for fighter: Dictionary in fight.get("fighters", []):
		fighters[fighter.get("resident", -1)] = fighter
	for id: int in team.get("members", []):
		var card: FighterCard = _fighter_cards.get(id)
		if card == null:
			card = FighterCard.new()
			card.setup(_game, team_id, id)
			_members.add_child(card)
			_fighter_cards[id] = card
		var fighter: Dictionary = fighters.get(id, {})
		card.update(team, fighter, now)


## The panel stays inside the screen: the body scrolls in what the rest leaves.
func _fit_height() -> void:
	var chrome: float = _panel.get_combined_minimum_size().y - _scroll.get_combined_minimum_size().y
	var room: float = get_viewport_rect().size.y - chrome - SCREEN_MARGIN
	_arrange(room)
	var needed: float = _margin.get_combined_minimum_size().y
	var height: float = maxf(minf(needed, room), 0.0)
	if not is_equal_approx(height, _scroll.custom_minimum_size.y):
		_scroll.custom_minimum_size.y = height


## The enemies above the team; side by side when they are too tall for `room` that way and
## narrow enough for it, so that the actions of the team stay in view (R.32).
func _arrange(room: float) -> void:
	var foes: float = _row_width(_foes)
	var members: float = _row_width(_members)
	var tall: float = (
		_foes.get_combined_minimum_size().y
		+ _members.get_combined_minimum_size().y
		+ LUNGE_ROOM * 2
	)
	var beside: bool = (
		_foes.visible
		and not _dialogue.visible
		and tall > room
		and foes + members + LUNGE_ROOM * 3 <= WIDTH
	)
	_body.vertical = not beside
	_body.alignment = BoxContainer.ALIGNMENT_CENTER
	_foes.custom_minimum_size.x = foes if beside else 0.0
	_members.custom_minimum_size.x = members if beside else 0.0


## Width of the cards of `flow` in one row.
func _row_width(flow: HFlowContainer) -> float:
	var width: float = 0.0
	for child: Node in flow.get_children():
		var card: Control = child
		width += card.get_combined_minimum_size().x + CARD_GAP
	return maxf(width - CARD_GAP, 0.0)


func _on_changes_received(_changes: Dictionary) -> void:
	if _game == null:
		return
	refresh()


func _on_sim_event(event: Dictionary) -> void:
	if event.get("team", -1) != team_id:
		return
	match event.get("type", ""):
		"quest_dialogue_resolved":
			var success: bool = event.get("success", false)
			_outcome.text = tr("ui.quest.success" if success else "ui.quest.failure")
		"critical_armed":
			var multiplier: int = event.get("multiplier", 0)
			var key: String = (
				"ui.quest.perfect" if event.get("perfect", false) else "ui.quest.armed"
			)
			_outcome.text = tr(key) % NumberFormat.decimal(multiplier / 10000.0, 2)
		"combat_ended":
			_outcome.text = tr("ui.quest.won" if event.get("victory", false) else "ui.quest.lost")
	_outcome.visible = not _outcome.text.is_empty()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
