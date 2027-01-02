class_name ExpeditionCard
extends PanelContainer
## One explorer of the `ExplorersScreen` (docs/ROADMAP.md T4.15): where it is and since when,
## its health, radiation, care and loot, and what can be done. The card is built once per
## phase and its values are rewritten in place, so a button keeps under the finger.

const GAUGE_SIZE: Vector2 = Vector2(180, 12)

var resident_id: int = -1

var _game: Main
var _screen: ExplorersScreen
var _status: Label = ItemFormat.text_label("")
var _health: Label = ItemFormat.text_label("")
var _health_bar: ProgressBar = ProgressBar.new()
var _care: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _loot: Label = ItemFormat.text_label("")
var _actions: HFlowContainer = HFlowContainer.new()
var _buttons: Dictionary = {}


## Builds the card of explorer `id` of `screen`.
func setup(game: Main, screen: ExplorersScreen, id: int) -> void:
	_game = game
	_screen = screen
	resident_id = id
	var style: StyleBoxFlat = UiStyle.flat(UiStyle.SURFACE, 8)
	style.set_content_margin_all(10)
	add_theme_stylebox_override("panel", style)
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 6)
	var header: HBoxContainer = HBoxContainer.new()
	header.add_theme_constant_override("separation", 16)
	header.add_child(OutsideFormat.resident_label(game, id, UiStyle.TITLE))
	_status.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	header.add_child(_status)
	column.add_child(header)
	var condition: HBoxContainer = HBoxContainer.new()
	condition.add_theme_constant_override("separation", 12)
	_health_bar.show_percentage = false
	_health_bar.custom_minimum_size = GAUGE_SIZE
	_health_bar.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	condition.add_child(_health_bar)
	condition.add_child(_health)
	column.add_child(condition)
	column.add_child(_care)
	column.add_child(_loot)
	_actions.add_theme_constant_override("h_separation", 8)
	_actions.add_theme_constant_override("v_separation", 8)
	column.add_child(_actions)
	add_child(column)
	_build_actions()
	update()


## Rewrites the values of the card from the last snapshot and the queries of the core.
func update() -> void:
	var expedition: Dictionary = _game.store.expeditions.get(resident_id, {})
	if expedition.is_empty():
		return
	_show_status(expedition)
	_show_condition(expedition)
	var bag: Dictionary = expedition.get("loot", {})
	var loot: String = OutsideFormat.loot_summary(_game.content, bag)
	_loot.text = tr("ui.explore.loot") % (tr("ui.outside.nothing") if loot.is_empty() else loot)
	_show_actions(expedition)


## Button `"journal"`, `"recall"`, `"accelerate"`, `"loot"`, `"clear"`, `"revive"` or
## `"dismiss"`, or `null` (for the tests).
func button(action: String) -> Button:
	return _buttons.get(action)


func _add_button(action: String, key: String, pressed: Callable, variation: StringName) -> void:
	var created: Button = UiStyle.button(key, variation)
	created.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	created.text = tr(key)
	created.pressed.connect(pressed)
	_buttons[action] = created
	_actions.add_child(created)


func _build_actions() -> void:
	var expedition: Dictionary = _game.store.expeditions.get(resident_id, {})
	var phase: String = expedition.get("phase", "")
	_add_button("journal", "ui.explore.journal", _screen.open_journal.bind(resident_id), &"")
	match phase:
		"outbound":
			_add_button("recall", "ui.explore.recall", _recall, UiStyle.PRIMARY)
		"returning":
			_add_button("accelerate", "ui.outside.accelerate", _accelerate, UiStyle.PRIMARY)
		"returned":
			_add_button("loot", "ui.explore.see_loot", _screen.open_loot.bind(resident_id), &"")
			_add_button("clear", "ui.explore.clear", _clear, UiStyle.PRIMARY)
		"fallen":
			_add_button("revive", "ui.fallen.revive", _revive, UiStyle.PRIMARY)
			_add_button("dismiss", "ui.fallen.dismiss", _dismiss, UiStyle.DANGER)


func _show_status(expedition: Dictionary) -> void:
	var now: int = _game.store.header.get("time_ms", 0)
	var started: int = expedition.get("started_ms", now)
	var phase: String = expedition.get("phase", "")
	_status.remove_theme_color_override("font_color")
	match phase:
		"outbound":
			_status.text = tr("ui.explore.outbound") % TimeFormat.duration(now - started)
		"returning":
			var arrives: int = expedition.get("arrives_ms", now)
			_status.text = tr("ui.explore.returning") % TimeFormat.duration(arrives - now)
			_status.add_theme_color_override("font_color", UiStyle.ACCENT)
		"returned":
			_status.text = tr("ui.explore.returned")
			_status.add_theme_color_override("font_color", UiStyle.GOOD)
		"fallen":
			_status.text = tr("ui.explore.fallen")
			_status.add_theme_color_override("font_color", UiStyle.ALERT)


func _show_condition(expedition: Dictionary) -> void:
	var resident: Dictionary = _game.store.residents.get(resident_id, {})
	var health: float = resident.get("health", 0.0)
	var max_health: float = resident.get("max_health", 0.0)
	var radiation: float = resident.get("radiation", 0.0)
	var full: float = resident.get("full_health", max_health)
	_health_bar.visible = not resident.is_empty()
	_health_bar.max_value = maxf(full, 1.0)
	_health_bar.value = health
	_health.visible = not resident.is_empty()
	var low: bool = health < max_health * 0.35
	_health_bar.modulate = UiStyle.ALERT if low else Color.WHITE
	_health.text = (
		"%s · %s"
		% [
			tr("ui.sheet.health") % [ceili(health), ceili(max_health)],
			tr("ui.sheet.radiation") % ceili(radiation),
		]
	)
	var medkits: int = expedition.get("medkits", 0)
	var antirads: int = expedition.get("antirads", 0)
	_care.text = tr("ui.explore.care") % [medkits, antirads]


func _show_actions(expedition: Dictionary) -> void:
	var count: int = expedition.get("journal_count", 0)
	var journal: Button = _buttons["journal"]
	journal.text = tr("ui.explore.journal") % count
	if _buttons.has("recall"):
		var back: Variant = _game.ask("recall_duration", {"resident": resident_id})
		var duration: int = back if back is int else 0
		var recall: Button = _buttons["recall"]
		recall.text = tr("ui.explore.recall") % TimeFormat.duration(duration)
	if _buttons.has("accelerate"):
		var cost: Variant = _game.ask("accelerator_cost", {"target": {"expedition": resident_id}})
		var accelerate: Button = _buttons["accelerate"]
		accelerate.visible = cost is int
		if cost is int:
			var price: int = cost
			accelerate.text = tr("ui.outside.accelerate") % NumberFormat.integer(price)
			ResourceIcon.on_button(accelerate, ResourceIcon.accelerator(_game.content))
	if _buttons.has("revive"):
		var fallen: Dictionary = _game.store.fallen.get(resident_id, {})
		var price: Variant = fallen.get("revive_cost")
		var revive: Button = _buttons["revive"]
		revive.visible = price is float
		if price is float:
			var units: float = price
			revive.text = tr("ui.fallen.revive") % NumberFormat.integer(ceili(units))


func _recall() -> void:
	_game.send_command({"type": "recall_explorer", "resident": resident_id})


func _accelerate() -> void:
	_game.send_command({"type": "use_accelerator", "target": {"expedition": resident_id}})


func _clear() -> void:
	_game.send_command({"type": "clear_expedition_report", "resident": resident_id})


func _revive() -> void:
	_game.send_command({"type": "revive_resident", "resident": resident_id})


func _dismiss() -> void:
	var dialog: ConfirmDialog = ConfirmDialog.new()
	var id: int = resident_id
	var game: Main = _game
	dialog.confirmed.connect(
		func() -> void: game.send_command({"type": "dismiss_fallen", "resident": id})
	)
	var name: String = ItemFormat.resident_name(_game.store, id)
	dialog.ask(_game.screens(), tr("ui.fallen.dismiss_confirm") % name)
