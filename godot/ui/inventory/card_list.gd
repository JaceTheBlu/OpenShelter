class_name CardList
extends VBoxContainer
## A list of cards identified by a key (docs/ROADMAP.md T1.50). A card is built again only when
## its signature changes, and at most `PAGE` cards are built at first: `grow` builds the next
## ones when the player reaches the end of the list, so a long list costs no more than a short
## one to open (docs/PERFORMANCE.md § 6). No more than `BATCH` cards are built in one frame, and
## past the first one only while `FRAME_USEC` is not spent: the others follow in the next frames,
## so no frame is long. The frame that opens a screen builds no card at all (`hold`): it already
## pays for the panel, the queries and the layout (R.07).

## Cards built at once, and added by each `grow`.
const PAGE: int = 50
## Cards built in one frame (more than a screen shows).
const BATCH: int = 6
## Time given to the cards of one frame, in microseconds (a frame is 16 ms).
const FRAME_USEC: int = 4000

var _keys: Array = []
## Per key, the card shown and the signature it was built with.
var _cards: Dictionary = {}
var _signatures: Dictionary = {}
var _sign: Callable
var _build: Callable
var _limit: int = PAGE
var _built: int = 0
## Cards left to build in this frame.
var _budget: int = BATCH
## Time spent building cards in this frame, in microseconds.
var _spent: int = 0
## Process frame that the budget was given for.
var _frame: int = -1
## Cards wait for a next frame. The other users of the list add their own children: nothing is
## touched unless `show_cards` left some cards to build.
var _pending: bool = false


# Godot turns processing on when the node enters the tree.
func _ready() -> void:
	set_process(_pending)


func _process(_delta: float) -> void:
	if _pending:
		_sync()


## Shows one card per key of `keys`, in order. `signature(key) -> String` tells what the card
## shows; `build(key) -> Control` makes it.
func show_cards(keys: Array, signature: Callable, build: Callable) -> void:
	_keys = keys
	_sign = signature
	_build = build
	_sync()


## Removes every card and every other child, and goes back to the first page.
func reset() -> void:
	_keys = []
	_limit = PAGE
	_cards.clear()
	_signatures.clear()
	set_process(false)
	_pending = false
	ItemFormat.clear(self)


## Builds the next page of cards; `false` if every card is already there.
func grow() -> bool:
	if _limit >= _keys.size():
		return false
	_limit += PAGE
	_sync()
	return true


## Builds no card until the next frame.
func hold() -> void:
	_frame = Engine.get_process_frames()
	_budget = 0
	_spent = 0


## Builds every card of the page at once (for the tests).
func flush() -> void:
	while _pending:
		_frame = -1
		_sync()


## Card of `key`, or `null` (for the tests).
func card_of(key: Variant) -> Control:
	return _cards.get(key)


## Keys of the cards shown, in order (for the tests).
func shown_keys() -> Array:
	return _keys.slice(0, _limit)


## Number of cards ever built (for the tests: an unchanged card is not built again).
func built_count() -> int:
	return _built


func _sync() -> void:
	# The budget comes back with the next frame.
	var frame: int = Engine.get_process_frames()
	if frame != _frame:
		_frame = frame
		_budget = BATCH
		_spent = 0
	var wanted: Array = shown_keys()
	var kept: Dictionary = {}
	for key: Variant in wanted:
		kept[key] = true
	for key: Variant in _cards.keys():
		if not kept.has(key):
			_drop(key)
	# The other children (a message when the list is empty) go.
	for child: Node in get_children():
		if not child.has_meta("card"):
			remove_child(child)
			child.queue_free()
	var index: int = 0
	var pending: bool = false
	for key: Variant in wanted:
		var signature: String = _sign.call(key)
		if _signatures.get(key) != signature:
			if _budget > 0 and (_budget == BATCH or _spent < FRAME_USEC):
				_budget -= 1
				var start: int = Time.get_ticks_usec()
				_make(key, signature)
				_spent += Time.get_ticks_usec() - start
			else:
				# Built in a next frame; a changed card stays as it was until then.
				pending = true
		var shown: Control = _cards.get(key)
		if shown != null:
			if shown.get_index() != index:
				move_child(shown, index)
			index += 1
	_pending = pending
	set_process(pending)


func _make(key: Variant, signature: String) -> void:
	_drop(key)
	var card: Control = _build.call(key)
	card.set_meta("card", true)
	_cards[key] = card
	_signatures[key] = signature
	_built += 1
	add_child(card)


func _drop(key: Variant) -> void:
	var card: Control = _cards.get(key)
	if card == null:
		return
	_cards.erase(key)
	_signatures.erase(key)
	remove_child(card)
	card.queue_free()
