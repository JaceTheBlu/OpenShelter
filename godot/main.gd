class_name Main
extends Node
## Main scene: owns the `SimulationBridge`, the only node that calls it (docs/ARCHITECTURE.md § 7).
##
## Loads the packs at start. On error, shows the data error screen; otherwise starts a game and
## sends its full snapshot, then every frame advances it, sends its events and the incremental
## snapshot (docs/PERFORMANCE.md § 5) through `GameEvents`, and shows the elapsed game time.

const DATA_ERROR_SCREEN: PackedScene = preload("res://ui/data_error_screen.tscn")
const MS_PER_SECOND: int = 1000
const SECONDS_PER_MINUTE: int = 60
const SECONDS_PER_HOUR: int = 3600

## Directory of the packs (one sub-directory per pack), as a `res://` or file system path.
@export var packs_path: String = "res://../packs"

var _bridge: SimulationBridge = SimulationBridge.new()
## Real time not yet sent to the simulation (less than a millisecond).
var _pending_ms: float = 0.0
var _shown_seconds: int = -1

@onready var _game_time_label: Label = $GameTimeLabel


func _ready() -> void:
	var errors: Array = _bridge.load_packs(ProjectSettings.globalize_path(packs_path))
	if not errors.is_empty():
		_show_data_errors(errors)
		return
	var seed_generator: RandomNumberGenerator = RandomNumberGenerator.new()
	seed_generator.randomize()
	_bridge.new_game(seed_generator.randi())
	GameEvents.game_started.emit()
	var snapshot: Dictionary = _bridge.get_snapshot()
	GameEvents.snapshot_received.emit(snapshot)
	_show_game_time(snapshot)


func _process(delta: float) -> void:
	_pending_ms += delta * MS_PER_SECOND
	var whole_ms: int = floori(_pending_ms)
	_pending_ms -= whole_ms
	_bridge.advance(whole_ms)
	for event: Dictionary in _bridge.drain_events():
		GameEvents.sim_event_received.emit(event)
	var changes: Dictionary = _bridge.get_changes()
	GameEvents.changes_received.emit(changes)
	_show_game_time(changes)


## `true` if a game is running (the packs were loaded without error).
func is_game_running() -> bool:
	return is_processing()


func _show_data_errors(errors: Array) -> void:
	set_process(false)
	_game_time_label.hide()
	var screen: DataErrorScreen = DATA_ERROR_SCREEN.instantiate()
	add_child(screen)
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
