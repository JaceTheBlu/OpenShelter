class_name IncidentView
extends Node2D
## Incident in one room (docs/ROADMAP.md T1.25, T1.43): the animated effect of its type
## (`IncidentEffect`), the effect sprite of its type as a badge, a health bar (`health` /
## `max_health`) and, for raiders at the door, the health of the door (`raid.door` /
## `raid.door_max`).
##
## Sound hook: the `sound` asset of the incident type is played in a loop by `player` while
## the incident lasts. No pack has sounds yet: `sound_path` is then empty and nothing plays.

const BAR_HEIGHT: float = 8.0
const BAR_BACK: Color = Color(0.0, 0.0, 0.0, 0.6)
const HEALTH_COLOR: Color = Color(1.0, 0.36, 0.3)
const DOOR_COLOR: Color = Color(0.75, 0.75, 0.8)
const PULSE: float = 0.6
const BADGE_SCALE: float = 0.6

## Room of the incident.
var room_id: int = -1
## Incident type shown.
var def_id: String = ""
## Path of the sound of the type in its pack (empty: no sound).
var sound_path: String = ""
## Plays the sound of the type (hook; no stream when the pack has no sound).
var player: AudioStreamPlayer2D = AudioStreamPlayer2D.new()

var _size: Vector2 = Vector2.ZERO
var _health: float = 0.0
var _door: float = -1.0
var _effect: Sprite2D = Sprite2D.new()
var _animation: IncidentEffect = IncidentEffect.new()
var _tween: Tween


func _init() -> void:
	_effect.centered = true
	_animation.show_behind_parent = true
	add_child(_animation)
	add_child(_effect)
	player.bus = &"Effects"
	add_child(player)


func _ready() -> void:
	_tween = create_tween().set_loops()
	_tween.tween_property(_effect, "modulate:a", 0.55, PULSE)
	_tween.tween_property(_effect, "modulate:a", 1.0, PULSE)


## Shows `incident` (an `Incident` of the snapshot) over the room `room` (`RoomView`).
func show_incident(incident: Dictionary, room: RoomView, content: Content) -> void:
	room_id = incident.get("room", -1)
	position = room.position
	_size = room.size
	var def: String = incident.get("def", "")
	if def != def_id:
		def_id = def
		_load_assets(content.def_of("incidents", def), content)
	_effect.position = Vector2(_size.x / 2.0, _size.y * 0.3)
	_animation.show_style(IncidentStyle.of(content.def_of("incidents", def)), _size)
	var health: float = incident.get("health", 0.0)
	var max_health: float = incident.get("max_health", 0.0)
	_health = health / max_health if max_health > 0.0 else 0.0
	_door = -1.0
	var at_door: bool = incident.get("at_door", false)
	var raid: Variant = incident.get("raid")
	if at_door and raid is Dictionary:
		var details: Dictionary = raid
		var door: float = details.get("door", 0.0)
		var door_max: float = details.get("door_max", 0.0)
		_door = door / door_max if door_max > 0.0 else 0.0
	queue_redraw()


## Stops the effects, the view going back to the pool of its layer.
func release() -> void:
	def_id = ""
	room_id = -1
	_animation.show_style("", Vector2.ZERO)
	player.stop()
	player.stream = null
	hide()


## Animated effect (for the tests).
func effect() -> IncidentEffect:
	return _animation


## Health shown, from 0 to 1 (for the tests).
func health_ratio() -> float:
	return _health


## Health of the door shown, from 0 to 1, or `-1` when no door is attacked (for the tests).
func door_ratio() -> float:
	return _door


func _load_assets(def: Dictionary, content: Content) -> void:
	var pack: String = def.get("pack", "")
	var texture: Texture2D = content.texture(pack, Content.asset_path(def, "effect"))
	_effect.texture = texture
	if texture != null:
		var scale_factor: float = minf(
			_size.x / texture.get_width(), _size.y / texture.get_height()
		)
		_effect.scale = Vector2.ONE * minf(scale_factor, BADGE_SCALE)
	sound_path = Content.asset_path(def, "sound")
	player.stream = content.sound(pack, sound_path)
	if player.stream != null:
		player.play()


func _draw() -> void:
	var bar: Rect2 = Rect2(Vector2(8, _size.y - 28), Vector2(_size.x - 16, BAR_HEIGHT))
	draw_rect(bar, BAR_BACK)
	draw_rect(Rect2(bar.position, Vector2(bar.size.x * _health, bar.size.y)), HEALTH_COLOR)
	if _door >= 0.0:
		var door: Rect2 = Rect2(Vector2(8, 30), Vector2(_size.x - 16, BAR_HEIGHT))
		draw_rect(door, BAR_BACK)
		draw_rect(Rect2(door.position, Vector2(door.size.x * _door, door.size.y)), DOOR_COLOR)
