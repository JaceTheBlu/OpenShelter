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


## Layout in a view of `view`: `places` gives the position of each place (from 0 to 1 on each
## axis), `name_sizes` the size of its name, `marker` the size of every marker. The map is the
## view, or the smallest larger one found where no box covers another.
static func of(
	view: Vector2, places: Dictionary, name_sizes: Dictionary, marker: Vector2
) -> MapLayout:
	var factor: float = 1.0
	while true:
		var layout: MapLayout = MapLayout.new()
		layout.size = view * factor
		if layout._fill(places, name_sizes, marker) or factor >= LARGEST:
			return layout
		factor += STEP
	return null


## `false` if a box found no free place.
func _fill(places: Dictionary, name_sizes: Dictionary, marker: Vector2) -> bool:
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
		var box: Rect2 = markers[id]
		var name_size: Vector2 = name_sizes[id]
		var found: bool = false
		for candidate: Rect2 in _around(box, name_size):
			if _is_free(candidate, taken):
				names[id] = candidate
				taken.append(candidate)
				found = true
				break
		if not found:
			names[id] = _around(box, name_size)[0]
			complete = false
	return complete


## The places of a name next to its `marker`, the best first: below, above, right, left, then
## below and above pushed to a side.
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
