class_name TeamScreen
extends ListScreen
## The team of a quest (docs/ROADMAP.md T4.16): who leaves (`departure_check`), with how many
## medkits, then `start_quest`. A refusal keeps the screen open. A risky team is warned about
## (`quest_risk`), and confirmed when the risk is high.

var quest_id: String = ""

var _team: Array[int] = []
var _ids: Array = []
var _size: int = 1
var _summary: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _count: Label = ItemFormat.text_label("")
var _medkits: CareStepper = CareStepper.new()
var _risk: Label = ItemFormat.text_label("")
var _go: Button = UiStyle.button("ui.quest.start", UiStyle.PRIMARY)


func _init() -> void:
	super()
	_top.add_child(_summary)
	_top.add_child(_medkits)
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	row.add_child(_count)
	_go.pressed.connect(submit)
	row.add_child(_go)
	_top.add_child(row)
	_top.add_child(_risk)
	_medkits.changed.connect(func(_value: int) -> void: _show_risk())


## Opens the choice for quest `id` in `screens`.
func show_team(game: Main, screens: ScreenManager, id: String) -> void:
	quest_id = id
	var quest: Dictionary = game.content.outside.quest(id)
	_title.text = game.content.display_name(quest)
	_size = quest.get("team_size", 1)
	_summary.text = QuestFormat.summary(game.content, quest)
	var quests: Variant = game.content.rules.get("quests")
	var healing: Variant = game.content.rules.get("healing")
	_medkits.visible = quests is Dictionary and healing is Dictionary
	if _medkits.visible:
		var limits: Dictionary = quests
		var care: Dictionary = healing
		var resource: String = care.get("medkit_resource", "")
		var stock: int = floori(game.store.stock(resource))
		var carried: int = limits.get("max_carried", 0)
		_medkits.setup(tr("ui.explore.medkits") % stock, mini(stock, carried))
	for resident: int in game.store.residents.keys():
		var check: Variant = game.ask("departure_check", {"resident": resident})
		var refusals: Dictionary = check if check is Dictionary else {"quest": "unknown"}
		if refusals.get("quest") == null:
			_ids.append(resident)
	_ids.sort_custom(
		func(a: int, b: int) -> bool:
			var left: Dictionary = game.store.residents[a]
			var right: Dictionary = game.store.residents[b]
			var first: int = left.get("level", 0)
			var second: int = right.get("level", 0)
			return a < b if first == second else first > second
	)
	_open(game, screens)


## Adds resident `id` to the team, or takes it out.
func toggle(id: int) -> void:
	if _team.has(id):
		_team.erase(id)
	elif _team.size() < _size:
		_team.append(id)
	elif _size == 1:
		_team = [id]
	_refresh()


## The team chosen, in the order of the places.
func team() -> Array[int]:
	return _team


## The stepper of the medkits (for the tests).
func medkits() -> CareStepper:
	return _medkits


## Sends the team, then shows the quest; a high risk is confirmed first.
func submit() -> void:
	var risk: Variant = _ask_risk()
	if RiskFormat.is_high(risk):
		RiskFormat.confirm(_screens, RiskFormat.warning(_game, risk, true), _send)
	else:
		_send()


## Text of the warning shown, `""` when there is none (for the tests).
func risk_text() -> String:
	return _risk.text if _risk.visible else ""


func _send() -> void:
	var sent: bool = _game.send_command(
		{"type": "start_quest", "quest": quest_id, "team": _team, "medkits": _medkits.value}
	)
	if sent:
		_close()


func _ask_risk() -> Variant:
	var args: Dictionary = {"quest": quest_id, "team": _team, "medkits": _medkits.value}
	return _game.ask("quest_risk", args)


func _show_risk() -> void:
	RiskFormat.show_in(_game, _risk, _ask_risk(), true)


func _refresh() -> void:
	_count.text = tr("ui.quest.team") % [_team.size(), _size]
	_go.disabled = _team.is_empty()
	if _ids.is_empty():
		_count.text = tr("ui.explore.nobody")
	_show_risk()
	_list.show_cards(_ids, func(id: int) -> String: return str(_team.find(id)), _card)


func _card(id: int) -> Control:
	var resident: Dictionary = _game.store.residents.get(id, {})
	var health: float = resident.get("health", 0.0)
	var max_health: float = resident.get("max_health", 0.0)
	var level: int = resident.get("level", 0)
	var condition: String = tr("ui.explore.condition") % [level, ceili(health), ceili(max_health)]
	if resident.get("weapon") != null:
		var item: Dictionary = _game.store.items.get(resident.get("weapon"), {})
		var def: String = item.get("def", "")
		condition += " · " + _game.content.display_name(_game.content.equipment.item(def))
	var picked: bool = _team.has(id)
	var choice: Button = UiStyle.button(
		"ui.quest.remove" if picked else "ui.quest.add", &"" if picked else UiStyle.PRIMARY
	)
	choice.pressed.connect(toggle.bind(id))
	var name_label: Label = OutsideFormat.resident_label(_game, id)
	if picked:
		name_label.text = "%d. %s" % [_team.find(id) + 1, name_label.text]
	return ItemFormat.card(null, [name_label, ItemFormat.text_label(condition)], [choice])
