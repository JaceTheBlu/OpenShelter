#!/usr/bin/env python3
"""Original drawings of the `base` pack, used by `tools/make_placeholders.py`.

A small software rasterizer (polygons, supersampled for smooth edges) and the drawings: resource
and item icons, incident badges, enemies, map locations, room interiors and room themes. An image whose name has no drawing here keeps the
labelled rectangle of `make_placeholders.py`. Standard library only; the output is reproducible.
The images are CC0 (see CREDITS.md).
"""

import math
import re
import struct
import zlib

SCALE = 2  # supersampling factor
OUTLINE_DARK = (16, 18, 24)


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


def gleaners(c):
    # A raider hauling a sack of food away.
    c.circle(22, 20, 13, (58, 40, 36))
    c.rect(14, 30, 18, 30, (58, 40, 36), radius=6)
    c.rect(10, 14, 24, 8, (170, 44, 40), radius=4)
    for x in (17, 27):
        c.circle(x, 25, 3, (255, 214, 80))
    c.ellipse(45, 43, 18, 19, (86, 60, 30))
    c.ellipse(45, 43, 15, 16, (196, 156, 96))
    c.line(39, 24, 51, 24, 6, (86, 60, 30))
    c.circle(45, 44, 7, (228, 70, 62))
    c.line(45, 37, 48, 32, 3, (96, 190, 76))


def borers(c):
    # A beetle with large jaws coming out of a hole.
    ink = (22, 34, 20)
    c.ellipse(32, 52, 28, 10, DARK)
    for y in (28, 40, 50):
        for side in (-1, 1):
            c.line(32 + side * 14, y, 32 + side * 29, y - 6, 4, ink)
    c.ellipse(32, 38, 19, 21, ink)
    c.ellipse(32, 38, 16, 18, (92, 150, 70))
    c.line(32, 24, 32, 56, 3, ink)
    c.circle(32, 18, 10, ink)
    for side in (-1, 1):
        c.polygon([(32 + side * 4, 12), (32 + side * 18, 2), (32 + side * 11, 18)], (214, 190, 150))
        c.circle(32 + side * 5, 17, 2.5, (255, 90, 70))


def leeches(c):
    # Three leeches under drips of water.
    for x, y, length in ((14, 22, 18), (32, 30, 24), (50, 20, 16)):
        c.ellipse(x, y + length / 2, 9, length / 2 + 6, (30, 14, 30))
        c.ellipse(x, y + length / 2, 7, length / 2 + 4, (150, 70, 140))
        for ring in range(2, int(length), 6):
            c.line(x - 5, y + ring, x + 5, y + ring, 2, (100, 40, 96))
        c.circle(x, y + length + 1, 3, (255, 150, 150))
    for x in (14, 32, 50):
        c.circle(x, 7, 4, (80, 160, 210))


def medkit(c):
    c.rect(22, 8, 20, 14, METAL_DARK, radius=5)
    c.rect(4, 16, 56, 42, (34, 84, 56), radius=8)
    c.rect(8, 20, 48, 34, (232, 232, 226), radius=5)
    c.rect(27, 26, 10, 22, (58, 158, 92))
    c.rect(21, 32, 22, 10, (58, 158, 92))


def antirad(c):
    c.rect(23, 2, 18, 9, METAL, radius=3)
    c.rect(26, 10, 12, 8, METAL_DARK)
    c.rect(12, 16, 40, 46, (86, 52, 16), radius=10)
    c.rect(16, 20, 32, 38, (240, 156, 52), radius=7)
    c.circle(32, 39, 13, (244, 236, 214))
    c.line(25, 39, 39, 39, 5, (86, 52, 16))
    c.ellipse(21, 30, 3, 8, (255, 214, 150))


# Items (64 × 64): weapons, outfits and junk.

WOOD = (150, 98, 58)
STEEL = (170, 182, 198)
BRASS = (222, 176, 80)


def wrench(c):
    c.line(16, 50, 44, 22, 10, DARK)
    c.line(16, 50, 44, 22, 6, STEEL)
    c.circle(48, 18, 13, DARK)
    c.circle(48, 18, 10, STEEL)
    c.polygon([(48, 18), (52, 2), (64, 14)], DARK)


def crowbar(c):
    c.line(12, 56, 46, 14, 9, DARK)
    c.line(12, 56, 46, 14, 5, (190, 64, 56))
    c.line(46, 14, 56, 16, 9, DARK)
    c.line(46, 14, 55, 16, 5, (190, 64, 56))
    c.line(12, 56, 8, 60, 6, STEEL)


def slingshot(c):
    c.line(32, 62, 32, 38, 9, WOOD)
    c.line(32, 38, 16, 14, 8, WOOD)
    c.line(32, 38, 48, 14, 8, WOOD)
    c.line(16, 14, 32, 28, 3, (190, 64, 56))
    c.line(48, 14, 32, 28, 3, (190, 64, 56))
    c.circle(32, 28, 5, STEEL)


def nail_gun(c):
    c.rect(10, 14, 40, 22, DARK, radius=6)
    c.rect(13, 17, 34, 16, (240, 156, 52), radius=4)
    c.line(24, 34, 18, 56, 11, DARK)
    c.rect(48, 21, 10, 8, STEEL)
    c.line(58, 25, 63, 25, 2, STEEL)
    c.rect(32, 36, 10, 16, METAL_DARK, radius=3)


def hunting_bow(c):
    for points in (((20, 4), (40, 14)), ((40, 14), (46, 32)), ((46, 32), (40, 50)),
                   ((40, 50), (20, 60))):
        (x0, y0), (x1, y1) = points
        c.line(x0, y0, x1, y1, 6, WOOD)
    c.line(20, 4, 20, 60, 2, (230, 230, 220))
    c.line(6, 32, 56, 32, 3, BRASS)
    c.polygon([(62, 32), (52, 26), (52, 38)], STEEL)


def revolver(c):
    c.rect(20, 16, 42, 11, DARK, radius=2)
    c.rect(22, 18, 38, 6, STEEL)
    c.circle(24, 27, 12, DARK)
    c.circle(24, 27, 9, METAL)
    for dx, dy in ((0, -4), (4, 2), (-4, 2)):
        c.circle(24 + dx, 27 + dy, 2, DARK)
    c.polygon([(8, 26), (22, 30), (16, 58), (4, 52)], WOOD)


def carbine(c):
    c.rect(20, 22, 42, 7, DARK)
    c.rect(18, 24, 30, 13, METAL_DARK, radius=3)
    c.polygon([(2, 28), (20, 24), (20, 40), (4, 48)], WOOD)
    c.rect(28, 35, 8, 16, DARK, radius=2)
    c.rect(52, 17, 4, 6, STEEL)


def shotgun(c):
    c.rect(20, 20, 43, 6, DARK)
    c.rect(20, 29, 40, 6, METAL_DARK)
    c.rect(34, 27, 16, 11, WOOD, radius=3)
    c.polygon([(1, 30), (22, 20), (24, 34), (6, 50)], WOOD)
    c.rect(18, 20, 10, 17, METAL, radius=2)


def storm_lance(c):
    c.line(10, 58, 46, 20, 6, METAL_DARK)
    c.polygon([(42, 16), (62, 2), (48, 24)], (150, 220, 250))
    for x0, y0, x1, y1 in ((34, 16, 42, 24), (50, 30, 44, 38), (44, 38, 56, 42)):
        c.line(x0, y0, x1, y1, 3, (90, 190, 255))
    c.circle(45, 21, 6, (220, 250, 255))


def ember_rifle(c):
    c.rect(18, 20, 44, 10, (90, 40, 34), radius=4)
    for x in (32, 42, 52):
        c.rect(x, 18, 5, 14, (250, 128, 30), radius=2)
    c.polygon([(2, 30), (20, 22), (22, 36), (6, 50)], DARK)
    c.rect(24, 30, 9, 16, METAL_DARK, radius=2)
    c.circle(60, 25, 4, (255, 214, 80))


def iron_verdict(c):
    c.line(14, 58, 36, 30, 8, DARK)
    c.line(14, 58, 36, 30, 4, WOOD)
    c.polygon([(24, 16), (44, 2), (62, 24), (44, 40)], DARK)
    c.polygon([(28, 17), (43, 7), (57, 24), (43, 35)], METAL)
    c.line(34, 14, 50, 30, 4, BRASS)


def garment(c, color, trim, long=False):
    """Torso and sleeves, down to the knees if `long`."""
    bottom = 62 if long else 50
    for grow, paint in ((2, DARK), (0, color)):
        c.polygon(
            [(20 - grow, 8 - grow), (44 + grow, 8 - grow), (60 + grow, 24), (52, 34 + grow),
             (46, 28), (48 + grow, bottom + grow), (16 - grow, bottom + grow), (18, 28),
             (12, 34 + grow), (4 - grow, 24)],
            paint,
        )
    c.polygon([(24, 8), (40, 8), (32, 20)], trim)


def work_overalls(c):
    garment(c, (68, 108, 160), (230, 232, 236), long=True)
    c.rect(22, 26, 20, 14, (50, 84, 130), radius=2)
    c.line(32, 44, 32, 61, 3, DARK)


def lab_coat(c):
    garment(c, (232, 234, 238), (110, 188, 190), long=True)
    c.line(32, 20, 32, 61, 2, METAL)
    c.rect(36, 30, 8, 9, (196, 206, 216))


def hiking_gear(c):
    garment(c, (96, 140, 86), (240, 190, 70))
    for x in (22, 39):
        c.rect(x, 10, 4, 40, WOOD)
    c.rect(20, 52, 24, 10, (100, 64, 44), radius=3)


def apron(c):
    c.line(22, 4, 26, 18, 4, DARK)
    c.line(42, 4, 38, 18, 4, DARK)
    c.polygon([(22, 16), (42, 16), (44, 30), (52, 60), (12, 60), (20, 30)], (170, 116, 76))
    c.line(6, 32, 58, 32, 4, (122, 76, 50))
    c.rect(22, 38, 20, 14, (122, 76, 50), radius=2)


def padded_jacket(c):
    garment(c, (170, 92, 60), (240, 214, 160))
    for y in (26, 36, 44):
        c.line(18, y, 46, y, 2, (122, 62, 40))


def formal_suit(c):
    garment(c, (58, 62, 78), (244, 244, 240), long=True)
    c.polygon([(30, 16), (34, 16), (36, 36), (32, 42), (28, 36)], (190, 64, 56))


def athletic_wear(c):
    garment(c, (214, 80, 60), (244, 244, 240))
    c.line(10, 24, 18, 14, 3, (244, 244, 240))
    c.line(54, 24, 46, 14, 3, (244, 244, 240))
    c.rect(18, 52, 28, 10, DARK, radius=3)


def scout_cloak(c):
    c.polygon([(32, 2), (48, 16), (60, 62), (4, 62), (16, 16)], DARK)
    c.polygon([(32, 5), (45, 17), (56, 59), (8, 59), (19, 17)], (90, 110, 82))
    c.ellipse(32, 18, 9, 11, (40, 46, 40))
    c.circle(32, 31, 4, BRASS)


def pioneer_coat(c):
    garment(c, (130, 90, 56), (240, 214, 160), long=True)
    c.rect(17, 36, 30, 5, DARK)
    c.rect(28, 35, 8, 7, BRASS)
    c.circle(22, 22, 4, BRASS)


def gambler_vest(c):
    garment(c, (60, 110, 84), (244, 244, 240))
    for y in (26, 34, 42):
        c.circle(32, y, 2.5, BRASS)
    c.rect(37, 28, 8, 11, (244, 244, 240), radius=1)
    c.circle(41, 33, 2, (214, 60, 56))


def scholar_robe(c):
    garment(c, (96, 74, 140), BRASS, long=True)
    c.line(32, 20, 32, 61, 3, BRASS)
    for x, y in ((24, 34), (40, 44), (24, 52)):
        c.circle(x, y, 2.5, BRASS)


def copper_wire(c):
    c.rect(10, 8, 44, 8, WOOD, radius=3)
    c.rect(10, 48, 44, 8, WOOD, radius=3)
    c.rect(18, 16, 28, 32, (214, 128, 72))
    for y in range(20, 48, 6):
        c.line(18, y, 46, y - 3, 2, (150, 80, 40))


def screws(c):
    for x, y in ((16, 14), (38, 8), (30, 30)):
        c.rect(x - 7, y, 16, 7, STEEL, radius=3)
        c.polygon([(x - 2, y + 7), (x + 4, y + 7), (x + 1, y + 28)], METAL)
        c.line(x - 2, y + 12, x + 4, y + 15, 2, DARK)


def adhesive_tape(c):
    c.circle(32, 34, 27, (96, 104, 120))
    c.circle(32, 34, 23, (188, 192, 200))
    c.circle(32, 34, 11, (150, 98, 58))
    c.circle(32, 34, 7, DARK)
    c.line(50, 52, 62, 56, 7, (188, 192, 200))


def glass_jar(c):
    c.rect(18, 4, 28, 10, METAL, radius=3)
    c.rect(12, 14, 40, 48, (90, 150, 170), radius=10)
    c.rect(16, 18, 32, 40, (190, 230, 238), radius=8)
    c.rect(20, 22, 6, 30, (240, 252, 255), radius=3)


def fabric_roll(c):
    c.rect(8, 18, 44, 32, (170, 82, 92), radius=4)
    c.ellipse(52, 34, 8, 16, (200, 110, 118))
    c.ellipse(52, 34, 3, 6, WOOD)
    c.polygon([(8, 46), (34, 50), (30, 62), (6, 58)], (150, 66, 80))


def spring(c):
    for y in range(8, 56, 9):
        c.line(16, y + 6, 48, y, 5, STEEL)
        c.line(48, y, 16, y + 15, 3, METAL_DARK)


def cog(c, cx, cy, radius, color):
    for step in range(8):
        angle = math.radians(step * 45)
        c.line(cx, cy, cx + (radius + 6) * math.cos(angle), cy + (radius + 6) * math.sin(angle),
               8, color)
    c.circle(cx, cy, radius, color)
    c.circle(cx, cy, radius * 0.4, DARK)


def gear(c):
    cog(c, 32, 32, 20, BRASS)


def circuit_board(c):
    c.rect(6, 10, 52, 44, (40, 110, 72), radius=4)
    for x0, y0, x1, y1 in ((12, 18, 30, 18), (30, 18, 30, 34), (30, 34, 52, 34), (12, 46, 40, 46)):
        c.line(x0, y0, x1, y1, 2, BRASS)
    c.rect(36, 16, 16, 12, DARK, radius=2)
    c.rect(14, 26, 10, 14, DARK, radius=2)
    for x in (12, 52):
        c.circle(x, 46, 3, STEEL)


def scrap(c):
    cog(c, 24, 40, 13, METAL)
    c.line(30, 22, 58, 10, 8, STEEL)
    c.polygon([(36, 34), (60, 30), (56, 56), (40, 52)], (170, 112, 72))
    c.circle(48, 42, 4, DARK)


ITEMS = (
    wrench, crowbar, slingshot, nail_gun, hunting_bow, revolver, carbine, shotgun, storm_lance,
    ember_rifle, iron_verdict, work_overalls, lab_coat, hiking_gear, apron, padded_jacket,
    formal_suit, athletic_wear, scout_cloak, pioneer_coat, gambler_vest, scholar_robe,
    copper_wire, screws, adhesive_tape, glass_jar, fabric_roll, spring, gear, circuit_board,
)

# Accelerator icon, enemies and map locations of the outside (64 × 64).


def accelerator(c):
    c.circle(32, 32, 28, DARK)
    c.circle(32, 32, 25, (112, 190, 214))
    c.circle(32, 32, 20, (232, 232, 226))
    c.polygon([(34, 10), (18, 36), (30, 36), (26, 54), (46, 26), (34, 26), (40, 10)], YELLOW)
    c.line(32, 4, 32, 9, 5, DARK)


def feral_dog(c):
    fur, ink = (150, 108, 70), (48, 34, 26)
    c.rect(14, 28, 34, 18, ink, radius=8)
    c.rect(16, 30, 30, 14, fur, radius=6)
    for x in (18, 26, 36, 42):
        c.line(x, 44, x - 2, 60, 5, ink)
    c.polygon([(40, 18), (50, 22), (62, 34), (52, 40), (40, 36)], fur)
    c.polygon([(42, 20), (42, 8), (50, 20)], ink)
    c.circle(50, 28, 2, (255, 214, 80))
    c.line(14, 32, 4, 18, 4, ink)


def hooded(c, coat, lens):
    c.polygon([(10, 62), (18, 38), (46, 38), (54, 62)], shade(coat, 0.7))
    c.circle(32, 26, 18, coat)
    c.circle(32, 30, 12, DARK)
    for x in (27, 37):
        c.circle(x, 28, 3, lens)


def scavenger(c):
    hooded(c, (132, 116, 78), (210, 224, 160))
    c.rect(44, 40, 14, 18, (96, 70, 46), radius=3)


def burrower(c):
    skin, ink = (170, 120, 110), (60, 40, 38)
    c.ellipse(32, 54, 28, 8, (92, 70, 50))
    c.ellipse(32, 36, 20, 22, ink)
    c.ellipse(32, 36, 17, 19, skin)
    for x in (24, 40):
        c.circle(x, 28, 3, DARK)
    c.circle(32, 40, 8, ink)
    for x in (28, 36):
        c.polygon([(x - 3, 34), (x + 3, 34), (x, 43)], (236, 230, 210))
    for x in (8, 56):
        c.polygon([(x - 6, 50), (x, 36), (x + 6, 50)], (222, 214, 190))


def rust_crawler(c):
    rust, ink = (176, 92, 48), (60, 30, 20)
    for x, dx in ((16, -12), (26, -6), (38, 6), (48, 12)):
        c.line(x, 36, x + dx, 56, 4, ink)
    c.ellipse(32, 34, 26, 16, ink)
    c.ellipse(32, 34, 23, 13, rust)
    for x in (22, 32, 42):
        c.line(x, 23, x, 45, 2, shade(rust, 0.7))
    for x in (8, 56):
        c.line(x, 30, x + (6 if x < 32 else -6), 14, 4, ink)
    for x in (27, 37):
        c.circle(x, 42, 3, (255, 214, 80))


def marauder(c):
    hooded(c, (146, 58, 44), (255, 214, 80))
    c.line(52, 6, 52, 60, 4, STEEL)
    c.polygon([(46, 4), (60, 10), (52, 18)], STEEL)


def ash_stalker(c):
    hooded(c, (104, 108, 116), (120, 236, 255))
    for x, y in ((10, 16), (54, 12), (8, 34), (58, 30), (18, 6)):
        c.circle(x, y, 3, (150, 154, 162))


def warlord(c):
    hooded(c, (70, 44, 80), (255, 80, 60))
    c.polygon([(16, 16), (18, 2), (26, 10), (32, 0), (38, 10), (46, 2), (48, 16)], BRASS)
    for x in (8, 46):
        c.rect(x, 40, 12, 8, METAL, radius=3)


def ground(c, color):
    c.circle(32, 32, 30, DARK)
    c.circle(32, 32, 27, color)


def dry_well(c):
    ground(c, (150, 126, 84))
    c.rect(18, 34, 28, 18, (112, 108, 100), radius=3)
    c.ellipse(32, 35, 14, 5, DARK)
    for x in (20, 41):
        c.rect(x, 16, 4, 18, WOOD)
    c.polygon([(14, 20), (32, 8), (50, 20)], (146, 58, 44))


def radio_mast(c):
    ground(c, (86, 116, 140))
    c.line(32, 12, 20, 54, 4, DARK)
    c.line(32, 12, 44, 54, 4, DARK)
    for y in (26, 38, 48):
        c.line(24, y, 40, y, 3, DARK)
    c.circle(32, 12, 5, (255, 90, 70))


def sealed_depot(c):
    ground(c, (110, 120, 96))
    c.polygon([(12, 30), (32, 16), (52, 30)], METAL_DARK)
    c.rect(14, 30, 36, 22, METAL)
    c.rect(24, 36, 16, 16, DARK)
    c.line(22, 38, 42, 50, 4, YELLOW)


def rail_yard(c):
    ground(c, (128, 108, 96))
    c.rect(14, 20, 36, 24, (146, 78, 44), radius=3)
    for x in (22, 32, 42):
        c.line(x, 22, x, 42, 2, (90, 46, 28))
    for x in (22, 42):
        c.circle(x, 47, 6, DARK)
    c.rect(6, 53, 52, 3, STEEL)


def dam(c):
    ground(c, (72, 120, 92))
    c.rect(10, 14, 44, 14, (80, 160, 210))
    c.polygon([(8, 28), (56, 28), (50, 52), (14, 52)], (170, 170, 164))
    for x in (20, 32, 44):
        c.rect(x - 3, 34, 6, 18, (80, 160, 210))


def metro_station(c):
    ground(c, (64, 86, 120))
    c.circle(32, 30, 18, METAL_DARK)
    c.rect(14, 30, 36, 20, METAL_DARK)
    c.rect(20, 22, 24, 24, DARK, radius=5)
    c.rect(23, 26, 18, 9, (150, 210, 240))
    for x in (26, 38):
        c.circle(x, 40, 2.5, YELLOW)
    c.rect(10, 46, 44, 9, (80, 160, 210))


def motorway_stop(c):
    ground(c, (120, 112, 100))
    c.polygon([(12, 58), (26, 14), (38, 14), (52, 58)], DARK)
    for y in (18, 30, 44):
        c.rect(30, y, 4, 8, (236, 236, 232))
    c.rect(44, 12, 4, 26, METAL)
    c.rect(36, 10, 20, 14, (60, 110, 190), radius=3)


def observatory(c):
    ground(c, (70, 62, 110))
    c.circle(32, 34, 18, (214, 220, 228))
    c.rect(12, 34, 40, 20, (112, 108, 100))
    c.line(32, 30, 48, 12, 7, DARK)
    for x, y in ((14, 18), (22, 10), (52, 28)):
        c.circle(x, y, 2, YELLOW)


def village_school(c):
    ground(c, (132, 154, 96))
    c.polygon([(8, 30), (32, 12), (56, 30)], (146, 58, 44))
    c.rect(13, 30, 38, 24, (226, 204, 170))
    c.rect(27, 40, 10, 14, WOOD)
    for x in (17, 41):
        c.rect(x, 35, 7, 7, (80, 160, 210))
    c.circle(32, 24, 4, YELLOW)


def border_post(c):
    ground(c, (168, 120, 70))
    c.rect(10, 22, 16, 32, METAL)
    c.rect(13, 27, 10, 9, DARK)
    c.polygon([(7, 22), (18, 12), (29, 22)], METAL_DARK)
    c.rect(24, 36, 34, 8, (236, 236, 232))
    for x in (28, 40, 52):
        c.rect(x, 36, 6, 8, (200, 60, 50))
    c.rect(50, 44, 5, 12, DARK)


OUTSIDE = (
    feral_dog, scavenger, burrower, rust_crawler, marauder, ash_stalker, warlord, dry_well,
    radio_mast, sealed_depot, rail_yard, dam, metro_station, motorway_stop, observatory,
    village_school, border_post,
)

# Pets (icon: head; `_walk`: side view), the service robot and the crates (64 × 64).


def pet_head(c, fur, ears, muzzle=None):
    """Front view of a furry or feathered head; `ears`: pointed, round, long, tufts or none."""
    ink, dark = (40, 30, 28), shade(fur, 0.65)
    for side in (-1, 1):
        x = 32 + side * 15
        if ears == "pointed":
            c.polygon([(x - 9, 28), (x + side * 5, 4), (x + 9, 28)], ink)
            c.polygon([(x - 5, 26), (x + side * 3, 11), (x + 5, 26)], fur)
        elif ears == "round":
            c.circle(x, 20, 10, ink)
            c.circle(x, 20, 7, dark)
        elif ears == "long":
            c.ellipse(32 + side * 10, 16, 7, 16, ink)
            c.ellipse(32 + side * 10, 16, 4, 13, shade(fur, 1.15))
        elif ears == "tufts":
            c.polygon([(x - 6, 22), (x + side * 8, 8), (x + 6, 22)], dark)
    c.ellipse(32, 38, 23, 22, ink)
    c.ellipse(32, 38, 20, 19, fur)
    if muzzle:
        c.ellipse(32, 47, 11, 8, muzzle)
    for x in (23, 41):
        c.circle(x, 33, 4, ink)
        c.circle(x + 1, 32, 1.3, (255, 255, 255))


def snout(c):
    c.ellipse(32, 44, 4, 3, DARK)
    c.line(32, 46, 32, 51, 2, DARK)


def beak(c, color):
    c.polygon([(26, 39), (38, 39), (32, 52)], color)


def pet_walker(c, fur, tail, ears, legs=True):
    """Side view of a four-legged pet facing right."""
    ink = (40, 30, 28)
    if tail == "bushy":
        c.ellipse(11, 30, 10, 8, ink)
        c.ellipse(11, 30, 8, 6, shade(fur, 1.2))
    elif tail == "thin":
        c.line(16, 36, 6, 18, 4, ink)
    elif tail == "puff":
        c.circle(13, 36, 6, (236, 236, 232))
    if legs:
        for x, dx in ((18, -3), (25, 3), (36, -3), (43, 3)):
            c.line(x, 44, x + dx, 58, 5, ink)
    c.ellipse(30, 40, 19, 12, ink)
    c.ellipse(30, 40, 17, 10, fur)
    if ears == "long":
        c.ellipse(44, 14, 4, 11, ink)
    else:
        c.polygon([(40, 24), (44, 10), (50, 24)], ink)
    c.circle(48, 28, 12, ink)
    c.circle(48, 28, 10, fur)
    c.circle(52, 26, 2, ink)
    c.circle(59, 31, 3, ink)


def bird_walker(c, body, wing, bill):
    ink = (40, 30, 28)
    c.polygon([(18, 40), (2, 56), (22, 50)], shade(wing, 0.8))
    for x in (28, 38):
        c.line(x, 50, x, 60, 3, bill)
    c.ellipse(30, 38, 18, 15, ink)
    c.ellipse(30, 38, 16, 13, body)
    c.ellipse(26, 40, 11, 8, wing)
    c.circle(44, 22, 12, ink)
    c.circle(44, 22, 10, body)
    c.circle(47, 20, 2.5, ink)
    c.polygon([(53, 21), (62, 27), (52, 29)], bill)


def tortoise_walker(c):
    skin, shell_color, ink = (130, 150, 90), (122, 96, 56), (40, 30, 28)
    for x in (16, 40):
        c.rect(x, 44, 9, 13, skin, radius=3)
    c.circle(54, 38, 8, ink)
    c.circle(54, 38, 6, skin)
    c.circle(56, 36, 1.5, ink)
    c.ellipse(30, 38, 22, 17, ink)
    c.ellipse(30, 38, 20, 15, shell_color)
    for x, y in ((22, 34), (36, 32), (29, 44), (42, 43), (16, 43)):
        c.circle(x, y, 4, shade(shell_color, 1.3))


# name: (fur, ears, muzzle, tail) of the four-legged pets.
FURRY = {
    "terrier": ((214, 190, 150), "pointed", (238, 226, 200), "thin"),
    "tabby_cat": ((170, 124, 76), "pointed", (226, 204, 170), "thin"),
    "ferret": ((150, 112, 82), "round", (236, 228, 214), "bushy"),
    "shepherd_dog": ((128, 88, 52), "pointed", (60, 46, 36), "bushy"),
    "siamese_cat": ((226, 214, 188), "pointed", (112, 84, 68), "thin"),
    "husky": ((120, 128, 142), "pointed", (240, 242, 246), "bushy"),
    "rabbit": ((196, 176, 160), "long", (236, 226, 216), "puff"),
    "fox": ((168, 174, 186), "pointed", (244, 246, 248), "bushy"),
}
# name: (body, wing, bill, ears) of the birds.
BIRDS = {
    "parrot": ((84, 170, 90), (60, 120, 190), (236, 180, 60), "none"),
    "raven": ((58, 60, 74), (36, 38, 50), (120, 120, 130), "none"),
    "owl": ((140, 106, 72), (104, 76, 50), (236, 180, 60), "tufts"),
    "snow_owl": ((240, 242, 244), (206, 212, 222), (80, 80, 90), "none"),
}


def pet_icons():
    """The icon and the walking sprite of every pet."""
    icons = {}
    for name, (fur, ears, muzzle, tail) in FURRY.items():
        icons[name] = lambda c, f=fur, e=ears, m=muzzle: (pet_head(c, f, e, m), snout(c))
        icons[f"{name}_walk"] = lambda c, f=fur, t=tail, e=ears: pet_walker(c, f, t, e)
    for name, (body, wing, bill, ears) in BIRDS.items():
        icons[name] = lambda c, b=body, e=ears, k=bill: (pet_head(c, b, e), beak(c, k))
        icons[f"{name}_walk"] = lambda c, b=body, w=wing, k=bill: bird_walker(c, b, w, k)
    green = (130, 150, 90)
    icons["tortoise"] = lambda c: (pet_head(c, green, "none"), c.line(26, 48, 38, 48, 2, DARK))
    icons["tortoise_walk"] = tortoise_walker
    return icons


def service_bot(c):
    c.line(32, 4, 32, 14, 3, METAL_DARK)
    c.circle(32, 5, 4, (240, 90, 80))
    c.rect(16, 12, 32, 22, DARK, radius=8)
    c.rect(19, 15, 26, 16, STEEL, radius=6)
    for x in (27, 37):
        c.circle(x, 23, 3.5, (110, 230, 240))
    c.rect(14, 33, 36, 20, METAL_DARK, radius=5)
    c.rect(22, 37, 20, 10, YELLOW, radius=3)
    for x in (8, 50):
        c.rect(x, 36, 6, 14, METAL, radius=3)
    for x in (20, 44):
        c.circle(x, 55, 7, DARK)
        c.circle(x, 55, 2.5, METAL)


def crate_box(c, color, band):
    c.rect(6, 16, 52, 42, DARK, radius=4)
    c.rect(9, 19, 46, 36, color)
    for y in (24, 46):
        c.rect(9, y, 46, 5, band)
    c.line(11, 53, 53, 21, 4, shade(color, 0.7))
    c.rect(4, 12, 56, 9, shade(color, 1.15), radius=2)


def supply_crate(c):
    crate_box(c, WOOD, METAL_DARK)
    c.circle(32, 37, 9, YELLOW)
    c.polygon([(34, 30), (27, 39), (32, 39), (30, 45), (38, 35), (33, 35)], DARK)


def pet_crate(c):
    crate_box(c, (176, 126, 76), (96, 120, 110))
    c.ellipse(32, 41, 8, 6, DARK)
    for x, y in ((22, 34), (28, 28), (36, 28), (42, 34)):
        c.circle(x, y, 3.5, DARK)


ICONS = {
    **{draw.__name__: draw for draw in ITEMS + OUTSIDE},
    "icon_accelerator": accelerator,
    "icon_scrap": scrap,
    "icon_medkit": medkit,
    "icon_antirad": antirad,
    "icon_power": bolt,
    "icon_water": drop,
    "icon_food": apple,
    "icon_cells": battery,
    "fire": flame,
    "rats": rat,
    "raiders": raider,
    "gleaners": gleaners,
    "borers": borers,
    "leeches": leeches,
    **pet_icons(),
    "service_bot": service_bot,
    "supply_crate": supply_crate,
    "pet_crate": pet_crate,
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


def bed(c, x, y, blanket):
    c.rect(x, y + 6, 72, 7, METAL, radius=2)
    for post in (x + 2, x + 66):
        c.rect(post, y + 12, 4, FLOOR - y - 12, METAL_DARK)
    c.rect(x + 2, y - 3, 68, 10, (232, 234, 238), radius=4)
    c.rect(x + 30, y - 5, 40, 12, blanket, radius=4)
    c.rect(x + 4, y - 8, 18, 9, (250, 250, 246), radius=4)


def shelf_of_vials(c, x, y, level, colors):
    c.rect(x, y, 52, 4, METAL)
    for i in range(3 + (level > 1)):
        c.rect(x + 3 + i * 12, y - 15, 8, 15, colors[i % len(colors)], radius=3)
        c.rect(x + 4 + i * 12, y - 18, 6, 4, METAL_DARK)


def infirmary(c, x, level):
    bed(c, x + 14, 90, (110, 190, 180))
    c.line(x + 96, 40, x + 96, FLOOR, 4, METAL)
    c.rect(x + 87, 38, 18, 24, (196, 226, 236), radius=5)
    c.rect(x + 87, 50 - level * 2, 18, 12 + level * 2, (214, 92, 88), radius=4)
    c.rect(x + 120, 34, 50, 44, (228, 232, 236), radius=4)
    c.rect(x + 140, 42, 10, 28, (58, 158, 92))
    c.rect(x + 131, 51, 28, 10, (58, 158, 92))
    c.rect(x + 126, 88, 40, 26, METAL_DARK, radius=4)
    c.rect(x + 130, 92, 32, 5, METAL)


def laboratory(c, x, level):
    c.rect(x + 14, 86, 130, 7, (208, 200, 188), radius=2)
    for leg in (20, 132):
        c.rect(x + leg, 92, 6, 22, METAL_DARK)
    for i, color in enumerate(((110, 220, 140), (240, 156, 52), (150, 130, 240))[: level + 1]):
        left = x + 28 + i * 34
        c.polygon([(left, 86), (left + 26, 86), (left + 16, 66), (left + 10, 66)], color)
        c.rect(left + 10, 54, 6, 13, (200, 230, 240))
        c.circle(left + 13, 46 - i * 3, 2.5, color, 150)
    c.line(x + 41, 56, x + 75, 40, 4, METAL)
    shelf_of_vials(c, x + 122, 52, level, ((240, 190, 70), (110, 188, 80), (100, 170, 220)))
    c.rect(x + 154, 66, 26, 48, (90, 108, 128), radius=4)
    c.circle(x + 167, 80, 6, (240, 214, 80))


def radio(c, x, level):
    c.line(x + 34, 114, x + 46, 24, 4, METAL)
    c.line(x + 58, 114, x + 46, 24, 4, METAL)
    for y in (48, 74, 98):
        c.line(x + 40, y, x + 52, y, 3, METAL_DARK)
    c.circle(x + 46, 22, 5, (240, 90, 80))
    for i in range(level):
        radius = 12 + i * 7
        for side in (-1, 1):
            c.line(x + 46 + side * radius, 22 - radius / 2, x + 46 + side * radius,
                   22 + radius / 2, 3, YELLOW)
    c.rect(x + 82, 84, 96, 8, (150, 96, 62), radius=2)
    for leg in (86, 168):
        c.rect(x + leg, 92, 6, 22, (122, 76, 50))
    c.rect(x + 94, 54, 60, 30, (60, 68, 84), radius=5)
    for i in range(4):
        c.circle(x + 104 + i * 13, 76, 4, METAL)
    c.rect(x + 102, 60, 44, 8, (130, 230, 160), radius=2)
    c.line(x + 164, 84, x + 164, 64, 4, DARK)
    c.ellipse(x + 164, 60, 7, 10, METAL_DARK)


def weight_room(c, x, level):
    c.rect(x + 20, 92, 70, 9, (170, 60, 56), radius=4)
    for leg in (26, 80):
        c.rect(x + leg, 100, 5, 14, METAL_DARK)
    for post in (26, 84):
        c.rect(x + post, 54, 5, 40, METAL_DARK)
    c.line(x + 12, 56, x + 100, 56, 5, METAL)
    for dx in (14, 98):
        c.circle(x + dx, 56, 11 + level * 2, DARK)
        c.circle(x + dx, 56, 4, METAL)
    c.rect(x + 118, 70, 62, 5, METAL)
    c.rect(x + 118, 98, 62, 5, METAL)
    for i in range(3):
        for y in (64, 92):
            c.circle(x + 128 + i * 20, y, 6, DARK)
    for post in (118, 176):
        c.rect(x + post, 66, 4, 48, METAL_DARK)


def lookout(c, x, level):
    c.rect(x + 18, 28, 86, 50, (44, 50, 62), radius=5)
    c.rect(x + 23, 33, 76, 40, (120, 180, 220))
    c.polygon([(x + 23, 73), (x + 48, 52), (x + 66, 66), (x + 80, 56), (x + 99, 73)], (84, 112, 90))
    c.circle(x + 84, 43, 6, (255, 232, 150))
    for foot in (122, 148, 170):
        c.line(x + 146, 76, x + foot, FLOOR - 2, 4, METAL_DARK)
    c.line(x + 116, 80, x + 164, 62, 13 + level, METAL)
    c.circle(x + 168, 60, 9, DARK)
    c.circle(x + 168, 60, 5, (150, 220, 250))
    c.rect(x + 30, 90, 44, 24, (150, 96, 62), radius=3)


def cardio_room(c, x, level):
    c.rect(x + 14, 100, 90, 14, DARK, radius=7)
    c.rect(x + 20, 102, 78, 5, METAL_DARK)
    c.line(x + 92, 100, x + 100, 54, 6, METAL)
    c.rect(x + 82, 46, 34, 14, (60, 68, 84), radius=4)
    c.rect(x + 88, 49, 8 + level * 5, 6, (130, 230, 160))
    for cx in (130, 170):
        c.circle(x + cx, 96, 17, DARK)
        c.circle(x + cx, 96, 12, METAL)
        c.circle(x + cx, 96, 3, DARK)
    c.line(x + 130, 96, x + 150, 70, 5, (170, 60, 56))
    c.line(x + 150, 70, x + 170, 96, 5, (170, 60, 56))
    c.line(x + 150, 70, x + 146, 60, 4, METAL)
    c.rect(x + 138, 56, 16, 5, DARK, radius=2)


def library(c, x, level):
    covers = ((190, 76, 66), (86, 130, 190), (96, 150, 106), (222, 176, 80))
    for left in (14, 72):
        c.rect(x + left, 30, 52, 84, (122, 76, 50), radius=3)
        for row in range(3):
            y = 36 + row * 26
            c.rect(x + left + 4, y, 44, 22, (70, 46, 34))
            for i in range(5 + level // 2):
                height = 15 + (i + row) % 3 * 2
                c.rect(x + left + 5 + i * 7, y + 22 - height, 6, height, covers[(i + row) % 4])
    c.rect(x + 136, 88, 44, 6, (150, 96, 62), radius=2)
    c.rect(x + 154, 94, 6, 20, (122, 76, 50))
    c.polygon([(x + 142, 88), (x + 157, 82), (x + 157, 88)], (244, 244, 240))
    c.polygon([(x + 172, 88), (x + 157, 82), (x + 157, 88)], (232, 232, 226))


def games_room(c, x, level):
    c.rect(x + 16, 84, 108, 7, (150, 96, 62), radius=2)
    for leg in (22, 112):
        c.rect(x + leg, 90, 6, 24, (122, 76, 50))
    c.rect(x + 36, 76, 22, 8, METAL_DARK, radius=2)
    for i in range(level + 1):
        c.circle(x + 70 + i * 13, 79, 5, METAL)
        c.circle(x + 70 + i * 13, 79, 2, DARK)
    c.rect(x + 20, 32, 88, 36, (170, 140, 104), radius=3)
    for i in range(4):
        left = x + 30 + i * 20
        c.line(left, 40, left, 58, 3, METAL_DARK)
        c.circle(left, 40, 4, METAL)
    for radius, color in ((24, (244, 244, 240)), (17, (214, 60, 56)), (10, (244, 244, 240)),
                          (4, (214, 60, 56))):
        c.circle(x + 152, 56, radius, color)
    c.line(x + 154, 54, x + 172, 40, 3, DARK)


def lounge(c, x, level):
    seat = ((150, 90, 130), (90, 130, 160), (180, 120, 70))[level - 1]
    c.rect(x + 16, 72, 96, 30, shade(seat, 0.8), radius=10)
    c.rect(x + 22, 88, 84, 18, seat, radius=6)
    for arm in (12, 102):
        c.rect(x + arm, 82, 16, 26, shade(seat, 1.15), radius=6)
    for leg in (22, 100):
        c.rect(x + leg, 106, 6, 8, DARK)
    c.rect(x + 126, 34, 34, 56, (214, 170, 100), radius=4)
    c.rect(x + 130, 38, 26, 48, (190, 220, 232), radius=3)
    c.line(x + 134, 62, x + 148, 46, 3, (244, 250, 252))
    c.rect(x + 166, 92, 16, 22, (170, 92, 60), radius=3)
    for dx, dy in ((174, 76), (167, 84), (180, 84)):
        c.ellipse(x + dx, dy, 7, 10, (96, 170, 90))


def card_room(c, x, level):
    c.ellipse(x + 76, 84, 54, 13, (122, 76, 50))
    c.ellipse(x + 76, 82, 46, 9, (60, 130, 90))
    c.rect(x + 72, 92, 9, 22, (122, 76, 50))
    c.rect(x + 56, 108, 40, 6, (100, 64, 44), radius=2)
    for i in range(level + 2):
        c.rect(x + 46 + i * 13, 76 + i % 2 * 4, 9, 7, (244, 244, 240), radius=1)
    for left in (8, 130):
        c.rect(x + left, 96, 18, 6, (170, 60, 56), radius=2)
        c.rect(x + left + 6, 100, 5, 14, METAL_DARK)
    c.rect(x + 148, 40, 32, 32, (244, 244, 240), radius=6)
    for dx, dy in ((156, 48), (164, 56), (172, 64), (172, 48), (156, 64)):
        c.circle(x + dx, dy, 3, DARK)


def power_station(c, x, level):
    c.rect(x + 16, 40, 70, 74, METAL_DARK, radius=8)
    c.circle(x + 51, 72, 24, DARK)
    c.circle(x + 51, 72, 18, (90, 220, 240))
    c.circle(x + 51, 72, 7 + level * 2, (220, 250, 255))
    c.rect(x + 24, 100, 54, 6, YELLOW, radius=2)
    for i in range(3):
        left = x + 100 + i * 28
        c.rect(left, 58, 18, 56, (60, 68, 84), radius=5)
        for j in range(level + 1):
            c.rect(left - 2, 64 + j * 11, 22, 5, (214, 128, 52), radius=2)
        c.line(left + 9, 58, left + 9, 30, 4, METAL)
        c.circle(left + 9, 30, 5, YELLOW)
    c.line(x + 51, 40, x + 51, 30, 5, METAL)
    c.line(x + 51, 30, x + 165, 30, 4, METAL)


def purifier(c, x, level):
    for i in range(3):
        left = x + 16 + i * 40
        c.rect(left, 30, 30, 84, (80, 94, 114), radius=12)
        c.rect(left + 5, 40, 20, 62, (168, 214, 240), radius=8)
        for j in range(level + 1):
            c.rect(left + 5, 50 + j * 13, 20, 6, ((208, 180, 120), (60, 70, 84))[j % 2])
    c.line(x + 46, 34, x + 56, 34, 7, METAL)
    c.line(x + 86, 108, x + 96, 108, 7, METAL)
    c.line(x + 126, 34, x + 158, 34, 7, METAL)
    c.line(x + 158, 34, x + 158, 80, 7, METAL)
    c.rect(x + 140, 80, 38, 34, (58, 150, 214), radius=8)
    c.rect(x + 140, 80, 38, 6, (158, 220, 250))


def greenhouse(c, x, level):
    for y in (60, 102):
        c.rect(x + 12, y - 40, 168, 4, (214, 130, 230))
        c.polygon([(x + 16, y - 36), (x + 176, y - 36), (x + 184, y), (x + 8, y)],
                  (220, 150, 240), 36)
        c.rect(x + 12, y, 168, 11, (122, 76, 50), radius=3)
        for i in range(7):
            cx, height = x + 24 + i * 24, 10 + level * 3 + (i % 3) * 2
            c.line(cx, y, cx, y - height, 3, (72, 140, 66))
            c.ellipse(cx - 5, y - height + 4, 6, 4, (96, 190, 76))
            c.ellipse(cx + 5, y - height, 6, 4, (120, 210, 90))
            if (i + level) % 3 == 0:
                c.circle(cx, y - height - 3, 3, (228, 90, 62))


def hydroponics(c, x, level):
    # Two shelves of plants over troughs of water, fed by a tank on the right.
    for y in (58, 100):
        c.rect(x + 12, y - 36, 122, 4, (214, 130, 230))
        c.rect(x + 12, y, 122, 12, (58, 150, 214), radius=4)
        c.rect(x + 12, y, 122, 3, (158, 220, 250))
        for i in range(5):
            cx, height = x + 24 + i * 24, 8 + level * 3 + (i % 2) * 3
            c.line(cx, y, cx, y - height, 3, (72, 140, 66))
            c.ellipse(cx - 5, y - height + 3, 6, 4, (96, 190, 76))
            c.ellipse(cx + 5, y - height, 6, 4, (120, 210, 90))
    c.rect(x + 146, 40, 34, 74, METAL, radius=8)
    c.rect(x + 152, 52 + 6 * (3 - level), 22, 56 - 6 * (3 - level), (58, 150, 214), radius=5)
    c.line(x + 134, 106, x + 146, 106, 5, METAL_DARK)
    c.line(x + 134, 64, x + 146, 64, 5, METAL_DARK)


def weapon_workshop(c, x, level):
    c.rect(x + 14, 84, 120, 8, (150, 96, 62), radius=2)
    for leg in (20, 122):
        c.rect(x + leg, 92, 7, 22, METAL_DARK)
    c.rect(x + 26, 70, 26, 14, METAL, radius=3)
    c.line(x + 60, 80, x + 118, 74, 6, DARK)
    c.rect(x + 96, 78, 12, 7, (150, 96, 62))
    c.rect(x + 16, 28, 104, 34, (60, 52, 46), radius=4)
    for i in range(level + 2):
        left = x + 26 + i * 18
        c.line(left, 56, left + 6, 34, 4, STEEL)
        c.rect(left - 2, 52, 6, 8, (150, 96, 62))
    c.rect(x + 142, 76, 38, 38, (90, 40, 36), radius=4)
    for y in (84, 96):
        c.rect(x + 148, y, 26, 6, METAL, radius=2)


def outfit_workshop(c, x, level):
    c.rect(x + 14, 86, 90, 7, (208, 200, 188), radius=2)
    for leg in (20, 92):
        c.rect(x + leg, 92, 6, 22, METAL_DARK)
    c.rect(x + 34, 62, 46, 14, (70, 80, 96), radius=5)
    c.rect(x + 68, 70, 12, 16, (70, 80, 96))
    c.line(x + 40, 76, x + 40, 84, 2, STEEL)
    c.circle(x + 80, 60, 6, (190, 64, 56))
    c.line(x + 136, 90, x + 136, FLOOR, 5, (122, 76, 50))
    dress = ((170, 82, 92), (86, 130, 190), (150, 90, 160))[level - 1]
    c.circle(x + 136, 38, 7, (214, 190, 160))
    c.polygon([(x + 124, 48), (x + 148, 48), (x + 142, 68), (x + 152, 92), (x + 120, 92),
               (x + 130, 68)], dress)
    for i in range(3):
        c.ellipse(x + 168, 56 + i * 20, 12, 8, ((96, 150, 106), (222, 176, 80), dress)[i])


def theme_workshop(c, x, level):
    c.line(x + 34, 36, x + 20, FLOOR, 4, (150, 96, 62))
    c.line(x + 66, 36, x + 80, FLOOR, 4, (150, 96, 62))
    c.rect(x + 22, 40, 56, 44, (244, 244, 236), radius=2)
    c.polygon([(x + 26, 80), (x + 44, 56), (x + 58, 72), (x + 66, 64), (x + 74, 80)],
              (96, 150, 106))
    c.circle(x + 64, 50, 6, (240, 190, 70))
    c.rect(x + 96, 86, 84, 7, (150, 96, 62), radius=2)
    for leg in (100, 170):
        c.rect(x + leg, 92, 6, 22, (122, 76, 50))
    paints = ((226, 92, 70), (110, 188, 80), (100, 170, 220), (240, 190, 70))
    for i in range(level + 1):
        c.rect(x + 102 + i * 18, 70, 13, 16, METAL, radius=3)
        c.rect(x + 102 + i * 18, 70, 13, 5, paints[i], radius=2)
    for i in range(3):
        c.rect(x + 104 + i * 26, 28 + i % 2 * 8, 18, 24, paints[i], radius=2)


LIGHT_WOOD = (176, 126, 76)


def rustic(c, x, level):
    """Wooden beams and plank floor."""
    for left in (10, 90, 178):
        c.rect(x + left, 12, 8, 102, (112, 74, 46))
        c.rect(x + left + 2, 12, 2, 102, LIGHT_WOOD)
    c.rect(x, 12, 192, 7, (112, 74, 46))
    for i in range(8):
        c.rect(x + i * 24, FLOOR, 23, 5, LIGHT_WOOD if i % 2 else (150, 98, 58))


def neon(c, x, level):
    """Glowing tubes along the walls."""
    for y, color in ((18, (255, 70, 190)), (66, (70, 230, 255))):
        c.rect(x + 8, y - 3, 176, 9, color, 60)
        c.rect(x + 8, y, 176, 3, color)
    c.line(x + 100, 46, x + 112, 28, 3, (255, 240, 120))
    c.line(x + 112, 28, x + 124, 46, 3, (255, 240, 120))


def greenery(c, x, level):
    """Vines hanging from the ceiling and pots on the floor."""
    for i, left in enumerate((16, 62, 118, 172)):
        length = 20 + (i + level) % 3 * 10
        c.line(x + left, 12, x + left + 4, 12 + length, 3, (72, 140, 66))
        for y in range(18, 12 + length, 8):
            c.ellipse(x + left + (y % 16) - 4, y, 6, 3, (110, 196, 80))
    for left in (6, 170):
        c.rect(x + left, 104, 16, 10, (170, 92, 60), radius=2)
        for dx, dy in ((4, 98), (12, 96), (8, 90)):
            c.ellipse(x + left + dx, dy, 6, 7, (96, 170, 90))


def swatch(c, back):
    """Framed square of wall, the base of a theme icon."""
    c.rect(4, 4, 56, 56, OUTLINE_DARK, radius=9)
    c.rect(7, 7, 50, 50, back, radius=7)


def rustic_icon(c):
    """A beam, its braces and a plank floor."""
    swatch(c, (128, 94, 66))
    c.rect(10, 11, 44, 7, (112, 74, 46))
    for left in (13, 44):
        c.rect(left, 14, 7, 33, (112, 74, 46))
        c.rect(left + 2, 14, 2, 33, LIGHT_WOOD)
    c.line(20, 30, 32, 18, 4, (112, 74, 46))
    c.line(44, 30, 32, 18, 4, (112, 74, 46))
    for i in range(3):
        c.rect(9 + i * 16, 47, 14, 7, LIGHT_WOOD if i % 2 else (150, 98, 58))


def neon_icon(c):
    """Two glowing tubes around a zigzag."""
    swatch(c, (34, 30, 58))
    for y, color in ((15, (255, 70, 190)), (47, (70, 230, 255))):
        c.rect(11, y - 3, 42, 9, color, 70)
        c.rect(13, y, 38, 3, color)
    c.line(17, 38, 26, 25, 4, (255, 240, 120))
    c.line(26, 25, 35, 38, 4, (255, 240, 120))
    c.line(35, 38, 46, 25, 4, (255, 240, 120))


def greenery_icon(c):
    """Vines hanging above a potted plant."""
    swatch(c, (62, 96, 70))
    for left, length in ((14, 22), (24, 12), (48, 26)):
        c.line(left, 8, left + 2, 8 + length, 3, (40, 92, 44))
        for y in range(14, 9 + length, 7):
            c.ellipse(left + (y % 14) - 2, y, 5, 3, (140, 216, 100))
    for dx, dy in ((27, 37), (37, 35), (32, 29)):
        c.ellipse(dx, dy, 6, 8, (110, 196, 80))
    c.polygon([(23, 42), (41, 42), (37, 55), (27, 55)], (190, 104, 66))
    c.rect(21, 40, 22, 5, (214, 130, 84), radius=2)


# Icons of the themes of the `base` pack, shown by the interface (workshop, plans).
def lanterns_icon(c):
    c.line(2, 10, 62, 10, 3, (60, 46, 36))
    for x, drop, color in ((18, 20, (232, 96, 64)), (46, 28, (240, 190, 70))):
        c.line(x, 10, x, drop, 2, (60, 46, 36))
        c.ellipse(x, drop + 14, 12, 14, DARK)
        c.ellipse(x, drop + 14, 10, 12, color)
        c.rect(x - 7, drop - 2, 14, 5, METAL_DARK)
        c.rect(x - 7, drop + 25, 14, 5, METAL_DARK)


THEME_ICONS = {"rustic": rustic_icon, "neon": neon_icon, "greenery": greenery_icon,
               "lanterns": lanterns_icon}


def lanterns(c, x, level):
    """A string of paper lanterns under the ceiling."""
    c.line(x + 4, 16, x + 188, 16, 2, (60, 46, 36))
    colors = ((232, 96, 64), (240, 190, 70), (120, 190, 170))
    for i in range(5):
        left = x + 22 + i * 37
        drop = 25 + i % 2 * 6
        color = colors[i % 3]
        c.line(left, 16, left, drop, 2, (60, 46, 36))
        c.circle(left, drop + 7, 12, color, 60)
        c.ellipse(left, drop + 7, 6, 8, color)
        c.rect(left - 4, drop - 2, 8, 3, DARK)
        c.rect(left - 4, drop + 13, 8, 3, DARK)


def theme_icon(theme):
    """PNG of the 64 × 64 icon of `theme`, or `None` without a drawing."""
    if theme not in THEME_ICONS:
        return None
    canvas = Canvas(64, 64)
    THEME_ICONS[theme](canvas)
    return canvas.png()


# Back wall colour and decoration of each theme of the `base` pack.
THEMES = {
    "rustic": ((128, 94, 66), rustic),
    "neon": ((34, 30, 58), neon),
    "greenery": ((62, 96, 70), greenery),
    "lanterns": ((44, 46, 78), lanterns),
}


def warden_office(c, x, level):
    wood, edge = (150, 98, 58), (100, 64, 40)
    c.rect(x + 18, 26, 70, 40, edge, radius=3)
    c.rect(x + 22, 30, 62, 32, (206, 196, 158))
    for a, b, d, e in ((28, 54, 42, 38), (42, 38, 60, 48), (60, 48, 76, 34)):
        c.line(x + a, b, x + d, e, 2, (146, 58, 44))
    for px, py in ((28, 54), (60, 48), (76, 34)):
        c.circle(x + px, py, 3, (190, 40, 40))
    c.rect(x + 58, 88, 88, 7, wood)
    for left in (62, 136):
        c.rect(x + left, 95, 6, 19, edge)
    c.rect(x + 70, 74, 30, 14, METAL_DARK, radius=3)
    c.circle(x + 78, 81, 4, TRIMS[level - 1])
    c.line(x + 96, 74, x + 108, 56, 2, METAL)
    c.rect(x + 112, 84, 24, 4, (232, 232, 226))
    c.rect(x + 156, 56, 24, 58, METAL, radius=2)
    for y in range(60, 60 + level * 16, 16):
        c.rect(x + 159, y, 18, 12, METAL_DARK)
        c.rect(x + 164, y + 4, 8, 2, STEEL)


def hair_salon(c, x, level):
    wood = (150, 98, 58)
    glass, shine = (156, 204, 214), (214, 238, 240)
    # Tall mirror above the counter, with a shelf of dye jars beside it.
    c.rect(x + 20, 24, 48, 64, TRIMS[level - 1], radius=12)
    c.rect(x + 24, 28, 40, 56, glass, radius=9)
    c.line(x + 30, 60, x + 48, 34, 3, shine)
    c.rect(x + 14, 88, 60, 7, wood)
    for left in (18, 66):
        c.rect(x + left, 95, 4, 19, (100, 64, 40))
    c.rect(x + 132, 52, 48, 4, wood)
    for i, color in enumerate(((196, 70, 90), (86, 128, 192), (214, 168, 62))):
        c.rect(x + 136 + i * 15, 38, 10, 14, color, radius=3)
        c.rect(x + 138 + i * 15, 34, 6, 4, METAL)
    # Swivel chair.
    c.rect(x + 88, 58, 12, 36, (168, 62, 66), radius=5)
    c.rect(x + 88, 86, 34, 10, (188, 74, 76), radius=4)
    c.line(x + 105, 96, x + 105, 108, 5, METAL)
    c.rect(x + 92, 108, 28, 5, METAL_DARK, radius=2)
    c.line(x + 116, 80, x + 128, 80, 3, METAL)
    # Washbasin, and towels for the higher levels.
    c.rect(x + 146, 82, 32, 10, (224, 228, 226), radius=4)
    c.rect(x + 158, 92, 8, 22, METAL)
    c.line(x + 174, 82, x + 174, 72, 3, METAL)
    c.line(x + 174, 72, x + 164, 72, 3, METAL)
    for i in range(level):
        c.rect(x + 150, 66 - i * 6, 14, 5, ((232, 232, 226), (190, 210, 196))[i % 2])


# Back wall colour and furniture of each room of the `base` pack.
ROOMS = {
    "hair_salon": ((104, 72, 88), hair_salon),
    "warden_office": ((86, 82, 100), warden_office),
    "generator": ((86, 72, 66), generator),
    "water_plant": ((56, 80, 100), water_plant),
    "kitchen": ((104, 90, 70), kitchen),
    "dormitory": ((80, 70, 102), dormitory),
    "storage": ((80, 82, 76), storage),
    "entrance": ((72, 80, 92), entrance),
    "infirmary": ((84, 108, 112), infirmary),
    "laboratory": ((66, 92, 84), laboratory),
    "radio": ((74, 64, 92), radio),
    "weight_room": ((108, 68, 62), weight_room),
    "lookout": ((58, 74, 96), lookout),
    "cardio_room": ((104, 78, 58), cardio_room),
    "library": ((94, 72, 64), library),
    "games_room": ((76, 88, 70), games_room),
    "lounge": ((110, 74, 96), lounge),
    "card_room": ((60, 86, 82), card_room),
    "power_station": ((68, 70, 88), power_station),
    "purifier": ((62, 96, 108), purifier),
    "greenhouse": ((66, 82, 66), greenhouse),
    "hydroponics": ((58, 86, 82), hydroponics),
    "weapon_workshop": ((88, 70, 66), weapon_workshop),
    "outfit_workshop": ((102, 76, 96), outfit_workshop),
    "theme_workshop": ((74, 84, 108), theme_workshop),
}
ROOM_NAME = re.compile(r"^([a-z_]+?)_l([123])(?:_w([123]))?$")


def drawing(stem, width, height):
    """PNG of the drawing for the image `stem` of `width` × `height`, or `None`."""
    if stem in ICONS and width == 64:
        canvas = Canvas(width, height)
        ICONS[stem](canvas)
        return canvas.png()
    match = ROOM_NAME.match(stem)
    if not match:
        return None
    theme, decorate = None, None
    room = match[1]
    for name, (color, decoration) in THEMES.items():
        if room.startswith(f"{name}_"):
            room, theme, decorate = room[len(name) + 1 :], color, decoration
    if room not in ROOMS:
        return None
    wall, furniture = ROOMS[room]
    wall = theme or wall
    level = int(match[2])
    canvas = Canvas(width, height)
    shell(canvas, wall, level)
    for module in range(width // 192):
        lamp(canvas, module * 192 + 96, level)
        furniture(canvas, module * 192, level)
        if decorate:
            decorate(canvas, module * 192, level)
    return canvas.png()
