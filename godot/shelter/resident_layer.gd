class_name ResidentLayer
extends Node2D
## Residents of the cross-section view, drawn in their room (docs/ROADMAP.md T1.20).
##
## A `ResidentView` is taken from a pool for each resident and given back when the resident
## disappears: views are reused, never freed (docs/PERFORMANCE.md § 6). Only the residents and
## rooms listed in an incremental snapshot are touched. A resident without a room is shown in the
## entrance.
##
## A resident who changes room walks there, by the elevators (`Journeys`, R.16); one who arrives
## walks in from outside by the door of the airlock and one who leaves goes out by it (R.41).
##
## While a resident is dragged (T1.30), `card` follows it with its name and, over a room, the
## aptitude used by the room and the value of the resident; the room under it is framed with the
## same badge.

## Margin between the walls of a room and the walk of its residents, in pixels.
const WALL_MARGIN: float = 18.0
## Height of the floor line above the bottom of the room, in pixels.
const FLOOR_OFFSET: float = 14.0
## Distance of each partner of a courtship from the middle of the room, in pixels.
const MEETING_GAP: float = 13.0
## Room left between two residents at rest, in pixels, and speed at which they move apart.
const PERSONAL_SPACE: float = 20.0
const SEPARATE_SPEED: float = 40.0
## A room with less width than this for each of its residents stands them in two rows.
const ROW_SPACE: float = 22.0
## Width of a module of a room, in pixels.
const MODULE_WIDTH: float = 192.0
## Where a resident comes from and goes to, on the open ground in front of the airlock (R.41).
const OUTSIDE_X: float = -140.0

## Card that follows the dragged resident; `null`: none (set by `Main`).
var card: DragCard

var _game: Main
var _shelter: ShelterView
var _journeys: Journeys
## Residents just revived, who get up where they fell.
var _revived: Dictionary = {}
## Residents walking out of the shelter.
var _leaving: Dictionary = {}
## Per room type, the gesture of those who work there.
var _activities: Dictionary = {}
## Where the dragged resident was taken.
var _origin: Vector2
var _active: Dictionary = {}
var _pool: Array[ResidentView] = []
var _created: int = 0
## Resident being dragged (`-1`: none) and its offset from the pointer.
var _held: int = -1
## Room under the dragged resident (`-1`: none).
var _hover: int = -1
## The dragged resident is above the ground: dropped there, it may leave to explore.
var _over_surface: bool = false


## Binds the layer to `game` and to the view of the rooms, which it follows: it is updated
## right after the rooms (`ShelterView.rooms_updated`).
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	_journeys = shelter.get_node("Journeys")
	_journeys.setup(game)
	shelter.rooms_updated.connect(_on_rooms_updated)
	GameEvents.sim_event_received.connect(_on_sim_event)


func _on_sim_event(event: Dictionary) -> void:
	if event.get("type", "") == "resident_revived":
		_revived[event.get("resident", -1)] = true


## View of resident `resident_id`, or `null`.
func resident_view(resident_id: int) -> ResidentView:
	return _active.get(resident_id)


## Number of views ever created (the pool reuses them).
func created_count() -> int:
	return _created


## The journeys of the residents on their way.
func journeys() -> Journeys:
	return _journeys


## Ends every journey at once (for the tests).
func finish_journeys() -> void:
	_journeys.finish_all()


## Number of residents shown.
func shown_count() -> int:
	return _active.size()


## Resident under `point` (local coordinates), or `-1`.
func resident_at(point: Vector2) -> int:
	for view: ResidentView in _active.values():
		if view.is_under(point) and not _leaving.has(view.resident_id):
			return view.resident_id
	return -1


## Resident nearest to `point` (local coordinates) within `radius`, or `-1`.
func resident_near(point: Vector2, radius: float) -> int:
	var found: int = resident_at(point)
	var best: float = radius
	if found >= 0:
		return found
	for view: ResidentView in _active.values():
		var distance: float = view.distance_to_body(point)
		if view.visible and distance <= best and not _leaving.has(view.resident_id):
			best = distance
			found = view.resident_id
	return found


## Starts dragging the resident under `point` (local coordinates), or within `radius` of it (a
## finger on a small view); `false` if there is none.
func begin_drag(point: Vector2, radius: float = 0.0) -> bool:
	var id: int = resident_near(point, radius)
	if id < 0:
		return false
	_held = id
	var view: ResidentView = _active[id]
	_journeys.cancel(id)
	_origin = view.position
	view.held = true
	view.queue_redraw()
	return true


## The dragged resident follows the pointer at `point` (local coordinates).
func drag_to(point: Vector2) -> void:
	var view: ResidentView = _active.get(_held)
	if view == null:
		return
	view.position = point + Vector2(0, ResidentView.BODY_SIZE.y / 2.0)
	var room_id: int = _shelter.room_at(point)
	var surface: bool = room_id < 0 and _is_outside(point) and _game.content.outside.enabled()
	if room_id != _hover or surface != _over_surface or card != null and not card.visible:
		_over_surface = surface
		_set_hover(room_id, view)
	if card != null:
		card.follow(get_global_transform_with_canvas() * point)


## `true` while the dragged resident is above the ground (for the tests).
func is_over_surface() -> bool:
	return _over_surface


## Room under the dragged resident (`-1`: none), for the tests.
func hovered_room() -> int:
	return _hover


## Drops the dragged resident at `point`: assigns it to the room there (`assign_resident`), or
## swaps it with the least fit resident of a full room (`swap_resident`, T1.32, when
## `swap_preview` names one); else, or if the command is refused, puts it back in its room.
func end_drag(point: Vector2) -> void:
	var view: ResidentView = _active.get(_held)
	var id: int = _held
	_held = -1
	if view == null:
		return
	view.held = false
	view.queue_redraw()
	# It starts its way from where it was taken (R.16).
	view.position = _origin
	_set_hover(-1, view)
	if card != null:
		card.hide()
	var room_id: int = _shelter.room_at(point)
	var leaving: bool = room_id < 0 and _is_outside(point) and _game.content.outside.enabled()
	_over_surface = false
	var assigned: bool = false
	if room_id >= 0 and room_id != view.room_id:
		var type: String = "assign_resident"
		if not SwapFormat.preview(_game, id, room_id).is_empty():
			type = "swap_resident"
		assigned = _game.send_command({"type": type, "resident": id, "room": room_id})
	if not assigned:
		replace(id)
	view.react()
	if leaving:
		SendDialog.open_for(_game, id)


## Sends the view of `resident_id` back to its room (after a refused drag, T1.24).
func replace(resident_id: int) -> void:
	var view: ResidentView = _active.get(resident_id)
	if view == null:
		return
	var room: RoomView = _shelter.room_view(view.room_id if view.room_id >= 0 else _entrance_id())
	if room == null:
		return
	if Rect2(room.position, room.size).has_point(view.position):
		_place(view, view.room_id)
	else:
		_place(view, view.room_id, true)


## Above the ground, or on the open ground in front of the airlock.
func _is_outside(point: Vector2) -> bool:
	return point.y < 0.0 or point.x < 0.0 and point.y < ShelterView.OUTSIDE_GROUND


## The dragged resident `view` is over room `room_id` (`-1`: none): frames that room with the
## aptitude it uses and the value of the resident, and fills the card.
func _set_hover(room_id: int, view: ResidentView) -> void:
	var old: RoomView = _shelter.room_view(_hover)
	if old != null:
		old.clear_drop_hint()
	_hover = room_id
	var target: int = room_id if room_id != view.room_id else -1
	var room: RoomView = _shelter.room_view(target)
	var swap: String = ""
	if room != null:
		var fit: Dictionary = _game.aptitude_fit(view.resident_id, target)
		var text: String = FitFormat.text(_game.content, fit)
		swap = SwapFormat.text(_game, SwapFormat.preview(_game, view.resident_id, target))
		room.set_drop_hint(
			text, FitFormat.color(fit) if fit.get("aptitude") != null else UiStyle.TEXT
		)
	if _over_surface:
		swap = tr("ui.explore.drop")
	if card != null and _held >= 0:
		card.show_for(_game, view.resident_id, room_id if room_id >= 0 else view.room_id, swap)


func _on_rooms_updated(changes: Dictionary, full: bool) -> void:
	if full:
		_journeys.clear()
		_activities.clear()
		for id: int in _active.keys():
			_release(id)
	var rooms: Array = changes.get("rooms", [])
	var layout: bool = full or not rooms.is_empty()
	for key: String in ["removed_rooms", "elevators", "removed_elevators"]:
		var entries: Array = changes.get(key, [])
		layout = layout or not entries.is_empty()
	if layout:
		_journeys.layout_changed()
	for id: int in changes.get("removed_residents", []):
		_release(id)
	for resident: Dictionary in changes.get("residents", []):
		_show_resident(resident, full)
	if not rooms.is_empty():
		for view: ResidentView in _active.values():
			if not _leaving.has(view.resident_id):
				_place(view, view.room_id)
	_show_work()
	_show_meetings()


func _show_resident(resident: Dictionary, full: bool) -> void:
	var id: int = resident.get("id", 0)
	# A resident outside is not drawn in the shelter.
	if resident.get("away") != null:
		_leave(id, full)
		return
	var room: Variant = resident.get("room")
	var room_id: int = -1
	if room != null:
		room_id = room
	var back: bool = _leaving.erase(id)
	var view: ResidentView = _take(id)
	view.leaving = false
	var new: bool = view.room_id == -2
	if back or room_id != view.room_id or not view.visible:
		if new or not view.visible:
			view.bind(resident)
		view.show_state(resident)
		if new and not full and _revived.erase(id):
			_place(view, room_id)
			_get_up(view)
		elif new and not full and resident.get("stage", "") != "child":
			_enter(view, room_id)
		else:
			_place(view, room_id, not new)
	view.show_state(resident)
	view.show_pet(PetFormat.sprite_of(_game, resident))


## A revived resident gets up where it lay.
func _get_up(view: ResidentView) -> void:
	var fallen: FallenLayer = _shelter.get_node_or_null("Fallen") as FallenLayer
	var drop: float = 0.0
	if fallen != null:
		var body: Vector2 = fallen.body_position(view.resident_id)
		if body != Vector2.INF:
			view.position.x = clampf(body.x, view.walk_left, view.walk_right)
			drop = (body.y - view.position.y) / view.scale.y
	view.rise(drop)


## A resident who arrives, or comes back, walks in from outside by the airlock.
func _enter(view: ResidentView, room_id: int) -> void:
	var start: Variant = _way_out()
	if start == null or Motion.reduced:
		_place(view, room_id)
		return
	view.position = start
	view.returning = true
	view.show()
	view.fade_in()
	_place(view, room_id, true)
	if view.travel == ResidentView.Travel.NONE:
		view.returning = false


## A resident sent outside walks out by the airlock and leaves.
func _leave(id: int, at_once: bool) -> void:
	var view: ResidentView = _active.get(id)
	if view == null or _leaving.has(id):
		return
	var end: Variant = _way_out()
	if at_once or end == null or Motion.reduced or not view.visible:
		_release(id)
		return
	_leaving[id] = true
	view.leaving = true
	view.queue_redraw()
	var way_out: Vector2 = end
	_journeys.travel(view, way_out, _release.bind(id))


## Feet position outside, in front of the airlock; `null` without an entrance.
func _way_out() -> Variant:
	if _shelter.room_view(_entrance_id()) == null:
		return null
	return Vector2(OUTSIDE_X, ShelterView.OUTSIDE_GROUND)


## The two residents of a courtship meet in the middle of their room and face each other (R.14);
## the others walk on their own.
func _show_meetings() -> void:
	var met: Dictionary = {}
	for room: Dictionary in _game.store.rooms.values():
		var courtship: Variant = room.get("courtship")
		var id: int = room.get("id", 0)
		var view: RoomView = _shelter.room_view(id)
		if not courtship is Dictionary or view == null:
			continue
		var pair: Dictionary = courtship
		var middle: float = view.position.x + view.size.x / 2.0
		var sides: Array = [[pair.get("female", 0), -1.0], [pair.get("male", 0), 1.0]]
		for side: Array in sides:
			var resident: int = side[0]
			var partner: ResidentView = _active.get(resident)
			if partner != null:
				var offset: float = side[1]
				partner.meet(middle + offset * MEETING_GAP, -offset)
				met[resident] = true
	for resident: int in _active:
		if not met.has(resident):
			var other: ResidentView = _active[resident]
			other.part()


## A resident works while its room produces (T1.42), with the gesture of its room (R.47). At
## night those of a dormitory go to their beds, side by side.
func _show_work() -> void:
	var time_ms: int = _game.store.header.get("time_ms", 0)
	var at_night: bool = DisplayClock.is_night(time_ms)
	var entrance: int = _entrance_id()
	var busy_in: Dictionary = {}
	var asleep_in: Dictionary = {}
	for view: ResidentView in _active.values():
		var room: Dictionary = _game.store.rooms.get(view.room_id, {})
		var def_id: String = room.get("def", "")
		var def: Dictionary = _game.content.room_def(def_id)
		var craft: Variant = room.get("craft")
		var crafting: bool = craft is Dictionary and not ItemFormat.is_craft_ready(craft)
		var busy: bool = ResidentActions.is_always_busy(def) and room.get("powered", true)
		view.working = room.get("state", "") == "producing" or crafting or busy
		view.activity = _activity_of(def_id, def)
		view.night = at_night
		var where: int = view.room_id if view.room_id >= 0 else entrance
		view.set_fighting(_game.store.incidents.has(where))
		var sleeps: bool = view.activity == ResidentActions.Act.SLEEP and at_night
		if sleeps:
			var bed_room: Array = asleep_in.get_or_add(view.room_id, [])
			bed_room.append(view)
		else:
			view.bed_lift = 0.0
			if view.working:
				var there: Array = busy_in.get_or_add(view.room_id, [])
				there.append(view)
	_spread(busy_in)
	for room_id: int in asleep_in:
		var sleepers: Array = asleep_in[room_id]
		_give_beds(room_id, sleepers)
	_crowd_rows()


## Puts the sleepers of room `room_id` in the beds painted in it, by identifier: the lowest
## ones first, then from the left. Those without a bed lie on a mattress on the floor.
func _give_beds(room_id: int, views: Array) -> void:
	views.sort_custom(
		func(a: ResidentView, b: ResidentView) -> bool: return a.resident_id < b.resident_id
	)
	var room: RoomView = _shelter.room_view(room_id)
	var spots: Array[Vector2] = []
	if room != null:
		var data: Dictionary = _game.store.rooms.get(room_id, {})
		var def_id: String = data.get("def", "")
		var level: int = data.get("level", 1)
		var modules: int = maxi(roundi(room.size.x / MODULE_WIDTH), 1)
		spots = BedSpots.in_room(def_id, level, modules)
	var floor_views: Array = []
	for index: int in views.size():
		var view: ResidentView = views[index]
		if index < spots.size():
			view.bed_x = room.position.x + spots[index].x
			view.bed_lift = room.size.y - FLOOR_OFFSET - spots[index].y
		else:
			view.bed_lift = 0.0
			floor_views.append(view)
	_spread({room_id: floor_views})


## In a room too narrow for its residents side by side, every other one stands behind.
func _crowd_rows() -> void:
	var entrance: int = _entrance_id() if _game != null else -1
	var count: Dictionary = {}
	for view: ResidentView in _active.values():
		var at: int = view.room_id if view.room_id >= 0 else entrance
		count[at] = count.get(at, 0) + 1
	var odd: Dictionary = {}
	var ids: Array = _active.keys()
	ids.sort()
	for id: int in ids:
		var view: ResidentView = _active[id]
		var where: int = view.room_id if view.room_id >= 0 else entrance
		var there: int = count[where]
		var tight: bool = (there - 1) * ROW_SPACE > view.walk_right - view.walk_left
		var rank: int = odd.get(where, 0)
		odd[where] = rank + 1
		if is_nan(view.battle_x):
			view.set_crowded(tight and rank % 2 == 1 and not view.is_sleeping())


func _process(delta: float) -> void:
	separate(delta)


## Residents at rest too close to one another step aside, a little at each frame.
func separate(delta: float) -> void:
	# Those without a room stand in the entrance, with those who guard it.
	var entrance: int = _entrance_id() if _game != null else -1
	var rooms: Dictionary = {}
	for view: ResidentView in _active.values():
		if view.is_resting() and not _leaving.has(view.resident_id):
			var where: int = view.room_id if view.room_id >= 0 else entrance
			var there: Array = rooms.get_or_add(where, [])
			there.append(view)
	var step: float = SEPARATE_SPEED * delta
	for views: Array in rooms.values():
		if views.size() < 2:
			continue
		views.sort_custom(_left_of)
		var first: ResidentView = views[0]
		var gap: float = minf(
			PERSONAL_SPACE, (first.walk_right - first.walk_left) / (views.size() - 1)
		)
		var wanted: Array[float] = _spaced(views, gap)
		for index: int in views.size():
			var view: ResidentView = views[index]
			view.position.x = move_toward(view.position.x, wanted[index], step)


## The places closest to where `views` (sorted from the left) stand that keep them `gap` apart
## and inside their walk: neighbours too close are gathered in a block centred on them.
static func _spaced(views: Array, gap: float) -> Array[float]:
	# Per block: the sum of the abscissas less their rank in gaps, and the number of residents.
	var sums: Array[float] = []
	var counts: Array[int] = []
	for index: int in views.size():
		var view: ResidentView = views[index]
		var total: float = view.position.x - index * gap
		var count: int = 1
		while not sums.is_empty() and sums[-1] / counts[-1] >= total / count:
			total += sums.pop_back()
			count += counts.pop_back()
		sums.append(total)
		counts.append(count)
	var first: ResidentView = views[0]
	var last: float = first.walk_right - gap * (views.size() - 1)
	var wanted: Array[float] = []
	for block: int in sums.size():
		var at: float = clampf(
			sums[block] / counts[block], first.walk_left, maxf(last, first.walk_left)
		)
		for member: int in counts[block]:
			wanted.append(at + wanted.size() * gap)
	return wanted


static func _left_of(a: ResidentView, b: ResidentView) -> bool:
	if a.position.x != b.position.x:
		return a.position.x < b.position.x
	return a.resident_id < b.resident_id


## Gives those who sleep or work in a room a bed or a station each, side by side.
func _spread(busy_in: Dictionary) -> void:
	for views: Array in busy_in.values():
		for index: int in views.size():
			var view: ResidentView = views[index]
			var share: float = (index + 0.5) / views.size()
			var at: float = lerpf(view.walk_left, view.walk_right, share)
			view.bed_x = at
			view.station_x = at


func _activity_of(def_id: String, def: Dictionary) -> ResidentActions.Act:
	if not _activities.has(def_id):
		var rules: Dictionary = _game.content.rules
		var rooms: Array = _game.content.room_defs()
		_activities[def_id] = ResidentActions.of_room(def, rooms, rules)
	return _activities[def_id]


## Puts `view` in room `room_id`: at once, or on its way there if `walk` and it is shown.
func _place(view: ResidentView, room_id: int, walk: bool = false) -> void:
	var room: RoomView = _shelter.room_view(room_id if room_id >= 0 else _entrance_id())
	if room == null:
		_journeys.cancel(view.resident_id)
		view.hide()
		return
	var left: float = room.position.x + WALL_MARGIN
	var right: float = room.position.x + room.size.x - WALL_MARGIN
	var floor_y: float = room.position.y + room.size.y - FLOOR_OFFSET
	if walk and view.visible:
		view.set_home(room_id, left, right)
		_journeys.travel(view, view.spot(floor_y))
	else:
		view.place(room_id, left, right, floor_y)


func _entrance_id() -> int:
	for room: Dictionary in _game.store.rooms.values():
		var def_id: String = room.get("def", "")
		var def: Dictionary = _game.content.room_def(def_id)
		if def.get("category", "") == "entrance":
			return room.get("id", -1)
	return -1


func _take(id: int) -> ResidentView:
	if _active.has(id):
		return _active[id]
	var view: ResidentView
	if _pool.is_empty():
		view = ResidentView.new()
		_created += 1
		add_child(view)
	else:
		view = _pool.pop_back()
	view.hide()
	view.room_id = -2
	_active[id] = view
	return view


func _release(id: int) -> void:
	var view: ResidentView = _active.get(id)
	if view == null:
		return
	_journeys.cancel(id)
	_leaving.erase(id)
	_active.erase(id)
	view.reset_fade()
	view.hide()
	view.held = false
	view.targeted = false
	view.working = false
	view.activity = ResidentActions.Act.STAND
	view.night = false
	view.bed_lift = 0.0
	view.fighting = false
	view.leaving = false
	view.returning = false
	view.crowded = false
	view.leave_battle()
	view.cheer(0.0)
	view.part()
	view.resident_id = -1
	_pool.append(view)
