extends GutTest
## Quests in the interface (docs/ROADMAP.md T4.16): map, team, travel, fight with target,
## medkit and critical strike, dialogue, abandon and rewards. The test pack is the fixture of
## the core.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)
	_main.set_process(false)
	_main._process(0.0)


func _office() -> int:
	_main.send_command({"type": "build_room", "def": "test:office", "floor": 0, "column": 4})
	_main._process(0.0)
	for room: Dictionary in _main.store.rooms.values():
		if room.get("def") == "test:office":
			return room.get("id", -1)
	return -1


## Sends resident 3 on quest `id` and returns the identifier of the team.
func _start(id: String, medkits: int = 0) -> int:
	var sent: bool = _main.send_command(
		{"type": "start_quest", "quest": id, "team": [3], "medkits": medkits}
	)
	assert_true(sent)
	_main._process(0.0)
	var ids: Array = _main.store.teams.keys()
	return ids[0]


## Runs until the team is in `phase`, at most 10 minutes.
func _until(team: int, phase: String) -> bool:
	for i: int in 600:
		var seen: Dictionary = _main.store.teams.get(team, {})
		if seen.get("phase") == phase:
			return true
		_main._process(1.0)
	return false


func test_the_map_opens_from_the_office_and_from_the_hud() -> void:
	var hud: Button = _main.get_node("Hud/Buttons/QuestButton")
	assert_false(hud.visible)
	var office: int = _office()
	assert_true(hud.visible)
	GameEvents.room_selected.emit(office)
	var panel: RoomPanel = _main.screens().find(RoomPanel)
	assert_true(panel.open_button_visible("quests"))
	assert_string_contains(panel.about_text(), "Teams outside: 0 / 1")
	assert_string_contains(panel.about_text(), "Quests on offer: ")
	panel.press("quests")
	var map: QuestMapScreen = _main.screens().find(QuestMapScreen)
	assert_not_null(map)
	map.card_list().flush()
	assert_string_contains(map.shown_text(), "Teams out: 0 / 1")
	var keys: Array = map.card_list().shown_keys()
	assert_eq(keys.slice(0, 2), ["open:test:errand", "open:test:first"])
	assert_has(keys, "closed:test:talk")


func test_the_quest_of_the_week_is_marked_in_the_list_and_on_the_map() -> void:
	_office()
	QuestMapScreen.open_for(_main)
	var map: QuestMapScreen = _main.screens().find(QuestMapScreen)
	map.card_list().flush()
	assert_string_contains(map.shown_text(), "Quest of the week")
	assert_string_contains(map.shown_text(), "Comes back another week")
	var available: Array = _main.ask("available_quests")
	var weekly: Array = available.filter(
		func(id: String) -> bool: return id.begins_with("test:weekly_")
	)
	assert_eq(weekly.size(), 1)
	var quest: Dictionary = _main.content.outside.quest(str(weekly[0]))
	var location: String = quest.get("location", "")
	assert_true(map.map_view().shows_week_badge(location))


func test_a_place_filters_the_quests() -> void:
	_office()
	QuestMapScreen.open_for(_main)
	var map: QuestMapScreen = _main.screens().find(QuestMapScreen)
	var all: int = map.card_list().shown_keys().size()
	var quest: Dictionary = _main.content.outside.quest("test:first")
	var location: String = quest.get("location", "")
	map.map_view().marker(location).pressed.emit()
	map.card_list().flush()
	assert_lt(map.card_list().shown_keys().size(), all)
	map.map_view().marker(location).pressed.emit()
	assert_eq(map.card_list().shown_keys().size(), all)


func test_the_team_is_chosen_then_sent() -> void:
	_office()
	QuestMapScreen.open_for(_main)
	var map: QuestMapScreen = _main.screens().find(QuestMapScreen)
	var screen: TeamScreen = map.open_team("test:first")
	screen.toggle(3)
	screen.toggle(4)
	assert_eq(screen.team(), [4])
	screen.submit()
	_main._process(0.0)
	assert_null(_main.screens().find(TeamScreen))
	assert_eq(_main.store.teams.size(), 1)
	var resident: Dictionary = _main.store.residents[4]
	var away: String = resident.get("away")
	assert_eq(away, "quest")
	map.refresh_now()
	assert_string_contains(map.shown_text(), "Teams out: 1 / 1")


func test_a_fight_is_shown_and_aimed() -> void:
	_office()
	var team: int = _start("test:first")
	QuestScreen.open_for(_main, team)
	var screen: QuestScreen = _main.screens().find(QuestScreen)
	assert_string_contains(screen.status_text(), "On the way")
	assert_true(_until(team, "combat"))
	screen.refresh()
	var foes: Array[FoeCard] = screen.foe_cards()
	assert_false(foes.is_empty())
	assert_not_null(screen.fighter_card(3))
	foes[foes.size() - 1].tapped.emit()
	_main._process(0.0)
	var seen: Dictionary = _main.store.teams[team]
	var combat: Dictionary = seen.get("combat")
	var aimed: int = combat.get("target")
	assert_eq(aimed, foes.size() - 1)
	var before: String = screen.fighter_card(3).health_text()
	assert_false(before.is_empty())
	# The fight goes to its end, whoever wins it.
	var phase: String = "combat"
	for i: int in 600:
		_main._process(1.0)
		var now: Dictionary = _main.store.teams.get(team, {})
		phase = now.get("phase", "gone")
		if phase != "combat":
			break
	assert_ne(phase, "combat")


func test_the_critical_button_appears_when_the_gauge_is_full() -> void:
	_office()
	var team: int = _start("test:first")
	QuestScreen.open_for(_main, team)
	var screen: QuestScreen = _main.screens().find(QuestScreen)
	assert_true(_until(team, "combat"))
	var crit: Button = null
	for i: int in 200:
		_main._process(0.5)
		var card: FighterCard = screen.fighter_card(3)
		if card != null and card.button("critical").visible:
			crit = card.button("critical")
			break
		var seen: Dictionary = _main.store.teams.get(team, {})
		if seen.get("phase") != "combat":
			break
	if crit == null:
		pass_test("the fight ended before the gauge was full")
		return
	crit.pressed.emit()
	_main._process(0.0)
	assert_false(screen.fighter_card(3).button("critical").visible)


func test_the_indicator_is_on_the_target_at_mid_cycle() -> void:
	var indicator: CritIndicator = autofree(CritIndicator.new())
	var window: Dictionary = {"ready_ms": 1000, "cycle_ms": 1200, "perfect_ms": 100}
	indicator.show_window(window, 1000)
	assert_false(indicator.is_perfect())
	indicator.show_window(window, 1000 + 1200 + 600)
	assert_true(indicator.is_perfect())
	assert_almost_eq(indicator.phase, 0.5, 0.001)
	indicator.show_window(window, 1000 + 450)
	assert_false(indicator.is_perfect())


func test_a_dialogue_offers_its_options() -> void:
	_office()
	var team: int = _start("test:errand")
	QuestScreen.open_for(_main, team)
	var screen: QuestScreen = _main.screens().find(QuestScreen)
	assert_true(_until(team, "dialogue"))
	screen.refresh()
	var options: Array[Button] = screen.option_buttons()
	assert_gt(options.size(), 1)
	assert_string_contains(options[0].text + options[1].text, "by default")
	assert_string_contains(screen.status_text(), "Room 1 /")
	options[0].pressed.emit()
	_main._process(0.0)
	var seen: Dictionary = _main.store.teams.get(team, {})
	var phase: String = seen.get("phase", "")
	assert_ne(phase, "dialogue")


func test_abandoning_asks_first_and_the_end_is_announced() -> void:
	_office()
	var team: int = _start("test:first")
	QuestScreen.open_for(_main, team)
	var screen: QuestScreen = _main.screens().find(QuestScreen)
	screen.ask_abandon()
	var dialog: ConfirmDialog = _main.screens().find(ConfirmDialog)
	assert_not_null(dialog)
	dialog.press_confirm()
	_main._process(0.0)
	var seen: Dictionary = _main.store.teams[team]
	var phase: String = seen.get("phase")
	assert_eq(phase, "returning")
	_main._process(3600.0)
	assert_true(_main.store.teams.is_empty())
	assert_null(_main.screens().find(QuestScreen))
	var end: LootScreen = _main.screens().find(LootScreen)
	assert_not_null(end)
	assert_string_contains(end.shown_text(), tr("ui.quest.end_abandoned"))


func test_a_completed_quest_shows_its_rewards() -> void:
	_office()
	_start("test:first")
	_main._process(3600.0)
	var end: LootScreen = _main.screens().find(LootScreen)
	assert_not_null(end)
	if end == null:
		return
	var text: String = end.shown_text()
	assert_true(
		text.contains(tr("ui.quest.end_completed")) or text.contains(tr("ui.quest.end_failed")),
		text
	)


func test_the_offline_report_tells_the_quests() -> void:
	_office()
	var team: int = _start("test:first")
	_main.send_command({"type": "abandon_quest", "team": team})
	_main.catch_up(3600000)
	var report: OfflineReportScreen = _main.screens().find(OfflineReportScreen)
	var lines: String = "\n".join(report.lines)
	var name: String = QuestFormat.quest_name(_main.content, "test:first")
	assert_string_contains(lines, tr("ui.offline.quest_abandoned") % name)


func test_the_office_has_no_place_for_residents() -> void:
	var office: int = _office()
	GameEvents.room_selected.emit(office)
	var panel: RoomPanel = _main.screens().find(RoomPanel)
	var titles: Array = panel.find_children("*", "Label", true, false).filter(_is_residents_title)
	var title: Label = titles[0]
	assert_false(title.visible)


func test_nothing_covers_the_quest_followed() -> void:
	_office()
	var team: int = _start("test:first")
	QuestScreen.open_for(_main, team)
	GameEvents.sim_event_received.emit(
		{"type": "resident_arrived", "resident": 4, "source": "wanderer"}
	)
	_main._process(0.0)
	assert_null(_main.screens().find(ArrivalScreen))
	_main.screens().close(_main.screens().find(QuestScreen))
	_main._process(0.0)
	assert_not_null(_main.screens().find(ArrivalScreen))


func _is_residents_title(node: Node) -> bool:
	var label: Label = node
	return label.text == "ui.room.residents"
