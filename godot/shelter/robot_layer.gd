class_name RobotLayer
extends Node2D
## The service robots on the floor they serve (docs/ROADMAP.md T5.17). They go back and forth
## along the rooms of the floor: a display effect only, without effect on the game.

const SIZE: float = 36.0
const FLOOR_OFFSET: float = 12.0
## Pixels per second.
const SPEED: float = 28.0

var _game: Main
var _shelter: ShelterView
## Per robot identifier, its sprite.
var _sprites: Dictionary = {}
## Per robot identifier, `[left, right, direction]` of its walk.
var _walks: Dictionary = {}


## Binds the layer to `game` and to the view of the rooms, which it follows.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	shelter.rooms_updated.connect(_on_rooms_updated)
	set_process(false)


## Sprite of the robot `id`, or `null` if it serves no floor (for the tests).
func sprite_of(id: int) -> Sprite2D:
	return _sprites.get(id)


## Number of robots shown.
func shown_count() -> int:
	return _sprites.size()


func _process(delta: float) -> void:
	for id: int in _sprites:
		var sprite: Sprite2D = _sprites[id]
		var walk: Array = _walks[id]
		var left: float = walk[0]
		var right: float = walk[1]
		var direction: float = walk[2]
		sprite.position.x = clampf(sprite.position.x + direction * SPEED * delta, left, right)
		if sprite.position.x >= right or sprite.position.x <= left:
			walk[2] = 1.0 if sprite.position.x <= left else -1.0
			sprite.flip_h = walk[2] < 0.0


func _on_rooms_updated(changes: Dictionary, full: bool) -> void:
	var changed: bool = full
	for key: String in ["robots", "removed_robots", "rooms", "removed_rooms"]:
		var entries: Array = changes.get(key, [])
		changed = changed or not entries.is_empty()
	if changed:
		_place_robots()


func _place_robots() -> void:
	var shown: Dictionary = {}
	for id: int in _game.store.robots:
		var robot: Dictionary = _game.store.robots[id]
		if robot.get("place", "") != "floor":
			continue
		shown[id] = true
		_place(id, robot)
	for id: int in _sprites.keys():
		if not shown.has(id):
			var old: Sprite2D = _sprites[id]
			old.queue_free()
			_sprites.erase(id)
			_walks.erase(id)
	set_process(not _sprites.is_empty() and not Motion.reduced)


func _place(id: int, robot: Dictionary) -> void:
	var floor_index: int = robot.get("floor", 0)
	var span: Vector2 = _span_of(floor_index)
	var sprite: Sprite2D = _sprites.get(id)
	if sprite == null:
		var def_id: String = robot.get("def", "")
		sprite = _new_sprite(def_id)
		sprite.position.x = (span.x + span.y) / 2.0
		_sprites[id] = sprite
		_walks[id] = [0.0, 0.0, 1.0]
	sprite.position.x = clampf(sprite.position.x, span.x, span.y)
	sprite.position.y = (floor_index + 1) * ShelterView.CELL.y - FLOOR_OFFSET - SIZE / 2.0
	_walks[id][0] = span.x
	_walks[id][1] = span.y


func _new_sprite(def_id: String) -> Sprite2D:
	var def: Dictionary = _game.content.def_of("robots", def_id)
	var sprite: Sprite2D = Sprite2D.new()
	var pack: String = def.get("pack", "")
	sprite.texture = _game.content.texture(pack, Content.asset_path(def, "sprite"))
	if sprite.texture != null:
		sprite.scale = Vector2.ONE * (SIZE / sprite.texture.get_width())
	add_child(sprite)
	return sprite


## Left and right ends of the walk on a floor: its rooms, or the whole grid if it has none.
func _span_of(floor_index: int) -> Vector2:
	var left: float = INF
	var right: float = -INF
	for room: Dictionary in _game.store.rooms.values():
		if room.get("floor", -1) != floor_index:
			continue
		var room_id: int = room.get("id", -1)
		var view: RoomView = _shelter.room_view(room_id)
		if view != null:
			left = minf(left, view.position.x)
			right = maxf(right, view.position.x + view.size.x)
	if left > right:
		var grid: Rect2 = _shelter.grid_rect()
		left = grid.position.x
		right = grid.end.x
	return Vector2(left + SIZE / 2.0, right - SIZE / 2.0)
