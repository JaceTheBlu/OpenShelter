class_name ResidentActions
extends RefCounted
## What a resident is seen doing (docs/ROADMAP.md R.47): the names of its animations, their
## frames and poses, and the one that goes with a type of room, read from its definition and the
## rules of the packs, never from its identifier. Display only.

enum Act {
	STAND,
	LOOK,
	STRETCH,
	YAWN,
	CHAT,
	WALK,
	RIDE,
	HELD,
	LAND,
	SLEEP,
	CRANK,
	VALVE,
	HAMMER,
	STIR,
	SEW,
	PAINT,
	READ,
	BROADCAST,
	MIX,
	SNIP,
	LIFT,
	WATCH,
	THROW,
	CARDS,
	TALK,
	RUN,
	TEND,
	GUARD,
	SWING,
	PUNCH,
	DOUSE,
	CHEER,
	COWER,
}

## Per action, `[frames of a cycle, frames per second]`. The walk advances with the distance.
const FRAMES: Dictionary = {
	Act.STAND: [2, 1.2],
	Act.LOOK: [4, 1.6],
	Act.STRETCH: [8, 5.0],
	Act.YAWN: [8, 4.0],
	Act.CHAT: [6, 5.0],
	Act.WALK: [8, 0.0],
	Act.RIDE: [1, 1.0],
	Act.HELD: [4, 7.0],
	Act.LAND: [1, 1.0],
	Act.SLEEP: [4, 1.5],
	Act.CRANK: [8, 10.0],
	Act.VALVE: [6, 6.0],
	Act.HAMMER: [6, 9.0],
	Act.STIR: [8, 8.0],
	Act.SEW: [4, 6.0],
	Act.PAINT: [6, 5.0],
	Act.READ: [8, 2.0],
	Act.BROADCAST: [6, 5.0],
	Act.MIX: [6, 7.0],
	Act.SNIP: [4, 6.0],
	Act.LIFT: [6, 5.0],
	Act.WATCH: [4, 1.5],
	Act.THROW: [8, 6.0],
	Act.CARDS: [6, 5.0],
	Act.TALK: [6, 5.0],
	Act.RUN: [8, 13.0],
	Act.TEND: [8, 5.0],
	Act.GUARD: [2, 3.0],
	Act.SWING: [6, 10.0],
	Act.PUNCH: [6, 10.0],
	Act.DOUSE: [6, 10.0],
	Act.CHEER: [4, 6.0],
	Act.COWER: [2, 5.0],
}
## Actions done once and held, instead of repeated.
const ONCE: Array[Act] = [Act.STRETCH, Act.YAWN, Act.SWING, Act.PUNCH, Act.DOUSE]


## `true` if the residents of a room of type `def` are busy as long as it has power, without a
## production cycle of its own: training, quest office, salon, radio.
static func is_always_busy(def: Dictionary) -> bool:
	for key: String in ["training", "quest_office", "salon", "recruitment"]:
		if def.get(key) is Dictionary:
			return true
	return false


## What is done in a room of type `def` (`Act.STAND`: nothing of its own). `rooms` are all the
## types and `rules` the rules of the packs. A training room practises the gesture of the
## trade that uses the same aptitude. A room of a pack may name its gesture (`work_gesture`),
## which wins over what is inferred.
static func of_room(def: Dictionary, rooms: Array, rules: Dictionary) -> Act:
	var named: Variant = def.get("work_gesture")
	if named is String:
		var wanted: String = named
		var key: String = wanted.to_upper()
		if Act.has(key):
			return Act[key]
	var act: Act = Act.STAND
	if def.get("category", "") == "housing":
		act = Act.SLEEP
	elif def.get("recruitment") is Dictionary:
		act = Act.BROADCAST
	elif def.get("quest_office") is Dictionary:
		act = Act.READ
	elif def.get("salon") is Dictionary:
		act = Act.SNIP
	elif def.get("crafting") is Dictionary:
		act = _of_craft(def)
	elif def.get("production") is Dictionary:
		act = _of_trade(def, rules)
	elif def.get("training") is Dictionary:
		act = _of_training(str(def.get("aptitude", "")), rooms, rules)
	return act


static func _of_craft(def: Dictionary) -> Act:
	var crafting: Dictionary = def["crafting"]
	var kinds: Array = crafting.get("kinds", [])
	if kinds.has("outfit"):
		return Act.SEW
	return Act.PAINT if kinds.has("theme") else Act.HAMMER


static func _of_trade(def: Dictionary, rules: Dictionary) -> Act:
	var production: Dictionary = def["production"]
	var resource: String = str(production.get("resource", ""))
	if resource == str(rules.get("power_resource", "")):
		return Act.CRANK
	if resource == str(rules.get("water_resource", "")):
		return Act.VALVE
	if resource == str(rules.get("food_resource", "")):
		return Act.STIR
	return Act.MIX


static func _of_training(aptitude: String, rooms: Array, rules: Dictionary) -> Act:
	if aptitude == _rule(rules, "progression", "health_aptitude"):
		return Act.RUN
	if aptitude == _rule(rules, "family", "courtship_aptitude"):
		return Act.TALK
	if aptitude == str(rules.get("fortune_aptitude", "")):
		return Act.CARDS
	# A room may share its aptitude with several trades: the first of this list that has it wins.
	var gestures: Dictionary = {Act.CRANK: Act.LIFT, Act.VALVE: Act.WATCH, Act.STIR: Act.THROW}
	var trades: Dictionary = {}
	for room: Dictionary in rooms:
		if room.get("production") is Dictionary and str(room.get("aptitude", "")) == aptitude:
			trades[_of_trade(room, rules)] = true
	for trade: Act in gestures:
		if trades.has(trade):
			return gestures[trade]
	return Act.READ


static func _rule(rules: Dictionary, group: String, key: String) -> String:
	var values: Variant = rules.get(group)
	if not values is Dictionary:
		return ""
	var named: Dictionary = values
	return str(named.get(key, ""))


static func frame_count(act: Act) -> int:
	return FRAMES[act][0]


## Frame of `act`, `time` seconds after its start.
static func frame_at(act: Act, time: float) -> int:
	var rate: float = FRAMES[act][1]
	var step: int = int(time * rate)
	var count: int = frame_count(act)
	return mini(step, count - 1) if act in ONCE else step % count


## Puts `pose` in frame `frame` of `act`.
static func pose(into: ResidentPose, act: Act, frame: int) -> void:
	var front: bool = (
		act in [Act.LOOK, Act.STRETCH, Act.RIDE, Act.HELD, Act.LAND, Act.LIFT, Act.CHEER]
	)
	into.reset(front)
	var turn: float = float(frame) / frame_count(act)
	if act == Act.WALK or act == Act.RUN:
		_walk(into, turn * TAU, 1.0 if act == Act.WALK else 1.35)
		return
	if act <= Act.SLEEP:
		_idle(into, act, frame)
	else:
		_work(into, act, frame, turn * TAU)


static func _walk(into: ResidentPose, phase: float, effort: float) -> void:
	var swing: float = cos(phase)
	var rise: float = sin(phase)
	into.drop = 0.6 - 2.0 * absf(rise) * effort
	into.lean = 1.2 * effort * effort
	into.foot_near = Vector2(6.0 * effort * swing + 0.5, -4.0 * effort * maxf(-rise, 0.0))
	into.foot_far = Vector2(-6.0 * effort * swing - 0.5, -4.0 * effort * maxf(rise, 0.0))
	var up: float = 5.0 * maxf(effort - 1.0, 0.0)
	into.hand_near = Vector2(1.5 - 6.5 * effort * swing, -17.0 - up + into.drop)
	into.hand_far = Vector2(-0.5 + 6.5 * effort * swing, -17.0 - up + into.drop)


## Doing nothing in particular, and the variations of it.
static func _idle(into: ResidentPose, act: Act, frame: int) -> void:
	match act:
		Act.STAND:
			# Breathing.
			into.head = Vector2(0, 0.8 * frame)
		Act.LOOK:
			var side: float = [-2.6, 0.0, 2.6, 0.0][frame]
			into.head = Vector2(side, 0)
			into.lean = side * 0.25
		Act.STRETCH:
			var height: float = [0.3, 0.6, 1.0, 1.0, 1.0, 0.7, 0.3, 0.0][frame]
			into.hand_near = Vector2(9.5 + height * 1.5, -17.0 - 22.0 * height)
			into.hand_far = Vector2(-into.hand_near.x, into.hand_near.y)
			into.drop = -1.5 * height
			if height >= 1.0:
				into.eyes = ResidentPose.Eyes.CLOSED
				into.mouth = ResidentPose.Mouth.OPEN
				into.head = Vector2(0, -1)
		Act.YAWN:
			if frame >= 1 and frame <= 5:
				into.hand_near = Vector2(8.5, -33.0)
				into.eyes = ResidentPose.Eyes.CLOSED
				into.mouth = ResidentPose.Mouth.OPEN
				into.head = Vector2(-1.0, -1.0 if frame >= 2 and frame <= 4 else 0.0)
		Act.CHAT:
			_talk(into, frame)
		Act.RIDE:
			pass
		Act.HELD:
			var kick: float = [3.0, 0.0, -3.0, 0.0][frame]
			into.hand_far = Vector2(-11, -38)
			into.hand_near = Vector2(11, -38)
			into.foot_far = Vector2(-4 - kick, -1.0 - absf(kick) * 0.4)
			into.foot_near = Vector2(4 - kick, -1.0)
			into.eyes = ResidentPose.Eyes.WIDE
			into.mouth = ResidentPose.Mouth.OPEN
		Act.LAND:
			into.drop = 4.5
			into.foot_far = Vector2(-7, 0)
			into.foot_near = Vector2(7, 0)
			into.hand_far = Vector2(-15, -20)
			into.hand_near = Vector2(15, -20)
		Act.SLEEP:
			into.eyes = ResidentPose.Eyes.CLOSED
			into.hand_near = Vector2(4, -17)


static func _talk(into: ResidentPose, frame: int) -> void:
	var hands: Array[Vector2] = [
		Vector2(8, -22),
		Vector2(11, -25),
		Vector2(9, -28),
		Vector2(11, -24),
		Vector2(6, -19),
		Vector2(4, -17)
	]
	into.hand_near = hands[frame]
	into.mouth = ResidentPose.Mouth.TALK if frame % 2 == 0 else ResidentPose.Mouth.MOOD
	into.head = Vector2(0, -0.8 if frame == 2 else 0.0)


## The gestures of the work and of the training; `phase` goes round once in a cycle.
static func _work(into: ResidentPose, act: Act, frame: int, phase: float) -> void:
	var circle: Vector2 = Vector2.from_angle(phase)
	match act:
		Act.GUARD, Act.SWING, Act.PUNCH, Act.DOUSE, Act.CHEER, Act.COWER:
			_fight(into, act, frame)
		Act.TEND:
			# Stoops over the plants and tips the can.
			var tip: float = [0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 0.5, 0.0][frame]
			into.lean = 1.5 + 1.5 * tip
			into.drop = 1.5 * tip
			into.head = Vector2(0.5, 1.2)
			into.hand_near = Vector2(9.5, -23.0 + 3.0 * tip)
			into.hand_far = Vector2(7, -18)
		Act.CRANK:
			into.lean = 2.0 + circle.x
			into.drop = 1.0 + circle.y
			into.hand_near = ResidentProps.CRANK_AT + circle * 4.5
			into.hand_far = ResidentProps.CRANK_AT + circle * 4.5 + Vector2(-1.5, 0.5)
		Act.VALVE:
			var swing: float = sin(phase) * 0.9
			into.lean = 2.0 + swing
			var hold: Vector2 = Vector2.from_angle(swing - PI * 0.65) * ResidentProps.WHEEL
			into.hand_near = ResidentProps.VALVE_AT + hold
			into.hand_far = ResidentProps.VALVE_AT - hold
			into.foot_far = Vector2(-5, 0)
			into.foot_near = Vector2(4, 0)
		Act.HAMMER:
			var hands: Array[Vector2] = [
				Vector2(11, -24),
				Vector2(11, -30),
				Vector2(10, -35),
				Vector2(10, -36),
				Vector2(12, -18),
				Vector2(12, -20)
			]
			into.hand_near = hands[frame]
			into.hand_far = Vector2(8, -18)
			into.lean = [1.0, 0.0, -1.0, -1.5, 3.0, 2.0][frame]
			into.drop = 1.5 if frame == 4 else 0.0
		Act.STIR:
			into.lean = 1.5 + circle.x * 0.5
			into.hand_near = Vector2(11, -21) + Vector2(3.0 * circle.x, 1.5 * circle.y)
			into.hand_far = Vector2(6, -19)
			into.head = Vector2(0.5, 0.8)
		Act.SEW:
			into.lean = 2.0
			into.head = Vector2(0.5, 1.5)
			into.hand_near = [Vector2(12, -19), Vector2(11, -22), Vector2(8, -25), Vector2(10, -22)][frame]
			into.hand_far = Vector2(8, -18)
		Act.PAINT:
			into.hand_near = Vector2(11, -28) + Vector2(1.0 * cos(phase * 2.0), 6.0 * sin(phase))
			into.hand_far = Vector2(5, -20)
		Act.READ:
			into.hand_near = Vector2(11, -23)
			into.hand_far = Vector2(7, -22)
			into.head = Vector2(0.5, 1.4 if frame < 6 else 0.0)
			if frame == 7:
				into.hand_near = Vector2(8, -26)
		Act.BROADCAST:
			into.lean = 2.0
			into.hand_far = [
				Vector2(-7, -22),
				Vector2(-9, -27),
				Vector2(-7, -30),
				Vector2(-9, -25),
				Vector2(-6, -20),
				Vector2(-5, -18)
			][frame]
			into.hand_near = Vector2(10, -19)
			into.mouth = ResidentPose.Mouth.TALK if frame % 2 == 0 else ResidentPose.Mouth.MOOD
		Act.MIX:
			into.hand_near = Vector2(11, -28) + Vector2(2.0 * circle.x, circle.y)
			into.hand_far = Vector2(7, -20)
		Act.SNIP:
			into.hand_near = Vector2(11, -29.0 - (frame % 2) * 1.5)
			into.hand_far = Vector2(9, -23)
			into.lean = 1.0
		Act.LIFT:
			var height: float = [0.0, 0.35, 0.8, 1.0, 0.8, 0.35][frame]
			into.hand_near = Vector2(13.5 - 1.0 * height, -20.0 - 19.0 * height)
			into.hand_far = Vector2(-into.hand_near.x, into.hand_near.y)
			into.drop = 2.0 * (1.0 - height)
			into.foot_far = Vector2(-6, 0)
			into.foot_near = Vector2(6, 0)
			if height > 0.7:
				into.mouth = ResidentPose.Mouth.OPEN
		Act.WATCH:
			var nod: float = [0.0, -1.5, 0.0, 1.5][frame]
			into.head = Vector2(nod * 0.5, nod * 0.4)
			into.hand_near = Vector2(10, -36) + Vector2(nod * 0.5, nod * 0.4)
			into.hand_far = Vector2(8, -35) + Vector2(nod * 0.5, nod * 0.4)
		Act.THROW:
			var hands: Array[Vector2] = [
				Vector2(11, -30),
				Vector2(10, -34),
				Vector2(9, -35),
				Vector2(13, -33),
				Vector2(15, -29),
				Vector2(13, -24),
				Vector2(9, -20),
				Vector2(9, -26)
			]
			into.hand_near = hands[frame]
			into.lean = [0.0, -1.5, -2.0, 1.5, 3.0, 2.0, 0.5, 0.0][frame]
		Act.CARDS:
			into.lean = 1.5
			into.head = Vector2(0.5, 1.0)
			into.hand_far = Vector2(8, -19)
			into.hand_near = [
				Vector2(9, -20),
				Vector2(11, -23),
				Vector2(14, -20),
				Vector2(13, -18),
				Vector2(10, -19),
				Vector2(9, -20)
			][frame]
		Act.TALK:
			_talk(into, frame)


## The gestures of a fight (R.58): on guard, a blow of a weapon, a punch, a bucket of water on
## a fire, the cheer of a victory and the crouch of those who do not fight.
static func _fight(into: ResidentPose, act: Act, frame: int) -> void:
	# Feet apart, ready.
	into.foot_far = Vector2(-6, 0)
	into.foot_near = Vector2(5, 0)
	match act:
		Act.GUARD:
			into.lean = 1.5
			into.drop = 0.8 + 0.8 * frame
			into.hand_near = Vector2(10, -24 + frame)
			into.hand_far = Vector2(6, -23 + frame)
		Act.SWING:
			var hands: Array[Vector2] = [
				Vector2(-2, -36),
				Vector2(-4, -39),
				Vector2(10, -38),
				Vector2(15, -26),
				Vector2(13, -19),
				Vector2(11, -22)
			]
			into.hand_near = hands[frame]
			into.hand_far = Vector2(7, -22)
			into.lean = [-1.5, -2.5, 1.5, 4.0, 4.0, 2.0][frame]
			into.drop = [0.0, 0.0, 0.5, 2.0, 2.0, 1.0][frame]
			into.mouth = ResidentPose.Mouth.OPEN
		Act.PUNCH:
			var reach: float = [0.0, -0.4, 0.6, 1.0, 0.8, 0.3][frame]
			into.hand_near = Vector2(9.0 + 9.0 * reach, -26)
			into.hand_far = Vector2(6.0 - 2.0 * reach, -24)
			into.lean = 1.0 + 3.0 * reach
			into.mouth = ResidentPose.Mouth.OPEN
		Act.DOUSE:
			var hands: Array[Vector2] = [
				Vector2(3, -17),
				Vector2(-1, -19),
				Vector2(8, -24),
				Vector2(15, -29),
				Vector2(13, -30),
				Vector2(10, -24)
			]
			into.hand_near = hands[frame]
			into.hand_far = hands[frame] + Vector2(-3, 2)
			into.lean = [1.0, -1.0, 1.5, 3.5, 3.0, 2.0][frame]
			into.drop = [2.0, 2.5, 1.0, 0.0, 0.0, 1.0][frame]
		Act.CHEER:
			var up: float = [0.4, 1.0, 0.8, 1.0][frame]
			into.hand_near = Vector2(9, -22.0 - 20.0 * up)
			into.hand_far = Vector2(-9, -22.0 - 20.0 * up)
			into.drop = 2.0 * (1.0 - up) - 2.0 * up
			into.mouth = ResidentPose.Mouth.OPEN
			into.eyes = ResidentPose.Eyes.CLOSED if frame % 2 == 1 else ResidentPose.Eyes.OPEN
		Act.COWER:
			into.drop = 5.0
			into.lean = -1.0
			into.hand_near = Vector2(6, -31.0 + frame * 0.6)
			into.hand_far = Vector2(-5, -31.0 + frame * 0.6)
			into.eyes = ResidentPose.Eyes.WIDE
