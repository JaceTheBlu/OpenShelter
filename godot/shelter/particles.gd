class_name Particles
extends RefCounted
## Particle effects of the shelter (docs/ROADMAP.md T1.43): CPU particles (they run on every
## renderer), with one soft round texture made in code. In calm mode (`Motion.calm`: energy
## saving, reduced animations or reduced effects) they emit a third of the particles; the
## ornaments (`ORNAMENT`) stop.

## Group of every emitter, to apply the level of detail to the running ones.
const GROUP: StringName = &"particle_effects"
## Meta of an emitter: its full number of particles, and whether it is only an ornament.
const AMOUNT: StringName = &"full_amount"
const ORNAMENT: StringName = &"ornament"
const REDUCED_RATIO: float = 0.34
const DOT_SIZE: int = 16
const GLOW_SIZE: int = 64

static var _dot: Texture2D
static var _heart: Texture2D
static var _glow: Texture2D
static var _tongue: Texture2D
static var _additive: CanvasItemMaterial


## Soft round dot shared by every emitter.
static func dot() -> Texture2D:
	if _dot == null:
		var image: Image = Image.create_empty(DOT_SIZE, DOT_SIZE, false, Image.FORMAT_RGBA8)
		var center: float = (DOT_SIZE - 1) / 2.0
		for y: int in DOT_SIZE:
			for x: int in DOT_SIZE:
				var distance: float = Vector2(x - center, y - center).length() / center
				image.set_pixel(x, y, Color(1, 1, 1, clampf(1.5 - 1.5 * distance, 0.0, 1.0)))
		_dot = ImageTexture.create_from_image(image)
	return _dot


## Wide soft light shared by every light pool and glow: bright in the middle, nothing at the edge.
static func glow() -> Texture2D:
	if _glow == null:
		var image: Image = Image.create_empty(GLOW_SIZE, GLOW_SIZE, false, Image.FORMAT_RGBA8)
		var center: float = (GLOW_SIZE - 1) / 2.0
		for y: int in GLOW_SIZE:
			for x: int in GLOW_SIZE:
				var distance: float = Vector2(x - center, y - center).length() / center
				var alpha: float = pow(clampf(1.0 - distance, 0.0, 1.0), 1.6)
				image.set_pixel(x, y, Color(1, 1, 1, alpha))
		_glow = ImageTexture.create_from_image(image)
	return _glow


## Material that adds light, shared so that the lights are drawn together.
static func additive() -> CanvasItemMaterial:
	if _additive == null:
		_additive = CanvasItemMaterial.new()
		_additive.blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	return _additive


## A light of `color` covering `area`, centred at `at`.
static func light(color: Color, area: Vector2, at: Vector2) -> Sprite2D:
	var sprite: Sprite2D = Sprite2D.new()
	sprite.texture = glow()
	sprite.material = additive()
	sprite.self_modulate = color
	sprite.scale = area / GLOW_SIZE
	sprite.position = at
	return sprite


## Tongue of flame: a soft drop with its point upwards.
static func tongue() -> Texture2D:
	if _tongue == null:
		var image: Image = Image.create_empty(DOT_SIZE, DOT_SIZE * 2, false, Image.FORMAT_RGBA8)
		var center: float = (DOT_SIZE - 1) / 2.0
		for y: int in DOT_SIZE * 2:
			var down: float = y / (DOT_SIZE * 2.0 - 1.0)
			# Wide near the bottom, pointed at the top, rounded underneath.
			var half: float = center * pow(down / 0.72, 1.3)
			if down > 0.72:
				half = center * sqrt(maxf(1.0 - pow((down - 0.72) / 0.28, 2.0), 0.0))
			for x: int in DOT_SIZE:
				var alpha: float = clampf((half - absf(x - center)) / 2.5 + 0.2, 0.0, 1.0)
				image.set_pixel(x, y, Color(1, 1, 1, alpha if half > 0.5 else 0.0))
		_tongue = ImageTexture.create_from_image(image)
	return _tongue


## Small heart shared by the emitters of a new couple.
static func heart() -> Texture2D:
	if _heart == null:
		var image: Image = Image.create_empty(DOT_SIZE, DOT_SIZE, false, Image.FORMAT_RGBA8)
		for y: int in DOT_SIZE:
			for x: int in DOT_SIZE:
				# The curve (x² + y² - 1)³ - x² y³ <= 0.
				var u: float = (x - (DOT_SIZE - 1) / 2.0) / (DOT_SIZE * 0.4)
				var v: float = ((DOT_SIZE - 1) / 2.0 - y) / (DOT_SIZE * 0.4)
				var inside: bool = pow(u * u + v * v - 1.0, 3.0) - u * u * pow(v, 3.0) <= 0.0
				image.set_pixel(x, y, Color(1, 1, 1, 1.0 if inside else 0.0))
		_heart = ImageTexture.create_from_image(image)
	return _heart


## One burst of hearts (a couple is formed); it emits once per `restart`.
static func hearts() -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(14, 1.6, true)
	emitter.texture = heart()
	emitter.explosiveness = 0.9
	emitter.direction = Vector2.UP
	emitter.spread = 60.0
	emitter.initial_velocity_min = 30.0
	emitter.initial_velocity_max = 80.0
	emitter.gravity = Vector2(0, 25)
	emitter.scale_amount_min = 0.7
	emitter.scale_amount_max = 1.5
	emitter.color_ramp = _ramp([Color(1, 0.5, 0.65), Color(1, 0.3, 0.5), Color(1, 0.3, 0.5, 0)])
	emitter.emitting = false
	return emitter


## Flames along a floor `width` wide.
static func flames(width: float) -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(int(width / 5.0), 0.7, false)
	emitter.texture = tongue()
	emitter.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	emitter.emission_rect_extents = Vector2(width / 2.0 - 14.0, 2.0)
	emitter.lifetime_randomness = 0.35
	_rise(emitter, 18.0, 62.0, 7.0)
	emitter.scale_amount_min = 0.9
	emitter.scale_amount_max = 1.8
	emitter.scale_amount_curve = _shrink()
	emitter.color_ramp = _ramp(
		[
			Color(1, 0.9, 0.35),
			Color(1, 0.62, 0.08),
			Color(0.93, 0.27, 0.03, 0.9),
			Color(0.55, 0.05, 0.02, 0.0),
		]
	)
	return emitter


## Glowing embers drifting up from a fire `width` wide.
static func embers(width: float) -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(int(width / 14.0), 1.5, false)
	emitter.material = additive()
	emitter.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	emitter.emission_rect_extents = Vector2(width / 2.0 - 20.0, 6.0)
	emitter.lifetime_randomness = 0.4
	_rise(emitter, 30.0, 85.0, 35.0)
	emitter.scale_amount_min = 0.2
	emitter.scale_amount_max = 0.45
	emitter.color_ramp = _ramp([Color(1, 0.9, 0.5), Color(1, 0.45, 0.1), Color(1, 0.2, 0.0, 0.0)])
	emitter.set_meta(ORNAMENT, true)
	return emitter


## Smoke rising from a fire `width` wide.
static func smoke(width: float) -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(int(width / 7.0), 2.2, false)
	emitter.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	emitter.emission_rect_extents = Vector2(width / 2.0 - 16.0, 8.0)
	_rise(emitter, 16.0, 32.0, 24.0)
	emitter.scale_amount_min = 1.8
	emitter.scale_amount_max = 3.4
	emitter.color_ramp = _ramp(
		[Color(0.1, 0.08, 0.08, 0.3), Color(0.15, 0.13, 0.13, 0.8), Color(0.3, 0.28, 0.28, 0.0)]
	)
	emitter.set_meta(ORNAMENT, true)
	return emitter


## Thinning grey smoke left by a fire that is out, over a floor `width` wide. Set `emitting`
## to `false` to let it clear.
static func aftermath(width: float) -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(30, 2.4, false)
	emitter.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	emitter.emission_rect_extents = Vector2(width / 2.0 - 24.0, 4.0)
	_rise(emitter, 14.0, 30.0, 18.0)
	emitter.scale_amount_min = 1.8
	emitter.scale_amount_max = 3.4
	emitter.color_ramp = _ramp(
		[Color(0.2, 0.19, 0.19, 0.1), Color(0.45, 0.43, 0.42, 0.8), Color(0.72, 0.71, 0.7, 0.0)]
	)
	return emitter


## One puff of dust along a floor (a construction or a destruction); it emits once per `restart`.
static func dust() -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(36, 1.1, true)
	emitter.explosiveness = 0.9
	emitter.lifetime_randomness = 0.4
	emitter.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	emitter.emission_rect_extents = Vector2(80.0, 4.0)
	emitter.direction = Vector2.UP
	emitter.spread = 85.0
	emitter.initial_velocity_min = 20.0
	emitter.initial_velocity_max = 75.0
	emitter.damping_min = 30.0
	emitter.damping_max = 60.0
	emitter.gravity = Vector2(0, 12)
	emitter.scale_amount_min = 0.8
	emitter.scale_amount_max = 2.2
	emitter.color_ramp = _ramp([Color(0.72, 0.62, 0.48, 0.85), Color(0.6, 0.52, 0.42, 0.0)])
	emitter.emitting = false
	return emitter


## One burst of sparks (a room loses its power); it emits once per `restart`.
static func spark_burst() -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(22, 0.9, true)
	emitter.material = additive()
	emitter.explosiveness = 1.0
	emitter.lifetime_randomness = 0.5
	emitter.spread = 180.0
	emitter.initial_velocity_min = 50.0
	emitter.initial_velocity_max = 190.0
	emitter.gravity = Vector2(0, 260)
	emitter.scale_amount_min = 0.25
	emitter.scale_amount_max = 0.55
	emitter.scale_amount_curve = _shrink()
	emitter.color_ramp = _ramp([Color(1, 1, 0.9), Color(0.5, 0.75, 1.0), Color(0.3, 0.4, 1, 0)])
	emitter.emitting = false
	return emitter


## Bursts of electric sparks falling from a room without power.
static func sparks() -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(12, 1.3, false)
	emitter.explosiveness = 0.92
	emitter.lifetime_randomness = 0.65
	emitter.material = additive()
	emitter.direction = Vector2.DOWN
	emitter.spread = 75.0
	emitter.initial_velocity_min = 30.0
	emitter.initial_velocity_max = 90.0
	emitter.gravity = Vector2(0, 220)
	emitter.scale_amount_min = 0.25
	emitter.scale_amount_max = 0.5
	emitter.color_ramp = _ramp([Color(0.85, 0.97, 1.0), Color(0.4, 0.7, 1.0, 0.0)])
	return emitter


## One burst of glitter (a collection); it emits once per `restart`.
static func glitter() -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(24, 0.8, true)
	emitter.explosiveness = 1.0
	emitter.spread = 180.0
	emitter.initial_velocity_min = 40.0
	emitter.initial_velocity_max = 130.0
	emitter.gravity = Vector2(0, 90)
	emitter.scale_amount_min = 0.3
	emitter.scale_amount_max = 0.8
	emitter.scale_amount_curve = _shrink()
	emitter.color_ramp = _ramp([Color(1, 1, 0.85), Color(1, 0.8, 0.25, 0.0)])
	emitter.emitting = false
	return emitter


## Repeated impacts of a fight, spread over `width`.
static func impacts(width: float) -> CPUParticles2D:
	var emitter: CPUParticles2D = _emitter(18, 0.45, false)
	emitter.explosiveness = 0.85
	emitter.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	emitter.emission_rect_extents = Vector2(width / 3.0, 16.0)
	emitter.spread = 180.0
	emitter.initial_velocity_min = 30.0
	emitter.initial_velocity_max = 90.0
	emitter.gravity = Vector2.ZERO
	emitter.scale_amount_min = 0.3
	emitter.scale_amount_max = 0.9
	emitter.scale_amount_curve = _shrink()
	emitter.color_ramp = _ramp([Color(1, 1, 0.9), Color(1, 0.55, 0.2, 0.0)])
	return emitter


## Applies the level of detail (`Motion.calm`) to the emitters of `tree`.
static func apply_detail(tree: SceneTree) -> void:
	for node: Node in tree.get_nodes_in_group(GROUP):
		_detail(node as CPUParticles2D)


static func _emitter(amount: int, lifetime: float, one_shot: bool) -> CPUParticles2D:
	var emitter: CPUParticles2D = CPUParticles2D.new()
	emitter.texture = dot()
	emitter.lifetime = lifetime
	emitter.one_shot = one_shot
	emitter.set_meta(AMOUNT, maxi(amount, 3))
	emitter.add_to_group(GROUP)
	emitter.tree_entered.connect(_detail.bind(emitter))
	return emitter


static func _detail(emitter: CPUParticles2D) -> void:
	var full: int = emitter.get_meta(AMOUNT)
	var amount: int = maxi(roundi(full * REDUCED_RATIO), 1) if Motion.calm() else full
	if emitter.amount != amount:
		emitter.amount = amount
	var ornament: bool = emitter.get_meta(ORNAMENT, false)
	if ornament:
		emitter.visible = not Motion.calm()


static func _rise(emitter: CPUParticles2D, slow: float, fast: float, spread: float) -> void:
	emitter.direction = Vector2.UP
	emitter.spread = spread
	emitter.gravity = Vector2(0, -20)
	emitter.initial_velocity_min = slow
	emitter.initial_velocity_max = fast


static func _ramp(colors: Array[Color]) -> Gradient:
	var gradient: Gradient = Gradient.new()
	var offsets: PackedFloat32Array = []
	for index: int in colors.size():
		offsets.append(float(index) / (colors.size() - 1))
	gradient.offsets = offsets
	gradient.colors = PackedColorArray(colors)
	return gradient


static func _shrink() -> Curve:
	var curve: Curve = Curve.new()
	curve.add_point(Vector2(0, 1))
	curve.add_point(Vector2(1, 0.15))
	return curve
