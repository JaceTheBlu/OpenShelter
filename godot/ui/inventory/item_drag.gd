class_name ItemDrag
extends Control
## Drag and drop of an item of the inventory on a resident (docs/ROADMAP.md T1.54): on the
## resident of the sheet open below the inventory, or on a resident of the shelter. While the
## item is carried, the inventory is seen through and a card gives the gain (`equip_preview` of
## the bridge); a drop sends `equip_item`. Contains no game rule: the command decides.

## Distance in screen pixels beyond which a press becomes a drag.
const THRESHOLD: float = 12.0
## Radius around a finger where a resident of the shelter is caught, in screen pixels.
const CATCH_RADIUS: float = 32.0
## Space between the card and the edge of the screen.
const CARD_MARGIN: float = 16.0
const ICON_SIZE: Vector2 = Vector2(56, 56)

var _game: Main
var _screens: ScreenManager
var _source: Control
var _item: int = -1
var _start: Vector2
var _active: bool = false
var _target: int = -1
var _ghost: TextureRect = TextureRect.new()
var _card: PanelContainer = PanelContainer.new()
var _name: Label = ItemFormat.text_label("")
var _detail: Label = ItemFormat.text_label("")


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_ghost.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_ghost.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_ghost.size = ICON_SIZE
	_ghost.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_ghost)
	_card.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_card.custom_minimum_size.x = 360
	var column: VBoxContainer = VBoxContainer.new()
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_child(_name)
	column.add_child(_detail)
	_detail.add_theme_color_override("font_color", UiStyle.ACCENT)
	# Wrapped texts need a width, else the card grows tall.
	for label: Label in [_name, _detail]:
		label.custom_minimum_size.x = 340
	_card.add_child(column)
	add_child(_card)
	_ghost.hide()
	_card.hide()


func setup(game: Main, screens: ScreenManager) -> void:
	_game = game
	_screens = screens


## A finger or the mouse is down on the icon of `item` of the screen `source`, at `at` (screen).
func press(item: int, source: Control, at: Vector2) -> void:
	_item = item
	_source = source
	_start = at
	_active = false


## The pointer moved to `at`.
func move(at: Vector2) -> void:
	if _item < 0:
		return
	if not _active:
		if at.distance_to(_start) <= THRESHOLD:
			return
		_begin()
	_ghost.position = at - ICON_SIZE / 2.0
	_aim(at)


## The pointer is released at `at`: the resident under it takes the item.
func release(at: Vector2) -> void:
	var item: int = _item
	if _active:
		_aim(at)
	var resident: int = _target
	_end()
	if item >= 0 and resident >= 0:
		var command: Dictionary = {"type": "equip_item", "resident": resident, "item": item}
		if _game.send_command(command):
			var view: ResidentView = _game.residents().resident_view(resident)
			if view != null:
				view.react()


## `true` while an item is carried.
func is_dragging() -> bool:
	return _active


## Resident that a release would equip, or `-1` (for the tests).
func target() -> int:
	return _target


## Height of the card of the gain (for the tests).
func card_height() -> float:
	return _card.size.y


## Text of the card of the gain, `""` when hidden (for the tests).
func preview_text() -> String:
	return "%s\n%s" % [_name.text, _detail.text] if _card.visible else ""


func _input(event: InputEvent) -> void:
	if _item < 0:
		return
	if event is InputEventMouseMotion:
		var motion: InputEventMouseMotion = event
		move(motion.position)
	elif event is InputEventMouseButton:
		var button: InputEventMouseButton = event
		if button.button_index != MOUSE_BUTTON_LEFT or button.pressed:
			return
		release(button.position)
	elif event.is_action_pressed("ui_cancel"):
		_end()
	else:
		return
	get_viewport().set_input_as_handled()


func _begin() -> void:
	_active = true
	var entry: Dictionary = _game.store.items.get(_item, {})
	var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
	_ghost.texture = _game.content.icon(def)
	_ghost.show()
	_screens.see_through(_source, true)


func _end() -> void:
	_set_target(-1)
	if _active:
		_screens.see_through(_source, false)
	_active = false
	_item = -1
	_ghost.hide()
	_card.hide()


## Finds the resident under `at` and fills the card.
func _aim(at: Vector2) -> void:
	_set_target(_resident_at(at))
	var entry: Dictionary = _game.store.items.get(_item, {})
	var def: Dictionary = _game.content.equipment.item(str(entry.get("def", "")))
	_name.text = _game.content.display_name(def)
	_detail.text = tr("ui.drag.hint")
	if _target >= 0:
		var name: String = ItemFormat.resident_name(_game.store, _target)
		_name.text = "%s → %s" % [_name.text, name]
		_detail.text = _gain(_target, def)
	_card.show()
	_card.reset_size()
	var screen: Vector2 = get_viewport_rect().size
	var top: bool = at.y > screen.y / 2.0
	var y: float = CARD_MARGIN if top else screen.y - _card.size.y - CARD_MARGIN
	_card.position = Vector2((screen.x - _card.size.x) / 2.0, y)


## What `resident` gains with the item `def`: its aptitudes, or the damage of its weapon.
func _gain(resident: int, def: Dictionary) -> String:
	var entry: Dictionary = _game.store.residents.get(resident, {})
	if def.get("kind", "") == "weapon":
		var held: String = tr("ui.equip.empty_weapon")
		if entry.get("weapon") != null:
			var worn: int = entry.get("weapon")
			var old: Dictionary = _game.store.items.get(worn, {})
			held = ItemFormat.effect(
				_game.content, _game.content.equipment.item(str(old.get("def", "")))
			)
		return "%s → %s" % [held, ItemFormat.effect(_game.content, def)]
	var after: Variant = _game.ask("equip_preview", {"resident": resident, "item": _item})
	var text: String = ""
	if after is Dictionary:
		var values: Dictionary = after
		var before: Dictionary = entry.get("aptitudes", {})
		text = ItemFormat.comparison(_game.content, before, values)
	return tr("ui.drag.no_change") if text.is_empty() else text


## The resident of the sheet below the inventory, else of the shelter, under `at`; `-1` for none
## and for a child.
func _resident_at(at: Vector2) -> int:
	var sheet: ResidentSheet = _screens.find(ResidentSheet)
	var id: int = -1
	if sheet != null:
		if sheet.panel_rect().has_point(at):
			id = sheet.resident_id
	elif _screens.count() == 1:
		var camera: ShelterCamera = _game.camera()
		var point: Vector2 = _game.shelter().to_local(camera.screen_to_world(at))
		id = _game.residents().resident_near(point, CATCH_RADIUS / camera.zoom.x)
	var resident: Dictionary = _game.store.residents.get(id, {})
	return -1 if resident.get("stage", "") == "child" or resident.is_empty() else id


func _set_target(resident: int) -> void:
	if resident == _target:
		return
	_mark(_target, false)
	_target = resident
	_mark(_target, true)


func _mark(resident: int, targeted: bool) -> void:
	var view: ResidentView = _game.residents().resident_view(resident)
	if view != null:
		view.targeted = targeted
		view.queue_redraw()
