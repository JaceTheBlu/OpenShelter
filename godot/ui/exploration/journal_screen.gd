class_name JournalScreen
extends ListScreen
## The journal of an exploration (docs/ROADMAP.md T4.15), the latest entry first: the
## sentences of the packs with their values (`expedition_journal`). It follows the
## exploration while it is open.

var _resident: int = -1
var _entries: Array = []
var _dropped: int = 0
var _older: Label = ItemFormat.text_label("", UiStyle.MUTED)


func _init() -> void:
	super()
	_older.hide()
	_top.add_child(_older)


## Opens the journal of explorer `id` in `screens`.
func show_journal(game: Main, screens: ScreenManager, id: int) -> void:
	_resident = id
	_title.text = (
		TranslationServer.translate("ui.journal.title") % ItemFormat.resident_name(game.store, id)
	)
	_open(game, screens)


func _refresh() -> void:
	var journal: Variant = _game.ask("expedition_journal", {"resident": _resident})
	if not journal is Dictionary:
		_entries = []
		_dropped = 0
	else:
		var read: Dictionary = journal
		_entries = read.get("entries", [])
		_dropped = read.get("dropped", 0)
	_older.visible = _dropped > 0
	_older.text = tr("ui.journal.dropped") % _dropped
	# A key is the place of the entry since the departure: an entry keeps it.
	var keys: Array = range(_dropped + _entries.size() - 1, _dropped - 1, -1)
	_list.show_cards(keys, func(key: int) -> String: return str(key), _card)
	if keys.is_empty():
		_list.add_child(EmptyState.new(tr("ui.empty.journal")))


func _card(key: int) -> Control:
	var entry: Dictionary = _entries[key - _dropped]
	var hours: int = entry.get("hours", 0)
	var round_index: int = entry.get("round", 0)
	var exploration: Variant = _game.content.definitions.get("exploration")
	var round_ms: int = 0
	if exploration is Dictionary:
		var timing: Dictionary = exploration
		round_ms = timing.get("round_ms", 0)
	var minutes: int = round_index * round_ms / 60000 if round_ms > 0 else hours * 60
	var time: Label = ItemFormat.text_label("%d:%02d" % [minutes / 60, minutes % 60], UiStyle.MUTED)
	time.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	time.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	time.autowrap_mode = TextServer.AUTOWRAP_OFF
	time.custom_minimum_size.x = 64
	return ItemFormat.card(time, [ItemFormat.text_label(OutsideFormat.journal_text(entry))], [])


func _concerns(changes: Dictionary) -> bool:
	for entry: Dictionary in changes.get("expeditions", []):
		if entry.get("resident", -1) == _resident:
			return true
	var removed: Array = changes.get("removed_expeditions", [])
	return removed.has(_resident)
