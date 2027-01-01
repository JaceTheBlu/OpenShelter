class_name Notifications
extends Node
## System notifications while the game is in the background (docs/ROADMAP.md T5.19,
## GAME_RULES § 12.9, ADR-013): scheduled from `notification_forecast` when the application
## pauses, all cancelled when it comes back. Through the Android plugin
## `OpenShelterNotifications`; without it (desktop, editor) nothing happens.

const SINGLETON: String = "OpenShelterNotifications"
## Kinds of the forecast; each has a switch `notify_<kind>` in the options and a text
## `ui.notifications.<kind>`.
const KINDS: Array[String] = [
	"production_ready",
	"craft_ready",
	"explorer_returned",
	"quest_arrived",
	"birth",
	"child_grown",
	"objective_reroll_ready",
	"robot_returned",
]
## Kind shown once for all its forecasts, when the last of them is due (Q-241).
const GROUPED: String = "production_ready"
## Shortest delay of a notification, in seconds: one that fires as the player leaves is noise.
const MIN_DELAY_S: int = 60
const MS_PER_SECOND: int = 1000

## Used instead of the Android plugin when set (the tests).
static var fake: Object = null

var _game: Main
## The permission is to be asked when the game is shown again (a dialog cannot open on a
## paused application).
var _ask_on_return: bool = false


## The plugin of the platform, or `null`.
static func plugin() -> Object:
	if fake != null:
		return fake
	return Engine.get_singleton(SINGLETON) if Engine.has_singleton(SINGLETON) else null


## What to schedule for `forecast` (the query, sorted by delay): `{"kind", "delay_s"}` per
## notification, for the kinds accepted by `wanted`.
static func plan(forecast: Array, wanted: Callable) -> Array[Dictionary]:
	var list: Array[Dictionary] = []
	var grouped: Dictionary = {}
	for entry: Dictionary in forecast:
		var kind: String = entry.get("kind", "")
		if not kind in KINDS or not wanted.call(kind):
			continue
		var delay_ms: int = entry.get("delay_ms", 0)
		var delay_s: int = maxi(ceili(float(delay_ms) / MS_PER_SECOND), MIN_DELAY_S)
		if kind != GROUPED:
			list.append({"kind": kind, "delay_s": delay_s})
		elif grouped.is_empty():
			grouped = {"kind": kind, "delay_s": delay_s}
			list.append(grouped)
		else:
			var latest: int = grouped["delay_s"]
			grouped["delay_s"] = maxi(latest, delay_s)
	return list


## Follows `game`, and drops what a previous run left waiting.
func setup(game: Main) -> void:
	_game = game
	Options.changed.connect(_on_option_changed)
	_cancel_all()


func _notification(what: int) -> void:
	match what:
		NOTIFICATION_APPLICATION_PAUSED:
			_schedule()
		NOTIFICATION_APPLICATION_RESUMED:
			_cancel_all()
			if _ask_on_return:
				_ask_on_return = false
				_request_permission()


func _schedule() -> void:
	var target: Object = plugin()
	if target == null or not _in_game() or not _enabled():
		return
	_cancel_all()
	var answer: Variant = _game.ask("notification_forecast")
	var forecast: Array = answer if answer is Array else []
	var planned: Array[Dictionary] = plan(forecast, _wants)
	for index: int in planned.size():
		var kind: String = planned[index]["kind"]
		var delay_s: int = planned[index]["delay_s"]
		target.call(
			"schedule",
			index,
			delay_s,
			tr("ui.notifications.title"),
			tr("ui.notifications." + kind),
			tr("ui.notifications.channel")
		)
	# The permission is asked once, the first time the player leaves the game.
	var asked: bool = Options.value("notifications_asked")
	if not asked and not target.call("has_permission"):
		_ask_on_return = true


## `true` while a game is loaded and shown (not on the title screen).
func _in_game() -> bool:
	return _game != null and _game.is_game_running() and _game.screens().find(TitleScreen) == null


func _cancel_all() -> void:
	var target: Object = plugin()
	if target != null:
		target.call("cancel_all")


func _request_permission() -> void:
	var target: Object = plugin()
	if target == null or not _enabled() or target.call("has_permission"):
		return
	Options.set_value("notifications_asked", true)
	target.call("request_permission")


func _enabled() -> bool:
	return Options.value("notifications")


func _wants(kind: String) -> bool:
	return Options.value("notify_" + kind)


## Turning the notifications on asks for the permission at once.
func _on_option_changed(key: String) -> void:
	if key != "notifications":
		return
	if _enabled():
		_request_permission()
	else:
		_ask_on_return = false
		_cancel_all()
