"""Room interiors of the `base` pack, one drawing per level (docs/ROADMAP.md R.56).

Level 1 is a makeshift shelter: bare block wall, bare bulb, equipment salvaged from what was
left. Level 2 is repaired and organised: painted wall, shaded lamps, real machines. Level 3 is
well equipped: clean panels, strip lights, tiled floor, more machines and small lights.

A room of several modules is one hall, not a stamp: module 0 and 2 show the main equipment of
the room, module 1 its annex, and a conduit runs along the whole wall from level 2.

Every module is 192 x 128 pixels; the floor line is at y = 114 and the name plate of the view
covers y = 13 to 35. Standard library only; the images are CC0 (see CREDITS.md).

The drawings say where their beds are (`_lie`): run this file to write them to
`godot/effects/room_beds.json`, with `--check` to fail if that file no longer matches.
"""

import json
import math
import pathlib
import sys

from art import DARK, METAL, METAL_DARK, STEEL, YELLOW, Canvas, shade

FLOOR = 114
INK = (18, 20, 28)
RUST = (150, 84, 48)
WOOD = (150, 98, 58)
PALE_WOOD = (176, 126, 76)
PAPER = (222, 214, 188)
WHITE = (236, 238, 232)
RED = (196, 66, 58)
GREEN = (90, 180, 96)
LEAF = (112, 196, 80)
BLUE = (70, 150, 214)
GLASS = (168, 214, 236)
SCREEN = (120, 232, 168)
WARM = (255, 232, 160)
ORANGE = (220, 132, 52)
CLOTH = ((86, 120, 160), (160, 82, 80), (100, 142, 104), (196, 156, 86))
#: Accent of each level: rusty, teal, gold.
TRIMS = ((138, 104, 82), (96, 188, 196), (250, 204, 70))


# Building blocks.


def box(c, x, y, w, h, color, radius=2, top=True):
    """Outlined block with a lighter top edge."""
    c.rect(x - 1, y - 1, w + 2, h + 2, INK, radius=radius + 1)
    c.rect(x, y, w, h, color, radius=radius)
    if top and h > 5:
        c.rect(x + 1, y, w - 2, 3, shade(color, 1.3), radius=1)


def pipe(c, x0, y0, x1, y1, color=METAL, width=6):
    c.line(x0, y0, x1, y1, width + 2, INK)
    c.line(x0, y0, x1, y1, width, color)
    if y0 == y1:
        c.rect(min(x0, x1), y0 - width / 2 + 1, abs(x1 - x0), 1.5, shade(color, 1.35))


def lamp_dot(c, x, y, color, radius=2.5):
    c.circle(x, y, radius * 2.4, color, 55)
    c.circle(x, y, radius, color)


def crate(c, x, y, size, color=PALE_WOOD):
    box(c, x, y, size, size, color)
    c.line(x + 2, y + 2, x + size - 2, y + size - 2, 2, shade(color, 0.65))
    c.line(x + size - 2, y + 2, x + 2, y + size - 2, 2, shade(color, 0.65))
    c.rect(x, y + size - 4, size, 4, shade(color, 0.7))


def barrel(c, x, y, w, h, color):
    box(c, x, y, w, h, color, radius=5)
    for at in (0.25, 0.72):
        c.rect(x, y + h * at, w, 3, shade(color, 0.6))
    c.rect(x + w * 0.18, y + 3, 3, h - 6, shade(color, 1.25), 160)


def sack(c, x, y, w=20, h=20, color=(168, 142, 100)):
    c.ellipse(x + w / 2, y + h * 0.62, w / 2 + 1, h * 0.4 + 1, INK)
    c.ellipse(x + w / 2, y + h * 0.62, w / 2, h * 0.4, color)
    c.polygon([(x + 5, y + h * 0.4), (x + w / 2 - 3, y), (x + w / 2 + 4, y + 2),
               (x + w - 5, y + h * 0.4)], color)
    c.line(x + w / 2 - 4, y + h * 0.2, x + w / 2 + 4, y + h * 0.2, 2, shade(color, 0.6))


def table(c, x, y, w, color=WOOD):
    """Table whose top is at `y`, standing on the floor."""
    for leg in (x + 4, x + w - 9):
        c.rect(leg - 1, y + 5, 7, FLOOR - y - 5, INK)
        c.rect(leg, y + 5, 5, FLOOR - y - 5, shade(color, 0.75))
    box(c, x, y, w, 6, color)


def plank(c, x, y, w, color=WOOD):
    box(c, x, y, w, 4, color)


def stool(c, x, y=100, color=WOOD):
    for dx in (1, 13):
        c.line(x + 8, y + 2, x + dx, FLOOR - 1, 3, shade(color, 0.7))
    box(c, x, y, 16, 5, color)


def jars(c, x, y, count, colors=(RED, GREEN, YELLOW, BLUE), step=12):
    """Jars standing on the shelf whose top is at `y`."""
    for i in range(count):
        left = x + i * step
        box(c, left, y - 13, 8, 12, colors[i % len(colors)], radius=3)
        c.rect(left + 1, y - 16, 6, 3, METAL)


def gauge(c, x, y, radius=7, needle=0.7):
    c.circle(x, y, radius + 2, INK)
    c.circle(x, y, radius, WHITE)
    angle = math.pi * (1.0 + needle)
    c.line(x, y, x + radius * 0.8 * math.cos(angle), y + radius * 0.8 * math.sin(angle), 2, RED)


def screen(c, x, y, w, h, color=SCREEN, wave=True):
    box(c, x, y, w, h, (54, 62, 78), radius=3, top=False)
    c.rect(x + 3, y + 3, w - 6, h - 6, shade(color, 0.28))
    c.rect(x + 3, y + 3, w - 6, h - 6, color, 40)
    if not wave:
        return
    step = (w - 8) / 5
    points = [y + h * f for f in (0.55, 0.55, 0.25, 0.75, 0.5, 0.5)]
    for i in range(5):
        c.line(x + 4 + i * step, points[i], x + 4 + (i + 1) * step, points[i + 1], 1.6, color)


def cable(c, points, color=(44, 40, 44), width=3):
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        c.line(x0, y0, x1, y1, width, color)


def poster(c, x, y, w, h, color, mark=None):
    c.rect(x - 1, y - 1, w + 2, h + 2, INK)
    c.rect(x, y, w, h, PAPER)
    c.rect(x + 3, y + 3, w - 6, h * 0.5, color)
    for at in (0.68, 0.82):
        c.rect(x + 4, y + h * at, w - 8, 2, shade(PAPER, 0.55))
    if mark:
        c.circle(x + w / 2, y + 3 + h * 0.25, 3, mark)


def plant(c, x, y=FLOOR, size=1.0):
    box(c, x - 7, y - 12, 14, 12, (170, 92, 60), radius=2)
    for dx, dy in ((0, -22), (-7, -17), (7, -17)):
        c.ellipse(x + dx * size, y + dy * size, 5 * size, 8 * size, (86, 156, 78))
        c.ellipse(x + dx * size - 1, y + dy * size - 2, 2.5 * size, 4 * size, LEAF)


def locker(c, x, y, w, color):
    box(c, x, y, w, FLOOR - y, color)
    c.rect(x + w / 2, y + 2, 1.5, FLOOR - y - 4, INK)
    for dx in (w / 2 - 6, w / 2 + 4):
        c.rect(x + dx, y + (FLOOR - y) * 0.5, 2, 7, YELLOW)
    for i in range(3):
        c.rect(x + 3, y + 6 + i * 4, w / 2 - 6, 1.5, shade(color, 0.6))


def bench_tool(c, x, y, color=STEEL):
    """A hanging wrench on a pegboard."""
    c.line(x, y, x, y + 16, 3.5, color)
    c.circle(x, y, 4.5, color)
    c.circle(x, y - 2, 2, INK)


def cabinet(c, x, y, w, level, mark=GREEN):
    box(c, x, y, w, 34, WHITE, radius=3)
    c.rect(x + w / 2 - 1, y + 2, 1.5, 30, METAL)
    cx, cy = x + w / 2, y + 17
    c.rect(cx - 4, cy - 11, 8, 22, mark)
    c.rect(cx - 11, cy - 4, 22, 8, mark)
    if level > 2:
        plank(c, x - 2, y + 40, w + 4, METAL)
        jars(c, x + 2, y + 40, int(w // 13), (WHITE, GLASS, ORANGE))


def floor_cable(c, x0, x1, y=FLOOR - 2):
    cable(c, [(x0, y), (x0 + (x1 - x0) * 0.33, y - 5), (x0 + (x1 - x0) * 0.66, y), (x1, y - 2)])


# Shells.


def shell(c, wall, level, themed):
    """Back wall, ceiling, floor and side walls, richer at each level."""
    width = c.width
    base = wall
    if level == 1:
        grey = sum(wall) // 3
        base = tuple(round((w * 0.55 + grey * 0.45) * 0.80) for w in wall)
    elif level == 3:
        base = shade(wall, 1.14)
    c.rect(0, 0, width, 128, base)
    if level == 1:
        _blocks(c, base, themed)
    elif level == 2:
        for x in range(0, width, 48):
            c.rect(x, 12, 2, FLOOR - 12, shade(base, 0.86))
        c.rect(0, 74, width, FLOOR - 74, shade(base, 0.78))
        c.rect(0, 72, width, 4, TRIMS[1])
        for x in range(12, width, 48):
            c.circle(x, 82, 1.6, shade(base, 1.35))
    else:
        for x in range(0, width, 48):
            c.rect(x + 3, 16, 42, 50, shade(base, 1.09), radius=3)
            c.rect(x + 3, 62, 42, 4, shade(base, 0.9))
        c.rect(0, 74, width, FLOOR - 74, shade(base, 0.72))
        for x in range(0, width, 24):
            c.rect(x + 11, 78, 2, FLOOR - 80, shade(base, 0.62))
        c.rect(0, 71, width, 5, TRIMS[2])
        c.rect(0, 76, width, 2, shade(TRIMS[2], 0.55))
    _floor(c, level)
    c.rect(0, 0, width, 9, DARK)
    c.rect(0, 9, width, 3, TRIMS[level - 1])
    if level >= 2:
        # One conduit along the whole hall, held by brackets.
        pipe(c, 0, 39 if level == 2 else 40, width, 39 if level == 2 else 40,
             shade(base, 1.45), 3)
        for x in range(24, width, 64):
            c.rect(x, 36, 4, 7, METAL_DARK)
    for x in (0, width - 6):
        c.rect(x, 0, 6, 128, (44, 50, 62))
        c.rect(x + 2, 0, 2, 128, (84, 94, 112))
        if level == 3:
            for y in range(20, 112, 14):
                c.rect(x + 1, y, 4, 7, YELLOW if (y // 14) % 2 else INK)


def _blocks(c, base, themed):
    """Bare block wall with cracks, stains and a rusty patch."""
    width = c.width
    mortar = shade(base, 0.72)
    for row, y in enumerate(range(12, FLOOR, 17)):
        c.rect(0, y, width, 2, mortar)
        for x in range((row % 2) * 18, width, 36):
            c.rect(x, y, 2, 17, mortar)
    if themed:
        return
    for x in range(0, width, 192):
        c.ellipse(x + 162, 52, 17, 11, shade(base, 0.8), 150)
        c.ellipse(x + 44, 96, 24, 13, (96, 70, 50), 60)
        cable(c, [(x + 120, 12), (x + 125, 28), (x + 117, 40), (x + 123, 55)], shade(base, 0.5), 1.6)
        c.polygon([(x + 12, 44), (x + 38, 40), (x + 40, 60), (x + 14, 62)], (116, 96, 80))
        for px, py in ((15, 46), (35, 43), (37, 57), (17, 59)):
            c.circle(x + px, py, 1.5, INK)


def _floor(c, level):
    width = c.width
    if level == 1:
        c.rect(0, FLOOR, width, 14, (70, 64, 60))
        c.rect(0, FLOOR, width, 2, (112, 102, 94))
        for x in range(9, width, 37):
            c.polygon([(x, FLOOR + 5), (x + 7, FLOOR + 3), (x + 9, FLOOR + 8)], (102, 90, 78))
            c.circle(x + 20, FLOOR + 10, 1.5, (44, 40, 38))
        return
    c.rect(0, FLOOR, width, 14, (58, 62, 72))
    c.rect(0, FLOOR, width, 3, (122, 132, 148))
    if level == 2:
        for x in range(6, width, 24):
            c.rect(x, FLOOR + 6, 12, 3, (40, 44, 52))
        return
    for x in range(0, width, 16):
        for row in range(2):
            light = (x // 16 + row) % 2
            c.rect(x, FLOOR + 3 + row * 6, 16, 6, (150, 156, 166) if light else (70, 76, 90))


def lamp(c, x, level):
    """Ceiling lamp of one module: bare bulb, enamel shade, then twin tubes."""
    if level == 1:
        c.polygon([(x - 5, 20), (x + 5, 20), (x + 30, FLOOR), (x - 30, FLOOR)], WARM, 16)
        cable(c, [(x, 9), (x + 2, 16), (x, 20)], INK, 1.6)
        c.circle(x, 22, 8, WARM, 70)
        c.circle(x, 22, 4, (255, 226, 140))
    elif level == 2:
        c.polygon([(x - 8, 20), (x + 8, 20), (x + 46, FLOOR), (x - 46, FLOOR)], WARM, 28)
        c.rect(x - 1, 9, 2, 8, DARK)
        c.polygon([(x - 12, 22), (x - 5, 14), (x + 5, 14), (x + 12, 22)], (70, 130, 138))
        c.rect(x - 8, 21, 16, 4, (255, 244, 200), radius=2)
    else:
        c.polygon([(x - 38, 18), (x + 38, 18), (x + 72, FLOOR), (x - 72, FLOOR)],
                  (255, 246, 214), 28)
        box(c, x - 42, 13, 84, 6, (208, 214, 222), top=False)
        for dy in (14.5, 17):
            c.rect(x - 38, dy, 76, 1.5, (255, 252, 225))
        c.ellipse(x, 18, 52, 7, WARM, 50)


# Rooms: a main composition and an annex per room, `L` being the level.


def generator(c, x, L):
    if L == 1:
        box(c, x + 24, 102, 96, 10, PALE_WOOD)
        box(c, x + 34, 74, 46, 28, RUST, radius=7)
        for i in range(4):
            c.rect(x + 40 + i * 10, 66, 6, 10, METAL_DARK)
        box(c, x + 92, 84, 24, 18, METAL_DARK, radius=8)
        c.circle(x + 82, 90, 9, INK)
        c.circle(x + 82, 90, 4, METAL)
        cable(c, [(x + 82, 81), (x + 100, 84)])
        cable(c, [(x + 82, 99), (x + 100, 101)])
        barrel(c, x + 140, 78, 26, 34, (120, 92, 60))
        box(c, x + 170, 96, 12, 16, RED)
        floor_cable(c, x + 116, x + 140)
        return
    box(c, x + 20, 104, 108, 8, (90, 96, 108))
    box(c, x + 24, 66, 100, 38, METAL_DARK, radius=12)
    for i in range(5):
        c.rect(x + 36 + i * 16, 70, 8, 30, ORANGE, radius=3)
        c.rect(x + 36 + i * 16, 70, 3, 30, (248, 178, 96))
    pipe(c, x + 50, 66, x + 50, 12, METAL, 9)
    pipe(c, x + 124, 82, x + 142, 82, METAL, 7)
    box(c, x + 142, 58, 40, 56, (62, 72, 90), radius=4)
    gauge(c, x + 153, 70)
    gauge(c, x + 171, 70, needle=0.4)
    for i in range(3):
        lamp_dot(c, x + 150 + i * 12, 86, (GREEN, YELLOW, RED)[i])
    for y in (96, 104):
        c.rect(x + 148, y, 28, 3, INK)
    if L == 3:
        box(c, x + 66, 46, 52, 20, (78, 90, 110), radius=5)
        for i in range(5):
            c.rect(x + 72 + i * 9, 50, 5, 12, (90, 220, 250))
        c.ellipse(x + 92, 56, 34, 14, (90, 220, 250), 40)
        pipe(c, x + 92, 46, x + 160, 46, ORANGE, 4)
        pipe(c, x + 160, 46, x + 160, 58, ORANGE, 4)
        for i in range(10):
            c.polygon([(x + 22 + i * 11, 106), (x + 28 + i * 11, 106), (x + 22 + i * 11, 112),
                       (x + 16 + i * 11, 112)], YELLOW)


def generator_side(c, x, L):
    if L == 1:
        for i, color in enumerate(((120, 92, 60), RUST, (92, 104, 84))):
            barrel(c, x + 22 + i * 30, 82, 24, 30, color)
        barrel(c, x + 37, 56, 24, 26, RUST)
        crate(c, x + 130, 90, 22)
        cable(c, [(x + 120, 40), (x + 150, 60), (x + 186, 52)])
        return
    for i in range(3):
        left = x + 24 + i * 34
        box(c, left, 56, 28, 58, (74, 86, 104), radius=3)
        gauge(c, left + 14, 70, 6, 0.3 + i * 0.2)
        for j in range(3 if L == 3 else 2):
            lamp_dot(c, left + 6 + j * 8, 86, (GREEN, YELLOW, GREEN)[j], 2)
        c.rect(left + 9, 94, 10, 12, INK)
        c.rect(left + 12, 96 if i % 2 else 100, 4, 6, RED)
    if L == 3:
        screen(c, x + 130, 58, 50, 30)
        box(c, x + 134, 96, 42, 18, METAL_DARK)
        for i in range(6):
            c.rect(x + 138 + i * 6, 99, 4, 4, YELLOW if i % 2 else STEEL)


def water_plant(c, x, L):
    if L == 1:
        barrel(c, x + 30, 70, 34, 42, (86, 112, 128))
        barrel(c, x + 76, 80, 28, 32, RUST)
        c.rect(x + 34, 70, 26, 6, BLUE)
        pipe(c, x + 122, 112, x + 122, 72, METAL_DARK, 7)
        c.line(x + 122, 76, x + 144, 62, 5, RUST)
        pipe(c, x + 122, 88, x + 104, 88, (60, 70, 60), 4)
        for i, left in enumerate((136, 160)):
            box(c, x + left, 98, 17, 14, (110, 122, 138), radius=3)
            c.rect(x + left + 2, 99, 13, 3, BLUE if i == 0 else INK)
        c.ellipse(x + 104, 113, 16, 2.5, BLUE, 190)
        return
    tanks = 2 if L == 2 else 3
    for i in range(tanks):
        left = x + 16 + i * 40
        box(c, left, 42, 32, 70, (86, 102, 124), radius=13)
        c.rect(left + 6, 52, 20, 52, (24, 48, 76), radius=6)
        top = 78 - i * 8 - L * 3
        c.rect(left + 6, top, 20, 104 - top, BLUE, radius=5)
        c.rect(left + 6, top, 20, 3, (170, 226, 250))
        c.circle(left + 13, top + 14, 2.5, (200, 240, 255))
        pipe(c, left + 16, 42, left + 16, 30, METAL, 5)
    pipe(c, x + 32, 40, x + 16 + tanks * 40 + 20, 40, METAL, 6)
    right = x + (112 if L == 2 else 144)
    if L == 2:
        pipe(c, right + 30, 40, right + 30, FLOOR - 2, METAL, 8)
        c.circle(right + 30, 72, 13, INK)
        c.circle(right + 30, 72, 11, RED)
        c.circle(right + 30, 72, 4, INK)
        gauge(c, right + 30, 96)
        box(c, right + 48, 92, 20, 22, METAL_DARK)
        return
    box(c, right - 4, 72, 40, 40, (60, 72, 92), radius=6)
    gauge(c, right + 8, 84)
    lamp_dot(c, right + 27, 80, SCREEN)
    c.circle(right + 16, 101, 8, INK)
    c.circle(right + 16, 101, 5, BLUE)
    screen(c, right - 2, 46, 36, 22, (120, 210, 255))
    for i in range(9):
        c.rect(x + 20 + i * 14, 112, 8, 2, INK)


def water_plant_side(c, x, L):
    if L == 1:
        for i in range(3):
            barrel(c, x + 30 + i * 34, 84, 26, 28, (86, 112, 128) if i != 1 else (96, 86, 70))
        pipe(c, x + 40, 72, x + 150, 66, (60, 70, 60), 4)
        box(c, x + 140, 80, 34, 8, PALE_WOOD)
        sack(c, x + 145, 60, 22, 20, (206, 198, 170))
        return
    count = 2 if L == 2 else 4
    for i in range(count):
        left = x + 22 + i * 30
        box(c, left, 52, 20, 52, GLASS, radius=9)
        for j, color in enumerate(((208, 180, 120), (60, 70, 84), WHITE)):
            c.rect(left + 2, 66 + j * 11, 16, 10, color)
        pipe(c, left + 10, 52, left + 10, 44, METAL, 4)
        pipe(c, left + 10, 104, left + 10, 112, METAL, 4)
    pipe(c, x + 32, 44, x + 22 + (count - 1) * 30 + 10, 44, METAL, 5)
    box(c, x + 146, 84, 36, 28, BLUE, radius=7)
    c.rect(x + 149, 88, 30, 4, (170, 226, 250))
    if L == 3:
        box(c, x + 150, 50, 28, 26, (60, 72, 92))
        c.ellipse(x + 164, 63, 9, 9, (160, 120, 255), 90)
        lamp_dot(c, x + 164, 63, (196, 170, 255), 4)


def kitchen(c, x, L):
    if L == 1:
        barrel(c, x + 36, 82, 36, 30, (84, 70, 62))
        c.rect(x + 46, 98, 16, 10, INK)
        for dx, color in ((50, ORANGE), (56, YELLOW), (59, RED)):
            c.polygon([(x + dx - 4, 108), (x + dx, 96), (x + dx + 4, 108)], color)
        c.ellipse(x + 54, 78, 20, 10, INK)
        box(c, x + 36, 66, 36, 14, METAL_DARK, radius=6)
        for i, dx in enumerate((48, 58, 52)):
            c.circle(x + dx, 58 - i * 7, 4 + i, WHITE, 70)
        crate(c, x + 100, 90, 24)
        box(c, x + 96, 86, 34, 5, PALE_WOOD)
        jars(c, x + 100, 86, 2, (METAL, RUST))
        sack(c, x + 142, 88, 24, 24)
        sack(c, x + 162, 94, 20, 20, (150, 124, 90))
        return
    c.polygon([(x + 24, 52), (x + 82, 52), (x + 68, 40), (x + 38, 40)], METAL)
    c.rect(x + 46, 12, 14, 28, METAL_DARK)
    box(c, x + 12, 84, 116, 30, WOOD if L == 2 else (150, 160, 172), radius=3)
    box(c, x + 10, 80, 120, 5, (214, 206, 192) if L == 2 else STEEL)
    for i in range(3):
        box(c, x + 18 + i * 37, 92, 30, 18, shade(WOOD, 0.85) if L == 2 else (110, 122, 138), 3)
        c.rect(x + 28 + i * 37, 96, 10, 2, YELLOW)
    box(c, x + 36, 66, 32, 14, (76, 84, 98), radius=5)
    c.rect(x + 34, 64, 36, 4, METAL, radius=2)
    for i, dx in enumerate((46, 56, 50)):
        c.circle(x + dx, 58 - i * 4, 3 + i, WHITE, 80)
    if L == 2:
        plank(c, x + 88, 62, 44)
        jars(c, x + 91, 62, 3, step=11)
        box(c, x + 140, 66, 38, 48, (196, 206, 216), radius=5)
        c.rect(x + 140, 84, 38, 2, METAL_DARK)
        c.rect(x + 170, 70, 3, 10, METAL_DARK)
        return
    box(c, x + 138, 48, 44, 66, (214, 224, 232), radius=5)
    c.rect(x + 138, 76, 44, 2, METAL_DARK)
    c.rect(x + 174, 56, 3, 14, METAL_DARK)
    c.rect(x + 174, 84, 3, 18, METAL_DARK)
    lamp_dot(c, x + 150, 58, SCREEN, 2)
    pipe(c, x + 76, 48, x + 130, 48, STEEL, 2)
    for i, color in enumerate((ORANGE, STEEL, RUST)):
        left = x + 84 + i * 18
        c.line(left, 48, left, 55, 1.5, INK)
        c.circle(left, 60, 6, color)
    box(c, x + 82, 66, 22, 14, STEEL, radius=4)


def kitchen_side(c, x, L):
    if L == 1:
        table(c, x + 44, 90, 90, PALE_WOOD)
        for dx in (58, 86, 112):
            c.ellipse(x + dx, 88, 8, 3, METAL)
        stool(c, x + 22)
        stool(c, x + 142)
        cable(c, [(x + 20, 44), (x + 96, 52), (x + 170, 44)], METAL_DARK, 1.6)
        for dx in (50, 96, 142):
            c.ellipse(x + dx, 58, 5, 9, (150, 130, 90))
        return
    table(c, x + 40, 88, 108, WOOD if L == 2 else STEEL)
    for dx, color in ((56, RED), (96, GREEN), (130, ORANGE)):
        c.ellipse(x + dx, 86, 10, 3.5, WHITE)
        c.circle(x + dx - 2, 83, 3, color)
        c.circle(x + dx + 3, 84, 3, shade(color, 0.8))
    for left in (16, 154):
        box(c, x + left, 96, 20, 5, RED)
        c.rect(x + left + 8, 101, 4, 13, METAL_DARK)
    for row in range(1 if L == 2 else 2):
        plank(c, x + 24, 58 + row * 18, 60)
        jars(c, x + 28, 58 + row * 18, 5)
    poster(c, x + 112, 44, 30, 26, GREEN, YELLOW)
    if L == 3:
        box(c, x + 150, 46, 30, 30, STEEL, radius=4)
        c.circle(x + 165, 61, 9, INK)
        c.circle(x + 165, 61, 6, ORANGE)


def _lie(c, pillow_x, mattress_top):
    """Notes a bed for the residents (`BedSpots`): `pillow_x` is the middle of its pillow. A
    sleeper lies with its place 21 pixels right of it, its back on the mattress."""
    c.beds.append([pillow_x + 21, mattress_top + 4])


def _bunk(c, x, y, cloth, curtain=False):
    box(c, x + 2, y + 5, 78, 5, METAL)
    box(c, x + 5, y - 3, 72, 8, WHITE, radius=3)
    box(c, x + 30, y - 5, 48, 10, cloth, radius=4)
    box(c, x + 8, y - 8, 20, 8, (246, 246, 240), radius=3)
    _lie(c, x + 18, y - 3)
    if curtain:
        c.rect(x + 60, y - 22, 20, 18, shade(cloth, 1.2), 230)
        c.rect(x + 66, y - 22, 2, 18, shade(cloth, 0.8))


def dormitory(c, x, L):
    if L == 1:
        for i, left in enumerate((14, 104)):
            for j in range(5):
                box(c, x + left + j * 15, 106, 12, 6, PALE_WOOD, top=False)
            box(c, x + left - 2, 98, 74, 8, (150, 134, 112), radius=4)
            box(c, x + left + 22, 96, 48, 9, CLOTH[i * 2 + 1], radius=4)
            sack(c, x + left, 88, 20, 14, (190, 182, 160))
            _lie(c, x + left + 10, 98)
            c.rect(x + left + 40, 98, 9, 6, CLOTH[3])
        crate(c, x + 158, 92, 20)
        c.rect(x + 166, 82, 4, 10, WHITE)
        lamp_dot(c, x + 168, 79, ORANGE, 2)
        cable(c, [(x + 10, 46), (x + 100, 56)], METAL_DARK, 1.6)
        box(c, x + 36, 52, 18, 20, CLOTH[0])
        box(c, x + 62, 54, 14, 14, CLOTH[2])
        return
    for post in (14, 91):
        c.rect(x + post - 1, 45, 7, 69, INK)
        c.rect(x + post, 46, 5, 68, METAL_DARK)
    for i, y in enumerate((64, 98)):
        _bunk(c, x + 13, y, CLOTH[(i + L) % 4], L == 3)
    for y in range(72, 98, 8):
        c.rect(x + 98, y, 10, 3, METAL)
    locker(c, x + 140, 58 if L == 2 else 48, 38, (96, 114, 134) if L == 2 else (128, 92, 70))
    if L == 2:
        box(c, x + 114, 98, 18, 14, WOOD)
        lamp_dot(c, x + 123, 92, WARM, 3)
        poster(c, x + 108, 50, 24, 26, (96, 170, 200))
        return
    box(c, x + 112, 96, 22, 18, WOOD)
    c.polygon([(x + 116, 88), (x + 130, 88), (x + 127, 80), (x + 119, 80)], ORANGE)
    c.line(x + 123, 88, x + 123, 96, 2, METAL)
    c.circle(x + 123, 86, 13, WARM, 50)
    poster(c, x + 106, 46, 28, 30, (96, 170, 200), YELLOW)
    for y in (50, 84):
        lamp_dot(c, x + 24, y, WARM, 2.5)
    c.ellipse(x + 100, 113, 40, 3, CLOTH[1])
    plant(c, x + 184, FLOOR, 0.8)


def dormitory_side(c, x, L):
    if L == 1:
        box(c, x + 40, 96, 84, 16, (124, 104, 88), radius=6)
        box(c, x + 52, 92, 56, 9, CLOTH[2], radius=4)
        sack(c, x + 42, 86, 20, 14, (190, 182, 160))
        _lie(c, x + 52, 96)
        barrel(c, x + 140, 86, 24, 26, RUST)
        c.rect(x + 145, 82, 14, 5, ORANGE)
        for dx, h in ((148, 12), (154, 16)):
            c.polygon([(x + dx - 4, 84), (x + dx, 84 - h), (x + dx + 4, 84)], YELLOW)
        sack(c, x + 14, 92, 22, 22)
        return
    for post in (20, 97):
        c.rect(x + post, 46, 5, 68, METAL_DARK)
    for i, y in enumerate((64, 98)):
        _bunk(c, x + 19, y, CLOTH[(i + L + 2) % 4], L == 3)
    if L == 2:
        locker(c, x + 124, 62, 44, (96, 114, 134))
        return
    box(c, x + 116, 46, 62, 30, (126, 176, 206), radius=3)
    c.polygon([(x + 120, 74), (x + 138, 56), (x + 152, 68), (x + 164, 58), (x + 174, 74)],
              (84, 130, 90))
    c.circle(x + 166, 53, 4, YELLOW)
    c.rect(x + 146, 46, 3, 30, WOOD)
    box(c, x + 116, 92, 60, 22, CLOTH[1], radius=8)
    box(c, x + 122, 100, 48, 8, shade(CLOTH[1], 1.25), radius=4)


def _rack(c, left, top, width, boxes, labels):
    for post in (left, left + width - 4):
        c.rect(post - 1, top, 6, FLOOR - top, INK)
        c.rect(post, top, 4, FLOOR - top, METAL_DARK)
    shelves = [y for y in (56, 83, 112) if y - 22 >= top - 4]
    for i, y in enumerate(shelves):
        plank(c, left, y, width, METAL)
        for j in range(boxes):
            size = 17 + ((i + j) % 2) * 3
            bx = left + 7 + j * (width - 12) // boxes
            if labels:
                box(c, bx, y - size, size, size - 1, (PALE_WOOD, (110, 132, 110), METAL)[(i + j) % 3])
                c.rect(bx + 4, y - size + 5, size - 8, 5, PAPER)
            else:
                crate(c, bx, y - size, size - 1)


def storage(c, x, L):
    if L == 1:
        crate(c, x + 22, 84, 28)
        crate(c, x + 52, 90, 22, WOOD)
        crate(c, x + 28, 62, 20, WOOD)
        sack(c, x + 78, 88, 28, 24)
        sack(c, x + 100, 94, 22, 20, (150, 124, 90))
        sack(c, x + 86, 72, 24, 20)
        barrel(c, x + 132, 78, 28, 34, RUST)
        crate(c, x + 164, 94, 18)
        return
    if L == 2:
        _rack(c, x + 14, 46, 78, 3, False)
        _rack(c, x + 102, 62, 74, 2, False)
        return
    _rack(c, x + 12, 42, 82, 3, True)
    _rack(c, x + 100, 42, 82, 3, True)
    for i in range(3):
        lamp_dot(c, x + 24 + i * 12, 44, (GREEN, YELLOW, GREEN)[i], 1.8)


def storage_side(c, x, L):
    if L == 1:
        box(c, x + 30, 106, 80, 6, PALE_WOOD)
        for i in range(3):
            sack(c, x + 34 + i * 24, 86, 26, 22)
        sack(c, x + 46, 70, 26, 20)
        crate(c, x + 128, 86, 26, WOOD)
        crate(c, x + 136, 66, 18)
        c.line(x + 166, 112, x + 176, 56, 3, WOOD)
        return
    for i in range(3):
        barrel(c, x + 20 + i * 30, 82, 24, 30, ((86, 112, 128), RUST, (92, 120, 92))[i])
    if L == 2:
        for i in range(2):
            barrel(c, x + 35 + i * 30, 52, 24, 28, (92, 120, 92))
        crate(c, x + 126, 82, 30)
        crate(c, x + 158, 92, 22)
        return
    _rack(c, x + 114, 42, 68, 2, True)
    for i in range(2):
        barrel(c, x + 35 + i * 30, 52, 24, 28, (180, 150, 70))
        c.circle(x + 47 + i * 30, 66, 5, INK)
    box(c, x + 40, 44, 40, 6, PAPER)


def entrance(c, x, L):
    if L == 1:
        box(c, x + 44, 42, 86, 72, (112, 86, 70), radius=3)
        for y in (48, 70, 92):
            box(c, x + 40, y, 94, 9, PALE_WOOD)
            for dx in (46, 126):
                c.circle(x + dx, y + 5, 2, INK)
        c.line(x + 46, 110, x + 126, 46, 7, WOOD)
        for i in range(3):
            sack(c, x + 10 + i * 12, 100 - (i % 2) * 2, 22, 15, (150, 136, 104))
            sack(c, x + 132 + i * 14, 99, 22, 15, (150, 136, 104))
        box(c, x + 156, 58, 22, 22, METAL_DARK)
        lamp_dot(c, x + 167, 66, ORANGE, 3)
        return
    box(c, x + 30, 40, 112, 74, DARK, radius=6)
    for i in range(12 if L == 3 else 0):
        left = x + 30 + i * 10
        c.polygon([(left + 2, 41), (left + 9, 41), (left + 3, 49), (left - 2, 49)], YELLOW)
    box(c, x + 38, 50, 96, 64, METAL_DARK)
    for i in range(2):
        left = x + 40 + i * 48
        box(c, left, 52, 44, 62, METAL if L == 2 else STEEL)
        for y in (60, 86, 104):
            c.rect(left + 4, y, 36, 5, METAL_DARK, radius=2)
    c.circle(x + 86, 80, 17, INK)
    c.circle(x + 86, 80, 13, RED)
    c.circle(x + 86, 80, 8, INK)
    for angle in range(0, 180, 60):
        dx, dy = 12 * math.cos(math.radians(angle)), 12 * math.sin(math.radians(angle))
        c.line(x + 86 - dx, 80 - dy, x + 86 + dx, 80 + dy, 3, RED)
    box(c, x + 152, 60, 24, 30, (52, 62, 78), radius=4)
    lamp_dot(c, x + 164, 69, SCREEN if L == 3 else ORANGE, 3.5)
    for y in (79, 84):
        c.rect(x + 158, y, 12, 3, METAL)
    if L == 2:
        crate(c, x + 6, 92, 20)
        return
    screen(c, x + 146, 40, 34, 17, SCREEN, False)
    c.rect(x + 150, 44, 12, 9, SCREEN, 160)
    box(c, x + 150, 96, 30, 18, METAL_DARK)
    for i in range(4):
        c.rect(x + 154 + i * 6, 99, 4, 4, YELLOW if i % 2 else RED)
    box(c, x + 8, 44, 14, 9, INK)
    c.circle(x + 24, 49, 4, RED)
    locker(c, x + 8, 66, 18, (110, 130, 96))


def _bed(c, x, y, blanket):
    box(c, x, y + 6, 72, 6, METAL)
    for post in (x + 2, x + 66):
        c.rect(post, y + 12, 4, FLOOR - y - 12, METAL_DARK)
    box(c, x + 2, y - 3, 68, 9, WHITE, radius=4)
    box(c, x + 30, y - 5, 40, 11, blanket, radius=4)
    box(c, x + 4, y - 9, 18, 8, (250, 250, 246), radius=4)


def infirmary(c, x, L):
    if L == 1:
        box(c, x + 22, 100, 72, 6, (120, 124, 96))
        for post in (26, 86):
            c.line(x + post, 106, x + post + 6, 114, 3, METAL_DARK)
            c.line(x + post + 6, 106, x + post, 114, 3, METAL_DARK)
        box(c, x + 40, 94, 50, 7, (130, 120, 104), radius=3)
        sack(c, x + 22, 88, 20, 13, (200, 196, 180))
        crate(c, x + 112, 92, 22)
        jars(c, x + 113, 92, 2, (ORANGE, GLASS))
        box(c, x + 150, 98, 18, 14, (110, 122, 138), radius=3)
        box(c, x + 128, 50, 32, 28, (170, 164, 150))
        c.rect(x + 141, 55, 6, 18, RED)
        c.rect(x + 135, 61, 18, 6, RED)
        return
    _bed(c, x + 14, 94, (110, 190, 180))
    c.line(x + 96, 46, x + 96, FLOOR, 3, METAL)
    box(c, x + 88, 46, 16, 20, (196, 226, 236), radius=5)
    c.rect(x + 88, 56, 16, 10, (214, 92, 88), radius=4)
    cable(c, [(x + 96, 66), (x + 84, 78), (x + 66, 90)], RED, 1.4)
    cabinet(c, x + 132 if L == 2 else x + 138, 50, 44 if L == 2 else 42, L)
    if L == 2:
        box(c, x + 130, 96, 36, 18, METAL_DARK)
        return
    screen(c, x + 16, 48, 44, 28)
    pipe(c, x + 38, 76, x + 38, 84, METAL, 3)
    c.line(x + 108, 12, x + 108, 44, 3, METAL_DARK)
    c.line(x + 108, 44, x + 84, 52, 3, METAL_DARK)
    c.ellipse(x + 82, 55, 13, 7, STEEL)
    c.ellipse(x + 82, 58, 9, 4, (255, 250, 220))
    c.polygon([(x + 74, 58), (x + 90, 58), (x + 88, 92), (x + 60, 92)], (255, 250, 220), 34)


def infirmary_side(c, x, L):
    if L == 1:
        table(c, x + 50, 92, 70, PALE_WOOD)
        jars(c, x + 58, 92, 4, (GLASS, ORANGE, WHITE), 14)
        stool(c, x + 132)
        cable(c, [(x + 20, 46), (x + 170, 50)], METAL_DARK, 1.6)
        for dx, w in ((30, 20), (70, 14), (130, 24)):
            box(c, x + dx, 49, w, 24, (204, 198, 182))
        return
    _bed(c, x + 70, 94, (110, 170, 200))
    box(c, x + 22, 46, 4, 68, METAL, top=False)
    c.rect(x + 26, 50, 32, 52, (150, 206, 200) if L == 3 else (180, 182, 170), radius=2)
    for i in range(1, 4):
        c.rect(x + 25 + i * 8, 50, 1.6, 52, shade((150, 206, 200), 0.75))
    if L == 2:
        box(c, x + 150, 92, 26, 22, WHITE)
        c.rect(x + 160, 96, 6, 14, GREEN)
        return
    screen(c, x + 142, 50, 40, 26)
    screen(c, x + 96, 50, 34, 24, (130, 200, 255), False)
    c.ellipse(x + 113, 62, 8, 10, (200, 230, 255), 150)
    box(c, x + 150, 90, 28, 24, STEEL)
    for y in (96, 104):
        c.rect(x + 156, y, 16, 3, METAL_DARK)


def _flask(c, left, y, color, tall=0):
    c.polygon([(left - 1, y), (left + 23, y), (left + 14, y - 20 - tall), (left + 8, y - 20 - tall)],
              INK)
    c.polygon([(left + 1, y - 1), (left + 21, y - 1), (left + 16, y - 12), (left + 6, y - 12)],
              color)
    c.rect(left + 8, y - 30 - tall, 6, 12 + tall, (200, 230, 240))
    c.circle(left + 11, y - 35 - tall, 2.5, color, 170)


def laboratory(c, x, L):
    if L == 1:
        for left in (26, 128):
            barrel(c, x + left, 90, 22, 22, (104, 92, 76))
        box(c, x + 18, 84, 142, 7, PALE_WOOD)
        jars(c, x + 34, 84, 3, (GLASS, (150, 170, 90), ORANGE), 20)
        _flask(c, x + 104, 84, (150, 200, 110))
        box(c, x + 140, 66, 14, 18, METAL_DARK)
        lamp_dot(c, x + 147, 62, ORANGE, 3)
        poster(c, x + 40, 44, 26, 28, (150, 140, 110))
        return
    table(c, x + 14, 86, 128, (208, 200, 188) if L == 2 else STEEL)
    colors = ((110, 220, 140), (240, 156, 52), (150, 130, 240))
    for i, color in enumerate(colors[:L]):
        _flask(c, x + 24 + i * 34, 86, color, i * 3)
    cable(c, [(x + 35, 54), (x + 52, 46), (x + 69, 51)], METAL, 3)
    plank(c, x + 128, 58, 52, METAL)
    jars(c, x + 131, 58, 3 if L == 2 else 4, (YELLOW, GREEN, BLUE, RED))
    box(c, x + 150, 70, 30, 44, (90, 108, 128), radius=4)
    c.circle(x + 165, 84, 7, YELLOW)
    c.circle(x + 165, 84, 2.5, INK)
    if L == 2:
        return
    box(c, x + 18, 44, 20, 30, (54, 62, 78))
    for i in range(3):
        lamp_dot(c, x + 28, 50 + i * 9, (SCREEN, YELLOW, RED)[i], 2)
    box(c, x + 104, 72, 22, 14, WHITE, radius=5)
    c.ellipse(x + 115, 72, 9, 3, METAL)
    screen(c, x + 70, 44, 40, 24)


def laboratory_side(c, x, L):
    if L == 1:
        plank(c, x + 30, 70, 90)
        jars(c, x + 36, 70, 5, (GLASS, (150, 170, 90), METAL), 17)
        crate(c, x + 36, 88, 24)
        barrel(c, x + 88, 82, 28, 30, (92, 120, 92))
        sack(c, x + 136, 90, 24, 22)
        return
    box(c, x + 22, 44, 74, 70, (150, 160, 172), radius=4)
    c.rect(x + 27, 50, 64, 38, (40, 60, 70))
    c.rect(x + 27, 50, 64, 38, GLASS, 60)
    _flask(c, x + 34, 88, (110, 220, 140))
    if L == 3:
        _flask(c, x + 62, 88, (240, 120, 160), 4)
        lamp_dot(c, x + 59, 47, SCREEN, 2)
    for i in range(3):
        c.rect(x + 30 + i * 20, 96, 16, 12, METAL_DARK)
    box(c, x + 116, 46 if L == 3 else 66, 14, 66 if L == 3 else 46, GLASS, radius=6)
    for i in range(5 if L == 3 else 3):
        c.ellipse(x + 123, 104 - i * 11, 9, 3, (150, 130, 240))
    table(c, x + 138, 90, 44, STEEL)
    box(c, x + 150, 72, 20, 18, (54, 62, 78), radius=8)
    c.circle(x + 160, 80, 5, SCREEN)
    if L == 3:
        poster(c, x + 142, 44, 32, 22, (90, 200, 160))


def _aerial(c, x, top, waves):
    c.line(x - 11, FLOOR, x, top, 3, METAL)
    c.line(x + 11, FLOOR, x, top, 3, METAL)
    y = top + 24
    while y < FLOOR - 6:
        half = 11 * (y - top) / (FLOOR - top)
        c.line(x - half, y, x + half, y, 2, METAL_DARK)
        y += 20
    lamp_dot(c, x, top - 1, (240, 90, 80), 3.5)
    for i in range(waves):
        radius = 10 + i * 7
        for side in (-1, 1):
            c.line(x + side * radius, top - radius / 2, x + side * radius, top + radius / 2,
                   2, YELLOW)


def radio(c, x, L):
    if L == 1:
        crate(c, x + 70, 90, 24)
        box(c, x + 62, 72, 42, 18, (104, 112, 82), radius=3)
        c.circle(x + 73, 81, 5, INK)
        c.circle(x + 73, 81, 2.5, METAL)
        c.rect(x + 84, 76, 14, 5, (210, 220, 150))
        cable(c, [(x + 100, 72), (x + 126, 44), (x + 184, 52)], METAL, 1.4)
        c.line(x + 66, 72, x + 52, 46, 2, METAL)
        stool(c, x + 118)
        barrel(c, x + 20, 86, 22, 26, RUST)
        return
    _aerial(c, x + 38, 46, L)
    table(c, x + 74, 86, 104, WOOD)
    box(c, x + 86, 58, 58, 28, (64, 72, 88), radius=5)
    for i in range(4):
        gauge(c, x + 96 + i * 13, 77, 3, 0.3 + i * 0.2)
    c.rect(x + 94, 63, 42, 6, SCREEN, radius=2)
    c.line(x + 164, 86, x + 164, 66, 3, DARK)
    c.ellipse(x + 164, 62, 7, 10, INK)
    c.ellipse(x + 164, 62, 5, 8, METAL)
    if L == 2:
        return
    box(c, x + 150, 42, 32, 14, RED, radius=3)
    for i in range(3):
        c.rect(x + 155 + i * 9, 47, 6, 4, WHITE)
    c.ellipse(x + 166, 49, 26, 12, RED, 45)
    screen(c, x + 88, 42, 48, 16)
    box(c, x + 62, 66, 18, 20, (64, 72, 88))
    for i in range(3):
        lamp_dot(c, x + 71, 70 + i * 6, (SCREEN, YELLOW, SCREEN)[i], 1.6)


def radio_side(c, x, L):
    if L == 1:
        table(c, x + 60, 90, 70, PALE_WOOD)
        poster(c, x + 40, 44, 40, 34, (150, 140, 110))
        for i in range(3):
            box(c, x + 68 + i * 18, 80, 14, 10, (80 + i * 20, 90, 80))
        cable(c, [(x + 4, 50), (x + 40, 60), (x + 100, 40)], METAL, 1.4)
        crate(c, x + 140, 92, 20)
        return
    box(c, x + 22, 44, 76, 40, (206, 196, 158))
    for a, b, d, e in ((30, 70, 46, 56), (46, 56, 66, 66), (66, 66, 88, 52)):
        c.line(x + a, b, x + d, e, 1.8, (146, 58, 44))
    for px, py in ((30, 70), (66, 66), (88, 52)):
        c.circle(x + px, py, 2.8, RED)
    for i in range(1 if L == 2 else 2):
        left = x + 112 + i * 36
        box(c, left, 50, 32, 64, (74, 82, 100), radius=3)
        for j in range(4):
            c.rect(left + 4, 56 + j * 12, 24, 8, INK)
            lamp_dot(c, left + 9 + (j % 2) * 12, 60 + j * 12, SCREEN if j % 2 else ORANGE, 1.6)
    table(c, x + 30, 96, 56, WOOD)
    box(c, x + 44, 88, 24, 8, PAPER)


def _dumbbell(c, x, y, r, color=DARK):
    pipe(c, x - 8, y, x + 8, y, METAL, 2.5)
    for dx in (-8, 8):
        c.rect(x + dx - 3, y - r, 6, r * 2, INK, radius=2)
        c.rect(x + dx - 2, y - r + 1, 4, r * 2 - 2, color, radius=1)


def weight_room(c, x, L):
    if L == 1:
        box(c, x + 30, 98, 66, 6, PALE_WOOD)
        for left in (36, 82):
            crate(c, x + left, 104, 9, WOOD)
        pipe(c, x + 22, 70, x + 108, 70, RUST, 5)
        for left in (14, 100):
            box(c, x + left, 60, 16, 22, (138, 134, 126))
        for left in (40, 84):
            c.line(x + left, 98, x + left, 72, 4, WOOD)
        box(c, x + 138, 98, 30, 14, (138, 134, 126))
        box(c, x + 143, 86, 20, 12, (150, 146, 138))
        cable(c, [(x + 166, 40), (x + 162, 66)], (170, 150, 110), 2)
        sack(c, x + 150, 62, 24, 28)
        return
    box(c, x + 22, 94, 66, 9, RED, radius=4)
    for leg in (28, 78):
        c.rect(x + leg, 102, 5, 12, METAL_DARK)
    for post in (28, 82):
        c.rect(x + post, 54, 5, 42, METAL_DARK)
    pipe(c, x + 12, 56, x + 100, 56, STEEL, 4)
    for dx, r in ((14, 14), (20, 10), (98, 14), (92, 10)):
        c.circle(x + dx, 56, r, INK)
        c.circle(x + dx, 56, r - 2, (52, 56, 70) if r == 14 else RED)
        c.circle(x + dx, 56, 2.5, METAL)
    for y in (78, 100):
        box(c, x + 116, y, 64, 4, METAL)
        for i in range(3):
            _dumbbell(c, x + 128 + i * 20, y - 7, 4 + i, DARK if L == 2 else (170, 60, 56))
    for post in (118, 176):
        c.rect(x + post, 74, 4, 40, METAL_DARK)
    if L == 2:
        return
    box(c, x + 118, 44, 60, 22, (150, 196, 216), radius=2)
    c.line(x + 126, 62, x + 140, 48, 2, WHITE)
    box(c, x + 44, 40, 28, 10, PAPER)
    for i in range(3):
        c.rect(x + 48 + i * 7, 43, 4, 4, INK)
    c.ellipse(x + 56, 113, 48, 3, (70, 120, 160))


def weight_room_side(c, x, L):
    if L == 1:
        for i, r in enumerate((16, 14, 12)):
            c.circle(x + 50 + i * 30, 112 - r, r, INK)
            c.circle(x + 50 + i * 30, 112 - r, r - 7, RUST)
        pipe(c, x + 142, 112, x + 160, 52, RUST, 4)
        poster(c, x + 60, 46, 32, 34, (170, 100, 80))
        return
    for post in (36, 116):
        c.rect(x + post, 44, 7, 70, INK)
        c.rect(x + post + 1, 45, 5, 69, RED if L == 3 else METAL_DARK)
    pipe(c, x + 40, 48, x + 120, 48, STEEL, 4)
    pipe(c, x + 24, 76, x + 136, 76, STEEL, 4)
    for dx in (28, 132):
        c.circle(x + dx, 76, 13, INK)
        c.circle(x + dx, 76, 11, (52, 56, 70))
        c.circle(x + dx, 76, 2.5, METAL)
    for i in range(2 if L == 2 else 4):
        c.circle(x + 156, 104 - i * 10, 9, INK)
        c.circle(x + 156, 104 - i * 10, 7, (170, 60, 56) if i % 2 else (52, 56, 70))
    if L == 3:
        poster(c, x + 146, 44, 30, 28, RED, YELLOW)
        c.ellipse(x + 80, 113, 56, 3, (70, 120, 160))


def lookout(c, x, L):
    if L == 1:
        box(c, x + 34, 52, 66, 14, INK)
        c.rect(x + 37, 56, 60, 6, (150, 192, 214))
        box(c, x + 28, 46, 78, 6, PALE_WOOD)
        pipe(c, x + 136, 12, x + 136, 72, RUST, 9)
        pipe(c, x + 136, 72, x + 120, 72, RUST, 9)
        c.circle(x + 119, 72, 5, GLASS)
        stool(c, x + 104, 96)
        crate(c, x + 38, 90, 24)
        box(c, x + 44, 82, 14, 8, (104, 112, 82))
        return
    box(c, x + 16, 42, 86, 44, (44, 50, 62), radius=5)
    c.rect(x + 21, 47, 76, 34, (120, 180, 220))
    c.polygon([(x + 21, 81), (x + 46, 62), (x + 64, 74), (x + 78, 66), (x + 97, 81)],
              (84, 112, 90))
    c.circle(x + 82, 54, 5, WARM)
    c.rect(x + 58, 47, 3, 34, (44, 50, 62))
    for foot in (124, 146, 168):
        c.line(x + 146, 78, x + foot, FLOOR - 2, 3.5, METAL_DARK)
    c.line(x + 118, 82, x + 164, 64, 14 + L, INK)
    c.line(x + 118, 82, x + 164, 64, 11 + L, METAL if L == 2 else (180, 150, 90))
    c.circle(x + 168, 62, 9, INK)
    c.circle(x + 168, 62, 5, (150, 220, 250))
    table(c, x + 30, 94, 56, WOOD)
    if L == 2:
        box(c, x + 44, 88, 26, 6, PAPER)
        return
    box(c, x + 36, 86, 44, 8, (206, 196, 158))
    c.line(x + 40, 90, x + 74, 88, 1.6, RED)
    for i in range(2):
        screen(c, x + 108 + i * 38, 42, 34, 22, (130, 220, 255) if i else SCREEN)
    pipe(c, x + 104, 72, x + 104, 112, STEEL, 5)
    box(c, x + 96, 70, 14, 8, (180, 150, 90))


def lookout_side(c, x, L):
    if L == 1:
        poster(c, x + 40, 46, 50, 38, (150, 150, 120))
        barrel(c, x + 110, 82, 26, 30, (92, 120, 92))
        pipe(c, x + 116, 76, x + 142, 66, METAL_DARK, 6)
        crate(c, x + 150, 92, 20)
        return
    box(c, x + 20, 46, 76, 40, (206, 196, 158))
    for ring in (24, 16, 8):
        c.circle(x + 58, 66, ring * 0.75, (146, 150, 120) if ring % 16 else (190, 180, 140))
    c.line(x + 58, 66, x + 72, 54, 1.8, RED)
    locker(c, x + 112, 60, 36, (110, 130, 96))
    if L == 3:
        screen(c, x + 152, 44, 30, 28)
        screen(c, x + 152, 76, 30, 22, (255, 200, 110))
        for i in range(3):
            box(c, x + 28 + i * 24, 96, 16, 18, (84, 96, 70))


def cardio_room(c, x, L):
    if L == 1:
        for i in range(3):
            c.circle(x + 44, 104 - i * 15, 11 + (2 - i), INK)
            c.circle(x + 44, 104 - i * 15, 4, RUST)
        cable(c, [(x + 80, 66), (x + 88, 112), (x + 118, 112), (x + 128, 68)], (200, 160, 110), 2.5)
        for dx in (80, 128):
            box(c, x + dx - 3, 56, 6, 12, RED)
        box(c, x + 146, 96, 34, 16, PALE_WOOD)
        crate(c, x + 152, 80, 16, WOOD)
        return
    box(c, x + 12, 101, 92, 11, DARK, radius=7)
    c.rect(x + 18, 103, 80, 4, METAL_DARK)
    pipe(c, x + 92, 101, x + 100, 58, METAL, 5)
    box(c, x + 82, 50, 34, 14, (60, 68, 84), radius=4)
    c.rect(x + 88, 53, 8 + L * 5, 6, SCREEN)
    for cx in (132, 170):
        c.circle(x + cx, 98, 16, INK)
        c.circle(x + cx, 98, 12, METAL)
        c.circle(x + cx, 98, 10, DARK)
        c.circle(x + cx, 98, 3, METAL)
    frame = (170, 60, 56) if L == 2 else (250, 180, 50)
    for a, b, d, e in ((132, 98, 150, 74), (150, 74, 170, 98), (132, 98, 156, 96),
                       (150, 74, 156, 96)):
        c.line(x + a, b, x + d, e, 4, frame)
    c.line(x + 150, 74, x + 146, 63, 3.5, METAL)
    box(c, x + 138, 59, 16, 5, DARK)
    if L == 2:
        box(c, x + 20, 52, 22, 28, PAPER)
        return
    screen(c, x + 20, 42, 56, 30, (255, 100, 110))
    box(c, x + 158, 44, 18, 16, GLASS, radius=6)
    box(c, x + 156, 60, 22, 16, WHITE)


def cardio_room_side(c, x, L):
    if L == 1:
        box(c, x + 40, 100, 100, 12, (100, 80, 66), radius=5)
        for i in range(4):
            c.rect(x + 46 + i * 24, 101, 3, 10, (70, 56, 46))
        poster(c, x + 70, 46, 36, 34, (90, 130, 160))
        return
    for left in (30, 108):
        box(c, x + left, 100, 46, 12, DARK, radius=5)
        pipe(c, x + left + 30, 100, x + left + 30, 62, METAL, 5)
        pipe(c, x + left + 30, 64, x + left + 16, 74, METAL, 4)
        box(c, x + left + 20, 54, 20, 10, (60, 68, 84))
        c.rect(x + left + 24, 56, 10, 4, SCREEN)
        c.circle(x + left + 16, 96, 9, INK)
        c.circle(x + left + 16, 96, 6, (170, 60, 56))
    if L == 3:
        screen(c, x + 72, 42, 40, 24, (255, 100, 110))
        plant(c, x + 172)


def _books(c, x, y, count, height=16):
    covers = ((190, 76, 66), (86, 130, 190), (96, 150, 106), (222, 176, 80))
    for i in range(count):
        tall = height - (i * 5) % 4
        c.rect(x + i * 6.4, y - tall, 5, tall, covers[i % 4])
        c.rect(x + i * 6.4, y - tall + 3, 5, 2, PAPER)


def _bookcase(c, left, top, width):
    box(c, left, top, width, FLOOR - top, (122, 76, 50), radius=3)
    for y in range(int(top) + 4, FLOOR - 18, 23):
        c.rect(left + 4, y, width - 8, 20, (66, 42, 30))
        _books(c, left + 5, y + 20, int((width - 10) // 6.4))


def library(c, x, L):
    if L == 1:
        for i, y in enumerate((74, 98)):
            plank(c, x + 22, y, 76, PALE_WOOD)
            for left in (28, 84):
                box(c, x + left, y + 5, 12, 11 if i else 19, (150, 82, 66))
            _books(c, x + 32 + i * 8, y, 5 + i * 2, 14)
        crate(c, x + 122, 90, 24)
        for i in range(4):
            box(c, x + 150 - (i % 2) * 2, 106 - i * 7, 28, 6, CLOTH[i])
        c.rect(x + 130, 80, 4, 10, WHITE)
        lamp_dot(c, x + 132, 77, ORANGE, 2)
        return
    _bookcase(c, x + 12, 44 if L == 2 else 40, 56)
    _bookcase(c, x + 74, 44 if L == 2 else 40, 56)
    table(c, x + 138, 90, 44, WOOD)
    c.polygon([(x + 144, 90), (x + 160, 84), (x + 160, 90)], WHITE)
    c.polygon([(x + 176, 90), (x + 160, 84), (x + 160, 90)], PAPER)
    if L == 2:
        box(c, x + 146, 56, 28, 22, PAPER)
        return
    c.line(x + 174, 88, x + 174, 72, 2.5, METAL)
    c.polygon([(x + 162, 74), (x + 180, 74), (x + 176, 66), (x + 168, 66)], GREEN)
    c.circle(x + 171, 78, 14, WARM, 55)
    c.circle(x + 147, 60, 13, INK)
    c.circle(x + 147, 60, 11, BLUE)
    c.ellipse(x + 143, 56, 6, 4, GREEN)
    c.ellipse(x + 150, 66, 5, 3, GREEN)
    c.line(x + 147, 72, x + 147, 82, 2.5, WOOD)
    for foot in (126, 138):
        c.line(x + foot, FLOOR, x + foot - 6, 42, 2.5, PALE_WOOD)
    for i in range(6):
        c.line(x + 121 + i, 52 + i * 11, x + 132 + i, 52 + i * 11, 2, PALE_WOOD)


def library_side(c, x, L):
    if L == 1:
        for i in range(5):
            box(c, x + 36 + (i % 2) * 3, 106 - i * 7, 34, 6, CLOTH[i % 4])
        box(c, x + 90, 92, 44, 20, (130, 90, 80), radius=8)
        poster(c, x + 120, 46, 30, 34, (120, 130, 150))
        return
    _bookcase(c, x + 16, 44 if L == 2 else 40, 50)
    box(c, x + 84, 72, 40, 34, CLOTH[2] if L == 3 else (130, 100, 90), radius=10)
    box(c, x + 88, 94, 40, 12, shade(CLOTH[2], 1.2), radius=5)
    if L == 2:
        crate(c, x + 142, 90, 24)
        _books(c, x + 144, 90, 3, 14)
        return
    _bookcase(c, x + 136, 40, 44)
    box(c, x + 86, 44, 38, 24, (214, 170, 100))
    c.rect(x + 89, 47, 32, 18, (96, 170, 200))
    c.polygon([(x + 89, 65), (x + 101, 53), (x + 112, 65)], (84, 130, 80))


def _board(c, x, y, r):
    for radius, color in ((r, WHITE), (r * 0.72, RED), (r * 0.44, WHITE), (r * 0.18, RED)):
        c.circle(x, y, radius, color)


def games_room(c, x, L):
    if L == 1:
        c.circle(x + 142, 60, 18, INK)
        _board(c, x + 142, 60, 16)
        c.line(x + 143, 58, x + 156, 48, 2, DARK)
        crate(c, x + 42, 90, 24)
        box(c, x + 32, 84, 66, 6, PALE_WOOD)
        crate(c, x + 72, 90, 24, WOOD)
        for i in range(3):
            box(c, x + 40 + i * 17, 74, 8, 10, (METAL, RUST, METAL)[i], radius=2)
        for left in (112, 166):
            barrel(c, x + left, 96, 16, 16, RUST)
        return
    table(c, x + 16, 86, 108, WOOD)
    box(c, x + 36, 78, 24, 8, METAL_DARK)
    for i in range(L + 2):
        c.circle(x + 68 + i * 11, 81, 5, INK)
        c.circle(x + 68 + i * 11, 81, 3.5, YELLOW if i % 2 else STEEL)
    box(c, x + 18, 44, 90, 32, (170, 140, 104), radius=3)
    for i in range(4):
        left = x + 28 + i * 21
        c.line(left, 52, left, 70, 3, METAL_DARK)
        c.circle(left, 52, 4.5, METAL)
        c.circle(left, 52, 1.8, INK)
    c.circle(x + 152, 60, 22, INK)
    _board(c, x + 152, 60, 20)
    c.line(x + 154, 58, x + 170, 46, 2.5, DARK)
    if L == 2:
        stool(c, x + 140, 98)
        return
    box(c, x + 130, 88, 50, 14, (52, 130, 90))
    box(c, x + 130, 100, 50, 5, WOOD)
    for leg in (134, 172):
        c.rect(x + leg, 104, 5, 10, METAL_DARK)
    for dx, color in ((142, WHITE), (156, RED), (164, YELLOW)):
        c.circle(x + dx, 88, 3, color)
    screen(c, x + 114, 40, 30, 16, ORANGE, False)
    for i in range(3):
        c.rect(x + 119 + i * 8, 44, 5, 8, ORANGE)


def games_room_side(c, x, L):
    if L == 1:
        cable(c, [(x + 30, 60), (x + 70, 48)], (170, 150, 110), 2)
        for i in range(3):
            c.circle(x + 72 + i * 16, 104, 7, INK)
            c.circle(x + 72 + i * 16, 104, 5, (RED, YELLOW, BLUE)[i])
        barrel(c, x + 132, 84, 30, 28, (92, 120, 92))
        poster(c, x + 44, 50, 30, 34, (160, 120, 80))
        return
    box(c, x + 40, 78, 110, 14, WOOD, radius=4)
    c.rect(x + 46, 80, 98, 8, (52, 130, 90) if L == 3 else (112, 124, 96))
    for leg in (46, 136):
        c.rect(x + leg, 92, 8, 22, shade(WOOD, 0.7))
    for i in range(6):
        pipe(c, x + 54 + i * 16, 74, x + 54 + i * 16, 90, METAL, 1.6)
        box(c, x + 51 + i * 16, 80, 6, 8, RED if i % 2 else BLUE)
    poster(c, x + 20, 44, 30, 28, RED, YELLOW)
    if L == 3:
        box(c, x + 108, 42, 66, 26, (42, 70, 60))
        for i in range(4):
            c.rect(x + 114 + i * 14, 48, 9, 3, WHITE)
            c.rect(x + 114 + i * 14, 56, 6, 3, WHITE)
        plant(c, x + 172)


def lounge(c, x, L):
    if L == 1:
        for i in range(3):
            crate(c, x + 24 + i * 26, 92, 22, (PALE_WOOD, WOOD, PALE_WOOD)[i])
        box(c, x + 22, 80, 78, 12, (134, 108, 96), radius=5)
        box(c, x + 24, 62, 20, 20, (110, 100, 90), radius=7)
        box(c, x + 60, 82, 26, 8, CLOTH[3], radius=3)
        barrel(c, x + 118, 88, 24, 24, RUST)
        c.rect(x + 124, 76, 3, 12, WHITE)
        lamp_dot(c, x + 125, 73, ORANGE, 2)
        box(c, x + 148, 48, 22, 32, (150, 196, 216), radius=2)
        c.line(x + 150, 52, x + 166, 76, 1.5, INK)
        return
    seat = (90, 130, 160) if L == 2 else (170, 82, 100)
    box(c, x + 18, 74, 92, 30, shade(seat, 0.8), radius=10)
    box(c, x + 22, 90, 84, 16, seat, radius=6)
    for arm in (12, 100):
        box(c, x + arm, 84, 16, 24, shade(seat, 1.2), radius=6)
    for leg in (22, 100):
        c.rect(x + leg, 108, 6, 6, DARK)
    box(c, x + 130, 42, 34, 50, (214, 170, 100), radius=4)
    c.rect(x + 134, 46, 26, 42, (190, 220, 232), radius=3)
    c.line(x + 138, 68, x + 152, 54, 3, (244, 250, 252))
    plant(c, x + 176)
    if L == 2:
        return
    box(c, x + 36, 80, 18, 12, CLOTH[3], radius=5)
    box(c, x + 72, 80, 18, 12, CLOTH[2], radius=5)
    table(c, x + 112, 98, 34, WOOD)
    for dx in (118, 134):
        box(c, x + dx, 92, 7, 6, WHITE)
    c.line(x + 118, 100, x + 118, 52, 2.5, METAL)
    c.polygon([(x + 108, 56), (x + 128, 56), (x + 124, 44), (x + 112, 44)], ORANGE)
    c.circle(x + 118, 58, 20, WARM, 45)
    c.ellipse(x + 70, 113, 62, 3, CLOTH[1])
    poster(c, x + 54, 44, 34, 24, (96, 170, 200), YELLOW)


def lounge_side(c, x, L):
    if L == 1:
        cable(c, [(x + 30, 112), (x + 60, 78), (x + 130, 78), (x + 158, 112)], (160, 140, 110), 1.8)
        c.polygon([(x + 58, 80), (x + 132, 80), (x + 118, 102), (x + 74, 102)], CLOTH[2])
        crate(c, x + 152, 90, 22)
        return
    seat = (130, 100, 150) if L == 3 else (150, 110, 90)
    box(c, x + 30, 74, 44, 32, shade(seat, 0.8), radius=10)
    box(c, x + 34, 90, 36, 16, seat, radius=6)
    table(c, x + 92, 92, 50, WOOD)
    box(c, x + 102, 78, 30, 14, (122, 76, 50), radius=3)
    c.circle(x + 111, 85, 5, INK)
    if L == 2:
        return
    c.polygon([(x + 118, 78), (x + 138, 66), (x + 144, 44), (x + 124, 56)], (214, 180, 90))
    box(c, x + 150, 76, 30, 38, (140, 80, 56), radius=5)
    for i in range(3):
        c.rect(x + 154 + i * 8, 82, 5, 14, CLOTH[i])
    poster(c, x + 40, 44, 28, 24, (200, 120, 90), WARM)


def _cards(c, x, y, count):
    for i in range(count):
        box(c, x + i * 12, y + (i % 2) * 3, 8, 6, WHITE, radius=1, top=False)
        c.circle(x + i * 12 + 4, y + (i % 2) * 3 + 3, 1.6, RED if i % 2 else INK)


def card_room(c, x, L):
    if L == 1:
        barrel(c, x + 62, 90, 30, 22, RUST)
        box(c, x + 44, 84, 66, 6, PALE_WOOD)
        _cards(c, x + 56, 77, 3)
        crate(c, x + 16, 96, 16, WOOD)
        crate(c, x + 126, 96, 16, WOOD)
        cable(c, [(x + 150, 46), (x + 170, 46)], WOOD, 3)
        box(c, x + 152, 50, 16, 20, PAPER)
        return
    felt = (60, 130, 90)
    c.ellipse(x + 76, 86, 58, 14, INK)
    c.ellipse(x + 76, 86, 56, 12, (122, 76, 50))
    c.ellipse(x + 76, 84, 47, 9, felt)
    c.rect(x + 71, 96, 10, 16, (122, 76, 50))
    box(c, x + 56, 108, 40, 5, (100, 64, 44))
    _cards(c, x + 48, 78, L + 2)
    for left in (6, 140):
        box(c, x + left, 96, 18, 6, (170, 60, 56))
        c.rect(x + left + 7, 102, 4, 12, METAL_DARK)
    box(c, x + 150, 46, 30, 30, WHITE, radius=6)
    for dx, dy in ((157, 53), (165, 61), (173, 69), (173, 53), (157, 69)):
        c.circle(x + dx, dy, 3, DARK)
    if L == 2:
        return
    for i in range(5):
        for j in range(2 + i % 3):
            c.ellipse(x + 112 + i * 6, 84 - j * 2.4, 3, 1.5, (RED, BLUE, YELLOW)[i % 3])
    c.rect(x + 75, 12, 2, 32, INK)
    c.polygon([(x + 54, 54), (x + 98, 54), (x + 86, 42), (x + 66, 42)], (52, 130, 90))
    c.polygon([(x + 60, 54), (x + 92, 54), (x + 110, 82), (x + 42, 82)], WARM, 40)
    plank(c, x + 14, 56, 30)
    jars(c, x + 17, 56, 2, (ORANGE, GREEN), 13)


def card_room_side(c, x, L):
    if L == 1:
        crate(c, x + 66, 90, 24)
        box(c, x + 56, 86, 46, 5, PALE_WOOD)
        _cards(c, x + 62, 79, 2)
        for left in (38, 112):
            barrel(c, x + left, 98, 14, 14, (92, 120, 92))
        poster(c, x + 130, 46, 30, 34, (170, 80, 70))
        return
    box(c, x + 22, 82, 80, 30, (122, 76, 50), radius=4)
    box(c, x + 20, 78, 84, 5, WOOD)
    for row in range(1 if L == 2 else 2):
        plank(c, x + 26, 54 + row * 18 - (0 if L == 3 else -8), 70)
        jars(c, x + 30, 54 + row * 18 - (0 if L == 3 else -8), 5, (ORANGE, GREEN, GLASS), 13)
    c.ellipse(x + 148, 92, 26, 7, (122, 76, 50))
    c.ellipse(x + 148, 90, 20, 5, (60, 130, 90))
    c.rect(x + 145, 96, 6, 18, METAL_DARK)
    if L == 3:
        c.circle(x + 148, 60, 17, INK)
        c.circle(x + 148, 60, 15, WOOD)
        for i in range(8):
            a = i * math.pi / 4
            c.polygon([(x + 148, 60), (x + 148 + 12 * math.cos(a), 60 + 12 * math.sin(a)),
                       (x + 148 + 12 * math.cos(a + 0.78), 60 + 12 * math.sin(a + 0.78))],
                      RED if i % 2 else PAPER)
        lamp_dot(c, x + 148, 60, YELLOW, 2.5)


def _car_battery(c, x, y):
    box(c, x, y, 20, 15, (58, 66, 74))
    c.rect(x + 3, y - 3, 4, 3, RED)
    c.rect(x + 13, y - 3, 4, 3, METAL)


def power_station(c, x, L):
    if L == 1:
        plank(c, x + 24, 92, 96, PALE_WOOD)
        crate(c, x + 30, 97, 15, WOOD)
        crate(c, x + 100, 97, 15, WOOD)
        for i in range(4):
            _car_battery(c, x + 28 + i * 23, 76)
        cable(c, [(x + 33, 73), (x + 56, 62), (x + 79, 72), (x + 102, 60), (x + 150, 74)], RED, 2)
        barrel(c, x + 140, 76, 30, 36, (110, 100, 84))
        for j in range(4):
            c.rect(x + 138, 80 + j * 8, 34, 3, ORANGE)
        return
    box(c, x + 16, 48, 70, 66, METAL_DARK, radius=8)
    c.circle(x + 51, 80, 25, INK)
    c.circle(x + 51, 80, 20, (90, 220, 240) if L == 3 else (80, 130, 150))
    c.circle(x + 51, 80, 5 + L * 3, (220, 250, 255))
    if L == 3:
        c.circle(x + 51, 80, 34, (90, 220, 240), 45)
    for i in range(2 if L == 2 else 3):
        left = x + 100 + i * 28
        box(c, left, 62, 18, 52, (60, 68, 84), radius=5)
        for j in range(L + 1):
            box(c, left - 2, 68 + j * 11, 22, 4, ORANGE, top=False)
        pipe(c, left + 9, 62, left + 9, 50, METAL, 4)
        lamp_dot(c, left + 9, 48, YELLOW if L == 3 else STEEL, 4)
    pipe(c, x + 51, 48, x + 51, 40, METAL, 5)
    if L == 3:
        cable(c, [(x + 109, 46), (x + 123, 38), (x + 137, 46), (x + 151, 38), (x + 165, 46)],
              (150, 220, 255), 1.8)
        box(c, x + 22, 104, 58, 8, YELLOW)


def power_station_side(c, x, L):
    if L == 1:
        for i in range(3):
            _car_battery(c, x + 30 + i * 30, 97)
        box(c, x + 120, 60, 40, 44, (110, 100, 84))
        gauge(c, x + 140, 76)
        cable(c, [(x + 40, 94), (x + 80, 50), (x + 130, 60)], RED, 2)
        return
    box(c, x + 22, 52, 100, 62, (66, 76, 94), radius=5)
    for i in range(3):
        gauge(c, x + 40 + i * 32, 66, 8, 0.3 + 0.2 * i)
        c.rect(x + 36 + i * 32, 82, 8, 20, INK)
        c.rect(x + 37 + i * 32, 84 + (i % 2) * 8, 6, 8, RED)
    for i in range(2 if L == 2 else 3):
        left = x + 132 + i * 17
        box(c, left, 66, 12, 46, (170, 110, 70), radius=5)
        for j in range(5):
            c.rect(left - 2, 70 + j * 8, 16, 3, (210, 150, 100))
    if L == 3:
        screen(c, x + 44, 42, 58, 20)
        for i in range(8):
            lamp_dot(c, x + 30 + i * 12, 108, SCREEN if i % 3 else YELLOW, 1.6)


def purifier(c, x, L):
    if L == 1:
        for i, (y, w) in enumerate(((44, 30), (68, 34), (92, 38))):
            barrel(c, x + 58 - w / 2, y, w, 20, ((130, 150, 166), (140, 120, 96), BLUE)[i])
        c.line(x + 34, 112, x + 40, 42, 4, WOOD)
        c.line(x + 82, 112, x + 76, 42, 4, WOOD)
        for y in (64, 88):
            c.rect(x + 57, y, 2, 5, BLUE)
        for left in (108, 132, 156):
            box(c, x + left, 94, 18, 18, GLASS, radius=5)
            c.rect(x + left + 2, 100, 14, 10, (150, 170, 130) if left == 108 else BLUE)
        return
    count = 2 if L == 2 else 3
    for i in range(count):
        left = x + 16 + i * 40
        box(c, left, 44, 30, 68, (80, 94, 114), radius=12)
        c.rect(left + 5, 52, 20, 52, (168, 214, 240), radius=8)
        for j in range(L + 1):
            c.rect(left + 5, 60 + j * 11, 20, 6, ((208, 180, 120), (60, 70, 84))[j % 2])
    pipe(c, x + 31, 44, x + 71, 44, METAL, 6)
    pipe(c, x + 31 + (count - 1) * 40, 44, x + 162, 44, METAL, 6)
    pipe(c, x + 162, 44, x + 162, 82, METAL, 6)
    box(c, x + 142, 82, 40, 32, BLUE, radius=8)
    c.rect(x + 145, 86, 34, 5, (170, 226, 250))
    if L == 3:
        box(c, x + 136, 52, 18, 24, (60, 72, 92))
        c.ellipse(x + 145, 64, 14, 16, (160, 120, 255), 80)
        c.rect(x + 142, 55, 6, 18, (212, 190, 255))
        for i in range(3):
            lamp_dot(c, x + 31 + i * 40, 49, SCREEN, 2)


def purifier_side(c, x, L):
    if L == 1:
        box(c, x + 40, 88, 80, 24, (140, 150, 160), radius=9)
        c.rect(x + 44, 90, 72, 7, (150, 170, 130))
        sack(c, x + 130, 90, 24, 22, (60, 60, 66))
        sack(c, x + 150, 94, 22, 18, (208, 180, 120))
        pipe(c, x + 60, 88, x + 60, 46, (60, 70, 60), 4)
        return
    box(c, x + 24, 66, 90, 46, (150, 160, 172), radius=6)
    c.rect(x + 30, 72, 78, 24, (40, 70, 96))
    c.rect(x + 30, 82, 78, 14, BLUE)
    c.rect(x + 30, 82, 78, 3, (170, 226, 250))
    pipe(c, x + 46, 66, x + 46, 40, METAL, 6)
    pipe(c, x + 92, 66, x + 92, 40, METAL, 6)
    gauge(c, x + 134, 72, 9)
    c.circle(x + 162, 72, 11, RED)
    c.circle(x + 162, 72, 4, INK)
    pipe(c, x + 134, 82, x + 134, 112, METAL, 5)
    pipe(c, x + 162, 84, x + 162, 112, METAL, 5)
    if L == 3:
        screen(c, x + 56, 46, 30, 18, (130, 220, 255))
        for i in range(3):
            box(c, x + 140 + i * 13, 98, 10, 14, GLASS, radius=3)


def _sprout(c, x, y, height, fruit=None):
    c.line(x, y, x, y - height, 2.5, (72, 140, 66))
    c.ellipse(x - 5, y - height + 4, 6, 3.5, (96, 190, 76))
    c.ellipse(x + 5, y - height, 6, 3.5, (120, 210, 90))
    if fruit:
        c.circle(x + 2, y - height * 0.45, 3, fruit)


def _grow_light(c, x, y, w):
    box(c, x, y, w, 4, (214, 130, 230))
    c.polygon([(x + 4, y + 4), (x + w - 4, y + 4), (x + w + 4, y + 30), (x - 4, y + 30)],
              (220, 150, 240), 34)


def greenhouse(c, x, L):
    if L == 1:
        for i, left in enumerate((24, 58, 92)):
            box(c, x + left, 98, 22, 14, (RUST, METAL_DARK, (110, 100, 70))[i], radius=3)
            for dx in (6, 15):
                _sprout(c, x + left + dx, 98, 9 + (i + dx) % 3 * 3)
        crate(c, x + 132, 90, 22)
        box(c, x + 134, 80, 18, 10, (110, 100, 70))
        _sprout(c, x + 143, 80, 10)
        pipe(c, x + 168, 112, x + 168, 94, METAL, 12)
        c.line(x + 174, 96, x + 184, 88, 3, METAL)
        return
    rows = (104,) if L == 2 else (70, 104)
    for y in rows:
        _grow_light(c, x + 14, y - 30 if L == 3 else 52, 132 if L == 3 else 164)
        box(c, x + 12, y, 136 if L == 3 else 168, 9, (122, 76, 50), radius=3)
        c.rect(x + 14, y, 130 if L == 3 else 164, 2.5, (84, 56, 40))
        for i in range(6 if L == 3 else 7):
            height = (18 if L == 3 else 28) + (i % 3) * 3
            _sprout(c, x + 24 + i * 22, y, height, (228, 90, 62) if (i + y) % 3 == 0 else None)
    if L == 3:
        box(c, x + 154, 52, 28, 60, (90, 108, 128), radius=8)
        c.rect(x + 160, 66, 16, 40, BLUE, radius=4)
        gauge(c, x + 168, 58, 5)
        pipe(c, x + 144, 110, x + 156, 110, METAL, 4)


def greenhouse_side(c, x, L):
    if L == 1:
        sack(c, x + 40, 86, 28, 26, (140, 112, 80))
        c.line(x + 96, 114, x + 110, 54, 3, WOOD)
        c.polygon([(x + 106, 54), (x + 118, 50), (x + 116, 66)], METAL)
        box(c, x + 130, 100, 36, 12, (110, 100, 70))
        for dx in (138, 150, 160):
            _sprout(c, x + dx, 100, 8)
        return
    for y in ((104,) if L == 2 else (70, 104)):
        box(c, x + 20, y, 150, 9, (122, 76, 50), radius=3)
        for i in range(5):
            cx = x + 36 + i * 30
            if L == 3:
                for dx, dy in ((-6, -10), (6, -11), (0, -18)):
                    c.circle(cx + dx, y + dy, 8, (86, 156, 78))
                for dx, dy in ((-5, -8), (4, -16)):
                    c.circle(cx + dx, y + dy, 2.8, ORANGE if y > 80 else (228, 90, 62))
            else:
                _sprout(c, cx, y, 22 + (i % 2) * 8)
    _grow_light(c, x + 24, 44 if L == 3 else 52, 142)
    if L == 3:
        _grow_light(c, x + 24, 78, 142)


def hydroponics(c, x, L):
    if L == 1:
        box(c, x + 30, 92, 90, 18, (214, 218, 214), radius=9)
        c.rect(x + 34, 93, 82, 5, (80, 150, 130))
        for foot in (40, 108):
            c.rect(x + foot, 108, 6, 6, METAL_DARK)
        for i in range(4):
            _sprout(c, x + 44 + i * 22, 93, 12 + (i % 2) * 4)
        barrel(c, x + 140, 80, 28, 32, (86, 112, 128))
        cable(c, [(x + 140, 86), (x + 126, 70), (x + 114, 93)], (60, 100, 80), 3)
        pipe(c, x + 40, 60, x + 100, 64, RUST, 4)
        return
    rows = (68, 104) if L == 2 else (60, 82, 108)
    for y in rows:
        _grow_light(c, x + 14, y - (28 if L == 2 else 19), 116)
        box(c, x + 12, y, 122, 7, BLUE, radius=3)
        c.rect(x + 14, y, 118, 2, (170, 226, 250))
        for i in range(5 if L == 2 else 7):
            cx = x + 22 + i * (24 if L == 2 else 17)
            _sprout(c, cx, y, (18 if L == 2 else 11) + (i % 2) * 3)
    box(c, x + 146, 46, 34, 66, METAL, radius=8)
    c.rect(x + 152, 70 if L == 2 else 56, 22, 36 if L == 2 else 50, BLUE, radius=5)
    for y in rows:
        pipe(c, x + 136, y + 3, x + 146, y + 3, METAL_DARK, 4)
    if L == 3:
        gauge(c, x + 163, 50, 6)
        lamp_dot(c, x + 140, 46, SCREEN, 2.5)


def hydroponics_side(c, x, L):
    if L == 1:
        for i in range(3):
            box(c, x + 30 + i * 40, 96, 30, 16, (86, 112, 128), radius=4)
            c.rect(x + 33 + i * 40, 97, 24, 4, (80, 150, 130))
            _sprout(c, x + 45 + i * 40, 97, 10 + i * 3)
        poster(c, x + 70, 46, 34, 32, (90, 160, 100))
        return
    towers = 2 if L == 2 else 3
    for i in range(towers):
        left = x + 30 + i * 42
        box(c, left, 50, 14, 62, WHITE, radius=6)
        for j in range(4):
            y = 100 - j * 15
            _sprout(c, left - 4, y, 7)
            _sprout(c, left + 18, y - 6, 7)
        box(c, left - 6, 106, 26, 7, BLUE)
    right = x + 36 + towers * 42
    box(c, right, 80, 34, 32, (60, 72, 92), radius=5)
    gauge(c, right + 17, 92)
    if L == 3:
        screen(c, x + 150, 44, 32, 24)
        _grow_light(c, x + 22, 44, 112)


def _vice(c, x, y):
    box(c, x, y - 10, 20, 10, METAL)
    c.rect(x + 8, y - 18, 5, 9, METAL_DARK)
    pipe(c, x + 2, y - 16, x + 20, y - 16, STEEL, 2)


def weapon_workshop(c, x, L):
    if L == 1:
        for left in (26, 112):
            barrel(c, x + left, 88, 22, 24, RUST)
        box(c, x + 18, 82, 124, 7, PALE_WOOD)
        _vice(c, x + 30, 82)
        pipe(c, x + 70, 76, x + 118, 72, RUST, 4)
        box(c, x + 90, 74, 12, 7, WOOD)
        for i, left in enumerate((40, 64, 92)):
            c.circle(x + left, 48, 1.6, INK)
            bench_tool(c, x + left, 52 + i * 2, METAL_DARK)
        crate(c, x + 152, 90, 22)
        return
    table(c, x + 12, 84, 124, WOOD if L == 2 else METAL)
    _vice(c, x + 22, 84)
    pipe(c, x + 58, 80, x + 116, 74, DARK, 5)
    box(c, x + 94, 76, 14, 7, WOOD)
    box(c, x + 14, 42, 108, 34, (60, 52, 46), radius=4)
    for i in range(4 if L == 2 else 6):
        left = x + 24 + i * 17
        if i % 2:
            bench_tool(c, left, 50)
        else:
            c.line(left, 70, left + 6, 48, 4, STEEL)
            box(c, left - 3, 64, 7, 9, WOOD)
    if L == 2:
        box(c, x + 142, 80, 38, 32, (90, 40, 36), radius=4)
        for y in (88, 100):
            c.rect(x + 148, y, 26, 5, METAL)
        return
    box(c, x + 140, 42, 42, 72, (78, 48, 42), radius=3)
    for i in range(3):
        left = x + 148 + i * 12
        pipe(c, left, 50, left, 96, DARK, 4)
        box(c, left - 4, 88, 8, 18, WOOD)
    box(c, x + 112, 62, 24, 22, (90, 104, 120), radius=5)
    c.circle(x + 112, 74, 10, INK)
    c.circle(x + 112, 74, 8, STEEL)
    for dx, dy in ((-16, -6), (-20, 2), (-14, 6), (-22, -1)):
        c.line(x + 104, 76, x + 112 + dx, 76 + dy, 1.4, YELLOW)


def weapon_workshop_side(c, x, L):
    if L == 1:
        box(c, x + 40, 96, 34, 16, (90, 84, 80))
        box(c, x + 34, 88, 48, 8, METAL_DARK)
        pipe(c, x + 96, 112, x + 110, 60, RUST, 5)
        box(c, x + 100, 54, 20, 12, METAL_DARK)
        crate(c, x + 136, 86, 26, WOOD)
        return
    box(c, x + 30, 104, 30, 8, METAL_DARK)
    c.polygon([(x + 36, 104), (x + 54, 104), (x + 50, 92), (x + 40, 92)], METAL_DARK)
    box(c, x + 24, 84, 44, 9, STEEL)
    c.polygon([(x + 68, 84), (x + 82, 86), (x + 68, 93)], STEEL)
    box(c, x + 92, 66, 54, 46, (86, 56, 48), radius=4)
    c.rect(x + 102, 78, 34, 22, INK)
    for dx, h, color in ((108, 14, ORANGE), (118, 19, YELLOW), (128, 12, RED)):
        c.polygon([(x + dx - 6, 100), (x + dx, 100 - h), (x + dx + 6, 100)], color)
    pipe(c, x + 118, 66, x + 118, 12, METAL_DARK, 10)
    c.ellipse(x + 118, 92, 30, 18, ORANGE, 40)
    if L == 3:
        box(c, x + 154, 74, 28, 38, (96, 104, 120))
        for y in (82, 94):
            c.rect(x + 160, y, 16, 4, STEEL)
        poster(c, x + 40, 44, 34, 26, (110, 120, 150))
        lamp_dot(c, x + 168, 78, SCREEN, 2)


def _form(c, x, cloth, top=46):
    c.line(x, top + 40, x, FLOOR, 4, (122, 76, 50))
    box(c, x - 10, 108, 20, 5, (122, 76, 50))
    c.circle(x, top, 6.5, (214, 190, 160))
    c.polygon([(x - 13, top + 9), (x + 13, top + 9), (x + 7, top + 28), (x + 17, top + 52),
               (x - 17, top + 52), (x - 7, top + 28)], INK)
    c.polygon([(x - 11, top + 10), (x + 11, top + 10), (x + 6, top + 28), (x + 15, top + 50),
               (x - 15, top + 50), (x - 6, top + 28)], cloth)


def _sewing_machine(c, x, y):
    box(c, x, y - 22, 46, 10, (70, 80, 96), radius=5)
    box(c, x + 32, y - 16, 12, 16, (70, 80, 96))
    box(c, x + 2, y - 5, 44, 5, (70, 80, 96))
    c.line(x + 7, y - 13, x + 7, y - 5, 1.6, STEEL)
    c.circle(x + 45, y - 17, 5, (190, 64, 56))


def outfit_workshop(c, x, L):
    if L == 1:
        table(c, x + 24, 88, 78, PALE_WOOD)
        c.polygon([(x + 34, 88), (x + 56, 80), (x + 82, 88)], CLOTH[0])
        c.circle(x + 92, 85, 3.5, RED)
        for i, color in enumerate((CLOTH[2], CLOTH[3], CLOTH[1])):
            box(c, x + 130 + i * 6, 102 - i * 8, 32 - i * 4, 9, color, radius=4)
        cable(c, [(x + 22, 46), (x + 110, 52)], METAL_DARK, 1.6)
        box(c, x + 40, 49, 18, 22, CLOTH[3])
        box(c, x + 70, 51, 14, 16, CLOTH[0])
        stool(c, x + 108)
        return
    table(c, x + 14, 86, 94, (208, 200, 188))
    _sewing_machine(c, x + 34, 86)
    _form(c, x + 136, (170, 82, 92) if L == 2 else (150, 90, 160))
    if L == 2:
        for i in range(3):
            box(c, x + 160, 98 - i * 14, 22, 12, CLOTH[i], radius=5)
        return
    plank(c, x + 16, 52, 88, METAL)
    for i in range(6):
        c.circle(x + 24 + i * 14, 46, 6, CLOTH[i % 4])
        c.circle(x + 24 + i * 14, 46, 2, INK)
    for i in range(5):
        y = 46 + i * 14
        pipe(c, x + 160, y, x + 182, y, CLOTH[(i + 1) % 4], 9)
    c.line(x + 156, 40, x + 156, FLOOR, 3, METAL_DARK)


def outfit_workshop_side(c, x, L):
    if L == 1:
        _form(c, x + 60, (130, 112, 96), 52)
        box(c, x + 100, 96, 50, 16, (120, 94, 70), radius=5)
        for i, color in enumerate(CLOTH[:3]):
            c.ellipse(x + 110 + i * 14, 96, 10, 5, color)
        return
    pipe(c, x + 24, 52, x + 104, 52, METAL, 3)
    for post in (26, 102):
        c.line(x + post, 52, x + post, FLOOR, 3.5, METAL_DARK)
    for i in range(4 if L == 2 else 5):
        left = x + 38 + i * (17 if L == 2 else 13)
        color = CLOTH[i % 4]
        c.polygon([(left, 54), (left - 9, 62), (left - 6, 88), (left + 6, 88), (left + 9, 62)],
                  color)
        c.line(left, 54, left, 88, 1.5, shade(color, 0.7))
    if L == 2:
        table(c, x + 118, 90, 60, WOOD)
        box(c, x + 130, 82, 30, 8, CLOTH[0], radius=3)
        return
    _form(c, x + 122, (86, 130, 190))
    _form(c, x + 164, (196, 156, 86))
    screen(c, x + 44, 92, 40, 16, ORANGE, False)
    for i in range(4):
        c.rect(x + 49 + i * 8, 97, 5, 6, CLOTH[i])


def _easel(c, x, top, art_color):
    c.line(x - 14, top - 4, x - 30, FLOOR, 3.5, WOOD)
    c.line(x + 14, top - 4, x + 30, FLOOR, 3.5, WOOD)
    box(c, x - 24, top, 48, 40, (244, 244, 236))
    c.polygon([(x - 20, top + 36), (x - 4, top + 16), (x + 8, top + 30), (x + 14, top + 22),
               (x + 20, top + 36)], art_color)
    c.circle(x + 13, top + 10, 5, (240, 190, 70))


def theme_workshop(c, x, L):
    paints = ((226, 92, 70), (110, 188, 80), (100, 170, 220), (240, 190, 70))
    if L == 1:
        _easel(c, x + 56, 50, (130, 130, 110))
        for i in range(3):
            box(c, x + 104 + i * 22, 98, 15, 14, METAL_DARK, radius=3)
            c.rect(x + 104 + i * 22, 98, 15, 4, paints[i])
        c.ellipse(x + 150, 113, 11, 2.5, paints[0])
        box(c, x + 118, 60, 46, 28, (168, 150, 116))
        return
    _easel(c, x + 46, 46, (96, 150, 106))
    table(c, x + 92, 86, 88, WOOD)
    for i in range(L + 1):
        left = x + 98 + i * 20
        box(c, left, 72, 14, 14, METAL, radius=3)
        c.rect(left, 72, 14, 5, paints[i])
    for i in range(3):
        box(c, x + 100 + i * 28, 42 + i % 2 * 6, 20, 24, paints[i])
        if L == 3:
            c.circle(x + 110 + i * 28, 54 + i % 2 * 6, 6, paints[(i + 2) % 4])
    if L == 3:
        for i in range(8):
            c.rect(x + 14 + i * 9, 92 - (i % 2) * 2, 8, 6, paints[i % 4])
        c.line(x + 184, 84, x + 184, 44, 3, METAL)
        c.polygon([(x + 172, 40), (x + 188, 46), (x + 182, 54), (x + 170, 48)], WHITE)
        c.polygon([(x + 172, 50), (x + 182, 54), (x + 150, 86), (x + 126, 80)], WARM, 34)


def theme_workshop_side(c, x, L):
    paints = ((226, 92, 70), (110, 188, 80), (100, 170, 220), (240, 190, 70))
    if L == 1:
        for i in range(3):
            pipe(c, x + 40 + i * 12, 112, x + 60 + i * 12, 52, PALE_WOOD, 5)
        crate(c, x + 110, 88, 26)
        box(c, x + 116, 80, 12, 8, paints[2])
        return
    for row in range(1 if L == 2 else 2):
        y = 66 + row * 24
        plank(c, x + 22, y, 80, METAL)
        jars(c, x + 26, y, 6, paints, 13)
    for i in range(3 if L == 2 else 5):
        c.circle(x + 126 + i * 11, 104, 6, INK)
        box(c, x + 122 + i * 11, 58 + (i % 2) * 4, 8, 46, paints[i % 4], radius=4)
    if L == 3:
        _easel(c, x + 148, 46, (110, 120, 180))


def warden_office(c, x, L):
    wood, edge = WOOD, (100, 64, 40)
    if L == 1:
        box(c, x + 24, 46, 54, 38, (196, 186, 150))
        for a, b, d, e in ((30, 74, 46, 60), (46, 60, 70, 66)):
            c.line(x + a, b, x + d, e, 2, (146, 58, 44))
        for left in (66, 122):
            crate(c, x + left, 94, 18, wood)
        box(c, x + 60, 86, 86, 8, PALE_WOOD)
        c.circle(x + 134, 90, 2, INK)
        c.rect(x + 78, 76, 4, 10, WHITE)
        lamp_dot(c, x + 80, 73, ORANGE, 2)
        box(c, x + 94, 82, 30, 4, PAPER)
        crate(c, x + 160, 92, 20)
        return
    box(c, x + 18, 42, 70, 40, edge, radius=3)
    c.rect(x + 22, 46, 62, 32, (206, 196, 158))
    for a, b, d, e in ((28, 70, 42, 54), (42, 54, 60, 64), (60, 64, 76, 50)):
        c.line(x + a, b, x + d, e, 2, (146, 58, 44))
    for px, py in ((28, 70), (60, 64), (76, 50)):
        c.circle(x + px, py, 3, (190, 40, 40))
    box(c, x + 58, 88, 88, 7, wood)
    for left in (62, 136):
        c.rect(x + left, 95, 6, 19, edge)
    box(c, x + 66, 74, 30, 14, METAL_DARK, radius=3)
    c.circle(x + 74, 81, 4, TRIMS[L - 1])
    c.line(x + 92, 74, x + 104, 56, 2, METAL)
    box(c, x + 108, 82, 24, 6, (232, 232, 226))
    for i in range(1 if L == 2 else 2):
        left = x + 156 - i * 58
        top = 58 if i == 0 else 46
        if i:
            box(c, x + 96, 42, 52, 26, (42, 70, 60))
            for j in range(3):
                c.rect(x + 102, 48 + j * 7, 30 - j * 6, 2, WHITE)
            continue
        box(c, left, top, 26, FLOOR - top, METAL, radius=2)
        for y in range(top + 5, 106, 17):
            c.rect(left + 3, y, 20, 13, METAL_DARK)
            c.rect(left + 8, y + 4, 10, 2, STEEL)
    if L == 3:
        c.line(x + 140, 88, x + 140, 74, 2.5, METAL)
        c.polygon([(x + 128, 76), (x + 148, 76), (x + 144, 68), (x + 134, 68)], GREEN)
        c.circle(x + 136, 80, 13, WARM, 50)
        c.ellipse(x + 102, 113, 56, 3, (170, 70, 60))
        plant(c, x + 38)


def hair_salon(c, x, L):
    glass, shine = (156, 204, 214), (214, 238, 240)
    if L == 1:
        c.polygon([(x + 28, 44), (x + 62, 42), (x + 60, 84), (x + 30, 82)], INK)
        c.polygon([(x + 31, 47), (x + 59, 45), (x + 57, 81), (x + 33, 79)], glass)
        cable(c, [(x + 33, 56), (x + 46, 62), (x + 44, 72), (x + 57, 76)], INK, 1.2)
        crate(c, x + 34, 90, 24)
        box(c, x + 88, 86, 32, 8, PALE_WOOD)
        for leg in (92, 114):
            c.line(x + leg, 94, x + leg, 114, 3, WOOD)
        box(c, x + 88, 66, 6, 20, WOOD)
        barrel(c, x + 140, 94, 26, 18, (110, 122, 138))
        c.rect(x + 143, 94, 20, 4, BLUE)
        box(c, x + 160, 66, 14, 20, (210, 204, 186))
        return
    for i in range(1 if L == 2 else 2):
        left = x + 14 + i * 110
        box(c, left, 42, 42, 46, TRIMS[L - 1], radius=11)
        c.rect(left + 4, 46, 34, 38, glass, radius=8)
        c.line(left + 10, 72, left + 26, 52, 3, shine)
        box(c, left - 4, 88, 50, 6, WOOD)
        for leg in (left, left + 38):
            c.rect(leg, 95, 4, 19, (100, 64, 40))
        if L == 3:
            for dx in (-2, 44):
                for y in (48, 60, 72):
                    lamp_dot(c, left + dx, y, WARM, 2)
    box(c, x + 70, 66, 12, 30, (168, 62, 66), radius=5)
    box(c, x + 70, 88, 34, 9, (188, 74, 76), radius=4)
    c.line(x + 87, 98, x + 87, 108, 5, METAL)
    box(c, x + 74, 108, 28, 4, METAL_DARK)
    c.line(x + 98, 82, x + 110, 82, 3, METAL)
    for i, color in enumerate(((196, 70, 90), (86, 128, 192), (214, 168, 62))):
        box(c, x + 18 + i * 13, 76, 8, 11, color, radius=3)
    if L == 2:
        box(c, x + 140, 84, 36, 10, WHITE, radius=4)
        c.rect(x + 154, 94, 8, 20, METAL)
        c.line(x + 170, 84, x + 170, 72, 3, METAL)
        c.line(x + 170, 72, x + 160, 72, 3, METAL)
        plank(c, x + 134, 56, 46)
        jars(c, x + 138, 56, 3)
        return
    pipe(c, x + 174, 44, x + 174, 112, METAL, 3)
    c.ellipse(x + 162, 52, 15, 11, INK)
    c.ellipse(x + 162, 51, 13, 9, STEEL)
    box(c, x + 70, 44, 38, 12, PAPER)
    c.line(x + 78, 47, x + 100, 53, 2, INK)
    c.line(x + 78, 53, x + 100, 47, 2, INK)


def _no_annex(c, x, L):
    """A room of one module."""


# Back wall colour, main composition and annex of each room of the `base` pack.
ROOMS = {
    "hair_salon": ((112, 76, 94), hair_salon, _no_annex),
    "warden_office": ((92, 88, 106), warden_office, _no_annex),
    "generator": ((98, 78, 68), generator, generator_side),
    "water_plant": ((58, 84, 108), water_plant, water_plant_side),
    "kitchen": ((116, 100, 74), kitchen, kitchen_side),
    "dormitory": ((86, 76, 112), dormitory, dormitory_side),
    "storage": ((88, 90, 80), storage, storage_side),
    "entrance": ((76, 86, 100), entrance, _no_annex),
    "infirmary": ((88, 118, 122), infirmary, infirmary_side),
    "laboratory": ((68, 100, 88), laboratory, laboratory_side),
    "radio": ((80, 68, 100), radio, radio_side),
    "weight_room": ((116, 72, 64), weight_room, weight_room_side),
    "lookout": ((60, 80, 104), lookout, lookout_side),
    "cardio_room": ((112, 84, 60), cardio_room, cardio_room_side),
    "library": ((102, 76, 66), library, library_side),
    "games_room": ((80, 94, 72), games_room, games_room_side),
    "lounge": ((118, 80, 102), lounge, lounge_side),
    "card_room": ((62, 92, 86), card_room, card_room_side),
    "power_station": ((70, 74, 96), power_station, power_station_side),
    "purifier": ((64, 102, 114), purifier, purifier_side),
    "greenhouse": ((70, 90, 68), greenhouse, greenhouse_side),
    "hydroponics": ((60, 92, 86), hydroponics, hydroponics_side),
    "weapon_workshop": ((94, 74, 68), weapon_workshop, weapon_workshop_side),
    "outfit_workshop": ((108, 80, 102), outfit_workshop, outfit_workshop_side),
    "theme_workshop": ((78, 90, 116), theme_workshop, theme_workshop_side),
}


def draw_room(canvas, room, level, theme_wall=None, decorate=None):
    """Draws the room `room` of `level` over the whole width of `canvas`."""
    wall, main, annex = ROOMS[room]
    canvas.beds = []
    shell(canvas, theme_wall or wall, level, theme_wall is not None)
    modules = canvas.width // 192
    for module in range(modules):
        left = module * 192
        lamp(canvas, left + 96, level)
        # A theme is part of the walls: the equipment stands in front of it.
        if decorate:
            decorate(canvas, left, level)
        (annex if module == 1 and annex is not _no_annex else main)(canvas, left, level)


# Where the residents sleep.

#: Rooms whose residents sleep in the painted beds.
SLEEPING_ROOMS = ("dormitory",)
BEDS_FILE = pathlib.Path(__file__).parent.parent / "godot/effects/room_beds.json"


def bed_spots(room, level, modules):
    """Places of the beds painted in `room`, the lowest ones first, then from the left."""
    canvas = Canvas(modules * 192, 128)
    draw_room(canvas, room, level)
    return sorted(canvas.beds, key=lambda spot: (-spot[1], spot[0]))


def beds_json():
    """Content of `room_beds.json`: per room type, level and width, the places of the beds."""
    rooms = []
    for room in SLEEPING_ROOMS:
        levels = []
        for level in (1, 2, 3):
            widths = ",\n".join(
                f'\t\t\t\t"{modules}": {json.dumps(bed_spots(room, level, modules))}'
                for modules in (1, 2, 3)
            )
            levels.append(f'\t\t\t"{level}": {{\n{widths}\n\t\t\t}}')
        rooms.append(f'\t\t"base:{room}": {{\n' + ",\n".join(levels) + "\n\t\t}")
    return '{\n\t"rooms": {\n' + ",\n".join(rooms) + "\n\t}\n}\n"


def main():
    text = beds_json()
    if "--check" not in sys.argv[1:]:
        BEDS_FILE.write_text(text, encoding="utf-8")
    elif BEDS_FILE.read_text(encoding="utf-8") != text:
        sys.exit(f"{BEDS_FILE} does not match the drawings: run python3 tools/room_art.py")


if __name__ == "__main__":
    main()
