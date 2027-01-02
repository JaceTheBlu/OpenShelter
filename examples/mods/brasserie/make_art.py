#!/usr/bin/env python3
"""Draws the original art of the example pack "brasserie" (CC0), with the standard library only.

Usage: python3 examples/mods/brasserie/make_art.py

Room sprites are 192 px per module and 128 px high; the floor is at y = 114 (residents are
drawn in front of it) and the strip y = 13..35 stays plain for the room name.
"""

import struct
import zlib
from pathlib import Path

PACK = Path(__file__).resolve().parent
COPPER, LIGHT, DARK = (196, 120, 60), (236, 170, 100), (60, 40, 30)
WOOD, HOOP, FOAM = (140, 96, 58), (70, 70, 78), (244, 238, 214)
# Per level: wall and floor. Brighter and cleaner as the room improves.
WALLS = {1: (92, 76, 66), 2: (112, 104, 82), 3: (150, 132, 96)}
FLOORS = {1: (66, 52, 42), 2: (96, 72, 52), 3: (170, 150, 120)}


class Image:
    def __init__(self, width, height, color=(0, 0, 0, 0)):
        self.width, self.height = width, height
        self.pixels = [[color] * width for _ in range(height)]

    def rect(self, x, y, w, h, color):
        for row in range(max(y, 0), min(y + h, self.height)):
            for col in range(max(x, 0), min(x + w, self.width)):
                self.pixels[row][col] = color + (255,)

    def disc(self, cx, cy, radius, color):
        for row in range(cy - radius, cy + radius + 1):
            span = int((radius * radius - (row - cy) ** 2) ** 0.5)
            self.rect(cx - span, row, 2 * span + 1, 1, color)

    def save(self, relative):
        raw = b"".join(b"\x00" + bytes(c for p in row for c in p) for row in self.pixels)

        def chunk(kind, data):
            body = kind + data
            return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

        header = struct.pack(">IIBBBBB", self.width, self.height, 8, 6, 0, 0, 0)
        target = PACK / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(raw, 9))
            + chunk(b"IEND", b"")
        )


def kettle(image, x, height):
    """A copper kettle standing on the floor: the shape that names the room from afar."""
    top = 114 - height
    image.rect(x - 22, top, 44, height - 8, COPPER)
    image.disc(x, top, 22, COPPER)
    image.rect(x - 14, top - 10, 6, 18, LIGHT)
    image.rect(x - 4, top - 30, 8, 12, DARK)
    image.rect(x - 22, 106, 6, 8, DARK)
    image.rect(x + 16, 106, 6, 8, DARK)


def cask(image, x, y):
    image.rect(x, y, 28, 22, WOOD)
    image.rect(x, y + 4, 28, 3, HOOP)
    image.rect(x, y + 15, 28, 3, HOOP)


def room(level, modules):
    width = 192 * modules
    image = Image(width, 128, WALLS[level] + (255,))
    image.rect(0, 114, width, 14, FLOORS[level])
    image.rect(0, 0, width, 6, DARK)
    for module in range(modules):
        left = 192 * module
        kettle(image, left + 50, 40 + 8 * level)
        if level >= 2:
            # Pipe from the kettle to the casks.
            image.rect(left + 50, 44, 98, 5, HOOP)
            image.rect(left + 143, 44, 5, 26, HOOP)
        for index in range(level):
            cask(image, left + 130 - 30 * (index % 2), 92 - 23 * (index // 2))
        if level == 3:
            image.rect(left + 96, 6, 2, 34, DARK)
            image.disc(left + 97, 46, 7, FOAM)
    return image


def icon(*shapes):
    image = Image(64, 64)
    for shape, args in shapes:
        getattr(image, shape)(*args)
    return image


def main():
    for level in (1, 2, 3):
        for modules in (1, 2, 3):
            room(level, modules).save(f"assets/rooms/brewery_l{level}_w{modules}.png")
    icon(
        ("rect", (16, 18, 28, 38, COPPER)),
        ("rect", (44, 26, 10, 4, HOOP)),
        ("rect", (50, 26, 4, 20, HOOP)),
        ("rect", (44, 42, 10, 4, HOOP)),
        ("disc", (22, 18, 8, FOAM)),
        ("disc", (34, 16, 9, FOAM)),
    ).save("assets/ui/icon_brew.png")
    icon(
        ("disc", (20, 44, 14, FOAM)),
        ("disc", (40, 40, 18, FOAM)),
        ("disc", (30, 24, 12, FOAM)),
    ).save("assets/incidents/foam.png")
    icon(
        ("rect", (22, 8, 4, 16, DARK)),
        ("rect", (38, 8, 4, 16, DARK)),
        ("rect", (18, 22, 28, 36, WOOD)),
        ("rect", (24, 38, 16, 12, DARK)),
    ).save("assets/items/brewer_apron.png")
    icon(
        ("rect", (10, 30, 44, 26, WOOD)),
        ("rect", (40, 10, 10, 22, COPPER)),
        ("disc", (45, 8, 5, FOAM)),
        ("rect", (26, 40, 12, 16, DARK)),
    ).save("assets/map/malt_house.png")
    print("13 image(s) written")


if __name__ == "__main__":
    main()
