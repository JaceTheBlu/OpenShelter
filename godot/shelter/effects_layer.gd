class_name EffectsLayer
extends Node2D
## Short effects of the game events over the shelter (T1.42, T1.43): the numbers that float up
## from a collected room and a burst of glitter, and the events of the residents (T2.16).
## Labels and emitters are pooled
## (docs/PERFORMANCE.md § 6). Effects of rooms off screen are not played.

const RISE: float = 56.0
const DURATION: float = 1.3
const AMOUNT: Color = Color(0.62, 1.0, 0.66)
const BONUS: Color = Color(1.0, 0.84, 0.35)
const FONT_SIZE: int = 26
const GLITTER_POOL: int = 4
const COUPLE_LIFT: float = 36.0

var _game: Main
var _shelter: ShelterView
var _pool: Array[Label] = []
var _shown: Array[String] = []
var _glitter: Array[CPUParticles2D] = []
var _next_glitter: int = 0
var _hearts: CPUParticles2D


## Binds the layer to `game` and to the view of the rooms.
func setup(game: Main, shelter: ShelterView) -> void:
	_game = game
	_shelter = shelter
	GameEvents.sim_event_received.connect(_on_sim_event)


## Texts of the numbers floating at the moment (for the tests).
func floating_texts() -> Array[String]:
	return _shown


## Number of labels ever created (for the tests).
func label_count() -> int:
	return get_children().filter(func(node: Node) -> bool: return node is Label).size()


## Number of glitter emitters ever created (for the tests).
func glitter_count() -> int:
	return _glitter.size()


## A burst of glitter at `at`, reusing the oldest emitter once `GLITTER_POOL` exist.
func sparkle(at: Vector2) -> void:
	if _glitter.size() < GLITTER_POOL:
		var created: CPUParticles2D = Particles.glitter()
		add_child(created)
		_glitter.append(created)
		_next_glitter = _glitter.size() - 1
	var emitter: CPUParticles2D = _glitter[_next_glitter]
	_next_glitter = (_next_glitter + 1) % GLITTER_POOL
	emitter.position = at
	emitter.restart()


## Number of hearts bursts played (for the tests).
func heart_bursts() -> int:
	return 0 if _hearts == null else _hearts.get_meta("bursts", 0)


## Floats `text` in `color` up from `at` (coordinates of the shelter).
func float_text(text: String, at: Vector2, color: Color) -> void:
	var label: Label = _take_label()
	label.text = text
	label.add_theme_color_override("font_color", color)
	label.reset_size()
	label.position = at - label.size / 2.0
	label.modulate.a = 1.0
	label.show()
	_shown.append(text)
	var tween: Tween = label.create_tween().set_parallel(true)
	tween.tween_property(label, "position:y", label.position.y - RISE, DURATION).set_ease(
		Tween.EASE_OUT
	)
	tween.tween_property(label, "modulate:a", 0.0, DURATION * 0.4).set_delay(DURATION * 0.6)
	tween.chain().tween_callback(_give_back.bind(label))


## `true` if the point `at` (coordinates of the shelter) is on the screen.
func is_on_screen(at: Vector2) -> bool:
	var on_screen: Vector2 = get_viewport_transform() * _shelter.to_global(at)
	return get_viewport_rect().grow(64.0).has_point(on_screen)


func _take_label() -> Label:
	if not _pool.is_empty():
		return _pool.pop_back()
	var label: Label = Label.new()
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_font_size_override("font_size", FONT_SIZE)
	label.add_theme_color_override("font_outline_color", Color.BLACK)
	label.add_theme_constant_override("outline_size", 8)
	add_child(label)
	return label


func _give_back(label: Label) -> void:
	_shown.erase(label.text)
	label.hide()
	_pool.append(label)


func _on_sim_event(event: Dictionary) -> void:
	if event.get("type", "") == "couple_formed":
		_celebrate(event)
	if event.get("type", "") != "production_collected":
		_show_resident_event(event)
		return
	var room_id: int = event.get("room", -1)
	var room: RoomView = _shelter.room_view(room_id)
	if room == null:
		return
	var center: Vector2 = room.position + room.size / 2.0
	if not is_on_screen(center):
		return
	sparkle(center)
	var resource_id: String = event.get("resource", "")
	var resource: String = _game.content.display_name(_game.content.resource_def(resource_id))
	# Quantities of an event stay in thousandths (docs/ARCHITECTURE.md § 6).
	var amount: int = event.get("amount", 0)
	var bonus: int = event.get("bonus", 0)
	var units: String = NumberFormat.integer(floori(amount / 1000.0))
	float_text("+%s %s" % [units, resource], center, AMOUNT)
	if bonus > 0:
		var currency: String = _game.content.rules.get("currency", "")
		var currency_name: String = _game.content.display_name(_game.content.resource_def(currency))
		var extra: String = NumberFormat.integer(floori(bonus / 1000.0))
		var text: String = "+%s %s" % [extra, currency_name]
		float_text(text, center + Vector2(0, 30), BONUS)


## The new couple hops, in a burst of hearts (R.14).
func _celebrate(event: Dictionary) -> void:
	var room_id: int = event.get("room", -1)
	var room: RoomView = _shelter.room_view(room_id)
	if room == null or not is_on_screen(room.position + room.size / 2.0):
		return
	for key: String in ["female", "male"]:
		var resident: int = event.get(key, -1)
		var view: ResidentView = _game.residents().resident_view(resident)
		if view != null and view.visible:
			view.react()
	if _hearts == null:
		_hearts = Particles.hearts()
		add_child(_hearts)
	_hearts.position = room.position + Vector2(room.size.x / 2.0, room.size.y - 50.0)
	_hearts.set_meta("bursts", heart_bursts() + 1)
	_hearts.restart()


## Floats the text of an event of a resident (`EventText`) over it, or over its room.
func _show_resident_event(event: Dictionary) -> void:
	var text: String = EventText.floating(_game.content, event)
	if text.is_empty():
		return
	var at: Vector2 = _event_position(event)
	if at == Vector2.INF or not is_on_screen(at):
		return
	sparkle(at)
	# The couple and the pregnancy come at once: the couple is written higher.
	if event.get("type", "") == "couple_formed":
		at.y -= COUPLE_LIFT
	float_text(text, at, BONUS)


## Where an event happens: over the resident, else in its room, else at the entrance;
## `Vector2.INF` if none is shown.
func _event_position(event: Dictionary) -> Vector2:
	var id: int = event.get("resident", -1)
	var view: ResidentView = _game.residents().resident_view(id)
	if view != null and view.visible:
		return view.position + Vector2(0, -ResidentView.BODY_SIZE.y * 1.5)
	var room_id: int = event.get("room", _entrance_id())
	var room: RoomView = _shelter.room_view(room_id)
	return Vector2.INF if room == null else room.position + room.size / 2.0


func _entrance_id() -> int:
	for room: Dictionary in _game.store.rooms.values():
		var def_id: String = room.get("def", "")
		if _game.content.room_def(def_id).get("category", "") == "entrance":
			return room.get("id", -1)
	return -1
