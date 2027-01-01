extends GutTest
## The warning before a departure (docs/ROADMAP.md R.33): shown with what is missing, confirmed
## when the risk is high, and forbidding nothing.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	_main = MAIN_SCENE.instantiate()
	_main.packs_path = TEST_PACKS
	_main.save_path = ""
	_main.game_seed = 42
	add_child_autofree(_main)


func _explorer() -> int:
	var ids: Array = _main.store.residents.keys()
	ids.sort()
	return ids[0]


func test_a_new_explorer_without_care_is_warned_and_asked_to_confirm() -> void:
	SendDialog.open_for(_main, _explorer())
	var dialog: SendDialog = _main.screens().find(SendDialog)
	assert_string_starts_with(dialog.risk_text(), "High risk:")
	assert_string_contains(dialog.risk_text(), "low level: 1 (advised: 10)")
	assert_string_contains(dialog.risk_text(), "medkits: 0 (advised: 10)")
	dialog.submit()
	var confirm: ConfirmDialog = _main.screens().top() as ConfirmDialog
	assert_not_null(confirm)
	_main.screens().close_top()
	_main._process(0.0)
	assert_eq(_main.store.expeditions.size(), 0, "cancelled")
	dialog.submit()
	confirm = _main.screens().top() as ConfirmDialog
	confirm.press_confirm()
	_main._process(0.0)
	assert_eq(_main.store.expeditions.size(), 1, "the warning forbids nothing")


func test_the_warning_follows_the_care_carried() -> void:
	SendDialog.open_for(_main, _explorer())
	var dialog: SendDialog = _main.screens().find(SendDialog)
	var before: String = dialog.risk_text()
	# A new game holds no medkit: the stepper is opened up for the test.
	dialog.stepper("medkit").setup("medkits", 5)
	dialog.stepper("medkit").step(1)
	assert_ne(dialog.risk_text(), before)
	assert_string_contains(dialog.risk_text(), "medkits: 1 (advised: 10)")


func test_a_team_is_warned_by_name() -> void:
	var office: Dictionary = {"type": "build_room", "def": "test:office", "floor": 0, "column": 4}
	_main.send_command(office)
	_main._process(0.0)
	QuestMapScreen.open_for(_main)
	var map: QuestMapScreen = _main.screens().find(QuestMapScreen)
	var screen: TeamScreen = map.open_team("test:first")
	assert_eq(screen.risk_text(), "", "nobody chosen yet")
	screen.toggle(3)
	var name: String = ItemFormat.resident_name(_main.store, 3)
	assert_string_starts_with(screen.risk_text(), "Risky:")
	assert_string_contains(screen.risk_text(), name)
	screen.submit()
	assert_null(_main.screens().top() as ConfirmDialog, "a warning asks nothing")
