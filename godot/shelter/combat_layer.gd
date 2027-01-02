class_name CombatLayer
extends Node2D
## The fights of the rooms (docs/ROADMAP.md R.58): where the residents and the threats stand,
## who strikes, the damage numbers, the health bars of the fighters and the cheer of a victory.
##
## Display only: nothing here decides anything. A fall of the health of an incident in the
## snapshot is shown as the blows of the residents, a fall of the health of a resident of that
## room as the blows of the threats.

## Seconds between the swing of the residents and the blow that lands, then the answer of the
## threats.
const BLOW_AT: float = 0.25
const ANSWER_AT: float = 0.45
const HURT_AT: float = 0.65
## Time the raiders take to come through the broken door.
const BREACH_TIME: float = 1.4
## Share of the width of the room taken by each side.
const SIDE_SHARE: float = 0.45
## Widest ground of a fight: in a wide room both sides meet in its middle.
const ARENA: float = 300.0
const CHEER_TIME: float = 1.8
const NUMBER_TIME: float = 0.8
const NUMBER_RISE: float = 22.0
const NUMBER_SIZE: int = 13
const NUMBERS: int = 24
const BAR_BACK: Color = Color(0.05, 0.05, 0.08, 0.85)
const ALLY: Color = Color(0.45, 0.88, 0.45)
const ALLY_LOW: Color = Color(1.0, 0.65, 0.2)
const FOE: Color = Color(1.0, 0.36, 0.3)
const DEALT: Color = Color(1.0, 0.95, 0.7)
const TAKEN: Color = Color(1.0, 0.45, 0.4)
const LOW_HEALTH: float = 0.35

var _game: Main
var _shelter: ShelterView
var _residents: ResidentLayer
## Per room with a fight: `{"squad", "health", "side", "fighters", "health_of", "siege"}`.
var _fights: Dictionary = {}
## Squads of the fights that are over, drawn until their last threat has fallen.
var _falling: Array[FoeSquad] = []
var _pool: Array[FoeSquad] = []
## Per room, the room its threats come from (events of the core).
var _came_from: Dictionary = {}
var _resolved: Dictionary = {}
## Rooms whose door the raiders just broke.
var _breached: Dictionary = {}
## Blows on their way: `{"in", "call"}`.
var _pending: Array[Dictionary] = []
## Numbers floating: `{"at", "text", "color", "age"}`.
var _numbers: Array[Dictionary] = []
var _overlay: Node2D = Node2D.new()


## Binds the layer to `game`, the rooms and the residents; it is updated after both.
func setup(game: Main, shelter: ShelterView, residents: ResidentLayer) -> void:
	_game = game
	_shelter = shelter
	_residents = residents
	_overlay.z_index = 1
	_overlay.draw.connect(_draw_overlay)
	add_child(_overlay)
	shelter.rooms_updated.connect(_on_rooms_updated)
	GameEvents.sim_event_received.connect(_on_sim_event)
	set_process(false)


## Squad of the threats of `room_id`, or `null` (for the tests).
func squad(room_id: int) -> FoeSquad:
	var fight: Dictionary = _fights.get(room_id, {})
	return fight.get("squad")


## Identifiers of the residents who fight in `room_id` (for the tests).
func fighters(room_id: int) -> Array:
	var fight: Dictionary = _fights.get(room_id, {})
	return fight.get("fighters", [])


## Texts of the damage numbers floating (for the tests).
func numbers() -> Array[String]:
	var texts: Array[String] = []
	for number: Dictionary in _numbers:
		texts.append(number["text"])
	return texts


func _on_sim_event(event: Dictionary) -> void:
	var type: String = event.get("type", "")
	var room: int = event.get("room", -1) if event.get("room") is int else -1
	match type:
		"raiders_moved", "incident_spread":
			_came_from[room] = event.get("from", -1)
		"incident_resolved":
			_resolved[room] = true
		"door_destroyed":
			_breached[room] = true


func _on_rooms_updated(_changes: Dictionary, full: bool) -> void:
	if full:
		for id: int in _fights.keys():
			_end(id, false)
		_clear_falling()
		_pending.clear()
		_numbers.clear()
	for id: int in _fights.keys():
		if not _game.store.incidents.has(id) or _shelter.room_view(id) == null:
			_end(id, not full and _resolved.has(id))
	var present: Dictionary = _residents_by_room()
	for id: int in _game.store.incidents:
		var room: RoomView = _shelter.room_view(id)
		if room != null:
			var incident: Dictionary = _game.store.incidents[id]
			_update_fight(id, room, incident, present, full)
	_came_from.clear()
	_resolved.clear()
	_breached.clear()
	set_process(not _fights.is_empty() or not _falling.is_empty() or not _numbers.is_empty())
	_overlay.queue_redraw()


func _update_fight(
	id: int, room: RoomView, incident: Dictionary, present: Dictionary, full: bool
) -> void:
	var health: float = incident.get("health", 0.0)
	var max_health: float = incident.get("max_health", 0.0)
	var ratio: float = health / max_health if max_health > 0.0 else 0.0
	var siege: bool = incident.get("at_door", false)
	var fight: Dictionary = _fights.get(id, {})
	if fight.is_empty():
		fight = {
			"squad": null,
			"health": health,
			"side": _foe_side(id, room),
			"entrance": _is_entrance(id),
			"fighters": [],
			"health_of": {},
			"siege": siege,
		}
		_fights[id] = fight
	fight["siege"] = siege
	fight["max_health"] = max_health
	var threats: FoeSquad = fight["squad"]
	if not siege and threats == null:
		var side: float = fight["side"]
		threats = _muster(id, room, incident, side, full)
		fight["squad"] = threats
	var there: Array = present.get(id, [])
	if fight["entrance"]:
		there = there + present.get(-1, [])
	_place_fighters(room, fight, there)
	var before: float = fight["health"]
	fight["health"] = health
	if threats != null:
		threats.set_health(ratio)
	if health < before - 0.001 and threats != null and not threats.is_arriving():
		_strike(id, fight, before - health)
	_check_wounds(id, fight, threats)


func _is_entrance(id: int) -> bool:
	var data: Dictionary = _game.store.rooms.get(id, {})
	var def: Dictionary = _game.content.room_def(str(data.get("def", "")))
	return def.get("category", "") == "entrance"


## The side of the room the threats hold: 1 on the right, -1 on the left. Raiders come in by
## the door of the entrance, the others from the side of the room they left.
func _foe_side(id: int, room: RoomView) -> float:
	if _is_entrance(id):
		return -1.0
	var source: int = _came_from.get(id, -1)
	var from: RoomView = _shelter.room_view(source)
	if from != null and from.position.x < room.position.x:
		return -1.0
	return 1.0


func _muster(id: int, room: RoomView, incident: Dictionary, side: float, full: bool) -> FoeSquad:
	var threats: FoeSquad = _pool.pop_back() if not _pool.is_empty() else null
	if threats == null:
		threats = FoeSquad.new()
		add_child(threats)
		move_child(_overlay, -1)
	var def: Dictionary = _game.content.def_of("incidents", str(incident.get("def", "")))
	var kind: String = FoePainter.kind_of(IncidentStyle.of(def))
	var arena: Vector2 = _arena(room)
	var inner: float = arena.y - arena.x
	var left: float = arena.x
	if side > 0.0:
		left += inner * (1.0 - SIDE_SHARE)
	var floor_y: float = room.position.y + room.size.y - ResidentLayer.FLOOR_OFFSET
	var from_x: float = NAN
	var wait: float = 0.0
	var moved: bool = _came_from.has(id) or _breached.has(id)
	if moved and not full and not Motion.reduced and kind != FoePainter.FLAME:
		from_x = room.position.x + (room.size.x - 10.0 if side > 0.0 else 10.0)
		wait = BREACH_TIME if _breached.has(id) else 0.0
	# Looking at the residents, on the other side.
	threats.muster(kind, left, left + inner * SIDE_SHARE, floor_y, -side, from_x, wait)
	return threats


## Left and right ends of the ground of the fight of `room`.
func _arena(room: RoomView) -> Vector2:
	var inner: float = room.size.x - 2.0 * ResidentLayer.WALL_MARGIN
	var width: float = minf(inner, ARENA)
	var left: float = room.position.x + ResidentLayer.WALL_MARGIN + (inner - width) / 2.0
	return Vector2(left, left + width)


## Identifiers of the residents shown, by room with an incident (`-1`: those without a room,
## who stand in the entrance), in one pass over the residents.
func _residents_by_room() -> Dictionary:
	var present: Dictionary = {}
	if _game.store.incidents.is_empty():
		return present
	for resident: int in _game.store.residents:
		var view: ResidentView = _residents.resident_view(resident)
		if view == null or not view.visible:
			continue
		if view.room_id < 0 or _game.store.incidents.has(view.room_id):
			var there: Array = present.get_or_add(view.room_id, [])
			there.append(resident)
	return present


## Gives each resident of the room its place in the fight, facing the threats. Children and
## pregnant women, who do not fight, keep to the back.
func _place_fighters(room: RoomView, fight: Dictionary, present: Array) -> void:
	var views: Array[ResidentView] = []
	var others: Array[ResidentView] = []
	for resident: int in present:
		var view: ResidentView = _residents.resident_view(resident)
		var data: Dictionary = _game.store.residents[resident]
		# Those without a room keep out of the way, as children and pregnant women do.
		var protected: bool = (
			view.room_id < 0 or data.get("stage", "") == "child" or data.get("pregnancy") != null
		)
		(others if protected else views).append(view)
	views.sort_custom(
		func(a: ResidentView, b: ResidentView) -> bool: return a.resident_id < b.resident_id
	)
	var side: float = fight["side"]
	var arena: Vector2 = _arena(room)
	var inner: float = arena.y - arena.x
	var back: float = arena.x if side > 0.0 else arena.y
	var front: float = back + side * inner * SIDE_SHARE
	var threats: FoeSquad = fight["squad"]
	var kind: String = "" if threats == null else threats.kind
	var ids: Array = []
	for index: int in views.size():
		var view: ResidentView = views[index]
		var share: float = (index + 0.6) / maxi(views.size(), 1)
		view.join_battle(lerpf(back, front, share), side, false, kind)
		view.set_crowded(views.size() > 3 and index % 2 == 1)
		ids.append(view.resident_id)
	for index: int in others.size():
		others[index].join_battle(back + side * 9.0 * (index % 6), side, true, kind)
		others[index].set_crowded(true)
	fight["fighters"] = ids
	fight["others"] = others.map(func(v: ResidentView) -> int: return v.resident_id)


## The blows of the residents: they swing, then the front threat is hit.
func _strike(id: int, fight: Dictionary, damage: float) -> void:
	var ids: Array = fight["fighters"]
	for index: int in ids.size():
		var resident: int = ids[index]
		var view: ResidentView = _residents.resident_view(resident)
		if view != null:
			view.strike(0.04 * (index % 4))
	_pending.append({"in": BLOW_AT, "call": _land_blow.bind(id, damage, not ids.is_empty())})


func _land_blow(id: int, damage: float, by_residents: bool) -> void:
	var fight: Dictionary = _fights.get(id, {})
	var threats: FoeSquad = fight.get("squad")
	if threats == null:
		return
	var at: Vector2 = threats.hit()
	if at == Vector2.INF:
		return
	var high: float = FoePainter.height_of(threats.kind)
	_number(at + Vector2(0, -high), damage, DEALT)
	if by_residents and _on_screen(at):
		Audio.play("hit")


## Shows the health lost by the residents of the room as the blows of the threats.
func _check_wounds(id: int, fight: Dictionary, threats: FoeSquad) -> void:
	var last: Dictionary = fight["health_of"]
	var wounds: Dictionary = {}
	var present: Array = fight.get("fighters", []) + fight.get("others", [])
	for resident: int in present:
		var data: Dictionary = _game.store.residents.get(resident, {})
		var health: float = data.get("health", 0.0)
		var before: float = last.get(resident, health)
		if health < before - 0.001:
			wounds[resident] = before - health
		last[resident] = health
	if wounds.is_empty() or threats == null:
		return
	_pending.append({"in": ANSWER_AT, "call": _answer.bind(id)})
	_pending.append({"in": HURT_AT, "call": _wound.bind(wounds)})


func _answer(id: int) -> void:
	var threats: FoeSquad = squad(id)
	if threats != null:
		threats.attack()


func _wound(wounds: Dictionary) -> void:
	for resident: int in wounds:
		var view: ResidentView = _residents.resident_view(resident)
		if view != null and view.visible:
			view.hurt()
			var damage: float = wounds[resident]
			_number(view.position + Vector2(0, -50.0 * view.scale.y), damage, TAKEN)


func _number(at: Vector2, amount: float, color: Color) -> void:
	if Motion.calm() or not _on_screen(at):
		return
	if _numbers.size() >= NUMBERS:
		_numbers.pop_front()
	var text: String = NumberFormat.integer(maxi(roundi(amount), 1))
	_numbers.append({"at": at, "text": text, "color": color, "age": 0.0})


func _on_screen(at: Vector2) -> bool:
	var screen: Vector2 = _shelter.get_global_transform_with_canvas() * at
	return _shelter.get_viewport_rect().grow(96.0).has_point(screen)


## Ends the fight of `room_id`; a victory knocks the threats down and the residents cheer.
func _end(room_id: int, won: bool) -> void:
	var fight: Dictionary = _fights[room_id]
	_fights.erase(room_id)
	var ids: Array = fight.get("fighters", []) + fight.get("others", [])
	for resident: int in ids:
		var view: ResidentView = _residents.resident_view(resident)
		if view == null:
			continue
		view.leave_battle()
		if won and view.room_id == room_id:
			view.cheer(CHEER_TIME)
	var threats: FoeSquad = fight["squad"]
	if threats == null:
		return
	if won:
		threats.defeat()
		_falling.append(threats)
	else:
		_retire(threats)


func _retire(threats: FoeSquad) -> void:
	threats.hide()
	_pool.append(threats)


func _clear_falling() -> void:
	for threats: FoeSquad in _falling:
		_retire(threats)
	_falling.clear()


func _process(delta: float) -> void:
	advance(delta)


## Moves the fights by `delta` seconds (called every frame; by the tests).
func advance(delta: float) -> void:
	var due: Array[Dictionary] = []
	for blow: Dictionary in _pending:
		var left: float = blow["in"] - delta
		blow["in"] = left
		if left <= 0.0:
			due.append(blow)
	for blow: Dictionary in due:
		_pending.erase(blow)
		var call: Callable = blow["call"]
		call.call()
	for fight: Dictionary in _fights.values():
		var threats: FoeSquad = fight["squad"]
		if threats != null:
			threats.advance(delta)
	for threats: FoeSquad in _falling.duplicate():
		threats.advance(delta)
		if threats.is_over():
			_falling.erase(threats)
			_retire(threats)
	for number: Dictionary in _numbers.duplicate():
		var age: float = number["age"] + delta
		number["age"] = age
		if age >= NUMBER_TIME:
			_numbers.erase(number)
	_overlay.queue_redraw()


## Health bars over the fighters, then the damage numbers.
func _draw_overlay() -> void:
	for id: int in _fights:
		var fight: Dictionary = _fights[id]
		var threats: FoeSquad = fight["squad"]
		if threats == null:
			continue
		var middle: Vector2 = threats.middle()
		if middle != Vector2.INF and threats.visible:
			var max_health: float = fight.get("max_health", 0.0)
			var health: float = fight["health"]
			var ratio: float = health / max_health if max_health > 0.0 else 0.0
			var above: float = FoePainter.height_of(threats.kind) + 8.0
			_bar(middle + Vector2(0, -above), 52.0, ratio, FOE)
		for resident: int in fight.get("fighters", []):
			var view: ResidentView = _residents.resident_view(resident)
			if view == null or not view.visible or view.travel != ResidentView.Travel.NONE:
				continue
			var data: Dictionary = _game.store.residents.get(resident, {})
			var full: float = data.get("max_health", 0.0)
			var health: float = data.get("health", 0.0)
			var ratio: float = health / full if full > 0.0 else 0.0
			var high: float = 51.0 + (ResidentView.BACK_ROW if view.crowded else 0.0)
			var color: Color = ALLY if ratio > LOW_HEALTH else ALLY_LOW
			_bar(view.position + Vector2(0, -high * view.scale.y), 20.0, ratio, color)
	var font: Font = ThemeDB.fallback_font
	for number: Dictionary in _numbers:
		var lived: float = number["age"]
		var age: float = lived / NUMBER_TIME
		var text: String = number["text"]
		var at: Vector2 = number["at"] + Vector2(-20, -NUMBER_RISE * age)
		var alpha: float = clampf(2.0 * (1.0 - age), 0.0, 1.0)
		var color: Color = number["color"]
		_overlay.draw_string_outline(
			font, at, text, HORIZONTAL_ALIGNMENT_CENTER, 40, NUMBER_SIZE, 5, Color(BAR_BACK, alpha)
		)
		_overlay.draw_string(
			font, at, text, HORIZONTAL_ALIGNMENT_CENTER, 40, NUMBER_SIZE, Color(color, alpha)
		)


func _bar(at: Vector2, width: float, ratio: float, color: Color) -> void:
	var rect: Rect2 = Rect2(at - Vector2(width / 2.0, 0), Vector2(width, 4))
	_overlay.draw_rect(rect.grow(1.2), BAR_BACK)
	_overlay.draw_rect(Rect2(rect.position, Vector2(width * clampf(ratio, 0.0, 1.0), 4)), color)
