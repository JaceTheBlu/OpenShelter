class_name ResidentSheet
extends CenterContainer
## Sheet of a resident (docs/ROADMAP.md T2.15): name in the colour of its rarity, level and
## experience, effective aptitudes (with the bonus of the outfit), weapon and outfit (T3.11),
## health and radiation, care with a medkit or an anti-rad (with the effect given by
## `medkit_preview` and `antirad_preview`), change of room, new name and eviction. The values are
## those of the last snapshots and of the queries of the core.

## Time between two refreshes, in seconds.
const REFRESH_PERIOD: float = 0.5
const COLUMN_WIDTH: int = 380
const GAUGE_SIZE: Vector2 = Vector2(0, 10)

var resident_id: int = -1

var _panel: PanelContainer = UiStyle.panel()
var _game: Main
var _screens: ScreenManager
var _since_refresh: float = 0.0
var _name: Label = _plain_label(UiStyle.TITLE)
var _sex_icon: TextureRect = SexIcon.rect("female")
var _sex: Label = _plain_label(UiStyle.MUTED)
var _rarity: Label = _plain_label()
## Biography of a legendary resident (R.20).
var _legend: Label = _plain_label(UiStyle.MUTED)
var _level: Label = _plain_label()
var _xp_bar: ProgressBar = _gauge()
var _xp: Label = _plain_label(UiStyle.MUTED)
var _aptitudes: GridContainer = GridContainer.new()
var _health: Label = _plain_label()
var _health_bar: ProgressBar = _gauge()
var _radiation: Label = _plain_label()
var _morale: Label = _plain_label()
var _room: Label = _plain_label()
var _family: Label = _plain_label()
var _equipment: EquipmentSection = EquipmentSection.new()
var _medkit: Button = _button("")
var _antirad: Button = _button("")
var _evict: Button = _button("ui.sheet.evict", UiStyle.DANGER)
var _change_room: Button = _button("ui.sheet.change_room", UiStyle.PRIMARY)
var _explore: Button = _button("ui.sheet.explore")
var _expedition: Button = _button("ui.sheet.expedition", UiStyle.PRIMARY)
var _salon: Button = _button("ui.sheet.salon")
var _evict_reason: Label = UiStyle.label("ui.sheet.cannot_evict", UiStyle.MUTED)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	column.add_child(_build_header())
	_legend.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_legend.visible = false
	column.add_child(_legend)
	var columns: HBoxContainer = HBoxContainer.new()
	columns.add_theme_constant_override("separation", 32)
	columns.add_child(_build_progress())
	columns.add_child(_build_condition())
	# What is known scrolls; the actions stay on the screen.
	var known: VBoxContainer = VBoxContainer.new()
	known.add_theme_constant_override("separation", 12)
	known.add_child(columns)
	known.add_child(_equipment)
	column.add_child(FitScroll.new(_panel, known))
	column.add_child(_build_actions())
	column.add_child(_evict_reason)
	_panel.add_child(column)
	add_child(_panel)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)


func _process(delta: float) -> void:
	_since_refresh += delta
	if _since_refresh >= REFRESH_PERIOD:
		refresh()


## Opens the sheet of resident `id` of `game` in `screens`.
func show_for(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_screens = screens
	resident_id = id
	refresh()
	screens.open(self)


## Shows the last values of the resident.
func refresh() -> void:
	_since_refresh = 0.0
	var resident: Dictionary = _game.store.residents.get(resident_id, {})
	if resident.is_empty():
		return
	_show_identity(resident)
	_show_aptitudes(resident)
	_show_condition(resident)
	_show_care()
	_equipment.show_for(_game, _screens, resident)
	_show_outside(resident)
	var served: bool = resident.get("away") == null and not _is_child(resident)
	_salon.visible = served and _game.ask("salon_cost") != null
	var can_leave: bool = not _is_child(resident) and resident.get("pregnancy") == null
	_evict.disabled = not can_leave or resident.get("away") != null
	_evict_reason.visible = not can_leave


## Opens the choice of the room of the resident (`AssignDialog`).
func change_room() -> AssignDialog:
	var dialog: AssignDialog = AssignDialog.new()
	dialog.show_for(_game, _screens, resident_id)
	return dialog


## Opens the dialog that renames the resident.
func rename() -> RenameDialog:
	var dialog: RenameDialog = RenameDialog.new()
	dialog.show_for(_game, _screens, resident_id)
	return dialog


## Opens the hair salon for the resident (R.26).
func restyle() -> AppearanceDialog:
	var dialog: AppearanceDialog = AppearanceDialog.new()
	dialog.show_for(_game, _screens, resident_id)
	return dialog


## Asks to confirm the eviction of the resident.
func evict() -> ConfirmDialog:
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_send.bind("evict_resident"))
	dialog.ask(_screens, tr("ui.sheet.evict_confirm") % _name.text)
	return dialog


## Screen area of the panel of the sheet, where an item can be dropped (T1.54).
func panel_rect() -> Rect2:
	return _panel.get_global_rect()


## Weapon and outfit of the resident (for the tests).
func equipment() -> EquipmentSection:
	return _equipment


## Button of the action `action`: `"medkit"`, `"antirad"`, `"evict"`, `"room"`, `"explore"`,
## `"expedition"` or `"salon"` (for the tests).
func action_button(action: String) -> Button:
	var buttons: Dictionary = {
		"medkit": _medkit,
		"antirad": _antirad,
		"evict": _evict,
		"room": _change_room,
		"explore": _explore,
		"expedition": _expedition,
		"salon": _salon,
	}
	return buttons.get(action)


## Every text of the sheet, one per line (for the tests).
func shown_text() -> String:
	var lines: PackedStringArray = []
	for node: Node in find_children("*", "Label", true, false):
		var label: Label = node
		if label.visible:
			lines.append(label.atr(label.text))
	return "\n".join(lines)


static func _plain_label(variation: StringName = &"") -> Label:
	var label: Label = UiStyle.label("", variation)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	return label


static func _button(key: String, variation: StringName = &"") -> Button:
	var button: Button = UiStyle.button(key, variation)
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return button


static func _gauge() -> ProgressBar:
	var gauge: ProgressBar = ProgressBar.new()
	gauge.show_percentage = false
	gauge.custom_minimum_size = GAUGE_SIZE
	return gauge


func _build_header() -> HBoxContainer:
	var header: HBoxContainer = HBoxContainer.new()
	header.add_theme_constant_override("separation", 16)
	header.add_child(_name)
	header.add_child(_sex_icon)
	header.add_child(_sex)
	_rarity.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(_rarity)
	var close: Button = UiStyle.button("ui.common.close")
	close.pressed.connect(_close)
	header.add_child(close)
	return header


## Level, experience and aptitudes.
func _build_progress() -> VBoxContainer:
	var column: VBoxContainer = VBoxContainer.new()
	column.custom_minimum_size.x = COLUMN_WIDTH
	column.add_child(_level)
	column.add_child(_xp_bar)
	column.add_child(_xp)
	column.add_child(UiStyle.label("ui.sheet.aptitudes", UiStyle.MUTED))
	_aptitudes.columns = 2
	_aptitudes.add_theme_constant_override("h_separation", 24)
	column.add_child(_aptitudes)
	return column


## Health, radiation, morale, room, family and care.
func _build_condition() -> VBoxContainer:
	var column: VBoxContainer = VBoxContainer.new()
	column.custom_minimum_size.x = COLUMN_WIDTH
	column.add_theme_constant_override("separation", 8)
	for node: Control in [_health, _health_bar, _radiation, _morale, _room, _family]:
		column.add_child(node)
	_medkit.pressed.connect(_send.bind("use_medkit"))
	_antirad.pressed.connect(_send.bind("use_antirad"))
	var care: HBoxContainer = HBoxContainer.new()
	care.add_theme_constant_override("separation", 8)
	for button: Button in [_medkit, _antirad]:
		button.clip_text = false
		care.add_child(button)
	column.add_child(care)
	return column


func _build_actions() -> HBoxContainer:
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	_change_room.pressed.connect(change_room)
	row.add_child(_change_room)
	_explore.pressed.connect(func() -> void: SendDialog.open_for(_game, resident_id))
	row.add_child(_explore)
	_expedition.pressed.connect(_follow)
	row.add_child(_expedition)
	var new_name: Button = _button("ui.sheet.rename")
	new_name.pressed.connect(rename)
	row.add_child(new_name)
	_salon.pressed.connect(restyle)
	row.add_child(_salon)
	_evict.pressed.connect(evict)
	row.add_child(_evict)
	return row


func _show_identity(resident: Dictionary) -> void:
	var rarity: String = resident.get("rarity", "")
	_name.text = "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]
	_name.add_theme_color_override("font_color", _game.content.rarity_color(rarity))
	_rarity.text = _game.content.display_name(_game.content.rarity_def(rarity))
	_rarity.add_theme_color_override("font_color", _game.content.rarity_color(rarity))
	_show_legend(resident)
	var sex: String = resident.get("sex", "")
	_sex_icon.texture = SexIcon.texture(sex)
	_sex.text = SexIcon.word(sex)
	Motion.write(_level, tr("ui.sheet.level") % resident.get("level", 0))
	var xp: int = resident.get("xp", 0)
	var current: int = resident.get("xp_current", 0)
	var next: Variant = resident.get("xp_next")
	_xp_bar.visible = next != null
	if next == null:
		_xp.text = tr("ui.sheet.xp_max") % NumberFormat.integer(xp)
		return
	var goal: int = next
	var done: String = NumberFormat.integer(xp)
	_xp.text = tr("ui.sheet.xp") % [done, NumberFormat.integer(goal)]
	_xp_bar.max_value = maxi(goal - current, 1)
	Motion.gauge_to(_xp_bar, xp - current)


func _show_legend(resident: Dictionary) -> void:
	var id: Variant = resident.get("legend")
	_legend.visible = id is String
	if not id is String:
		return
	var key: String = _game.content.def_of("legends", str(id)).get("description_key", "")
	_legend.text = tr("ui.sheet.legend") % tr(key)


func _show_aptitudes(resident: Dictionary) -> void:
	var values: Dictionary = resident.get("aptitudes", {})
	var base: Dictionary = resident.get("base_aptitudes", {})
	var defs: Array = _game.content.aptitude_defs()
	if _aptitudes.get_child_count() != 2 * defs.size():
		for index: int in 2 * defs.size():
			_aptitudes.add_child(_plain_label())
	for index: int in defs.size():
		var def: Dictionary = defs[index]
		var title: Label = _aptitudes.get_child(2 * index)
		var value: Label = _aptitudes.get_child(2 * index + 1)
		title.text = _game.content.display_name(def)
		var id: String = def.get("id", "")
		var effective: int = values.get(id, 0)
		var base_value: int = base.get(id, effective)
		var bonus: int = effective - base_value
		var written: String = str(effective) if bonus <= 0 else "%d (+%d)" % [effective, bonus]
		Motion.write(value, written)
		if bonus > 0:
			value.add_theme_color_override("font_color", UiStyle.GOOD)
		else:
			value.remove_theme_color_override("font_color")


func _show_condition(resident: Dictionary) -> void:
	var health: float = resident.get("health", 0.0)
	var max_health: float = resident.get("max_health", 0.0)
	_health.text = tr("ui.sheet.health") % [ceili(health), ceili(max_health)]
	var full_health: float = resident.get("full_health", max_health)
	_health_bar.max_value = maxf(full_health, 1.0)
	Motion.gauge_to(_health_bar, health)
	var radiation: float = resident.get("radiation", 0.0)
	_radiation.text = tr("ui.sheet.radiation") % ceili(radiation)
	var morale: int = resident.get("morale", 0)
	Motion.write(_morale, tr("ui.sheet.morale") % morale)
	_room.text = tr("ui.sheet.room") % _room_name(resident.get("room"))
	_show_family(resident)


## Child or pregnancy, with the time left.
func _show_family(resident: Dictionary) -> void:
	var now: int = _game.store.header.get("time_ms", 0)
	var pregnancy: Variant = resident.get("pregnancy")
	_family.visible = _is_child(resident) or pregnancy != null
	if pregnancy is Dictionary:
		var carried: Dictionary = pregnancy
		var due: int = carried.get("due_ms", now)
		_family.text = tr("ui.sheet.pregnant") % TimeFormat.duration(due - now)
	elif _is_child(resident):
		var grows: Variant = resident.get("grows_at_ms")
		var end: int = grows if grows is int else now
		_family.text = tr("ui.sheet.child") % TimeFormat.duration(end - now)


## A care button is enabled only when it would do something and there is stock.
func _show_care() -> void:
	var healing: Variant = _game.content.rules.get("healing")
	_medkit.visible = healing is Dictionary
	_antirad.visible = healing is Dictionary
	if healing is Dictionary:
		var rules: Dictionary = healing
		var medkit: String = rules.get("medkit_resource", "")
		var antirad: String = rules.get("antirad_resource", "")
		_show_care_button(_medkit, "ui.sheet.medkit", "medkit_preview", medkit)
		_show_care_button(_antirad, "ui.sheet.antirad", "antirad_preview", antirad)


func _show_care_button(button: Button, key: String, query: String, resource: String) -> void:
	var preview: Variant = _game.ask(query, {"resident": resident_id})
	var effect: float = preview if preview is float else 0.0
	var stock: float = _game.store.stock(resource)
	button.text = tr(key) % [ceili(effect), floori(stock)]
	button.disabled = effect <= 0.0 or stock < 1.0


## The explorers, or the quest of the resident.
func _follow() -> void:
	var resident: Dictionary = _game.store.residents.get(resident_id, {})
	if resident.get("away") == "quest":
		var team: int = resident.get("team", -1)
		QuestScreen.open_for(_game, team)
	else:
		ExplorersScreen.open_for(_game)


## Inside, the resident changes room or leaves to explore; outside, its place is shown.
func _show_outside(resident: Dictionary) -> void:
	var away: Variant = resident.get("away")
	_change_room.visible = away == null
	_explore.visible = away == null and _game.content.outside.enabled()
	_expedition.visible = away != null
	if away == null:
		var check: Variant = _game.ask("departure_check", {"resident": resident_id})
		var refusals: Dictionary = check if check is Dictionary else {"explore": "unknown"}
		_explore.disabled = refusals.get("explore") != null
		return
	_room.text = tr("ui.residents.away_%s" % away)


func _room_name(room: Variant) -> String:
	if room == null:
		return tr("ui.residents.no_room")
	var detail: Dictionary = _game.store.rooms.get(room, {})
	var def_id: String = detail.get("def", "")
	return _game.content.display_name(_game.content.room_def(def_id))


func _is_child(resident: Dictionary) -> bool:
	return resident.get("stage", "") == "child"


## Sends the command `type` about the resident.
func _send(type: String) -> void:
	_game.send_command({"type": type, "resident": resident_id})


func _on_changes_received(changes: Dictionary) -> void:
	var removed: Array = changes.get("removed_residents", [])
	if removed.has(resident_id):
		_close()
		return
	var residents: Array = changes.get("residents", [])
	for resident: Dictionary in residents:
		if resident.get("id", 0) == resident_id:
			refresh()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
