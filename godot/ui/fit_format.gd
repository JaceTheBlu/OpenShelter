class_name FitFormat
extends RefCounted
## Look of the fit of a resident for the work of a room (docs/ROADMAP.md T1.30): the abbreviation
## of the aptitude of the room and the effective value of the resident (`aptitude_fit` of the
## bridge), green when it is the best aptitude of the resident, amber otherwise.

## Best aptitude of the resident (morale bonus, GAME_RULES § 3.4).
const BEST: Color = Color(0.45, 0.88, 0.52)
## Another aptitude is higher.
const OTHER: Color = Color(1.0, 0.8, 0.35)


## `"VIG 4"` for `fit` (`{"aptitude", "value", "best"}`), followed by "(best)" if `with_best`
## and it is the best aptitude of the resident; `""` without aptitude.
static func text(content: Content, fit: Dictionary, with_best: bool = true) -> String:
	if not fit.get("aptitude") is String:
		return ""
	var aptitude: String = fit.get("aptitude")
	var value: Variant = fit.get("value")
	var shown: int = value if value is int else 0
	var line: String = "%s %d" % [content.aptitude_short(aptitude), shown]
	if with_best and fit.get("best", false):
		line += " " + TranslationServer.translate("ui.fit.best")
	return line


## Colour of `fit`.
static func color(fit: Dictionary) -> Color:
	return BEST if fit.get("best", false) else OTHER
