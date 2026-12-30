extends Node
## Signal bus of the display (autoload `GameEvents`, docs/ARCHITECTURE.md § 7).
##
## Only `main.gd` emits these signals; the views listen to them instead of calling the bridge.

## The packs could not be loaded; `errors` holds `{"file", "field", "message"}` dictionaries.
signal packs_load_failed(errors: Array)
## The packs are loaded and a new game is running.
signal game_started
## The simulation produced `event` (`{"type": "…", …}`, docs/ARCHITECTURE.md § 3.5).
signal sim_event_received(event: Dictionary)
