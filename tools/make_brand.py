#!/usr/bin/env python3
"""Original brand art of OpenShelter: emblem, wordmark, icons and boot splash (CC0).

Usage: python3 tools/make_brand.py [root]   (default: the repository)

Writes godot/icons/ (application icon, adaptive foreground, background and monochrome layers,
wordmark, boot splash) and store/icon_512.png. The emblem is a lit civil defence shelter under
a ruined skyline; the wordmark is a stencil alphabet drawn here (no font). Standard library
only, drawn with the rasterizer of `tools/art.py`; the output is reproducible.
"""

import math
import sys
from pathlib import Path

from art import Canvas

OUTLINE = (18, 14, 24)
CONCRETE = (226, 216, 196)
CONCRETE_SHADE = (172, 160, 146)
AMBER = (250, 191, 74)
GLOW_TOP = (255, 214, 112)
GLOW_LOW = (236, 122, 48)
FIGURE = (44, 26, 34)
BEACON = (255, 74, 58)
SKY = [(0.0, (20, 24, 52)), (0.42, (72, 52, 92)), (0.70, (222, 112, 70)), (0.76, (250, 164, 88))]
GROUND = (52, 32, 30)
GROUND_DEEP = (22, 15, 20)
RUIN = (52, 34, 58)
SPLASH_BACK = (14, 17, 30)  # TitleScreen.CURTAIN and project.godot


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def gradient(c, x, y, w, h, stops, steps=96):
    """Vertical gradient through `stops` (position 0 to 1, colour)."""
    for i in range(steps):
        t = i / (steps - 1)
        low, high = stops[0], stops[-1]
        for first, second in zip(stops, stops[1:]):
            if first[0] <= t <= second[0]:
                low, high = first, second
                break
        span = (high[0] - low[0]) or 1.0
        color = mix(low[1], high[1], min(1.0, max(0.0, (t - low[0]) / span)))
        c.rect(x, y + h * i / steps, w, h / steps + 1, color)


def arch(cx, top_y, radius, bottom, steps=24):
    """Points of a round-topped doorway of half width `radius`, springing at `top_y`."""
    points = [(cx - radius, bottom)]
    for i in range(steps + 1):
        angle = math.pi + math.pi * i / steps
        points.append((cx + radius * math.cos(angle), top_y + radius * math.sin(angle)))
    points.append((cx + radius, bottom))
    return points


def emblem(c, ox, oy, s, mono=None):
    """The shelter emblem in a 100 x 100 box at `(ox, oy)`, `s` pixels per unit.

    With `mono`, a flat one-colour version (themed icons)."""

    def p(points):
        return [(ox + x * s, oy + y * s) for x, y in points]

    def rect(x, y, w, h, color, radius=0):
        c.rect(ox + x * s, oy + y * s, w * s, h * s, color, radius=radius * s)

    def circle(x, y, r, color):
        c.circle(ox + x * s, oy + y * s, r * s, color)

    edge = mono or OUTLINE
    # Vent pipe and its beacon.
    rect(46.5, 6, 7, 16, edge, 1.5)
    rect(48, 7.5, 4, 14, mono or CONCRETE_SHADE)
    circle(50, 7, 5.6, edge)
    circle(50, 7, 3.8, mono or BEACON)
    # Concrete arch and its footing.
    c.polygon(p(arch(50, 52, 35.5, 86)), edge)
    rect(9, 81, 82, 11, edge, 3)
    c.polygon(p(arch(50, 52, 33, 84)), mono or CONCRETE)
    rect(11.5, 83.5, 77, 6, mono or CONCRETE_SHADE, 1.5)
    # The lit room.
    c.polygon(p(arch(50, 52, 24, 83.5)), edge)
    if mono:
        c.polygon(p(arch(50, 52, 22, 81.5)), (0, 0, 0), 0)
        clear(c, p(arch(50, 52, 22, 83.5)))
    else:
        inside = arch(50, 52, 22, 83.5)
        c.polygon(p(inside), GLOW_LOW)
        for radius, t in ((19, 0.3), (15, 0.6), (11, 0.85), (7, 1.0)):
            c.polygon(p(arch(50, 53, radius, 83.5)), mix(GLOW_LOW, GLOW_TOP, t))
        for x, y in ((36.6, 43), (50, 36.5), (63.4, 43)):  # segment joints of the arch
            angle = math.atan2(y - 52, x - 50)
            c.line(
                ox + (50 + 24 * math.cos(angle)) * s,
                oy + (52 + 24 * math.sin(angle)) * s,
                ox + (50 + 33 * math.cos(angle)) * s,
                oy + (52 + 33 * math.sin(angle)) * s,
                1.4 * s,
                CONCRETE_SHADE,
            )
    # Two residents standing in the doorway.
    figure = mono or FIGURE
    circle(44, 53.5, 6.6, figure)
    c.polygon(p([(37, 62), (40, 60), (48, 60), (51, 62), (50, 74), (38, 74)]), figure)
    rect(39, 73, 4.4, 11, figure)
    rect(45, 73, 4.4, 11, figure)
    circle(58.5, 64, 4.8, figure)
    c.polygon(p([(54, 70), (56, 68.6), (61, 68.6), (63.5, 70), (63, 77), (54.5, 77)]), figure)
    rect(55.2, 76, 2.8, 8, figure)
    rect(59.4, 76, 2.8, 8, figure)


def clear(c, points):
    """Makes the polygon `points` fully transparent (for the one-colour layer)."""
    from art import SCALE

    pts = [(x * SCALE, y * SCALE) for x, y in points]
    edges = list(zip(pts, pts[1:] + pts[:1]))
    for y in range(c.h):
        line = y + 0.5
        cuts = sorted(
            ax + (line - ay) * (bx - ax) / (by - ay)
            for (ax, ay), (bx, by) in edges
            if (ay <= line) != (by <= line)
        )
        for left, right in zip(cuts[::2], cuts[1::2]):
            a, b = max(0, round(left)), min(c.w, round(right))
            if b > a:
                c.rows[y][a * 4 : b * 4] = bytes(4 * (b - a))


def background(c, x, y, size):
    """Dusk over the ruins and the ground, in a square of `size` pixels."""
    horizon = y + size * 0.74
    gradient(c, x, y, size, size * 0.76, SKY)

    def p(points):
        return [(x + a * size, horizon + b * size) for a, b in points]

    # Broken tower blocks, a chimney and a pylon of 1987.
    c.polygon(p([(0.02, 0.01), (0.02, -0.2), (0.07, -0.17), (0.11, -0.24), (0.17, -0.22),
                 (0.17, 0.01)]), RUIN)
    c.polygon(p([(0.19, 0.01), (0.19, -0.1), (0.27, -0.13), (0.3, 0.01)]), RUIN)
    c.polygon(p([(0.72, 0.01), (0.75, -0.3), (0.78, -0.27), (0.8, -0.31), (0.83, 0.01)]), RUIN)
    c.polygon(p([(0.84, 0.01), (0.84, -0.15), (0.89, -0.15), (0.89, -0.19), (0.98, -0.16),
                 (0.98, 0.01)]), RUIN)
    for wx, wy in ((0.045, -0.13), (0.1, -0.16), (0.1, -0.08), (0.87, -0.1), (0.935, -0.08)):
        c.rect(x + wx * size, horizon + wy * size, size * 0.022, size * 0.032, (246, 160, 86))
    gradient(c, x, horizon, size, y + size - horizon, [(0.0, GROUND), (1.0, GROUND_DEEP)], 40)
    c.rect(x, horizon - size * 0.006, size, size * 0.016, (126, 84, 58))


# Stencil alphabet on a grid 10 wide and 16 high: polygons, with the bridges of a stencil left
# open between them.
def glyphs():
    g = 1.0  # bridge
    o_left = [(0, 3), (3, 0), (5 - g / 2, 0), (5 - g / 2, 3), (4, 3), (3, 4), (3, 12), (4, 13),
              (5 - g / 2, 13), (5 - g / 2, 16), (3, 16), (0, 13)]
    o_right = [(10 - x, y) for x, y in o_left]
    stem = [(0, 0), (3, 0), (3, 16), (0, 16)]

    def bowl(left):
        return [(left, 0), (8, 0), (10, 2), (10, 7.5), (8, 9.5), (left, 9.5), (left, 6.5),
                (7, 6.5), (7, 3), (left, 3)]

    def bar(x0, y0, x1, y1):
        return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]

    return {
        "O": [o_left, o_right],
        "P": [stem, bowl(3 + g)],
        "E": [stem, bar(3 + g, 0, 10, 3), bar(3 + g, 6.5, 8.5, 9.5), bar(3 + g, 13, 10, 16)],
        "N": [stem, bar(7, 0, 10, 16), [(3.4, 0), (5.7, 0), (6.6, 8.5), (6.6, 16), (4.3, 7.5), (3.4, 3)]],
        "S": [
            [(2.5, 0), (10, 0), (10, 3), (4, 3), (3, 4), (3, 6.5), (0, 6.5), (0, 2.5)],
            [(0, 6.5 + g * 0.6), (7.5, 6.5 + g * 0.6), (10, 9.5), (10, 13.5), (7.5, 16),
             (7, 16), (7, 10.1), (2.5, 10.1), (0, 8.8)],
            bar(0, 13, 7 - g, 16),
        ],
        "H": [stem, bar(7, 0, 10, 16), bar(3 + g * 0.8, 6.5, 7 - g * 0.8, 9.5)],
        "L": [stem, bar(3 + g, 13, 10, 16)],
        "T": [bar(0, 0, 10, 3), bar(3.5, 3 + g, 6.5, 16)],
        "R": [stem, bowl(3 + g), [(4.6, 9.5 + g * 0.5), (7.9, 9.5 + g * 0.5), (10, 16),
                                   (6.8, 16)]],
    }


WORD = "OPENSHELTER"
ADVANCE = 12.4


def wordmark_width(unit):
    return (len(WORD) * ADVANCE - (ADVANCE - 10)) * unit


def wordmark(c, ox, oy, unit, depth=0.9):
    """The word in stencil letters: a dark edge, a drop shadow, amber faces."""
    letters = glyphs()
    for dx, dy, color, alpha in (
        (depth, depth * 1.4, (0, 0, 0), 120),
        (-0.45, 0, OUTLINE, 255),
        (0.45, 0, OUTLINE, 255),
        (0, -0.45, OUTLINE, 255),
        (0, 0.6, OUTLINE, 255),
        (0, 0, AMBER, 255),
    ):
        for index, letter in enumerate(WORD):
            left = ox + index * ADVANCE * unit
            color_now = color
            if letter in "SHELTER" and index >= 4 and color == AMBER:
                color_now = CONCRETE
            for shape in letters[letter]:
                points = [(left + (x + dx) * unit, oy + (y + dy) * unit) for x, y in shape]
                c.polygon(points, color_now, alpha)


def save(path, canvas):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(canvas.png())


def app_icon(size, rounded):
    """The flat icon: background and emblem, as a launcher shows the adaptive one."""
    c = Canvas(size, size)
    # The launcher shows the central 72 dp of the 108 dp layers.
    full = size * 108 / 72
    background(c, (size - full) / 2, (size - full) / 2, full)
    s = full * 0.0064
    emblem(c, size / 2 - 50 * s, size / 2 - 50 * s, s)
    if rounded:
        round_corners(c, size * 0.18)
    return c


def round_corners(c, radius):
    from art import SCALE

    r = radius * SCALE
    for y in range(c.h):
        dy = max(0.0, r - y - 0.5, y + 0.5 - (c.h - r))
        if dy <= 0:
            continue
        cut = int(r - math.sqrt(max(0.0, r * r - dy * dy)))
        c.rows[y][: cut * 4] = bytes(cut * 4)
        c.rows[y][(c.w - cut) * 4 :] = bytes(cut * 4)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
    icons = root / "godot" / "icons"

    save(icons / "icon.png", app_icon(192, True))
    save(root / "store" / "icon_512.png", app_icon(512, False))

    back = Canvas(432, 432)
    background(back, 0, 0, 432)
    save(icons / "icon_background.png", back)

    scale = 432 * 0.0064
    front = Canvas(432, 432)
    emblem(front, 216 - 50 * scale, 216 - 50 * scale, scale)
    save(icons / "icon_foreground.png", front)

    mono = Canvas(432, 432)
    emblem(mono, 216 - 50 * scale, 216 - 50 * scale, scale, mono=(255, 255, 255))
    save(icons / "icon_monochrome.png", mono)

    unit = 5.5
    mark = Canvas(int(wordmark_width(unit)) + 16, int(16 * unit) + 20)
    wordmark(mark, 6, 5, unit)
    save(icons / "wordmark.png", mark)

    splash = Canvas(960, 540)
    splash.rect(0, 0, 960, 540, SPLASH_BACK)
    emblem(splash, 480 - 150, 60, 3.0)
    unit = 5.5
    wordmark(splash, 480 - wordmark_width(unit) / 2, 392, unit)
    save(icons / "splash.png", splash)
    print(f"brand art written in {icons} and {root / 'store'}")


if __name__ == "__main__":
    main()
