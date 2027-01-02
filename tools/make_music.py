#!/usr/bin/env python3
"""Generates the original title theme, shelter ambience and combat music (CC0, see CREDITS.md).

Usage: python3 tools/make_music.py [output_dir]   (default: godot/audio)

Synthesized with the helpers of `tools/make_sounds.py` (standard library only, fixed seeds, so
the output is reproducible): seamless loops in A minor, soft envelopes, low levels. The music
heard in the shelter (`music.wav`) stays the one of `make_sounds.py`.
"""

import math
import random
import sys
from pathlib import Path

from make_sounds import RATE, TAU, add_wrapped, loop_noise, noise, pad, tone, write

# Roots (Hz) of the bass and triads of the chords used, all within A minor.
CHORDS = {
    "Am": (55.0, [220.0, 261.63, 329.63]),
    "F": (43.65, [174.61, 220.0, 261.63]),
    "C": (65.41, [261.63, 329.63, 392.0]),
    "G": (49.0, [196.0, 246.94, 293.66]),
}
# Title melody: per bar, (beat, frequency, length in beats); chord tones and passing notes of
# the A minor pentatonic scale.
MELODY = [
    [(0, 440.0, 1.5), (1.5, 523.25, 0.5), (2, 659.25, 2)],
    [(0, 523.25, 1.5), (1.5, 440.0, 0.5), (2, 523.25, 2)],
    [(0, 659.25, 1), (1, 783.99, 1), (2, 659.25, 2)],
    [(0, 587.33, 2), (2, 493.88, 2)],
    [(0, 659.25, 1.5), (1.5, 783.99, 0.5), (2, 880.0, 2)],
    [(0, 880.0, 1), (1, 783.99, 1), (2, 698.46, 2)],
    [(0, 587.33, 1), (1, 493.88, 1), (2, 587.33, 1), (3, 659.25, 1)],
    [(0, 440.0, 3.5)],
]
TITLE_BARS = ["Am", "F", "C", "G", "Am", "F", "G", "Am"]


def title_theme(rng):
    """A slow, hopeful theme: pads, a plucked arpeggio, a bass and a bell melody."""
    beat = 60 / 72
    bar = 4 * beat
    out = loop_noise(rng, bar * len(TITLE_BARS), 0.004, 0.2)
    for index, name in enumerate(TITLE_BARS):
        bass, chord = CHORDS[name]
        start = index * bar
        add_wrapped(out, start, pad(bass * 2, bar + 1.4, 0.07))
        for freq in chord:
            add_wrapped(out, start, pad(freq, bar + 1.4, 0.026))
        arpeggio = [chord[0], chord[1], chord[2], chord[0] * 2, chord[2], chord[1]]
        for step in range(8):
            freq = arpeggio[step % len(arpeggio)]
            pluck = tone(freq, 0.7, 0.045, 0.008, 0.16, harmonics=((2, 0.2),))
            add_wrapped(out, start + step * beat / 2, pluck)
        for at in (0, 2):
            add_wrapped(out, start + at * beat, tone(bass * 2, 1.2, 0.11, 0.02, 0.4))
        for at, freq, length in MELODY[index]:
            bell = tone(freq, length * beat + 0.6, 0.085, 0.012, length * beat * 0.55,
                        harmonics=((2, 0.22), (3, 0.06)))
            add_wrapped(out, start + at * beat, bell)
            add_wrapped(out, start + (at + 1.5) * beat, [v * 0.22 for v in bell])
    return out


def ambience(rng):
    """The room tone of the shelter: mains hum, ventilation, water drops, far metal."""
    seconds = 24.0
    count = int(seconds * RATE)
    air = loop_noise(rng, seconds, 0.035, 0.55)
    out = []
    for i in range(count):
        t = i / RATE
        # Whole numbers of cycles in the loop: hum at 50 and 100 Hz, fan swelling every 8 s.
        hum = 0.05 * math.sin(TAU * 50 * t) + 0.028 * math.sin(TAU * 100 * t)
        hum += 0.01 * math.sin(TAU * 150 * t)
        out.append(hum + air[i] * (0.8 + 0.2 * math.sin(TAU * t / 8)))
    for _ in range(11):  # drops of water, each with its echo
        low = rng.uniform(900, 1500)
        drop = tone(low, 0.12, 0.05, end_freq=low * 1.6, decay=0.028)
        start = rng.uniform(0, seconds)
        add_wrapped(out, start, drop)
        add_wrapped(out, start + 0.19, [v * 0.35 for v in drop])
    for _ in range(3):  # a pipe knocking somewhere far
        low = rng.uniform(190, 260)
        knock = tone(low, 1.4, 0.035, 0.004, 0.3, harmonics=((2.76, 0.5), (5.4, 0.2)))
        add_wrapped(out, rng.uniform(0, seconds), knock)
    return out


def combat(rng):
    """A tense loop for incidents and fights: a bass ostinato, drums and a dark pad."""
    beat = 60 / 100
    bar = 4 * beat
    out = loop_noise(rng, bar * 8, 0.006, 0.25)
    ostinato = [110.0, 110.0, 130.81, 110.0, 98.0, 110.0, 82.41, 98.0]
    turn = [87.31, 87.31, 110.0, 87.31, 98.0, 98.0, 123.47, 98.0]
    for index in range(8):
        start = index * bar
        line = turn if index % 4 == 3 else ostinato
        for step, freq in enumerate(line):
            note = tone(freq, 0.28, 0.17, 0.006, 0.09, harmonics=((2, 0.35), (3, 0.12)))
            add_wrapped(out, start + step * beat / 2, note)
        for at in (0, 2, 2.5):
            add_wrapped(out, start + at * beat, tone(95, 0.22, 0.42, 0.003, 0.06, end_freq=45))
        for at in (1, 3):
            add_wrapped(out, start + at * beat, noise(rng, 0.14, 0.45, 0.2, decay=0.035))
        for step in range(8):
            add_wrapped(out, start + step * beat / 2, noise(rng, 0.04, 0.9, 0.035, decay=0.01))
        if index % 2 == 0:
            name = "F" if index % 4 == 2 else "Am"
            for freq in CHORDS[name][1]:
                add_wrapped(out, start, pad(freq, 2 * bar + 1.2, 0.022))
        if index >= 4 and index % 2 == 1:  # a two-note warning
            for at, freq in ((0, 659.25), (1.5, 622.25)):
                add_wrapped(out, start + at * beat, tone(freq, 0.6, 0.05, 0.05, 0.25))
    return out


# File name, generator, seed and peak level (the shelter ambience stays well under the music).
TRACKS = [
    ("title", title_theme, 1987, 0.55),
    ("ambience", ambience, 1989, 0.22),
    ("combat", combat, 1991, 0.6),
]


def main():
    target = Path(sys.argv[1] if len(sys.argv) > 1 else "godot/audio")
    target.mkdir(parents=True, exist_ok=True)
    for name, make, seed, peak in TRACKS:
        write(target / f"{name}.wav", make(random.Random(seed)), peak)
    print(f"{len(TRACKS)} track(s) written in {target}")


if __name__ == "__main__":
    main()
