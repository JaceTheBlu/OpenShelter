#!/usr/bin/env python3
"""Generates the sprites of a pack: the drawings of `tools/art.py` for the names it knows,
else solid rectangles labelled with their name.

Usage: python3 tools/make_placeholders.py [pack_dir]   (default: packs/base)

The list of images comes from the pack data itself: room sprites (`sprites`, one width per
entry), resource, aptitude, item, location and crate icons (`icon`), enemy, pet and robot sprites
(`sprite`), theme sprites and incident effects (`effect`). Only the
Python standard library is used (zlib + struct), and the output is byte-for-byte
reproducible. The images are CC0 (see CREDITS.md). Sizes are provisional, until the
shelter view (T1.18) fixes the real ones.
"""

import json
import struct
import sys
import zlib
from pathlib import Path

import art

# Provisional sizes, in pixels.
MODULE_WIDTH = 192  # one room module = 3 grid cells of 64 px
FLOOR_HEIGHT = 128
ICON_SIZE = 64
# Text: 5x7 glyphs, scaled x2 on room sprites and x1 on icons.
GLYPH_W, GLYPH_H = 5, 7
LARGE_TEXT_MIN_WIDTH = 128
BORDER = 3

FONT = {
    "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
    "B": ["11110", "10001", "10001", "11110", "10001", "10001", "11110"],
    "C": ["01110", "10001", "10000", "10000", "10000", "10001", "01110"],
    "D": ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
    "E": ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
    "F": ["11111", "10000", "10000", "11110", "10000", "10000", "10000"],
    "G": ["01110", "10001", "10000", "10111", "10001", "10001", "01111"],
    "H": ["10001", "10001", "10001", "11111", "10001", "10001", "10001"],
    "I": ["01110", "00100", "00100", "00100", "00100", "00100", "01110"],
    "J": ["00111", "00010", "00010", "00010", "00010", "10010", "01100"],
    "K": ["10001", "10010", "10100", "11000", "10100", "10010", "10001"],
    "L": ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
    "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
    "N": ["10001", "10001", "11001", "10101", "10011", "10001", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "P": ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
    "Q": ["01110", "10001", "10001", "10001", "10101", "10010", "01101"],
    "R": ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
    "S": ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
    "U": ["10001", "10001", "10001", "10001", "10001", "10001", "01110"],
    "V": ["10001", "10001", "10001", "10001", "10001", "01010", "00100"],
    "W": ["10001", "10001", "10001", "10101", "10101", "10101", "01010"],
    "X": ["10001", "10001", "01010", "00100", "01010", "10001", "10001"],
    "Y": ["10001", "10001", "01010", "00100", "00100", "00100", "00100"],
    "Z": ["11111", "00001", "00010", "00100", "01000", "10000", "11111"],
    "0": ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
    "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
    "2": ["01110", "10001", "00001", "00010", "00100", "01000", "11111"],
    "3": ["11111", "00010", "00100", "00010", "00001", "10001", "01110"],
    "4": ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
    "5": ["11111", "10000", "11110", "00001", "00001", "10001", "01110"],
    "6": ["00110", "01000", "10000", "11110", "10001", "10001", "01110"],
    "7": ["11111", "00001", "00010", "00100", "01000", "01000", "01000"],
    "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
    "9": ["01110", "10001", "10001", "01111", "00001", "00010", "01100"],
    " ": ["00000"] * 7,
}


def color_of(name):
    """Stable, fairly bright color derived from a name."""
    h = zlib.crc32(name.encode("utf-8"))
    return tuple(96 + ((h >> shift) & 0x7F) for shift in (0, 8, 16))


def png(width, height, pixels):
    """Encodes rows of (r, g, b) tuples as a PNG file."""
    raw = b"".join(b"\x00" + bytes(c for px in row for c in px) for row in pixels)

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def wrap(label, width, scale):
    """Splits the label into lines that fit in `width` pixels."""
    per_line = max(1, (width - 2 * BORDER - 2) // ((GLYPH_W + 1) * scale))
    lines, line = [], ""
    for word in label.split(" "):
        candidate = f"{line} {word}".strip()
        if len(candidate) <= per_line:
            line = candidate
        else:
            if line:
                lines.append(line)
            line = word[:per_line]
    lines.append(line)
    return lines


def draw(width, height, label):
    """Solid rectangle with a darker border and the centered label."""
    base = color_of(label)
    dark = tuple(c // 3 for c in base)
    pixels = [[base] * width for _ in range(height)]
    for y in range(height):
        for x in range(width):
            if x < BORDER or y < BORDER or x >= width - BORDER or y >= height - BORDER:
                pixels[y][x] = dark
    scale = 2 if width >= LARGE_TEXT_MIN_WIDTH else 1
    lines = wrap(label.upper(), width, scale)
    line_h = (GLYPH_H + 2) * scale
    top = (height - line_h * len(lines)) // 2
    for row, text in enumerate(lines):
        left = (width - len(text) * (GLYPH_W + 1) * scale) // 2
        for index, char in enumerate(text):
            glyph = FONT.get(char, FONT[" "])
            for gy, bits in enumerate(glyph):
                for gx, bit in enumerate(bits):
                    if bit != "1":
                        continue
                    for sy in range(scale):
                        for sx in range(scale):
                            x = left + (index * (GLYPH_W + 1) + gx) * scale + sx
                            y = top + row * line_h + gy * scale + sy
                            if 0 <= x < width and 0 <= y < height:
                                pixels[y][x] = dark
    return png(width, height, pixels)


def label_of(path):
    """`assets/rooms/generator_l1_w2.png` gives `generator l1 w2`."""
    return Path(path).stem.replace("_", " ")


def images(pack_dir):
    """Yields (relative path, width, height) for every image named by the pack data."""
    manifest = json.loads((pack_dir / "pack.json").read_text(encoding="utf-8"))
    files = manifest["files"]
    for key, list_key in (("resources", "resources"), ("aptitudes", "aptitudes")):
        if key in files:
            data = json.loads((pack_dir / files[key]).read_text(encoding="utf-8"))
            for entry in data[list_key]:
                yield entry["icon"], ICON_SIZE, ICON_SIZE
    if "rooms" in files:
        for room_file in sorted((pack_dir / files["rooms"]).glob("*.json")):
            room = json.loads(room_file.read_text(encoding="utf-8"))
            for level in sorted(room["sprites"]):
                for width, sprite in enumerate(room["sprites"][level], start=1):
                    yield sprite, MODULE_WIDTH * width, FLOOR_HEIGHT
    if "items" in files:
        for item_file in sorted((pack_dir / files["items"]).glob("*.json")):
            item = json.loads(item_file.read_text(encoding="utf-8"))
            yield item["icon"], ICON_SIZE, ICON_SIZE
            if "pet" in item:
                yield item["pet"]["sprite"], ICON_SIZE, ICON_SIZE
    if "themes" in files:
        for theme_file in sorted((pack_dir / files["themes"]).glob("*.json")):
            theme = json.loads(theme_file.read_text(encoding="utf-8"))
            for room in sorted(theme["rooms"]):
                for level in sorted(theme["rooms"][room]):
                    for width, sprite in enumerate(theme["rooms"][room][level], start=1):
                        yield sprite, MODULE_WIDTH * width, FLOOR_HEIGHT
    for key, field in (("enemies", "sprite"), ("locations", "icon"), ("robots", "sprite"), ("crates", "icon")):
        if key in files:
            for path in sorted((pack_dir / files[key]).glob("*.json")):
                data = json.loads(path.read_text(encoding="utf-8"))
                yield data[field], ICON_SIZE, ICON_SIZE
    if "incidents" in files:
        for incident_file in sorted((pack_dir / files["incidents"]).glob("*.json")):
            incident = json.loads(incident_file.read_text(encoding="utf-8"))
            if "effect" in incident:
                yield incident["effect"], ICON_SIZE, ICON_SIZE


def theme_icons(pack_dir):
    """Writes the icons of the themes of the pack in the interface (the format of the packs has
    no icon for a theme). Returns the number of images written."""
    manifest = json.loads((pack_dir / "pack.json").read_text(encoding="utf-8"))
    themes = manifest["files"].get("themes")
    if not themes:
        return 0
    count = 0
    target = Path(__file__).resolve().parent.parent / "godot" / "icons" / "themes" / manifest["id"]
    for theme_file in sorted((pack_dir / themes).glob("*.json")):
        theme = json.loads(theme_file.read_text(encoding="utf-8"))
        icon = art.theme_icon(theme["id"])
        if icon:
            target.mkdir(parents=True, exist_ok=True)
            (target / f"{theme['id']}.png").write_bytes(icon)
            count += 1
    return count


def main():
    pack_dir = Path(sys.argv[1] if len(sys.argv) > 1 else "packs/base")
    count = 0
    for relative, width, height in images(pack_dir):
        target = pack_dir / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        drawing = art.drawing(target.stem, width, height)
        target.write_bytes(drawing or draw(width, height, label_of(relative)))
        count += 1
    print(f"{count} image(s) written in {pack_dir}")
    print(f"{theme_icons(pack_dir)} theme icon(s) written in godot/icons/themes")


if __name__ == "__main__":
    main()
