class_name Motion
extends RefCounted
## Shared settings of the animations and effects (docs/ROADMAP.md T1.42, T1.43). `reduced` (energy
## saving, T1.46) keeps the feedback but drops the ornamental movement.

## Duration of the transition of a screen, in seconds.
const SCREEN: float = 0.18
## Duration of the count-up of a number, in seconds.
const COUNT: float = 0.6

static var reduced: bool = false
## The player asked for fewer effects: no camera shake, no flicker, fewer particles (R.49).
static var effects_reduced: bool = false


## `true` if the effects are to be calm (reduced animations or reduced effects).
static func calm() -> bool:
	return reduced or effects_reduced
