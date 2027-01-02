class_name ShelterView
extends Node2D
## Cross-section view of the shelter: the grid, its rooms and elevators (docs/ARCHITECTURE.md
## § 7).
##
## Built from the full snapshot, then updated from each incremental snapshot: only the rooms
## and elevators listed as changed or removed are touched (the cycle progress bars are the only
## values refreshed every frame, docs/PERFORMANCE.md § 6). A click on a room is reported by
## `room_clicked`; what it does is decided by `Main`.

## The player clicked (or tapped) room `room_id` without dragging.
signal room_clicked(room_id: int)
## The rooms and elevators of `changes` are shown (`full`: a full snapshot); the layers drawn on
## top of the rooms update themselves then.
signal rooms_updated(changes: Dictionary, full: bool)
## During a placement, the player chose `cell` (`{"column", "floor"}`).
signal placement_chosen(cell: Dictionary)

## Size of a grid cell in pixels: a module (3 columns) matches the 192 × 128 room sprites.
const CELL: Vector2 = Vector2(64, 128)
const GROUND: Color = Color(0.21, 0.15, 0.12)
const GROUND_DEEP: Color = Color(0.11, 0.08, 0.09)
const GROUND_LINE: Color = Color(1.0, 0.9, 0.75, 0.07)
const PEBBLE: Color = Color(1.0, 0.88, 0.7, 0.09)
const SKY: Color = Color(0.24, 0.36, 0.56)
const SKY_LOW: Color = Color(0.93, 0.66, 0.47)
const HILLS: Color = Color(0.27, 0.25, 0.34)
const SURFACE: Color = Color(0.36, 0.5, 0.24)
const SKY_HEIGHT: float = 256.0
const SURFACE_HEIGHT: float = 16.0
const MARGIN: float = 128.0
## The airlock opens in a cliff on the left of the grid (R.41): the ground outside is level with
## the floor of the entrance, this far below the top of the grid.
const OUTSIDE_GROUND: float = 114.0
## Cells of open ground that can be walked in front of the airlock.
const OUTSIDE_COLUMNS: int = 3
## Part of the outside that the camera may show, on the left of the grid, in pixels.
const OUTSIDE_WIDTH: float = 320.0

var _game: Main
var _rooms: Dictionary = {}
var _elevators: Dictionary = {}
var _grid_size: Vector2i = Vector2i.ZERO

@onready var _room_layer: Node2D = $Rooms
@onready var _elevator_layer: Node2D = $Elevators
@onready var _placement: PlacementLayer = $Placement


func _ready() -> void:
	GameEvents.snapshot_received.connect(_on_snapshot_received)
	GameEvents.changes_received.connect(_on_changes_received)


## Binds the view to `game`, the owner of the bridge, before the first snapshot.
func setup(game: Main) -> void:
	_game = game
	var rules: Dictionary = game.content.rules
	var columns: int = rules.get("grid_columns", 0)
	var floors: int = rules.get("grid_floors", 0)
	_grid_size = Vector2i(columns, floors)
	queue_redraw()


## Rectangle of the whole grid, in pixels.
func grid_rect() -> Rect2:
	return Rect2(Vector2.ZERO, Vector2(_grid_size) * CELL)


## Rectangle that the camera may show: the grid, the sky above it, the outside of the airlock
## and a margin.
func view_bounds() -> Rect2:
	return grid_rect().grow_individual(OUTSIDE_WIDTH, SKY_HEIGHT, MARGIN, MARGIN)


## Top-left corner of the first view: a strip of sky above the entrance and the way out on its
## left.
func start_corner() -> Vector2:
	return Vector2(-CELL.x * 2.5, -CELL.y * 0.75)


## Height of the ground at `x`: the top of the shelter, or the lower ground outside the airlock.
func ground_at(x: float) -> float:
	return OUTSIDE_GROUND if x < 0.0 else -SURFACE_HEIGHT


## View of room `room_id`, or `null`.
func room_view(room_id: int) -> RoomView:
	return _rooms.get(room_id)


## Number of rooms shown.
func room_count() -> int:
	return _rooms.size()


## Number of elevators shown.
func elevator_count() -> int:
	return _elevators.size()


## Identifier of the room under `point` (local coordinates), or `-1`.
func room_at(point: Vector2) -> int:
	for view: RoomView in _rooms.values():
		if view.contains(point):
			return view.room_id
	return -1


## Shows the valid places `cells` of a building `width` cells wide; clicks then choose a place.
func show_placements(cells: Array, width: int) -> void:
	_placement.show_cells(cells, width, CELL)


## Ends the placement.
func hide_placements() -> void:
	_placement.clear()


## `true` while valid places are shown.
func is_placing() -> bool:
	return _placement.visible


## Number of valid places shown.
func placement_count() -> int:
	return _placement.cell_count()


## Reports a click at `point` (local coordinates): on a valid place during a placement, else on
## a room, if any.
func click_at(point: Vector2) -> void:
	if is_placing():
		var cell: Dictionary = _placement.cell_at(point)
		if not cell.is_empty():
			placement_chosen.emit(cell)
		return
	var room_id: int = room_at(point)
	if room_id >= 0:
		room_clicked.emit(room_id)


func _draw() -> void:
	var grid: Rect2 = grid_rect()
	var left: float = grid.position.x - MARGIN * 4.0
	var right: float = grid.end.x + MARGIN * 4.0
	_draw_sky(left, right)
	_draw_ground(grid, left, right)


## Evening sky with far hills above the surface; on the left of the grid it goes down to the
## ground outside.
func _draw_sky(left: float, right: float) -> void:
	var top: float = -SKY_HEIGHT * 3.0
	var low: float = OUTSIDE_GROUND
	var corners: PackedVector2Array = [
		Vector2(left, top),
		Vector2(right, top),
		Vector2(right, 0),
		Vector2(0, 0),
		Vector2(0, low),
		Vector2(left, low),
	]
	draw_polygon(
		corners, PackedColorArray([SKY, SKY, SKY_LOW, SKY_LOW, SKY_LOW, SKY_LOW.darkened(0.15)])
	)
	var hills: PackedVector2Array = [Vector2(left, low)]
	var x: float = left
	var index: int = 0
	while x < right:
		hills.append(Vector2(x, -36.0 - 34.0 * absf(sin(index * 1.7))))
		x += 140.0
		index += 1
	hills.append(Vector2(right, -40.0))
	hills.append(Vector2(right, 0))
	hills.append(Vector2(0, 0))
	hills.append(Vector2(0, low))
	draw_colored_polygon(hills, HILLS)


## The rock below the surface, darker with depth, with pebbles (fixed pattern).
func _draw_ground(grid: Rect2, left: float, right: float) -> void:
	var bottom: float = grid.end.y + MARGIN * 4.0
	var low: float = OUTSIDE_GROUND
	var corners: PackedVector2Array = [
		Vector2(left, low),
		Vector2(0, low),
		Vector2(0, 0),
		Vector2(right, 0),
		Vector2(right, bottom),
		Vector2(left, bottom),
	]
	var color_low: Color = GROUND.lerp(GROUND_DEEP, low / bottom)
	draw_polygon(
		corners, PackedColorArray([color_low, color_low, GROUND, GROUND, GROUND_DEEP, GROUND_DEEP])
	)
	for band: Rect2 in [
		Rect2(0, -SURFACE_HEIGHT, right, SURFACE_HEIGHT), Rect2(left, low, -left, SURFACE_HEIGHT)
	]:
		draw_rect(band, SURFACE)
		draw_rect(Rect2(band.position, Vector2(band.size.x, 3.0)), SURFACE.lightened(0.25))
	for floor_index: int in range(1, _grid_size.y + 1):
		var y: float = floor_index * CELL.y
		draw_line(Vector2(grid.position.x, y), Vector2(grid.end.x, y), GROUND_LINE, 2.0)
	var random: RandomNumberGenerator = RandomNumberGenerator.new()
	random.seed = 1
	for index: int in 500:
		var at: Vector2 = Vector2(random.randf_range(left, right), random.randf_range(8.0, bottom))
		var radius: float = random.randf_range(2.0, 6.0)
		if at.x >= 0.0 or at.y > low + SURFACE_HEIGHT + 8.0:
			draw_circle(at, radius, PEBBLE)


func _on_snapshot_received(snapshot: Dictionary) -> void:
	for view: Node in _rooms.values() + _elevators.values():
		view.queue_free()
	_rooms.clear()
	_elevators.clear()
	_update(snapshot, true)


func _on_changes_received(changes: Dictionary) -> void:
	_update(changes, false)


func _update(changes: Dictionary, full: bool) -> void:
	if _game == null:
		return
	for room: Dictionary in changes.get("rooms", []):
		var room_id: int = room.get("id", 0)
		var is_new: bool = not _rooms.has(room_id)
		var view: RoomView = _room_view_for(room_id)
		view.show_room(room, _game.content, CELL)
		if view.changed_structure(room) or is_new and not full:
			view.play_build_effect()
	for id: int in changes.get("removed_rooms", []):
		_remove(_rooms, id)
	for elevator: Dictionary in changes.get("elevators", []):
		var elevator_id: int = elevator.get("id", 0)
		_elevator_view_for(elevator_id).show_elevator(elevator, CELL)
	for id: int in changes.get("removed_elevators", []):
		_remove(_elevators, id)
	_show_progress()
	rooms_updated.emit(changes, full)


func _show_progress() -> void:
	var progress: Dictionary = _game.store.progress
	for view: RoomView in _rooms.values():
		var entry: Dictionary = progress.get(view.room_id, _craft_progress(view.room_id))
		var cycle: int = entry.get("cycle_ms", 0)
		if cycle <= 0:
			view.set_progress(-1.0)
		else:
			var elapsed: int = entry.get("elapsed_ms", 0)
			view.set_progress(float(elapsed) / cycle)


## Progress of the craft of room `id`, `{}` without one or once it waits to be collected.
func _craft_progress(id: int) -> Dictionary:
	var room: Dictionary = _game.store.rooms.get(id, {})
	var craft: Variant = room.get("craft")
	if not craft is Dictionary:
		return {}
	var made: Dictionary = craft
	if made.get("ready", false):
		return {}
	return _game.store.crafts.get(id, {})


func _room_view_for(id: int) -> RoomView:
	if not _rooms.has(id):
		var view: RoomView = RoomView.new()
		view.name = "Room%d" % id
		_room_layer.add_child(view)
		_rooms[id] = view
	return _rooms[id]


func _elevator_view_for(id: int) -> ElevatorView:
	if not _elevators.has(id):
		var view: ElevatorView = ElevatorView.new()
		view.with_cabin = false
		view.name = "Elevator%d" % id
		_elevator_layer.add_child(view)
		_elevators[id] = view
	return _elevators[id]


func _remove(views: Dictionary, id: int) -> void:
	var view: Node = views.get(id)
	if view != null:
		view.queue_free()
	views.erase(id)
