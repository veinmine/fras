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
import glob
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import brass_more
import brass_rest
from tex import Rng, dial, dot, frame, grid, hx, noise, png, rect, rivet

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def vanilla_dir():
    """The vanilla textures/block directory: the argument, else the newest game the Horizon
    launcher has prepared (only the redstone sprite is taken from it)."""
    if len(sys.argv) > 1:
        return os.path.abspath(sys.argv[1])
    found = sorted(glob.glob(os.path.expanduser(
        "~/.local/share/horizon-launcher/versions/*/.local/horizon-client/*/assets/minecraft/textures/block")))
    return found[-1] if found else ""


VANILLA = vanilla_dir()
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


def own(style, names):
    ns = "brass" if style == "brass" else f"style_{style}"
    # Paths in spec.json are relative to the spec's folder (bb_build.js resolves them), so the
    # spec doesn't depend on where the repository is checked out.
    return {n: {"res": f"fras:block/{ns}/{n}", "file": f"textures/{n}.png"} for n in names}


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
    particle.update({"firebox": "band", "firebox_brick": "band", "gearbox": "band", "manual_valve": "brass"})
    tex.update(own("brass", ["lagging", "planks", "wood_axle", "wood_axle_end", "iron_dark", "cream"]))
    tex["redstone"] = {"res": "minecraft:block/redstone_block", "file": f"{VANILLA}/redstone_block.png"}
    more, more_particle = brass_more.blocks(E)
    b.update(more)
    particle.update(more_particle)
    tex.update(own("brass", ["leather", "grille", "steel", "firebrick", "flywheel", "hot", "cool", "arrow", "gauge_dial", "needle", "damper_plate"]))
    rest, rest_particle = brass_rest.blocks(E, tex, VANILLA)
    b.update(rest)
    particle.update(rest_particle)
    return tex, b, derived, particle


STYLES = {
    "brass": ("FRAS: Brass and Rivets", brass, tex_brass),
}


def write(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        json.dump(obj, f, indent=1)
        f.write("\n")


def main():
    """Brass and Rivets is the mod's own look: its hand-made models are an overlay
    tools/gen_content.py reads (art/styles/brass/models), its textures go in the
    mod's assets (assets/fras/textures/block/brass)."""
    for style, (title, build, texgen) in STYLES.items():
        sd = f"{ROOT}/{style}"
        models = f"{sd}/models/block"
        os.makedirs(f"{sd}/textures", exist_ok=True)
        texgen(f"{sd}/textures")
        tdir = f"{ROOT}/../../assets/fras/textures/block/brass"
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
                "bbmodel": f"bbmodel/{out.replace('/', '_')}.bbmodel",
                "model": f"models/{out}.json" if out.startswith("part/") else f"models/block/{out}.json",
            })
        write(f"{sd}/spec.json", {"style": style, "specs": specs})
        # Derived models: a parent and a texture swap.
        p = lambda n: f"fras:block/{n}"
        write(f"{models}/copper_pipe/core_damaged.json", {"parent": p("copper_pipe/core"), "textures": derived["core_damaged"]})
        write(f"{models}/firebox_lit.json", {"parent": p("firebox"), "textures": derived["firebox_lit"]})
        write(f"{models}/heat_exchanger_damaged.json", {"parent": p("heat_exchanger"), "textures": derived["hx_damaged"]})
        write(f"{models}/manual_valve_damaged.json", {"parent": p("manual_valve"), "textures": derived["valve_damaged"]})
        for path, obj in brass_more.derived(p):
            write(f"{models}/{path}.json", obj)
        print(title, len(specs), "models,", sum(len(s["elements"]) for s in specs), "cubes")


if __name__ == "__main__":
    main()
