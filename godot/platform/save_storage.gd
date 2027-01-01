class_name SaveStorage
extends RefCounted
## Writing and reading of the save files (docs/ARCHITECTURE.md § 5).
##
## The text comes from `SimulationBridge.save()`; this script only handles the disk. A save
## is written to `<path>.tmp`, then the previous save becomes `<path>.bak` and the
## temporary file takes its place: a crash during the writing never leaves a truncated
## save. Reading falls back to the backup copy when the main file is missing or empty; for a
## file that cannot be loaded, `restore_backup` puts the backup back once the player agrees.

const TMP_SUFFIX: String = ".tmp"
const BACKUP_SUFFIX: String = ".bak"
## A file that could not be loaded is kept under this name.
const CORRUPT_SUFFIX: String = ".corrupt"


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


## `true` if the backup copy of `path` holds something else than the main file.
static func has_other_backup(path: String) -> bool:
	var backup: String = _read(path + BACKUP_SUFFIX)
	return not backup.is_empty() and backup != _read(path)


## Renames the save at `path`, if any, so that no later writing makes it the backup.
static func set_aside(path: String) -> Error:
	if not FileAccess.file_exists(path):
		return OK
	var aside: String = path + CORRUPT_SUFFIX
	if FileAccess.file_exists(aside):
		DirAccess.remove_absolute(aside)
	return DirAccess.rename_absolute(path, aside)


## Puts a copy of the backup in the place of the save at `path`; the backup stays.
static func restore_backup(path: String) -> Error:
	var tmp_path: String = path + TMP_SUFFIX
	var error: Error = DirAccess.copy_absolute(path + BACKUP_SUFFIX, tmp_path)
	if error == OK:
		error = set_aside(path)
	if error == OK:
		error = DirAccess.rename_absolute(tmp_path, path)
	return error


static func _read(path: String) -> String:
	if not FileAccess.file_exists(path):
		return ""
	return FileAccess.get_file_as_string(path)
