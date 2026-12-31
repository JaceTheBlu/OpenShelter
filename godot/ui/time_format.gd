class_name TimeFormat
extends RefCounted
## Durations of game time shown by the interface.


## `"1 h 05 min"` from one hour, else `"3 min 20 s"`; a negative duration shows as zero.
static func duration(ms: int) -> String:
	var seconds: int = ceili(maxi(ms, 0) / 1000.0)
	if seconds >= 3600:
		var hours: String = TranslationServer.translate("ui.time.hours")
		return hours % [seconds / 3600, seconds % 3600 / 60]
	var minutes: String = TranslationServer.translate("ui.time.minutes")
	return minutes % [seconds / 60, seconds % 60]
