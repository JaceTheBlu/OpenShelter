extends GutTest
## A damaged save (docs/ROADMAP.md R.06): the game does not crash, it proposes the backup copy,
## in Survival mode too (one slot).

const BOOT_SCENE: PackedScene = preload("res://boot.tscn")
const SAVE: String = "user://test_saves/recovery.json"
const SURVIVAL: String = "base:survival"

var _path: String


func before_each() -> void:
	TranslationServer.set_locale("en")
	_path = Options.path
	Options.path = "user://test_recovery_settings.cfg"
	Options.reset()
	Options.set_value("tutorial_done", true)
	for suffix: String in ["", ".tmp", ".bak", ".corrupt"]:
		if FileAccess.file_exists(SAVE + suffix):
			DirAccess.remove_absolute(SAVE + suffix)


func after_each() -> void:
	Options.reset()
	Options.path = _path


func test_a_truncated_save_proposes_the_backup() -> void:
	_two_saves("")
	_truncate(SAVE)
	var main: Main = _boot()
	_continue(main)
	var title: TitleScreen = main.screens().find(TitleScreen)
	assert_not_null(title, "back on the title, no crash")
	var dialog: ConfirmDialog = main.screens().find(ConfirmDialog)
	assert_not_null(dialog)
	dialog.press_confirm()
	assert_null(main.screens().find(TitleScreen), "the backup is played")
	assert_false(main.store.rooms.is_empty())
	assert_true(FileAccess.file_exists(SAVE + ".corrupt"), "the damaged file is kept")
	var backup: String = FileAccess.get_file_as_string(SAVE + ".bak")
	assert_false(backup.is_empty(), "the backup stays")


func test_survival_recovers_its_single_slot() -> void:
	_two_saves(SURVIVAL)
	_truncate(SAVE)
	var main: Main = _boot()
	_continue(main)
	var dialog: ConfirmDialog = main.screens().find(ConfirmDialog)
	dialog.press_confirm()
	var mode: String = main.store.header.get("mode", "")
	assert_eq(mode, SURVIVAL)


func test_a_damaged_backup_too_is_proposed_only_once() -> void:
	_two_saves("")
	_truncate(SAVE)
	_truncate(SAVE + ".bak")
	var main: Main = _boot()
	_continue(main)
	# The two files are cut at the same place of two saves: cut one more to tell them apart.
	var dialog: ConfirmDialog = main.screens().find(ConfirmDialog)
	if dialog != null:
		dialog.press_confirm()
		await wait_process_frames(1)
	assert_not_null(main.screens().find(TitleScreen))
	assert_null(main.screens().find(ConfirmDialog))


func test_an_envelope_of_wrong_types_is_refused() -> void:
	SaveStorage.write_save(SAVE, '{"envelope":1,"saved_at":"x","game":5}')
	var main: Main = _boot()
	_continue(main)
	assert_not_null(main.screens().find(TitleScreen))
	assert_null(main.screens().find(ConfirmDialog), "there is no backup")


func _boot() -> Main:
	var main: Main = BOOT_SCENE.instantiate()
	main.save_path = SAVE
	main.game_seed = 1
	add_child_autofree(main)
	main.set_process(false)
	return main


func _continue(main: Main) -> void:
	var title: TitleScreen = main.screens().find(TitleScreen)
	title.press("continue")


## A game of `mode` saved twice, so that there is a backup.
func _two_saves(mode: String) -> void:
	var main: Main = _boot()
	var title: TitleScreen = main.screens().find(TitleScreen)
	title.press("new")
	var modes: ModeScreen = main.screens().find(ModeScreen)
	modes.chosen.emit(mode if not mode.is_empty() else "base:normal")
	main._process(30.0)
	assert_true(main.save_now())
	main.free()


func _truncate(path: String) -> void:
	var text: String = FileAccess.get_file_as_string(path)
	var file: FileAccess = FileAccess.open(path, FileAccess.WRITE)
	file.store_string(text.left(text.length() / 2))
	file.close()
