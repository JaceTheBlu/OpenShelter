class_name ArrivalAnnouncer
extends Node
## Opens the `ArrivalScreen` for the residents who arrive while the game runs (T2.16). The event
## comes before the snapshot that holds the new resident, so the screen is filled when the
## snapshot is received. The arrivals of the time away are only counted by the offline report.

var _game: Main
var _pending: Array[Dictionary] = []


## Binds the announcer to `game`.
func setup(game: Main) -> void:
	_game = game
	GameEvents.sim_event_received.connect(_on_sim_event)
	GameEvents.changes_received.connect(_on_changes_received)


func _on_sim_event(event: Dictionary) -> void:
	if event.get("type", "") == "resident_arrived":
		_pending.append(event)


func _on_changes_received(_changes: Dictionary) -> void:
	# A card would cover the fight of a quest or the cards of a crate: it waits for them to close.
	if _pending.is_empty() or _covers_a_show():
		return
	var screen: ArrivalScreen = _game.screens().find(ArrivalScreen)
	if screen == null:
		screen = ArrivalScreen.new()
		screen.setup(_game, _game.screens())
		_game.screens().open(screen, false)
	for event: Dictionary in _pending:
		var id: int = event.get("resident", -1)
		var source: String = event.get("source", "")
		screen.add_arrival(id, source)
	_pending.clear()


func _covers_a_show() -> bool:
	var screens: ScreenManager = _game.screens()
	return screens.find(QuestScreen) != null or screens.find(CrateReveal) != null
