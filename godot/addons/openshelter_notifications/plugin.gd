@tool
extends EditorPlugin
## Registers the export part of the Android notification plugin (docs/DECISIONS.md ADR-013).

var _export: EditorExportPlugin


func _enter_tree() -> void:
	var script: GDScript = preload("export_plugin.gd")
	_export = script.new()
	add_export_plugin(_export)


func _exit_tree() -> void:
	remove_export_plugin(_export)
	_export = null
