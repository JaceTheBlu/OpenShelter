class_name ResidentPose
extends RefCounted
## The position of the limbs of a resident at one instant (docs/ROADMAP.md R.46), in the frame of
## a resident who faces right, feet on `y = 0`. A view keeps one and fills it again at each
## redraw; `ResidentPainter` draws it. Display only.

enum Eyes { OPEN, CLOSED, WIDE }
enum Mouth { MOOD, OPEN, TALK }

const HIP: float = -15.0
const SHOULDER: float = -29.0
const HEAD: float = -37.5
const ARM: float = 6.0
const LEG: float = 6.65

## Seen from the front (facing the player) instead of three quarters.
var front: bool = false
## Vertical offset of the hips and everything above them (positive: lower).
var drop: float = 0.0
## Horizontal offset of the shoulders, forward when positive.
var lean: float = 0.0
## Offset of the head from its place above the shoulders.
var head: Vector2 = Vector2.ZERO
## Feet (ankles) and hands; `far` is drawn behind the body, `near` in front of it.
var foot_far: Vector2 = Vector2(-2, 0)
var foot_near: Vector2 = Vector2(2, 0)
var hand_far: Vector2 = Vector2(-4, -16)
var hand_near: Vector2 = Vector2(4, -16)
var eyes: Eyes = Eyes.OPEN
var mouth: Mouth = Mouth.MOOD


## Standing still, seen from `from_front`.
func reset(from_front: bool) -> void:
	front = from_front
	drop = 0.0
	lean = 0.0
	head = Vector2.ZERO
	eyes = Eyes.OPEN
	mouth = Mouth.MOOD
	if front:
		foot_far = Vector2(-4, 0)
		foot_near = Vector2(4, 0)
		hand_far = Vector2(-9.5, -16)
		hand_near = Vector2(9.5, -16)
	else:
		foot_far = Vector2(-2.5, 0)
		foot_near = Vector2(2.5, 0)
		hand_far = Vector2(-5, -16)
		hand_near = Vector2(3.5, -16)
