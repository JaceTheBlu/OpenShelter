extends GutTest
## Atomic writing of the saves and fallback to the backup copy (docs/ARCHITECTURE.md § 5).

const DIRECTORY: String = "user://test_save_storage"
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _path: String


func before_each() -> void:
	DirAccess.make_dir_recursive_absolute(DIRECTORY)
	_path = DIRECTORY.path_join("slot.json")
	for suffix: String in ["", SaveStorage.TMP_SUFFIX, SaveStorage.BACKUP_SUFFIX]:
		if FileAccess.file_exists(_path + suffix):
			DirAccess.remove_absolute(_path + suffix)


func test_a_written_save_reads_back() -> void:
	assert_false(SaveStorage.has_save(_path))
	assert_eq(SaveStorage.write_save(_path, "first"), OK)
	assert_true(SaveStorage.has_save(_path))
	assert_eq(SaveStorage.read_save(_path), "first")
	assert_false(FileAccess.file_exists(_path + SaveStorage.TMP_SUFFIX))


func test_the_previous_save_is_kept_as_a_backup() -> void:
	SaveStorage.write_save(_path, "first")
	SaveStorage.write_save(_path, "second")
	assert_eq(SaveStorage.read_save(_path), "second")
	assert_eq(FileAccess.get_file_as_string(_path + SaveStorage.BACKUP_SUFFIX), "first")


func test_reading_falls_back_to_the_backup() -> void:
	SaveStorage.write_save(_path, "first")
	SaveStorage.write_save(_path, "second")
	# A crash left the main file empty.
	var file: FileAccess = FileAccess.open(_path, FileAccess.WRITE)
	file.close()
	assert_eq(SaveStorage.read_save(_path), "first")
	DirAccess.remove_absolute(_path)
	assert_eq(SaveStorage.read_save(_path), "first")


func test_the_backup_is_restored_and_the_damaged_file_kept() -> void:
	SaveStorage.write_save(_path, "first")
	SaveStorage.write_save(_path, "second")
	assert_true(SaveStorage.has_other_backup(_path))
	assert_eq(SaveStorage.restore_backup(_path), OK)
	assert_eq(SaveStorage.read_save(_path), "first")
	assert_false(SaveStorage.has_other_backup(_path))
	var aside: String = _path + SaveStorage.CORRUPT_SUFFIX
	assert_eq(FileAccess.get_file_as_string(aside), "second")


func test_nothing_to_read_gives_an_empty_text() -> void:
	assert_eq(SaveStorage.read_save(_path), "")


func test_a_game_saved_to_disk_resumes_in_a_new_bridge() -> void:
	var bridge: SimulationBridge = SimulationBridge.new()
	bridge.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	bridge.new_game(42, "", "")
	bridge.advance(5000)
	assert_eq(SaveStorage.write_save(_path, bridge.save()), OK)
	var other: SimulationBridge = SimulationBridge.new()
	other.load_packs(ProjectSettings.globalize_path(TEST_PACKS))
	var answer: Dictionary = other.load_save(SaveStorage.read_save(_path))
	var ok: bool = answer.get("ok")
	assert_true(ok)
	assert_eq(other.get_snapshot(), bridge.get_snapshot())
	var refused: Dictionary = other.load_save("not a save")
	var error: String = refused.get("error")
	assert_eq(error, "invalid_save")
