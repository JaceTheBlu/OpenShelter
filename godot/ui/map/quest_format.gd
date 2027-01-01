class_name QuestFormat
extends RefCounted
## Texts of the quests: requirements, rewards and the state of a team, from the definitions and
## the snapshots (docs/ROADMAP.md T4.16).


## Name of the quest `id`.
static func quest_name(content: Content, id: String) -> String:
	return content.display_name(content.outside.quest(id))


## Name of `quest`, marked when it is a quest of the day (R.18) or of the week (R.27).
static func title(content: Content, quest: Dictionary) -> String:
	var name: String = content.display_name(quest)
	if quest.get("weekly", false):
		return TranslationServer.translate("ui.quest.weekly") % name
	if not quest.get("daily", false):
		return name
	return TranslationServer.translate("ui.quest.daily") % name


## `"Dry well · 15 min · level 1 · 1 resident"`.
static func summary(content: Content, quest: Dictionary) -> String:
	var location: String = quest.get("location", "")
	var place: Dictionary = content.outside.place(location)
	var travel: int = place.get("travel_ms", 0)
	var level: int = quest.get("recommended_level", 1)
	var size: int = quest.get("team_size", 1)
	return (
		TranslationServer.translate("ui.quest.summary")
		% [content.display_name(place), TimeFormat.duration(travel), level, size]
	)


## The conditions of the packs, as written there (the core judges them).
static func requirements(content: Content, quest: Dictionary) -> String:
	var requires: Dictionary = quest.get("requires", {})
	var parts: PackedStringArray = []
	var population: int = requires.get("population", 0)
	if population > 0:
		parts.append(TranslationServer.translate("ui.quest.need_population") % population)
	var office: int = requires.get("office_level", 1)
	if office > 1:
		parts.append(TranslationServer.translate("ui.quest.need_office") % office)
	for id: String in requires.get("quests", []):
		var done: String = TranslationServer.translate("ui.quest.need_quest")
		parts.append(done % quest_name(content, id))
	return " · ".join(parts)


## The promised rewards: resources, experience, items and plans.
static func rewards(content: Content, quest: Dictionary) -> String:
	var promised: Dictionary = quest.get("rewards", {})
	var parts: PackedStringArray = []
	var loot: String = OutsideFormat.loot_summary(content, promised_loot(quest))
	if not loot.is_empty():
		parts.append(loot)
	var xp: int = promised.get("xp", 0)
	if xp > 0:
		parts.append(TranslationServer.translate("ui.quest.xp") % NumberFormat.integer(xp))
	if promised.get("loot") != null:
		parts.append(TranslationServer.translate("ui.quest.surprise"))
	return " · ".join(parts)


## The rewards of `quest` that are known in advance, as a loot bag.
static func promised_loot(quest: Dictionary) -> Dictionary:
	var promised: Dictionary = quest.get("rewards", {})
	return {
		"resources": promised.get("resources", {}),
		"items": promised.get("items", []),
		"plans": promised.get("plans", []),
		"legends": promised.get("legends", []),
		"crates": promised.get("crates", {}),
	}


## What the team `team` (an `Équipe` of the snapshot) is doing at `now` (ms).
static func team_status(content: Content, team: Dictionary, now: int) -> String:
	var phase: String = team.get("phase", "")
	var key: String = "ui.quest.phase_" + phase
	var text: String = TranslationServer.translate(key)
	var deadline: Variant = team.get("deadline_ms")
	if deadline is int:
		var until: int = deadline
		text = text % TimeFormat.duration(maxi(until - now, 0))
	var room: Variant = team.get("room")
	if room is int:
		var index: int = room
		var quest: String = team.get("quest", "")
		var rooms: Array = content.outside.quest(quest).get("rooms", [])
		var progress: String = (
			TranslationServer.translate("ui.quest.room") % [index + 1, rooms.size()]
		)
		text = "%s · %s" % [progress, text]
	return text
