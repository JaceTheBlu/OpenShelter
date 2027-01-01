class_name RoomLifeSection
extends VBoxContainer
## Part of the room panel about the life of the room (T2.16): residents in training, couples of
## a dormitory and why none is formed (R.14), radio, and the fallen lying there with their revival
## (for its price) or removal. Every value comes from the detail of the room, the snapshots and the
## definitions. Rows are kept while their resident stays, so that a button is not replaced under a
## finger.

var _game: Main
var _screens: ScreenManager
var _training_title: Label = UiStyle.label("ui.training.title", UiStyle.MUTED)
var _trainees: VBoxContainer = VBoxContainer.new()
var _couples: VBoxContainer = VBoxContainer.new()
var _couples_title: Label = UiStyle.label("ui.couple.title", UiStyle.MUTED)
var _courting: Label = _plain_label()
var _courting_bar: ProgressBar = ProgressBar.new()
var _courting_left: Label = _plain_label(UiStyle.MUTED)
var _bonds: Label = _plain_label()
var _births: Label = _plain_label()
var _why: Label = _plain_label(UiStyle.MUTED)
var _places: Label = _plain_label()
var _radio: Label = _plain_label()
var _fallen_title: Label = UiStyle.label("ui.fallen.title", UiStyle.MUTED)
var _fallen: VBoxContainer = VBoxContainer.new()
## Rows by resident identifier.
var _trainee_rows: Dictionary = {}
var _fallen_rows: Dictionary = {}
var _changing: bool = false


func _init() -> void:
	add_theme_constant_override("separation", 8)
	_courting_bar.show_percentage = false
	_courting_bar.custom_minimum_size.y = 8
	_places.add_theme_color_override("font_color", UiStyle.ACCENT)
	var parts: Array[Control] = [_couples_title, _courting, _courting_bar, _courting_left]
	parts.append_array([_bonds, _births, _why, _places])
	for node: Control in parts:
		_couples.add_child(node)
	for node: Control in [_fallen_title, _fallen, _training_title, _trainees, _couples, _radio]:
		add_child(node)


## Shows the room of `detail` (`Main.room_detail`).
func show_room(game: Main, screens: ScreenManager, detail: Dictionary) -> void:
	_game = game
	_screens = screens
	var trainees: Array = detail.get("trainees", [])
	_show_trainees(trainees)
	_show_couples(detail.get("couples"))
	_show_radio(detail)
	_show_fallen(detail)
	_changing = not trainees.is_empty() or _radio.visible or _couples.visible


## `true` if the values shown change with time.
func is_changing() -> bool:
	return _changing


## Every text shown, one per line (for the tests).
func shown_text() -> String:
	var lines: PackedStringArray = []
	for node: Node in find_children("*", "Label", true, false):
		var label: Label = node
		if label.is_visible_in_tree():
			lines.append(label.atr(label.text))
	return "\n".join(lines)


## Button `"revive"` or `"dismiss"` of the fallen `id`, or `null` (for the tests).
func fallen_button(id: int, action: String) -> Button:
	var row: Dictionary = _fallen_rows.get(id, {})
	return row.get(action)


static func _plain_label(variation: StringName = &"") -> Label:
	var label: Label = UiStyle.label("", variation)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return label


func _resident_name(resident: Dictionary) -> String:
	return "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]


## Removes the rows of the residents not in `ids`.
func _prune(rows: Dictionary, ids: Array) -> void:
	for id: int in rows.keys():
		if not ids.has(id):
			var row: Dictionary = rows[id]
			var node: Node = row["node"]
			node.get_parent().remove_child(node)
			node.queue_free()
			rows.erase(id)


func _show_trainees(trainees: Array) -> void:
	_training_title.visible = not trainees.is_empty()
	var ids: Array = []
	for trainee: Dictionary in trainees:
		var id: int = trainee.get("resident", 0)
		ids.append(id)
		if not _trainee_rows.has(id):
			_trainee_rows[id] = _new_trainee_row()
		var row: Dictionary = _trainee_rows[id]
		_fill_trainee(row, trainee)
	_prune(_trainee_rows, ids)


func _new_trainee_row() -> Dictionary:
	var box: VBoxContainer = VBoxContainer.new()
	var line: Label = _plain_label()
	var bar: ProgressBar = ProgressBar.new()
	bar.show_percentage = false
	bar.custom_minimum_size.y = 8
	var left: Label = _plain_label(UiStyle.MUTED)
	for node: Control in [line, bar, left]:
		box.add_child(node)
	_trainees.add_child(box)
	return {"node": box, "line": line, "bar": bar, "left": left}


func _fill_trainee(row: Dictionary, trainee: Dictionary) -> void:
	var id: int = trainee.get("resident", 0)
	var aptitude: String = trainee.get("aptitude", "")
	var line: Label = row["line"]
	var resident: Dictionary = _game.store.residents.get(id, {})
	line.text = (
		tr("ui.training.line")
		% [
			_resident_name(resident),
			_game.content.aptitude_short(aptitude),
			trainee.get("value", 0)
		]
	)
	var bar: ProgressBar = row["bar"]
	var left: Label = row["left"]
	var remaining: Variant = trainee.get("remaining_ms")
	bar.visible = remaining != null
	if remaining == null:
		left.text = tr("ui.training.paused")
		return
	var rest: int = remaining
	var elapsed: int = trainee.get("elapsed_ms", 0)
	bar.max_value = maxi(elapsed + rest, 1)
	bar.value = elapsed
	left.text = tr("ui.training.remaining") % TimeFormat.duration(rest)


## The couples of a dormitory: courtship, bonds, births to come, and why nothing happens.
func _show_couples(couples: Variant) -> void:
	_couples.visible = couples is Dictionary
	if not couples is Dictionary:
		return
	var status: Dictionary = couples
	_show_courting(status.get("courtship"))
	var bonds: PackedStringArray = []
	for bond: Dictionary in status.get("bonds", []):
		var left: int = bond.get("remaining_ms", 0)
		var names: Array = [_name_of(bond, "female"), _name_of(bond, "male")]
		bonds.append(tr("ui.couple.bond") % [names[0], names[1], TimeFormat.duration(left)])
	_set_lines(_bonds, bonds)
	var births: PackedStringArray = []
	for pregnancy: Dictionary in status.get("pregnancies", []):
		var left: int = pregnancy.get("remaining_ms", 0)
		var mother: String = _name_of(pregnancy, "mother")
		if left > 0:
			births.append(tr("ui.couple.birth") % [mother, TimeFormat.duration(left)])
		else:
			births.append(tr("ui.couple.birth_waits") % mother)
	_set_lines(_births, births)
	var blocker: Variant = status.get("blocker")
	_why.visible = blocker != null
	if blocker != null:
		_why.text = tr("ui.couple.blocker_%s" % blocker)
	var limit: Variant = status.get("place_limit")
	_places.visible = limit != null
	if limit != null:
		_places.text = tr("ui.couple.%s" % limit)


func _show_courting(courtship: Variant) -> void:
	var shown: bool = courtship is Dictionary
	for node: Control in [_courting, _courting_bar, _courting_left]:
		node.visible = shown
	if not shown:
		return
	var pair: Dictionary = courtship
	_courting.text = (tr("ui.couple.courting") % [_name_of(pair, "female"), _name_of(pair, "male")])
	var percent: int = pair.get("percent", 0)
	_courting_bar.value = percent
	var left: Variant = pair.get("remaining_ms")
	if left == null:
		_courting_left.text = tr("ui.couple.paused") % percent
		return
	var rest: int = left
	_courting_left.text = tr("ui.couple.progress") % [percent, TimeFormat.duration(rest)]


## Name of the resident `entry[key]` of the shelter.
func _name_of(entry: Dictionary, key: String) -> String:
	var id: int = entry.get(key, 0)
	var resident: Dictionary = _game.store.residents.get(id, {})
	return _resident_name(resident)


static func _set_lines(label: Label, lines: PackedStringArray) -> void:
	label.visible = not lines.is_empty()
	label.text = "\n".join(lines)


## Time before the next call and morale bonus of a radio.
func _show_radio(detail: Dictionary) -> void:
	var def_id: String = detail.get("def", "")
	_radio.visible = _game.content.is_radio(def_id)
	if not _radio.visible:
		return
	var lines: PackedStringArray = []
	if detail.get("cycle_ms") != null:
		var cycle: int = detail.get("cycle_ms")
		var elapsed: int = detail.get("elapsed_ms")
		lines.append(tr("ui.radio.next") % TimeFormat.duration(cycle - elapsed))
	var recruitment: Dictionary = _game.content.room_def(def_id).get("recruitment", {})
	var rules: Variant = _game.content.rules.get("recruitment")
	if rules is Dictionary:
		var cap: Dictionary = rules
		# Per module, at the level of the room.
		var by_level: Array = recruitment.get("morale_bonus", [0])
		var level: int = detail.get("level", 1)
		var bonus: int = by_level[clampi(level, 1, by_level.size()) - 1]
		lines.append(tr("ui.radio.morale") % [bonus, cap.get("radio_morale_cap", 0)])
	_radio.text = "\n".join(lines)


## The fallen lying in the room; those without a place lie in the entrance.
func _show_fallen(detail: Dictionary) -> void:
	var room_id: int = detail.get("id", 0)
	var def_id: String = detail.get("def", "")
	var entrance: bool = _game.content.room_def(def_id).get("category", "") == "entrance"
	var ids: Array = []
	for fallen: Dictionary in _game.store.fallen.values():
		if fallen.get("away") != null:
			continue
		var place: Variant = fallen.get("place")
		if (place is int and place == room_id) or (place == null and entrance):
			var id: int = fallen.get("id", 0)
			ids.append(id)
			if not _fallen_rows.has(id):
				_fallen_rows[id] = _new_fallen_row(id)
			var row: Dictionary = _fallen_rows[id]
			_fill_fallen(row, fallen)
	_fallen_title.visible = not ids.is_empty()
	_prune(_fallen_rows, ids)


func _new_fallen_row(id: int) -> Dictionary:
	var box: VBoxContainer = VBoxContainer.new()
	var line: Label = _plain_label()
	var buttons: HBoxContainer = HBoxContainer.new()
	buttons.add_theme_constant_override("separation", 8)
	var revive: Button = UiStyle.button("", UiStyle.PRIMARY)
	revive.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	revive.pressed.connect(_send.bind("revive_resident", id))
	var dismiss: Button = UiStyle.button("ui.fallen.dismiss", UiStyle.DANGER)
	dismiss.pressed.connect(_ask_dismiss.bind(id))
	for button: Button in [revive, dismiss]:
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		buttons.add_child(button)
	box.add_child(line)
	box.add_child(buttons)
	_fallen.add_child(box)
	return {"node": box, "line": line, "revive": revive, "dismiss": dismiss}


func _fill_fallen(row: Dictionary, fallen: Dictionary) -> void:
	var line: Label = row["line"]
	line.text = _resident_name(fallen)
	var rarity: String = fallen.get("rarity", "")
	line.add_theme_color_override("font_color", _game.content.rarity_color(rarity))
	var revive: Button = row["revive"]
	var cost: Variant = fallen.get("revive_cost")
	revive.visible = cost != null
	if cost != null:
		var price: float = cost
		revive.text = tr("ui.fallen.revive") % NumberFormat.integer(ceili(price))


func _send(type: String, id: int) -> void:
	_game.send_command({"type": type, "resident": id})


func _ask_dismiss(id: int) -> void:
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_send.bind("dismiss_fallen", id))
	var fallen: Dictionary = _game.store.fallen.get(id, {})
	dialog.ask(_screens, tr("ui.fallen.dismiss_confirm") % _resident_name(fallen))
