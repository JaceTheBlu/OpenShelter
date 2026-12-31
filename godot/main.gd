class_name Main
extends Node
## Main scene: owns the `SimulationBridge`, the only node that calls it (docs/ARCHITECTURE.md § 7).
##
## Loads the packs at start. On error, shows the data error screen; otherwise starts a game and
## sends its full snapshot, then every frame advances it, sends its events and the incremental
## snapshot (docs/PERFORMANCE.md § 5) through `GameEvents`. The views read the last snapshots in
## `store` and act through `send_command`, `ask` and `room_detail`.

const DATA_ERROR_SCREEN: PackedScene = preload("res://ui/data_error_screen.tscn")
const MS_PER_SECOND: int = 1000
const SECONDS_PER_MINUTE: int = 60
const SECONDS_PER_HOUR: int = 3600

## Directory of the packs (one sub-directory per pack), as a `res://` or file system path.
@export var packs_path: String = "res://../packs"
## Seed of a new game; a negative value draws one at random.
@export var game_seed: int = -1

## Loaded content (definitions, textures, texts); `null` if the packs could not be loaded.
var content: Content
## Last snapshots received from the bridge.
var store: SnapshotStore = SnapshotStore.new()

var _bridge: SimulationBridge = SimulationBridge.new()
## Real time not yet sent to the simulation (less than a millisecond).
var _pending_ms: float = 0.0
var _shown_seconds: int = -1

@onready var _shelter: ShelterView = $World/Shelter
@onready var _camera: ShelterCamera = $World/Camera
@onready var _residents: ResidentLayer = $World/Shelter/Residents
@onready var _game_time_label: Label = $Hud/GameTimeLabel
@onready var _resource_bar: ResourceBar = $Hud/ResourceBar
@onready var _build_menu: BuildMenu = $Hud/BuildMenu
@onready var _feed: NotificationFeed = $Hud/NotificationFeed
@onready var _screens: ScreenManager = $Screens/ScreenManager
@onready var _residents_button: Button = $Hud/ResidentsButton
@onready var _incidents: IncidentLayer = $World/Shelter/Incidents


func _ready() -> void:
	var packs_dir: String = ProjectSettings.globalize_path(packs_path)
	var errors: Array = _bridge.load_packs(packs_dir)
	if not errors.is_empty():
		_show_data_errors(errors)
		return
	content = Content.new(_bridge.get_definitions(), packs_dir)
	content.install_translations(_pack_texts())
	_shelter.setup(self)
	_residents.setup(self, _shelter)
	_resource_bar.setup(self)
	_build_menu.setup(self, _shelter)
	_incidents.setup(self, _shelter)
	_feed.setup(self)
	GameEvents.room_selected.connect(_open_room_panel)
	_residents_button.pressed.connect(open_resident_list)
	_shelter.room_clicked.connect(_on_room_clicked)
	_camera.frame(_shelter.view_bounds(), _shelter.start_corner())
	_camera.clicked.connect(_on_world_clicked)
	_camera.grab_started = func(at: Vector2) -> bool:
		return _residents.begin_drag(_shelter.to_local(at))
	_camera.grab_moved = func(at: Vector2) -> void: _residents.drag_to(_shelter.to_local(at))
	_camera.grab_released = func(at: Vector2) -> void: _residents.end_drag(_shelter.to_local(at))
	_start_new_game()


func _exit_tree() -> void:
	if content != null:
		content.remove_translations()


func _process(delta: float) -> void:
	_pending_ms += delta * MS_PER_SECOND
	var whole_ms: int = floori(_pending_ms)
	_pending_ms -= whole_ms
	_bridge.advance(whole_ms)
	for event: Dictionary in _bridge.drain_events():
		GameEvents.sim_event_received.emit(event)
	var changes: Dictionary = _bridge.get_changes()
	store.apply(changes)
	GameEvents.changes_received.emit(changes)
	_show_game_time(changes)


## `true` if a game is running (the packs were loaded without error).
func is_game_running() -> bool:
	return is_processing()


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


## Screen manager: panels, dialogs, menus.
func screens() -> ScreenManager:
	return _screens


## Camera of the shelter view (for the tests).
func camera() -> ShelterCamera:
	return _camera


func _start_new_game() -> void:
	var game_seed_value: int = game_seed
	if game_seed_value < 0:
		var seed_generator: RandomNumberGenerator = RandomNumberGenerator.new()
		seed_generator.randomize()
		game_seed_value = seed_generator.randi()
	_bridge.new_game(game_seed_value)
	GameEvents.game_started.emit()
	_send_snapshot()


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
	_shelter.click_at(_shelter.to_local(world_point))


func _on_room_clicked(room_id: int) -> void:
	var room: Dictionary = store.rooms.get(room_id, {})
	if room.get("state", "") == "ready":
		send_command({"type": "collect", "room": room_id})
	else:
		GameEvents.room_selected.emit(room_id)


## Opens the list of the residents.
func open_resident_list() -> void:
	if _screens.find(ResidentList) != null:
		return
	var list: ResidentList = ResidentList.new()
	_screens.open(list)
	list.show_list(self, _screens)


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
	_residents_button.hide()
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
