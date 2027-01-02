extends SceneTree
## Takes the pictures of the store page from the real game (docs/ROADMAP.md R.62).
##
## Needs a display (`xvfb-run` on a server), a built bridge and an imported project:
##   godot --path godot --resolution 1280x720 -s "$PWD/tools/store_shots.gd"
## Writes `store/screenshots/<fr|en>/*.png` and `store/feature_graphic_<fr|en>.png`, from the
## reference shelter of the benchmarks (a late game, with incidents and a team in a fight).
## The work is in `store_shots_scenes.gd`, loaded once the autoloads exist.


func _initialize() -> void:
	await process_frame
	var own: Script = get_script()
	var path: String = own.resource_path.get_base_dir()
	var script: GDScript = load(path.path_join("store_shots_scenes.gd"))
	if not script.can_instantiate():
		quit(1)
		return
	var scenes: Node = script.new()
	root.add_child(scenes)
