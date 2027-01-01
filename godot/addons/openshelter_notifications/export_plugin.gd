@tool
extends EditorExportPlugin
## Adds the library built by `tools/build_android_plugin.sh` to every Android export.

const LIBRARY: String = "openshelter_notifications/bin/openshelter-notifications.aar"


func _get_name() -> String:
	return "OpenShelterNotifications"


func _supports_platform(platform: EditorExportPlatform) -> bool:
	return platform is EditorExportPlatformAndroid


func _get_android_libraries(_platform: EditorExportPlatform, _debug: bool) -> PackedStringArray:
	if not FileAccess.file_exists("res://addons/" + LIBRARY):
		push_error("%s is missing: run tools/build_android_plugin.sh" % LIBRARY)
	return PackedStringArray([LIBRARY])
