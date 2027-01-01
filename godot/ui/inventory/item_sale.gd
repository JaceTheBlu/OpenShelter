class_name ItemSale
extends RefCounted
## Selling stored items (docs/ROADMAP.md R.17): one `sell_item` command per item. A sale of
## several items, or of an item whose rarity is above the most common one, is confirmed first.


## Money got for selling `items`, in whole units (the definitions give the value of each).
static func total(game: Main, items: Array[int]) -> int:
	var sum: float = 0.0
	for item: int in items:
		var value: float = _def_of(game, item).get("sell_value", 0.0)
		sum += value
	return floori(sum)


## `true` if the item `item` has a sale value.
static func is_sellable(game: Main, item: int) -> bool:
	var value: float = _def_of(game, item).get("sell_value", 0.0)
	return value > 0.0


## Sells `items` (all of the same type), after a confirmation when needed: returns the dialog,
## or `null` when sold at once.
static func sell(game: Main, screens: ScreenManager, items: Array[int]) -> ConfirmDialog:
	if items.is_empty():
		return null
	var def: Dictionary = _def_of(game, items[0])
	var rarity: Dictionary = game.content.rarity_def(str(def.get("rarity", "")))
	var rank: int = rarity.get("rank", 0)
	if items.size() == 1 and rank == 0:
		_send(game, items)
		return null
	var name: String = game.content.display_name(def)
	if items.size() > 1:
		name = "%s ×%d" % [name, items.size()]
	var money: String = NumberFormat.integer(total(game, items))
	var question: String = TranslationServer.translate("ui.inventory.sell_confirm") % [name, money]
	var dialog: ConfirmDialog = ConfirmDialog.new()
	dialog.confirmed.connect(_send.bind(game, items))
	dialog.ask(screens, question)
	return dialog


static func _send(game: Main, items: Array[int]) -> void:
	for item: int in items:
		game.send_command({"type": "sell_item", "item": item})


static func _def_of(game: Main, item: int) -> Dictionary:
	var entry: Dictionary = game.store.items.get(item, {})
	return game.content.equipment.item(str(entry.get("def", "")))
