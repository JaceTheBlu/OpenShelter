extends GutTest
## Numbers written for the player (docs/ROADMAP.md R.03): decimal comma and grouped thousands in
## French, decimal point and commas in English.

const NBSP: String = "\u00a0"

var _locale: String


func before_all() -> void:
	_locale = TranslationServer.get_locale()


func after_all() -> void:
	TranslationServer.set_locale(_locale)


func test_french_groups_thousands_with_a_no_break_space() -> void:
	TranslationServer.set_locale("fr")
	assert_eq(NumberFormat.integer(0), "0")
	assert_eq(NumberFormat.integer(999), "999")
	assert_eq(NumberFormat.integer(1000), "1" + NBSP + "000")
	assert_eq(NumberFormat.integer(1234567), "1" + NBSP + "234" + NBSP + "567")
	assert_eq(NumberFormat.integer(-25000), "-25" + NBSP + "000")


func test_french_writes_a_decimal_comma() -> void:
	TranslationServer.set_locale("fr_FR")
	assert_eq(NumberFormat.decimal(8.8, 1), "8,8")
	assert_eq(NumberFormat.decimal(1.5, 2), "1,50")
	assert_eq(NumberFormat.decimal(12.4, 0), "12")
	assert_eq(NumberFormat.decimal(1234.5, 1), "1" + NBSP + "234,5")
	assert_eq(NumberFormat.decimal(-0.25, 1), "-0,2")
	assert_eq(NumberFormat.decimal(-0.01, 1), "0,0")


func test_english_writes_a_point_and_commas() -> void:
	TranslationServer.set_locale("en")
	assert_eq(NumberFormat.integer(1234567), "1,234,567")
	assert_eq(NumberFormat.decimal(8.8, 1), "8.8")
	assert_eq(NumberFormat.decimal(1234.5, 1), "1,234.5")


func test_the_bonus_of_an_animal_follows_the_language() -> void:
	var def: Dictionary = {"pet": {"bonus": "damage", "min": 500, "max": 880}}
	TranslationServer.set_locale("fr")
	assert_eq(PetFormat.effect(def, 880), "Dégâts infligés +8,8" + NBSP + "%")
	TranslationServer.set_locale("en")
	assert_eq(PetFormat.effect(def, 880), "Damage dealt +8.8%")
