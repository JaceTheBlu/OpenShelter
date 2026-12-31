class_name NotificationFeed
extends VBoxContainer
## Short messages at the bottom right of the screen: refused commands (`error.<code>`, never the
## raw code), and from T1.25 the notable events of the game. Each message fades out after
## `DURATION` seconds; at most `MAX_SHOWN` are kept.

const DURATION: float = 4.0
const FADE: float = 0.6
const MAX_SHOWN: int = 5

## Last message shown (for the tests).
var last_text: String = ""


func _ready() -> void:
	alignment = BoxContainer.ALIGNMENT_END
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	GameEvents.command_failed.connect(_on_command_failed)


## Shows `text` (already translated); `alert` shows it in the colour of alerts.
func push(text: String, alert: bool = false) -> void:
	last_text = text
	var panel: PanelContainer = UiStyle.panel()
	panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var label: Label = UiStyle.label(text)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size.x = 320
	if alert:
		label.add_theme_color_override("font_color", UiStyle.ALERT)
	panel.add_child(label)
	add_child(panel)
	while get_child_count() > MAX_SHOWN:
		var oldest: Node = get_child(0)
		remove_child(oldest)
		oldest.queue_free()
	var tween: Tween = panel.create_tween()
	tween.tween_interval(DURATION)
	tween.tween_property(panel, "modulate:a", 0.0, FADE)
	tween.tween_callback(panel.queue_free)


## Number of messages shown.
func shown_count() -> int:
	return get_child_count()


func _on_command_failed(code: String) -> void:
	push(tr("error." + code), true)
