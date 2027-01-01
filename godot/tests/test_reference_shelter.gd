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


func test_who_takes_this_item_lists_the_twenty_best() -> void:
	var item: int = _stored_item("outfit")
	var dialog: EquipDialog = EquipDialog.new()
	dialog.show_for_item(_main, _main.screens(), item)
	var best: Array[int] = dialog.listed_residents()
	assert_eq(best.size(), EquipDialog.BEST)
	assert_string_contains(dialog.shown_text(), "Best 20 of ")
	# Nobody left out gains more than the last one listed.
	var last: float = _gain(item, best[-1])
	assert_true(_gain(item, best[0]) >= last)
	dialog.see_all()
	while dialog.card_list().grow():
		pass
	var all: Array[int] = dialog.listed_residents()
	assert_eq(all.slice(0, EquipDialog.BEST), best)
	assert_gt(all.size(), 100)
	for index: int in range(EquipDialog.BEST, all.size(), 17):
		assert_true(_gain(item, all[index]) <= last)


## R.07: the frame that opens a screen builds no card, and a long list of items of a resident
## is built a few cards at a time.
func test_the_frame_that_opens_a_screen_builds_no_card() -> void:
	# Every outfit of the shelter is taken as stored: the longest list of items of a slot.
	var outfits: int = 0
	for entry: Dictionary in _main.store.items.values():
		var def: Dictionary = _main.content.equipment.item(str(entry.get("def", "")))
		if def.get("kind", "") == "outfit":
			entry["equipped_by"] = null
			outfits += 1
	assert_gt(outfits, CardList.PAGE)
	var dialog: EquipDialog = EquipDialog.new()
	var resident: int = _main.store.residents.keys()[0]
	dialog.show_for_resident(_main, _main.screens(), resident, "outfit")
	var list: CardList = dialog.card_list()
	assert_eq(list.built_count(), 0)
	await wait_process_frames(2)
	assert_gt(list.built_count(), 0)
	assert_true(list.built_count() <= CardList.BATCH * 2, str(list.built_count()))
	list.flush()
	assert_eq(list.built_count(), CardList.PAGE)
	assert_eq(list.shown_keys().size(), CardList.PAGE)


## Points of aptitude that `resident` gains with `item`, asked one resident at a time.
func _gain(item: int, resident: int) -> int:
	var after: Dictionary = _main.ask("equip_preview", {"resident": resident, "item": item})
	var before: Dictionary = _main.store.residents[resident]["aptitudes"]
	var gain: int = 0
	for aptitude: String in after:
		var new: int = after[aptitude]
		var old: int = before[aptitude]
		gain += new - old
	return gain


func _stored_item(kind: String) -> int:
	for entry: Dictionary in _main.store.items.values():
		var def: Dictionary = _main.content.equipment.item(str(entry.get("def", "")))
		if entry.get("equipped_by") == null and def.get("kind", "") == kind:
			return entry.get("id", -1)
	# The reference inventory holds junk only: a worn item is taken off.
	for entry: Dictionary in _main.store.items.values():
		var def: Dictionary = _main.content.equipment.item(str(entry.get("def", "")))
		if def.get("kind", "") == kind:
			var wearer: int = entry.get("equipped_by")
			_main.send_command({"type": "unequip_item", "resident": wearer, "slot": kind})
			_main._process(0.0)
			return entry.get("id", -1)
	return -1
