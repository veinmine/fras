# Visual style proposals

**Brass and Rivets is now FRAS's built-in look** (see "The whole mod in Brass and Rivets" below). The other
four styles stay resource-pack proposals.

An experiment, not a decision: five looks for FRAS, each a resource pack that overrides FRAS's own block
models and adds its own 16×16 textures. No Rust changes. The same staple blocks are restyled in every
pack. Every shot shows the same scene in the `fras-dev` instance (world `fras-styles`): a copper pipe run
with two bends and a manual valve on a heat exchanger, two pressure gauges, two firebox blocks, and a
creative engine driving a wooden shaft, a gearbox, an iron shaft and a bearing.

| Style | Overview | Close-up |
|---|---|---|
| Current look (no pack) | ![](screenshots/baseline_overview.png) | ![](screenshots/baseline_closeup.png) |
| 1. Vanilla | ![](screenshots/vanilla_overview.png) | ![](screenshots/vanilla_closeup.png) |
| 2. Brass and Rivets | ![](screenshots/brass_overview.png) | ![](screenshots/brass_closeup.png) |
| 3. Cast Iron Works | ![](screenshots/castiron_overview.png) | ![](screenshots/castiron_closeup.png) |
| 4. Rustic Timber | ![](screenshots/rustic_overview.png) | ![](screenshots/rustic_closeup.png) |
| 5. Painted Enamel | ![](screenshots/enamel_overview.png) | ![](screenshots/enamel_closeup.png) |

## What each pack restyles

`copper_pipe/core` and `copper_pipe/arm` (same names and orientation as the multipart blockstate expects),
`firebox`, `firebox_lit` and `firebox_brick`, `heat_exchanger`, `pressure_gauge`, `gearbox` and
`manual_valve`. The derived models are written too, so nothing falls back to the current look: the
damaged pipe core, heat exchanger and valve (a texture swap), the lit firebox (its door texture swapped),
and every rust stage (`*_rust_spotty/rusty/leaking/painted`, the `band` texture swapped for the rust
sprite, as now).

Cube counts per model:

| Style | Pipe core | Pipe arm | Firebox | Firebox wall | Heat exchanger | Gauge | Gearbox | Valve | Total |
|---|---|---|---|---|---|---|---|---|---|
| Vanilla | 1 | 2 | 1 | 1 | 5 | 2 | 3 | 3 | 18 |
| Brass and Rivets | 1 | 3 | 7 | 1 | 23 | 11 | 8 | 6 | 60 |
| Cast Iron Works | 1 | 2 | 5 | 1 | 11 | 10 | 10 | 6 | 46 |
| Rustic Timber | 1 | 3 | 3 | 1 | 9 | 10 | 10 | 6 | 43 |
| Painted Enamel | 1 | 2 | 4 | 1 | 11 | 10 | 5 | 6 | 40 |

## The styles

### 1. Vanilla
Uses only vanilla textures: `copper_block`, `cut_copper`, `iron_block`, `bricks`, `smooth_stone`,
`smooth_stone_slab_side`, `furnace_front(_on)`, `polished_andesite`, `quartz_block_bottom`. Pipes are a slim
4-texel copper tube with a cut-copper ring at each joint. The heat exchanger is a copper drum with two iron
hoops, the firebox a brick block with a furnace front, the gauge a quartz dial on an andesite plate, the
gearbox a slab-sided casing with iron ends. The fewest cubes and no textures to maintain. Adopting it means
copying 40 small JSON files into `tools/gen_content.py`. It looks like it shipped with the game, and it is
also the least distinctive.

### 2. Brass and Rivets
Victorian and ornate. Palette: polished brass `#c9973c` (highlight `#f3d27a`), polished copper `#c8693f`
with a diagonal sheen, blackened iron trim `#2b2523` with brass rivet rows, a cream dial `#efe3c2`. Pipes
have brass flanges and a thin black ring. The heat exchanger is a copper drum with riveted iron bands, a
brass belt, a dome cap and 16 rivet heads. The gauge has an octagonal brass bezel (45° bars) and a crest.
The firebox is riveted black iron with a raised brass door, hinges, a handle, a cornice and a plinth. The
richest look, with the most cubes (the heat exchanger has 23). Adopting it means 8 new textures. At a
distance the rivet textures get busy.

### 3. Cast Iron Works
Heavy industrial. Palette: mottled cast iron `#3a3a3c`, bolted plate with corner bolts, soot blackening
toward the top, dull oiled copper `#8a4a30` with a little verdigris, and one accent, signal red `#9e2a22`
(the valve bonnet, the gearbox nameplate, the firebox latch, a stripe on the heat exchanger, one gauge
bolt). Chunky proportions: 9-texel square bolted pipe flanges, a heat exchanger with corner posts and
bolted top and bottom plates, a gauge in a square iron box, a gearbox with cooling fins. It reads well from
far away and is the darkest style, so it needs good lighting in a base. Adopting it means 8 textures.

### 4. Rustic Timber
A hand-made workshop. Palette: oak staves `#9a6b3e`, dark timber `#5b3d24`, hammered iron straps with nail
heads `#3d3a38`, hammered copper with patina spots `#b8683c`, rope `#b49a68`, fieldstone `#7d7a74` with a
brick arch. The heat exchanger is a barrel (staves, a bulge, three iron hoops, a copper lid and a patch).
The gearbox is a timber-framed crate with a diagonal brace. The firebox is fieldstone with a brick arch,
a strap-iron door and a timber lintel. Pipes are hammered copper lashed with iron straps and rope. It is
the most distinctive and the warmest look, and it sits closest to vanilla wood. Adopting it means
10 textures. An iron-age plant made of barrels is a gameplay story choice too.

### 5. Painted Enamel
1920s painted machinery. Palette: flat green enamel `#2f5d43` with a cream pinstripe `#e8dcb8`, cream
`#e2d6b2`, black `#1e1f1f`, smooth brass `#c8a04a`, smooth copper `#c0703f`. Smooth, stepped shapes: the heat
exchanger is a near-round green drum (three overlapping boxes) with a cream belt, a black cap and a brass
nameplate. The gauge is a round-stepped black bezel, the gearbox has a bevelled pinstriped casing with a
brass collar. The textures are low-noise, though the green still has a light speckle that could be
calmer. Adopting it means 9 textures. It is the most "designed" look and the least like vanilla.

## Brass and Rivets, part two: a working boiler house

The Brass pack now covers the steam plant as well: the copper and iron boiler shells and the storage
tank (the `fras:shell` loader's geometry is unchanged; only its `side` and `end` textures and the
unformed cube change: riveted plates, a brass-rimmed end with a manhole boss), both steam domes (riveted
base, brass bell, collar and crown), the steam cylinder (riveted flanges, a mahogany-lagged barrel with
brass bands, a gland where the rod comes out), the emergency valve (a weighted lever below) and steam
release, the iron pipe, the chimney and the pump, with their damaged and rust variants. 17 models,
104 cubes, 19 textures in all (`tools/brass_more.py`).

| Shot | |
|---|---|
| Current look (no pack) | ![](screenshots/brass_rig_nopack_overview.png) |
| Brass overview | ![](screenshots/brass_rig_overview.png) |
| Boiler | ![](screenshots/brass_rig_boiler.png) |
| Engines (cylinders, flywheels, rods) | ![](screenshots/brass_rig_engine.png) |
| Flywheel and crank, three frames 3 ticks apart | ![](screenshots/brass_rig_motion.gif) |

The rig is `/fras scenario boiler_house` (boilers spec 12, criterion 1) built in the `fras-styles` world:
a 2×2×4 iron boiler on a 2×2 coal firebox with a chimney, a creative water source, three domes, two
emergency valves at 5.5 bar, and two twin-cylinder engines on 64 Nm load banks. After 3000 sprinted ticks
it was running steadily: both flywheels at **52.0 RPM**, the boiler gauge at **5.3–5.4 bar** (the safety
valves venting, which is the steam in the shots).

### The Rust change: pack-skinnable code-drawn parts

The flywheel, the cylinder's piston rod, crosshead and connecting rod, shafts, bearings, stubs, the
governor's flyballs and the valve handwheel are drawn in code. They used vanilla sprite names, so no pack
could change them. `src/game/skin.rs` gives each of those sprites a key. A resource pack may name another
block sprite for any key in `assets/<namespace>/fras_skin/*.json`, which is read by a client reload
listener (`add_client_reload_listeners`) on every resource reload:

| Key | Default | Drawn on |
|---|---|---|
| `iron` | `block/iron_block` | iron shafts, axles, flywheel hub and crank web, crosshead, connecting rod |
| `housing` | `block/polished_andesite` | bearing housings |
| `wood_axle.side`, `wood_axle.end` | `block/stripped_oak_log(_top)` | wooden shafts, stubs, clutch, belt drums |
| `steel` | `block/smooth_stone` | piston rod, crank pin, spindles, valve stem |
| `flywheel.rim` | `block/anvil` | flywheel rim and spokes |
| `handwheel` | `block/red_concrete` | manual valve handwheel |
| `brass` | `block/gold_block` | governor flyballs |

With no pack nothing changes: a key no file names keeps its vanilla sprite, and rusted parts still show
their rust sprite first. Geometry stays in code. The Brass pack's `fras_skin/parts.json` maps them to
blued iron, polished steel, a brass-edged rim, varnished wood and brass. The sprites a skin names must be
in the block atlas, so the pack also uses them as the particles of the empty `flywheel`, `wooden_shaft`,
`iron_shaft` and `bearing` models. `cargo fmt`, `clippy -D warnings` and `cargo test` pass (two new tests
in `skin.rs`).

## The whole mod in Brass and Rivets

Every FRAS block now ships in Brass and Rivets, with no pack:

- **22 hand-made models** (Blockbench, `art/styles/brass/models`, 129 cubes): copper and iron pipe, firebox,
  heat exchanger, pressure gauge, tachometer, gearbox, manual, redstone, release and emergency valves,
  governor, both domes, steam cylinder, chimney, pump, the two bevel gear cases, plus the boiler and tank
  shells (texture-only: the `fras:shell` loader's geometry is unchanged).
- **Everything else is re-skinned**: `tools/gen_content.py` keeps generating the geometry and swaps each
  placeholder sprite for its brass texture (`BRASS_LOOK`): copper → polished copper, iron → blackened
  riveted iron, andesite housings → riveted iron, gold → brass, smooth stone → polished steel, logs and
  planks → varnished mahogany and oiled wood, wool belts → leather, bricks → firebrick, quartz → a cream dial,
  iron bars and trapdoors → a brass grille. Kept on purpose: redstone (signals), cracked deepslate and
  weathered copper (damage), rust sprites, and the bucket elevator's chain.
- **Code-drawn parts** (shafts, bearings, clutch, pulleys, belts, water wheel, crank, flywheel, rods,
  handwheel, flyballs, trommel drum) default to brass sprites through `game::skin` (13 keys); a resource
  pack can still override them.
- **Creative blocks** keep their marks with a brass and black hazard border instead of magenta.
- **Rust and paint** still work everywhere: the brass iron textures are in `IRONISH`, so every rust stage
  and painted item is generated from the brass models.
- 23 textures in `assets/fras/textures/block/brass/` (16×16, the brass palette).

Shots (fras-dev, world `fras-styles`, no resource pack):

| | |
|---|---|
| Every block, by milestone (back: shaft power and steam; middle: regulation and creative; front: factory) | ![](screenshots/brass_full_overview.png) |
| Shaft power and steam rows | ![](screenshots/brass_full_shaft_steam.png) |
| Regulation, creative and factory rows | ![](screenshots/brass_full_regulation_factory.png) |
| Line machines close up | ![](screenshots/brass_full_machines.png) |
| The ore line running (`/fras scenario ore_line`, 1200 ticks: 64 items made, 0 jams) | ![](screenshots/brass_full_ore_line.png) |
| The boiler house running (51.9 RPM, 5.3 bar) | ![](screenshots/brass_full_boiler_house.png) |

Left in the generated shapes (re-skinned, not remodelled): the factory machines (washer, trip hammer,
lathe, sawmill, inline grinder, trommel, belts, diverter, bucket elevator), bellows, damper, radiators,
drain, sight glass, the shaft-power blocks drawn in code, and the creative blocks. Item icons
(`assets/fras/textures/item`) are unchanged: they are materials and tools, and their palette sits with the
style already.

## Shaft line, bellows, damper and sight glass models

- **Shaft line** (standalone models, `game/part_models.rs`, models in `art/styles/brass/models/part`):
  wooden and iron shafts (brass ferrules at each joint), the bearing's housing (riveted block, brass
  bosses and cap), the clutch's collar (and its powered, redstone one), pulley hubs, the crank and the
  stubs of cased parts (gearbox, bevel gears, creative engine, load bank). The code still places, turns and
  spins them exactly as before; `orient` turns model space (axle +Y, arm +X) to each axis and face, as the
  boxes were laid out. The iron ones have a model per rust stage (generated by `gen_content.py`), so
  rust and paint still show. If a model is missing the old boxes are drawn. Pulley discs stay the exact
  polygons the belts are fitted to, now with an iron face on iron pulleys and a brass rim on all.
- **Bellows**: the animated Blockbench bellows from its proof of concept (crank, board, five bag pleats
  and rod drawn every frame from the shaft's angle, `bellows_draw.rs`), now in the brass textures.
- **Furnace damper**: a riveted box with a brass rim and throat, the flap at each of its four openings.
- **Sight glass**: brass caps and rods, a cream scale behind the water the code draws.

Checked in fras-dev (world `fras-styles`, no pack): shaft lines along X, Y and Z driven by creative
engines, two pulleys with a belt, large wooden and iron pulleys, clutches engaged and disengaged, cranks
on all six faces, bevel gear and gearbox stubs, dampers, the bellows on the running boiler house's firebox
and a sight glass on its barrel, and rust stages on an iron shaft, clutch and bearing.

| | |
|---|---|
| Overview | ![](screenshots/brass_shaft_overview.png) |
| X line: bearing, clutch, pulleys with a belt, gearbox | ![](screenshots/brass_shaft_x_line.png) |
| Y and Z lines, large pulleys | ![](screenshots/brass_shaft_y_z_pulleys.png) |
| Z line, clutch engaged / disengaged (powered) | ![](screenshots/brass_shaft_z_line_clutch.png) ![](screenshots/brass_shaft_clutch_powered.png) |
| Cranks on north, south, east, west, up, down | ![](screenshots/brass_shaft_cranks.png) |
| Turning, two frames 3 ticks apart (see the pulley) | ![](screenshots/brass_shaft_turning_1.png) ![](screenshots/brass_shaft_turning_2.png) |
| Rust: bearing leaking, clutch painted, shaft rusty | ![](screenshots/brass_shaft_rust_stages.png) |
| Bellows on the firebox, two frames apart | ![](screenshots/brass_regulation_bellows_1.png) ![](screenshots/brass_regulation_bellows_2.png) |
| Sight glass with water on the running boiler | ![](screenshots/brass_regulation_boiler_sight_glass.png) |
| Dampers | ![](screenshots/brass_regulation_dampers.png) |

Still drawn as boxes by code: the bearing's mount bracket, the water wheel, the flywheel, the cylinder's
rods, the handwheel, the governor's flyballs and the grinder's gear and rollers (all with brass sprites).

## The rest of the models

- **Factory line and the remaining blocks** (`art/styles/tools/brass_rest.py`, Blockbench): conveyor belts
  (flat, rising, falling), both diverters, the bucket elevator (body, boot, head), the washer, trip hammer,
  lathe, sawmill and inline grinder, machine drives (side and down), the trommel (loose, ends, middles,
  sockets), both radiators, the drain (and damaged), the grinder, and the creative engine's and load bank's
  casings. Each starts from `gen_content.py`'s own geometry, so belt surfaces, sockets, footprints and
  everything the code draws against stay exactly where they were, then gets iron rails, brass caps, hoops,
  bands, bolts and cages.
- **More code-drawn parts on standalone models** (`part_models.rs`): the flywheel (a 16-sided ring of
  22.5° boxes, eight spokes, hub, crank pin and web where the rod expects them), the water wheel (eight
  paddles, brass hub), the valve handwheel (brass, four spokes), the governor's flyballs (one model for
  each of the eight steps out) and the grinder's gear. The flywheel and flyballs rust with their blocks.
- **Item icons**: block items show the block models; the wrench is brass, the hand hammer dark iron on
  mahogany, and every flat icon's outline is the style's blackened brown. Materials (plates, dusts, crushed
  ore, rods, gears, rivets) keep their metal colours so they stay easy to tell apart.

Checked in fras-dev (`fras-styles`, no pack): the boiler house running (52 RPM) with the new flywheels
turning, the ore line running (900 ticks: 38 items made, 0 jams), the water wheel turning in falling
water (-23.6 RPM), the full showcase, and the creative tabs.

| | |
|---|---|
| Every block | ![](screenshots/brass_final_showcase.png) |
| Boiler house running | ![](screenshots/brass_final_boiler_house.png) |
| Flywheels turning, two frames | ![](screenshots/brass_rest_flywheel_1.png) ![](screenshots/brass_rest_flywheel_2.png) |
| Ore line running | ![](screenshots/brass_final_ore_line.png) |
| Line machines | ![](screenshots/brass_rest_machines.png) |
| Water wheel in water | ![](screenshots/brass_rest_water_wheel.png) |
| Creative tabs (item icons) | ![](screenshots/brass_final_tab.png) ![](screenshots/brass_final_tab_creative.png) |

Still boxes or quads in code (all in brass sprites): the cylinder's piston rod, crosshead and connecting
rod (they are laid between moving points each frame), the bearing's mount bracket, the grinder's two
rollers, the belts and their rollers, the diverter's flap and the machines' moving parts drawn by
`belt_draw.rs` (washer paddles, trip hammer, lathe, saw blade, trommel drum), and the pulley discs (kept
as exact polygons for the belts). The shafts', pulleys' and crank's item icons keep their generated shapes.

## Second pass: water wheel, flywheel, pulleys, heat exchanger

- **Water wheel**, redesigned as a mill wheel: two wooden rims shod with iron tyres, sixteen paddle boards
  between them reaching the old 3-block span, eight oak arms a side into a cast iron hub with brass flanges.
- **Flywheel**, redesigned as a mill engine's: a heavy cast rim (16 segments) with a turned inner lip and
  polished brass beads on both edges, eight tapered spokes, an octagonal bossed hub with brass rings, and
  the crank pin (with a brass cap) and web exactly where the cylinder's rod meets them. Nothing stands in
  the rod's sweep. It still rusts with the block.
- Both are built from boxes placed on the four axis spokes and turned about the wheel's centre in 22.5°
  steps (`around` in `brass_more.py`), so every segment keeps its true shape and the wheel spins without
  wobble; neighbouring segments are staggered a hair so overlaps never z-fight.
- **Pulleys**: the faces are drawn as one triangle per side, the side's edge across the sprite, so the
  boards run in straight rings parallel to each side instead of the skewed kites they were; wooden, iron
  and large pulleys alike. The rim was already straight.
- **Heat exchanger direction**: the blockstate already carries it. `facing` is the outlet, the opposite
  face the inlet (`build.rs`: `ExOut` on `dir`, `ExIn` on its opposite; cooling spec 5.1). The model,
  outlet up and turned by `facing` like before, now shows it: a red band and a broad bolted brass flange
  with a red ring at the hot inlet, a blue band and a plain copper stub at the cooled outlet, and an arrow
  plate on each side pointing from inlet to outlet. Rust and paint still take the iron bands; the damaged
  model cracks the shell and keeps the markings.

| | |
|---|---|
| Water wheel (Blockbench) | ![](screenshots/brass_v2_water_wheel_bb_front.png) ![](screenshots/brass_v2_water_wheel_bb_three_quarter.png) |
| Water wheel turning in water, two frames | ![](screenshots/brass_v2_water_wheel_1.png) ![](screenshots/brass_v2_water_wheel_2.png) |
| Flywheel (Blockbench) | ![](screenshots/brass_v2_flywheel_bb_front.png) ![](screenshots/brass_v2_flywheel_bb_three_quarter.png) |
| Flywheels on the running boiler house, two frames | ![](screenshots/brass_v2_flywheel_1.png) ![](screenshots/brass_v2_flywheel_2.png) |
| Pulleys with a belt; large pulleys | ![](screenshots/brass_v2_pulleys_belt.png) ![](screenshots/brass_v2_pulleys_large_and_exchangers.png) |
| Heat exchanger (Blockbench) | ![](screenshots/brass_v2_heat_exchanger_bb.png) |
| Heat exchangers on hot water, facing east and up | ![](screenshots/brass_v2_heat_exchanger_east.png) ![](screenshots/brass_v2_heat_exchanger_up.png) |

## Pipes: plain runs, collars where they turn, caps where they stop

A straight run (two opposite connections and nothing else) is one plain tube. At a bend, tee or cross
every arm has its collar (a flange where it meets the next block and a ring); a pipe with a single
connection has a cap on its open side. The blockstates pick these with multipart conditions over the six
connection properties, so no block state changed; rust and paint carry into each condition.

Breaking a pipe used to leave its neighbours' face flags set, so the remaining pipe kept an arm reaching
into the empty block with its end open. Now a pipe whose neighbour changes drops every connected face
whose neighbour no longer takes a pipe (`pipes::drop_loose`, queued from the pipe's `neighbor_changed`),
so a broken run ends capped.

The governor is one brass casing from face to face along its pipe axis (no copper stub or dark seam
between it and the pipe). The steam cylinder has an exhaust port on the side every horizontal facing
turns up, so the exhaust pipe meets it.

| | |
|---|---|
| Overview: runs, bends, tees, crosses, caps, broken runs, governors, cylinders | ![](screenshots/brass_v4_overview.png) |
| A run with its middle piece broken: both ends capped | ![](screenshots/brass_v4_broken_run.png) |
| Governor on an iron line | ![](screenshots/brass_v4_governor.png) |
| Cylinders with exhaust pipes; a vertical governor | ![](screenshots/brass_v4_cylinders_governor_y.png) |

## What adopting a style would mean

- Block models move from `tools/gen_content.py`'s generated JSON to the style's models (or the script
  writes them). Texture files go in `assets/fras/textures/block/`. The rust variants keep working
  unchanged if each model keeps a `band` texture key.
- Only these 8 blocks have been restyled so far. Every other FRAS block would need the same treatment.
- **Code-drawn parts**: the shafts in the first set of shots look the same in every style because they
  are drawn in code with vanilla sprite names. The skin change above (option: FRAS-owned sprite keys)
  makes their textures pack-restylable; the gauge needle keeps its signal colours. Restyling their
  geometry too would need standalone models (`BlockEntityDrawContext::terrain_model`).
- The scene blocks keep their current behaviour: the gauge dial stays face up with its top at y=2 (the
  needle is drawn at y 2.05–2.8 within radius 4.5), and the valve's east side stays clear for the handwheel.

## Files

- `tools/gen.py` writes each style's textures (`<style>/textures/`), the cube data (`<style>/spec.json`),
  the derived models and `pack.mcmeta`: `python3 -I art/styles/tools/gen.py <vanilla textures/block dir>`.
  It uses `tools/tex.py`, a pure-Python PNG writer (no PIL).
- `tools/bb_build.js` runs in Blockbench (MCP `execute_script`, params `{specs: [<abs spec.json>...]}`).
  For each model it creates a `java_block` project, loads the textures, adds the cubes with relative auto
  UVs, saves `<style>/bbmodel/<model>.bbmodel` and writes the block model compiled by
  `Codecs.java_block.compile()`.
- `tools/zip_packs.sh [dest]` zips each `<style>/pack/` as `fras-style-<style>.zip` (default destination:
  the `fras-dev` resourcepacks folder).
- `pack_format` 97 (Minecraft 26.3), with `min_format` 84 and `max_format` 100.
