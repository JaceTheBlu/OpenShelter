class_name IncidentStyle
extends RefCounted
## Which effect an incident type gets (docs/ROADMAP.md T1.43). The pack format has no field for
## it (docs/QUESTIONS.md Q-060): the association is data of the display
## (`res://effects/incident_styles.json`, by content identifier); a type that is not listed gets
## the effect of its `kind`.

const FILE: String = "res://effects/incident_styles.json"
## Flames and smoke.
const FIRE: String = "fire"
## Small creatures running on the floor.
const SWARM: String = "swarm"
## Impacts of a fight.
const COMBAT: String = "combat"
## Raiders hauling sacks away (R.19).
const PLUNDER: String = "plunder"
## Beetles coming out of holes in the walls (R.19).
const BURROW: String = "burrow"
## Slow creatures hanging from drips (R.19).
const OOZE: String = "ooze"
## Smoke only: room incidents of an unknown type.
const SMOKE: String = "smoke"

static var _styles: Dictionary = {}


## Effect of the incident definition `def` (`get_definitions`).
static func of(def: Dictionary) -> String:
	if _styles.is_empty():
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(FILE))
		if parsed is Dictionary:
			_styles = parsed
	var id: String = def.get("id", "")
	if _styles.has(id):
		return _styles[id]
	return COMBAT if def.get("kind", "") == "invader" else SMOKE
