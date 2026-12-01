# Gauges: options for reading them at a glance

Design mock-ups only (Blockbench, `art/styles/gauges/mock.py`); nothing in the mod has changed yet. Pick one
(or a mix) and I'll build it in game.

![](screenshots/gauges_options_sheet.png)

Rows, left to right at a low and a high value: **A** dial (pressure) · **B** column (pressure);
**C** semaphore flag · **D** dial with a limit lamp; **A** dial (tachometer) · **B** column (tachometer).
Single renders: `screenshots/gauges_<option>_<low|high>_bb.png`.

## How they work today

- **Pressure gauge** (`fluids` spec 2, 10.1): a flat 12×2 plate model, face up and turned by `facing`, on
  the face of the block it was placed against, which is what it reads. The needle is drawn in code
  (`steam_draw::gauge`): black, yellow from 90 % of the red line, red above it, over 0–8 bar on a 270° sweep,
  2.5 texels long; the red arc is a short mark. `bar` and `red` are synced in its block entity.
- **Tachometer** (regulation spec): the same plate on the part it was placed against; needle drawn in code
  (`draw.rs`, `Block::Tachometer`), scale 1.25 × the red line. Placed on a shaft it sits on the shaft
  block's face, 6 texels above the 4-texel shaft: it floats.
- **Sight glass**: a frame on the boiler's face with a water column drawn in code from `level`.
- All three open the readout screen with a minute of history.

Both small plates are hard to read from more than a couple of blocks away: the dial is 10 texels, the
needle 5 texels long and 1 wide, and the zones are invisible until the needle itself turns yellow or red.

## The options

| | A: big dial | B: column | C: semaphore flag | D: dial + limit lamp |
|---|---|---|---|---|
| Look | 12-texel octagonal brass bezel, cream face with green / amber / red zones painted, 6.5-texel thick needle on a brass hub | glass tube in a brass frame, red fluid rises with the value, black red-line ring | a red arm on a post: level = idle, raised = at the limit | option A plus a lamp on a post that lights red at the red line |
| Read from 3–5 blocks | good from above or at an angle | very good, any side | good | very good |
| Read from ~10 blocks | the zone you're in, roughly | very good (fill height) | good (arm angle) | very good (lamp) |
| Precision | best (ticks) | fair | coarse | best |
| Cubes | ~25 | ~10 | ~6 | ~28 |
| Code | longer needle as a `part_models` needle model; zones in the texture; the red line arc drawn from `red` as now | fluid height drawn like the sight glass's water (code exists) | arm angle drawn in code (models only turn 22.5°) | as A, plus the lamp's sprite chosen from `bar >= red` |

Physical connection (all options): a **stem** with a riveted brass clamp reaches 6 texels down out of the
gauge into the block it reads, so on a pipe it clamps round the pipe; on a boiler, tank or casing the stem
is simply hidden inside the solid block. For the **tachometer** the stem ends in a brass **friction roller**
pressed on the shaft (option A), or a **collar** clamped round the shaft with a small drive box (option B);
the roller would spin with the shaft via `part_models`. Neither needs a block state change, since the
gauge stays its own block against the part it reads, and models may reach outside their block. Making
the tachometer part of the shaft itself (a shaft with a dial, one block) would need a new block or an
`instrument` property on shafts and a rotational part that reports its speed, which is a much bigger change
and not worth it for the look.

## Recommendation

**A (big dial) for the pressure gauge and the tachometer, with D's lamp on the pressure gauge**: it keeps the
dial's precision, the coloured zones tell normal / near / over at a glance, and the lamp is readable across
a boiler room. **B (column)** suits the boiler water level better than either gauge, so it could replace the
sight glass's look later. The flag (C) is charming but too coarse for regulation work.

## Iteration 2: the big dial, upright, four levels of detail (in game)

Built and running in fras-dev (`fras-styles`). The dial now stands upright and every variant shares one
dial frame, so they swap by block state alone (`variant=1..4` on `fras:pressure_gauge` and
`fras:tachometer`, default 2; old saves load as 2).

![](screenshots/gauges_v2_lineup.png)

| | V1 minimal | V2 zoned | V3 detailed | V4 half dial |
|---|---|---|---|---|
| Face | white, 5 bold ticks, red end zone only | cream, wide green / amber / red bands over the outer third | cream, narrow bands, major and minor ticks, dark hub | dark, 180° sweep, wide bright bands |
| Needle | thick black blade | black with a cream tip | slim brass with a tail | long cream with a brass counterweight |
| Case | plain, no bezel | brass octagonal bezel | riveted brass bezel, glass glint, stem flange | dark iron bezel |
| Cubes (case + needle) | 6 + 2 | 14 + 3 | 21 + 3 | 14 + 3 |
| At 3–5 blocks | clear | clearest: the tip sits over a colour | busiest; ticks compete with the needle | clear, needle very visible |
| At ~10 blocks | position readable, zone not | zone readable at once | needle hard to find | zone and position both readable |

The scale puts the red line at 80 % (the painted red zone begins there) so the zones are right on any boiler
or machine; a part without a red line reads 0–8 bar or 0–128 RPM.

Orientation: on the side of the block it reads, the dial looks away from it (its `facing`); on top of or
under it, it looks toward the player who placed it (a new `turn` property). The stem reaches into the block
read: a riveted pad on a pipe or vessel, a bearing over the tachometer's friction roller, which spins with
the shaft (its axis synced from the server as `shaft`).

Shots: `gauges_v2_pressure_high_near.png` and `_far.png` (boiler near its red line), `gauges_v2_speed_mid_near.png`
(64 RPM), `gauges_v2_speed_fast_near.png` and `_far.png` (110 RPM).

**Reads best:** V2 at play distance (the tip over a colour band says normal / near / over without reading the
angle); V4 from ~10 blocks (the light needle on the dark face and the half sweep make the angle unambiguous).
V1 is clean but the zone is invisible from afar; V3 is the prettiest close up and the hardest to read.
Recommendation: V2, or V4 if the dark face fits the room.

Blockbench, the four variants at 70 %: ![](screenshots/gauges_v2_bb_variants.png)

More shots: `gauges_v2_pressure_low_near.png` (0 bar on a hot-water line), `gauges_v2_speed_100rpm_near.png`.

Follow-up checks: the apparent tachometer lag did not reproduce (after a speed change all dials agree
within a few seconds; the shaft itself takes that long to spin up). Needles looked compressed toward the
top in oblique shots from above; head-on they sit where they should (0 bar at the lower left). The
tachometer's friction roller is now bigger (5 texels across, with spokes) so it shows beside the dial.

## Iteration 3: V2 refined

![](screenshots/gauges_v3_bb_front.png)

- **Needle**: 1 texel wide, solid black (with a short black tail), the brass hub cap kept at the centre.
- **Bezel**: a regular octagon of eight segments, each spanning its side at the outer edge; the four
  diagonal segments are the same box turned 45° about the dial's centre, so neighbours meet at the outer
  corners and overlap only inside the ring (set a hair back, so no faces share a plane).
- **Face and backplate**: stepped octagons (three overlapping rectangles each) that reach under the
  bezel, so no plate corner shows from the front, side or behind, and the face is covered right up to the
  bezel's inner edge.
- **Colour bands** now run out to the edge of the texture under the bezel, so no cream or brass rim shows
  between the bands and the frame. (The sector below the sweep stays cream.)
- Only V2 changed; the other variants are as they were.

Shots: `gauges_v3_bb_front.png`, `gauges_v3_bb_back.png`, `gauges_v3_bb_three_quarter.png` (Blockbench);
`gauges_v3_pipe_low.png` (on a hot-water pipe at 0 bar), `gauges_v3_boiler_high.png` (on the boiler near its
red line), `gauges_v3_shaft_high.png` (tachometer at 100 RPM on a shaft).

## Tachometer: clamped onto the shaft

The tachometer sits in the block next to the shaft, and its stem used to stop at that block's face (or a
little past it), while the shaft runs through the middle of its own block: a gap of about 6 texels. Now the
stem runs on into the shaft's block and ends in a riveted brass bearing housing (7×7×7 texels, with a dark
band) centred on the shaft, so the shaft passes through it on whichever axis it runs. It is part of the
block model, so it lines up for every mounting (side, top, bottom) and turn. The friction roller drawn in
code is gone (it would have poked out of the housing).

Limits: if the shaft is removed the housing stays (hanging on the stem); on a shaft block carrying another
part (a bearing, pulley or clutch) the housing overlaps it.

Shots: `gauges_v4_tacho_x_shaft.png` (side and top mounts on an X shaft), `gauges_v4_tacho_z_shaft_top.png`,
`gauges_v4_tacho_y_shaft_side.png`.

## Dial backs closed

From behind, the dial face had no back faces (its cubes skipped the south side) and the backplate is a
smaller octagon, so between the plate and the bezel you saw through the face to whatever was behind. The
face cubes now have back faces (the dark iron of the backplate), so the whole dial is opaque from behind
and from the sides; the front is unchanged. All variants, both blocks, all mountings.
Shots: `gauges_v5_back_bb.png`, `gauges_v5_back_bb_three_quarter.png`, `gauges_v5_back_ingame.png`.
