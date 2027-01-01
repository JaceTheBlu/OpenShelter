class_name FighterCard
extends CombatantCard
## A member of the team: health, radiation, medkit, gauge and critical button; a fallen member
## can be revived.

const WIDTH: float = 220.0
const CRIT_SIZE: Vector2 = Vector2(80, 80)

var resident_id: int = -1

var _game: Main
var _team: int = -1
var _gauge: ProgressBar = ProgressBar.new()
var _state: Label = ItemFormat.text_label("", UiStyle.MUTED)
var _crit: Button = UiStyle.button("")
var _indicator: CritIndicator = CritIndicator.new()
var _medkit: Button = UiStyle.button("")
var _revive: Button = UiStyle.button("", UiStyle.PRIMARY)
var _window: Dictionary = {}


## Builds the card of member `id` of team `team` of `game`.
func setup(game: Main, team: int, id: int) -> void:
	_game = game
	_team = team
	resident_id = id
	custom_minimum_size.x = WIDTH
	var resident: Dictionary = game.store.residents.get(id, game.store.fallen.get(id, {}))
	var portrait: Portrait = Portrait.new()
	portrait.show_resident(resident)
	build(portrait, OutsideFormat.resident_label(game, id))
	_gauge.show_percentage = false
	_gauge.custom_minimum_size.y = 8
	_gauge.max_value = 10000
	_column.add_child(_gauge)
	_state.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_column.add_child(_state)
	_crit.custom_minimum_size = CRIT_SIZE
	_crit.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_indicator.set_anchors_preset(Control.PRESET_FULL_RECT)
	_crit.add_child(_indicator)
	# The strike is decided as the finger goes down, not when it comes up.
	_crit.action_mode = BaseButton.ACTION_MODE_BUTTON_PRESS
	_crit.pressed.connect(strike)
	# Side by side, so the card fits a small screen.
	var actions: HBoxContainer = HBoxContainer.new()
	actions.alignment = BoxContainer.ALIGNMENT_CENTER
	actions.add_theme_constant_override("separation", 8)
	actions.add_child(_crit)
	for button: Button in [_medkit, _revive]:
		button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		actions.add_child(button)
	_column.add_child(actions)
	_medkit.pressed.connect(heal)
	_revive.pressed.connect(revive)
	_crit.hide()


## Shows the member; `fighter` is its entry of the fight, `{}` outside a fight.
func update(team: Dictionary, fighter: Dictionary, now: int) -> void:
	var fallen: Dictionary = _game.store.fallen.get(resident_id, {})
	var resident: Dictionary = _game.store.residents.get(resident_id, {})
	var down: bool = resident.is_empty()
	var full: float = resident.get("max_health", 1.0)
	var health: float = resident.get("health", 0.0)
	show_health(health, full)
	var medkits: int = team.get("medkits", 0)
	_medkit.visible = not down
	_medkit.text = tr("ui.quest.medkit") % medkits
	_medkit.disabled = medkits <= 0
	var price: Variant = fallen.get("revive_cost")
	_revive.visible = price is float
	if price is float:
		var units: float = price
		_revive.text = tr("ui.fallen.revive") % NumberFormat.integer(ceili(units))
	_window = {}
	_gauge.visible = not down and not fighter.is_empty()
	var radiation: float = resident.get("radiation", 0.0)
	_state.text = tr("ui.sheet.radiation") % ceili(radiation) if radiation > 0.0 else ""
	if down:
		_state.text = tr("ui.quest.down")
	if fighter.is_empty() or down:
		_crit.hide()
		_state.visible = not _state.text.is_empty()
		show_next_attack(-1, now)
		return
	var next: int = fighter.get("next_ms", -1)
	show_next_attack(next, now)
	_gauge.value = fighter.get("gauge", 0)
	var armed: Variant = fighter.get("armed")
	if armed is int:
		var multiplier: int = armed
		_state.text = tr("ui.quest.armed") % NumberFormat.decimal(multiplier / 10000.0, 2)
	if fighter.get("ready_ms") != null and armed == null:
		var window: Variant = _game.ask("critical_window", {"team": _team, "resident": resident_id})
		if window is Dictionary:
			_window = window
	_crit.visible = not _window.is_empty()
	_state.visible = not _state.text.is_empty()
	advance(now)


## Moves the bars and the critical indicator at `now`.
func advance(now: int) -> void:
	advance_attack(now)
	if not _window.is_empty():
		_indicator.show_window(_window, now)


## Arms the critical attack now.
func strike() -> void:
	_game.send_command({"type": "quest_critical", "team": _team, "resident": resident_id})


## Uses a medkit of the team.
func heal() -> void:
	_game.send_command({"type": "quest_use_medkit", "team": _team, "resident": resident_id})


## Revives the fallen member.
func revive() -> void:
	_game.send_command({"type": "revive_resident", "resident": resident_id})


## Button `"critical"`, `"medkit"` or `"revive"` (for the tests).
func button(action: String) -> Button:
	var buttons: Dictionary = {"critical": _crit, "medkit": _medkit, "revive": _revive}
	return buttons.get(action)
