class_name QuestMapScreen
extends ListScreen
## The map of the quests (docs/ROADMAP.md T4.16): the places, the teams outside and the quests,
## those that can start first (`available_quests`).

## Time between two refreshes of the times, in seconds.
const REFRESH_PERIOD: float = 0.5
## Size of the view of the map: wider than the other lists, so that the places have room.
const MAP_SIZE: Vector2 = Vector2(1040, 320)

var _map: MapView = MapView.new()
var _slots: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _since_refresh: float = 0.0


func _init() -> void:
	super()
	_title.text = tr("ui.quest.map")
	_map.custom_minimum_size = MAP_SIZE
	_top.add_child(_map)
	_top.add_child(_slots)
	_map.place_chosen.connect(func(_location: String) -> void: _refresh())


func _process(delta: float) -> void:
	_since_refresh += delta
	if _game != null and _since_refresh >= REFRESH_PERIOD:
		_refresh()


## Opens the map of `game` in `screens`.
func show_map(game: Main, screens: ScreenManager) -> void:
	_map.show_places(game)
	_open(game, screens)


## Opens the map, unless it is already open.
static func open_for(game: Main) -> void:
	if game.screens().find(QuestMapScreen) == null:
		QuestMapScreen.new().show_map(game, game.screens())


## The map of the places (for the tests).
func map_view() -> MapView:
	return _map


## Opens the choice of the team of quest `id`.
func open_team(id: String) -> TeamScreen:
	var screen: TeamScreen = TeamScreen.new()
	screen.show_team(_game, _screens, id)
	return screen


## Follows the team `id`.
func follow(id: int) -> void:
	QuestScreen.open_for(_game, id)


## Reads the values again at once (for the tests).
func refresh_now() -> void:
	_refresh()
	_list.flush()


func _refresh() -> void:
	_since_refresh = 0.0
	var slots: Variant = _game.ask("quest_slots")
	var count: int = slots if slots is int else 0
	_slots.text = tr("ui.quest.slots") % [_game.store.teams.size(), count]
	var answer: Variant = _game.ask("available_quests")
	var available: Array = answer if answer is Array else []
	_map.mark_weekly(_weekly_places(available))
	var keys: Array = []
	var running: Array = _game.store.teams.keys()
	running.sort()
	var busy: Array = []
	for id: int in running:
		keys.append("team:%d" % id)
		var team: Dictionary = _game.store.teams[id]
		busy.append(team.get("quest", ""))
	var open: Array = []
	var closed: Array = []
	for quest: Dictionary in _game.content.outside.quests():
		var id: String = quest.get("id", "")
		var location: String = quest.get("location", "")
		if busy.has(id) or (not _map.chosen.is_empty() and location != _map.chosen):
			continue
		if available.has(id):
			open.append("open:" + id)
		else:
			closed.append("closed:" + id)
	_list.show_cards(keys + open + closed, _signature, _card)
	for id: int in running:
		var card: Control = _list.card_of("team:%d" % id)
		if card != null:
			var status: Label = card.get_meta("status")
			status.text = _team_status(id)


## The places of the quests of the week that can start.
func _weekly_places(available: Array) -> Array[String]:
	var places: Array[String] = []
	for id: String in available:
		var quest: Dictionary = _game.content.outside.quest(id)
		if quest.get("weekly", false):
			var location: String = quest.get("location", "")
			places.append(location)
	return places


func _signature(key: String) -> String:
	if not key.begins_with("closed:"):
		return key
	var done: Array = _game.store.header.get("quests_done", [])
	return key + str(done.has(key.trim_prefix("closed:")))


func _card(key: String) -> Control:
	var id: String = key.get_slice(":", 1) if key.begins_with("team:") else ""
	if not id.is_empty():
		return _team_card(id.to_int())
	var open: bool = key.begins_with("open:")
	return _quest_card(key.substr(key.find(":") + 1), open)


func _team_status(id: int) -> String:
	var team: Dictionary = _game.store.teams.get(id, {})
	var now: int = _game.store.header.get("time_ms", 0)
	return QuestFormat.team_status(_game.content, team, now)


func _team_card(id: int) -> Control:
	var team: Dictionary = _game.store.teams.get(id, {})
	var quest: String = team.get("quest", "")
	var names: PackedStringArray = []
	for member: int in team.get("members", []):
		names.append(ItemFormat.resident_name(_game.store, member))
	var title: Label = ItemFormat.text_label(QuestFormat.quest_name(_game.content, quest))
	title.add_theme_color_override("font_color", UiStyle.ACCENT)
	var status: Label = ItemFormat.text_label(_team_status(id))
	var follow_button: Button = UiStyle.button("ui.quest.follow", UiStyle.PRIMARY)
	follow_button.pressed.connect(follow.bind(id))
	var lines: Array = [title, ItemFormat.text_label(", ".join(names), UiStyle.MUTED), status]
	var card: PanelContainer = ItemFormat.card(null, lines, [follow_button])
	card.set_meta("status", status)
	return card


func _quest_card(id: String, open: bool) -> Control:
	var quest: Dictionary = _game.content.outside.quest(id)
	var description: String = quest.get("description_key", "")
	var lines: Array = [
		ItemFormat.text_label(QuestFormat.title(_game.content, quest)),
		ItemFormat.text_label(QuestFormat.summary(_game.content, quest), UiStyle.MUTED),
		ItemFormat.text_label(tr(description)),
		ItemFormat.text_label(
			tr("ui.quest.rewards") % QuestFormat.rewards(_game.content, quest), UiStyle.MUTED
		),
	]
	var buttons: Array = []
	if open:
		var choose: Button = UiStyle.button("ui.quest.compose", UiStyle.PRIMARY)
		choose.pressed.connect(open_team.bind(id))
		buttons.append(choose)
	else:
		var done: Array = _game.store.header.get("quests_done", [])
		var reason: String = QuestFormat.requirements(_game.content, quest)
		var repeats: bool = quest.get("repeat_after_ms") != null
		var rotation: String = ""
		if quest.get("weekly", false):
			rotation = tr("ui.quest.weekly_later")
		elif quest.get("daily", false):
			rotation = tr("ui.quest.daily_later")
		if not rotation.is_empty():
			reason = rotation if reason.is_empty() else "%s · %s" % [reason, rotation]
		elif done.has(id):
			reason = tr("ui.quest.done_repeats" if repeats else "ui.quest.done")
		elif reason.is_empty():
			reason = tr("ui.quest.locked")
		var label: Label = ItemFormat.text_label(reason)
		label.add_theme_color_override("font_color", UiStyle.ALERT)
		lines.append(label)
	return ItemFormat.card(null, lines, buttons)


func _concerns(changes: Dictionary) -> bool:
	for key: String in ["teams", "removed_teams"]:
		var entries: Array = changes.get(key, [])
		if not entries.is_empty():
			return true
	return false
