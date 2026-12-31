class_name PlansScreen
extends ListScreen
## The recipes that need a plan (docs/ROADMAP.md T3.12): which plans the shelter knows.

var _count: Label = ItemFormat.text_label("")


func _init() -> void:
	super()
	_title.text = "ui.plans.title"
	_title.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_ALWAYS
	_top.add_child(_count)


## Opens the plans of `game` in `screens`.
func show_plans(game: Main, screens: ScreenManager) -> void:
	_open(game, screens)


func _refresh() -> void:
	var content: Content = _game.content
	var known: Array = _game.store.header.get("known_plans", [])
	ItemFormat.clear(_list)
	var total: int = 0
	var learned: int = 0
	for recipe: Dictionary in content.equipment.recipes():
		if not recipe.get("requires_plan", false):
			continue
		var id: String = recipe.get("id", "")
		var has: bool = known.has(id)
		total += 1
		learned += 1 if has else 0
		var result: Dictionary = content.equipment.result_of(id)
		var state: Label = ItemFormat.text_label(
			tr("ui.plans.known" if has else "ui.plans.missing")
		)
		state.add_theme_color_override("font_color", UiStyle.GOOD if has else UiStyle.TEXT_MUTED)
		var lines: Array = [ItemFormat.name_label(content, result), state]
		var icon: TextureRect = ItemFormat.icon_rect(content, result)
		_list.add_child(ItemFormat.card(icon, lines, []))
	_count.text = tr("ui.plans.count") % [learned, total]
	if total == 0:
		_list.add_child(ItemFormat.text_label(tr("ui.plans.none"), UiStyle.MUTED))


func _concerns(changes: Dictionary) -> bool:
	return changes.get("known_plans", []) != _game.store.header.get("known_plans", [])
