extends Node
## Options of the player (autoload `Options`, docs/ROADMAP.md T1.46): loaded from
## `user://settings.cfg` at start, applied at once and saved on every change. They only change the
## display and the sound, never the game.

## The option `key` changed (and is applied).
signal changed(key: String)
## The device was asked to vibrate (for the tests: no effect on a desktop).
signal vibrated

const PATH: String = "user://settings.cfg"
const SECTION: String = "options"
const DEFAULTS: Dictionary = {
	"music_volume": 0.7,
	"effects_volume": 0.9,
	"language": "",
	"text_size": 0,
	# The indicator of the game time on the HUD (R.37): not needed to play.
	"show_play_time": false,
	"vibration": true,
	"power_saving": false,
	# No ornamental movement, and no walk from room to room (docs/ROADMAP.md R.16).
	"reduced_motion": false,
	# No camera shake, no flicker, fewer particles (docs/ROADMAP.md R.49).
	"reduce_effects": false,
	"fullscreen": false,
	# The welcome tutorial (docs/ROADMAP.md R.05): finished or skipped, and asked again.
	"tutorial_done": false,
	"tutorial_replay": false,
	# System notifications on a mobile (T5.19), in all and per kind of forecast; whether the
	# permission was already asked.
	"notifications": true,
	"notifications_asked": false,
	"notify_production_ready": true,
	"notify_craft_ready": true,
	"notify_explorer_returned": true,
	"notify_quest_arrived": true,
	"notify_birth": true,
	"notify_child_grown": true,
	"notify_objective_reroll_ready": true,
	"notify_robot_returned": true,
}
## Factor of the font sizes for each value of `text_size`.
const TEXT_SCALES: Array[float] = [1.0, 1.15, 1.3]
const LANGUAGES: Array[String] = ["fr", "en"]
const SAVING_FPS: int = 30
## Time without input after which a mobile saves energy, in seconds (docs/PERFORMANCE.md § 6).
const IDLE_AFTER: float = 30.0
const VIBRATION_MS: int = 25
## Simulation events felt on the device (a resident put in a room).
const FELT_EVENTS: Array[String] = ["resident_assigned", "residents_swapped"]

## File of the options (changed by the tests).
var path: String = PATH
## The frame rate drops after `IDLE_AFTER` without input (a mobile; changed by the tests).
var idle_saving: bool = OS.has_feature("mobile")

var _idle: float = 0.0
var _values: Dictionary = DEFAULTS.duplicate()


func _ready() -> void:
	get_tree().node_added.connect(_on_node_added)
	GameEvents.sim_event_received.connect(_on_sim_event)
	load_file()


func _process(delta: float) -> void:
	var was: bool = is_idle()
	_idle += delta
	if is_idle() != was:
		_apply_frame_rate()


## Any touch, click or key wakes the display.
func _input(event: InputEvent) -> void:
	if event is InputEventJoypadMotion:
		return
	var was: bool = is_idle()
	_idle = 0.0
	if was:
		_apply_frame_rate()


## `true` if nothing was touched for `IDLE_AFTER`, where it counts.
func is_idle() -> bool:
	return idle_saving and _idle >= IDLE_AFTER


## Value of the option `key`.
func value(key: String) -> Variant:
	return _values.get(key)


## Sets, applies and saves the option `key`; an unknown key or a value of another type is
## ignored.
func set_value(key: String, new_value: Variant) -> void:
	if not DEFAULTS.has(key) or typeof(new_value) != typeof(DEFAULTS[key]):
		return
	if _values[key] == new_value:
		return
	_values[key] = new_value
	_apply(key)
	_save_file()
	changed.emit(key)


## Current language: the chosen one, else the one of the system (`en` if not offered).
func language() -> String:
	var locale: String = TranslationServer.get_locale().left(2)
	return locale if locale in LANGUAGES else "en"


## Reads the file (defaults for what it lacks or gets wrong) and applies every option.
func load_file() -> void:
	var file: ConfigFile = ConfigFile.new()
	var found: bool = file.load(path) == OK
	for key: String in DEFAULTS:
		var read: Variant = file.get_value(SECTION, key, DEFAULTS[key]) if found else DEFAULTS[key]
		_values[key] = read if typeof(read) == typeof(DEFAULTS[key]) else DEFAULTS[key]
		_apply(key)


## Back to the defaults, without writing the file (for the tests).
func reset() -> void:
	for key: String in DEFAULTS:
		_values[key] = DEFAULTS[key]
		_apply(key)


## Makes the device vibrate shortly, unless the player turned it off.
func vibrate() -> void:
	if not _values["vibration"]:
		return
	Input.vibrate_handheld(VIBRATION_MS)
	vibrated.emit()


func _save_file() -> void:
	var file: ConfigFile = ConfigFile.new()
	for key: String in _values:
		file.set_value(SECTION, key, _values[key])
	var error: Error = file.save(path)
	if error != OK:
		push_warning("options %s: %s" % [path, error_string(error)])


func _apply(key: String) -> void:
	match key:
		"music_volume":
			_apply_volume(Audio.MUSIC_BUS, key)
		"effects_volume":
			_apply_volume(Audio.EFFECTS_BUS, key)
		"language":
			var locale: String = _values[key]
			if not locale.is_empty():
				TranslationServer.set_locale(locale)
		"text_size":
			var index: int = _values[key]
			UiTheme.apply(get_tree(), TEXT_SCALES[clampi(index, 0, TEXT_SCALES.size() - 1)])
		"power_saving", "reduced_motion":
			_apply_power_saving()
		"reduce_effects":
			Motion.effects_reduced = _values[key]
			Particles.apply_detail(get_tree())
		"fullscreen":
			_apply_fullscreen()


func _apply_power_saving() -> void:
	var saving: bool = _values["power_saving"]
	_apply_frame_rate()
	Motion.reduced = saving or _values["reduced_motion"]
	Particles.apply_detail(get_tree())


func _apply_frame_rate() -> void:
	var saving: bool = _values["power_saving"]
	Engine.max_fps = SAVING_FPS if saving or is_idle() else 0


func _apply_volume(bus: StringName, key: String) -> void:
	var volume: float = _values[key]
	var index: int = AudioServer.get_bus_index(bus)
	AudioServer.set_bus_volume_db(index, linear_to_db(clampf(volume, 0.0, 1.0)))
	AudioServer.set_bus_mute(index, volume <= 0.0)


## Desktop only: a mobile application is always full screen.
func _apply_fullscreen() -> void:
	var full: bool = _values["fullscreen"]
	if OS.has_feature("mobile") or DisplayServer.get_name() == "headless":
		return
	var mode: DisplayServer.WindowMode = (
		DisplayServer.WINDOW_MODE_FULLSCREEN if full else DisplayServer.WINDOW_MODE_WINDOWED
	)
	DisplayServer.window_set_mode(mode)


func _on_node_added(node: Node) -> void:
	if node is BaseButton:
		var button: BaseButton = node
		if not button.pressed.is_connected(vibrate):
			button.pressed.connect(vibrate)


func _on_sim_event(event: Dictionary) -> void:
	var type: String = event.get("type", "")
	if type in FELT_EVENTS:
		vibrate()
