class_name ExplorersScreen
extends ListScreen
## The explorers (docs/ROADMAP.md T4.15): one `ExpeditionCard` per exploration, over or not,
## and the button that sends another resident.

## Time between two refreshes of the values, in seconds.
const REFRESH_PERIOD: float = 0.5

var _since_refresh: float = 0.0
var _send: Button = UiStyle.button("ui.explore.send", UiStyle.PRIMARY)
var _count: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _actions: HBoxContainer = HBoxContainer.new()


func _init() -> void:
	super()
	_title.text = tr("ui.explore.screen")
	_actions.add_theme_constant_override("separation", 12)
	_send.pressed.connect(open_picker)
	_actions.add_child(_send)
	_actions.add_child(_count)
	_top.add_child(_actions)


func _process(delta: float) -> void:
	_since_refresh += delta
	if _game != null and _since_refresh >= REFRESH_PERIOD:
		_refresh()


## Opens the screen in `screens`.
func show_explorers(game: Main, screens: ScreenManager) -> void:
	_open(game, screens)


## Opens the explorers of `game`, unless they are already open.
static func open_for(game: Main) -> void:
	if game.screens().find(ExplorersScreen) == null:
		ExplorersScreen.new().show_explorers(game, game.screens())


## Opens the choice of the resident to send.
func open_picker() -> ExplorerPicker:
	var picker: ExplorerPicker = ExplorerPicker.new()
	picker.show_picker(_game, _screens)
	return picker


## Opens the journal of explorer `id`.
func open_journal(id: int) -> JournalScreen:
	var journal: JournalScreen = JournalScreen.new()
	journal.show_journal(_game, _screens, id)
	return journal


## Opens what explorer `id` brought back.
func open_loot(id: int) -> LootScreen:
	var loot: LootScreen = LootScreen.new()
	loot.show_explorer(_game, _screens, id)
	return loot


## Card of explorer `id`, or `null` (for the tests).
func card(id: int) -> ExpeditionCard:
	return _list.card_of(id) as ExpeditionCard


## Reads the values again at once.
func refresh_now() -> void:
	_refresh()
	_list.flush()


func _refresh() -> void:
	_since_refresh = 0.0
	var ids: Array = _game.store.expeditions.keys()
	ids.sort()
	var outside: Dictionary = _game.content.rules.get("outside", {})
	var away: int = ids.filter(_is_outside).size()
	_count.text = (
		tr("ui.explore.nobody_outside")
		if ids.is_empty()
		else tr("ui.explore.count") % [away, outside.get("max_explorers", 0)]
	)
	_list.show_cards(ids, _phase, _card)
	for id: int in ids:
		var shown: ExpeditionCard = card(id)
		if shown != null:
			shown.update()
	if ids.is_empty():
		_list.add_child(EmptyState.new("", tr("ui.empty.explorers_hint")))


func _is_outside(id: int) -> bool:
	return _phase(id) != "returned"


func _phase(id: int) -> String:
	var expedition: Dictionary = _game.store.expeditions.get(id, {})
	return expedition.get("phase", "")


func _card(id: int) -> Control:
	var created: ExpeditionCard = ExpeditionCard.new()
	created.setup(_game, self, id)
	return created


func _concerns(changes: Dictionary) -> bool:
	for key: String in ["expeditions", "removed_expeditions", "fallen", "removed_fallen"]:
		var entries: Array = changes.get(key, [])
		if not entries.is_empty():
			return true
	return false
