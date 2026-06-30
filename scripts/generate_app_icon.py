"""Generate the source PNG used by `tauri icon` without external dependencies."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

SIZE = 512


def rounded_square(x: int, y: int, radius: int) -> bool:
    if radius <= x < SIZE - radius or radius <= y < SIZE - radius:
        return True
    cx = radius if x < radius else SIZE - radius - 1
    cy = radius if y < radius else SIZE - radius - 1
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


def pixel(x: int, y: int) -> tuple[int, int, int, int]:
    if not rounded_square(x, y, 108):
        return 0, 0, 0, 0

    blend = (x + y) / (2 * (SIZE - 1))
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


def main() -> None:
    rows = bytearray()
    for y in range(SIZE):
        rows.append(0)
        for x in range(SIZE):
            rows.extend(pixel(x, y))

    output = Path(__file__).resolve().parents[1] / "assets" / "app-icon.png"
    output.parent.mkdir(parents=True, exist_ok=True)
    png = bytearray(b"\x89PNG\r\n\x1a\n")
    png.extend(png_chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)))
    png.extend(png_chunk(b"IDAT", zlib.compress(bytes(rows), 9)))
    png.extend(png_chunk(b"IEND", b""))
    output.write_bytes(png)
    print(output)


if __name__ == "__main__":
    main()
