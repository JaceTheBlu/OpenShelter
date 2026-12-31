extends GutTest
## Copy of the bundled packs of an exported game to `user://packs` (docs/DECISIONS.md ADR-012).

const DIRECTORY: String = "user://test_pack_installer"
## Packs directory of the core tests (one pack, `test`).
const FIXTURE: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _source: String
var _target: String


func before_each() -> void:
	_remove(DIRECTORY)
	_source = DIRECTORY.path_join("bundled")
	_target = DIRECTORY.path_join("installed")
	DirAccess.make_dir_recursive_absolute(_source.path_join("test/rooms"))
	_write(_source.path_join("test/pack.json"), '{"id": "test"}')
	_write(_source.path_join("test/rooms/kitchen.json"), "kitchen")
	_write(_source.path_join("test/sprite.png"), "image")
	_write(_source.path_join("test/sprite.png.import"), "[remap]")
	_write(_source.path_join(PackInstaller.HASH_FILE), "v1\n")


func after_all() -> void:
	_remove(DIRECTORY)


func test_the_packs_are_copied_when_missing() -> void:
	assert_eq(PackInstaller.install(_source, _target), OK)
	assert_eq(FileAccess.get_file_as_string(_target.path_join("test/pack.json")), '{"id": "test"}')
	assert_eq(
		FileAccess.get_file_as_string(_target.path_join("test/rooms/kitchen.json")), "kitchen"
	)
	assert_eq(PackInstaller.version_of(_target), "v1")


func test_import_settings_are_not_copied() -> void:
	assert_eq(PackInstaller.install(_source, _target), OK)
	assert_eq(FileAccess.get_file_as_string(_target.path_join("test/sprite.png")), "image")
	assert_false(FileAccess.file_exists(_target.path_join("test/sprite.png.import")))


func test_the_same_version_is_not_copied_again() -> void:
	PackInstaller.install(_source, _target)
	_write(_target.path_join("test/rooms/kitchen.json"), "changed by the player")
	assert_eq(PackInstaller.install(_source, _target), OK)
	assert_eq(
		FileAccess.get_file_as_string(_target.path_join("test/rooms/kitchen.json")),
		"changed by the player"
	)


func test_another_version_replaces_the_copy() -> void:
	PackInstaller.install(_source, _target)
	_write(_target.path_join("test/old.json"), "left from the previous version")
	_write(_source.path_join("test/rooms/kitchen.json"), "kitchen 2")
	_write(_source.path_join(PackInstaller.HASH_FILE), "v2")
	assert_eq(PackInstaller.install(_source, _target), OK)
	assert_eq(PackInstaller.version_of(_target), "v2")
	assert_eq(
		FileAccess.get_file_as_string(_target.path_join("test/rooms/kitchen.json")), "kitchen 2"
	)
	assert_false(FileAccess.file_exists(_target.path_join("test/old.json")))


func test_an_interrupted_copy_is_done_again() -> void:
	# A copy without its version file (the last one written) was interrupted.
	DirAccess.make_dir_recursive_absolute(_target.path_join("test"))
	_write(_target.path_join("test/pack.json"), "trunc")
	assert_eq(PackInstaller.install(_source, _target), OK)
	assert_eq(FileAccess.get_file_as_string(_target.path_join("test/pack.json")), '{"id": "test"}')


func test_a_source_without_version_is_refused() -> void:
	DirAccess.remove_absolute(_source.path_join(PackInstaller.HASH_FILE))
	assert_eq(PackInstaller.install(_source, _target), ERR_FILE_NOT_FOUND)
	assert_false(DirAccess.dir_exists_absolute(_target))


func test_the_copied_packs_load_in_the_bridge() -> void:
	var source: String = DIRECTORY.path_join("fixture")
	DirAccess.make_dir_recursive_absolute(source)
	_copy_dir(ProjectSettings.globalize_path(FIXTURE), source)
	_write(source.path_join(PackInstaller.HASH_FILE), "fixture")
	assert_eq(PackInstaller.install(source, _target), OK)
	var bridge: SimulationBridge = SimulationBridge.new()
	assert_eq(bridge.load_packs(ProjectSettings.globalize_path(_target)), [])


func test_the_editor_does_not_use_the_bundled_packs() -> void:
	assert_false(PackInstaller.is_needed())


func _write(path: String, text: String) -> void:
	var file: FileAccess = FileAccess.open(path, FileAccess.WRITE)
	file.store_string(text)
	file.close()


func _copy_dir(from: String, to: String) -> void:
	DirAccess.make_dir_recursive_absolute(to)
	for file_name: String in DirAccess.get_files_at(from):
		DirAccess.copy_absolute(from.path_join(file_name), to.path_join(file_name))
	for child: String in DirAccess.get_directories_at(from):
		_copy_dir(from.path_join(child), to.path_join(child))


func _remove(directory: String) -> void:
	if not DirAccess.dir_exists_absolute(directory):
		return
	for file_name: String in DirAccess.get_files_at(directory):
		DirAccess.remove_absolute(directory.path_join(file_name))
	for child: String in DirAccess.get_directories_at(directory):
		_remove(directory.path_join(child))
	DirAccess.remove_absolute(directory)
