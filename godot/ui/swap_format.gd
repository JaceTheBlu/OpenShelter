class_name SwapFormat
extends RefCounted
## Swap of a resident with the least fit resident of a full room (docs/ROADMAP.md T1.32): the
## preview of the bridge (`swap_preview`) and its text. Contains no game rule.


## Swap that `swap_resident` of resident `resident_id` into room `room_id` would make
## (`swap_preview`: `{"evicted", "destination"}`), or `{}` if the command would be refused.
static func preview(game: Main, resident_id: int, room_id: int) -> Dictionary:
	var swap: Variant = game.ask("swap_preview", {"resident": resident_id, "room": room_id})
	return swap if swap is Dictionary else {}


## Text of `swap`: who would leave the room and where it would go; `""` without swap.
static func text(game: Main, swap: Dictionary) -> String:
	if swap.is_empty():
		return ""
	var evicted: int = swap.get("evicted", -1)
	var destination: Variant = swap.get("destination")
	var to: int = destination if destination is int else -1
	return (
		TranslationServer.translate("ui.swap.with")
		% [resident_name(game, evicted), room_name(game, to)]
	)


## Full name of resident `resident_id` (`""` if unknown).
static func resident_name(game: Main, resident_id: int) -> String:
	var resident: Dictionary = game.store.residents.get(resident_id, {})
	if resident.is_empty():
		return ""
	return "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]


## Name of the type of room `room_id`; the entrance for `-1` (unassigned).
static func room_name(game: Main, room_id: int) -> String:
	if room_id < 0:
		return TranslationServer.translate("ui.swap.entrance")
	var room: Dictionary = game.store.rooms.get(room_id, {})
	var def_id: String = room.get("def", "")
	return game.content.display_name(game.content.room_def(def_id))
