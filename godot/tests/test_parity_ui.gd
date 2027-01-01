extends GutTest
## Parity additions (R.18 to R.21) on the display side.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")


func test_a_room_of_two_resources_shows_two_gauges_and_two_badges() -> void:
	var main: Main = MAIN_SCENE.instantiate()
	main.save_path = ""
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)
	var content: Content = main.content
	var gauges: CollectGauges = CollectGauges.new()
	add_child_autofree(gauges)
	var preview: Dictionary = {
		"resource": "base:food",
		"amount": 6.0,
		"extra": [{"resource": "base:water", "amount": 6.0}],
	}
	gauges.show_preview(content, preview)
	gauges.set_ratio(0.5)
	assert_true(gauges.visible)
	assert_eq(gauges.count(), 2)
	gauges.show_preview(content, {"resource": "base:food", "amount": 6.0, "extra": []})
	assert_false(gauges.visible)
	var view: RoomView = RoomView.new()
	add_child_autofree(view)
	var room: Dictionary = {"id": 9, "def": "base:hydroponics", "state": "ready", "width": 3}
	view.show_room(room, content, Vector2(64, 128))
	assert_true(view.is_ready_shown())
	assert_eq(view.ready_badges(), 2)


func test_a_card_of_the_build_menu_cuts_no_word_at_the_largest_text_size() -> void:
	var card: BuildCard = BuildCard.new("base:hydroponics", null)
	add_child_autofree(card)
	var name: String = "Extraordinarilylongroomnameword"
	card.show_entry(name, "480 cells", false)
	await wait_process_frames(2)
	var label: Label = card.find_children("*", "Label", true, false)[0]
	assert_eq(label.get_line_count(), 1)
	assert_gt(card.size.x, BuildCard.WIDTH)
