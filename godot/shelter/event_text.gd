class_name EventText
extends RefCounted
## Short texts that float over the shelter for the events of the residents (T2.16) and of the
## equipment and workshops (T3.11, T3.12). The
## quantities of an event are in thousandths (docs/ARCHITECTURE.md § 6).

const TEXTS: Dictionary = {
	"couple_formed": "ui.effect.couple",
	"pregnancy_started": "ui.effect.pregnancy",
	"resident_grew_up": "ui.effect.grown",
	"resident_revived": "ui.effect.revived",
	"resident_arrived": "ui.effect.arrived",
	"item_equipped": "ui.effect.equipped",
	"item_unequipped": "ui.effect.unequipped",
	"craft_ready": "ui.effect.craft_ready",
	"craft_collected": "ui.effect.crafted",
	"room_theme_changed": "ui.effect.theme",
}


## Text of `event`, `""` if it has none.
static func floating(content: Content, event: Dictionary) -> String:
	var type: String = event.get("type", "")
	match type:
		"resident_leveled_up":
			return TranslationServer.translate("ui.effect.level") % event.get("level", 0)
		"aptitude_trained":
			var aptitude: String = event.get("aptitude", "")
			var short: String = content.aptitude_short(aptitude)
			return TranslationServer.translate("ui.effect.trained") % short
		"medkit_used":
			var healed: int = event.get("healed", 0)
			return _amount("ui.effect.medkit", healed)
		"antirad_used":
			var removed: int = event.get("removed", 0)
			return _amount("ui.effect.antirad", removed)
	if not TEXTS.has(type):
		return ""
	var key: String = TEXTS[type]
	return TranslationServer.translate(key)


static func _amount(key: String, thousandths: int) -> String:
	return TranslationServer.translate(key) % ceili(thousandths / 1000.0)
