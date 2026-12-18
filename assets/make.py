import struct
import zlib
from pathlib import Path

HERE = Path(__file__).parent
BLUE, BLACK, WHITE = (10, 132, 255), (0, 0, 0), (255, 255, 255)


def rounded(x, y, left, top, right, bottom, radius):
    if not (left <= x <= right and top <= y <= bottom):
        return False
    cx = min(max(x, left + radius), right - radius)
    cy = min(max(y, top + radius), bottom - radius)
    return (x - cx) ** 2 + (y - cy) ** 2 <= radius**2


def colour(x, y):
    if (x - 0.5) ** 2 + (y - 0.21) ** 2 <= 0.055**2:
        return WHITE, 1
    if rounded(x, y, 0.2, -0.5, 0.8, 0.4, 0.13) and y >= 0.04:
        return BLACK, 1
    if rounded(x, y, 0.04, 0.04, 0.96, 0.96, 0.22):
        return BLUE, 1
    return BLACK, 0


def draw(size, samples=4):
    rows = []
    for py in range(size):
        row = bytearray()
        for px in range(size):
            red = green = blue = cover = 0
            for sy in range(samples):
                for sx in range(samples):
                    (r, g, b), a = colour(
                        (px + (sx + 0.5) / samples) / size, (py + (sy + 0.5) / samples) / size
                    )
                    red, green, blue, cover = red + r * a, green + g * a, blue + b * a, cover + a
            total = samples * samples
            row += bytes(
                [round(c / cover) if cover else 0 for c in (red, green, blue)]
                + [round(255 * cover / total)]
            )
        rows.append(bytes(row))
    return rows


def png(rows):
    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    size = len(rows)
    raw = b"".join(b"\x00" + row for row in rows)
    head = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", head)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def ico(images):
    head = struct.pack("<HHH", 0, 1, len(images))
    offset = len(head) + 16 * len(images)
    entries = bodies = b""
    for size, data in images:
        entries += struct.pack(
            "<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset + len(bodies)
        )
        bodies += data
    return head + entries + bodies


def icns(images):
    kinds = {32: b"ic11", 64: b"ic12", 128: b"ic07", 256: b"ic08", 512: b"ic09"}
    body = b"".join(
        kinds[size] + struct.pack(">I", len(data) + 8) + data for size, data in images
    )
    return b"icns" + struct.pack(">I", len(body) + 8) + body


sizes = {size: draw(size) for size in (16, 32, 48, 64, 128, 256, 512)}
pngs = {size: png(rows) for size, rows in sizes.items()}
(HERE / "icon.png").write_bytes(pngs[512])
(HERE / "icon.ico").write_bytes(ico([(size, pngs[size]) for size in (16, 32, 48, 256)]))
(HERE / "icon.icns").write_bytes(icns([(size, pngs[size]) for size in (32, 64, 128, 256, 512)]))
(HERE / "tray.rgba").write_bytes(b"".join(sizes[32]))
print("wrote icon.png, icon.ico, icon.icns, tray.rgba")
