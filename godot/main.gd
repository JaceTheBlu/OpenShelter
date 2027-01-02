class_name Main
extends Node
## Main scene: owns the `SimulationBridge`, the only node that calls it (docs/ARCHITECTURE.md § 7).
##
## Loads the packs at start. On error, shows the data error screen; otherwise starts a game and
## sends its full snapshot, then every frame advances it, sends its events and the incremental
## snapshot (docs/PERFORMANCE.md § 5) through `GameEvents`. The views read the last snapshots in
## `store` and act through `send_command`, `ask` and `room_detail`.
##
## Menus (T1.45): with `show_title` (the scene `boot.tscn`, run by the project), the title screen
## is shown first and a game starts only when it is chosen there.
##
## Saves (T1.26): the game is saved to `save_path` every `AUTOSAVE_MS` of game time, when the
## application goes to the background or is closed, and from the pause menu. At start, a save is
## loaded if there is one; the time spent away is caught up (`catch_up`) and, from
## `MIN_REPORT_MS`, the offline report is shown. Same on return from the background.

const DATA_ERROR_SCREEN: PackedScene = preload("res://ui/data_error_screen.tscn")
const MS_PER_SECOND: int = 1000
const SECONDS_PER_MINUTE: int = 60
const SECONDS_PER_HOUR: int = 3600
## Game time between two automatic saves.
const AUTOSAVE_MS: int = 60000
## Shortest time away for which the offline report is shown (docs/QUESTIONS.md Q-040).
const MIN_REPORT_MS: int = 60000
## Margins of the part of the screen left free by the HUD and the room panel, when the camera
## focuses on a room (T1.34): resource bar at the top, buttons at the bottom, panel on the right.
const FOCUS_TOP: float = 80.0
const FOCUS_BOTTOM: float = 88.0
const FOCUS_SIDE: float = 16.0
## Version of the envelope of the save file: `{"envelope", "saved_at", "game"}`.
const SAVE_ENVELOPE: int = 1

## Directory of the packs (one sub-directory per pack), as a `res://` or file system path. An
## exported game reads instead the copy of its bundled packs (`PackInstaller`, ADR-012).
@export var packs_path: String = "res://../packs"
## Seed of a new game; a negative value draws one at random.
@export var game_seed: int = -1
## Save file; empty: no save is read or written (tests).
@export var save_path: String = "user://saves/shelter.json"
## Shows the title screen first; without it a game is loaded or started at once.
@export var show_title: bool = false

## Loaded content (definitions, textures, texts); `null` if the packs could not be loaded.
var content: Content
## Last snapshots received from the bridge.
var store: SnapshotStore = SnapshotStore.new()
## Drag of an item of the inventory on a resident (T1.54).
var item_drag: ItemDrag = ItemDrag.new()
## The welcome tutorial (R.05).
var tutorial: Tutorial

var _bridge: SimulationBridge = SimulationBridge.new()
var _extras: ExtrasHud
var _calendar: CalendarClock = CalendarClock.new()
## Real time not yet sent to the simulation (less than a millisecond).
var _pending_ms: float = 0.0
var _shown_seconds: int = -1
## Game time of the next automatic save.
var _next_save_ms: int = AUTOSAVE_MS
## `true` while the pause menu is open: the game does not advance.
var _paused: bool = false
## `true` while a game is loaded and shown (not on the title screen).
var _has_game: bool = false
## Wall time when the application went to the background (Unix seconds), or `-1`.
var _background_since: float = -1.0

@onready var _shelter: ShelterView = $World/Shelter
@onready var _camera: ShelterCamera = $World/Camera
@onready var _residents: ResidentLayer = $World/Shelter/Residents
@onready var _game_time_label: Label = $Hud/GameTimeLabel
@onready var _resource_bar: ResourceBar = $Hud/ResourceBar
@onready var _build_menu: BuildMenu = $Hud/BuildMenu
@onready var _feed: NotificationFeed = $Toasts/NotificationFeed
@onready var _screens: ScreenManager = $Screens/ScreenManager
@onready var _buttons: HBoxContainer = $Hud/Buttons
@onready var _build_button: Button = $Hud/Buttons/BuildButton
@onready var _residents_button: Button = $Hud/Buttons/ResidentsButton
@onready var _inventory_button: Button = $Hud/Buttons/InventoryButton
@onready var _outside_button: Button = $Hud/Buttons/OutsideButton
@onready var _quest_button: Button = $Hud/Buttons/QuestButton
@onready var _incidents: IncidentLayer = $World/Shelter/Incidents
@onready var _effects: EffectsLayer = $World/Shelter/Effects
@onready var _combat: CombatLayer = $World/Shelter/Combat
@onready var _fallen: FallenLayer = $World/Shelter/Fallen
@onready var _robots: RobotLayer = $World/Shelter/Robots
@onready var _visitor: VisitorLayer = $World/Shelter/Visitor
@onready var _decor: SeasonDecor = $World/Shelter/Decor
@onready var _menu_button: Button = $Hud/Buttons/MenuButton


func _ready() -> void:
	if SmokeTest.requested():
		SmokeTest.run.call_deferred(self)
	Options.changed.connect(_on_option_changed)
	var packs_dir: String = _packs_dir()
	var errors: Array = _bridge.load_packs(packs_dir)
	if not errors.is_empty():
		_show_data_errors(errors)
		return
	content = Content.new(_bridge.get_definitions(), packs_dir)
	content.install_translations(_pack_texts())
	_shelter.setup(self)
	_residents.setup(self, _shelter)
	_residents.card = DragCard.new()
	$Hud.add_child(_residents.card)
	_resource_bar.setup(self)
	_build_menu.setup(self, _shelter)
	_incidents.setup(self, _shelter)
	_combat.setup(self, _shelter, _residents)
	_fallen.setup(self, _shelter)
	_robots.setup(self, _shelter)
	_visitor.setup(self, _shelter)
	_decor.setup(self, _shelter)
	($World/Shelter/Airlock as AirlockExit).setup(self, _shelter)
	_extras = ExtrasHud.new()
	add_child(_extras)
	_extras.setup(self, _buttons, $Hud)
	var announcer: ArrivalAnnouncer = ArrivalAnnouncer.new()
	add_child(announcer)
	announcer.setup(self)
	_feed.setup(self)
	var notifications: Notifications = Notifications.new()
	add_child(notifications)
	notifications.setup(self)
	tutorial = Tutorial.new()
	# Above the screens: its step "build" frames the button of the carousel (R.15).
	$Screens.add_child(tutorial)
	tutorial.setup(self)
	_effects.setup(self, _shelter)
	GameEvents.room_selected.connect(_open_room_panel)
	_build_button.pressed.connect(_build_menu.open)
	_build_menu.mode_changed.connect(func(active: bool) -> void: _buttons.visible = not active)
	_residents_button.pressed.connect(open_resident_list)
	_menu_button.pressed.connect(open_pause_menu)
	_inventory_button.pressed.connect(_open_inventory)
	_inventory_button.visible = content.equipment.has_items()
	_outside_button.pressed.connect(ExplorersScreen.open_for.bind(self))
	_outside_button.visible = content.outside.enabled()
	var quests: QuestAnnouncer = QuestAnnouncer.new()
	add_child(quests)
	quests.setup(self)
	_quest_button.pressed.connect(QuestMapScreen.open_for.bind(self))
	GameEvents.changes_received.connect(_show_quest_button)
	GameEvents.snapshot_received.connect(_show_quest_button)
	var returns: ReturnAnnouncer = ReturnAnnouncer.new()
	add_child(returns)
	returns.setup(self)
	_screens.back_on_empty.connect(open_pause_menu)
	_screens.screen_closed.connect(_on_screen_closed)
	$Screens.add_child(item_drag)
	item_drag.setup(self, _screens)
	_shelter.room_clicked.connect(_on_room_clicked)
	_camera.keep_top = AirlockExit.TOP
	_camera.top_inset = _hud_height()
	_resource_bar.resized.connect(func() -> void: _camera.set_top_inset(_hud_height()))
	_camera.frame(_shelter.view_bounds(), _shelter.start_corner())
	_camera.clicked.connect(_on_world_clicked)
	_camera.grab_tapped.connect(_on_resident_tapped)
	_camera.grab_started = func(at: Vector2) -> bool:
		return _residents.begin_drag(_shelter.to_local(at), _touch_radius())
	_camera.grab_moved = func(at: Vector2) -> void: _residents.drag_to(_shelter.to_local(at))
	_camera.grab_released = func(at: Vector2) -> void: _residents.end_drag(_shelter.to_local(at))
	if show_title:
		_open_title()
	elif not _load_saved_game():
		if _has_save():
			SaveStorage.set_aside(save_path)
		_start_new_game()


func _notification(what: int) -> void:
	if not _has_game:
		return
	# On mobile the application stops in the background: the time away is caught up on return.
	# On desktop it keeps running when it loses the focus: it is only saved.
	match what:
		NOTIFICATION_APPLICATION_PAUSED:
			save_now()
			_background_since = Time.get_unix_time_from_system()
		NOTIFICATION_APPLICATION_RESUMED:
			if _background_since >= 0.0:
				var now: float = Time.get_unix_time_from_system()
				var away_ms: int = floori((now - _background_since) * MS_PER_SECOND)
				_background_since = -1.0
				catch_up(away_ms)
		NOTIFICATION_APPLICATION_FOCUS_OUT:
			save_now()
		NOTIFICATION_WM_CLOSE_REQUEST:
			save_now()


func _exit_tree() -> void:
	if content != null:
		content.remove_translations()


func _process(delta: float) -> void:
	if _paused or not _has_game:
		return
	_pending_ms += delta * MS_PER_SECOND
	var whole_ms: int = floori(_pending_ms)
	_pending_ms -= whole_ms
	_calendar.check(self, delta)
	_bridge.advance(whole_ms)
	for event: Dictionary in _bridge.drain_events():
		GameEvents.sim_event_received.emit(event)
	var changes: Dictionary = _bridge.get_changes()
	store.apply(changes)
	GameEvents.changes_received.emit(changes)
	_show_game_time(changes)
	var time_ms: int = changes.get("time_ms", 0)
	if time_ms >= _next_save_ms:
		save_now()


## Saves the game to `save_path`; `false` if there is no game, no path or the writing failed.
func save_now() -> bool:
	var game: String = _bridge.save()
	var time_ms: int = store.header.get("time_ms", 0)
	_next_save_ms = time_ms + AUTOSAVE_MS
	if save_path.is_empty() or game.is_empty():
		return false
	var envelope: Dictionary = {
		"envelope": SAVE_ENVELOPE, "saved_at": Time.get_unix_time_from_system(), "game": game
	}
	DirAccess.make_dir_recursive_absolute(save_path.get_base_dir())
	var error: Error = SaveStorage.write_save(save_path, JSON.stringify(envelope))
	if error != OK:
		push_warning("save %s: %s" % [save_path, error_string(error)])
	return error == OK


## Advances the game by `offline_ms` of time away (`catch_up`) and, from `MIN_REPORT_MS`, shows
## the offline report.
func catch_up(offline_ms: int) -> void:
	if offline_ms <= 0:
		return
	var report: Dictionary = _bridge.catch_up(offline_ms)
	_bridge.drain_events()
	_send_snapshot()
	# After the catch-up (docs/GAME_RULES.md § 12.8): its events reach the next frame.
	_calendar.send(self)
	if offline_ms >= MIN_REPORT_MS and not report.is_empty():
		var screen: OfflineReportScreen = OfflineReportScreen.new()
		_screens.open(screen)
		screen.show_report(self, _screens, report)


## Opens the pause menu: the game stops until it is closed.
func open_pause_menu() -> void:
	if not _has_game or _screens.find(PauseMenu) != null:
		return
	var menu: PauseMenu = PauseMenu.new()
	_screens.open(menu)
	menu.show_menu(self, _screens)
	menu.title_requested.connect(_back_to_title)
	menu.options_requested.connect(_open_options)
	_paused = true


## `true` while the pause menu stops the game.
func is_paused() -> bool:
	return _paused


## Saves and quits the application.
func quit() -> void:
	save_now()
	get_tree().quit()


## `true` if a game is running (the packs were loaded without error).
func is_game_running() -> bool:
	return content != null


## Applies `command` (`{"type": …}`); on refusal, reports the error code through
## `GameEvents.command_failed`. Returns `true` if the command was applied.
func send_command(command: Dictionary) -> bool:
	var answer: Dictionary = _bridge.apply(command)
	var ok: bool = answer.get("ok", false)
	if not ok:
		var code: String = answer.get("error", "")
		GameEvents.command_failed.emit(code)
	return ok


## Value of the query `query_name` of the core with `args`, or `null` if it failed.
func ask(query_name: String, args: Dictionary = {}) -> Variant:
	var answer: Dictionary = _bridge.query(query_name, args)
	var ok: bool = answer.get("ok", false)
	if not ok:
		push_warning("query %s: %s" % [query_name, answer.get("error", "")])
		return null
	return answer.get("value")


## Fit of resident `resident_id` for the work of room `room_id` (`aptitude_fit` of the bridge:
## `{"aptitude", "value", "best"}`), or `{}` if one of them does not exist.
func aptitude_fit(resident_id: int, room_id: int) -> Dictionary:
	var fit: Variant = ask("aptitude_fit", {"resident": resident_id, "room": room_id})
	return fit if fit is Dictionary else {}


## Detail of room `room_id` for its panel (`{}` if it does not exist).
func room_detail(room_id: int) -> Dictionary:
	return _bridge.get_room(room_id)


## View of the shelter (for the tests).
func shelter() -> ShelterView:
	return _shelter


## Residents of the shelter view (for the tests).
func residents() -> ResidentLayer:
	return _residents


## Bar of the resources (for the tests).
func resource_bar() -> ResourceBar:
	return _resource_bar


## Incidents of the shelter view (for the tests).
func incidents() -> IncidentLayer:
	return _incidents


## Build menu (for the tests).
func build_menu() -> BuildMenu:
	return _build_menu


## Messages at the bottom right of the screen (for the tests).
func feed() -> NotificationFeed:
	return _feed


## Buttons of the HUD: build, residents, menu (for the tests).
func hud_buttons() -> HBoxContainer:
	return _buttons


## Screen manager: panels, dialogs, menus.
func screens() -> ScreenManager:
	return _screens


## Camera of the shelter view (for the tests).
func camera() -> ShelterCamera:
	return _camera


## The quests are reached from the HUD once there is an office.
func _show_quest_button(_changes: Dictionary) -> void:
	var office: bool = not store.teams.is_empty()
	for room: Dictionary in store.rooms.values():
		var def_id: String = room.get("def", "")
		office = office or content.room_def(def_id).get("quest_office") is Dictionary
	_quest_button.visible = office


## Loads the game of `save_path` and catches up the time away; `false` if there is none or it
## cannot be loaded (then a new game starts and the error is shown).
func _load_saved_game() -> bool:
	if save_path.is_empty() or not SaveStorage.has_save(save_path):
		return false
	# `JSON.parse` rather than `parse_string`: an unreadable save is a handled case, not an error.
	var json: JSON = JSON.new()
	var parsed: Variant = json.data if json.parse(SaveStorage.read_save(save_path)) == OK else null
	var envelope: Dictionary = parsed if parsed is Dictionary else {}
	var content_text: Variant = envelope.get("game")
	var game: String = content_text if content_text is String else ""
	var answer: Dictionary = _bridge.load_save(game)
	var ok: bool = answer.get("ok", false)
	if not ok:
		var code: String = answer.get("error", "invalid_save")
		GameEvents.command_failed.emit(code)
		return false
	_has_game = true
	GameEvents.game_started.emit()
	_send_snapshot()
	_next_save_ms = store.header.get("time_ms", 0) + AUTOSAVE_MS
	var stamp: Variant = envelope.get("saved_at")
	var saved_at: float = stamp if stamp is float else Time.get_unix_time_from_system()
	var away: float = Time.get_unix_time_from_system() - saved_at
	catch_up(maxi(floori(away * MS_PER_SECOND), 0))
	_calendar.send(self)
	return true


## File system path of the packs: `packs_path`, or in an exported game the copy of its bundled
## packs in `user://packs` (made or updated here).
func _packs_dir() -> String:
	if not PackInstaller.is_needed():
		return ProjectSettings.globalize_path(packs_path)
	var error: Error = PackInstaller.install()
	if error != OK:
		push_error("packs copy to %s: %s" % [PackInstaller.INSTALLED, error_string(error)])
	return ProjectSettings.globalize_path(PackInstaller.INSTALLED)


## `game_seed`, or a random seed when it is negative.
func _new_seed() -> int:
	if game_seed >= 0:
		return game_seed
	var seed_generator: RandomNumberGenerator = RandomNumberGenerator.new()
	seed_generator.randomize()
	return seed_generator.randi()


func _start_new_game(mode: String = "", shelter_name: String = "", seed_value: int = -1) -> void:
	var game_seed_value: int = seed_value if seed_value >= 0 else _new_seed()
	_bridge.new_game(game_seed_value, mode, shelter_name)
	_has_game = true
	_pending_ms = 0.0
	_next_save_ms = AUTOSAVE_MS
	GameEvents.game_started.emit()
	_send_snapshot()
	_calendar.send(self)


## Shows the title screen; `error` (translated) says why the save could not be continued.
func _open_title(error: String = "") -> void:
	_has_game = false
	_set_hud_visible(false)
	Audio.set_mood(Audio.TITLE)
	var title: TitleScreen = TitleScreen.new()
	title.continue_chosen.connect(_continue_game.bind(title))
	title.new_chosen.connect(_ask_new_game.bind(title))
	title.options_chosen.connect(_open_options)
	title.credits_chosen.connect(_open_credits)
	title.quit_chosen.connect(quit)
	_screens.open(title, false)
	title.show_menu(content, _has_save(), error)
	TitleScreen.reveal($Screens)


func _has_save() -> bool:
	return not save_path.is_empty() and SaveStorage.has_save(save_path)


func _continue_game(title: TitleScreen) -> void:
	_screens.close(title)
	_set_hud_visible(true)
	TitleScreen.reveal($Screens)
	if not _load_saved_game():
		_open_title(tr("error.invalid_save"))
		_offer_backup()
	elif Options.value("tutorial_replay"):
		tutorial.start()


## The save cannot be loaded: its backup copy is proposed (docs/ROADMAP.md R.06).
func _offer_backup() -> void:
	if not SaveStorage.has_other_backup(save_path):
		return
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_restore_backup)
	dialog.ask(_screens, tr("ui.title.backup_offer"))


func _restore_backup() -> void:
	var error: Error = SaveStorage.restore_backup(save_path)
	if error != OK:
		push_warning("backup of %s: %s" % [save_path, error_string(error)])
		return
	var title: TitleScreen = _screens.find(TitleScreen)
	if title != null:
		_continue_game(title)


## A new game replaces the save: confirmed first when there is one.
func _ask_new_game(title: TitleScreen) -> void:
	if not _has_save():
		_choose_mode(title)
		return
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_choose_mode.bind(title))
	dialog.ask(_screens, tr("ui.title.new_confirm"))


## The screen of the new game asks the name of the shelter (R.25) and the mode (T5.18).
func _choose_mode(title: TitleScreen) -> void:
	var screen: ModeScreen = ModeScreen.new()
	var seed_value: int = _new_seed()
	screen.chosen.connect(_play_new_game.bind(seed_value, title))
	screen.show_modes(self, _screens, seed_value)


func _play_new_game(
	mode: String, shelter_name: String, seed_value: int, title: TitleScreen
) -> void:
	_screens.close(title)
	_set_hud_visible(true)
	TitleScreen.reveal($Screens)
	_start_new_game(mode, shelter_name, seed_value)
	save_now()
	if not Options.value("tutorial_done"):
		tutorial.start()


func _open_credits() -> void:
	var credits: CreditsScreen = CreditsScreen.new()
	credits.show_in(_screens)
	_screens.open(credits)


func _open_options() -> void:
	var options: OptionsScreen = OptionsScreen.new()
	options.show_in(_screens)
	_screens.open(options)


## A new language rewrites every text of the views (and a new level of detail every effect):
## they are rebuilt from a full snapshot.
func _on_option_changed(key: String) -> void:
	if key == "tutorial_replay" and _has_game and Options.value(key):
		tutorial.start()
	if key == "show_play_time":
		_game_time_label.visible = _has_game and Options.value(key)
	if _has_game and key in ["language", "power_saving"]:
		_shown_seconds = -1
		_send_snapshot()


## Saves, closes every screen and shows the title screen.
func _back_to_title() -> void:
	save_now()
	while _screens.count() > 0:
		_screens.close_top()
	_build_menu.cancel()
	tutorial.stop()
	Audio.set_loops([])
	_open_title()


## The parts of the HUD that belong to a game.
func _set_hud_visible(shown: bool) -> void:
	for node: CanvasItem in [_resource_bar, _build_menu, _buttons]:
		node.visible = shown
	_game_time_label.visible = shown and Options.value("show_play_time")
	_extras.set_shown(shown)


func _send_snapshot() -> void:
	var snapshot: Dictionary = _bridge.get_snapshot()
	store.reset(snapshot)
	GameEvents.snapshot_received.emit(snapshot)
	_show_game_time(snapshot)


## Texts of the packs in each of their languages, for `Content.install_translations`.
func _pack_texts() -> Dictionary:
	var texts: Dictionary = {}
	for language: String in content.definitions.get("languages", []):
		var entries: Variant = ask("texts", {"language": language})
		if entries is Dictionary:
			texts[language] = entries
	return texts


func _on_world_clicked(world_point: Vector2) -> void:
	if not _catch_visitor(world_point):
		_shelter.click_at(_shelter.to_local(world_point))


## `true` if the tap at `world_point` caught the visitor (outside the build mode).
func _catch_visitor(world_point: Vector2) -> bool:
	if not _buttons.visible:
		return false
	return _visitor.try_catch(_shelter.to_local(world_point), _touch_radius())


## Opens the sheet of the resident tapped in the shelter view (T2.15), outside the build mode.
func _on_resident_tapped(world_point: Vector2) -> void:
	if _catch_visitor(world_point):
		return
	var id: int = _residents.resident_near(_shelter.to_local(world_point), _touch_radius())
	if id >= 0 and _buttons.visible:
		ResidentSheet.new().show_for(self, _screens, id)


func _on_room_clicked(room_id: int) -> void:
	# The carousel of the build mode leaves the shelter visible, not its rooms.
	if _build_menu.is_open():
		return
	var room: Dictionary = store.rooms.get(room_id, {})
	var def_id: String = room.get("def", "")
	var craft: Variant = room.get("craft")
	var crafted: bool = ItemFormat.is_craft_ready(craft)
	if crafted or (room.get("state", "") == "ready" and not content.is_radio(def_id)):
		send_command({"type": "collect", "room": room_id})
	else:
		GameEvents.room_selected.emit(room_id)
		_focus_room(room_id)


## Height of the screen hidden at the top by the resource bar, laid out or not yet.
func _hud_height() -> float:
	return (
		_resource_bar.position.y
		+ maxf(_resource_bar.size.y, _resource_bar.get_combined_minimum_size().y)
	)


## Half a touch target (`UiStyle.MIN_BUTTON`), in the coordinates of the shelter.
func _touch_radius() -> float:
	return UiStyle.MIN_BUTTON.x / 2.0 / _camera.zoom.x


## Animates the camera onto room `room_id`, in the part of the screen that its panel leaves free
## (T1.34).
func _focus_room(room_id: int) -> void:
	var view: RoomView = _shelter.room_view(room_id)
	if view == null:
		return
	var screen: Vector2 = _camera.get_viewport_rect().size
	var free_area: Rect2 = Rect2(
		Vector2(0, FOCUS_TOP),
		Vector2(screen.x - RoomPanel.WIDTH - FOCUS_SIDE, screen.y - FOCUS_TOP - FOCUS_BOTTOM)
	)
	var rect: Rect2 = Rect2(_shelter.to_global(view.position), view.size)
	_camera.focus_on(rect, free_area)


func _on_screen_closed(screen: Control) -> void:
	if screen is PauseMenu:
		_paused = false
	if screen is RoomPanel:
		_restore_camera.call_deferred()


## Brings the camera back once no room panel is open any more (another room may have been
## selected in between).
func _restore_camera() -> void:
	if _screens.find(RoomPanel) == null:
		_camera.restore()


## Opens the list of the residents.
func open_resident_list() -> void:
	if _screens.find(ResidentList) != null:
		return
	var list: ResidentList = ResidentList.new()
	_screens.open(list)
	list.show_list(self, _screens)


func _open_inventory() -> void:
	if _screens.find(InventoryScreen) == null:
		InventoryScreen.new().show_inventory(self, _screens)


func _open_room_panel(room_id: int) -> void:
	var open: Control = _screens.find(RoomPanel)
	if open != null:
		_screens.close(open)
	var panel: RoomPanel = RoomPanel.new()
	_screens.open(panel, false)
	panel.show_room(self, _screens, room_id)


func _show_data_errors(errors: Array) -> void:
	set_process(false)
	_game_time_label.hide()
	_resource_bar.hide()
	_build_menu.hide()
	_buttons.hide()
	var screen: DataErrorScreen = DATA_ERROR_SCREEN.instantiate()
	_screens.open(screen, false)
	screen.show_errors(errors)
	GameEvents.packs_load_failed.emit(errors)


## Shows the game time of `snapshot` (a full or incremental snapshot).
func _show_game_time(snapshot: Dictionary) -> void:
	var time_ms: int = snapshot.get("time_ms", 0)
	var seconds: int = time_ms / MS_PER_SECOND
	if seconds == _shown_seconds:
		return
	_shown_seconds = seconds
	var clock: String = (
		"%02d:%02d:%02d"
		% [
			seconds / SECONDS_PER_HOUR,
			seconds % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
			seconds % SECONDS_PER_MINUTE
		]
	)
	_game_time_label.text = tr("ui.main.game_time") % clock
