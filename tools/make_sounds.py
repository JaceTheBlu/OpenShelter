#!/usr/bin/env python3
"""Generates the original sounds and music of the interface (CC0, see CREDITS.md).

Usage: python3 tools/make_sounds.py [output_dir]   (default: godot/audio)

Every sound is synthesized here (sines, filtered noise, envelopes) with the Python standard
library only; the random generator has a fixed seed, so the output is reproducible. 16-bit mono
WAV files.
"""

import math
import random
import struct
import sys
import wave
from pathlib import Path

RATE = 22050
TAU = 2 * math.pi


def silence(seconds):
    return [0.0] * int(seconds * RATE)


def tone(freq, seconds, gain=1.0, attack=0.005, decay=None, end_freq=None, harmonics=()):
    """A sine (with optional harmonics) gliding to `end_freq`, attack then exponential decay."""
    count = int(seconds * RATE)
    decay = decay or seconds / 4
    end_freq = end_freq or freq
    out, phase = [], 0.0
    for i in range(count):
        t = i / RATE
        phase += TAU * (freq + (end_freq - freq) * i / count) / RATE
        value = math.sin(phase)
        for multiple, level in harmonics:
            value += level * math.sin(phase * multiple)
        envelope = min(1.0, t / attack) * math.exp(-max(0.0, t - attack) / decay)
        envelope *= min(1.0, (count - i) / (0.008 * RATE))
        out.append(value * envelope * gain)
    return out


def noise(rng, seconds, low, gain=1.0, attack=0.002, decay=None):
    """White noise through a one-pole low-pass (`low` from 0, dull, to 1, bright)."""
    count = int(seconds * RATE)
    decay = decay or seconds / 4
    out, state = [], 0.0
    for i in range(count):
        t = i / RATE
        state += low * (rng.uniform(-1, 1) - state)
        envelope = min(1.0, t / attack) * math.exp(-max(0.0, t - attack) / decay)
        envelope *= min(1.0, (count - i) / (0.008 * RATE))
        out.append(state * envelope * gain)
    return out


def mix(*parts):
    """Sum of `(start_seconds, samples)` parts."""
    length = max(int(start * RATE) + len(samples) for start, samples in parts)
    out = [0.0] * length
    for start, samples in parts:
        offset = int(start * RATE)
        for i, value in enumerate(samples):
            out[offset + i] += value
    return out


def notes(freqs, step, seconds, gain, harmonics=((2, 0.25),)):
    return mix(*[(i * step, tone(f, seconds, gain, harmonics=harmonics)) for i, f in enumerate(freqs)])


def loop_noise(rng, seconds, low, gain):
    """Steady noise whose end crossfades into its start."""
    count, fade = int(seconds * RATE), int(0.25 * RATE)
    state, raw = 0.0, []
    for _ in range(count + fade):
        state += low * (rng.uniform(-1, 1) - state)
        raw.append(state * gain)
    for i in range(fade):
        k = i / fade
        raw[i] = raw[i] * k + raw[count + i] * (1 - k)
    return raw[:count]


def add_wrapped(target, start, samples):
    """Adds `samples` at `start` seconds, wrapping around the end (seamless loops)."""
    offset = int(start * RATE)
    for i, value in enumerate(samples):
        target[(offset + i) % len(target)] += value


def fire_loop(rng):
    out = loop_noise(rng, 3.0, 0.08, 0.7)
    for _ in range(70):
        crack = noise(rng, 0.03, 0.8, rng.uniform(0.1, 0.45), decay=0.006)
        add_wrapped(out, rng.uniform(0, 3.0), crack)
    return out


def swarm_loop(rng):
    out = loop_noise(rng, 2.5, 0.03, 0.25)
    for _ in range(14):
        high = rng.uniform(1900, 3000)
        squeak = tone(high, 0.07, 0.14, end_freq=high * rng.uniform(1.1, 1.35), decay=0.04)
        add_wrapped(out, rng.uniform(0, 2.5), squeak)
    for _ in range(40):
        add_wrapped(out, rng.uniform(0, 2.5), noise(rng, 0.02, 0.5, 0.18, decay=0.005))
    return out


def combat_loop(rng):
    out = loop_noise(rng, 2.4, 0.02, 0.2)
    for i in range(7):
        start = i * 2.4 / 7 + rng.uniform(0, 0.08)
        add_wrapped(out, start, noise(rng, 0.16, 0.25, rng.uniform(0.5, 0.8), decay=0.035))
        add_wrapped(out, start, tone(rng.uniform(70, 120), 0.18, 0.5, decay=0.05))
    return out


def plunder_loop(rng):
    out = loop_noise(rng, 2.6, 0.02, 0.18)
    for _ in range(9):  # crates dragged and cans knocking together
        add_wrapped(out, rng.uniform(0, 2.6), noise(rng, 0.25, 0.06, 0.5, decay=0.1))
        clink = tone(rng.uniform(600, 900), 0.09, 0.16, decay=0.03, harmonics=((2.7, 0.5),))
        add_wrapped(out, rng.uniform(0, 2.6), clink)
    return out


def burrow_loop(rng):
    out = loop_noise(rng, 2.5, 0.05, 0.22)
    for burst in range(6):  # runs of dry clicks
        start = burst * 2.5 / 6 + rng.uniform(0, 0.1)
        for click in range(9):
            add_wrapped(out, start + click * 0.028, noise(rng, 0.008, 0.9, 0.3, decay=0.002))
    return out


def ooze_loop(rng):
    out = loop_noise(rng, 3.2, 0.015, 0.3)
    for _ in range(16):  # wet drops and squelches
        low = rng.uniform(140, 320)
        drop = tone(low, 0.14, 0.28, end_freq=low * rng.uniform(2.0, 2.8), decay=0.05)
        add_wrapped(out, rng.uniform(0, 3.2), drop)
        add_wrapped(out, rng.uniform(0, 3.2), noise(rng, 0.09, 0.1, 0.25, decay=0.03))
    return out


def effects(rng):
    """Name to samples of every short sound and loop."""
    return {
        "click": mix((0, tone(900, 0.05, 0.4, decay=0.012)), (0, noise(rng, 0.02, 0.6, 0.2))),
        "open": notes([520, 780], 0.05, 0.12, 0.25),
        "close": notes([700, 470], 0.05, 0.11, 0.22),
        "error": notes([220, 165], 0.11, 0.18, 0.4, harmonics=((3, 0.3),)),
        "collect": notes([784, 988, 1319, 1568], 0.055, 0.22, 0.3),
        "ready": notes([880, 1175], 0.09, 0.3, 0.2),
        "drop": mix((0, tone(330, 0.14, 0.45, end_freq=180)), (0, noise(rng, 0.06, 0.15, 0.4))),
        "build": mix(
            *[(t, noise(rng, 0.14, 0.3, 0.7, decay=0.03)) for t in (0.0, 0.17, 0.34)],
            *[(t, tone(150, 0.14, 0.5, end_freq=90)) for t in (0.0, 0.17, 0.34)],
        ),
        "upgrade": notes([392, 494, 587, 784], 0.09, 0.35, 0.28),
        "destroy": mix((0, noise(rng, 0.7, 0.12, 0.9)), (0, tone(120, 0.5, 0.45, end_freq=45))),
        "rush": mix(
            (0, tone(300, 0.35, 0.3, end_freq=1200, decay=0.3)), (0.3, notes([1319], 0, 0.3, 0.3))
        ),
        "alarm": mix(
            *[(i * 0.3, tone(880, 0.15, 0.35, decay=0.3, harmonics=((3, 0.35),))) for i in range(3)],
            *[
                (0.15 + i * 0.3, tone(660, 0.15, 0.35, decay=0.3, harmonics=((3, 0.35),)))
                for i in range(3)
            ],
        ),
        "resolved": notes([523, 659, 784], 0.11, 0.4, 0.25),
        "door": mix(
            (0, noise(rng, 0.9, 0.2, 0.8, decay=0.18)),
            (0, tone(90, 0.8, 0.55, end_freq=55, decay=0.25)),
            (0.02, tone(233, 0.7, 0.2, decay=0.2, harmonics=((2.76, 0.5), (5.4, 0.25)))),
        ),
        "death": notes([294, 262, 220, 196], 0.28, 0.8, 0.25, harmonics=((2, 0.15),)),
        "unlock": notes([523, 659, 784, 1047, 1319], 0.08, 0.5, 0.24),
        "notify": notes([988, 1319], 0.1, 0.25, 0.22),
        "power_down": tone(440, 0.6, 0.35, end_freq=70, decay=0.4, harmonics=((2, 0.3),)),
        "fire_loop": fire_loop(rng),
        "swarm_loop": swarm_loop(rng),
        "combat_loop": combat_loop(rng),
        "arrival": notes([392, 523, 659, 523], 0.1, 0.35, 0.26),
        "level_up": notes([659, 880, 1319], 0.07, 0.3, 0.25),
        "family": notes([659, 784, 659, 988], 0.13, 0.45, 0.2),
        "couple": notes([587, 740, 880, 1175], 0.09, 0.45, 0.18, harmonics=((2, 0.1),)),
        "pregnancy": notes([880, 1109, 880], 0.16, 0.5, 0.16, harmonics=((2, 0.08),)),
        "birth": notes([1047, 1319, 1568, 1319, 2093], 0.08, 0.4, 0.16, harmonics=((3, 0.08),)),
        "heal": notes([523, 784], 0.08, 0.3, 0.25, harmonics=((2, 0.1),)),
        "revive": notes([262, 392, 523, 784], 0.12, 0.55, 0.24),
        "depart": mix(
            (0, noise(rng, 0.5, 0.18, 0.5, decay=0.12)),
            (0.05, tone(196, 0.5, 0.35, end_freq=392, decay=0.25)),
        ),
        "hit": mix((0, noise(rng, 0.07, 0.35, 0.6)), (0, tone(220, 0.08, 0.35, end_freq=90))),
        "critical": mix(
            (0, noise(rng, 0.12, 0.3, 0.6)),
            (0, notes([988, 1319, 1976], 0.035, 0.2, 0.3)),
        ),
        "homecoming": notes([392, 523, 659, 784, 659, 1047], 0.09, 0.4, 0.24),
        # Added last: the noise of the sounds above stays the same.
        "plunder_loop": plunder_loop(rng),
        "burrow_loop": burrow_loop(rng),
        "ooze_loop": ooze_loop(rng),
        # Buttons (R.54), tones only.
        "confirm": mix(
            (0, tone(587, 0.07, 0.35, decay=0.03, harmonics=((2, 0.2),))),
            (0.055, tone(880, 0.16, 0.35, decay=0.05, harmonics=((2, 0.2),))),
        ),
        "cancel": tone(520, 0.13, 0.4, end_freq=300, decay=0.05, harmonics=((2, 0.15),)),
    }


# Music: a slow loop of four chords, played twice (second time with a melody), 80 s at 48 bpm.
BEAT = 60 / 48
CHORDS = [
    (55.0, [220.0, 261.63, 329.63]),  # A minor
    (43.65, [174.61, 220.0, 261.63]),  # F
    (65.41, [261.63, 329.63, 392.0]),  # C
    (49.0, [196.0, 246.94, 293.66]),  # G
]
SCALE = [440.0, 523.25, 587.33, 659.25, 783.99]


def pad(freq, seconds, gain):
    """A soft, slowly swelling voice with two detuned sines."""
    count, fade = int(seconds * RATE), int(1.6 * RATE)
    out = []
    for i in range(count):
        t = i / RATE
        envelope = min(1.0, i / fade, (count - i) / fade)
        value = math.sin(TAU * freq * t) + math.sin(TAU * freq * 1.004 * t)
        value += 0.25 * math.sin(TAU * freq * 2 * t)
        out.append(value * envelope * gain)
    return out


def music(rng):
    bar = 4 * BEAT
    total = bar * 16
    out = loop_noise(rng, total, 0.004, 0.25)  # rumble of the underground
    for index in range(16):
        bass, chord = CHORDS[(index // 2) % 4]
        start = index * bar
        if index % 2 == 0:
            add_wrapped(out, start, pad(bass, 2 * bar + 1.2, 0.11))
            for freq in chord:
                add_wrapped(out, start, pad(freq, 2 * bar + 1.2, 0.035))
        for beat in (0, 2):
            add_wrapped(out, start + beat * BEAT, tone(bass * 2, 1.4, 0.09, 0.02, 0.45))
        if index >= 8:
            for beat in (0.0, 1.5, 3.0):
                if rng.random() < 0.7:
                    freq = rng.choice(SCALE)
                    note = tone(freq, 1.8, 0.06, 0.02, 0.45, harmonics=((2, 0.2),))
                    add_wrapped(out, start + beat * BEAT, note)
                    add_wrapped(out, start + (beat + 0.75) * BEAT, [v * 0.35 for v in note])
        if rng.random() < 0.45:  # a drip of water
            drip = tone(rng.uniform(1100, 1700), 0.12, 0.05, end_freq=2300, decay=0.03)
            add_wrapped(out, start + rng.uniform(0, bar), drip)
    return out


def write(path, samples, peak):
    """Writes `samples` scaled so that the loudest one is at `peak` (0 to 1)."""
    loudest = max(abs(v) for v in samples) or 1.0
    scale = peak * 32767 / loudest
    with wave.open(str(path), "wb") as out:
        out.setnchannels(1)
        out.setsampwidth(2)
        out.setframerate(RATE)
        out.writeframes(struct.pack(f"<{len(samples)}h", *[round(v * scale) for v in samples]))


def main():
    target = Path(sys.argv[1] if len(sys.argv) > 1 else "godot/audio")
    target.mkdir(parents=True, exist_ok=True)
    sounds = effects(random.Random(4242))
    for name, samples in sounds.items():
        write(target / f"{name}.wav", samples, 0.55 if name.endswith("_loop") else 0.7)
    write(target / "music.wav", music(random.Random(1717)), 0.6)
    print(f"{len(sounds) + 1} sound(s) written in {target}")


if __name__ == "__main__":
    main()
