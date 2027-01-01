extends SceneTree
## Writes what the running Godot says about the components it is made of, as JSON, into the
## file given after `--` (used by tools/make_notices.py).


func _init() -> void:
	var path: String = OS.get_cmdline_user_args()[0]
	var file: FileAccess = FileAccess.open(path, FileAccess.WRITE)
	var data: Dictionary = {
		"version": str(Engine.get_version_info()["string"]),
		"license": Engine.get_license_text(),
		"components": Engine.get_copyright_info(),
		"texts": Engine.get_license_info(),
	}
	file.store_string(JSON.stringify(data))
	file.close()
	quit(0)
