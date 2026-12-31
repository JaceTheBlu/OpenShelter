#!/usr/bin/env python3
"""Original drawings of the `base` pack, used by `tools/make_placeholders.py`.

A small software rasterizer (polygons, supersampled for smooth edges) and the drawings: resource
icons, incident badges and room interiors. An image whose name has no drawing here keeps the
labelled rectangle of `make_placeholders.py`. Standard library only; the output is reproducible.
The images are CC0 (see CREDITS.md).
"""

import math
import re
import struct
import zlib

SCALE = 2  # supersampling factor


class Canvas:
    """RGBA canvas drawn at `SCALE` times its size; coordinates are in final pixels."""

    def __init__(self, width, height):
        self.width, self.height = width, height
        self.w, self.h = width * SCALE, height * SCALE
        self.rows = [bytearray(self.w * 4) for _ in range(self.h)]

    def _span(self, y, x0, x1, color, alpha):
        x0, x1 = max(0, x0), min(self.w, x1)
        if x1 <= x0 or not 0 <= y < self.h:
            return
        row = self.rows[y]
        if alpha >= 255:
            row[x0 * 4 : x1 * 4] = bytes((*color, 255)) * (x1 - x0)
            return
        for x in range(x0, x1):
            i = x * 4
            under = row[i + 3] * (255 - alpha) // 255
            out = alpha + under
            for c in range(3):
                row[i + c] = (color[c] * alpha + row[i + c] * under) // out
            row[i + 3] = out

    def polygon(self, points, color, alpha=255):
        """Fills the polygon `points`."""
        pts = [(x * SCALE, y * SCALE) for x, y in points]
        top = int(math.floor(min(y for _, y in pts)))
        bottom = int(math.ceil(max(y for _, y in pts)))
        edges = list(zip(pts, pts[1:] + pts[:1]))
        for y in range(max(0, top), min(self.h, bottom)):
            line = y + 0.5
            cuts = sorted(
                ax + (line - ay) * (bx - ax) / (by - ay)
                for (ax, ay), (bx, by) in edges
                if (ay <= line) != (by <= line)
            )
            for left, right in zip(cuts[::2], cuts[1::2]):
                self._span(y, round(left), round(right), color, alpha)

    def rect(self, x, y, w, h, color, alpha=255, radius=0):
        """Rectangle, with rounded corners if `radius` is not 0."""
        if radius <= 0:
            self.polygon([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color, alpha)
            return
        radius = min(radius, w / 2, h / 2)
        points = []
        corners = ((x + w - radius, y + radius, -90), (x + w - radius, y + h - radius, 0))
        corners += ((x + radius, y + h - radius, 90), (x + radius, y + radius, 180))
        for cx, cy, start in corners:
            for step in range(7):
                angle = math.radians(start + step * 15)
                points.append((cx + radius * math.cos(angle), cy + radius * math.sin(angle)))
        self.polygon(points, color, alpha)

    def ellipse(self, cx, cy, rx, ry, color, alpha=255):
        """Filled ellipse."""
        turn = 2 * math.pi / 40
        points = [(cx + rx * math.cos(i * turn), cy + ry * math.sin(i * turn)) for i in range(40)]
        self.polygon(points, color, alpha)

    def circle(self, cx, cy, radius, color, alpha=255):
        """Filled circle."""
        self.ellipse(cx, cy, radius, radius, color, alpha)

    def line(self, x0, y0, x1, y1, width, color, alpha=255):
        """Thick segment with round ends."""
        length = math.hypot(x1 - x0, y1 - y0) or 1.0
        nx, ny = -(y1 - y0) / length * width / 2, (x1 - x0) / length * width / 2
        self.polygon(
            [(x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)],
            color,
            alpha,
        )
        if alpha >= 255:
            self.circle(x0, y0, width / 2, color)
            self.circle(x1, y1, width / 2, color)

    def png(self):
        """Downsamples and encodes as an RGBA PNG."""
        raw = bytearray()
        for y in range(self.height):
            raw.append(0)
            upper, lower = self.rows[y * SCALE], self.rows[y * SCALE + 1]
            for x in range(self.width):
                i = x * SCALE * 4
                alpha = upper[i + 3] + upper[i + 7] + lower[i + 3] + lower[i + 7]
                if alpha == 0:
                    raw += b"\x00\x00\x00\x00"
                    continue
                for c in range(3):
                    total = upper[i + c] * upper[i + 3] + upper[i + 4 + c] * upper[i + 7]
                    total += lower[i + c] * lower[i + 3] + lower[i + 4 + c] * lower[i + 7]
                    raw.append(total // alpha)
                raw.append(alpha // 4)

        def chunk(kind, data):
            body = kind + data
            return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

        header = struct.pack(">IIBBBBB", self.width, self.height, 8, 6, 0, 0, 0)
        return (
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
            + chunk(b"IEND", b"")
        )


def shade(color, factor):
    """`color` darkened (`factor` < 1) or lightened."""
    return tuple(max(0, min(255, round(c * factor))) for c in color)


DARK = (24, 28, 36)
METAL = (122, 134, 150)
METAL_DARK = (72, 82, 98)
YELLOW = (250, 204, 70)


# Icons (64 × 64).


def bolt(c):
    outline = [(38, 1), (9, 37), (27, 37), (20, 63), (55, 23), (35, 23), (48, 1)]
    c.polygon(outline, (120, 74, 0))
    inner = [(38, 5), (14, 34), (31, 34), (26, 54), (49, 26), (30, 26), (43, 5)]
    c.polygon(inner, YELLOW)
    c.polygon([(38, 5), (14, 34), (22, 34), (43, 5)], (255, 236, 150))


def drop(c):
    def shape(grow, color):
        c.circle(32, 40, 21 + grow, color)
        c.polygon([(32, 1 - grow), (51 + grow, 32), (13 - grow, 32)], color)

    shape(2, (14, 62, 110))
    shape(-1, (68, 176, 240))
    c.ellipse(24, 40, 5, 10, (190, 232, 255))


def apple(c):
    for grow, color in ((3, (100, 22, 24)), (0, (228, 70, 62))):
        c.ellipse(23, 38, 17 + grow, 21 + grow, color)
        c.ellipse(41, 38, 17 + grow, 21 + grow, color)
    c.ellipse(19, 32, 5, 9, (255, 160, 140))
    c.line(32, 20, 35, 6, 5, (110, 70, 36))
    c.ellipse(46, 10, 11, 6, (96, 190, 76))


def battery(c):
    c.rect(24, 2, 16, 10, METAL, radius=3)
    c.rect(12, 8, 40, 54, (20, 70, 66), radius=8)
    c.rect(16, 12, 32, 46, (70, 205, 180), radius=5)
    c.rect(16, 12, 10, 46, (150, 240, 220), radius=4)
    c.polygon([(36, 20), (22, 38), (31, 38), (27, 52), (43, 32), (33, 32)], (16, 60, 56))


def flame(c):
    def tongue(scale, color):
        points = [(32, 2), (44, 20), (50, 14), (56, 38), (48, 56), (32, 62), (16, 56)]
        points += [(8, 38), (16, 24), (22, 30), (24, 16)]
        c.polygon([(32 + (x - 32) * scale, 60 + (y - 60) * scale) for x, y in points], color)

    tongue(1.0, (190, 44, 20))
    tongue(0.78, (250, 128, 30))
    tongue(0.5, (255, 214, 80))


def rat(c):
    fur, ink = (128, 112, 104), (40, 30, 28)
    c.line(10, 48, 2, 34, 4, (214, 150, 140))
    c.ellipse(28, 44, 21, 14, ink)
    c.ellipse(28, 44, 19, 12, fur)
    c.polygon([(36, 30), (62, 46), (38, 56)], fur)
    c.circle(40, 29, 8, ink)
    c.circle(40, 29, 5, (214, 150, 140))
    c.circle(49, 41, 3, (255, 70, 60))
    c.circle(61, 46, 3, (214, 150, 140))
    for x in (18, 36):
        c.line(x, 54, x + 4, 60, 4, ink)


def raider(c):
    c.circle(32, 26, 19, (58, 40, 36))
    c.rect(20, 40, 24, 20, (58, 40, 36), radius=6)
    c.rect(14, 18, 36, 12, (170, 44, 40), radius=5)
    for x in (24, 40):
        c.circle(x, 31, 5, (255, 214, 80))
    for x in (26, 32, 38):
        c.rect(x - 2, 46, 4, 11, (196, 186, 170))


ICONS = {
    "icon_power": bolt,
    "icon_water": drop,
    "icon_food": apple,
    "icon_cells": battery,
    "fire": flame,
    "rats": rat,
    "raiders": raider,
}


# Rooms: 192 px per module, 128 px high; the floor line is at y = 114.

FLOOR = 114
TRIMS = ((150, 160, 176), (112, 190, 214), (250, 204, 70))  # level 1, 2, 3


def shell(c, wall, level):
    """Back wall, ceiling, floor and side walls."""
    width = c.width
    c.rect(0, 0, width, 128, wall)
    for x in range(0, width, 48):
        c.rect(x, 0, 2, FLOOR, shade(wall, 0.86))
    c.rect(0, 70, width, FLOOR - 70, shade(wall, 0.84))
    c.rect(0, 70, width, 3, shade(wall, 1.2))
    c.rect(0, 0, width, 9, DARK)
    c.rect(0, 9, width, 3, TRIMS[level - 1])
    c.rect(0, FLOOR, width, 14, (58, 62, 72))
    c.rect(0, FLOOR, width, 3, (110, 118, 132))
    for x in range(6, width, 24):
        c.rect(x, FLOOR + 6, 12, 3, (40, 44, 52))
    for x in (0, width - 6):
        c.rect(x, 0, 6, 128, (44, 50, 62))
        c.rect(x + 2, 0, 2, 128, (84, 94, 112))


def lamp(c, x, level):
    c.polygon([(x - 8, 20), (x + 8, 20), (x + 46, FLOOR), (x - 46, FLOOR)], (255, 236, 180), 26)
    c.rect(x - 1, 9, 2, 8, DARK)
    c.polygon([(x - 11, 22), (x - 5, 15), (x + 5, 15), (x + 11, 22)], shade(TRIMS[level - 1], 0.8))
    c.rect(x - 7, 21, 14, 4, (255, 244, 200), radius=2)


def generator(c, x, level):
    c.rect(x + 22, 62, 100, 50, METAL_DARK, radius=14)
    c.rect(x + 22, 62, 100, 10, METAL, radius=5)
    for i in range(5):
        c.rect(x + 34 + i * 17, 66, 9, 44, (214, 128, 52), radius=3)
        c.rect(x + 34 + i * 17, 66, 3, 44, (248, 178, 96))
    c.line(x + 122, 76, x + 160, 76, 9, METAL)
    c.line(x + 160, 76, x + 160, 14, 9, METAL)
    c.rect(x + 138, 84, 40, 30, (50, 58, 72), radius=4)
    c.circle(x + 149, 95, 6, (230, 238, 245))
    c.line(x + 149, 95, x + 153, 91, 2, (200, 60, 50))
    for i in range(min(3, level + 1)):
        c.circle(x + 164 + (i % 2) * 8, 92 + i * 6, 2.5, (110, 230, 130))


def water_plant(c, x, level):
    for i, left in enumerate((18, 74)):
        c.rect(x + left, 36, 46, 78, (80, 94, 114), radius=16)
        c.rect(x + left + 6, 46, 34, 60, (26, 52, 78), radius=8)
        top = 66 - level * 5 + i * 8
        c.rect(x + left + 6, top, 34, 106 - top, (58, 150, 214), radius=6)
        c.rect(x + left + 6, top, 34, 4, (158, 220, 250))
        c.circle(x + left + 18, top + 18, 3, (170, 228, 255))
    c.line(x + 64, 100, x + 74, 100, 8, METAL)
    c.line(x + 120, 56, x + 156, 56, 8, METAL)
    c.line(x + 156, 56, x + 156, FLOOR - 4, 8, METAL)
    c.circle(x + 156, 56, 11, (190, 64, 56))
    c.circle(x + 156, 56, 4, DARK)


def kitchen(c, x, level):
    c.polygon([(x + 34, 40), (x + 80, 40), (x + 68, 26), (x + 46, 26)], METAL)
    c.rect(x + 52, 9, 10, 18, METAL_DARK)
    c.rect(x + 14, 82, 112, 32, (150, 96, 62), radius=3)
    c.rect(x + 12, 78, 116, 7, (208, 200, 188), radius=2)
    for i in range(3):
        c.rect(x + 20 + i * 36, 90, 28, 20, (122, 76, 50), radius=3)
        c.circle(x + 34 + i * 36, 94, 2, YELLOW)
    c.rect(x + 42, 62, 30, 17, (68, 74, 86), radius=5)
    c.rect(x + 40, 61, 34, 4, METAL, radius=2)
    for i, dx in enumerate((50, 58, 64)):
        c.circle(x + dx, 52 - i * 4, 3 + i, (235, 240, 245), 90)
    c.rect(x + 134, 52, 48, 4, (170, 116, 76))
    jars = ((226, 92, 70), (110, 188, 80), (240, 190, 70))
    for i in range(3):
        c.rect(x + 137 + i * 15, 36, 11, 16, jars[(i + level) % 3], radius=3)
        c.rect(x + 138 + i * 15, 33, 9, 4, METAL)
    c.rect(x + 138, 70, 40, 44, (196, 206, 216), radius=5)
    c.rect(x + 138, 84, 40, 2, METAL_DARK)
    c.rect(x + 170, 74, 3, 8, METAL_DARK)


def dormitory(c, x, level):
    blankets = ((86, 130, 190), (170, 82, 92), (96, 150, 106))
    c.rect(x + 14, 44, 5, 70, METAL_DARK)
    c.rect(x + 100, 44, 5, 70, METAL_DARK)
    for i, y in enumerate((60, 94)):
        c.rect(x + 17, y + 6, 86, 6, METAL, radius=2)
        c.rect(x + 20, y - 2, 80, 9, (216, 218, 224), radius=4)
        c.rect(x + 46, y - 4, 56, 11, blankets[(i + level) % 3], radius=4)
        c.rect(x + 22, y - 7, 20, 9, (244, 244, 240), radius=4)
    for y in range(66, 94, 8):
        c.rect(x + 106, y, 12, 3, METAL)
    c.rect(x + 128, 34, 30, 24, (214, 170, 100), radius=2)
    c.rect(x + 131, 37, 24, 18, (96, 170, 200))
    c.polygon([(x + 131, 55), (x + 140, 43), (x + 148, 55)], (84, 130, 80))
    c.rect(x + 138, 68, 40, 46, (90, 108, 128), radius=4)
    c.rect(x + 157, 70, 2, 42, DARK)
    for dx in (150, 164):
        c.rect(x + dx, 86, 3, 8, YELLOW)


def storage(c, x, level):
    wood, edge = (176, 126, 76), (126, 86, 50)
    for left in (14, 100):
        for post in (left, left + 72):
            c.rect(x + post, 30, 4, 84, METAL_DARK)
        for i, y in enumerate((56, 84, 112)):
            c.rect(x + left, y, 76, 4, METAL)
            for j in range(3):
                if (i + j + left) % 4 == 3 and level < 3:
                    continue
                size = 18 + ((i + j) % 2) * 4
                bx = x + left + 7 + j * 22
                c.rect(bx, y - size, size, size, edge, radius=2)
                c.rect(bx + 2, y - size + 2, size - 4, size - 4, wood)
                c.line(bx + 3, y - size + 3, bx + size - 3, y - 3, 2, edge)


def entrance(c, x, level):
    c.rect(x + 30, 24, 112, 90, DARK, radius=6)
    for i in range(12):
        left = x + 30 + i * 10
        c.polygon([(left, 24), (left + 5, 24), (left - 4, 34), (left - 9, 34)], YELLOW, 255)
    c.rect(x + 38, 36, 96, 78, METAL_DARK)
    for i in range(2):
        left = x + 40 + i * 48
        c.rect(left, 38, 44, 76, METAL, radius=2)
        for y in (48, 78, 102):
            c.rect(left + 4, y, 36, 5, METAL_DARK, radius=2)
    c.circle(x + 86, 72, 15, DARK)
    c.circle(x + 86, 72, 12, (190, 64, 56))
    c.circle(x + 86, 72, 7, DARK)
    for angle in range(0, 180, 60):
        dx, dy = 11 * math.cos(math.radians(angle)), 11 * math.sin(math.radians(angle))
        c.line(x + 86 - dx, 72 - dy, x + 86 + dx, 72 + dy, 3, (190, 64, 56))
    c.rect(x + 154, 58, 22, 30, (52, 62, 78), radius=4)
    c.circle(x + 165, 67, 4, (110, 230, 130) if level > 1 else (240, 120, 90))
    for y in (76, 81):
        c.rect(x + 159, y, 12, 3, METAL)


# Back wall colour and furniture of each room of the `base` pack.
ROOMS = {
    "generator": ((86, 72, 66), generator),
    "water_plant": ((56, 80, 100), water_plant),
    "kitchen": ((104, 90, 70), kitchen),
    "dormitory": ((80, 70, 102), dormitory),
    "storage": ((80, 82, 76), storage),
    "entrance": ((72, 80, 92), entrance),
}
ROOM_NAME = re.compile(r"^([a-z_]+?)_l([123])(?:_w([123]))?$")


def drawing(stem, width, height):
    """PNG of the drawing for the image `stem` of `width` × `height`, or `None`."""
    if stem in ICONS and width == 64:
        canvas = Canvas(width, height)
        ICONS[stem](canvas)
        return canvas.png()
    match = ROOM_NAME.match(stem)
    if not match or match[1] not in ROOMS:
        return None
    wall, furniture = ROOMS[match[1]]
    level = int(match[2])
    canvas = Canvas(width, height)
    shell(canvas, wall, level)
    for module in range(width // 192):
        lamp(canvas, module * 192 + 96, level)
        furniture(canvas, module * 192, level)
    return canvas.png()
