class_name IncidentLayer
extends Node2D
## Incidents of the shelter view (docs/ROADMAP.md T1.25): one `IncidentView` per room with an
## incident, updated from the incremental snapshots (`incidents`, `removed_incidents`).

## Sound loop of each effect style.
const LOOPS: Dictionary = {
	"fire": "fire_loop",
	"smoke": "fire_loop",
	"swarm": "swarm_loop",
	"combat": "combat_loop",
	"plunder": "plunder_loop",
	"burrow": "burrow_loop",
	"ooze": "ooze_loop",
}

var _game: Main
var _shelter: ShelterView
## Per room identifier, its incident view.
var _views: Dictionary = {}
## Views of the resolved incidents, reused by the next ones (docs/PERFORMANCE.md § 6).
var _pool: Array[IncidentView] = []


## Binds the layer to `game` and to the view of the rooms.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	shelter.rooms_updated.connect(_on_rooms_updated)


## View of the incident of `room_id`, or `null`.
func incident_view(room_id: int) -> IncidentView:
	return _views.get(room_id)


## Number of incidents shown.
func shown_count() -> int:
	return _views.size()


func _on_rooms_updated(changes: Dictionary, full: bool) -> void:
	if full:
		for id: int in _views.keys():
			_remove(id)
	for id: int in changes.get("removed_incidents", []):
		_remove(id)
	for incident: Dictionary in changes.get("incidents", []):
		var room_id: int = incident.get("room", -1)
		var room: RoomView = _shelter.room_view(room_id)
		if room == null:
			continue
		var view: IncidentView = _views.get(room_id)
		if view == null:
			view = _take()
			_views[room_id] = view
		view.show_incident(incident, room, _game.content)
	# A room that moved (merged, upgraded) carries its incident with it.
	for room: Dictionary in changes.get("rooms", []):
		var room_id: int = room.get("id", -1)
		var incident: Dictionary = _game.store.incidents.get(room_id, {})
		var view: IncidentView = _views.get(room_id)
		if view != null and not incident.is_empty():
			view.show_incident(incident, _shelter.room_view(room_id), _game.content)
	for id: int in changes.get("removed_rooms", []):
		_remove(id)
	_play_loops()


## One sound loop per kind of effect shown, unless the pack gives the incident its own sound.
func _play_loops() -> void:
	var loops: Array[String] = []
	for view: IncidentView in _views.values():
		var loop: String = LOOPS.get(view.effect().style, "")
		if not loop.is_empty() and view.player.stream == null and not loops.has(loop):
			loops.append(loop)
	Audio.set_loops(loops)


func _exit_tree() -> void:
	Audio.set_loops([])


func _remove(room_id: int) -> void:
	var view: IncidentView = _views.get(room_id)
	if view != null:
		view.release()
		_pool.append(view)
		_views.erase(room_id)


func _take() -> IncidentView:
	if _pool.is_empty():
		var view: IncidentView = IncidentView.new()
		add_child(view)
		return view
	var reused: IncidentView = _pool.pop_back()
	reused.show()
	return reused
