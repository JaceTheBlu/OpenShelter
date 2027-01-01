class_name AppearanceDialog
extends CenterContainer
## Hair salon (docs/ROADMAP.md R.26): the haircut, the colours and the beard of a resident, with
## a preview, then `set_appearance` for the price of the salon. The choices are those of the
## packs (`appearance` of the definitions); the core checks them and takes the price.

const PREVIEW_ZOOM: float = 3.5
const SWATCH: Vector2 = Vector2(48, 48)
const SWATCHES_PER_ROW: int = 5
const NAME_WIDTH: int = 220

var resident_id: int = -1

var _game: Main
var _screens: ScreenManager
## Appearance chosen: `{"hair_style", "hair_color", "outfit_color", "beard"}`.
var _look: Dictionary = {}
var _name: Label = UiStyle.label("", UiStyle.TITLE)
var _preview: CenterContainer = CenterContainer.new()
var _style: Label = UiStyle.label("")
var _hair: GridContainer = _swatch_grid()
var _outfit: GridContainer = _swatch_grid()
var _beard: CheckButton = CheckButton.new()
var _price: Label = UiStyle.label("", UiStyle.MUTED)
var _confirm: Button = UiStyle.button("ui.salon.confirm", UiStyle.PRIMARY)


func _init() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var panel: PanelContainer = UiStyle.panel()
	var column: VBoxContainer = VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	column.add_child(_build_header())
	var body: HBoxContainer = HBoxContainer.new()
	body.add_theme_constant_override("separation", 24)
	_preview.custom_minimum_size = Portrait.SIZE * (PREVIEW_ZOOM / Portrait.ZOOM)
	body.add_child(_preview)
	body.add_child(_build_choices())
	column.add_child(FitScroll.new(panel, body))
	column.add_child(_build_footer())
	panel.add_child(column)
	add_child(panel)


func _ready() -> void:
	GameEvents.changes_received.connect(_on_changes_received)


## The residents that the salon can serve: the adults inside, by identifier.
static func clients(game: Main) -> Array[int]:
	var ids: Array[int] = []
	for id: int in game.store.residents:
		var resident: Dictionary = game.store.residents[id]
		if resident.get("away") == null and resident.get("stage", "") != "child":
			ids.append(id)
	ids.sort()
	return ids


## Opens the salon for resident `id` of `game` in `screens`.
func show_for(game: Main, screens: ScreenManager, id: int) -> void:
	_game = game
	_screens = screens
	_select(id)
	screens.open(self)


## Serves the next resident (`step` 1) or the previous one (-1).
func turn(step: int) -> void:
	var served: Array[int] = clients(_game)
	if served.is_empty():
		return
	var at: int = served.find(resident_id)
	_select(served[posmod(at + step, served.size())])


## Takes the next haircut (`step` 1) or the previous one (-1).
func change_style(step: int) -> void:
	var count: int = _styles().size()
	if count > 0:
		_choose("hair_style", posmod(_chosen("hair_style") + step, count))


func choose_hair(index: int) -> void:
	_choose("hair_color", index)


func choose_outfit(index: int) -> void:
	_choose("outfit_color", index)


func choose_beard(beard: bool) -> void:
	_choose("beard", beard)


## The appearance chosen (for the tests).
func chosen() -> Dictionary:
	return _look.duplicate()


## The resident as it would look (for the tests).
func preview() -> ResidentView:
	var portrait: Portrait = _preview.get_child(_preview.get_child_count() - 1)
	return portrait.get_child(0)


func confirm_button() -> Button:
	return _confirm


## Sends the appearance chosen; closes the salon if it is accepted.
func submit() -> void:
	var command: Dictionary = {"type": "set_appearance", "resident": resident_id, "look": _look}
	if _game.send_command(command):
		_close()


func _select(id: int) -> void:
	resident_id = id
	var look: Dictionary = _resident().get("look", {})
	var style: int = look.get("hair_style", 0)
	var hair: int = look.get("hair_color", 0)
	var outfit: int = look.get("outfit_color", 0)
	var beard: bool = look.get("beard", false)
	_look = {"hair_style": style, "hair_color": hair, "outfit_color": outfit, "beard": beard}
	_refresh()


func _resident() -> Dictionary:
	return _game.store.residents.get(resident_id, {})


func _appearance() -> Dictionary:
	var appearance: Variant = _game.content.definitions.get("appearance")
	return appearance if appearance is Dictionary else {}


func _styles() -> Array:
	var styles: Dictionary = _appearance().get("hair_styles", {})
	return styles.get(_resident().get("sex", ""), [])


func _chosen(field: String) -> int:
	return _look.get(field, 0)


func _choose(field: String, value: Variant) -> void:
	_look[field] = value
	_refresh()


func _refresh() -> void:
	var resident: Dictionary = _resident()
	if resident.is_empty():
		return
	_name.text = "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]
	var styles: Array = _styles()
	var index: int = _chosen("hair_style")
	var style: Dictionary = styles[index] if index < styles.size() else {}
	_style.text = tr(str(style.get("name_key", "")))
	_show_swatches(_hair, "hair_colors", "hair_color", choose_hair)
	_show_swatches(_outfit, "outfit_colors", "outfit_color", choose_outfit)
	_beard.visible = resident.get("sex", "") == "male"
	var beard: bool = _look["beard"]
	_beard.set_pressed_no_signal(beard)
	_show_preview(resident, str(style.get("id", "")))
	_show_price(resident)


func _show_preview(resident: Dictionary, style: String) -> void:
	var appearance: Dictionary = _appearance()
	var hair: Array = appearance.get("hair_colors", [])
	var outfit: Array = appearance.get("outfit_colors", [])
	var look: Dictionary = _look.duplicate()
	look["style"] = style
	if _chosen("hair_color") < hair.size():
		look["hair"] = hair[_chosen("hair_color")]
	if _chosen("outfit_color") < outfit.size():
		look["outfit"] = outfit[_chosen("outfit_color")]
	var shown: Dictionary = resident.duplicate()
	shown["look"] = look
	for child: Node in _preview.get_children():
		_preview.remove_child(child)
		child.queue_free()
	var portrait: Portrait = Portrait.new()
	portrait.show_resident(shown, PREVIEW_ZOOM)
	_preview.add_child(portrait)


## The price of the salon; nothing to confirm without a salon at work or without a change.
func _show_price(resident: Dictionary) -> void:
	var cost: Variant = _game.ask("salon_cost")
	var current: Dictionary = resident.get("look", {})
	var changed: bool = false
	for field: String in _look:
		changed = changed or current.get(field) != _look[field]
	_confirm.disabled = cost == null or not changed
	if cost == null:
		_price.text = tr("ui.salon.closed")
	else:
		var cells: float = cost
		_price.text = tr("ui.salon.price") % NumberFormat.integer(floori(cells))


## One button per colour of the list `list` of the packs; the chosen one is framed.
func _show_swatches(grid: GridContainer, list: String, field: String, choose: Callable) -> void:
	var colors: Array = _appearance().get(list, [])
	while grid.get_child_count() < colors.size():
		var index: int = grid.get_child_count()
		var button: Button = Button.new()
		button.custom_minimum_size = SWATCH
		button.pressed.connect(choose.bind(index))
		grid.add_child(button)
	for index: int in grid.get_child_count():
		var button: Button = grid.get_child(index)
		var color: Color = Color.from_string(str(colors[index]), UiStyle.TEXT)
		var box: StyleBoxFlat = StyleBoxFlat.new()
		box.bg_color = color
		box.set_corner_radius_all(8)
		if index == _chosen(field):
			box.set_border_width_all(5)
			box.border_color = UiStyle.TEXT
		for state: String in ["normal", "hover", "pressed", "focus"]:
			button.add_theme_stylebox_override(state, box)


func _build_header() -> HBoxContainer:
	var header: HBoxContainer = HBoxContainer.new()
	header.add_theme_constant_override("separation", 12)
	var title: Label = UiStyle.label("ui.salon.title", UiStyle.MUTED)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	header.add_child(_arrow("<", turn.bind(-1)))
	_name.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	header.add_child(_name)
	header.add_child(_arrow(">", turn.bind(1)))
	return header


func _build_choices() -> GridContainer:
	var grid: GridContainer = GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 16)
	grid.add_theme_constant_override("v_separation", 10)
	grid.add_child(UiStyle.label("ui.salon.style"))
	var style: HBoxContainer = HBoxContainer.new()
	style.add_child(_arrow("<", change_style.bind(-1)))
	_style.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_style.custom_minimum_size.x = NAME_WIDTH
	_style.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	style.add_child(_style)
	style.add_child(_arrow(">", change_style.bind(1)))
	grid.add_child(style)
	grid.add_child(UiStyle.label("ui.salon.hair"))
	grid.add_child(_hair)
	grid.add_child(UiStyle.label("ui.salon.outfit"))
	grid.add_child(_outfit)
	grid.add_child(Control.new())
	_beard.text = "ui.salon.beard"
	_beard.custom_minimum_size.y = UiStyle.MIN_BUTTON.y
	_beard.toggled.connect(choose_beard)
	grid.add_child(_beard)
	return grid


func _build_footer() -> HBoxContainer:
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	_price.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_price.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(_price)
	var cancel: Button = UiStyle.button("ui.common.cancel")
	cancel.pressed.connect(_close)
	row.add_child(cancel)
	_confirm.pressed.connect(submit)
	row.add_child(_confirm)
	return row


static func _arrow(text: String, action: Callable) -> Button:
	var button: Button = UiStyle.button(text)
	button.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	button.pressed.connect(action)
	return button


static func _swatch_grid() -> GridContainer:
	var grid: GridContainer = GridContainer.new()
	grid.columns = SWATCHES_PER_ROW
	return grid


func _on_changes_received(changes: Dictionary) -> void:
	var removed: Array = changes.get("removed_residents", [])
	if removed.has(resident_id):
		_close()
		return
	for resident: Dictionary in changes.get("residents", []):
		if resident.get("id", 0) == resident_id:
			_refresh()


func _close() -> void:
	if _screens != null:
		_screens.close(self)
