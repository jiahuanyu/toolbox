"""Generate the app PNG and multi-resolution Windows ICO without dependencies."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

SOURCE_SIZE = 512
WINDOWS_ICON_SIZES = (16, 24, 32, 48, 64, 128, 256)


def rounded_square(x: float, y: float, radius: int) -> bool:
    if radius <= x < SOURCE_SIZE - radius or radius <= y < SOURCE_SIZE - radius:
        return True
    cx = radius if x < radius else SOURCE_SIZE - radius - 1
    cy = radius if y < radius else SOURCE_SIZE - radius - 1
    return (x - cx) ** 2 + (y - cy) ** 2 <= radius**2


def distance_to_segment(
    x: float, y: float, x1: float, y1: float, x2: float, y2: float
) -> float:
    dx, dy = x2 - x1, y2 - y1
    if dx == 0 and dy == 0:
        return ((x - x1) ** 2 + (y - y1) ** 2) ** 0.5
    t = max(0.0, min(1.0, ((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy)))
    px, py = x1 + t * dx, y1 + t * dy
    return ((x - px) ** 2 + (y - py) ** 2) ** 0.5


def source_pixel(x: float, y: float) -> tuple[int, int, int, int]:
    if not rounded_square(x, y, 108):
        return 0, 0, 0, 0

    blend = (x + y) / (2 * (SOURCE_SIZE - 1))
    background = (
        int(132 - 46 * blend),
        int(101 - 48 * blend),
        int(246 - 25 * blend),
        255,
    )

    # A clean "tool wand": diagonal stem plus a four-point sparkle.
    if distance_to_segment(x, y, 155, 356, 338, 173) <= 27:
        return 255, 255, 255, 255
    if distance_to_segment(x, y, 332, 104, 332, 234) <= 17:
        return 255, 255, 255, 255
    if distance_to_segment(x, y, 267, 169, 397, 169) <= 17:
        return 255, 255, 255, 255
    return background


def png_chunk(kind: bytes, data: bytes) -> bytes:
    return (
        struct.pack(">I", len(data))
        + kind
        + data
        + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
    )


def render_png(size: int) -> bytes:
    rows = bytearray()
    scale = SOURCE_SIZE / size
    for y in range(size):
        rows.append(0)
        source_y = (y + 0.5) * scale - 0.5
        for x in range(size):
            source_x = (x + 0.5) * scale - 0.5
            rows.extend(source_pixel(source_x, source_y))

    png = bytearray(b"\x89PNG\r\n\x1a\n")
    png.extend(png_chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)))
    png.extend(png_chunk(b"IDAT", zlib.compress(bytes(rows), 9)))
    png.extend(png_chunk(b"IEND", b""))
    return bytes(png)


def render_ico(sizes: tuple[int, ...]) -> bytes:
    images = [(size, render_png(size)) for size in sizes]
    header_size = 6 + 16 * len(images)
    offset = header_size
    directory = bytearray(struct.pack("<HHH", 0, 1, len(images)))
    payload = bytearray()

    for size, image in images:
        dimension = 0 if size == 256 else size
        directory.extend(
            struct.pack(
                "<BBBBHHII",
                dimension,
                dimension,
                0,
                0,
                1,
                32,
                len(image),
                offset,
            )
        )
        payload.extend(image)
        offset += len(image)

    return bytes(directory + payload)


def main() -> None:
    assets = Path(__file__).resolve().parents[1] / "assets"
    assets.mkdir(parents=True, exist_ok=True)

    png_output = assets / "app-icon.png"
    ico_output = assets / "app-icon.ico"
    png_output.write_bytes(render_png(SOURCE_SIZE))
    ico_output.write_bytes(render_ico(WINDOWS_ICON_SIZES))
    print(png_output)
    print(ico_output)


if __name__ == "__main__":
    main()
