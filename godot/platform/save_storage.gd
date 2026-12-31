class_name SaveStorage
extends RefCounted
## Writing and reading of the save files (docs/ARCHITECTURE.md § 5).
##
## The text comes from `SimulationBridge.save()`; this script only handles the disk. A save
## is written to `<path>.tmp`, then the previous save becomes `<path>.bak` and the
## temporary file takes its place: a crash during the writing never leaves a truncated
## save. Reading falls back to the backup copy when the main file is missing or empty.

const TMP_SUFFIX: String = ".tmp"
const BACKUP_SUFFIX: String = ".bak"


## Writes `text` to `path` atomically, keeping the previous save as `<path>.bak`.
## Returns `OK` or the error of the failed step.
static func write_save(path: String, text: String) -> Error:
	var tmp_path: String = path + TMP_SUFFIX
	var file: FileAccess = FileAccess.open(tmp_path, FileAccess.WRITE)
	if file == null:
		return FileAccess.get_open_error()
	file.store_string(text)
	file.flush()
	var write_error: Error = file.get_error()
	file.close()
	if write_error != OK:
		DirAccess.remove_absolute(tmp_path)
		return write_error
	if FileAccess.file_exists(path):
		var backup_path: String = path + BACKUP_SUFFIX
		if FileAccess.file_exists(backup_path):
			DirAccess.remove_absolute(backup_path)
		var backup_error: Error = DirAccess.rename_absolute(path, backup_path)
		if backup_error != OK:
			return backup_error
	return DirAccess.rename_absolute(tmp_path, path)


## Text of the save at `path`, or of its backup copy if the main file is missing or empty;
## an empty `String` if neither can be read.
static func read_save(path: String) -> String:
	var text: String = _read(path)
	if text.is_empty():
		text = _read(path + BACKUP_SUFFIX)
	return text


## `true` if a save (or its backup copy) exists at `path`.
static func has_save(path: String) -> bool:
	return FileAccess.file_exists(path) or FileAccess.file_exists(path + BACKUP_SUFFIX)


static func _read(path: String) -> String:
	if not FileAccess.file_exists(path):
		return ""
	return FileAccess.get_file_as_string(path)
