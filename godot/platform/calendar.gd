class_name CalendarClock
extends RefCounted
## Tells the core the local date of the system (docs/ROADMAP.md T5.18, GAME_RULES § 12.8): the
## core has no clock. The date is sent when a game starts, after a catch-up and when the day
## changes; the seasons are decided by the core.

## Seconds between two looks at the system date.
const CHECK_PERIOD: float = 1.0

## Date used instead of the one of the system when not empty (`{"year", "month", "day"}`): the
## tests do not depend on the day they run.
static var fixed_date: Dictionary = {}

var _elapsed: float = 0.0
var _sent: Dictionary = {}


## Local date: `{"year", "month", "day"}`.
static func today() -> Dictionary:
	if not fixed_date.is_empty():
		return fixed_date
	var now: Dictionary = Time.get_date_dict_from_system()
	return {"year": now["year"], "month": now["month"], "day": now["day"]}


## Sends today's date to the game.
func send(game: Main) -> void:
	_sent = today()
	var command: Dictionary = _sent.duplicate()
	command["type"] = "set_calendar_date"
	game.send_command(command)


## Called every frame of `delta` seconds: sends the date again once the day has changed.
func check(game: Main, delta: float) -> void:
	_elapsed += delta
	if _elapsed < CHECK_PERIOD:
		return
	_elapsed = 0.0
	if today() != _sent:
		send(game)
