class_name NumberFormat
extends RefCounted
## The one way numbers are written for the player (docs/ROADMAP.md R.03): decimal comma and
## grouped thousands in French, decimal point and commas in English. The space of French is a
## no-break space (U+00A0): the font of the theme has no narrow one (docs/QUESTIONS.md Q-170).

const NO_BREAK_SPACE: String = "\u00a0"
const GROUP: int = 3


## `value` with its thousands grouped: `12 345` in French, `12,345` in English.
static func integer(value: int) -> String:
	var digits: String = str(absi(value))
	var separator: String = NO_BREAK_SPACE if _french() else ","
	var at: int = digits.length() - GROUP
	while at > 0:
		digits = digits.insert(at, separator)
		at -= GROUP
	return "-" + digits if value < 0 else digits


## `value` rounded to `decimals` digits after the decimal separator of the language.
static func decimal(value: float, decimals: int) -> String:
	var text: String = "%.*f" % [decimals, absf(value)]
	var parts: PackedStringArray = text.split(".")
	var result: String = integer(parts[0].to_int())
	if parts.size() > 1:
		result += ("," if _french() else ".") + parts[1]
	var negative: bool = value < 0.0 and text.to_float() > 0.0
	return "-" + result if negative else result


static func _french() -> bool:
	return TranslationServer.get_locale().begins_with("fr")
