class_name MapLayout
extends RefCounted
## Where the markers of the places and their names go on the map (docs/ROADMAP.md R.23): the
## positions of the packs, each name next to its marker where it covers nothing, and a map larger
## than its view when the view is too small for that.

## Room between two boxes, and between a box and the edge of the map.
const GAP: float = 4.0
## Growth of the map while something overlaps, and its largest factor.
const STEP: float = 0.1
const LARGEST: float = 6.0

## Size of the map.
var size: Vector2 = Vector2.ZERO
## `Rect2` of the marker of each place.
var markers: Dictionary = {}
## `Rect2` of the name of each place.
var names: Dictionary = {}
## `Rect2` of the badge of each place that shows one.
var badges: Dictionary = {}


## Layout in a view of `view`: `places` gives the position of each place (from 0 to 1 on each
## axis), `name_sizes` the size of its name, `marker` the size of every marker, `badge_sizes`
## the size of the badge of the places that show one (R.31). The map is the view, or the smallest
## larger one found where no box covers another.
static func of(
	view: Vector2,
	places: Dictionary,
	name_sizes: Dictionary,
	marker: Vector2,
	badge_sizes: Dictionary = {}
) -> MapLayout:
	var factor: float = 1.0
	while true:
		var layout: MapLayout = MapLayout.new()
		layout.size = view * factor
		var complete: bool = layout._fill(places, name_sizes, marker, badge_sizes)
		if complete or factor >= LARGEST:
			return layout
		factor += STEP
	return null


## `false` if a box found no free place.
func _fill(
	places: Dictionary, name_sizes: Dictionary, marker: Vector2, badge_sizes: Dictionary
) -> bool:
	var room: Vector2 = (size - marker - Vector2(GAP, GAP) * 2.0).max(Vector2.ZERO)
	var order: Array = places.keys()
	order.sort()
	var taken: Array[Rect2] = []
	var complete: bool = true
	for id: String in order:
		var at: Vector2 = places[id]
		var box: Rect2 = Rect2(Vector2(GAP, GAP) + at * room, marker)
		complete = complete and _is_free(box, taken)
		markers[id] = box
		taken.append(box)
	for id: String in order:
		var name_size: Vector2 = name_sizes[id]
		complete = _put(names, id, name_size, taken) and complete
	# The badges come last: they take the room that the names left.
	for id: String in order:
		if badge_sizes.has(id):
			var badge_size: Vector2 = badge_sizes[id]
			complete = _put(badges, id, badge_size, taken) and complete
	return complete


## Puts the box of `box_size` of place `id` in `into`, next to its marker; `false` if it has to
## cover something.
func _put(into: Dictionary, id: String, box_size: Vector2, taken: Array[Rect2]) -> bool:
	var marker: Rect2 = markers[id]
	var candidates: Array[Rect2] = _around(marker, box_size)
	for candidate: Rect2 in candidates:
		if _is_free(candidate, taken):
			into[id] = candidate
			taken.append(candidate)
			return true
	into[id] = candidates[0]
	return false


## The places of a name or a badge next to its `marker`, the best first: below, above, right,
## left, then below and above pushed to a side.
func _around(marker: Rect2, name_size: Vector2) -> Array[Rect2]:
	var middle: float = marker.get_center().x - name_size.x / 2.0
	var half: float = marker.get_center().y - name_size.y / 2.0
	var below: float = marker.end.y + GAP
	var above: float = marker.position.y - GAP - name_size.y
	var right: float = marker.end.x + GAP
	var left: float = marker.position.x - GAP - name_size.x
	var spots: Array[Vector2] = [
		Vector2(middle, below),
		Vector2(middle, above),
		Vector2(right, half),
		Vector2(left, half),
		Vector2(marker.position.x, below),
		Vector2(marker.end.x - name_size.x, below),
		Vector2(marker.position.x, above),
		Vector2(marker.end.x - name_size.x, above),
	]
	var result: Array[Rect2] = []
	for spot: Vector2 in spots:
		# A name near a side of the map slides back inside.
		var inside: float = clampf(spot.x, GAP, maxf(size.x - name_size.x - GAP, GAP))
		result.append(Rect2(Vector2(inside, spot.y), name_size))
	return result


func _is_free(box: Rect2, taken: Array[Rect2]) -> bool:
	if not Rect2(Vector2.ZERO, size).encloses(box):
		return false
	var wide: Rect2 = box.grow(GAP / 2.0)
	for other: Rect2 in taken:
		if wide.intersects(other.grow(GAP / 2.0)):
			return false
	return true
