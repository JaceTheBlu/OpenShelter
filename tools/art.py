#!/usr/bin/env python3
"""Original drawings of the `base` pack, used by `tools/make_placeholders.py`.

A small software rasterizer (polygons, supersampled for smooth edges) and the drawings: resource
and item icons, incident badges, enemies, map locations and room themes (room interiors: `room_art.py`). An image whose name has no drawing here keeps the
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


# Room themes: the decoration drawn over a room of `room_art.py`.

FLOOR = 114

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
    # Imported here: `room_art` uses the canvas and the colours of this module.
    import room_art

    theme, decorate = None, None
    room = match[1]
    for name, (color, decoration) in THEMES.items():
        if room.startswith(f"{name}_"):
            room, theme, decorate = room[len(name) + 1 :], color, decoration
    if room not in room_art.ROOMS:
        return None
    canvas = Canvas(width, height)
    room_art.draw_room(canvas, room, int(match[2]), theme, decorate)
    return canvas.png()
