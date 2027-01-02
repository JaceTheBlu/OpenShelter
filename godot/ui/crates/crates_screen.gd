class_name CratesScreen
extends ListScreen
## The crates owned, to be opened one by one (docs/ROADMAP.md T5.17). Crates come from the game
## only (objectives, quests, seasons, visitor, loot): there is nothing to buy.

## Crates shown.
var _shown: Dictionary = {}


func _init() -> void:
	super()
	_title.text = "ui.crates.title"
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_ALWAYS


func _ready() -> void:
	super()
	GameEvents.sim_event_received.connect(_on_sim_event)


## Opens the crates of `game` in `screens`.
func show_crates(game: Main, screens: ScreenManager) -> void:
	_open(game, screens)


## Opens one crate of type `supply`; its cards are shown by the event of the core.
func open_crate(supply: String) -> void:
	_game.send_command({"type": "open_crate", "crate": supply})


func _refresh() -> void:
	var crates: Dictionary = _crates()
	_shown = crates.duplicate()
	var keys: Array = crates.keys().filter(func(id: String) -> bool: return crates[id] > 0)
	keys.sort()
	_list.show_cards(keys, _signature, _card)
	if keys.is_empty():
		_list.add_child(EmptyState.new(tr("ui.crates.empty"), tr("ui.empty.crates_hint")))


func _crates() -> Dictionary:
	return _game.store.header.get("crates", {})


func _signature(supply: String) -> String:
	return str(_crates().get(supply, 0))


func _card(supply: String) -> PanelContainer:
	var content: Content = _game.content
	var def: Dictionary = content.def_of("crates", supply)
	var owned: int = _crates().get(supply, 0)
	var lines: Array = [
		ItemFormat.text_label("%s  ×%d" % [content.display_name(def), owned]),
		ItemFormat.text_label(tr("ui.crates.cards") % def.get("cards", 0), UiStyle.MUTED),
	]
	var button: Button = UiStyle.button("ui.crates.open", UiStyle.PRIMARY)
	button.custom_minimum_size = Vector2(140, 56)
	button.pressed.connect(open_crate.bind(supply))
	return ItemFormat.card(ItemFormat.icon_rect(content, def), lines, [button])


func _concerns(changes: Dictionary) -> bool:
	return changes.get("crates", {}) != _shown


func _on_sim_event(event: Dictionary) -> void:
	if event.get("type", "") != "crate_opened":
		return
	var cards: Array = event.get("cards", [])
	var supply: String = event.get("crate", "")
	CrateReveal.new().show_cards(_game.content, _screens, supply, cards)
