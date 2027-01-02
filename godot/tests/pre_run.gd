extends "res://addons/gut/hook_script.gd"
## Before the tests: a fixed date outside every season of the packs, so that no test depends on
## the day it runs (docs/ROADMAP.md T5.18).


func run() -> void:
	CalendarClock.fixed_date = {"year": 2027, "month": 7, "day": 15}
	ResidentActions.fixed_hour = 12
