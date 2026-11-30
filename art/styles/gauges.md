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
