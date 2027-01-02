extends GutTest
## Inventory and equipment (T3.11): filters, places, equipment from the inventory and from the
## sheet of a resident, comparison of aptitudes, recycling, events. The state is the version 3
## saved game of the core tests: a coverall (11) worn by resident 3, a blade (12) kept by the
## fallen resident 4, a coverall (14) stored.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const TEST_PACKS: String = "res://../crates/core/tests/fixtures/packs/test_minimal"
const SAVE: String = "res://../crates/core/tests/fixtures/saves/v3_test_minimal.json"
const SAVE_PATH: String = "user://test_inventory.json"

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
	_main.packs_path = TEST_PACKS
	_main.save_path = SAVE_PATH
	add_child_autofree(_main)
	_main.set_process(false)


func after_all() -> void:
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SAVE_PATH))


func test_inventory_lists_the_items_with_the_places_taken() -> void:
	var screen: InventoryScreen = _inventory()
	assert_eq(screen.listed_items(), [14, 11, 12] as Array[int])
	var text: String = screen.shown_text()
	assert_string_contains(text, "Places: 1 / 4")
	assert_string_contains(text, "Damage 5–9")
	assert_string_contains(text, "Vigor +3")
	assert_string_contains(text, "Kept by")


func test_items_are_filtered_by_kind_and_rarity() -> void:
	var screen: InventoryScreen = _inventory()
	screen.filter_kind("weapon")
	assert_eq(screen.listed_items(), [12] as Array[int])
	screen.filter_kind("")
	screen.filter_rarity("test:common")
	assert_eq(screen.listed_items(), [14, 11] as Array[int])
	screen.filter_kind("junk")
	assert_string_contains(screen.shown_text(), "Nothing here.")


func test_equipping_from_the_inventory_shows_the_change_of_aptitudes() -> void:
	var screen: InventoryScreen = _inventory()
	var dialog: EquipDialog = screen.equip(14)
	# Resident 5 has a vigor of 3, and 6 with the coverall.
	assert_string_contains(dialog.shown_text(), "Vigor 3 → 6")
	dialog.choose(5, 14)
	_main._process(0.0)
	var resident: Dictionary = _main.store.residents[5]
	var outfit: int = resident.get("outfit")
	assert_eq(outfit, 14)
	assert_eq(_main.screens().top(), screen)
	assert_string_contains(screen.shown_text(), "Places: 0 / 4")


func test_sheet_shows_the_bonus_and_changes_the_equipment() -> void:
	var sheet: ResidentSheet = _sheet(3)
	assert_string_contains(sheet.shown_text(), "5 (+3)")
	assert_string_contains(sheet.equipment().slot_text("outfit"), "Coverall")
	assert_eq(sheet.equipment().slot_text("weapon"), "No weapon")
	assert_true(sheet.equipment().slot_button("remove", "weapon").disabled)
	sheet.equipment().remove("outfit")
	_main._process(0.0)
	assert_eq(sheet.equipment().slot_text("outfit"), "No outfit")
	var dialog: EquipDialog = sheet.equipment().choose("outfit")
	assert_eq(dialog.buttons("Equip").size(), 2)
	dialog.buttons("Equip")[0].pressed.emit()
	_main._process(0.0)
	assert_string_contains(sheet.equipment().slot_text("outfit"), "Coverall")


func test_recycling_asks_a_confirmation() -> void:
	var screen: InventoryScreen = _inventory()
	var scrap: float = _main.store.stock("test:scrap")
	var dialog: ConfirmDialog = screen.scrap(14)
	assert_true(_main.store.items.has(14))
	dialog.press_confirm()
	_main._process(0.0)
	assert_false(_main.store.items.has(14))
	assert_eq(_main.store.stock("test:scrap"), scrap + 4.0)


func test_an_armed_resident_draws_its_weapon_only_when_it_needs_it() -> void:
	# The blade is kept by a fallen resident: no one is armed, then the view follows.
	var view: ResidentView = _main.residents().resident_view(3)
	assert_false(view.shows_weapon())
	view.show_state({"weapon": 12})
	assert_true(view.is_armed())
	# At home and at peace the weapon stays away (R.52); out on an errand or in a fight, no.
	assert_false(view.shows_weapon())
	view.set_fighting(true)
	assert_true(view.shows_weapon())
	view.set_fighting(false)


func test_equipment_events_have_a_sound_and_a_text() -> void:
	for type: String in ["item_equipped", "item_unequipped", "craft_ready", "craft_collected"]:
		assert_true(Audio.EVENT_SOUNDS.has(type))
		assert_ne(EventText.floating(_main.content, {"type": type}), "")
	_main.feed().push("")
	GameEvents.sim_event_received.emit({"type": "item_received", "def": "test:blade"})
	assert_eq(_main.feed().last_text, "Received: Blade")
	GameEvents.sim_event_received.emit(
		{"type": "item_scrapped", "def": "test:wire", "reason": "inventory_full"}
	)
	assert_eq(_main.feed().last_text, "Inventory full, recycled: Wire")


func test_the_inventory_opens_from_the_hud() -> void:
	var button: Button = _main.hud_buttons().get_node("InventoryButton")
	assert_true(button.visible)
	button.pressed.emit()
	assert_not_null(_main.screens().find(InventoryScreen))


func test_identical_items_share_one_card() -> void:
	var screen: InventoryScreen = _inventory()
	assert_eq(screen.card_list().shown_keys(), ["test:coverall", "test:blade"])
	assert_string_contains(screen.shown_text(), "×2")
	assert_string_contains(screen.shown_text(), "In stock: 1 · Worn: 1")
	var card: Control = screen.card_list().card_of("test:coverall")
	assert_eq(card.find_children("*", "Button", true, false).size(), 4)
	# Recycling the stored copy leaves the worn one: the other card is not built again.
	var blade: Control = screen.card_list().card_of("test:blade")
	var built: int = screen.card_list().built_count()
	screen.scrap(14).press_confirm()
	_main._process(0.0)
	assert_eq(screen.listed_items(), [12, 11] as Array[int])
	assert_eq(screen.card_list().card_of("test:blade"), blade)
	assert_eq(screen.card_list().built_count(), built + 1)


func test_the_wearers_of_a_type_can_take_it_off() -> void:
	_main.send_command({"type": "equip_item", "resident": 5, "item": 14})
	_main._process(0.0)
	var screen: InventoryScreen = _inventory()
	assert_eq(screen.buttons("Wearers…").size(), 1)
	var dialog: WearersDialog = screen.wearers("test:coverall")
	assert_eq(dialog.buttons("Take off").size(), 2)
	dialog.buttons("Take off")[0].pressed.emit()
	_main._process(0.0)
	assert_eq(dialog.buttons("Take off").size(), 1)


func test_selling_a_common_item_adds_its_value_at_once() -> void:
	var screen: InventoryScreen = _inventory()
	var money: float = _main.store.stock("test:cells")
	assert_null(screen.sell([14] as Array[int]))
	_main._process(0.0)
	assert_false(_main.store.items.has(14))
	assert_eq(_main.store.stock("test:cells"), money + 8.0)


func test_selling_several_items_asks_a_confirmation() -> void:
	_main.send_command({"type": "unequip_item", "resident": 3, "slot": "outfit"})
	_main._process(0.0)
	var screen: InventoryScreen = _inventory()
	assert_eq(screen.buttons("Sell all (×2)").size(), 1)


func test_the_sheet_of_a_stored_item_sells_it() -> void:
	var screen: InventoryScreen = _inventory()
	var dialog: EquipDialog = screen.equip(14)
	assert_null(dialog.sell_item())
	_main._process(0.0)
	assert_false(_main.store.items.has(14))


func _inventory() -> InventoryScreen:
	InventoryScreen.new().show_inventory(_main, _main.screens())
	return _main.screens().find(InventoryScreen)


func _sheet(id: int) -> ResidentSheet:
	var sheet: ResidentSheet = ResidentSheet.new()
	sheet.show_for(_main, _main.screens(), id)
	return sheet
