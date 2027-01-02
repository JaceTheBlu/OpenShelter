class_name NotificationFeed
extends VBoxContainer
## Short messages at the bottom right of the screen, drawn above the screens (R.63): beside the
## open panel or dialog, never over one of its buttons. Refused commands (`error.<code>`, never the
## raw code) and the notable events of the game (incident, death, unlocking, full storage…,
## T1.25). Each message fades out after `DURATION` seconds; at most `MAX_SHOWN` are kept, and a
## message already shown is not repeated.

const DURATION: float = 4.0
const FADE: float = 0.6
const MAX_SHOWN: int = 5
## Duration of the slide of a message, in seconds, and the distance it comes from.
const SLIDE_TIME: float = 0.2
const SLIDE: float = 56.0
## Room between the bubble of the tutorial and the first message, and between a message and what
## the build mode shows.
const BUBBLE_GAP: float = 8.0
## Width of a message, and the narrowest free margin beside a screen that still holds one.
const WIDTH: float = 344.0
const MIN_WIDTH: float = 240.0
## Gap kept with the panel of a screen and with the edges of the display.
const GAP: float = 8.0
## Widest banner above a screen that leaves no margin.
const BANNER_WIDTH: float = 600.0
## Events shown, and whether each one is an alert.
const SHOWN_EVENTS: Dictionary = {
	"incident_started": true,
	"incident_spread": true,
	"raiders_moved": true,
	"incident_resolved": false,
	"door_destroyed": true,
	"resident_died": true,
	"room_unlocked": false,
	"storage_full": false,
	"room_disabled": true,
	"resident_arrived": false,
	"resident_leveled_up": false,
	"aptitude_trained": false,
	"couple_formed": false,
	"pregnancy_started": false,
	"resident_grew_up": false,
	"resident_revived": false,
	"item_received": false,
	"item_scrapped": true,
	"item_sold": false,
	"craft_ready": false,
	"plan_learned": false,
	"plan_duplicated": false,
	"exploration_started": false,
	"explorer_recalled": false,
	"explorer_returned": false,
	"explorer_fell": true,
	"quest_started": false,
	"quest_room_reached": false,
	"quest_completed": false,
	"quest_abandoned": false,
	"quest_failed": true,
	"crate_received": false,
	"robot_placed": false,
	"robot_sent": false,
	"robot_recalled": false,
	"robot_returned": false,
	"robot_repaired": false,
	"robot_broken": true,
	"objective_completed": false,
	"objective_claimed": false,
	"achievement_unlocked": false,
	"visitor_appeared": false,
	"visitor_caught": false,
	"visitor_left": false,
	"season_started": false,
	"season_ended": false,
}

## Last message shown (for the tests).
var last_text: String = ""

var _game: Main
## Per message shown, its panel.
var _shown: Dictionary = {}
## Arrivals waiting for the snapshot that holds the new residents.
var _arrivals: Array[Dictionary] = []
## Top and bottom of the feed outside the build mode.
var _rest_top: float
var _rest_bottom: float
var _rest_left: float
var _rest_right: float
## Only the last message, at the top of a screen that fills the width.
var _banner: bool = false
## Per message, its position before the feed sorts its messages again.
var _before: Dictionary = {}


func _ready() -> void:
	alignment = BoxContainer.ALIGNMENT_END
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_rest_top = offset_top
	_rest_bottom = offset_bottom
	_rest_left = offset_left
	_rest_right = offset_right
	pre_sort_children.connect(_remember)
	sort_children.connect(_glide)
	GameEvents.command_failed.connect(_on_command_failed)
	GameEvents.sim_event_received.connect(_on_sim_event)
	GameEvents.changes_received.connect(_on_changes_received)


## Binds the feed to `game`, to name the rooms, residents and resources of the events.
func setup(game: Main) -> void:
	_game = game


## Shows `text` (already translated); `alert` shows it in the colour of alerts.
func push(text: String, alert: bool = false) -> void:
	if _shown.has(text):
		return
	last_text = text
	var panel: PanelContainer = UiStyle.panel()
	panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var label: Label = UiStyle.label(text)
	label.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size.x = _text_width()
	if alert:
		label.add_theme_color_override("font_color", UiStyle.ALERT)
	panel.add_child(label)
	if alert:
		panel.set_meta(&"alert", true)
	add_child(panel)
	_shown[text] = panel
	panel.tree_exiting.connect(_forget.bind(text))
	while get_child_count() > MAX_SHOWN:
		var oldest: Node = get_child(0)
		remove_child(oldest)
		oldest.queue_free()
	# The messages stay below the buttons at the top right, whatever the text size (R.08).
	if _game != null:
		_dock()
	_keep_room.call_deferred()
	var tween: Tween = panel.create_tween()
	if not Motion.calm():
		panel.modulate.a = 0.0
		# A new message appears once the ones above have made room for it.
		if get_child_count() > 1:
			tween.tween_interval(SLIDE_TIME / 2.0)
		tween.tween_property(panel, "modulate:a", 1.0, SLIDE_TIME)
	tween.tween_interval(DURATION)
	tween.tween_property(panel, "modulate:a", 0.0, FADE)
	tween.tween_callback(panel.queue_free)


func _remember() -> void:
	_before.clear()
	for child: Control in get_children():
		if child.has_meta(&"placed"):
			_before[child] = child.position


## The messages just placed by the feed slide there: a new one from the right, the others from
## where they were.
func _glide() -> void:
	for child: Control in get_children():
		var to: Vector2 = child.position
		var from: Vector2 = _before.get(child, to + Vector2(SLIDE, 0))
		child.set_meta(&"placed", true)
		if Motion.calm() or from.is_equal_approx(to):
			continue
		var old: Variant = child.get_meta(&"glide") if child.has_meta(&"glide") else null
		if old is Tween:
			var running: Tween = old
			running.kill()
		child.position = from
		var tween: Tween = child.create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(
			Tween.EASE_OUT
		)
		tween.tween_property(child, "position", to, SLIDE_TIME)
		child.set_meta(&"glide", tween)


func _process(_delta: float) -> void:
	if _game == null or get_child_count() == 0:
		return
	var moved: bool = _dock()
	if get_child_count() > 1 and (moved or _game.tutorial.visible):
		_keep_room()


## In the build mode the messages stand above the panel of the carousel, or above the bar of a
## placement, up to the button of the objectives (R.39). With a screen open they stand beside
## its panel, else in a banner between the buttons of its header (R.63). Returns `true` if the
## feed moved.
func _dock() -> bool:
	var view: Vector2 = get_viewport_rect().size
	var left: float = _rest_left
	var right: float = _rest_right
	var top: float = _rest_top
	var bottom: float = _rest_bottom
	var banner: bool = false
	var covered: float = _build_mode_top()
	if covered >= 0.0:
		var objectives: Control = _game.get_node("Hud/ObjectivesButton")
		var ceiling: float = objectives.get_global_rect().end.y + BUBBLE_GAP
		bottom = minf(bottom, covered - BUBBLE_GAP - view.y)
		top = minf(ceiling - view.y, bottom)
	else:
		var screen: Control = _game.screens().top()
		var panel: Control = _panel_of(screen)
		if panel != null:
			var rect: Rect2 = panel.get_global_rect()
			var margin: float = view.x - rect.end.x - 2.0 * GAP
			if screen is RoomPanel:
				right = rect.position.x - GAP - view.x
				left = right - WIDTH
			elif margin >= MIN_WIDTH:
				right = -GAP
				left = right - minf(margin, WIDTH)
				bottom = -GAP
			else:
				banner = true
				var height: float = _banner_height()
				var gap: Vector2 = _header_gap(screen, view.x, GAP + height)
				left = gap.x - view.x
				right = gap.y - view.x
				top = GAP - view.y
				bottom = GAP + height - view.y
	var moved: bool = not (
		is_equal_approx(top, offset_top)
		and is_equal_approx(bottom, offset_bottom)
		and is_equal_approx(left, offset_left)
		and is_equal_approx(right, offset_right)
	)
	if moved or banner != _banner:
		_banner = banner
		alignment = BoxContainer.ALIGNMENT_BEGIN if banner else BoxContainer.ALIGNMENT_END
		grow_vertical = Control.GROW_DIRECTION_END if banner else Control.GROW_DIRECTION_BEGIN
		offset_left = left
		offset_right = right
		offset_top = top
		offset_bottom = bottom
		for message: Node in get_children():
			var label: Label = message.get_child(0)
			label.custom_minimum_size.x = _text_width()
			label.reset_size()
		moved = true
	_show_messages()
	return moved


## Height of a banner of one line. Not the height the message has now: a narrow banner wraps,
## which would keep it narrow.
func _banner_height() -> float:
	var label: Label = get_child(_banner_index()).get_child(0)
	return label.get_line_height() + 2.0 * UiStyle.MARGIN


## Index of the last alert, else of the last message.
func _banner_index() -> int:
	var found: int = get_child_count() - 1
	for index: int in get_child_count():
		if get_child(index).has_meta(&"alert"):
			found = index
	return found


## Every message, or in a banner the last alert (else the last message).
func _show_messages() -> void:
	var shown: int = _banner_index()
	for index: int in get_child_count():
		var message: Control = get_child(index)
		message.visible = not _banner or index == shown


func _text_width() -> float:
	return clampf(offset_right - offset_left, MIN_WIDTH, BANNER_WIDTH) - 2.0 * UiStyle.MARGIN


## The panel of `screen`: itself when it is docked, else its first panel; `null` without one.
static func _panel_of(screen: Control) -> Control:
	if screen == null or screen is PanelContainer:
		return screen
	var panels: Array[Node] = screen.find_children("*", "PanelContainer", true, false)
	return null if panels.is_empty() else panels[0] as Control


## The widest stretch of the top of the display, down to `height`, without a button of `screen`
## (from `x` to `y`), at most `BANNER_WIDTH` wide and as centred as the buttons allow.
func _header_gap(screen: Control, width: float, height: float) -> Vector2:
	var taken: Array[Vector2] = [Vector2(width, width)]
	for node: Node in screen.find_children("*", "BaseButton", true, false):
		var button: Control = node
		var rect: Rect2 = button.get_global_rect()
		if button.is_visible_in_tree() and rect.position.y < height + GAP / 2.0:
			taken.append(Vector2(rect.position.x, rect.end.x))
	taken.sort_custom(func(a: Vector2, b: Vector2) -> bool: return a.x < b.x)
	var best: Vector2 = Vector2.ZERO
	var from: float = 0.0
	for span: Vector2 in taken:
		if span.x - from > best.y - best.x:
			best = Vector2(from, span.x)
		from = maxf(from, span.y)
	var wide: float = minf(best.y - best.x - 2.0 * GAP, BANNER_WIDTH)
	var start: float = clampf((width - wide) / 2.0, best.x + GAP, best.y - GAP - wide)
	return Vector2(start, start + wide)


## Top of the panel of the build mode at the bottom of the screen; `-1` outside it.
func _build_mode_top() -> float:
	var screen: BuildScreen = _game.screens().find(BuildScreen)
	if screen != null:
		return screen.panel_top()
	var bar: PlacementBar = _game.screens().find(PlacementBar)
	if bar != null:
		return bar.get_global_rect().position.y
	return -1.0


## Removes the oldest messages while all of them are higher than the room of the feed: its own
## height, or what the bubble of the tutorial leaves below itself (R.32).
func _keep_room() -> void:
	# A banner shows one message and hides the others: none has to go.
	if _banner:
		return
	var room: float = offset_bottom - offset_top
	if _game != null and _game.tutorial.visible:
		var bubble: Rect2 = _game.tutorial.bubble_rect()
		room = minf(room, get_global_rect().end.y - bubble.end.y - BUBBLE_GAP)
	while get_child_count() > 1 and get_combined_minimum_size().y > room:
		var oldest: Node = get_child(0)
		remove_child(oldest)
		oldest.queue_free()


## Number of messages shown.
func shown_count() -> int:
	return get_child_count()


func _on_command_failed(code: String) -> void:
	push(tr("error." + code), true)


## Text of the simulation event `event` (one of `SHOWN_EVENTS`).
func _message(event: Dictionary) -> String:
	var type: String = event.get("type", "")
	var text: String = tr("ui.notify." + type)
	match type:
		"incident_started", "incident_spread", "raiders_moved", "incident_resolved":
			text = text % [_incident(event), _room(event)]
		"room_unlocked":
			var def: String = event.get("def", "")
			text = text % _game.content.display_name(_game.content.room_def(def))
		"storage_full":
			var resource: String = event.get("resource", "")
			text = text % _game.content.display_name(_game.content.resource_def(resource))
		"room_disabled", "craft_ready":
			text = text % _room(event)
		"item_received", "item_scrapped":
			var item: String = event.get("def", "")
			text = text % _game.content.display_name(_game.content.equipment.item(item))
		"item_sold":
			var sold: String = event.get("def", "")
			var money: int = event.get("cells", 0)
			var name: String = _game.content.display_name(_game.content.equipment.item(sold))
			text = text % [name, NumberFormat.integer(floori(money / LootFormat.MILLI))]
		"plan_learned", "plan_duplicated":
			var recipe: String = event.get("recipe", "")
			text = text % _game.content.display_name(_game.content.equipment.result_of(recipe))
		"quest_started", "quest_completed", "quest_abandoned", "quest_failed":
			var quest: String = event.get("quest", "")
			text = text % QuestFormat.quest_name(_game.content, quest)
		"quest_room_reached":
			var team: Dictionary = _game.store.teams.get(event.get("team", -1), {})
			var quest: String = team.get("quest", "")
			text = text % QuestFormat.quest_name(_game.content, quest)
		"objective_claimed":
			text = text % _objective_text(event)
		"achievement_unlocked":
			var id: String = event.get("achievement", "")
			text = text % _achievement_text(id)
		"visitor_appeared":
			text = text % _room(event)
		"visitor_caught":
			var reward: int = event.get("cells", 0)
			text = text % NumberFormat.integer(floori(reward / LootFormat.MILLI))
		"season_started", "season_ended":
			var season: String = event.get("season", "")
			text = text % _game.content.display_name(_game.content.def_of("seasons", season))
		"door_destroyed", "objective_completed", "visitor_left":
			pass
		"crate_received":
			var crate: String = event.get("crate", "")
			var supply: Dictionary = _game.content.def_of("crates", crate)
			text = text % [_game.content.display_name(supply), event.get("count", 1)]
		"robot_returned":
			var cells: int = event.get("cells", 0)
			var robot: int = event.get("robot", -1)
			var units: String = NumberFormat.integer(floori(cells / LootFormat.MILLI))
			text = text % [RobotFormat.name_of(_game, robot), units]
		"robot_placed", "robot_sent", "robot_recalled", "robot_repaired", "robot_broken":
			var robot: int = event.get("robot", -1)
			text = text % RobotFormat.name_of(_game, robot)
		_:
			text = _resident_message(event)
	return text


## Sentence of the claimed objective: the snapshot still holds its slot, with its target.
func _objective_text(event: Dictionary) -> String:
	var id: String = event.get("objective", "")
	var slot: int = event.get("slot", 0)
	var slots: Array = _game.store.header.get("objectives", [])
	var held: Dictionary = slots[slot] if slot < slots.size() else {}
	var target: int = held.get("target", 0)
	return ObjectiveFormat.text(_game.content, id, target)


func _achievement_text(id: String) -> String:
	var answer: Variant = _game.ask("achievements")
	var list: Array = answer if answer is Array else []
	var target: int = 0
	for entry: Dictionary in list:
		if entry.get("id") == id:
			target = entry.get("target", 0)
	return ObjectiveFormat.text(_game.content, id, target)


## Text of an event about one or two residents.
func _resident_message(event: Dictionary) -> String:
	var type: String = event.get("type", "")
	var id: int = event.get("resident", event.get("female", -1))
	var full_name: String = _resident_name(id)
	match type:
		"couple_formed":
			var male: int = event.get("male", -1)
			return tr("ui.notify.couple_formed") % [full_name, _resident_name(male)]
		"resident_leveled_up":
			return tr("ui.notify." + type) % [full_name, event.get("level", 0)]
		"aptitude_trained":
			var aptitude: String = event.get("aptitude", "")
			var def: Dictionary = _game.content.aptitude_def(aptitude)
			var trained: String = _game.content.display_name(def)
			return tr("ui.notify." + type) % [full_name, trained, event.get("value", 0)]
		"resident_arrived":
			var born: bool = event.get("source", "") == "birth"
			return tr("ui.notify.resident_born" if born else "ui.notify." + type) % full_name
	return tr("ui.notify." + type) % full_name


## Name of a resident, alive or fallen.
func _resident_name(id: int) -> String:
	var resident: Dictionary = _game.store.residents.get(id, _game.store.fallen.get(id, {}))
	return "%s %s" % [resident.get("first_name", ""), resident.get("last_name", "")]


func _incident(event: Dictionary) -> String:
	var def: String = event.get("incident", "")
	return _game.content.display_name(_game.content.def_of("incidents", def))


func _room(event: Dictionary) -> String:
	var id: int = event.get("room", -1)
	var room: Dictionary = _game.store.rooms.get(id, {})
	var def: String = room.get("def", "")
	return _game.content.display_name(_game.content.room_def(def))


func _on_sim_event(event: Dictionary) -> void:
	if _game == null:
		return
	var type: String = event.get("type", "")
	if type == "resident_arrived":
		_arrivals.append(event)
	elif type == "item_scrapped" and event.get("reason", "") != "inventory_full":
		return
	elif SHOWN_EVENTS.has(type):
		var alert: bool = SHOWN_EVENTS[type]
		push(_message(event), alert)


func _on_changes_received(_changes: Dictionary) -> void:
	var pending: Array[Dictionary] = _arrivals.duplicate()
	_arrivals.clear()
	for event: Dictionary in pending:
		push(_message(event), false)


func _forget(text: String) -> void:
	_shown.erase(text)
