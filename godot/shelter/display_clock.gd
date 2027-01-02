class_name DisplayClock
extends RefCounted
## The one clock of what is shown (docs/ROADMAP.md R.52): a day that lasts `DAY_MS` of the game
## time already shown by the HUD, read by the sky above the shelter and by the residents who go
## to bed. Display only: no rule depends on it (docs/QUESTIONS.md Q-291, Q-300).

## Length of a day on screen, in milliseconds of game time.
const DAY_MS: int = 720000
## Part of the day at which a game starts: 0 midnight, 0.5 noon. Late morning.
const START: float = 0.42
const HOURS: int = 24
## The night of the dormitory, in hours of that day.
const NIGHT_FROM: int = 22
const NIGHT_UNTIL: int = 7

## Hour used instead of the one of the game time when not negative (tests and captures).
static var fixed_hour: int = -1


## Part of the day at `time_ms`: 0 midnight, 0.25 sunrise, 0.5 noon, 0.75 sunset.
static func phase_at(time_ms: int) -> float:
	return fposmod(float(time_ms % DAY_MS) / DAY_MS + START, 1.0)


## Hour of the day at `time_ms`, 0 to 23.
static func hour_at(time_ms: int) -> int:
	if fixed_hour >= 0:
		return fixed_hour
	return int(phase_at(time_ms) * HOURS) % HOURS


## `true` while the dormitory sleeps.
static func is_night(time_ms: int) -> bool:
	var hour: int = hour_at(time_ms)
	return hour >= NIGHT_FROM or hour < NIGHT_UNTIL
