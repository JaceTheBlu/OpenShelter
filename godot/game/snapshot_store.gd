class_name SnapshotStore
extends RefCounted
## Last values received from the bridge: the full snapshot, then each incremental snapshot
## applied on top of it (docs/ARCHITECTURE.md § 6 and § 7).
##
## `get_changes()` only sends what changed, so the display keeps the last version of each
## entity to show it. This is a mirror of the snapshots, read by the views: it computes
## nothing and contains no game rule.

## Header of the last snapshot: `time_ms`, `stocks`, `capacities`, population, inventory
## places, `known_plans`, `themes_owned` and the phase 5 values (`crates`, `objectives`…).
var header: Dictionary = {}
## Rooms by identifier (`Salle` dictionaries).
var rooms: Dictionary = {}
## Elevators by identifier.
var elevators: Dictionary = {}
## Residents by identifier.
var residents: Dictionary = {}
## Fallen residents by identifier (they can be revived).
var fallen: Dictionary = {}
## Incidents by room identifier.
var incidents: Dictionary = {}
## Items by identifier: `{"id", "def", "equipped_by"}`.
var items: Dictionary = {}
## Explorations by resident identifier (`Expédition` dictionaries), over or not.
var expeditions: Dictionary = {}
## Quest teams by identifier (`Équipe` dictionaries).
var teams: Dictionary = {}
## Service robots by identifier (`Robot` dictionaries).
var robots: Dictionary = {}
## Craft progress of the workshops, by room identifier: `{"elapsed_ms", "cycle_ms"}`.
var crafts: Dictionary = {}
## Cycle progress of the producing rooms, by room identifier: `{"elapsed_ms", "cycle_ms"}`.
var progress: Dictionary = {}


## Replaces everything with the full snapshot `snapshot`.
func reset(snapshot: Dictionary) -> void:
	header.clear()
	rooms.clear()
	elevators.clear()
	residents.clear()
	incidents.clear()
	fallen.clear()
	items.clear()
	expeditions.clear()
	teams.clear()
	robots.clear()
	apply(snapshot)


## Applies the incremental snapshot `changes` (same format as the full one).
func apply(changes: Dictionary) -> void:
	for key: String in ["time_ms", "stocks", "capacities"]:
		header[key] = changes.get(key)
	for key: String in [
		"population",
		"population_capacity",
		"max_population_reached",
		"shelter_name",
		"inventory_count",
		"inventory_capacity",
		"known_plans",
		"themes_owned",
		"quests_done",
		"mode",
		"crates",
		"achievements",
		"visitor",
		"calendar",
		"active_seasons",
		"decor",
	]:
		header[key] = changes.get(key)
	# Sent only when they change (and in the full snapshot).
	if changes.has("objectives"):
		header["objectives"] = changes["objectives"]
	_merge(rooms, changes, "rooms", "id")
	_merge(elevators, changes, "elevators", "id")
	_merge(residents, changes, "residents", "id")
	_merge(incidents, changes, "incidents", "room")
	_merge(fallen, changes, "fallen", "id")
	_merge(items, changes, "items", "id")
	_merge(expeditions, changes, "expeditions", "resident")
	_merge(teams, changes, "teams", "id")
	_merge(robots, changes, "robots", "id")
	crafts.clear()
	for entry: Dictionary in changes.get("craft_progress", []):
		crafts[entry.get("room", 0)] = entry
	progress.clear()
	for entry: Dictionary in changes.get("progress", []):
		progress[entry.get("room", 0)] = entry


## Stock of `resource` in units (0 if absent).
func stock(resource: String) -> float:
	var stocks: Dictionary = header.get("stocks", {})
	return stocks.get(resource, 0.0)


## Capacity of `resource` in units, or `-1.0` if it is unlimited.
func capacity(resource: String) -> float:
	var capacities: Dictionary = header.get("capacities", {})
	return capacities.get(resource, -1.0)


## Residents of room `room_id`, or of no room (the entrance) for `-1`.
func residents_of(room_id: int) -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	for resident: Dictionary in residents.values():
		var room: Variant = resident.get("room")
		var in_room: int = -1
		if room != null:
			in_room = room
		if in_room == room_id:
			result.append(resident)
	return result


## Merges the entities `changes[kind]` into `target` by their field `key`, and removes those of
## `changes["removed_" + kind]`.
func _merge(target: Dictionary, changes: Dictionary, kind: String, key: String) -> void:
	for entry: Dictionary in changes.get(kind, []):
		target[entry.get(key, 0)] = entry
	for id: int in changes.get("removed_" + kind, []):
		target.erase(id)
