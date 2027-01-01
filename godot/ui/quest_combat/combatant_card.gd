class_name CombatantCard
extends PanelContainer
## The card of a fighter of a quest: picture, name, health, next attack. A hit flashes it and
## floats the damage; an attack makes it jump.

const HEALTH_SIZE: Vector2 = Vector2(0, 14)
const ATTACK_SIZE: Vector2 = Vector2(0, 5)
const HIT: Color = Color(1.0, 0.35, 0.3)
const FLASH: float = 0.35
const LUNGE: float = 1.08

var _column: VBoxContainer = VBoxContainer.new()
## Where the damage floats, over the card.
var _overlay: Control = Control.new()
var _health: ProgressBar = ProgressBar.new()
var _health_text: Label = ItemFormat.text_label("")
var _attack: ProgressBar = ProgressBar.new()
var _shown_health: float = -1.0
## The next attack, and when the wait for it began, in milliseconds of game time.
var _next_ms: int = -1
var _since_ms: int = 0


func _init() -> void:
	_column.add_theme_constant_override("separation", 4)
	add_child(_column)
	_overlay.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_overlay)
	_set_frame(false)


## Puts `picture` and `name_label` on top, then the bars.
func build(picture: Control, name_label: Label) -> void:
	picture.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	name_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_column.add_child(picture)
	_column.add_child(name_label)
	_health.show_percentage = false
	_health.custom_minimum_size = HEALTH_SIZE
	_column.add_child(_health)
	_health_text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_column.add_child(_health_text)
	_attack.show_percentage = false
	_attack.custom_minimum_size = ATTACK_SIZE
	_attack.max_value = 1.0
	_attack.modulate = UiStyle.ACCENT
	_column.add_child(_attack)


## Shows `health` out of `full`; a loss is animated.
func show_health(health: float, full: float) -> void:
	_health.max_value = maxf(full, 1.0)
	_health.value = health
	_health.modulate = UiStyle.ALERT if health < full * 0.35 else UiStyle.GOOD
	_health_text.text = "%d / %d" % [ceili(health), ceili(full)]
	var lost: float = _shown_health - health
	_shown_health = health
	if lost > 0.05:
		hit(lost)


## Text of the health shown (for the tests).
func health_text() -> String:
	return _health_text.text


## The wait for the next attack, at `next_ms`: a new instant means the fighter just attacked.
func show_next_attack(next_ms: int, now: int) -> void:
	if next_ms != _next_ms:
		if _next_ms >= 0 and next_ms > _next_ms:
			_lunge()
		_next_ms = next_ms
		_since_ms = now
	advance_attack(now)


## Fills the bar of the next attack at `now`.
func advance_attack(now: int) -> void:
	var wait: int = _next_ms - _since_ms
	_attack.visible = _next_ms >= 0
	_attack.value = clampf(float(now - _since_ms) / wait, 0.0, 1.0) if wait > 0 else 0.0


## Flashes the card and floats the damage `lost`.
func hit(lost: float) -> void:
	Audio.play("hit")
	self_modulate = HIT
	create_tween().tween_property(self, "self_modulate", Color.WHITE, FLASH)
	var label: Label = UiStyle.label("")
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.text = "−%d" % ceili(lost)
	label.add_theme_color_override("font_color", UiStyle.ALERT)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_overlay.add_child(label)
	label.position = Vector2(_overlay.size.x / 2.0 + 16.0, 24.0)
	var tween: Tween = label.create_tween().set_parallel(true)
	if not Motion.reduced:
		tween.tween_property(label, "position:y", label.position.y - 24.0, 0.7)
	tween.tween_property(label, "modulate:a", 0.0, 0.3).set_delay(0.4)
	tween.chain().tween_callback(label.queue_free)


## Marks the card, the target of the team.
func set_marked(marked: bool) -> void:
	_set_frame(marked)


func _lunge() -> void:
	if Motion.reduced:
		return
	pivot_offset = size / 2.0
	var tween: Tween = create_tween()
	tween.tween_property(self, "scale", Vector2.ONE * LUNGE, 0.08)
	tween.tween_property(self, "scale", Vector2.ONE, 0.14)


func _set_frame(marked: bool) -> void:
	var style: StyleBoxFlat = UiStyle.flat(UiStyle.SURFACE, 8)
	style.set_content_margin_all(8)
	style.set_border_width_all(3)
	style.border_color = UiStyle.ACCENT if marked else Color(UiStyle.ACCENT, 0.0)
	add_theme_stylebox_override("panel", style)
