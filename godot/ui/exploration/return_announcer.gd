class_name ReturnAnnouncer
extends Node
## Opens the `LootScreen` of the explorers who come home while the game runs (T4.15). The event
## comes before the snapshot that holds the arrival, so the screen opens when it is received.
## The returns of the time away are told by the offline report.

var _game: Main
var _pending: Array[int] = []


## Binds the announcer to `game`.
func setup(game: Main) -> void:
	_game = game
	GameEvents.sim_event_received.connect(_on_sim_event)
	GameEvents.changes_received.connect(_on_changes_received)


func _on_sim_event(event: Dictionary) -> void:
	if event.get("type", "") == "explorer_returned":
		var id: int = event.get("resident", -1)
		_pending.append(id)


func _on_changes_received(_changes: Dictionary) -> void:
	# Not over the fight of a quest.
	if _game.screens().find(QuestScreen) != null:
		return
	var arrived: Array[int] = _pending.duplicate()
	_pending.clear()
	for id: int in arrived:
		LootScreen.new().show_explorer(_game, _game.screens(), id)
