class_name PackInstaller
extends RefCounted
## Copy of the packs of an exported game to a real directory (docs/DECISIONS.md ADR-012).
##
## The core reads the packs with `std::fs`, which cannot see inside an APK or a `.pck`. An
## exported game carries a copy of `packs/` in `res://packs` (made by `tools/stage_packs.sh`
## before the export); at start it is copied to `user://packs` when that directory is missing
## or holds another version. The version is the content of `HASH_FILE`, written by
## `tools/stage_packs.sh` (SHA-256 of every file of the packs).

## Packs inside an exported game.
const BUNDLED: String = "res://packs"
## Copy of the packs on disk, read by the core.
const INSTALLED: String = "user://packs"
## Version of the packs, at the top of the packs directory.
const HASH_FILE: String = "packs_hash.txt"
## Import settings that the editor keeps next to the bundled files (importer `keep`, written by
## `tools/stage_packs.sh`): not copied.
const IMPORT_SUFFIX: String = ".import"


## `true` if this run should read the packs copied from `BUNDLED`: an exported game that
## carries them. The editor and a run from the sources keep the packs of the repository.
static func is_needed() -> bool:
	return OS.has_feature("template") and FileAccess.file_exists(BUNDLED.path_join(HASH_FILE))


## Version of the packs of `directory` (content of its `HASH_FILE`), `""` if it has none.
static func version_of(directory: String) -> String:
	var path: String = directory.path_join(HASH_FILE)
	if not FileAccess.file_exists(path):
		return ""
	return FileAccess.get_file_as_string(path).strip_edges()


## Copies `source` to `target` unless `target` already has the same version. The version file
## is copied last: an interrupted copy is done again at the next start. Returns `OK` or the
## error of the failed step.
static func install(source: String = BUNDLED, target: String = INSTALLED) -> Error:
	var version: String = version_of(source)
	if version.is_empty():
		return ERR_FILE_NOT_FOUND
	if version_of(target) == version:
		return OK
	if DirAccess.dir_exists_absolute(target):
		var remove_error: Error = _remove_tree(target)
		if remove_error != OK:
			return remove_error
	var copy_error: Error = _copy_tree(source, target, true)
	if copy_error != OK:
		return copy_error
	return _copy_file(source.path_join(HASH_FILE), target.path_join(HASH_FILE))


## Copies the files and sub-directories of `source` into `target` (created if needed); at the
## top (`top`), `HASH_FILE` is left out, and so are the `IMPORT_SUFFIX` files.
static func _copy_tree(source: String, target: String, top: bool = false) -> Error:
	var error: Error = DirAccess.make_dir_recursive_absolute(target)
	if error != OK:
		return error
	for file_name: String in DirAccess.get_files_at(source):
		if (top and file_name == HASH_FILE) or file_name.ends_with(IMPORT_SUFFIX):
			continue
		error = _copy_file(source.path_join(file_name), target.path_join(file_name))
		if error != OK:
			return error
	for directory: String in DirAccess.get_directories_at(source):
		error = _copy_tree(source.path_join(directory), target.path_join(directory))
		if error != OK:
			return error
	return OK


static func _copy_file(from: String, to: String) -> Error:
	var bytes: PackedByteArray = FileAccess.get_file_as_bytes(from)
	var read_error: Error = FileAccess.get_open_error()
	if read_error != OK:
		return read_error
	var file: FileAccess = FileAccess.open(to, FileAccess.WRITE)
	if file == null:
		return FileAccess.get_open_error()
	file.store_buffer(bytes)
	var error: Error = file.get_error()
	file.close()
	return error


static func _remove_tree(directory: String) -> Error:
	for file_name: String in DirAccess.get_files_at(directory):
		var error: Error = DirAccess.remove_absolute(directory.path_join(file_name))
		if error != OK:
			return error
	for child: String in DirAccess.get_directories_at(directory):
		var error: Error = _remove_tree(directory.path_join(child))
		if error != OK:
			return error
	return DirAccess.remove_absolute(directory)
