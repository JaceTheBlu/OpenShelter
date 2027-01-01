extends GutTest
## Long lists of cards (T1.50): pages, and cards built only when they change.

var _list: CardList
var _signatures: Dictionary = {}


func before_each() -> void:
	_signatures = {}
	_list = CardList.new()
	add_child_autofree(_list)


func test_only_a_page_of_cards_is_built_until_the_list_grows() -> void:
	var keys: Array = range(130)
	_show(keys)
	assert_eq(_list.built_count(), CardList.BATCH)
	_list.flush()
	assert_eq(_list.built_count(), CardList.PAGE)
	assert_eq(_list.get_child_count(), CardList.PAGE)
	assert_true(_list.grow())
	_list.flush()
	assert_true(_list.grow())
	_list.flush()
	assert_eq(_list.get_child_count(), 130)
	assert_false(_list.grow())
	assert_eq(_list.built_count(), 130)


func test_only_changed_cards_are_built_again() -> void:
	_show([1, 2, 3])
	var second: Control = _list.card_of(2)
	_signatures[3] = "changed"
	_show([3, 2])
	assert_eq(_list.card_of(2), second)
	assert_null(_list.card_of(1))
	assert_eq(_list.built_count(), 4)
	assert_eq(_list.get_child(1), second)


func test_the_children_of_another_screen_are_left_alone() -> void:
	_list.add_child(Label.new())
	await wait_process_frames(3)
	assert_eq(_list.get_child_count(), 1)
	_list.flush()
	assert_eq(_list.get_child_count(), 1)


func test_slow_cards_are_spread_over_more_frames() -> void:
	_list.show_cards(range(10), _signature, _slow_card)
	assert_eq(_list.built_count(), 1, "one card at least")
	_list.flush()
	assert_eq(_list.built_count(), 10)


func _slow_card(key: int) -> Control:
	OS.delay_usec(CardList.FRAME_USEC)
	return _card(key)


func _show(keys: Array) -> void:
	_list.show_cards(keys, _signature, _card)


func _signature(key: int) -> String:
	return _signatures.get(key, str(key))


func _card(key: int) -> Control:
	var label: Label = Label.new()
	label.text = str(key)
	return label
