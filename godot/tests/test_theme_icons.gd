extends GutTest
## Icons of the theme recipes in the workshop and the plans (T1.52).

const MAIN_SCENE: PackedScene = preload("res://main.tscn")

var _main: Main


func before_each() -> void:
	_main = MAIN_SCENE.instantiate()
	_main.save_path = ""
	add_child_autofree(_main)
	_main.set_process(false)


func test_every_theme_of_the_base_pack_has_its_own_icon() -> void:
	var themes: Array = _main.content.equipment.themes()
	assert_false(themes.is_empty())
	var icons: Array = []
	for theme: Dictionary in themes:
		var icon: Texture2D = _main.content.icon(theme)
		assert_not_null(icon, str(theme.get("id")))
		assert_true(icon is CompressedTexture2D, "drawn icon of %s" % theme.get("id"))
		assert_false(icons.has(icon))
		icons.append(icon)


func test_a_theme_without_drawing_shows_a_part_of_its_room() -> void:
	var first: Dictionary = _main.content.equipment.themes()[0]
	var theme: Dictionary = first.duplicate()
	var rooms: Dictionary = theme.get("rooms")
	var id: String = theme.get("id")
	theme["id"] = "test:unknown"
	assert_null(_main.content.icon({"id": "test:none", "rooms": {}}))
	# An unknown theme has no sprite either: the sprite of the room is used.
	assert_true(_main.content.icon(theme) is AtlasTexture, "%s %s" % [id, rooms.keys()])


func test_the_plans_show_the_icons_of_the_themes() -> void:
	var screen: PlansScreen = PlansScreen.new()
	screen.show_plans(_main, _main.screens())
	screen.card_list().flush()
	var rects: Array = screen.card_list().find_children("*", "TextureRect", true, false)
	assert_gt(rects.size(), 3)
	for rect: TextureRect in rects:
		assert_not_null(rect.texture)
