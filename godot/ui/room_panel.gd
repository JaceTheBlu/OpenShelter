class_name RoomPanel
extends PanelContainer
## Panel of a room (docs/ROADMAP.md T1.23): name, level, state of the cycle, production, incident,
## residents, and the buttons collect, upgrade (cost, after a preview), rush (risk), destroy
## (refund, after a confirmation).
##
## Every value comes from `Main.room_detail` (`get_room` of the bridge) or the snapshots; the
## panel is refreshed when its room appears in an incremental snapshot, and closed when the room
## disappears. The progress bar follows `progress` each frame. The life of the room (training,
## couple, radio, fallen residents) is shown by a `RoomLifeSection` (T2.16), read again twice a
## second while the room has trainees or a radio.

const WIDTH: float = 440.0
## Distance the panel slides in from the right.
const SLIDE_IN: float = 56.0
## Time between two readings of the trainees and of the radio, in seconds.
const LIFE_PERIOD: float = 0.5

var room_id: int = -1

var _game: Main
var _screens: ScreenManager
var _title: Label = UiStyle.label("", UiStyle.TITLE)
var _status: Label = UiStyle.label("")
var _aptitude: Label = UiStyle.label("")
var _progress: ProgressBar = ProgressBar.new()
var _production: Label = UiStyle.label("")
var _gauges: CollectGauges = CollectGauges.new()
var _incident: Label = UiStyle.label("")
var _residents: VBoxContainer = VBoxContainer.new()
var _residents_title: Label = UiStyle.label("ui.room.residents")
var _life: RoomLifeSection = RoomLifeSection.new()
var _since_life: float = 0.0
var _collect: Button = UiStyle.button("ui.room.collect", UiStyle.PRIMARY)
var _upgrade: Button = UiStyle.button("")
var _rush: Button = UiStyle.button("")
var _destroy: Button = UiStyle.button("", UiStyle.DANGER)
var _craft: Label = UiStyle.label("")
## Health of the door, at the entrance (T5.18).
var _door: Label = UiStyle.label("")
## What a hair salon does, its price and whom it can serve (R.30), or what the office of the
## quests is for (R.39).
var _about: Label = UiStyle.label("")
var _workshop: Button = UiStyle.button("ui.workshop.open", UiStyle.PRIMARY)
var _theme: Button = UiStyle.button("ui.theme.open")
var _quests: Button = UiStyle.button("ui.quest.open_map", UiStyle.PRIMARY)
var _salon: Button = UiStyle.button("ui.salon.open", UiStyle.PRIMARY)
var _detail: Dictionary = {}


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_RIGHT_WIDE)
	offset_left = -WIDTH - 8
	offset_right = -8
	offset_top = 80
	offset_bottom = -88
	set_meta(ScreenManager.SLIDE, Vector2(SLIDE_IN, 0))
	grow_horizontal = Control.GROW_DIRECTION_BEGIN
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	var header: HBoxContainer = HBoxContainer.new()
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(_title)
	var close: Button = UiStyle.button("ui.common.close")
	close.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	close.pressed.connect(_close)
	header.add_child(close)
	column.add_child(header)
	var labels: Array[Label] = [_title, _aptitude, _status, _craft, _door, _about]
	labels.append_array([_production, _incident])
	for label: Label in labels:
		label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_aptitude.add_theme_color_override("font_color", FitFormat.OTHER)
	column.add_child(_build_content())
	column.add_child(_build_buttons())
	add_child(column)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)


## Shows room `id` of `game`; the panel is opened in `screens` by the caller.
func show_room(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_screens = screens
	room_id = id
	refresh()


## Reads the detail of the room again and shows it.
func refresh() -> void:
	_detail = _game.room_detail(room_id)
	if _detail.is_empty():
		_close()
		return
	var def_id: String = _detail.get("def", "")
	var def: Dictionary = _game.content.room_def(def_id)
	var level: int = _detail.get("level", 1)
	Motion.write(_title, tr("ui.room.name_level") % [_game.content.display_name(def), level])
	_show_aptitude(def_id)
	_show_status()
	_show_production()
	_show_craft()
	_show_door()
	_show_salon(def)
	_show_office(def)
	_show_incident()
	_show_residents(def)
	_life.show_room(_game, _screens, _detail)
	_show_buttons()


func _process(delta: float) -> void:
	_since_life += delta
	if _since_life < LIFE_PERIOD or not _life.is_changing():
		return
	_since_life = 0.0
	_detail = _game.room_detail(room_id)
	if not _detail.is_empty():
		_show_status()
		_life.show_room(_game, _screens, _detail)


## Opens the hair salon (R.26) on the first resident it can serve.
func open_salon() -> AppearanceDialog:
	var served: Array[int] = AppearanceDialog.clients(_game)
	if served.is_empty():
		return null
	var dialog: AppearanceDialog = AppearanceDialog.new()
	dialog.show_for(_game, _screens, served[0])
	return dialog


## Opens the recipes and the craft of the workshop (T3.12).
func open_workshop() -> WorkshopScreen:
	var screen: WorkshopScreen = WorkshopScreen.new()
	screen.show_workshop(_game, _screens, room_id)
	return screen


## Opens the choice of the theme of the room (T3.12).
func open_themes() -> ThemeScreen:
	var screen: ThemeScreen = ThemeScreen.new()
	screen.show_themes(_game, _screens, room_id)
	return screen


## Opens the preview of the next level (R.44); the upgrade is sent when it is confirmed.
func open_upgrade() -> UpgradeDialog:
	var dialog: UpgradeDialog = UpgradeDialog.new()
	dialog.confirmed.connect(_send.bind("upgrade_room"))
	if not dialog.show_upgrade(_game, _screens, room_id):
		dialog.free()
		return null
	return dialog


## Section of the training, couple, radio and fallen (for the tests).
func life() -> RoomLifeSection:
	return _life


## Lines of the residents shown: name and fit (for the tests).
func resident_lines() -> Array[String]:
	var lines: Array[String] = []
	for row: Node in _residents.get_children():
		if row is HBoxContainer:
			var parts: PackedStringArray = []
			for label: Node in row.get_children():
				if label is Label:
					var text: String = (label as Label).text
					parts.append(text)
			lines.append(" ".join(parts).strip_edges())
	return lines


## Text of the button `name` (`collect`, `upgrade`, `rush`, `destroy`, `workshop`, `theme`,
## `quests`), for the tests.
func button_text(button_name: String) -> String:
	return _button(button_name).text


## `true` if the button `name` is shown (for the tests).
func open_button_visible(button_name: String) -> bool:
	return _button(button_name).visible


## Presses the button `name` (for the tests).
func press(button_name: String) -> void:
	_button(button_name).pressed.emit()


## Gauges of the two resources (for the tests).
func gauges() -> CollectGauges:
	return _gauges


## Text about the hair salon or the office, `""` for another room (for the tests).
func about_text() -> String:
	return _about.text if _about.visible else ""


## Text of the state of the cycle (for the tests).
func status_text() -> String:
	return _status.text


## Everything between the title and the buttons; it scrolls when it is taller than the panel.
func _build_content() -> ScrollContainer:
	var scroll: ScrollContainer = TouchScroll.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	var column: VBoxContainer = VBoxContainer.new()
	column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	column.add_theme_constant_override("separation", 8)
	# The fallen and the training come before the lists, to stay above the fold.
	var nodes: Array[Control] = [
		_aptitude, _status, _about, _door, _craft, _progress, _incident, _life
	]
	nodes.append_array([_production, _gauges])
	for node: Control in nodes:
		column.add_child(node)
	_progress.show_percentage = false
	_progress.custom_minimum_size.y = 12
	_progress.max_value = 1.0
	column.add_child(_residents_title)
	column.add_child(_residents)
	scroll.add_child(column)
	return scroll


func _build_buttons() -> GridContainer:
	var grid: GridContainer = GridContainer.new()
	grid.columns = 2
	for button: Button in [_quests, _salon, _workshop, _theme]:
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		grid.add_child(button)
	for button: Button in [_collect, _upgrade, _rush, _destroy]:
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		grid.add_child(button)
	_workshop.pressed.connect(open_workshop)
	_theme.pressed.connect(open_themes)
	_salon.pressed.connect(open_salon)
	_quests.pressed.connect(func() -> void: QuestMapScreen.open_for(_game))
	_collect.pressed.connect(_send.bind("collect"))
	_upgrade.pressed.connect(open_upgrade)
	_rush.pressed.connect(_send.bind("rush"))
	_destroy.pressed.connect(_ask_destroy)
	return grid


func _show_status() -> void:
	var status: Variant = _detail.get("cycle_status")
	# The gauges of a room of two resources already show a cycle under way.
	var shown_by_gauges: bool = status == "running" and _has_two_resources()
	_status.visible = status != null and not shown_by_gauges
	_progress.visible = status != null
	if status != null:
		var def_id: String = _detail.get("def", "")
		var key: String = "ui.cycle.%s" % status
		if _game.content.is_radio(def_id) and status == "ready":
			key = "ui.radio.waiting"
		elif _game.content.is_radio(def_id) and status == "running":
			key = "ui.radio.calling"
		_status.text = tr(key)
	_show_progress()


func _has_two_resources() -> bool:
	var collect: Variant = _detail.get("collect")
	if not collect is Dictionary:
		return false
	var preview: Dictionary = collect
	var extra: Array = preview.get("extra", [])
	return not extra.is_empty()


func _show_progress() -> void:
	var entry: Dictionary = _game.store.progress.get(room_id, {})
	var cycle: int = entry.get("cycle_ms", 0)
	var elapsed: int = entry.get("elapsed_ms", 0)
	var state: String = _detail.get("state", "")
	_progress.value = 1.0 if state == "ready" else (float(elapsed) / cycle if cycle > 0 else 0.0)
	_gauges.set_ratio(_progress.value)
	_progress.visible = _detail.get("cycle_status") != null and not _gauges.visible


func _show_production() -> void:
	var collect: Variant = _detail.get("collect")
	_production.visible = collect is Dictionary
	_gauges.show_preview(_game.content, collect)
	_show_progress()
	if not collect is Dictionary:
		return
	var preview: Dictionary = collect
	var resource_id: String = preview.get("resource", "")
	var resource: String = _game.content.display_name(_game.content.resource_def(resource_id))
	var amount: float = preview.get("amount", 0.0)
	var bonus: float = preview.get("bonus", 0.0)
	var chance: int = preview.get("bonus_chance", 0)
	var made: String = NumberFormat.integer(floori(amount))
	var lines: PackedStringArray = []
	# The gauges of a room of two resources give the quantities: they are not written twice.
	if not _has_two_resources():
		lines.append(tr("ui.room.production") % [made, resource])
	if bonus > 0.0:
		var extra: String = NumberFormat.integer(floori(bonus))
		var odds: String = NumberFormat.decimal(chance / 100.0, 0)
		lines.append(tr("ui.room.bonus") % [extra, odds])
	_production.text = "\n".join(lines)
	_production.visible = not lines.is_empty()


## The text `key` with the amount `value` of the detail (`null`: 0) in cells.
func _price(key: String, value: Variant) -> String:
	var cells: float = 0.0 if value == null else value
	return tr(key) % NumberFormat.integer(floori(cells))


## The door resists raids: its health now, and after the next upgrade.
func _show_door() -> void:
	var door: Variant = _detail.get("door")
	_door.visible = door is Dictionary
	if not door is Dictionary:
		return
	var values: Dictionary = door
	var health: float = values.get("health", 0.0)
	var next: Variant = values.get("next")
	_door.text = tr("ui.room.door") % NumberFormat.integer(ceili(health))
	if next != null:
		var after: float = next
		_door.text += "\n" + tr("ui.room.door_next") % NumberFormat.integer(ceili(after))


## A hair salon has no worker and no production: it tells what it does and for how much.
func _show_salon(def: Dictionary) -> void:
	var salon: Variant = _detail.get("salon")
	_about.visible = salon is Dictionary
	if not salon is Dictionary:
		return
	var prices: Dictionary = salon
	var lines: PackedStringArray = []
	lines.append(_price("ui.salon.room_price", prices.get("cost")))
	if prices.get("next") != null:
		lines.append(_price("ui.salon.room_next", prices.get("next")))
	if _game.ask("salon_cost") == null:
		lines.append(tr("ui.salon.closed"))
	else:
		lines.append(tr("ui.salon.room_clients") % AppearanceDialog.clients(_game).size())
	var description: String = tr(str(def.get("description_key", "")))
	_about.text = description + "\n\n" + "\n".join(lines)


## The office has no worker either: it tells what it is for and where the teams are.
func _show_office(def: Dictionary) -> void:
	if not def.get("quest_office") is Dictionary:
		return
	var answer: Variant = _game.ask("quest_slots")
	var slots: int = answer if answer != null else 0
	var quests: Variant = _game.ask("available_quests")
	var offered: Array = quests if quests is Array else []
	var lines: PackedStringArray = []
	lines.append(tr("ui.quest.office_teams") % [_game.store.teams.size(), slots])
	lines.append(tr("ui.quest.office_offered") % offered.size())
	lines.append(tr("ui.quest.office_help"))
	var description: String = tr(str(def.get("description_key", "")))
	_about.text = description + "\n\n" + "\n".join(lines)
	_about.visible = true


## Text of the door, `""` without one (for the tests).
func door_text() -> String:
	return _door.text if _door.visible else ""


func _show_incident() -> void:
	var incident: Variant = _detail.get("incident_detail")
	_incident.visible = incident is Dictionary
	if not incident is Dictionary:
		return
	var details: Dictionary = incident
	var def_id: String = details.get("def", "")
	var incident_name: String = _game.content.display_name(
		_game.content.def_of("incidents", def_id)
	)
	var health: float = details.get("health", 0.0)
	var max_health: float = details.get("max_health", 0.0)
	_incident.text = tr("ui.room.incident") % [incident_name, ceili(health), ceili(max_health)]
	_incident.add_theme_color_override("font_color", UiStyle.ALERT)


func _show_aptitude(def_id: String) -> void:
	var aptitude: String = _game.content.room_aptitude(def_id)
	_aptitude.visible = not aptitude.is_empty()
	if aptitude.is_empty():
		return
	var aptitude_name: String = _game.content.display_name(_game.content.aptitude_def(aptitude))
	_aptitude.text = (
		tr("ui.room.aptitude") % [aptitude_name, _game.content.aptitude_short(aptitude)]
	)


func _show_residents(_def: Dictionary) -> void:
	for child: Node in _residents.get_children():
		_residents.remove_child(child)
		child.queue_free()
	for id: int in _detail.get("residents", []):
		var resident: Dictionary = _game.store.residents.get(id, {})
		_residents.add_child(_resident_row(id, resident))
	var capacity: Variant = _detail.get("capacity")
	# Nobody works in a room without places (the office).
	var places: bool = not (capacity is int and capacity == 0)
	_residents_title.visible = places
	_residents.visible = places
	# The places taken are written beside the title, which saves a line (R.28).
	var taken: Array = _detail.get("residents", [])
	var title: String = "ui.room.residents"
	if capacity != null and places:
		title = tr("ui.room.residents_places") % [taken.size(), capacity]
	_residents_title.text = title
	if _residents.get_child_count() == 0:
		_residents.add_child(UiStyle.label("ui.room.no_resident"))


## A resident of the room: its name, then the aptitude of the room and its value, coloured.
func _resident_row(id: int, resident: Dictionary) -> HBoxContainer:
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	var name_text: String = (
		"%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]
	)
	if resident.get("stage", "") == "child":
		name_text += " · " + tr("ui.resident.child")
	elif resident.get("pregnancy") != null:
		name_text += " · " + tr("ui.resident.pregnant")
	var name_label: Label = UiStyle.label(name_text)
	name_label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	var rarity: String = resident.get("rarity", "")
	name_label.add_theme_color_override("font_color", _game.content.rarity_color(rarity))
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.clip_text = true
	row.add_child(SexIcon.rect(str(resident.get("sex", ""))))
	row.add_child(name_label)
	var fit: Dictionary = _game.aptitude_fit(id, room_id)
	var fit_text: String = FitFormat.text(_game.content, fit)
	if not fit_text.is_empty():
		var fit_label: Label = UiStyle.label(fit_text)
		fit_label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		fit_label.add_theme_color_override("font_color", FitFormat.color(fit))
		row.add_child(fit_label)
	return row


func _show_buttons() -> void:
	var state: String = _detail.get("state", "")
	_collect.text = tr("ui.room.collect")
	var upgrade_cost: Variant = _detail.get("upgrade_cost")
	_upgrade.disabled = upgrade_cost == null
	_upgrade.text = (
		tr("ui.room.max_level") if upgrade_cost == null else _price("ui.room.upgrade", upgrade_cost)
	)
	var risk: Variant = _detail.get("rush_fail_percent")
	_rush.visible = risk != null
	var craft: Variant = _detail.get("craft")
	var crafted: bool = ItemFormat.is_craft_ready(craft)
	_collect.visible = risk != null or crafted
	_collect.disabled = state != "ready" and not crafted
	_show_workshop_buttons()
	var money: Texture2D = ResourceIcon.currency(_game.content)
	ResourceIcon.on_button(_upgrade, null if upgrade_cost == null else money)
	ResourceIcon.on_button(_destroy, money)
	if risk != null:
		_rush.text = tr("ui.room.rush") % risk
	var refund: Variant = _detail.get("destroy_refund")
	_destroy.visible = refund != null
	if refund != null:
		_destroy.text = _price("ui.room.destroy", refund)


## The workshop button for a workshop; the theme button when a theme is made for the room.
func _show_workshop_buttons() -> void:
	var def_id: String = _detail.get("def", "")
	var def: Dictionary = _game.content.room_def(def_id)
	_workshop.visible = def.get("crafting") is Dictionary
	_theme.visible = ThemeScreen.applies(_game.content, def_id)
	_quests.visible = def.get("quest_office") is Dictionary
	_salon.visible = def.get("salon") is Dictionary
	_salon.disabled = _salon.visible and _game.ask("salon_cost") == null


## What a workshop is making.
func _show_craft() -> void:
	var craft: Variant = _detail.get("craft")
	_craft.visible = craft is Dictionary
	if not craft is Dictionary:
		return
	var made: Dictionary = craft
	var recipe: String = made.get("recipe", "")
	var result: Dictionary = _game.content.equipment.result_of(recipe)
	var key: String = "ui.workshop.ready" if made.get("ready", false) else "ui.workshop.making"
	_craft.text = tr(key) % _game.content.display_name(result)


func _button(button_name: String) -> Button:
	var buttons: Dictionary = {
		"collect": _collect,
		"upgrade": _upgrade,
		"rush": _rush,
		"workshop": _workshop,
		"theme": _theme,
		"quests": _quests,
		"salon": _salon,
	}
	return buttons.get(button_name, _destroy)


func _send(type: String) -> void:
	if _game.send_command({"type": type, "room": room_id}):
		refresh()


func _ask_destroy() -> void:
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_send.bind("destroy_room"))
	var refund: Variant = _detail.get("destroy_refund")
	dialog.ask(_screens, _price("ui.room.destroy_confirm", refund))


func _on_changes_received(changes: Dictionary) -> void:
	if _game == null:
		return
	var fallen: Array = changes.get("fallen", [])
	var removed_fallen: Array = changes.get("removed_fallen", [])
	if not fallen.is_empty() or not removed_fallen.is_empty():
		refresh()
	var removed: Array = changes.get("removed_rooms", [])
	if removed.has(room_id):
		_close()
		return
	for room: Dictionary in changes.get("rooms", []):
		if room.get("id", -1) == room_id:
			refresh()
			return
	_show_progress()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
