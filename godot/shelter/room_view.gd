class_name RoomView
extends Node2D
## One room of the cross-section view, bound to a room identifier (docs/ARCHITECTURE.md § 7).
##
## Draws the sprite of the room type at its level and width, in the look of its theme (T3.12; a
## plain rectangle if the pack has none), its name, its residents, the progress of its cycle or
## craft and markers for a ready production or craft, or a disabled room. Every value comes from
## the snapshot: it computes no rule.

const BACKGROUND: Color = Color(0.16, 0.18, 0.23)
const BORDER: Color = Color(0.05, 0.06, 0.07)
const TEXT_COLOR: Color = Color(1.0, 1.0, 1.0)
const TEXT_OUTLINE: Color = Color(0.0, 0.0, 0.0)
const READY_COLOR: Color = Color(0.98, 0.82, 0.25)
const PROGRESS_COLOR: Color = Color(0.36, 0.8, 0.45)
const PROGRESS_BACK: Color = Color(0.0, 0.0, 0.0, 0.55)
const UNPOWERED_SHADE: Color = Color(0.0, 0.0, 0.05, 0.6)
const PADDING: float = 6.0
const PROGRESS_HEIGHT: float = 6.0
## Top of the name plate and width kept for the count of residents, in pixels.
const PLATE_TOP: float = 13.0
const COUNT_WIDTH: float = 36.0
## Speed of the smoothed progress bar, in bar lengths per second.
const PROGRESS_SPEED: float = 0.6
## Beat of the ready marker.
const PULSE_SCALE: float = 1.25
const PULSE_HALF: float = 0.45
const FONT_SIZE: int = 15
## Smallest size of a long room name.
const MIN_FONT_SIZE: int = 9
const PLATE_COLOR: Color = Color(0.05, 0.07, 0.1, 0.72)

## Identifier of the room shown.
var room_id: int = 0
## Size of the room in pixels.
var size: Vector2 = Vector2.ZERO
## Def, level and modules of the sprite shown, to reload it only when they change.
var _sprite_key: String = ""
var _progress: float = -1.0
## Ratio drawn, which follows `_progress` smoothly (T1.42).
var _shown_progress: float = 0.0
## Level and modules shown (`0`: nothing yet), to animate a change.
var _built: Vector2i = Vector2i.ZERO

var _sprite: Sprite2D = Sprite2D.new()
var _name_label: Label = Label.new()
var _plate: Panel = Panel.new()
var _count_label: Label = Label.new()
var _progress_back: ColorRect = ColorRect.new()
var _progress_fill: ColorRect = ColorRect.new()
var _ready_marker: ReadyMarkers = ReadyMarkers.new(READY_COLOR, BORDER)
var _unpowered: ColorRect = ColorRect.new()
## Badge shown while a resident is dragged over the room (T1.30); hidden otherwise.
var _hint: Label = Label.new()
var _hint_box: PanelContainer = PanelContainer.new()
var _frame: Panel = Panel.new()
var _frame_style: StyleBoxFlat = StyleBoxFlat.new()
var _notifier: VisibleOnScreenNotifier2D = VisibleOnScreenNotifier2D.new()
var _effect: BuildEffect
var _ambience: RoomAmbience = RoomAmbience.new()
var _marks: RoomMarks = RoomMarks.new()
var _pulse: Tween
var _off_screen: bool = false
## How much this room dims at night, and how dark the night is.
var _dimming: float = 0.0
var _night: float = 0.0


func _init() -> void:
	_sprite.centered = false
	add_child(_sprite)
	_unpowered.color = UNPOWERED_SHADE
	_unpowered.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_unpowered)
	add_child(_ambience)
	_plate.add_theme_stylebox_override("panel", UiStyle.flat(PLATE_COLOR, 6))
	_plate.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_plate)
	for label: Label in [_name_label, _count_label]:
		label.add_theme_font_size_override("font_size", FONT_SIZE)
		label.add_theme_color_override("font_color", TEXT_COLOR)
		label.add_theme_color_override("font_outline_color", TEXT_OUTLINE)
		label.add_theme_constant_override("outline_size", 3)
		label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(label)
	_count_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_name_label.clip_text = true
	_name_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_progress_back.color = PROGRESS_BACK
	_progress_fill.color = PROGRESS_COLOR
	for rect: ColorRect in [_progress_back, _progress_fill]:
		rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(rect)
	_ready_marker.visible = false
	add_child(_ready_marker)
	add_child(_marks)
	_hint.add_theme_font_size_override("font_size", FONT_SIZE + 4)
	_hint.add_theme_color_override("font_outline_color", TEXT_OUTLINE)
	_hint.add_theme_constant_override("outline_size", 6)
	_hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_hint.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var badge: StyleBoxFlat = StyleBoxFlat.new()
	badge.bg_color = Color(0.0, 0.0, 0.0, 0.8)
	badge.set_corner_radius_all(6)
	badge.set_content_margin_all(4)
	_hint_box.add_theme_stylebox_override("panel", badge)
	_hint_box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_hint_box.visible = false
	_hint_box.add_child(_hint)
	_frame_style.bg_color = Color(1.0, 1.0, 1.0, 0.08)
	_frame_style.set_border_width_all(5)
	_frame.add_theme_stylebox_override("panel", _frame_style)
	_frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_frame.visible = false
	add_child(_frame)
	add_child(_hint_box)
	_notifier.screen_entered.connect(_on_screen_changed.bind(true))
	_notifier.screen_exited.connect(_on_screen_changed.bind(false))
	add_child(_notifier)
	set_process(false)


## Shows `room` (a `Salle` dictionary of the snapshot) with the definitions of `content`,
## `cell` being the size of one grid cell in pixels.
func show_room(room: Dictionary, content: Content, cell: Vector2) -> void:
	room_id = room.get("id", 0)
	var column: int = room.get("column", 0)
	var floor_index: int = room.get("floor", 0)
	var width: int = room.get("width", 1)
	position = Vector2(column * cell.x, floor_index * cell.y)
	size = Vector2(width * cell.x, cell.y)
	_show_sprite(room, content)
	_notifier.rect = Rect2(Vector2.ZERO, size)
	var def_id: String = room.get("def", "")
	var def: Dictionary = content.room_def(def_id)
	var level: int = room.get("level", 1)
	_name_label.text = tr("ui.room.name_level") % [content.display_name(def), level]
	_show_count(room)
	_layout()
	var state: String = room.get("state", "idle")
	var powered: bool = room.get("powered", true)
	var craft: Variant = room.get("craft")
	var crafted: bool = ItemFormat.is_craft_ready(craft)
	var ready_to_collect: bool = (state == "ready" and not content.is_radio(def_id)) or crafted
	_ready_marker.visible = ready_to_collect
	var waiting: bool = state == "ready" and content.is_radio(def_id)
	_marks.show_marks(size, room.get("courtship") != null, waiting)
	_unpowered.visible = not powered
	var tint: Color = RoomAmbience.tint_of(def)
	_dimming = RoomAmbience.dimming_of(def)
	_ambience.show_state(size, powered, tint, ready_to_collect, _unpowered)
	_ambience.show_night(_night * _dimming)
	_show_pulse(ready_to_collect)
	var icons: Array[Texture2D] = _ready_icons(def, craft if crafted else null, content)
	_ready_marker.show_icons(icons, size / 2.0)
	if state != "producing" and not craft is Dictionary:
		set_progress(-1.0)


## Shows the night of the surface, from 0 (day) to 1: the rooms that sleep dim.
func set_night(night: float) -> void:
	_night = night
	_ambience.show_night(night * _dimming)


## Icons of what waits: the craft, else every resource of the production.
func _ready_icons(def: Dictionary, craft: Variant, content: Content) -> Array[Texture2D]:
	var icons: Array[Texture2D] = []
	if craft is Dictionary:
		var made: Dictionary = craft
		var recipe: String = made.get("recipe", "")
		# A theme has no icon: the marker stays plain.
		icons.append(content.icon(content.equipment.result_of(recipe)))
		return icons
	var production: Variant = def.get("production")
	if not production is Dictionary:
		return icons
	var details: Dictionary = production
	var outputs: Array = [details]
	var more: Array = details.get("extra_outputs", [])
	outputs.append_array(more)
	for output: Dictionary in outputs:
		icons.append(content.icon(content.resource_def(str(output.get("resource", "")))))
	return icons


## Badges of the ready marker (for the tests).
func ready_badges() -> int:
	return _ready_marker.count()


## Effects of the state of the room (for the tests).
func ambience() -> RoomAmbience:
	return _ambience


## `true` while the ready marker beats.
func is_pulsing() -> bool:
	return _pulse != null and _pulse.is_running()


## Notes the level and width of `room` and returns `true` if they changed (not the first time).
func changed_structure(room: Dictionary) -> bool:
	var level: int = room.get("level", 1)
	var modules: int = room.get("modules", 1)
	var structure: Vector2i = Vector2i(level, modules)
	var changed: bool = _built != Vector2i.ZERO and structure != _built
	_built = structure
	return changed


## Shows the progress of the cycle, from 0 to 1; a negative value hides the bar.
func set_progress(ratio: float) -> void:
	if is_equal_approx(ratio, _progress):
		return
	# A new cycle (or no cycle) is shown at once, a progress smoothly.
	var smooth: bool = _progress >= 0.0 and ratio > _progress and not Motion.reduced
	_progress = ratio
	_progress_back.visible = ratio >= 0.0
	_progress_fill.visible = ratio >= 0.0
	if not smooth:
		_shown_progress = clampf(ratio, 0.0, 1.0)
		_fill_progress()
	set_process(smooth)


## Plays the construction or upgrade effect over the room.
func play_build_effect() -> void:
	if _effect != null and is_instance_valid(_effect):
		_effect.queue_free()
	_effect = BuildEffect.new(size)
	add_child(_effect)


## `true` while the construction or upgrade effect is shown.
func is_building() -> bool:
	return _effect != null and is_instance_valid(_effect) and not _effect.is_queued_for_deletion()


## Frames the room in `color` with the badge `text` (a resident dragged over it, T1.30).
func set_drop_hint(text: String, color: Color) -> void:
	_hint.text = text
	_hint_box.visible = not text.is_empty()
	_hint.add_theme_color_override("font_color", color)
	_frame_style.border_color = color
	_frame.visible = true
	_layout()


## Removes the frame and the badge of `set_drop_hint`.
func clear_drop_hint() -> void:
	_hint_box.visible = false
	_frame.visible = false


## Text of the drop badge, `""` when hidden (for the tests).
func drop_hint() -> String:
	return _hint.text if _hint_box.visible else ""


## Heart and waiting badge of the room (for the tests).
func marks() -> RoomMarks:
	return _marks


## `true` if `point` (in the coordinates of the parent) is inside the room.
func contains(point: Vector2) -> bool:
	return Rect2(position, size).has_point(point)


## `true` if the ready marker is shown (a production waits for its collection).
func is_ready_shown() -> bool:
	return _ready_marker.visible


## Text of the name label (for the tests).
func title() -> String:
	return _name_label.text


func _process(delta: float) -> void:
	_shown_progress = move_toward(_shown_progress, _progress, delta * PROGRESS_SPEED)
	_fill_progress()
	if is_equal_approx(_shown_progress, _progress):
		set_process(false)


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BACKGROUND)
	draw_rect(Rect2(Vector2.ZERO, size), BORDER, false, 2.0)


func _fill_progress() -> void:
	_progress_fill.size.x = (size.x - 2.0 * PADDING) * _shown_progress


## The ready marker beats to call for a collection (not in reduced mode).
func _show_pulse(ready_to_collect: bool) -> void:
	var beat: bool = ready_to_collect and not Motion.reduced and not _off_screen
	if beat == is_pulsing():
		return
	if not beat:
		if _pulse != null:
			_pulse.kill()
		_ready_marker.scale = Vector2.ONE
		return
	_pulse = create_tween().set_loops().set_trans(Tween.TRANS_SINE)
	_pulse.tween_property(_ready_marker, "scale", Vector2.ONE * PULSE_SCALE, PULSE_HALF)
	_pulse.tween_property(_ready_marker, "scale", Vector2.ONE, PULSE_HALF)


## Off screen, nothing is animated (docs/PERFORMANCE.md § 6).
func _on_screen_changed(on_screen: bool) -> void:
	_off_screen = not on_screen
	_show_pulse(_ready_marker.visible)
	if not on_screen:
		_shown_progress = clampf(_progress, 0.0, 1.0)
		_fill_progress()
		set_process(false)


func _show_sprite(room: Dictionary, content: Content) -> void:
	var def_id: String = room.get("def", "")
	var level: int = room.get("level", 1)
	var modules: int = room.get("modules", 1)
	var themed: Variant = room.get("theme")
	var theme: String = themed if themed is String else ""
	var key: String = "%s/%d/%d/%s" % [def_id, level, modules, theme]
	if key == _sprite_key:
		return
	_sprite_key = key
	_sprite.texture = content.room_texture(def_id, level, modules, theme)
	queue_redraw()


func _show_count(room: Dictionary) -> void:
	var residents: Array = room.get("residents", [])
	var capacity: Variant = room.get("capacity")
	if capacity == null:
		_count_label.text = str(residents.size())
	else:
		_count_label.text = tr("ui.room.residents_count") % [residents.size(), capacity]


func _layout() -> void:
	if _sprite.texture != null:
		_sprite.scale = size / _sprite.texture.get_size()
	_unpowered.size = size
	_layout_plate()
	var bar_y: float = size.y - PADDING - PROGRESS_HEIGHT
	_progress_back.position = Vector2(PADDING, bar_y)
	_progress_back.size = Vector2(size.x - 2.0 * PADDING, PROGRESS_HEIGHT)
	_progress_fill.position = _progress_back.position
	_progress_fill.size.y = PROGRESS_HEIGHT
	_fill_progress()
	_frame.position = Vector2.ZERO
	_frame.size = size
	_hint_box.reset_size()
	_hint_box.position = Vector2((size.x - _hint_box.size.x) / 2.0, PLATE_TOP + 2.0 * FONT_SIZE)
	queue_redraw()


## The name plate under the ceiling: name on the left, residents on the right.
func _layout_plate() -> void:
	var height: float = FONT_SIZE + 7
	var top: float = PLATE_TOP
	_plate.position = Vector2(PADDING, top)
	_plate.size = Vector2(size.x - 2.0 * PADDING, height)
	_count_label.size = Vector2(COUNT_WIDTH, height)
	_count_label.position = Vector2(size.x - PADDING - COUNT_WIDTH - 4.0, top - 1.0)
	_name_label.position = Vector2(PADDING + 6.0, top - 1.0)
	_name_label.size = Vector2(size.x - 2.0 * PADDING - COUNT_WIDTH - 10.0, height)
	_fit_name()


## A long name is written smaller rather than cut (English and French names differ in length).
func _fit_name() -> void:
	var font: Font = _name_label.get_theme_font("font")
	var needed: float = (
		font.get_string_size(_name_label.text, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE).x
	)
	var fit: int = FONT_SIZE
	if needed > _name_label.size.x and needed > 0.0:
		fit = maxi(floori(FONT_SIZE * _name_label.size.x / needed), MIN_FONT_SIZE)
	_name_label.add_theme_font_size_override("font_size", fit)


## `true` if the name of the room is written whole (for the tests).
func is_name_whole() -> bool:
	var font: Font = _name_label.get_theme_font("font")
	var font_size: int = _name_label.get_theme_font_size("font_size")
	var needed: float = (
		font.get_string_size(_name_label.text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	)
	return needed <= _name_label.size.x
