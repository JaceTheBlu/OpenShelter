class_name SendDialog
extends CenterContainer
## Dialog that sends a resident to explore (docs/ROADMAP.md T4.15): the medkits and anti-rads
## it carries, then `start_exploration`. The limits shown are the ones of the rules and of the
## stock; the command is the judge, and a refusal keeps the dialog open. A risky departure is
## warned about (`expedition_risk`), and confirmed when the risk is high; nothing forbids it.

const WIDTH: float = 520.0

var resident_id: int = -1

var _game: Main
var _screens: ScreenManager
var _title: Label = ItemFormat.text_label("", UiStyle.TITLE)
var _condition: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _medkits: CareStepper = CareStepper.new()
var _antirads: CareStepper = CareStepper.new()
var _risk: Label = ItemFormat.text_label("")
var _go: Button = UiStyle.button("ui.explore.go", UiStyle.PRIMARY)


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.custom_minimum_size.x = WIDTH
	column.add_theme_constant_override("separation", 14)
	column.add_child(_title)
	column.add_child(_condition)
	var hint: Label = UiStyle.label("ui.explore.hint", UiStyle.MUTED)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(hint)
	column.add_child(_medkits)
	column.add_child(_antirads)
	column.add_child(_risk)
	for care: CareStepper in [_medkits, _antirads]:
		care.changed.connect(func(_value: int) -> void: _show_risk())
	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_END
	row.add_theme_constant_override("separation", 12)
	var cancel: Button = UiStyle.button("ui.common.cancel")
	cancel.pressed.connect(_close)
	row.add_child(cancel)
	_go.pressed.connect(submit)
	row.add_child(_go)
	column.add_child(row)
	panel.add_child(column)
	add_child(panel)


## Opens the dialog for resident `id` of `game` in `screens`.
func show_for(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_screens = screens
	resident_id = id
	var resident: Dictionary = game.store.residents.get(id, {})
	_title.text = tr("ui.explore.title") % ItemFormat.resident_name(game.store, id)
	var health: float = resident.get("health", 0.0)
	var max_health: float = resident.get("max_health", 0.0)
	var level: int = resident.get("level", 0)
	_condition.text = tr("ui.explore.condition") % [level, ceili(health), ceili(max_health)]
	_setup_care(_medkits, "medkit_resource", "ui.explore.medkits")
	_setup_care(_antirads, "antirad_resource", "ui.explore.antirads")
	_show_risk()
	screens.open(self)


## Opens the dialog for resident `id` of `game`.
static func open_for(game: Main, id: int) -> void:
	SendDialog.new().show_for(game, game.screens(), id)


## The stepper of the medkits (`"medkit"`) or of the anti-rads (`"antirad"`), for the tests.
func stepper(kind: String) -> CareStepper:
	return _medkits if kind == "medkit" else _antirads


## Sends the resident; a high risk is confirmed first.
func submit() -> void:
	var risk: Variant = _ask_risk()
	if RiskFormat.is_high(risk):
		RiskFormat.confirm(_screens, RiskFormat.warning(_game, risk, false), _send)
	else:
		_send()


## Text of the warning shown, `""` when there is none (for the tests).
func risk_text() -> String:
	return _risk.text if _risk.visible else ""


func _send() -> void:
	var sent: bool = (
		_game
		. send_command(
			{
				"type": "start_exploration",
				"resident": resident_id,
				"medkits": _medkits.value,
				"antirads": _antirads.value,
			}
		)
	)
	if sent:
		_close()


func _ask_risk() -> Variant:
	var args: Dictionary = {
		"resident": resident_id, "medkits": _medkits.value, "antirads": _antirads.value
	}
	return _game.ask("expedition_risk", args)


func _show_risk() -> void:
	RiskFormat.show_in(_game, _risk, _ask_risk(), false)


func _setup_care(care: CareStepper, rule: String, key: String) -> void:
	var healing: Variant = _game.content.rules.get("healing")
	care.visible = healing is Dictionary
	if not healing is Dictionary:
		return
	var rules: Dictionary = healing
	var resource: String = rules.get(rule, "")
	var stock: int = floori(_game.store.stock(resource))
	var outside: Dictionary = _game.content.rules.get("outside", {})
	var carried: int = outside.get("max_carried", 0)
	care.setup(tr(key) % stock, mini(stock, carried))


func _close() -> void:
	if _screens != null:
		_screens.close(self)
