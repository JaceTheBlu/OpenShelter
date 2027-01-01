class_name SmokeTest
extends RefCounted
## Check of an exported game (docs/ROADMAP.md R.09, `tools/export_desktop.sh`): with the user
## argument `ARGUMENT`, the game loads its packs, plays a few frames of a new game that is not
## saved, writes `RESULT` and quits; the exit code is 0 only if the shelter has its rooms.

const ARGUMENT: String = "--smoke-test"
const RESULT: String = "user://smoke_test.txt"
const FRAMES: int = 10


## `true` if this run only checks the game.
static func requested() -> bool:
	return ARGUMENT in OS.get_cmdline_user_args()


## Runs the check in `main`, once it is ready.
static func run(main: Main) -> void:
	var tree: SceneTree = main.get_tree()
	if not main.is_game_running():
		tree.quit(1)
		return
	main.save_path = ""
	while main.screens().count() > 0:
		main.screens().close_top()
	main._start_new_game()
	for frame: int in FRAMES:
		await tree.process_frame
	var rooms: int = main.store.rooms.size()
	var file: FileAccess = FileAccess.open(RESULT, FileAccess.WRITE)
	if file == null or rooms == 0:
		tree.quit(1)
		return
	file.store_line("rooms %d" % rooms)
	file.close()
	tree.quit(0)
