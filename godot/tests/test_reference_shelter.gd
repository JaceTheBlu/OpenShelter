extends GutTest
## The interface on the reference shelter of the benchmarks (docs/QUALITY.md § 5, base pack:
## 200 residents, 388 items): the long lists stay short (T1.50, T1.51).

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const SAVE: String = "res://../crates/core/benches/fixtures/reference_save.json"
const SAVE_PATH: String = "user://test_reference.json"

var _main: Main


func before_each() -> void:
	TranslationServer.set_locale("en")
	var envelope: Dictionary = {
		"envelope": 1,
		"saved_at": Time.get_unix_time_from_system(),
		"game": FileAccess.get_file_as_string(ProjectSettings.globalize_path(SAVE)),
	}
	var file: FileAccess = FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	file.store_string(JSON.stringify(envelope))
	file.close()
	_main = MAIN_SCENE.instantiate()
	_main.save_path = SAVE_PATH
	add_child_autofree(_main)
	_main.set_process(false)


func after_all() -> void:
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_the_inventory_shows_one_card_per_type_of_item() -> void:
	InventoryScreen.new().show_inventory(_main, _main.screens())
	var screen: InventoryScreen = _main.screens().find(InventoryScreen)
	var types: Dictionary = {}
	for entry: Dictionary in _main.store.items.values():
		types[entry.get("def")] = true
	assert_gt(_main.store.items.size(), 300)
	assert_eq(screen.card_list().shown_keys().size(), types.size())
	assert_eq(screen.listed_items().size(), _main.store.items.size())
	# A frame without any change of the items builds no card.
	var built: int = screen.card_list().built_count()
	_main._process(0.1)
	assert_eq(screen.card_list().built_count(), built)
