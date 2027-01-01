class_name QuestAnnouncer
extends Node
## Shows the end of a quest that finishes while the game runs (T4.16): what was earned, or what
## was lost. The event comes before the snapshot that removes the team, so its loot is read at
## once. The ends of the time away are told by the offline report.

const ENDS: Array[String] = ["quest_completed", "quest_abandoned", "quest_failed"]

var _game: Main


## Binds the announcer to `game`.
func setup(game: Main) -> void:
	_game = game
	GameEvents.sim_event_received.connect(_on_sim_event)


func _on_sim_event(event: Dictionary) -> void:
	var type: String = event.get("type", "")
	if not ENDS.has(type):
		return
	var id: String = event.get("quest", "")
	var team: Dictionary = _game.store.teams.get(event.get("team", -1), {})
	var quest: Dictionary = _game.content.outside.quest(id)
	var lines: Array[String] = []
	var loot: Dictionary = {}
	if type != "quest_failed":
		var found: Dictionary = team.get("loot", {})
		loot = _merged(found, {})
	if type == "quest_completed":
		loot = _merged(loot, QuestFormat.promised_loot(quest))
		var rewards: Dictionary = quest.get("rewards", {})
		var xp: int = rewards.get("xp", 0)
		if xp > 0:
			lines.append(tr("ui.quest.xp_each") % NumberFormat.integer(xp))
		if rewards.get("loot") != null:
			lines.append(tr("ui.quest.surprise_received"))
	lines.push_front(tr("ui.quest.end_" + type.trim_prefix("quest_")))
	var title: String = _game.content.display_name(quest)
	LootScreen.new().show_loot(_game, _game.screens(), title, lines, loot)


func _merged(first: Dictionary, second: Dictionary) -> Dictionary:
	var resources: Dictionary = {}
	var items: Array = []
	var plans: Array = []
	var legends: Array = []
	var crates: Dictionary = {}
	for bag: Dictionary in [first, second]:
		var amounts: Dictionary = bag.get("resources", {})
		for id: String in amounts:
			var amount: float = amounts[id]
			var before: float = resources.get(id, 0.0)
			resources[id] = before + amount
		var found: Array = bag.get("items", [])
		items.append_array(found)
		var learned: Array = bag.get("plans", [])
		plans.append_array(learned)
		var met: Array = bag.get("legends", [])
		legends.append_array(met)
		var given: Dictionary = bag.get("crates", {})
		crates.merge(given)
	return {
		"resources": resources,
		"items": items,
		"plans": plans,
		"legends": legends,
		"crates": crates,
	}
