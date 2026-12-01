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
    # The heat exchanger's direction: a red (hot, inlet) and a blue (cooled,
    # outlet) band, riveted, and a brass plate with an arrow toward the outlet.
    for name, base, hi, lo in (("hot", "#a3302a", "#c9483e", "#6e1c18"), ("cool", "#2f5f9a", "#4a7cb8", "#1d3e68")):
        px = noise([(hx(base), 10), (hx(hi), 1), (hx(lo), 1)], 75 if name == "hot" else 76)
        for x in range(16):
            px[0][x] = hx(hi)
            px[15][x] = hx(lo)
        for x in (1, 6, 11):
            rivet(px, x, 7, HI, BR[1], DK)
        png(f"{d}/{name}.png", px)
    px = noise([(BR[0], 6), (BR[1], 3), (BR[2], 2)], 77)
    ink = hx("#2b2523")
    for y, (x0, x1) in ((5, (7, 9)), (6, (6, 10)), (7, (5, 11)), (8, (7, 9)), (9, (7, 9)), (10, (7, 9))):
        for x in range(x0, x1):
            px[y][x] = ink
    png(f"{d}/arrow.png", px)
    # Upright dials, seen from the front (u right, v down): four variants
    # (gauges.md). The scale sweeps `sweep` degrees from lower left (or left)
    # over the top to lower right (or right); the red line is at 80 % of it.
    import math

    def dial_tex(name, face, rim, sweep, bands, ticks, minor=(), hub=None):
        """bands: (r0, r1, [(f0, f1, colour), ...]); ticks: (fracs, r0, r1, colour)."""
        px = grid(face)
        for y in range(16):
            for x in range(16):
                dd = math.hypot(x - 7.5, y - 7.5)
                if dd > 6.9 and rim is not None:
                    px[y][x] = rim
                    continue
                phi = math.degrees(math.atan2(x - 7.5, -(y - 7.5)))
                f = (phi + sweep / 2) / sweep
                r0, r1, zones = bands
                if r0 < dd < r1:
                    for f0, f1, c in zones:
                        if f0 <= f <= f1:
                            px[y][x] = c
        for fracs, r0, r1, c in [ticks] + list(minor):
            for f in fracs:
                phi = math.radians(-sweep / 2 + sweep * f)
                r = r0
                while r <= r1 + 1e-6:
                    px[int(round(7.5 - math.cos(phi) * r))][int(round(7.5 + math.sin(phi) * r))] = c
                    r += 0.5
        if hub:
            for (x, y) in ((7, 7), (8, 7), (7, 8), (8, 8)):
                px[y][x] = hub
        png(f"{d}/{name}.png", px)

    ink, cream, white = hx("#1d1712"), hx("#efe3c2"), hx("#f7f2e4")
    # The needle: near-black enamel with a faint top edge.
    px = grid(hx("#151211"))
    for x in range(16):
        px[0][x] = hx("#2e2826")
    png(f"{d}/needle.png", px)
    green, amber, red = hx("#3f8a3a"), hx("#d9a520"), hx("#b0302a")
    # V2 zoned: wide green / amber / red bands over the outer third.
    dial_tex("gauge_dial", cream, None, 270, (4.0, 99, [(0, 0.72, green), (0.72, 0.8, amber), (0.8, 1.0, red)]),
             ([0, 0.5, 1], 2.6, 3.6, ink))
    # The damper's opening plate (regulation spec 4.5): cream, a red SHUT
    # mark where the pointer hangs when shut and a green OPEN mark where it
    # stands when open. Drawn where the plate's east face samples it (auto
    # UVs: u 6..10, v 10..14, the pin at about u 6, v 14).
    px = grid(cream)
    for x in range(5, 11):
        px[9][x] = px[14][x] = BR[2]
    for y in range(9, 15):
        px[y][5] = px[y][10] = BR[2]
    for x in (7, 8, 9):
        px[13][x] = red
    for y in (10, 11):
        px[y][6] = green
    png(f"{d}/damper_plate.png", px)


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
        # The exhaust port: on the model's south face, which every horizontal
        # facing turns to the top, where the exhaust pipe connects.
        E("exhaust", (6, 6, 13.5), (10, 10, 16), "copper", skip=("north",)),
        E("exhaust_flange", (5, 5, 14), (11, 11, 15), "brass", skip=("north",)),
    ]
    # Safety valve (emergency) and steam release: pipe up top, brass body,
    # a weighted lever below (emergency) or a plain cap (release).
    def valve(cap):
        return [
            E("pipe", (5.5, 12, 5.5), (10.5, 16, 10.5), "brass", skip=("down",)),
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
    b["iron_pipe/arm"] = [E("tube", (6, 6, 0), (10, 10, 6), "band", skip=("north", "south"))]
    b["iron_pipe/cap"] = [
        E("flange", (4.5, 4.5, 4.5), (11.5, 11.5, 6), "brass_rivets"),
        E("plug", (6.25, 6.25, 3.75), (9.75, 9.75, 4.5), "brass", skip=("south",)),
    ]
    b["iron_pipe/collar"] = [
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
        E("pipe_low", (5.5, 0, 5.5), (10.5, 3, 10.5), "brass", skip=("up",)),
        E("pipe_high", (5.5, 13, 5.5), (10.5, 16, 10.5), "brass", skip=("down",)),
        E("flange_low", (4.5, 3, 4.5), (11.5, 4.5, 11.5), "brass"),
        E("flange_high", (4.5, 11.5, 4.5), (11.5, 13, 11.5), "brass"),
        E("body", (4.5, 4.5, 4.5), (11.5, 11.5, 11.5), "band", east="redstone", skip=("up", "down")),
    ]
    # The governor: one solid brass casing from face to face along its pipe
    # axis (sockets meet the pipe arms directly, no copper stub or seam to
    # read as a gap), riveted, a raised brass belt round the middle.
    b["governor"] = [
        E("socket_low", (5, 0, 5), (11, 3.5, 11), "brass", skip=("up",)),
        E("socket_high", (5, 12.5, 5), (11, 16, 11), "brass", skip=("down",)),
        E("body", (4, 3, 4), (12, 13, 12), "brass_rivets", east="brass", west="brass"),
        E("belt", (3.75, 7, 3.75), (12.25, 9, 12.25), "brass", skip=("up", "down")),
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
    # The shaft line's turning parts (standalone models, part_models.rs):
    # the axle along +Y through x = z = 8; a face part on +Y, its arm along +X.
    def shaft(w, tex, ring):
        lo, hi = 8 - w, 8 + w
        return [
            E("axle", (lo, 0, lo), (hi, 16, hi), tex, up=tex + "_end", down=tex + "_end"),
            E("ferrule_low", (lo - 0.25, 0, lo - 0.25), (hi + 0.25, ring, hi + 0.25), "brass", skip=("down",)),
            E("ferrule_high", (lo - 0.25, 16 - ring, lo - 0.25), (hi + 0.25, 16, hi + 0.25), "brass", skip=("up",)),
        ]

    b["part/wooden_shaft"] = shaft(2, "wood_axle", 0.75)
    b["part/iron_shaft"] = shaft(1.5, "band", 1.0)
    b["part/iron_shaft"][0] = E("axle", (6.5, 0, 6.5), (9.5, 16, 9.5), "iron_dark")
    b["part/bearing_housing"] = [
        E("block", (3, 4, 3), (13, 12, 13), "band"),
        E("boss_low", (4.5, 3.25, 4.5), (11.5, 4, 11.5), "brass", skip=("up",)),
        E("boss_high", (4.5, 12, 4.5), (11.5, 12.75, 11.5), "brass", skip=("down",)),
        E("cap", (2.75, 7.25, 2.75), (13.25, 8.75, 13.25), "brass_rivets", skip=("up", "down")),
    ]
    for name, body in (("part/clutch_collar", "band"), ("part/clutch_collar_on", "redstone")):
        b[name] = [
            E("collar", (4, 6, 4), (12, 10, 12), body),
            E("ring_low", (3.75, 6.25, 3.75), (12.25, 7, 12.25), "brass", skip=("up", "down")),
            E("ring_high", (3.75, 9, 3.75), (12.25, 9.75, 12.25), "brass", skip=("up", "down")),
        ]
    b["part/pulley_hub"] = [
        E("hub", (5, 3.5, 5), (11, 12.5, 11), "brass"),
        E("cap_low", (5.5, 3, 5.5), (10.5, 3.5, 10.5), "brass_rivets", skip=("up",)),
        E("cap_high", (5.5, 12.5, 5.5), (10.5, 13, 10.5), "brass_rivets", skip=("down",)),
    ]
    b["part/crank"] = [
        E("axle", (6.5, 6, 6.5), (9.5, 16, 9.5), "wood_axle", up="wood_axle_end", down="wood_axle_end"),
        E("boss", (5.5, 3, 5.5), (10.5, 6.5, 10.5), "brass"),
        E("arm", (6.5, 3.5, 6.5), (15, 5.5, 9.5), "planks"),
        E("pin", (12.5, 1.5, 7), (14.5, 3.5, 9), "brass", skip=("up",)),
        E("grip", (12, 0, 6.5), (15, 1.5, 9.5), "lagging"),
    ]
    for name, w in (("part/stub", 2), ("part/stub_big", 3)):
        lo, hi = 8 - w, 8 + w
        b[name] = [
            E("axle", (lo, 13.5, lo), (hi, 16, hi), "wood_axle", up="wood_axle_end", skip=("down",)),
            E("collar", (lo - 0.5, 14, lo - 0.5), (hi + 0.5, 15, hi + 0.5), "brass", skip=("up", "down")),
        ]
    # Turning parts that were boxes and quads in code, now models (part_models.rs).
    import math

    def ring(name, r_in, r_out, y0, y1, n, tex, sign=-1):
        """A ring of n tangential boxes round the axle (Y) in model space;
        java_block turns them in 22.5 degree steps only."""
        out = []
        rc = (r_in + r_out) / 2
        chord = 2 * r_out * math.tan(math.pi / n) + 0.2
        for k in range(n):
            th = 360 * k / n
            cx, cz = 8 + rc * math.cos(math.radians(th)), 8 + rc * math.sin(math.radians(th))
            phi = th % 90
            if phi > 45 + 1e-6:
                phi -= 90
            # Radial along X before the turn when the segment is nearer an X spoke.
            radial_x = abs(math.cos(math.radians(th))) >= abs(math.sin(math.radians(th))) - 1e-6
            hx = (r_out - r_in) / 2 if radial_x else chord / 2
            hz = chord / 2 if radial_x else (r_out - r_in) / 2
            ang = phi
            if abs(abs(phi) - 45) < 1e-6:
                # On a diagonal the turn's sense follows the quadrant.
                ang = -45 if math.cos(math.radians(th)) * math.sin(math.radians(th)) > 0 else 45
            rot = ("y", sign * -ang, (cx, (y0 + y1) / 2, cz)) if abs(ang) > 1e-6 else None
            out.append(E(f"{name}_{k}", (cx - hx, y0, cz - hz), (cx + hx, y1, cz + hz), tex, rot=rot))
        return out

    def around(name, r0, r1, half, y0, y1, tex, n, offset=0.0, stagger=0.0, faces=None):
        """n copies (4, 8 or 16) of a box round the axle (Y): radially r0..r1
        texels from the centre, `half` texels either side of its spoke line,
        y0..y1 along the axle. Each copy is the box on one of the four axis
        spokes turned about the centre by 0, 22.5 or 45 degrees, so every box
        keeps its true shape; odd copies are `stagger` thinner along the axle
        so neighbours that overlap never share a face plane."""
        out = []
        step = 360 / n
        for k in range(n):
            th = (k * step + offset) % 360
            base = int((th + 22.5 + 1e-6) // 90) * 90 % 360
            alpha = th - base
            if alpha > 180:
                alpha -= 360
            s0 = stagger if k % 2 else 0.0
            # The box on the axis spoke at `base` degrees.
            if base == 0:
                f, t = (8 + r0, y0 + s0, 8 - half), (8 + r1, y1 - s0, 8 + half)
            elif base == 90:
                f, t = (8 - half, y0 + s0, 8 + r0), (8 + half, y1 - s0, 8 + r1)
            elif base == 180:
                f, t = (8 - r1, y0 + s0, 8 - half), (8 - r0, y1 - s0, 8 + half)
            else:
                f, t = (8 - half, y0 + s0, 8 - r1), (8 + half, y1 - s0, 8 - r0)
            rot = ("y", alpha, (8, (y0 + y1) / 2, 8)) if abs(alpha) > 1e-6 else None
            out.append(E(f"{name}_{k}", f, t, tex, rot=rot, **(faces or {})))
        return out

    def chord(r, n):
        return r * math.tan(math.pi / n) + 0.15

    def octagon(name, r, y0, y1, tex, **kw):
        return [E(name, (8 - r, y0, 8 - r), (8 + r, y1, 8 + r), tex, **kw),
                E(name + "_45", (8 - r + 0.2, y0 + 0.05, 8 - r + 0.2), (8 + r - 0.2, y1 - 0.05, 8 + r - 0.2), tex,
                  rot=("y", 45, (8, (y0 + y1) / 2, 8)), **kw)]

    # The flywheel, a mill engine's: a heavy cast rim with a turned lip, eight
    # tapered spokes, a bossed hub keyed on the shaft, and the crank pin and
    # web where the cylinder's rod meets them (8 texels out on +X, rising
    # from y 9.5 to 14). Nothing but the web and pin stands above y 11.4,
    # where the rod sweeps.
    b["part/flywheel"] = (
        [E("axle", (6, 0, 6), (10, 16, 10), "iron_dark")]
        + octagon("hub", 5.5, 4, 11, "iron_dark")
        + octagon("hub_cap", 4.25, 3.25, 4.05, "brass", skip=("up",))
        + octagon("hub_ring", 3.5, 10.95, 11.35, "brass", skip=("down",))
        + around("spoke_root", 5, 12, 1.75, 6.25, 9.75, "iron_dark", 8, stagger=0.05)
        + around("spoke", 11.5, 20, 1.1, 6.6, 9.4, "iron_dark", 8, stagger=0.05)
        + around("rim", 21, 23.5, chord(23.5, 16), 5.5, 10.5, "iron_dark", 16, stagger=0.04)
        + around("bead_low", 22.6, 23.7, chord(23.7, 16), 5.2, 5.6, "brass", 16, stagger=0.02)
        + around("bead_high", 22.6, 23.7, chord(23.7, 16), 10.4, 10.8, "brass", 16, stagger=0.02)
        + around("lip", 19, 21.2, chord(21.2, 16), 6.2, 9.8, "iron_dark", 16, stagger=0.04)
        + [E("pin", (15, 9.5, 7), (17, 14, 9), "steel"),
           E("pin_cap", (14.5, 13.6, 6.5), (17.5, 14.1, 9.5), "brass"),
           E("web", (8, 11.1, 6.5), (16.5, 12.1, 9.5), "iron_dark")]
    )
    # The water wheel, a mill's: two wooden rims shod with iron, sixteen
    # paddle boards between them, eight oak arms a side into a cast iron hub
    # with brass flanges. 3 blocks across, as the paddles always reached.
    b["part/water_wheel"] = (
        [E("axle", (6, 0, 6), (10, 16, 10), "wood_axle", up="wood_axle_end", down="wood_axle_end")]
        + octagon("hub", 4.5, 2.5, 13.5, "iron_dark")
        + octagon("flange_low", 5.25, 2, 3, "brass")
        + octagon("flange_high", 5.25, 13, 14, "brass")
        + around("arm_low", 5, 19.5, 1.2, 2.5, 4.5, "wood_axle", 8)
        + around("arm_high", 5, 19.5, 1.2, 11.5, 13.5, "wood_axle", 8)
        + around("rim_low", 19, 22, chord(22, 16), 2, 4.5, "lagging", 16, stagger=0.04)
        + around("rim_high", 19, 22, chord(22, 16), 11.5, 14, "lagging", 16, stagger=0.04)
        + around("tyre_low", 21.9, 22.6, chord(22.6, 16), 2.3, 4.2, "iron_dark", 16, stagger=0.03)
        + around("tyre_high", 21.9, 22.6, chord(22.6, 16), 11.8, 13.7, "iron_dark", 16, stagger=0.03)
        + around("paddle", 15.5, 24, 0.8, 4.5, 11.5, "planks", 16)
    )
    b["part/handwheel"] = [
        E("stem", (7, 11, 7), (9, 14, 9), "steel"),
        E("spoke_x", (3, 13.5, 7.5), (13, 14.5, 8.5), "brass"),
        E("spoke_z", (7.5, 13.55, 3), (8.5, 14.45, 13), "brass"),
        E("cap", (7, 14.5, 7), (9, 15.25, 9), "brass_rivets", skip=("down",)),
    ] + ring("rim", 4.5, 6, 13.25, 14.75, 8, "brass")
    for step in range(8):
        r = 1.5 + step * 0.5
        balls = [E("spindle", (7, 11, 7), (9, 16, 9), "steel")]
        for sgn in (-1, 1):
            c = 8 + sgn * (r + 1.25)
            lo, hi = (8, c) if sgn > 0 else (c, 8)
            balls.append(E(f"arm_{sgn}", (lo, 13, 7.75), (hi, 13.5, 8.25), "iron_dark"))
            balls.append(E(f"ball_{sgn}", (c - 1.25, 12, 6.75), (c + 1.25, 14.5, 9.25), "brass"))
        b[f"part/flyballs_{step}"] = balls
    b["part/grinder_gear"] = [
        E("disc", (3, 16, 3), (13, 16.5, 13), "brass"),
        E("disc_45", (3.5, 16.05, 3.5), (12.5, 16.45, 12.5), "brass", rot=("y", 45, (8, 16.25, 8))),
        E("boss", (6, 16.5, 6), (10, 17, 10), "iron_dark", skip=("down",)),
    ]
    # Upright dial gauges (pressure gauge, tachometer). Every variant shares
    # one dial frame: the face looks north (-z), centre (8, 8), front plane
    # z 6.4; the code turns the frame with the blockstate's y rotation and
    # draws the needle (part/gauge_needle) and lamp in it. Only the stem
    # differs: `wall` reaches south into the block the gauge reads (facing is
    # horizontal), `top` down into the block below, `bottom` up into the one
    # above. A gauge's stem ends in a riveted pad on the pipe or vessel (12
    # texels into the block it reads, a pipe's surface); a tachometer's in a
    # bearing for the friction roller the code spins on the shaft.
    def bezel_oct(tex, r0=6.2, r1=7.4):
        """A regular octagonal bezel (flat sides on the axes): eight segments
        on the four axis spokes, the diagonal four turned 45 degrees about the
        dial's centre; each spans its side at the outer edge, so neighbours
        meet at the outer corners and overlap only inside the ring, where the
        diagonal four sit a hair further back (no shared face planes)."""
        half = r1 * math.tan(math.pi / 8)
        out = []
        for k in range(8):
            base = (k // 2) * 90 if k % 2 == 0 else ((k // 2) * 90)
            diag = k % 2 == 1
            z0, z1 = (6.45, 7.55) if diag else (6.4, 7.6)
            side = (k // 2) % 4
            if side == 0:
                f, t = (8 - half, 8 + r0, z0), (8 + half, 8 + r1, z1)
            elif side == 1:
                f, t = (8 + r0, 8 - half, z0), (8 + r1, 8 + half, z1)
            elif side == 2:
                f, t = (8 - half, 8 - r1, z0), (8 + half, 8 - r0, z1)
            else:
                f, t = (8 - r1, 8 - half, z0), (8 - r0, 8 + half, z1)
            rot = ("z", -45, (8, 8, 7)) if diag else None
            out.append(E(f"bezel_{k}", f, t, tex, rot=rot))
        return out

    def dial_case():
        """The dial, every plate inside the bezel's outline: the face and back
        are stepped octagons (three overlapping rectangles) that reach under
        the bezel, so no corner shows and the face is covered to the bezel."""
        face = [
            E("face_h", (1.5, 4.6, 7.0), (14.5, 11.4, 7.6), "trim", north="gauge_dial", south="band"),
            E("face_v", (4.6, 1.5, 7.0), (11.4, 14.5, 7.6), "trim", north="gauge_dial", south="band"),
            E("face_d", (2.8, 2.8, 7.0), (13.2, 13.2, 7.6), "trim", north="gauge_dial", south="band"),
        ]
        back = [
            E("back_h", (2.2, 4.8, 7.6), (13.8, 11.2, 9.4), "band"),
            E("back_v", (4.8, 2.2, 7.62), (11.2, 13.8, 9.38), "band"),
            E("back_d", (3.2, 3.2, 7.64), (12.8, 12.8, 9.36), "band"),
        ]
        return face + back + bezel_oct("brass")

    for block in ("pressure_gauge", "tachometer"):
        gauge = block == "pressure_gauge"
        if gauge:
            tip = {"wall": [E("pad", (4.5, 4.5, 21), (11.5, 11.5, 22), "brass_rivets", skip=("south",))],
                   "top": [E("pad", (4.5, -6, 4.5), (11.5, -5, 11.5), "brass_rivets", skip=("down",))],
                   "bottom": [E("pad", (4.5, 21, 4.5), (11.5, 22, 11.5), "brass_rivets", skip=("up",))]}
            stem = {"wall": E("stem", (7, 7, 9.4), (9, 9, 21), "steel"),
                    "top": E("stem", (7, -5, 7.5), (9, 1.6, 9.5), "steel"),
                    "bottom": E("stem", (7, 14.4, 7.5), (9, 21, 9.5), "steel")}
        else:
            # A riveted bearing housing clamped round the shaft it reads (the
            # shaft's centre is 16 texels behind the dial's block centre),
            # the shaft passing through it on whichever axis it runs.
            def housing(c):
                x, y, z = c
                return [E("housing", (x - 3.5, y - 3.5, z - 3.5), (x + 3.5, y + 3.5, z + 3.5), "brass_rivets"),
                        E("housing_band", (x - 3.75, y - 1, z - 3.75), (x + 3.75, y + 1, z + 3.75), "band",
                          skip=("up", "down"))]
            # The block model stops at its own block's edge; the stem's end
            # and the housing are a part the code draws only while a plain
            # shaft is there to clamp (no housing hanging in the air over a
            # broken shaft, none through a bearing, pulley or clutch).
            stem = {"wall": E("stem", (7, 7, 9.4), (9, 9, 16), "steel"),
                    "top": E("stem", (7, 0, 7.5), (9, 1.6, 9.5), "steel"),
                    "bottom": E("stem", (7, 14.4, 7.5), (9, 16, 9.5), "steel")}
            b["part/tachometer_housing_wall"] = [E("stem_end", (7, 7, 16), (9, 9, 20.5), "steel")] + housing((8, 8, 24))
            b["part/tachometer_housing_top"] = [E("stem_end", (7, -4.5, 7.5), (9, 0, 9.5), "steel")] + housing((8, -8, 8))
            b["part/tachometer_housing_bottom"] = [E("stem_end", (7, 16, 7.5), (9, 20.5, 9.5), "steel")] + housing((8, 24, 8))
            tip = {"wall": [], "top": [], "bottom": []}
        for w in ("wall", "top", "bottom"):
            b[f"{block}_{w}"] = dial_case() + [stem[w]] + tip[w]
    # The needle, in the dial frame pointing up from the centre: a thin black
    # blade and tail on a brass hub cap.
    b["part/gauge_needle"] = [
        E("needle", (7.5, 7, 5.8), (8.5, 13.8, 6.3), "needle"),
        E("tail", (7.4, 5.6, 5.8), (8.6, 7.4, 6.3), "needle"),
        E("hub", (7, 7, 5.3), (9, 9, 6.4), "brass", skip=("south",)),
    ]
    # The furnace damper (regulation spec 4.5, 0.6.1): a firebox's air door.
    # Model space as the blockstate turns it (END_ROD): y is out of the
    # firebox's face and, on a side face, +z is up. A riveted frame round a
    # grille; the flap hangs from a hinge pin near the top and swings out
    # (positive turn about x through the pin); a crank arm on the pin, a push
    # rod up to the brass diaphragm capsule over the door, whose port meets
    # the pipe from above at the top face's centre; on the pin's end a plate,
    # red for shut and green for open, with a pointer that turns with the flap.
    pin = (8, 2.2, 10)
    frame_parts = [
        E("bar_low", (2, 0, 2), (14, 1.5, 3.5), "band"),
        E("bar_high", (2, 0, 12.5), (14, 1.5, 14), "band"),
        E("bar_w", (2, 0, 3.5), (3.5, 1.5, 12.5), "band"),
        E("bar_e", (12.5, 0, 3.5), (14, 1.5, 12.5), "band"),
        E("grille", (3.5, 0, 3.5), (12.5, 0.5, 12.5), "grille", only=("up",)),
        E("pin", (2.5, 1.6, 9.4), (14, 2.8, 10.6), "steel"),
        E("knuckle_w", (3, 1.4, 9.2), (4.5, 3, 10.8), "brass"),
        E("knuckle_e", (11.5, 1.4, 9.2), (13, 3, 10.8), "brass"),
        E("bracket", (6, 1.5, 13.2), (10, 4, 14.2), "band"),
        E("capsule", (5.25, 4, 13), (10.75, 9.5, 14.4), "brass"),
        E("capsule_45", (5.5, 4.25, 13.05), (10.5, 9.25, 14.35), "brass", rot=("z", 45, (8, 6.75, 13.7))),
        E("capsule_rim", (4.9, 3.65, 13.55), (11.1, 9.85, 13.85), "brass_rivets"),
        E("port", (7, 7, 14.4), (9, 9, 16), "brass"),
        E("plate", (13.6, 1.5, 6), (13.9, 6, 10.2), "damper_plate"),
    ]
    closed = {
        "flap": ((3.5, 1.5, 2.8), (12.5, 2.3, 10.4), "iron_dark"),
        "arm": ((7.4, 2.35, 9.6), (8.6, 4.9, 10.4), "iron_dark"),
        "pointer": ((13.9, 1.9, 7.0), (14.2, 2.5, 10.3), "needle"),
    }
    # Fully open: the same parts turned 90 degrees, as plain boxes.
    wide = {
        "flap": ((3.5, 1.8, 9.3), (12.5, 9.4, 10.1), "iron_dark"),
        "arm": ((7.4, 1.85, 9.8), (8.6, 2.65, 12.7), "iron_dark"),
        "pointer": ((13.9, 1.9, 9.7), (14.2, 5.2, 10.3), "needle"),
    }
    # The rod from the arm's end up to the capsule, for each opening.
    rods = {0: (4.3, 10.3), 1: (4.11, 11.0), 2: (3.57, 11.8), 3: (1.8, 12.5)}
    for n, angle in ((0, 0.0), (1, 22.5), (2, 45.0), (3, 90.0)):
        moving = []
        for name, (f, t, tex) in (wide if n == 3 else closed).items():
            rot = ("x", angle, pin) if n in (1, 2) else None
            moving.append(E(name, f, t, tex, rot=rot))
        y0, z0 = rods[n]
        moving.append(E("rod", (7.6, y0 + 0.1, z0), (8.4, y0 + 0.7, 13), "steel"))
        b[f"furnace_damper_{n}"] = frame_parts + moving
    # The sight glass, on the boiler's face (north): brass caps and rods, a
    # cream scale behind the water the code draws between the rods.
    b["sight_glass"] = [
        E("cap_low", (5, 0, 13), (11, 1, 16), "brass_rivets"),
        E("cap_high", (5, 15, 13), (11, 16, 16), "brass_rivets"),
        E("rod_w", (5.5, 1, 14), (6.5, 15, 15), "brass"),
        E("rod_e", (9.5, 1, 14), (10.5, 15, 15), "brass"),
        E("scale", (6.5, 1, 15), (9.5, 15, 15.75), "cream", only=("north",)),
        E("plate", (4.5, 1, 15.75), (11.5, 15, 16), "band", skip=("up", "down")),
    ]
    particle = {
        "steam_dome": "brass", "iron_steam_dome": "band", "steam_cylinder": "lagging",
        "emergency_valve": "brass_rivets", "steam_release": "brass_rivets",
        "iron_pipe/core": "band", "iron_pipe/arm": "band", "iron_pipe/collar": "brass_rivets", "iron_pipe/cap": "brass_rivets", "copper_pipe/cap": "brass", "copper_pipe/collar": "brass", "chimney": "trim", "pump": "copper",
        "redstone_valve": "band", "governor": "band",
        "iron_bevel_gear": "band", "wooden_bevel_gear": "planks",
        "part/wooden_shaft": "wood_axle", "part/iron_shaft": "iron_dark", "part/bearing_housing": "band",
        "part/clutch_collar": "band", "part/clutch_collar_on": "redstone", "part/pulley_hub": "brass",
        **{f"{bl}_{w}": "band" for bl in ("pressure_gauge", "tachometer") for w in ("wall", "top", "bottom")},
        "part/gauge_needle": "needle",
        **{f"part/tachometer_housing_{w}": "brass_rivets" for w in ("wall", "top", "bottom")},
        "part/crank": "planks", "part/stub": "wood_axle", "part/stub_big": "wood_axle",
        "part/flywheel": "flywheel", "part/water_wheel": "planks", "part/handwheel": "brass",
        "part/grinder_gear": "brass", **{f"part/flyballs_{i}": "brass" for i in range(8)},
        "furnace_damper_0": "band", "furnace_damper_1": "band", "furnace_damper_2": "band",
        "furnace_damper_3": "band", "sight_glass": "brass",
    }
    # The bellows (B1, smithy bellows): two teardrop boards meeting at the
    # nozzle, hinged there, the leather between them, low on two sleepers;
    # the crank on the shaft rocks the upper board through a short rod. Model
    # space as art/bellows/pivots.json: nozzle north, shaft socket south.
    # The upper board and the pleats are modelled flat; game/bellows_draw.rs
    # turns them about the hinge line (y 4.5, z 3) by the board's rest opening
    # (22.5 degrees) plus the stroke, the pleat k by k/5 of that. The lug pin
    # sits 3 above and 9.4 behind the hinge on the flat board, the crank's
    # centre at (8, 8, 14), the rod in the plane z 10.54.
    def teardrop(y0, y1, tex, prefix, z0=2.2, z1=13.0, inset=0.0):
        """A teardrop board outline in five slabs, narrow at the nozzle end."""
        i = inset
        za, zb, zc, zd = 5.0, 7.5, 10.5, z1 - 0.7
        slabs = [(5.5, z0, 10.5, za), (3.5, za, 12.5, zb), (2.5, zb, 13.5, zc), (3.5, zc, 12.5, zd), (5, zd, 11, z1)]
        return [E(f"{prefix}_{n}", (x0 + i, y0, za_), (x1 - i, y1, zb_), tex)
                for n, (x0, za_, x1, zb_) in enumerate(slabs)]
    hinge = (8, 4.5, 3)
    static = [
        E("sleeper_front", (2, 0, 3.5), (14, 1.5, 5.5), "trim"),
        E("sleeper_rear", (2, 0, 10), (14, 1.5, 12), "trim"),
        E("pedestal_foot", (4, 0, 13), (12, 1.5, 16), "trim"),
        *teardrop(1.5, 3.5, "planks", "lower"),
        E("lower_strap", (2.3, 1.3, 8.6), (13.7, 3.7, 9.4), "band"),
        # The leather's fixed bottom fold, on the lower board.
        E("bag_base", (3.6, 3.5, 3.6), (12.4, 4.6, 11.8), "leather"),
        # The nose: the nozzle's block between the boards' front ends.
        E("nose", (5, 1.5, 2.3), (11, 4.05, 3.7), "lagging"),
        E("hinge_pin", (4.2, 4.1, 2.6), (11.8, 4.9, 3.4), "steel"),
        E("knuckle_w", (4, 3.8, 2.3), (5, 5.2, 3.7), "brass"),
        E("knuckle_e", (11, 3.8, 2.3), (12, 5.2, 3.7), "brass"),
        E("nozzle_flange", (5.5, 1.5, 1.4), (10.5, 5.5, 2.2), "brass_rivets"),
        E("nozzle_cone", (6.25, 2.25, 0.6), (9.75, 4.75, 1.4), "brass"),
        E("nozzle_tip", (6.9, 2.75, 0), (9.1, 4.25, 0.6), "brass", north="iron_dark"),
        E("pedestal", (5, 1.5, 14.6), (11, 10.5, 15.6), "band"),
        E("pedestal_cap", (4.75, 10.5, 14.4), (11.25, 11.25, 15.8), "brass"),
        E("brace_w", (4.5, 1.5, 13.2), (5.5, 6.5, 14.6), "trim"),
        E("brace_e", (10.5, 1.5, 13.2), (11.5, 6.5, 14.6), "trim"),
        E("bushing", (6.5, 6.5, 14.3), (9.5, 9.5, 14.6), "brass", skip=("south",)),
        E("bearing", (5.75, 5.75, 15.6), (10.25, 10.25, 16), "iron_dark"),
        E("bearing_45", (6, 6, 15.65), (10, 10, 15.95), "iron_dark", rot=("z", 45, (8, 8, 15.8))),
        E("socket", (7, 7, 15.9), (9, 9, 16.05), "steel", skip=("north",)),
    ]
    b["bellows"] = static
    board = teardrop(4.5, 6, "planks", "board", z0=3.0, z1=12.5) + [
        E("strap_front", (3.3, 4.3, 5.6), (12.7, 6.25, 6.4), "band"),
        E("strap_rear", (2.3, 4.3, 8.6), (13.7, 6.25, 9.4), "band"),
        E("hinge_leaf", (5, 4.3, 2.5), (11, 5.3, 4), "iron_dark"),
        E("knob_base", (7, 6, 6.8), (9, 6.6, 8.2), "iron_dark"),
        E("knob", (7.4, 6.5, 7.1), (8.6, 7.6, 7.9), "brass"),
        E("lug_w", (6.5, 6, 11.6), (7.5, 8.2, 13.2), "iron_dark"),
        E("lug_e", (8.5, 6, 11.6), (9.5, 8.2, 13.2), "iron_dark"),
        E("lug_pin", (6.2, 7.1, 12), (9.8, 7.9, 12.8), "brass"),
    ]
    b["bellows_board"] = board
    # The leather, five pleats (1 at the bottom) fanning from the hinge: an
    # accordion, the odd pleats tucked in, the even ones bulging out.
    for k in range(1, 6):
        y0, y1 = 2.9, 4.45
        if k % 2:
            pleat = [E("front", (4.5, y0, 3.6), (11.5, y1, 7), "leather"), E("rear", (3.4, y0, 7), (12.6, y1, 11.6), "leather")]
        else:
            pleat = [E("front", (3.9, y0, 3.5), (12.1, y1, 7), "leather"), E("rear", (2.7, y0, 7), (13.3, y1, 12.1), "leather")]
        b[f"bellows_bag_{k}"] = pleat
    crank = [
        E("disc", (6.25, 6.25, 12.9), (9.75, 9.75, 14.1), "iron_dark"),
        E("disc_45", (6.25, 6.25, 12.95), (9.75, 9.75, 14.05), "iron_dark", rot=("z", 45, (8, 8, 13.5))),
        E("hub", (7, 7, 14), (9, 9, 15.3), "steel"),
        E("pin", (7.6, 6.1, 10.1), (8.4, 6.9, 12.95), "brass"),
    ]
    b["bellows_crank"] = crank
    # The rod, its eyes on the crank pin (y 6.5) and on the lug pin 4.37 above.
    rod = [
        E("eye_low", (7.3, 5.8, 10.1), (8.7, 7.2, 10.95), "iron_dark"),
        E("shank", (7.6, 7, 10.15), (8.4, 10.3, 10.9), "steel"),
        E("eye_high", (7.55, 10.17, 10.1), (8.45, 11.57, 10.95), "iron_dark"),
    ]
    b["bellows_rod"] = rod
    # The item: at rest, the board at its 22.5 degree rest opening and the
    # leather as a stepped wedge under it.
    tilt = ("x", -22.5, hinge)
    def tilted(es):
        out = []
        for e in es:
            e = dict(e)
            e["rotation"] = {"axis": tilt[0], "angle": tilt[1], "origin": list(tilt[2])}
            out.append(e)
        return out
    wedge = [
        E("bag_a", (3.8, 3.55, 3.65), (12.2, 5.1, 6.5), "leather"),
        E("bag_b", (3.0, 3.55, 6.5), (13.0, 6.4, 9.5), "leather"),
        E("bag_c", (3.2, 3.55, 9.5), (12.8, 7.5, 11.85), "leather"),
    ]
    b["bellows_assembled"] = static + tilted(board) + wedge + crank + rod
    particle.update({n: "lagging" for n in ("bellows", "bellows_board", "bellows_crank", "bellows_rod", "bellows_assembled")})
    particle.update({f"bellows_bag_{k}": "leather" for k in range(1, 6)})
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
    out.append(("drain_damaged", {"parent": p("drain"), "textures": {"copper": "minecraft:block/cracked_deepslate_tiles"}}))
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
