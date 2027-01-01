class_name RiskFormat
extends RefCounted
## The words of the warning before a departure (R.33). What is missing and how risky it is come
## from the queries `expedition_risk` and `quest_risk` of the core.


## Sentence of `risk` (the answer of the query); `""` when there is nothing to warn about.
## Members are named when `named`.
static func warning(game: Main, risk: Variant, named: bool) -> String:
	if not risk is Dictionary:
		return ""
	var answer: Dictionary = risk
	if answer.get("level") == "safe":
		return ""
	var reasons: Array[String] = []
	var members: Dictionary = {}
	var needed: Dictionary = {}
	var counts: Dictionary = {}
	for factor: Dictionary in answer.get("factors", []):
		var reason: String = factor.get("reason", "")
		if not reasons.has(reason):
			reasons.append(reason)
			members[reason] = PackedStringArray()
		needed[reason] = factor.get("needed", 0)
		counts[reason] = factor.get("value", 0)
		var resident: Variant = factor.get("resident")
		if resident != null:
			var id: int = resident
			var words: PackedStringArray = members[reason]
			var value: int = factor.get("value", 0)
			words.append(_member(game, id, reason, value, named))
			members[reason] = words
	var parts: PackedStringArray = []
	for reason: String in reasons:
		var words: PackedStringArray = members[reason]
		var who: String = ", ".join(words)
		var key: String = "ui.risk." + reason
		match reason:
			"low_level", "low_health":
				parts.append(_t(key) % [who, needed[reason]])
			"unarmed":
				parts.append(_t(key) % who if named else _t("ui.risk.unarmed_alone"))
			_:
				parts.append(_t(key) % [counts[reason], needed[reason]])
	var head: String = "ui.risk.high" if answer.get("level") == "high" else "ui.risk.warning"
	return _t(head) % " ; ".join(parts)


## Puts the sentence of `risk` in `label`, hidden when there is none.
static func show_in(game: Main, label: Label, risk: Variant, named: bool) -> void:
	label.text = warning(game, risk, named)
	label.visible = not label.text.is_empty()
	label.add_theme_color_override("font_color", UiStyle.ALERT if is_high(risk) else UiStyle.ACCENT)


## Whether the departure asks for a confirmation.
static func is_high(risk: Variant) -> bool:
	if not risk is Dictionary:
		return false
	var answer: Dictionary = risk
	return answer.get("level") == "high"


## Asks to confirm a departure at high risk; `send` is called on confirmation.
static func confirm(screens: ScreenManager, text: String, send: Callable) -> void:
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(send)
	dialog.ask(screens, text + "\n\n" + _t("ui.risk.send_anyway"))


static func _t(key: String) -> String:
	return TranslationServer.translate(key)


static func _member(game: Main, id: int, reason: String, value: int, named: bool) -> String:
	var shown: String = "%d %%" % value if reason == "low_health" else str(value)
	if reason == "unarmed":
		shown = ""
	if not named:
		return shown
	return ("%s %s" % [ItemFormat.resident_name(game.store, id), shown]).strip_edges()
