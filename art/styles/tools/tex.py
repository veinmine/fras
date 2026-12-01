"""Tiny texture kit: a pure-Python 16x16 PNG writer (no PIL), seeded noise and
the drawing helpers the style textures are made of."""
import struct
import zlib


def png(path, px):
    raw = b"".join(b"\x00" + bytes(sum((list(p) for p in row), [])) for row in px)

    def ch(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    h, w = len(px), len(px[0])
    with open(path, "wb") as f:
        f.write(
            b"\x89PNG\r\n\x1a\n"
            + ch(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
            + ch(b"IDAT", zlib.compress(raw, 9))
            + ch(b"IEND", b"")
        )


class Rng:
    def __init__(self, seed):
        self.s = seed

    def __call__(self):
        self.s = (self.s * 1103515245 + 12345) & 0x7FFFFFFF
        return self.s / 0x7FFFFFFF


def hx(h, a=255):
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def grid(c, w=16, h=16):
    return [[c] * w for _ in range(h)]


def noise(pal, seed, w=16, h=16):
    """pal: [(colour, weight), ...]; the first is the base."""
    r = Rng(seed)
    tot = sum(wt for _, wt in pal)
    px = grid(pal[0][0], w, h)
    for y in range(h):
        for x in range(w):
            v = r() * tot
            for c, wt in pal:
                v -= wt
                if v <= 0:
                    px[y][x] = c
                    break
    return px


def rect(px, x0, y0, x1, y1, c):
    """Fill [x0, x1) x [y0, y1)."""
    for y in range(max(0, y0), min(len(px), y1)):
        for x in range(max(0, x0), min(len(px[0]), x1)):
            px[y][x] = c


def frame(px, x0, y0, x1, y1, light, dark):
    """A one-pixel bevel round [x0, x1) x [y0, y1): light top/left, dark bottom/right."""
    for x in range(x0, x1):
        px[y0][x] = light
        px[y1 - 1][x] = dark
    for y in range(y0, y1):
        px[y][x0] = light
        px[y][x1 - 1] = dark


def rivet(px, x, y, hi, mid, lo):
    """A 2x2 rivet head lit from the top left."""
    px[y][x] = hi
    px[y][x + 1] = mid
    px[y + 1][x] = mid
    px[y + 1][x + 1] = lo


def dot(px, x, y, hi, lo):
    px[y][x] = hi
    if y + 1 < len(px):
        px[y + 1][x] = lo


def dial(bg, tick, major, rim, seed=1, rim_r=5.6):
    """A gauge face for a dial cube spanning 3..13 (its up face's UVs): ticks on
    the 270 degree arc the needle sweeps (open to the south, v large)."""
    import math

    px = grid(bg)
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - 7.5, y - 7.5)
            if d >= rim_r:
                px[y][x] = rim
    for i in range(9):
        f = i / 8
        th = math.radians(135 - 270 * f)
        dx, dz = -math.sin(th), -math.cos(th)
        big = i % 2 == 0
        for r in ((3.6, 4.6) if big else (4.2,)):
            x = int(round(7.5 + dx * r))
            y = int(round(7.5 + dz * r))
            px[y][x] = major if big else tick
    px[7][7] = px[7][8] = px[8][7] = px[8][8] = major
    return px
