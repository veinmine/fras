"""Five visual style proposals for FRAS as resource packs.

    python3 -I art/styles/tools/gen.py <vanilla textures dir>

writes, for each style, art/styles/<style>/textures/*.png (its own 16x16
textures), art/styles/<style>/spec.json (the cube data Blockbench builds the
.bbmodel files and block models from, with tools/bb_build.js) and the derived
models (damaged, lit and rust variants: a parent plus a texture swap) and
pack.mcmeta straight into art/styles/<style>/pack/.

Element layout follows the models the code expects: the pipe arm points
north, the firebox front is north, the gauge dial is face up with its top at
y=2 (the needle is drawn at y 2.05..2.8, radius 4.5), the valve's east side is
kept clear for the handwheel the code draws there, and every model that has
rust variants keeps a `band` texture key, the one the rust stages replace.
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import brass_more
import brass_rest
from tex import Rng, dial, dot, frame, grid, hx, noise, png, rect, rivet

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
VANILLA = sys.argv[1] if len(sys.argv) > 1 else ""
DIRS = ("north", "south", "east", "west", "up", "down")
RUST = ("spotty", "rusty", "leaking", "painted")


def E(name, f, t, tex, only=None, skip=(), rot=None, **per):
    """A cube from `f` to `t`: `tex` on every face (or `only` these), less
    `skip`; per-face keys override (north="door"). rot: (axis, angle, origin)."""
    faces = {}
    for d in DIRS:
        if (only is None or d in only) and d not in skip:
            faces[d] = per.get(d, tex)
    for d, k in per.items():
        faces[d] = k
    e = {"name": name, "from": list(f), "to": list(t), "faces": faces}
    if rot:
        e["rotation"] = {"axis": rot[0], "angle": rot[1], "origin": list(rot[2])}
    return e


def check(style, out, elements):
    for e in elements:
        for v in e["from"] + e["to"]:
            if not -16 <= v <= 32:
                raise SystemExit(f"{style}/{out}: {e['name']} reaches {v}")


# ---------------------------------------------------------------- textures


def tex_brass(d):
    BR = [hx("#c9973c"), hx("#d6a646"), hx("#b5852f")]
    HI, DK = hx("#f3d27a"), hx("#7a5320")

    def brass(sd):
        px = noise([(BR[0], 6), (BR[1], 3), (BR[2], 2)], sd)
        for y in range(16):
            px[y][3] = HI
            px[y][4] = BR[1]
            px[y][12] = BR[2]
            px[y][13] = DK if y % 3 else BR[2]
        return px

    px = brass(41)
    png(f"{d}/brass.png", px)
    px = brass(43)
    for x, y in ((1, 1), (13, 1), (1, 13), (13, 13), (7, 1), (7, 13), (1, 7), (13, 7)):
        rivet(px, x, y, HI, BR[1], DK)
    png(f"{d}/brass_rivets.png", px)
    # polished copper: warm, a bright diagonal sheen
    CU = [hx("#c8693f"), hx("#d57a4c"), hx("#b35a34")]
    px = noise([(CU[0], 6), (CU[1], 3), (CU[2], 2)], 17)
    for y in range(16):
        for x in range(16):
            if (x + y) % 16 in (5, 6):
                px[y][x] = hx("#f0a578")
            elif (x + y) % 16 == 7:
                px[y][x] = CU[1]
    png(f"{d}/copper.png", px)
    # trim: blackened iron with brass rivet rows top and bottom
    TR = [hx("#2b2523"), hx("#352d29"), hx("#221d1b")]
    px = noise([(TR[0], 6), (TR[1], 3), (TR[2], 2)], 9)
    png(f"{d}/trim.png", px)
    px = noise([(TR[0], 6), (TR[1], 3), (TR[2], 2)], 10)
    frame(px, 0, 0, 16, 16, hx("#4a3f39"), hx("#151110"))
    for x in (2, 7, 12):
        rivet(px, x, 2, HI, BR[1], DK)
        rivet(px, x, 12, HI, BR[1], DK)
    png(f"{d}/trim_rivets.png", px)
    png(f"{d}/dial.png", dial(hx("#efe3c2"), hx("#6b5a3a"), hx("#1d1712"), hx("#c9973c")))
    # firebox front: riveted black frame, brass-rimmed door (u 4..12, v 5..13)
    for lit in (False, True):
        px = noise([(TR[0], 6), (TR[1], 3), (TR[2], 2)], 12)
        frame(px, 0, 0, 16, 16, hx("#4a3f39"), hx("#151110"))
        for x in (1, 13):
            for y in (1, 6, 13):
                rivet(px, x, y, HI, BR[1], DK)
        rect(px, 4, 5, 12, 13, hx("#3b302b"))
        frame(px, 4, 5, 12, 13, HI, DK)
        for y in (7, 9, 11):
            for x in range(6, 10):
                px[y][x] = hx("#ff9a2a") if lit else hx("#120d0b")
            if lit:
                px[y][5] = hx("#ffd36a")
        rect(px, 5, 1, 11, 3, BR[0])
        frame(px, 5, 1, 11, 3, HI, DK)
        png(f"{d}/door{'_lit' if lit else ''}.png", px)
    brass_more.tex(d)


def tex_cast(d):
    CI = [hx("#3a3a3c"), hx("#444446"), hx("#2f2f31"), hx("#4d4c4b")]
    px = noise([(CI[0], 6), (CI[1], 3), (CI[2], 3), (CI[3], 1)], 5)
    png(f"{d}/cast.png", px)
    BOLT = (hx("#7a7876"), hx("#5c5a59"), hx("#1c1c1d"))

    def plate(sd):
        px = noise([(CI[0], 6), (CI[1], 3), (CI[2], 3)], sd)
        frame(px, 0, 0, 16, 16, hx("#5a5a5c"), hx("#1f1f20"))
        for x, y in ((1, 1), (13, 1), (1, 13), (13, 13)):
            rivet(px, x, y, *BOLT)
        return px

    png(f"{d}/plate.png", plate(6))
    # soot: cast iron blackened toward the top
    r = Rng(7)
    px = noise([(CI[0], 6), (CI[1], 2), (CI[2], 3)], 8)
    for y in range(16):
        for x in range(16):
            if r() < (16 - y) / 18:
                px[y][x] = hx("#1b1a1a") if r() < 0.6 else hx("#252323")
    png(f"{d}/soot.png", px)
    # red: chipped signal-red paint over iron
    px = noise([(hx("#9e2a22"), 6), (hx("#b0332a"), 3), (hx("#86221c"), 2), (CI[0], 1)], 13)
    frame(px, 0, 0, 16, 16, hx("#c4473c"), hx("#5e1914"))
    png(f"{d}/red.png", px)
    # dark copper: oiled, dull
    px = noise([(hx("#8a4a30"), 6), (hx("#9a5638"), 3), (hx("#6e3a26"), 3), (hx("#4f6b5c"), 1)], 21)
    png(f"{d}/copper.png", px)
    png(f"{d}/dial.png", dial(hx("#d9d2bd"), hx("#5a564c"), hx("#1a1a1a"), hx("#3a3a3c")))
    # firebox front: heavy plate door (u 3..13, v 4..14) with a grate
    for lit in (False, True):
        px = plate(9)
        for y in range(16):
            for x in range(16):
                if y < 4 and r() < 0.5:
                    px[y][x] = hx("#1b1a1a")
        rect(px, 3, 4, 13, 14, CI[1])
        frame(px, 3, 4, 13, 14, hx("#6a6a6c"), hx("#161617"))
        for y in range(6, 12):
            for x in range(5, 11):
                if x % 2 == 1:
                    px[y][x] = (hx("#ffb040") if y > 8 else hx("#ff6a1a")) if lit else hx("#0e0e0f")
        png(f"{d}/door{'_lit' if lit else ''}.png", px)


def tex_rustic(d):
    # staves: vertical oak boards with dark gaps
    W = [hx("#9a6b3e"), hx("#a4743f"), hx("#8d6036"), hx("#b07d48")]
    r = Rng(3)
    px = grid(W[0])
    for x in range(16):
        base = W[(x // 4) % 4]
        for y in range(16):
            px[y][x] = base if r() > 0.12 else W[(x // 4 + 1) % 4]
        if x % 4 == 3:
            for y in range(16):
                px[y][x] = hx("#4e3219")
    for k in range(5):
        x, y = int(r() * 16), int(r() * 14)
        if x % 4 != 3:
            px[y][x] = px[y + 1][x] = hx("#6f4a27")
    png(f"{d}/staves.png", px)
    # planks: horizontal boards (crate panels, lids)
    px = noise([(W[1], 6), (W[2], 3), (W[3], 2)], 4)
    for y in (3, 7, 11, 15):
        px[y] = [hx("#4e3219")] * 16
    for y in (1, 9):
        px[y][2] = px[y][13] = hx("#2c2420")
    png(f"{d}/planks.png", px)
    # timber: dark beams with long grain
    px = noise([(hx("#5b3d24"), 6), (hx("#4f3420"), 3), (hx("#664629"), 2)], 5)
    for y in (2, 6, 10, 13):
        x0 = int(r() * 8)
        for x in range(x0, x0 + 7):
            px[y][x % 16] = hx("#3b2716")
    png(f"{d}/timber.png", px)
    # iron band: hammered dark strap with nail heads
    px = noise([(hx("#3d3a38"), 6), (hx("#4a4643"), 3), (hx("#312e2c"), 3)], 6)
    for x in range(16):
        px[0][x] = hx("#5f5a55")
        px[15][x] = hx("#211f1e")
    for x in (2, 8, 13):
        for y in (3, 11):
            dot(px, x, y, hx("#8a847d"), hx("#1c1a19"))
    png(f"{d}/iron_band.png", px)
    # hammered copper: dimpled, patchy patina
    px = noise([(hx("#b8683c"), 6), (hx("#c97a48"), 3), (hx("#9d5531"), 3), (hx("#5f8a6e"), 1)], 15)
    for x, y in ((3, 3), (10, 2), (6, 9), (13, 11), (2, 13)):
        px[y][x] = hx("#e09a68")
        px[y + 1][x + 1] = hx("#7c4325")
    png(f"{d}/copper.png", px)
    # rope: diagonal twist
    px = grid(hx("#b49a68"))
    for y in range(16):
        for x in range(16):
            k = (x + y * 2) % 6
            px[y][x] = (hx("#cfb57f"), hx("#b49a68"), hx("#b49a68"), hx("#8f774c"), hx("#6e5a38"), hx("#b49a68"))[k]
    png(f"{d}/rope.png", px)
    # stone: rough fieldstone with mortar
    px = noise([(hx("#7d7a74"), 5), (hx("#8a8780"), 3), (hx("#6b6863"), 3), (hx("#959086"), 1)], 19)
    for y in (4, 9, 14):
        for x in range(16):
            if r() < 0.8:
                px[y][x] = hx("#4b4843")
    for y in range(16):
        x = (5 if (y // 5) % 2 else 11) + (1 if r() < 0.3 else 0)
        px[y][x] = hx("#4b4843")
    png(f"{d}/stone.png", px)
    png(f"{d}/dial.png", dial(hx("#e6d6aa"), hx("#7a6440"), hx("#3a2a18"), hx("#b8683c")))
    # firebox front: a brick arch in fieldstone around a strap-iron door (u 5..11, v 6..13)
    for lit in (False, True):
        px = [row[:] for row in noise([(hx("#7d7a74"), 5), (hx("#8a8780"), 3), (hx("#6b6863"), 3)], 23)]
        for y in range(4, 14):
            for x in range(3, 13):
                px[y][x] = hx("#8e4a35") if (x + (y // 2) * 2) % 4 else hx("#5a3426")
        for x in range(4, 12):
            px[4][x] = hx("#a35a40")
        rect(px, 5, 6, 11, 13, hx("#3d3a38"))
        for y in (7, 11):
            for x in range(5, 11):
                px[y][x] = hx("#5f5a55")
        for x in range(6, 10):
            px[9][x] = hx("#ff8c2a") if lit else hx("#151312")
        if lit:
            px[10][7] = px[10][8] = hx("#ffc35a")
        png(f"{d}/front{'_lit' if lit else ''}.png", px)


def tex_enamel(d):
    def flat(path, base, hi, lo, sd, stripe=None):
        px = noise([(base, 14), (hi, 1), (lo, 1)], sd)
        for x in range(16):
            px[0][x] = hi
            px[15][x] = lo
        if stripe:
            for i in range(1, 15):
                px[1][i] = px[14][i] = stripe
                px[i][1] = px[i][14] = stripe
        png(path, px)

    G = (hx("#2f5d43"), hx("#3d7055"), hx("#264c37"))
    flat(f"{d}/green.png", *G, 31)
    flat(f"{d}/green_lined.png", *G, 32, stripe=hx("#e8dcb8"))
    flat(f"{d}/cream.png", hx("#e2d6b2"), hx("#efe6c8"), hx("#c9bc96"), 33)
    flat(f"{d}/black.png", hx("#1e1f1f"), hx("#323434"), hx("#141515"), 34)
    flat(f"{d}/brass.png", hx("#c8a04a"), hx("#e6c46c"), hx("#9a7a34"), 35)
    flat(f"{d}/copper.png", hx("#c0703f"), hx("#d98b58"), hx("#9a5631"), 36)
    png(f"{d}/dial.png", dial(hx("#f1e8cc"), hx("#2a2a2a"), hx("#111111"), hx("#1e1f1f")))
    # firebox front: green panel, cream pinstripe, black door (u 4..12, v 5..13), brass vents
    for lit in (False, True):
        px = noise([(G[0], 14), (G[1], 1), (G[2], 1)], 37)
        for i in range(1, 15):
            px[1][i] = px[14][i] = hx("#e8dcb8")
            px[i][1] = px[i][14] = hx("#e8dcb8")
        rect(px, 4, 5, 12, 13, hx("#1e1f1f"))
        frame(px, 4, 5, 12, 13, hx("#3a3c3c"), hx("#0e0f0f"))
        for x in range(6, 10):
            px[7][x] = hx("#c8a04a")
            px[11][x] = hx("#ff9a3a") if lit else hx("#9a7a34")
            px[10][x] = hx("#ffcf6a") if lit else hx("#1e1f1f")
        png(f"{d}/front{'_lit' if lit else ''}.png", px)


# ------------------------------------------------------------------ styles


def vanilla():
    V = lambda n: {"res": f"minecraft:block/{n}", "file": f"{VANILLA}/{n}.png"}
    tex = {
        "copper": V("copper_block"), "cut": V("cut_copper"), "band": V("iron_block"),
        "bricks": V("bricks"), "smooth": V("smooth_stone"), "slab": V("smooth_stone_slab_side"),
        "front": V("furnace_front"), "andesite": V("polished_andesite"), "face": V("quartz_block_bottom"),
    }
    b = {}
    b["copper_pipe/core"] = [E("core", (6, 6, 6), (10, 10, 10), "copper")]
    b["copper_pipe/arm"] = [
        E("tube", (6, 6, 1), (10, 10, 6), "copper", skip=("north", "south")),
        E("ring", (5.5, 5.5, 0), (10.5, 10.5, 1), "cut"),
    ]
    b["firebox"] = [E("body", (0, 0, 0), (16, 16, 16), "bricks", north="front", up="smooth", down="smooth")]
    b["firebox_brick"] = [E("body", (0, 0, 0), (16, 16, 16), "bricks")]
    b["heat_exchanger"] = [
        E("body", (2, 1, 2), (14, 15, 14), "copper", up="cut", down="cut"),
        E("band_low", (1.5, 3, 1.5), (14.5, 4.5, 14.5), "band"),
        E("band_high", (1.5, 11.5, 1.5), (14.5, 13, 14.5), "band"),
        E("port_top", (5, 15, 5), (11, 16, 11), "cut", skip=("down",)),
        E("port_bottom", (5, 0, 5), (11, 1, 11), "cut", skip=("up",)),
    ]
    b["pressure_gauge"] = [
        E("plate", (2, 0, 2), (14, 1, 14), "andesite"),
        E("dial", (3, 1, 3), (13, 2, 13), "copper", up="face", skip=("down",)),
    ]
    b["gearbox"] = [
        E("casing", (1, 1, 0), (15, 15, 9), "slab", north="band", south="band", up="smooth", down="smooth"),
        E("ring", (3.5, 3.5, 9), (12.5, 12.5, 10), "band", skip=("north",)),
        E("output", (4, 4, 10), (12, 12, 16), "andesite", skip=("north",)),
    ]
    b["manual_valve"] = [
        E("pipe_low", (6, 0, 6), (10, 4, 10), "copper", skip=("up",)),
        E("pipe_high", (6, 12, 6), (10, 16, 10), "copper", skip=("down",)),
        E("body", (4.5, 4, 4.5), (11.5, 12, 11.5), "band", up="andesite", down="andesite"),
    ]
    derived = {
        "core_damaged": {"copper": "minecraft:block/weathered_copper"},
        "firebox_lit": {"front": "minecraft:block/furnace_front_on"},
        "hx_damaged": {"copper": "minecraft:block/cracked_deepslate_tiles"},
        "valve_damaged": {"band": "minecraft:block/cracked_deepslate_tiles"},
    }
    particle = {"copper_pipe/core": "copper", "copper_pipe/arm": "copper", "firebox": "bricks",
                "firebox_brick": "bricks", "heat_exchanger": "copper", "pressure_gauge": "copper",
                "gearbox": "band", "manual_valve": "band"}
    return tex, b, derived, particle


def own(style, names):
    ns = "brass" if style == "brass" else f"style_{style}"
    return {n: {"res": f"fras:block/{ns}/{n}", "file": f"{ROOT}/{style}/textures/{n}.png"} for n in names}


def brass():
    tex = own("brass", ["brass", "brass_rivets", "copper", "trim", "trim_rivets", "dial", "door", "door_lit"])
    tex["band"] = tex.pop("trim_rivets")
    b = {}
    b["copper_pipe/core"] = [E("core", (6, 6, 6), (10, 10, 10), "copper")]
    # A straight run is plain tube; off straight runs each arm gets a collar.
    b["copper_pipe/arm"] = [E("tube", (6, 6, 0), (10, 10, 6), "copper", skip=("north", "south"))]
    b["copper_pipe/cap"] = [
        E("flange", (4.5, 4.5, 4.5), (11.5, 11.5, 6), "brass"),
        E("plug", (6.25, 6.25, 3.75), (9.75, 9.75, 4.5), "brass_rivets", skip=("south",)),
    ]
    b["copper_pipe/collar"] = [
        E("flange", (4.5, 4.5, 0), (11.5, 11.5, 1.5), "brass"),
        E("ring", (5.75, 5.75, 3), (10.25, 10.25, 3.75), "trim", skip=("north", "south")),
    ]
    b["firebox"] = [
        E("body", (0, 0, 0), (16, 16, 16), "band", north="door", up="trim", down="trim"),
        E("door", (4, 3, -0.75), (12, 11, 0), "brass", north="door", skip=("south",)),
        E("handle", (9.5, 6, -1.5), (11, 8, -0.75), "brass", skip=("south",)),
        E("hinge_low", (3.25, 4, -1), (4, 5, 0), "brass", skip=("south",)),
        E("hinge_high", (3.25, 9, -1), (4, 10, 0), "brass", skip=("south",)),
        E("cornice", (0, 14, -0.5), (16, 15, 0), "brass", skip=("south",)),
        E("plinth", (0, 0, -0.5), (16, 1, 0), "brass", skip=("south",)),
    ]
    b["firebox_brick"] = [E("body", (0, 0, 0), (16, 16, 16), "band", up="trim", down="trim")]
    # The heat exchanger, outlet up (its facing), inlet down: a red band and
    # a broad bolted flange at the hot inlet, a blue band and a plain stub at
    # the cooled outlet, and an arrow plate on each side pointing the way the
    # water goes (cooling spec 5.1: "arrows on the texture").
    hx_ = [
        E("drum", (2, 1.5, 2), (14, 14.5, 14), "copper"),
        E("band_low", (1.5, 2, 1.5), (14.5, 3.5, 14.5), "band"),
        E("band_high", (1.5, 12.5, 1.5), (14.5, 14, 14.5), "band"),
        E("hot", (1.6, 3.5, 1.6), (14.4, 4.75, 14.4), "hot", skip=("up", "down")),
        E("cool", (1.6, 11.25, 1.6), (14.4, 12.5, 14.4), "cool", skip=("up", "down")),
        E("dome", (3, 14.5, 3), (13, 15.25, 13), "brass", skip=("down",)),
        E("outlet", (5.5, 15, 5.5), (10.5, 16, 10.5), "copper", skip=("down",)),
        E("inlet_flange", (3, 0, 3), (13, 1.5, 13), "brass_rivets", skip=("up",)),
        E("inlet_ring", (3.5, 1.5, 3.5), (12.5, 2.25, 12.5), "hot", skip=("down",)),
        E("arrow_n", (4.5, 4.5, 1.6), (11.5, 11.5, 2), "arrow", only=("north", "up", "down", "east", "west")),
        E("arrow_s", (4.5, 4.5, 14), (11.5, 11.5, 14.4), "arrow", only=("south", "up", "down", "east", "west")),
        E("arrow_w", (1.6, 4.5, 4.5), (2, 11.5, 11.5), "arrow", only=("west", "up", "down", "north", "south")),
        E("arrow_e", (14, 4.5, 4.5), (14.4, 11.5, 11.5), "arrow", only=("east", "up", "down", "north", "south")),
    ]
    n = 0
    for face in ("north", "south", "east", "west"):
        for a in (4, 12):
            for y in (5, 10.25):
                n += 1
                lo, hi = a - 0.4, a + 0.4
                if face == "north":
                    f, t = (lo, y, 1.6), (hi, y + 0.8, 2.1)
                elif face == "south":
                    f, t = (lo, y, 13.9), (hi, y + 0.8, 14.4)
                elif face == "west":
                    f, t = (1.6, y, lo), (2.1, y + 0.8, hi)
                else:
                    f, t = (13.9, y, lo), (14.4, y + 0.8, hi)
                hx_.append(E(f"rivet_{n}", f, t, "brass"))
    b["heat_exchanger"] = hx_
    g = [
        E("base", (2, 0, 2), (14, 1, 14), "trim"),
        E("dial", (3, 1, 3), (13, 2, 13), "brass", up="dial", skip=("down",)),
        E("bezel_w", (2, 1, 3), (3, 3, 13), "brass", skip=("down",)),
        E("bezel_e", (13, 1, 3), (14, 3, 13), "brass", skip=("down",)),
        E("bezel_n", (2, 1, 2), (14, 3, 3), "brass", skip=("down",)),
        E("bezel_s", (2, 1, 13), (14, 3, 14), "brass", skip=("down",)),
    ]
    for i, (z, ang) in enumerate(((2.4, 45), (12.6, 45), (2.4, -45), (12.6, -45))):
        g.append(E(f"bezel_d{i}", (5.5, 1, z), (10.5, 2.9, z + 1), "brass", skip=("down",), rot=("y", ang, (8, 1, 8))))
    g.append(E("crest", (6.5, 1, 13.5), (9.5, 3.5, 15), "brass_rivets", skip=("down",)))
    b["pressure_gauge"] = g
    b["gearbox"] = [
        E("casing", (1, 1, 0), (15, 15, 9), "band"),
        E("bead_nw", (0.5, 0.5, -0.25), (2, 2, 9.25), "brass"),
        E("bead_ne", (14, 0.5, -0.25), (15.5, 2, 9.25), "brass"),
        E("bead_sw", (0.5, 14, -0.25), (2, 15.5, 9.25), "brass"),
        E("bead_se", (14, 14, -0.25), (15.5, 15.5, 9.25), "brass"),
        E("plate", (5, 6, -0.5), (11, 10, 0), "brass_rivets", skip=("south",)),
        E("flange", (3, 3, 9), (13, 13, 10.5), "brass_rivets"),
        E("output", (4, 4, 10.5), (12, 12, 16), "brass", skip=("north",)),
    ]
    b["manual_valve"] = [
        E("pipe_low", (5.5, 0, 5.5), (10.5, 3, 10.5), "brass", skip=("up",)),
        E("pipe_high", (5.5, 13, 5.5), (10.5, 16, 10.5), "brass", skip=("down",)),
        E("flange_low", (4.5, 3, 4.5), (11, 4.5, 11.5), "brass"),
        E("flange_high", (4.5, 11.5, 4.5), (11, 13, 11.5), "brass"),
        E("body", (5, 4.5, 5), (10.75, 11.5, 11), "brass", skip=("up", "down")),
        E("bonnet", (10.75, 6.5, 6.5), (12, 9.5, 9.5), "band", skip=("west",)),
    ]
    derived = {
        "core_damaged": {"copper": "minecraft:block/weathered_copper"},
        "firebox_lit": {"door": "fras:block/brass/door_lit"},
        "hx_damaged": {"copper": "minecraft:block/cracked_deepslate_tiles"},
        "valve_damaged": {"brass": "minecraft:block/cracked_deepslate_tiles"},
    }
    particle = {k: "copper" for k in b}
    particle.update({"firebox": "band", "firebox_brick": "band", "gearbox": "band", "manual_valve": "brass", "pressure_gauge": "brass"})
    tex.update(own("brass", ["lagging", "planks", "wood_axle", "wood_axle_end", "iron_dark", "cream"]))
    tex["redstone"] = {"res": "minecraft:block/redstone_block", "file": f"{VANILLA}/redstone_block.png"}
    more, more_particle = brass_more.blocks(E)
    b.update(more)
    particle.update(more_particle)
    tex.update(own("brass", ["leather", "grille", "steel", "firebrick", "flywheel", "hot", "cool", "arrow", "dial_v1", "dial_v2", "dial_v3", "dial_v4", "needle"]))
    rest, rest_particle = brass_rest.blocks(E, tex, VANILLA)
    b.update(rest)
    particle.update(rest_particle)
    return tex, b, derived, particle


def castiron():
    tex = own("castiron", ["cast", "plate", "soot", "red", "copper", "dial", "door", "door_lit"])
    tex["band"] = tex.pop("plate")
    b = {}
    b["copper_pipe/core"] = [E("core", (5.5, 5.5, 5.5), (10.5, 10.5, 10.5), "copper")]
    b["copper_pipe/arm"] = [
        E("tube", (5.5, 5.5, 2), (10.5, 10.5, 5.5), "copper", skip=("north", "south")),
        E("flange", (3.5, 3.5, 0), (12.5, 12.5, 2), "band"),
    ]
    b["firebox"] = [
        E("body", (0, 0, 0), (16, 16, 16), "soot", north="door", up="cast", down="cast"),
        E("door", (3, 2, -1), (13, 12, 0), "cast", north="door", skip=("south",)),
        E("hinge_low", (2, 3, -1.5), (3.5, 5, 0), "cast", skip=("south",)),
        E("hinge_high", (2, 9, -1.5), (3.5, 11, 0), "cast", skip=("south",)),
        E("latch", (8, 6.5, -1.75), (13.5, 7.5, -1), "red"),
    ]
    b["firebox_brick"] = [E("body", (0, 0, 0), (16, 16, 16), "band", up="soot")]
    b["heat_exchanger"] = [
        E("shell", (2, 2, 2), (14, 14, 14), "cast", skip=("up", "down")),
        E("post_nw", (1, 0.5, 1), (3.5, 15.5, 3.5), "cast"),
        E("post_ne", (12.5, 0.5, 1), (15, 15.5, 3.5), "cast"),
        E("post_sw", (1, 0.5, 12.5), (3.5, 15.5, 15), "cast"),
        E("post_se", (12.5, 0.5, 12.5), (15, 15.5, 15), "cast"),
        E("top", (1.5, 14, 1.5), (14.5, 15.75, 14.5), "band"),
        E("bottom", (1.5, 0.25, 1.5), (14.5, 2, 14.5), "band"),
        E("stripe", (1.75, 7, 1.75), (14.25, 9, 14.25), "red", skip=("up", "down")),
        E("hatch", (5, 10, 1.5), (11, 13, 2), "band", skip=("south",)),
        E("port_top", (5, 15.75, 5), (11, 16, 11), "copper", skip=("down",)),
        E("port_bottom", (5, 0, 5), (11, 0.25, 11), "copper", skip=("up",)),
    ]
    g = [
        E("base", (1.5, 0, 1.5), (14.5, 1, 14.5), "cast"),
        E("dial", (3, 1, 3), (13, 2, 13), "cast", up="dial", skip=("down",)),
        E("wall_w", (1.5, 1, 1.5), (3, 3.5, 14.5), "cast", skip=("down",)),
        E("wall_e", (13, 1, 1.5), (14.5, 3.5, 14.5), "cast", skip=("down",)),
        E("wall_n", (3, 1, 1.5), (13, 3.5, 3), "cast", skip=("down",)),
        E("wall_s", (3, 1, 13), (13, 3.5, 14.5), "cast", skip=("down",)),
    ]
    for i, (x, z) in enumerate(((1.75, 1.75), (13.25, 1.75), (1.75, 13.25), (13.25, 13.25))):
        g.append(E(f"bolt_{i}", (x, 3.5, z), (x + 1, 4, z + 1), "red" if i == 0 else "band", skip=("down",)))
    b["pressure_gauge"] = g
    gb = [
        E("casing", (0.5, 0.5, 0), (15.5, 15.5, 10), "band"),
        E("band", (4, 11, -0.5), (12, 14, 0), "red", skip=("south",)),
        E("flange", (2.5, 2.5, 10), (13.5, 13.5, 11.5), "band", skip=("north",)),
        E("output", (3.5, 3.5, 11.5), (12.5, 12.5, 16), "cast", skip=("north",)),
    ]
    for i, a in enumerate((4, 11)):
        gb.append(E(f"fin_up_{i}", (a, 15.5, 1), (a + 1, 16, 9), "cast", skip=("down",)))
        gb.append(E(f"fin_e_{i}", (15.5, a, 1), (16, a + 1, 9), "cast", skip=("west",)))
        gb.append(E(f"fin_w_{i}", (0, a, 1), (0.5, a + 1, 9), "cast", skip=("east",)))
    b["gearbox"] = gb
    b["manual_valve"] = [
        E("pipe_low", (5.5, 0, 5.5), (10.5, 2, 10.5), "copper", skip=("up",)),
        E("pipe_high", (5.5, 14, 5.5), (10.5, 16, 10.5), "copper", skip=("down",)),
        E("flange_low", (3.5, 2, 3.5), (11, 4, 12.5), "band"),
        E("flange_high", (3.5, 12, 3.5), (11, 14, 12.5), "band"),
        E("body", (4, 4, 4), (10.75, 12, 12), "band", skip=("up", "down")),
        E("bonnet", (10.75, 5.5, 5.5), (12.5, 10.5, 10.5), "red", skip=("west",)),
    ]
    derived = {
        "core_damaged": {"copper": "minecraft:block/weathered_copper"},
        "firebox_lit": {"door": "fras:block/style_castiron/door_lit"},
        "hx_damaged": {"cast": "minecraft:block/cracked_deepslate_tiles"},
        "valve_damaged": {"band": "minecraft:block/cracked_deepslate_tiles"},
    }
    particle = {k: "cast" for k in b}
    particle.update({"copper_pipe/arm": "copper"})
    return tex, b, derived, particle


def rustic():
    tex = own("rustic", ["staves", "planks", "timber", "iron_band", "copper", "rope", "stone", "dial", "front", "front_lit"])
    tex["band"] = tex.pop("iron_band")
    b = {}
    b["copper_pipe/core"] = [
        E("core", (5.5, 5.5, 5.5), (10.5, 10.5, 10.5), "copper"),
    ]
    b["copper_pipe/arm"] = [
        E("tube", (5.5, 5.5, 1.5), (10.5, 10.5, 5.5), "copper", skip=("north", "south")),
        E("strap", (5, 5, 0), (11, 11, 1.5), "band"),
        E("rope", (5.25, 5.25, 2.75), (10.75, 10.75, 4), "rope", skip=("north", "south")),
    ]
    b["firebox"] = [
        E("body", (0, 0, 0), (16, 16, 16), "stone", north="front"),
        E("lintel", (0, 13, -1), (16, 15, 0), "timber", skip=("south",)),
        E("door", (5, 3, -0.5), (11, 10, 0), "band", north="front", skip=("south",)),
    ]
    b["firebox_brick"] = [E("body", (0, 0, 0), (16, 16, 16), "stone")]
    b["heat_exchanger"] = [
        E("staves", (2, 0.5, 2), (14, 15.5, 14), "staves", up="planks", down="planks"),
        E("bulge", (1.5, 4, 1.5), (14.5, 12, 14.5), "staves", skip=("up", "down")),
        E("hoop_low", (1.25, 2, 1.25), (14.75, 3.5, 14.75), "band"),
        E("hoop_high", (1.25, 12.5, 1.25), (14.75, 14, 14.75), "band"),
        E("hoop_mid", (1.25, 7.25, 1.25), (14.75, 8.75, 14.75), "band", skip=("up", "down")),
        E("lid", (3.5, 15.5, 3.5), (12.5, 16, 12.5), "copper", skip=("down",)),
        E("port_bottom", (5, 0, 5), (11, 0.5, 11), "copper", skip=("up",)),
        E("patch", (9, 9.25, 1.25), (12.5, 11.75, 1.5), "copper", skip=("south",)),
        E("tap", (3.5, 4.5, 0.5), (5, 6, 1.5), "timber", skip=("south",)),
    ]
    b["pressure_gauge"] = [
        E("board", (2, 0, 2), (14, 1, 14), "timber"),
        E("dial", (3, 1, 3), (13, 2, 13), "copper", up="dial", skip=("down",)),
        E("rim_w", (2, 1, 2), (3, 2.75, 14), "copper", skip=("down",)),
        E("rim_e", (13, 1, 2), (14, 2.75, 14), "copper", skip=("down",)),
        E("rim_n", (3, 1, 2), (13, 2.75, 3), "copper", skip=("down",)),
        E("rim_s", (3, 1, 13), (13, 2.75, 14), "copper", skip=("down",)),
        E("peg_nw", (0.75, 0, 0.75), (2, 1.5, 2), "band"),
        E("peg_ne", (14, 0, 0.75), (15.25, 1.5, 2), "band"),
        E("peg_sw", (0.75, 0, 14), (2, 1.5, 15.25), "band"),
        E("peg_se", (14, 0, 14), (15.25, 1.5, 15.25), "band"),
    ]
    b["gearbox"] = [
        E("panels", (1.5, 1.5, 0.5), (14.5, 14.5, 8.5), "planks"),
        E("beam_nw", (1, 1, 0), (3, 3, 9), "timber"),
        E("beam_ne", (13, 1, 0), (15, 3, 9), "timber"),
        E("beam_sw", (1, 13, 0), (3, 15, 9), "timber"),
        E("beam_se", (13, 13, 0), (15, 15, 9), "timber"),
        E("rail_low", (3, 1.25, -0.25), (13, 2.75, 1), "timber", skip=("south",)),
        E("rail_high", (3, 13.25, -0.25), (13, 14.75, 1), "timber", skip=("south",)),
        E("brace", (2.5, 7.25, -0.1), (13.5, 8.75, 0.5), "timber", skip=("south",), rot=("z", 45, (8, 8, 0))),
        E("output", (4, 4, 9), (12, 12, 16), "timber", skip=("north",)),
        E("strap", (3.5, 3.5, 11), (12.5, 12.5, 12.5), "band", skip=("north", "south")),
    ]
    b["manual_valve"] = [
        E("pipe_low", (5.5, 0, 5.5), (10.5, 4.5, 10.5), "copper", skip=("up",)),
        E("pipe_high", (5.5, 11.5, 5.5), (10.5, 16, 10.5), "copper", skip=("down",)),
        E("band_low", (5, 3, 5), (11, 4.5, 11), "band"),
        E("band_high", (5, 11.5, 5), (11, 13, 11), "band"),
        E("body", (4.5, 4.5, 4.5), (10.75, 11.5, 11.5), "copper", skip=("up", "down")),
        E("bonnet", (10.75, 6, 6), (12, 10, 10), "timber", skip=("west",)),
    ]
    derived = {
        "core_damaged": {"copper": "minecraft:block/weathered_copper"},
        "firebox_lit": {"front": "fras:block/style_rustic/front_lit"},
        "hx_damaged": {"staves": "minecraft:block/cracked_deepslate_tiles"},
        "valve_damaged": {"copper": "minecraft:block/cracked_deepslate_tiles"},
    }
    particle = {k: "copper" for k in b}
    particle.update({"firebox": "stone", "firebox_brick": "stone", "heat_exchanger": "staves", "gearbox": "planks"})
    return tex, b, derived, particle


def enamel():
    tex = own("enamel", ["green", "green_lined", "cream", "black", "brass", "copper", "dial", "front", "front_lit"])
    tex["band"] = tex.pop("black")
    b = {}
    b["copper_pipe/core"] = [E("core", (6, 6, 6), (10, 10, 10), "copper")]
    b["copper_pipe/arm"] = [
        E("tube", (6, 6, 1), (10, 10, 6), "copper", skip=("north", "south")),
        E("collar", (5.25, 5.25, 0), (10.75, 10.75, 1), "brass"),
    ]
    b["firebox"] = [
        E("body", (0, 0, 0), (16, 16, 16), "green", north="front", up="band", down="band"),
        E("door", (4, 3, -0.5), (12, 11, 0), "band", north="front", skip=("south",)),
        E("handle", (9, 6.5, -1), (11, 7.5, -0.5), "brass", skip=("south",)),
        E("plinth", (0, 0, -0.25), (16, 1.5, 0), "band", skip=("south",)),
    ]
    b["firebox_brick"] = [E("body", (0, 0, 0), (16, 16, 16), "green_lined", up="band", down="band")]
    b["heat_exchanger"] = [
        E("drum", (3, 1.5, 3), (13, 14.5, 13), "green"),
        E("drum_x", (2, 1.75, 4.5), (14, 14.25, 11.5), "green", skip=("up", "down")),
        E("drum_z", (4.5, 1.75, 2), (11.5, 14.25, 14), "green", skip=("up", "down")),
        E("belt", (2.75, 7, 2.75), (13.25, 9, 13.25), "cream", skip=("up", "down")),
        E("belt_x", (1.75, 7, 4.25), (14.25, 9, 11.75), "cream", skip=("up", "down")),
        E("belt_z", (4.25, 7, 1.75), (11.75, 9, 14.25), "cream", skip=("up", "down")),
        E("cap", (3.5, 14.5, 3.5), (12.5, 15.5, 12.5), "band", skip=("down",)),
        E("base", (3.5, 0.5, 3.5), (12.5, 1.5, 12.5), "band", skip=("up",)),
        E("plate", (6, 10, 1.6), (10, 12, 2.1), "brass", skip=("south",)),
        E("port_top", (5, 15.5, 5), (11, 16, 11), "brass", skip=("down",)),
        E("port_bottom", (5, 0, 5), (11, 0.5, 11), "brass", skip=("up",)),
    ]
    b["pressure_gauge"] = [
        E("base", (2.5, 0, 2.5), (13.5, 1, 13.5), "band"),
        E("dial", (3, 1, 3), (13, 2, 13), "band", up="dial", skip=("down",)),
        E("bezel_w", (2, 1, 4.5), (3, 2.6, 11.5), "band", skip=("down",)),
        E("bezel_e", (13, 1, 4.5), (14, 2.6, 11.5), "band", skip=("down",)),
        E("bezel_n", (4.5, 1, 2), (11.5, 2.6, 3), "band", skip=("down",)),
        E("bezel_s", (4.5, 1, 13), (11.5, 2.6, 14), "band", skip=("down",)),
        E("bezel_nw", (3, 1, 3), (4.5, 2.6, 4.5), "band", skip=("down",)),
        E("bezel_ne", (11.5, 1, 3), (13, 2.6, 4.5), "band", skip=("down",)),
        E("bezel_sw", (3, 1, 11.5), (4.5, 2.6, 13), "band", skip=("down",)),
        E("bezel_se", (11.5, 1, 11.5), (13, 2.6, 13), "band", skip=("down",)),
    ]
    b["gearbox"] = [
        E("casing", (1, 1, 0.5), (15, 15, 8.5), "green_lined"),
        E("bevel_x", (1.5, 0.5, 1), (14.5, 15.5, 8), "green", only=("up", "down")),
        E("bevel_y", (0.5, 1.5, 1), (15.5, 14.5, 8), "green", only=("east", "west")),
        E("collar", (3.5, 3.5, 8.5), (12.5, 12.5, 9.5), "brass"),
        E("output", (4, 4, 9.5), (12, 12, 16), "band", skip=("north",)),
    ]
    b["manual_valve"] = [
        E("pipe_low", (6, 0, 6), (10, 4, 10), "copper", skip=("up",)),
        E("pipe_high", (6, 12, 6), (10, 16, 10), "copper", skip=("down",)),
        E("flange_low", (5, 3.5, 5), (11, 4.5, 11), "brass"),
        E("flange_high", (5, 11.5, 5), (11, 12.5, 11), "brass"),
        E("body", (4.5, 4.5, 4.5), (10.75, 11.5, 11.5), "green", skip=("up", "down")),
        E("bonnet", (10.75, 6.5, 6.5), (12, 9.5, 9.5), "band", skip=("west",)),
    ]
    derived = {
        "core_damaged": {"copper": "minecraft:block/weathered_copper"},
        "firebox_lit": {"front": "fras:block/style_enamel/front_lit"},
        "hx_damaged": {"green": "minecraft:block/cracked_deepslate_tiles"},
        "valve_damaged": {"green": "minecraft:block/cracked_deepslate_tiles"},
    }
    particle = {k: "green" for k in b}
    particle.update({"copper_pipe/core": "copper", "copper_pipe/arm": "copper", "pressure_gauge": "band"})
    return tex, b, derived, particle


STYLES = {
    "vanilla": ("FRAS style: Vanilla", vanilla, None),
    "brass": ("FRAS style: Brass and Rivets", brass, tex_brass),
    "castiron": ("FRAS style: Cast Iron Works", castiron, tex_cast),
    "rustic": ("FRAS style: Rustic Timber", rustic, tex_rustic),
    "enamel": ("FRAS style: Painted Enamel", enamel, tex_enamel),
}


def write(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        json.dump(obj, f, indent=1)
        f.write("\n")


def main():
    for style, (title, build, texgen) in STYLES.items():
        sd = f"{ROOT}/{style}"
        pack = f"{sd}/pack"
        built_in = style == "brass"
        # Brass is the mod's own look: its models are an overlay tools/gen_content.py
        # reads (art/styles/brass/models), its textures live in the mod's assets.
        models = f"{sd}/models/block" if built_in else f"{pack}/assets/fras/models/block"
        if texgen:
            os.makedirs(f"{sd}/textures", exist_ok=True)
            texgen(f"{sd}/textures")
            tdir = f"{ROOT}/../../assets/fras/textures/block/brass" if built_in else f"{pack}/assets/fras/textures/block/style_{style}"
            os.makedirs(tdir, exist_ok=True)
            for n in os.listdir(f"{sd}/textures"):
                with open(f"{sd}/textures/{n}", "rb") as a, open(f"{tdir}/{n}", "wb") as b_:
                    b_.write(a.read())
        tex, blocks, derived, particle = build()
        specs = []
        for out, elements in blocks.items():
            check(style, out, elements)
            used = sorted({k for e in elements for k in e["faces"].values()} | {particle[out]})
            specs.append({
                "out": out,
                "parent": None if out.startswith(("copper_pipe/", "part/")) else "minecraft:block/block",
                "particle": particle[out],
                "textures": {k: tex[k] for k in used},
                "elements": elements,
                "bbmodel": f"{sd}/bbmodel/{out.replace('/', '_')}.bbmodel",
                "model": f"{sd}/models/{out}.json" if out.startswith("part/") else f"{models}/{out}.json",
            })
        write(f"{sd}/spec.json", {"style": style, "specs": specs})
        # derived models: a parent and a texture swap
        p = lambda n: f"fras:block/{n}"
        write(f"{models}/copper_pipe/core_damaged.json", {"parent": p("copper_pipe/core"), "textures": derived["core_damaged"]})
        write(f"{models}/firebox_lit.json", {"parent": p("firebox"), "textures": derived["firebox_lit"]})
        write(f"{models}/heat_exchanger_damaged.json", {"parent": p("heat_exchanger"), "textures": derived["hx_damaged"]})
        write(f"{models}/manual_valve_damaged.json", {"parent": p("manual_valve"), "textures": derived["valve_damaged"]})
        for base in () if built_in else ("heat_exchanger", "heat_exchanger_damaged", "gearbox", "manual_valve", "manual_valve_damaged"):
            for s in RUST:
                write(f"{models}/{base}_rust_{s}.json", {"parent": p(base), "textures": {"band": f"fras:block/rust_{s}"}})
        if built_in:
            for path, obj in brass_more.derived(p):
                write(f"{models}/{path}.json", obj)
            print(style, len(specs), "models,", sum(len(s["elements"]) for s in specs), "cubes (built in)")
            continue
        write(f"{pack}/pack.mcmeta", {"pack": {
            "description": f"{title} (FRAS visual style proposal)",
            "pack_format": 97, "min_format": 84, "max_format": 100}})
        print(style, len(specs), "models,", sum(len(s["elements"]) for s in specs), "cubes")


if __name__ == "__main__":
    main()
