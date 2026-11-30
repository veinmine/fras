"""Brass and Rivets, part two: the boiler house (boiler and tank shells,
domes, steam cylinder, safety and release valves, iron pipe, chimney, pump)
and the skin for the parts drawn in code (flywheel, rods, shafts, bearings,
handwheel). gen.py calls tex(), blocks() and derived()."""
from tex import Rng, dot, frame, grid, hx, noise, png, rect, rivet

BR = [hx("#c9973c"), hx("#d6a646"), hx("#b5852f")]
HI, DK = hx("#f3d27a"), hx("#7a5320")
TR = [hx("#2b2523"), hx("#352d29"), hx("#221d1b")]
CU = [hx("#c8693f"), hx("#d57a4c"), hx("#b35a34")]
RES = "fras:block/brass/"


def tex(d):
    # Boiler plates: each block one plate, riveted seams round its edge.
    def plate(path, base, seam, sd, sheen=None):
        px = noise(base, sd)
        if sheen:
            for y in range(16):
                for x in range(16):
                    if (x + y) % 16 in (6, 7):
                        px[y][x] = sheen
        frame(px, 0, 0, 16, 16, seam[0], seam[1])
        for i in (2, 6, 10, 13):
            for (x, y) in ((i, 1), (i, 13), (1, i), (13, i)):
                px[y][x] = HI
                px[y][x + 1] = BR[2]
                px[y + 1][x] = BR[2]
        png(f"{d}/{path}.png", px)

    plate("boiler_iron", [(TR[0], 6), (TR[1], 3), (TR[2], 2)], (hx("#4a3f39"), hx("#151110")), 51)
    plate("boiler_copper", [(CU[0], 6), (CU[1], 3), (CU[2], 2)], (hx("#8a4a2c"), hx("#5a2e1a")), 52, hx("#eea070"))
    # Tank: blackened iron with a brass band across the middle.
    px = noise([(TR[0], 6), (TR[1], 3), (TR[2], 2)], 53)
    frame(px, 0, 0, 16, 16, hx("#4a3f39"), hx("#151110"))
    rect(px, 0, 6, 16, 10, BR[0])
    for x in range(16):
        px[6][x] = HI
        px[9][x] = DK
    for x in (2, 7, 12):
        rivet(px, x, 7, HI, BR[1], DK)
    png(f"{d}/tank.png", px)

    # Shell ends: plates that tile across a big end (a riveted seam, a brass
    # boss at each plate's middle), so a 2x2 end doesn't show four manholes.
    def end(path, field, sd):
        px = noise(field, sd)
        frame(px, 0, 0, 16, 16, hx("#4a3f39"), hx("#151110"))
        for i in (2, 6, 10, 13):
            for (x, y) in ((i, 1), (i, 13), (1, i), (13, i)):
                px[y][x] = HI
                px[y][x + 1] = BR[2]
                px[y + 1][x] = BR[2]
        rect(px, 6, 6, 10, 10, BR[0])
        frame(px, 6, 6, 10, 10, HI, DK)
        png(f"{d}/{path}.png", px)

    end("boiler_iron_end", [(TR[0], 6), (TR[1], 3), (TR[2], 2)], 54)
    end("boiler_copper_end", [(BR[0], 6), (BR[1], 3), (BR[2], 2)], 55)
    # Lagging: varnished mahogany staves (cylinder jacket).
    r = Rng(56)
    M = [hx("#6e2f1c"), hx("#7a3620"), hx("#622a19"), hx("#843d24")]
    px = grid(M[0])
    for x in range(16):
        for y in range(16):
            px[y][x] = M[(x // 3) % 4] if r() > 0.1 else M[(x // 3 + 1) % 4]
        if x % 3 == 2:
            for y in range(16):
                px[y][x] = hx("#3a160c")
    for x in range(0, 16, 3):
        px[4][x] = hx("#a35a3a")
    png(f"{d}/lagging.png", px)
    # Code-drawn parts: blued iron, bright steel, the flywheel's rim, wood axles.
    px = noise([(hx("#2c3038"), 6), (hx("#363b45"), 3), (hx("#23262c"), 2)], 57)
    for x in range(16):
        px[0][x] = hx("#59606e")
        px[15][x] = hx("#15171b")
    png(f"{d}/iron_dark.png", px)
    px = noise([(hx("#c9cdd2"), 6), (hx("#dde1e6"), 3), (hx("#aeb3b9"), 2)], 58)
    for y in range(16):
        px[y][4] = hx("#f4f6f8")
    png(f"{d}/steel.png", px)
    px = noise([(TR[0], 6), (TR[1], 3), (TR[2], 2)], 59)
    for x in range(16):
        px[0][x] = px[1][x] = BR[0]
        px[0][x] = HI
        px[14][x] = BR[2]
        px[15][x] = DK
    png(f"{d}/flywheel.png", px)
    W = [hx("#8a5a32"), hx("#94633a"), hx("#7c502c")]
    px = noise([(W[0], 6), (W[1], 3), (W[2], 2)], 60)
    for y in (3, 9, 13):
        x0 = int(r() * 6)
        for x in range(x0, x0 + 8):
            px[y][x % 16] = hx("#5e3a1e")
    png(f"{d}/wood_axle.png", px)
    import math

    px = grid(W[0])
    for y in range(16):
        for x in range(16):
            rr = math.hypot(x - 7.5, y - 7.5)
            px[y][x] = BR[0] if rr > 6.8 else (hx("#6b4224") if int(rr) % 2 else W[1])
    png(f"{d}/wood_axle_end.png", px)
    tex_materials(d)


def tex_materials(d):
    """Textures standing in for the placeholder vanilla sprites everywhere else."""
    r = Rng(70)
    # Planks: varnished mahogany boards with brass pins.
    M = [hx("#7a3a22"), hx("#84422a"), hx("#6c321d")]
    px = noise([(M[0], 6), (M[1], 3), (M[2], 2)], 71)
    for y in (3, 7, 11, 15):
        px[y] = [hx("#3e180c")] * 16
    for y in (1, 9):
        px[y][2] = px[y][13] = HI
    for y in (5, 13):
        px[y][7] = px[y][8] = BR[2]
    png(f"{d}/planks.png", px)
    # Leather belting: oxblood with stitched edges.
    px = noise([(hx("#5a2a1a"), 6), (hx("#643020"), 3), (hx("#4c2314"), 2)], 72)
    for x in range(16):
        px[0][x] = hx("#7a4630")
        px[15][x] = hx("#2c140b")
        if x % 3 == 1:
            px[2][x] = px[13][x] = hx("#c8a070")
    png(f"{d}/leather.png", px)
    # Firebrick: buff-red brick, dark mortar, a brass-free furnace lining.
    px = noise([(hx("#9a4a30"), 6), (hx("#a65538"), 3), (hx("#86402a"), 2), (hx("#c07a50"), 1)], 73)
    for y in (3, 7, 11, 15):
        px[y] = [hx("#3a2a24")] * 16
    for y in range(16):
        row = y // 4
        for x in ((3, 11) if row % 2 else (7, 15)):
            px[y][x] = hx("#3a2a24")
    png(f"{d}/firebrick.png", px)
    # Cream enamel (backing plates).
    px = noise([(hx("#efe3c2"), 10), (hx("#f6ecd2"), 1), (hx("#dccfa8"), 1)], 74)
    frame(px, 0, 0, 16, 16, BR[1], DK)
    png(f"{d}/cream.png", px)
    # Grille: brass bars over a dark drum (trommel screens, drain grates).
    px = grid(hx("#120e0c"))
    for y in range(16):
        for x in range(16):
            if x % 4 == 0 or y % 4 == 0:
                px[y][x] = BR[0] if (x + y) % 8 else HI
            elif x % 4 == 1 or y % 4 == 1:
                px[y][x] = DK
    png(f"{d}/grille.png", px)


def blocks(E):
    b = {}
    # Domes: a riveted iron base, a brass bell, a collar, a copper stem up to the pipe.
    for name, bell in (("steam_dome", "brass"), ("iron_steam_dome", "band")):
        b[name] = [
            E("base", (2, 0, 2), (14, 2, 14), "band"),
            E("bell", (3, 2, 3), (13, 9, 13), bell, skip=("down",)),
            E("collar", (2.5, 6, 2.5), (13.5, 7, 13.5), "brass_rivets", skip=("up", "down")),
            E("shoulder", (4, 9, 4), (12, 11, 12), "brass", skip=("down",)),
            E("crown", (5, 11, 5), (11, 12.5, 11), "brass", skip=("down",)),
            E("stem", (6, 12.5, 6), (10, 16, 10), "copper", skip=("down",)),
            E("stem_ring", (5.5, 14.5, 5.5), (10.5, 15.5, 10.5), "brass", skip=("up", "down")),
        ]
    # Steam cylinder, upright (the blockstate turns it): riveted flanges,
    # a mahogany-lagged barrel with brass bands, a gland where the rod comes out.
    b["steam_cylinder"] = [
        E("base", (1, 0, 1), (15, 2, 15), "band"),
        E("barrel", (2, 2, 2), (14, 13, 14), "lagging", skip=("up", "down")),
        E("band_low", (1.75, 3.5, 1.75), (14.25, 4.75, 14.25), "brass", skip=("up", "down")),
        E("band_high", (1.75, 10.25, 1.75), (14.25, 11.5, 14.25), "brass", skip=("up", "down")),
        E("head", (1, 13, 1), (15, 15, 15), "band"),
        E("cover", (2.5, 15, 2.5), (13.5, 15.5, 13.5), "brass_rivets", skip=("down",)),
        E("gland", (5.5, 15.5, 5.5), (10.5, 16, 10.5), "brass", skip=("down",)),
        E("lub", (12, 8, 6.5), (13.5, 10, 9.5), "brass", skip=("west",)),
    ]
    # Safety valve (emergency) and steam release: pipe up top, brass body,
    # a weighted lever below (emergency) or a plain cap (release).
    def valve(cap):
        return [
            E("pipe", (5.5, 12, 5.5), (10.5, 16, 10.5), "copper", skip=("down",)),
            E("flange", (4.5, 12, 4.5), (11.5, 13.5, 11.5), "brass"),
            E("body", (4, 5, 4), (12, 12, 12), "brass_rivets"),
            E("bonnet", (5, 2.5, 5), (11, 5, 11), cap, skip=("up",)),
            E("cap", (6, 0, 6), (10, 2.5, 10), "brass", skip=("up",)),
        ]

    b["emergency_valve"] = valve("band") + [
        E("lever", (11.5, 3.25, 7.25), (15.5, 4.25, 8.75), "band"),
        E("weight", (13.5, 1.5, 6.5), (15.5, 3.25, 9.5), "brass", skip=("up",)),
    ]
    b["steam_release"] = valve("band")
    b["iron_pipe/core"] = [E("core", (6, 6, 6), (10, 10, 10), "band")]
    b["iron_pipe/arm"] = [
        E("tube", (6, 6, 1.5), (10, 10, 6), "band", skip=("north", "south")),
        E("flange", (4.5, 4.5, 0), (11.5, 11.5, 1.5), "brass_rivets"),
        E("ring", (5.75, 5.75, 3), (10.25, 10.25, 3.75), "brass", skip=("north", "south")),
    ]
    b["chimney"] = [
        E("stack", (3, 0, 3), (13, 16, 13), "trim"),
        E("ring", (2.5, 12.5, 2.5), (13.5, 14.5, 13.5), "brass_rivets", skip=("up", "down")),
    ]
    b["pump"] = [
        E("body", (3, 2, 3), (13, 14, 13), "copper", up="trim", down="trim"),
        E("band", (2, 6, 2), (14, 9, 14), "band"),
        E("socket", (5, 14, 5), (11, 16, 11), "trim", skip=("down",)),
        E("outlet", (5, 0, 5), (11, 2, 11), "brass", skip=("up",)),
    ]
    # Redstone valve and governor: the brass valve body on copper pipes; the
    # redstone valve's signal face east, the governor's spindle sockets east/west.
    b["redstone_valve"] = [
        E("pipe_low", (6, 0, 6), (10, 3, 10), "copper", skip=("up",)),
        E("pipe_high", (6, 13, 6), (10, 16, 10), "copper", skip=("down",)),
        E("flange_low", (4.5, 3, 4.5), (11.5, 4.5, 11.5), "brass"),
        E("flange_high", (4.5, 11.5, 4.5), (11.5, 13, 11.5), "brass"),
        E("body", (4.5, 4.5, 4.5), (11.5, 11.5, 11.5), "band", east="redstone", skip=("up", "down")),
    ]
    b["governor"] = [
        E("pipe_low", (6, 0, 6), (10, 3, 10), "copper", skip=("up",)),
        E("pipe_high", (6, 13, 6), (10, 16, 10), "copper", skip=("down",)),
        E("flange_low", (4.5, 3, 4.5), (11.5, 4.5, 11.5), "brass"),
        E("flange_high", (4.5, 11.5, 4.5), (11.5, 13, 11.5), "brass"),
        E("body", (4, 4.5, 4), (12, 11.5, 12), "brass_rivets", east="brass", west="brass", skip=("up", "down")),
        E("band", (3.75, 7.25, 3.75), (12.25, 8.75, 12.25), "band", skip=("up", "down")),
    ]
    # Tachometer: the gauge's brass bezel round a dial at y 1..2 (needle above).
    b["tachometer"] = [
        E("base", (2, 0, 2), (14, 1, 14), "band"),
        E("dial", (3, 1, 3), (13, 2, 13), "brass", up="dial", skip=("down",)),
        E("bezel_w", (2, 1, 3), (3, 3, 13), "brass", skip=("down",)),
        E("bezel_e", (13, 1, 3), (14, 3, 13), "brass", skip=("down",)),
        E("bezel_n", (2, 1, 2), (14, 3, 3), "brass", skip=("down",)),
        E("bezel_s", (2, 1, 13), (14, 3, 14), "brass", skip=("down",)),
    ]
    # Bevel gear cases: an iron case with brass corner beads; a wooden one bound in iron.
    b["iron_bevel_gear"] = [E("case", (2, 2, 2), (14, 14, 14), "band")] + [
        E(f"bead_{i}", (x, 1.75, z), (x + 1.5, 14.25, z + 1.5), "brass")
        for i, (x, z) in enumerate(((1.75, 1.75), (12.75, 1.75), (1.75, 12.75), (12.75, 12.75)))
    ]
    b["wooden_bevel_gear"] = [
        E("case", (2, 2, 2), (14, 14, 14), "planks"),
        E("strap_low", (1.75, 4, 1.75), (14.25, 5.25, 14.25), "band", skip=("up", "down")),
        E("strap_high", (1.75, 10.75, 1.75), (14.25, 12, 14.25), "band", skip=("up", "down")),
    ]
    particle = {
        "steam_dome": "brass", "iron_steam_dome": "band", "steam_cylinder": "lagging",
        "emergency_valve": "brass_rivets", "steam_release": "brass_rivets",
        "iron_pipe/core": "band", "iron_pipe/arm": "band", "chimney": "trim", "pump": "copper",
        "redstone_valve": "band", "governor": "band", "tachometer": "band",
        "iron_bevel_gear": "band", "wooden_bevel_gear": "planks",
    }
    return b, particle


def derived(p):
    """(model path, json) for the texture-only shells, the skin's carrier
    models, damaged and rust variants."""
    out = []
    shells = {
        "copper_boiler": ("boiler_copper", "boiler_copper_end"),
        "iron_boiler": ("boiler_iron", "boiler_iron_end"),
        "storage_tank": ("tank", "boiler_iron_end"),
    }
    for block, (side, end) in shells.items():
        out.append((f"{block}/shell", {"textures": {"side": RES + side, "end": RES + end, "particle": RES + side}}))
        out.append((f"{block}/unformed", {"parent": "minecraft:block/cube_all", "textures": {"all": RES + side}}))
    # The flywheel is drawn in code with the skin's sprite: its empty model
    # names it too, so the sprite is surely in the block atlas.
    out.append(("flywheel", {"textures": {"particle": RES + "flywheel"}, "elements": []}))
    crack = "minecraft:block/cracked_deepslate_tiles"
    for block, key in (("steam_cylinder", "lagging"), ("emergency_valve", "brass_rivets"),
                       ("steam_release", "brass_rivets"), ("redstone_valve", "band"),
                       ("governor", "brass_rivets")):
        out.append((f"{block}_damaged", {"parent": p(block), "textures": {key: crack}}))
    out.append(("iron_pipe/core_damaged", {"parent": p("iron_pipe/core"), "textures": {"band": crack}}))
    return out


SKIN = {
    "iron": RES + "iron_dark",
    "housing": RES + "brass_rivets",
    "wood_axle.side": RES + "wood_axle",
    "wood_axle.end": RES + "wood_axle_end",
    "steel": RES + "steel",
    "flywheel.rim": RES + "flywheel",
    "handwheel": RES + "brass",
    "brass": RES + "brass",
}
