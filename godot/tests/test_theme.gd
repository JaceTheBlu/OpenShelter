extends GutTest
## Theme of the interface (T1.41): applied to every control, touch targets, readable icons.

const MAIN_SCENE: PackedScene = preload("res://main.tscn")
const BASE_PACKS: String = "res://../packs"


func test_theme_styles_the_widgets_with_touch_targets() -> void:
	var main: Main = _new_main()
	var button: Button = main.hud_buttons().get_child(0)
	var style: StyleBoxFlat = button.get_theme_stylebox("normal")
	assert_eq(style.corner_radius_top_left, UiTheme.RADIUS)
	assert_gt(style.shadow_size, 0)
	for child: Node in main.hud_buttons().get_children():
		var size: Vector2 = (child as Button).get_combined_minimum_size()
		assert_gte(size.x, 44.0)
		assert_gte(size.y, 44.0)


func test_theme_reaches_controls_of_screens_and_follows_the_text_scale() -> void:
	var main: Main = _new_main()
	main.open_pause_menu()
	var title: Label = UiStyle.label("x", UiStyle.TITLE)
	main.screens().top().add_child(title)
	assert_eq(title.get_theme_font_size("font_size"), UiTheme.TITLE_SIZE)
	UiTheme.apply(get_tree(), 1.5)
	assert_eq(title.get_theme_font_size("font_size"), roundi(UiTheme.TITLE_SIZE * 1.5))
	UiTheme.apply(get_tree())
	assert_eq(title.get_theme_font_size("font_size"), UiTheme.TITLE_SIZE)


func test_resource_icons_are_transparent_drawings() -> void:
	var main: Main = _new_main()
	for resource: Dictionary in main.content.resource_defs():
		var image: Image = main.content.icon(resource).get_image()
		var id: String = resource.get("id", "")
		assert_eq(image.get_pixel(0, 0).a, 0.0, id)
		assert_false(image.is_invisible())


func _new_main() -> Main:
	var main: Main = MAIN_SCENE.instantiate()
	main.packs_path = BASE_PACKS
	main.save_path = ""
	main.game_seed = 42
	add_child_autofree(main)
	main.set_process(false)
	return main
