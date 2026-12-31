extends Node
## Signal bus of the display (autoload `GameEvents`, docs/ARCHITECTURE.md § 7).
##
## Only `main.gd` emits these signals; the views listen to them instead of calling the bridge.

## The packs could not be loaded; `errors` holds `{"file", "field", "message"}` dictionaries.
signal packs_load_failed(errors: Array)
## The packs are loaded and a new game is running.
signal game_started
## Full snapshot of the game just started or loaded (docs/ARCHITECTURE.md § 6).
signal snapshot_received(snapshot: Dictionary)
## What changed in the game since the last snapshot, once per frame (same format).
signal changes_received(changes: Dictionary)
## The simulation produced `event` (`{"type": "…", …}`, docs/ARCHITECTURE.md § 3.5).
signal sim_event_received(event: Dictionary)
## The player's command was refused by the core; `code` is its error code (`error.<code>`).
signal command_failed(code: String)
## The player selected room `room_id` (to open its panel).
signal room_selected(room_id: int)
