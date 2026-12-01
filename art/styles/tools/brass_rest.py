"""Brass and Rivets, part three: the blocks that were still on their generated
shapes. Each starts from tools/gen_content.py's own geometry (so footprints,
belt surfaces, sockets and the shapes the code draws against stay where they
are), shown in the brass textures, with brass detail added on top."""
import importlib.util
import os

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.join(HERE, "..", "..", "..")
DIRS = ("north", "south", "east", "west", "up", "down")


def _gen_content():
    spec = importlib.util.spec_from_file_location("gen_content", os.path.join(REPO, "tools", "gen_content.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def convert(model, tex, look, vanilla):
    """The model's elements as spec elements, its sprites as brass texture keys
    (BRASS_LOOK), any other sprite added to `tex` as it is."""
    slots = model.get("textures", {})
    out = []
    for i, e in enumerate(model.get("elements", [])):
        faces = {}
        for d, f in e.get("faces", {}).items():
            t = f["texture"]
            sprite = slots.get(t[1:], t) if t.startswith("#") else t
            while sprite.startswith("#"):
                sprite = slots.get(sprite[1:], "minecraft:block/stone")
            if sprite in look:
                key = {"trim_rivets": "band"}.get(look[sprite], look[sprite])
            else:
                ns, path = sprite.split(":")
                key = "x_" + path.replace("/", "_")
                fname = f"{vanilla}/{path.split('/', 1)[1]}.png" if ns == "minecraft" else f"{REPO}/assets/{ns}/textures/{path}.png"
                tex.setdefault(key, {"res": sprite, "file": fname})
            faces[d] = key
        el = {"name": f"part_{i}", "from": list(e["from"]), "to": list(e["to"]), "faces": faces}
        r = e.get("rotation")
        if r and r.get("angle", 0):
            el["rotation"] = {"axis": r["axis"], "angle": r["angle"], "origin": list(r["origin"])}
        out.append(el)
    return out


def recolor(elements, mapping):
    for e in elements:
        e["faces"] = {d: mapping.get(k, k) for d, k in e["faces"].items()}
    return elements


def blocks(E, tex, vanilla):
    gc = _gen_content()
    gen = dict(gc.models_all())
    look = gc.BRASS_LOOK
    base = lambda name: convert(gen[f"block/{name}"], tex, look, vanilla)
    b = {}

    rails = {"wood_axle": "band", "brass_rivets": "brass"}
    def belt_decor(top):
        return [
            E("cap_w", (0, top, 0), (1, top + 0.5, 16), "brass", skip=("down",)),
            E("cap_e", (15, top, 0), (16, top + 0.5, 16), "brass", skip=("down",)),
        ] + [E(f"bolt_{s}_{z}", (x0, 2, z - 0.5), (x0 + 0.25, 3, z + 0.5), "brass")
             for s, x0 in (("w", -0.25), ("e", 16)) for z in (3, 8, 13)]
    for name in ("conveyor_belt", "diverter", "diverter_right"):
        b[name] = recolor(base(name), rails) + belt_decor(5) + [E("tie", (1, 2.5, 7), (15, 3.5, 9), "band", skip=("up",))]
    for name in ("conveyor_belt_rising", "conveyor_belt_falling"):
        b[name] = recolor(base(name), rails) + belt_decor(8)

    hoops = lambda lo, hi, ys, tx="brass": [
        E(f"hoop_{y}", (lo, y, lo), (hi, y + 1, hi), tx, skip=("up", "down")) for y in ys]
    corners = lambda lo, hi, y0, y1, tx="brass_rivets": [
        E(f"corner_{i}", (x, y0, z), (x + 0.75, y1, z + 0.75), tx)
        for i, (x, z) in enumerate(((lo, lo), (hi - 0.75, lo), (lo, hi - 0.75), (hi - 0.75, hi - 0.75)))]
    for name in ("bucket_elevator", "bucket_elevator_boot", "bucket_elevator_head"):
        b[name] = base(name) + corners(1.75, 14.25, 0, 16) + hoops(1.9, 14.1, (7.5,))

    # Line machines: the belt underneath (iron rails), the machine above.
    b["washer"] = recolor(base("washer"), rails) + [
        E(f"hoop_{y}", (-0.25, y, 0.75), (16.25, y + 1, 15.25), "brass", skip=("up", "down")) for y in (7.5, 12)]
    b["trip_hammer"] = recolor(base("trip_hammer"), rails) + [
        E("cap_w", (-0.25, 13.75, 5.75), (1.25, 16.25, 10.25), "brass"),
        E("cap_e", (14.75, 13.75, 5.75), (16.25, 16.25, 10.25), "brass"),
        E("plate_w", (-0.25, 7, 6.5), (0, 11, 9.5), "brass_rivets", skip=("east",)),
        E("plate_e", (16, 7, 6.5), (16.25, 11, 9.5), "brass_rivets", skip=("west",)),
    ]
    b["lathe"] = recolor(base("lathe"), rails) + [
        E("head_band", (0.75, 10.5, 2.75), (4.25, 11.5, 13.25), "brass", skip=("up", "down")),
        E("tail_wheel", (15, 9.5, 6.5), (15.75, 11.5, 9.5), "brass", skip=("west",)),
        E("bed", (4, 8.5, 7), (12, 9, 9), "steel", skip=("down",)),
    ]
    b["sawmill"] = recolor(base("sawmill"), rails) + [
        E("edge_n", (0, 13, 0), (16, 13.5, 0.75), "brass", skip=("down",)),
        E("edge_s", (0, 13, 15.25), (16, 13.5, 16), "brass", skip=("down",)),
        E("guard", (7, 13, 5), (9, 14, 11), "brass_rivets", skip=("down",)),
    ]
    b["inline_grinder"] = recolor(base("inline_grinder"), rails) + hoops(-0.25, 16.25, ()) + [
        E("band_w", (-0.25, 9, 1.75), (1.25, 10, 14.25), "brass"),
        E("band_e", (14.75, 9, 1.75), (16.25, 10, 14.25), "brass"),
        E("rim", (0.75, 14, 1.75), (15.25, 14.5, 14.25), "brass", skip=("down",)),
    ]
    for name in ("machine_drive", "machine_drive_down"):
        b[name] = base(name) + [
            E(f"band_{i}_{y}", (x, y, z), (x + 2.5, y + 1, z + 2.5), "brass", skip=("up", "down"))
            for i, (x, z) in enumerate(((-0.25, -0.25), (13.75, -0.25), (-0.25, 13.75), (13.75, 13.75)))
            for y in (2, 11)]
    drum_band = [
        E("band_top", (7.5, 13, 2.75), (8.5, 13.5, 13.25), "brass"),
        E("band_bottom", (7.5, 2.5, 2.75), (8.5, 3, 13.25), "brass"),
        E("band_n", (7.5, 3, 2.5), (8.5, 13, 3), "brass"),
        E("band_s", (7.5, 3, 13), (8.5, 13, 13.5), "brass"),
    ]
    for name in ("trommel", "trommel_end", "trommel_middle", "trommel_end_socket", "trommel_middle_socket"):
        b[name] = base(name) + drum_band

    # Regulation leftovers.
    for name in ("copper_radiator", "iron_radiator"):
        b[name] = base(name) + [
            E("header", (0.75, 8.75, 6.75), (15.25, 10.25, 9.25), "brass"),
            E("foot_n", (0.75, 0, 0.75), (15.25, 0.75, 2), "brass_rivets", skip=("up",)),
            E("foot_s", (0.75, 0, 14), (15.25, 0.75, 15.25), "brass_rivets", skip=("up",)),
        ]
    b["drain"] = base("drain") + [
        E("flange", (4.5, 6, 4.5), (11.5, 7, 11.5), "brass", skip=("down",)),
        E("rim", (2.75, 5.5, 2.75), (13.25, 6, 13.25), "brass", skip=("down",)),
    ]
    b["grinder"] = base("grinder") + hoops(-0.25, 16.25, (2, 7.5)) + [
        E(f"cap_{i}", (x, 15.5, z), (x + 2.5, 16.25, z + 2.5), "brass")
        for i, (x, z) in enumerate(((-0.25, -0.25), (13.75, -0.25), (-0.25, 13.75), (13.75, 13.75)))]
    cage = [E(f"edge_{a}_{i}", f, t, "brass_rivets") for a, i, f, t in (
        ("y", 0, (1.5, 1.5, 1.5), (2.5, 14.5, 2.5)), ("y", 1, (13.5, 1.5, 1.5), (14.5, 14.5, 2.5)),
        ("y", 2, (1.5, 1.5, 13.5), (2.5, 14.5, 14.5)), ("y", 3, (13.5, 1.5, 13.5), (14.5, 14.5, 14.5)),
        ("x", 0, (2.5, 1.5, 1.5), (13.5, 2.5, 2.5)), ("x", 1, (2.5, 13.5, 1.5), (13.5, 14.5, 2.5)),
        ("x", 2, (2.5, 1.5, 13.5), (13.5, 2.5, 14.5)), ("x", 3, (2.5, 13.5, 13.5), (13.5, 14.5, 14.5)),
        ("z", 0, (1.5, 1.5, 2.5), (2.5, 2.5, 13.5)), ("z", 1, (13.5, 1.5, 2.5), (14.5, 2.5, 13.5)),
        ("z", 2, (1.5, 13.5, 2.5), (2.5, 14.5, 13.5)), ("z", 3, (13.5, 13.5, 2.5), (14.5, 14.5, 13.5)))]
    for name in ("creative_engine", "load_bank"):
        b[name] = base(name) + cage
    particle = {}
    for name, els in b.items():
        particle[name] = next(iter(els[0]["faces"].values()))
    return b, particle
