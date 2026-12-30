class_name DataErrorScreen
extends Control
## Screen shown when the packs cannot be loaded: lists every error found by the core.

@onready var _error_list: VBoxContainer = %ErrorList


## Shows `errors`, `{"file", "field", "message"}` dictionaries from `SimulationBridge.load_packs`.
func show_errors(errors: Array) -> void:
	for child: Node in _error_list.get_children():
		child.queue_free()
	for error: Dictionary in errors:
		var line: Label = Label.new()
		# The messages come from the core and name files: they are not translated.
		line.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		line.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		line.text = _describe(error)
		_error_list.add_child(line)


## Number of errors shown.
func error_count() -> int:
	return _error_list.get_child_count()


func _describe(error: Dictionary) -> String:
	var file: String = error.get("file", "")
	var field: String = error.get("field", "")
	var message: String = error.get("message", "")
	return "%s: %s: %s" % [file, field, message]
