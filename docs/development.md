# Building FRAS

FRAS is a native [Horizon](https://gitlab.com/horizon-rust/horizon) mod, packaged as one `.hmod`. It uses
the mod API's hooks only: **no mixins** so far. `[native]` in `horizon-mod.toml` pins the Horizon build
(`f1bb66f`, Nightly of 22 Nov 2026) and the horizon-mixins commit; it stays so the launcher builds the mod
natively and so a mixin can be added where no hook exists. Any mixin added later must be listed here with
the reason.

```sh
cargo horizon-mod check                                  # fetches the SDK into .horizon/sdk/ (once)
cargo test                                               # the physics and the game-free logic
cargo clippy --all-targets -- -D warnings
horizon-launcher native-build . --trust-native-code      # build it into the selected instance
cargo horizon-mod build                                  # the package: target/horizon-mod/fras.hmod
```

The package holds only what the packager picks: `assets/`, `data/`, `horizon-mod.toml` and the crate's
sources (`Cargo.toml`, `src/**/*.rs`, README, LICENSE). The art sources (`art/`, Blockbench projects and the
style generator), `tools/`, `specs/` and the docs are never packed, so nothing needs excluding; most of the
package (about 2.5 MB) is the generated `assets/`. The packager refuses a `.rs`, or a `.toml` other than
`Cargo.toml` and `horizon-mod.toml`, anywhere outside `src/`, and a test (`package::no_stray_sources_outside_src`)
fails first.

CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, clippy with `-D warnings` and the tests against
the pinned SDK. The Horizon watch is described in [watch.md](watch.md).

Horizon moved from GitHub to GitLab on 2026-12-10: its source, issues and merge requests are at
[gitlab.com/horizon-rust/horizon](https://gitlab.com/horizon-rust/horizon) (use `glab` there, not `gh`). Its
SDK releases have not moved: they are still the GitHub horizon-rust releases (`sdk-<build>`, the last Nightly
there is 22 Nov 2026), which `cargo horizon-mod` itself still names, and GitLab has no releases yet. SDK
downloads come from there unless `HORIZON_SDK_BASE` names another base; `horizon-launcher`,
`cargo horizon-mod` and CI all read it and check Horizon's release signature the same way wherever the files
come from. Since GitHub flagged the horizon-rust org (2026-11-25), CI sets it to the mirror
`https://horizon-mirror.nikitagrimm.de` (one line at the top of `ci.yml`), and locally
`HORIZON_SDK_BASE=https://horizon-mirror.nikitagrimm.de cargo horizon-mod …` does the same. The Horizon watch
builds `cargo horizon-mod` from Horizon's source on GitLab and reads the newest Nightly from the GitHub
releases, so it finds nothing new until Horizon publishes releases again; point it at their new home then.

## Layout

- `src/sim/`: the physics, free of the game, with the unit tests.
  - `geom.rs`: positions, axes, directions.
  - `rot/`: the rotational network (spec `specs/rotational-network.md`): `part.rs` (the parts and their
    numbers), `net.rs` (membership, components, rebuilds), `solve.rs` (the per-tick solve), `damage.rs`
    (warnings, jams, repair).
  - `grind.rs`: the grinder (spec `specs/grinder.md`).
  - `multi/`, `steam/`, `fluid/`, `plant/`: 0.2's boilers and tanks (cuboid rule, formation), the thermal
    model, fuels and failures, pipes, valves and pumps, and the plant that ties them together and steps
    every 4 ticks (specs `multiblocks.md`, `steam-and-heat.md`, `fluids-and-pipes.md`).
- `src/game/`: the game layer. Block hooks only queue work; `server::level_tick` (from `level_tick_post`)
  reads queued parts into the network, applies cranks, water wheels and grinder loads, ticks the network,
  then plays effects and syncs the block entities.
  - `parts.rs`: block and block-entity hooks; `tools.rs`: wrench, belt, tooltips; `grinder.rs`: the
    grinder's container, recipes and screen; `world.rs`: bearing mounts, clutches, large pulleys, water
    wheels; `draw.rs`: the rotating parts on the client; `effects.rs`: sounds and particles.
  - 0.2: `steam.rs` (the plant in a level: queued parts, the step, formations, bursts, explosions,
    scalding, warnings), `pipes.rs` (connections, valves and buckets by hand), `firebox.rs`,
    `steam_inspect.rs` (the wrench's lines), `steam_draw.rs` (flywheel, rod, handwheel, gauges) and
    `shell_model.rs` (the `fras:shell` model loader that draws formed boilers and tanks as one rounded
    shell).
  - `setpoint.rs`: the furnace damper's and emergency valve's screens (set pressure in 0.1 bar steps;
    the damper's opening charted like the readout, from the same history).
  - Debugging: `creative.rs` (the creative blocks' settings, ticks and screens) and `readout.rs` (the
    tachometer's, gauge's and sight glass's screen and their minute of history, kept in memory).
  - 0.4: `belts.rs` (belt lines, elevators and diverters in a level: forming lines, drives on the network,
    moving items, hand-offs, riding entities, saving), `machines.rs` (washer, trip hammer, lathe, sawmill, inline
    grinder and trommel: recipes, the two-block line machines and their built-in belts, drive sockets, forming
    the trommel, washer water, info screens), `belt_draw.rs` (their drawing),
    `debug.rs` and `scenario.rs` (the `/fras` commands, [debugging.md](debugging.md)) and `recipe_tree.rs`
    (tests that walk the recipe tree and check that no crafting grid is another's or vanilla's).
- `data/fras/` and `assets/fras/`: generated by `tools/gen_content.py` (block and item declarations,
  blockstates, models, loot, tags, recipes, creative tab) and `tools/gen_textures.py` (the placeholder
  item textures, own work). Run both from the repository root after changing them; the language files are
  hand-written.
- The look (Brass and Rivets, [art/styles/README.md](../art/styles/README.md)): `gen_content.py` draws its
  models with placeholder vanilla sprites and `brass_look` swaps each for its brass texture (`BRASS_LOOK`,
  textures in `assets/fras/textures/block/brass/`); the hand-made Blockbench models in
  `art/styles/brass/models` replace the generated ones (`art_models`); rust stages follow, since `IRONISH`
  lists the brass iron textures. Those models and textures come from `art/styles/tools/gen.py` and
  `brass_more.py` built in Blockbench with `bb_build.js`. Parts drawn in code take their sprites from
  `game::skin` (built-in brass defaults, overridable by a resource pack's `fras_skin/*.json`).
- Turning parts drawn from models (`game/part_models.rs`): shafts, the bearing housing, clutch collar,
  pulley hubs, crank, cased parts' stubs, flywheel, water wheel, handwheel, the governor's flyballs (one
  model per step) and the grinder's gear are standalone models (`part/…`, registered in
  `standalone_models`, resolved in `client_setup` and after each reload) that the code places, turns to
  their axis (`orient`) and spins as before; the iron ones have a model per rust stage. Without a model
  the old boxes are drawn. The bellows' moving parts are its own standalone models (`bellows_draw.rs`): since 0.6.1 the smithy bellows from `art/styles/tools/brass_more.py`, the upper board and pleats modelled flat and drawn turned by a 22.5° rest opening plus the stroke about a hinge at the nozzle (`art/bellows/pivots.json`; `art/bellows/models` is the proof of concept). The furnace damper's flap, crank arm and plate pointer are part models too (`damper_draw.rs`): the server sends the opening when it moves by more than 0.02, and the client eases the flap toward it at 0.4 of its swing per second, so it swings instead of stepping between block states.
- Gauges (`game/dial.rs`): the pressure gauge and tachometer are an upright dial. On the side of the block
  they read the face looks away from it (`facing`); on top of or under it, toward the player who placed
  it (`turn`, set at placement). The block model is the case and a stem into the block read (a riveted pad
  on a pipe or vessel; for the tachometer a bearing housing round the shaft); the needle is
  `part/gauge_needle`, turned over a 270° scale with the red line at 80 % of it.
- Pipes: a straight run (two opposite arms only) is plain tube; any other pipe has a collar on each arm,
  and a pipe with one arm a cap on its open side, chosen by multipart conditions on the six face flags.
  A pipe whose neighbour changes drops each connected face whose neighbour no longer takes a pipe
  (`pipes::drop_loose`, from the pipe's `neighbor_changed`), so a broken run ends capped.
- `tools/data/vanilla-crafting.json`: vanilla's crafting recipes and item tags for the clash test, written by
  `tools/vanilla_recipes.py` from misode/mcmeta's data dump of the game version in `horizon-mod.toml`. Rerun
  it when that version changes.

## Where 0.1 differs from the spec

Tuned in a game so the exit criteria hold; reported to veinmine:

| Spec | 0.1 | Why |
| --- | --- | --- |
| Spin-up ~2 s, coast ~3 s | `ACCEL` = 40: spin-up ~1 s, coast ~4 s | One constant sets both (a first-order lag), so the two targets can't both be met; 40 keeps the crank responsive and lets a line coast visibly. |
| Viscous friction as written | Quartered, `CONST_FRICTION` raised to 0.15 | With the spec's numbers a water wheel geared up 4× stalled well below the 64 RPM of exit criterion 3; in the sim test now ~73 RPM at the bevel. |
| Wooden bevel gear max 64 RPM | 56 RPM | In game, with more parts on the line than the sim test, a 32 Nm wheel through two gearboxes levelled off at 63.9 RPM, just under 64, and never jammed. 56 makes it jam; a crank through two gearboxes (~61 RPM) now overspeeds wood too. |
| Water wheel 4 Nm per flowing block | 8 Nm per block, still capped at 32 Nm | Tested in game: a clean overshot side gives 4 blocks' worth and the far side's flow pushes the other way, so 4 Nm per block topped out at 16 to 24 Nm and a wheel couldn't run one grinder well (criterion 2) or overspeed a wooden bevel through two gearboxes (criterion 3). With 8 a clean overshot side reaches the 32 Nm cap the spec's balance assumes. Open water spilling over the hub cancels the push: wall the source in. |
| A rebuild of 2000 parts in 2 ms | ~4 to 6 ms (release build, measured in a test); a steady tick costs ~3 µs, well under the 0.1 ms target | Rebuilds happen only when the network changes, not every tick. |

Not in 0.1 (no hook yet, or left for later):

- The grinder's menu (`fras:grinder`) takes only grindable items into its input and nothing into its outputs,
  but hoppers follow the container's faces, which are the same for every side (`ModContainer` is static per
  block): a hopper can put any item into the input, through the socket side too.
- Items tossed onto the grinder aren't pulled in.
- The hand hammer is a crafting remainder and doesn't wear out.
- Shift-click in the grinder screen uses the default quick-move (first slot with room, never a result slot).

## Where 0.2 differs from the spec

| Spec | 0.2 | Why |
| --- | --- | --- |
| Flywheel and pump friction 0.05 | 0.0125 | 0.1's quartered convention for viscous friction (see above), so the same number means the same drag. |
| Flywheel inertia 200 | 90 | With 200 an engine at 4 bar took 22.5 s to spin up against the ~10 s of exit criterion 2 (sim test). |
| 64 flag combinations × 3 axes of static shell models | One model file per combination naming the `fras:shell` loader, which builds the quads | Generated JSON can't round edges without many small elements; the loader draws only outer faces with rounded long edges, every UV inside its sprite. |
| Firebox: extraction from below takes the empty buckets lava leaves | No extraction | A `ModContainer`'s output faces are static; the empty bucket stays in the slot for the player. |
| Gauges and sight glasses don't tick | They tick, like the tachometer | The block entity reads the plant and syncs only when the shown value moves. |
| Pump waterlogging | Done in 0.6 (waterworks spec 2.3) | |
| Fluid capability for other mods | Not yet | Left for 0.3 (fluids spec 10). |
| Explosion setting reaches dedicated servers | Client setting; a dedicated server stays on "full" | Settings are client-side in this Horizon build. |
| Pump rocking beam moves with speed | Static | |
| A new pipe connects the face it was placed against first | Faces in direction order | Contents still decide which faces join. |
| Flywheel blocked: "Blocked by Stone at …" | "Blocked at x y z" | No block names from a state in the API. |
| Performance: 50 boilers, 50 engines, 2000 pipes under 0.2 ms per tick; a 2000-pipe rebuild under 2 ms | ~0.46 ms per tick in game (steam step 0.12, shell saves 0.13, block entities 0.20, of which ~0.13 is Horizon copying each block entity's data); rebuild ~0.6 ms alone, ~2.1 ms with the 50-boiler plant in the level | Measured on archmage. A rebuild rebuilds every plant in the level; per-network rebuilds and fewer ticking block entities are left for later. |
| Hot steam pipe 1 damage per second | 1 damage every half second, like a magma block | At 1 per second a fed player's regeneration cancelled it out in game. |

## Where 0.3 differs from the spec

Tested in game on archmage (exit criteria in section 11 of `specs/regulation.md`):

| Spec | 0.3 | Why |
| --- | --- | --- |
| Flyball damping `ζ` 0.2; hunting from sensitivity 2 with one flywheel (regulation 3.5) | `ζ` 0.6: at the spec's rig (4 bar, target 90) hunting starts at sensitivity 4 and a second flywheel steadies it; at 5 bar and target 64 sensitivities 2 to 5 hunt and a second flywheel halves the swing | With 0.2 the default sensitivity 1 hunted ±10 RPM in game at target 64 and 5 bar. With 0.6 sensitivity 1 is steady from 2 to 6 bar, targets 32 to 128, loads up to 24 Nm (unit test). |
| A load drop keeps the speed at or under the target (criterion 1) | It can overshoot by a few RPM, then settles under the target | Flyball lag; the model in `tools/governor_sim.py` overshoots too. In game at sensitivity 1: peak 63.6 RPM at target 64, settling at 61. |
| Target 8 to 192 RPM in steps of 8 (regulation 3.4) | Steps of 2 RPM; shift-click for 10 | Marcin, after testing: 8 was too coarse. |
| The governor's menu has no slots | One hidden slot that no face reaches | Horizon's menu declarations need 1 to 256 slots. |
| Pre-painted items place painted parts through their `minecraft:block_state` component | Placement sets `rust=painted` when the held item is a painted variant | The component isn't applied when an item places a mod block. |
| An idle governed plant banks its fire (criterion 6) | It turns the fire down to the steam the idling engines and the feed still need (about 15% open in the test plant); it banks fully when steam use stops, or by redstone | Heat in equals steam out: idling engines still draw steam. |
| Paint from 2 pigment + 1 water bottle | 2 pigment + any potion (`minecraft:potion`) | A crafting recipe can't check the potion's contents. |
| Rust flakes → pigment (no grinding numbers given) | 2 revolutions, load 3 Nm | Like bone and wool. |
| A rusting part's count is saved with its block on every random tick | Kept in memory, written every 9 counts and on each stage change | A block entity write per random tick cost ~50 µs; a reload loses at most 8 of the 18 counts a stage needs. |
| Routing: each node fed along one route from the sources (fluids 5) | Water, hot water and exhaust route source by source, each on its own tree, sharing the throughput left; cooled machines first, exchangers last | On one tree two lines from different sources that merge left one source with nowhere to go (a cooled grinder's hot water behind an exchanger's outlet: it lost cooling and jammed). |
| Hot water feed first (cooling 7.4) within a network | Hot water networks are routed before water networks | A boiler fed both ways could fill from the cold network first, whatever order networks were built in. |
| Performance: 0.2 plant plus 50 governors, dampers, bellows and exchangers under 0.6 ms per tick | ~0.64 ms of the mod's own time per tick (level work 0.47, fireboxes 0.15, governors 0.02), plus Horizon's block entity copying; the whole server tick went from 1.3 to ~2.2 ms. 2000 rusting parts in rain: 0.021 to 0.026 ms per tick | Measured on archmage with timers around the hooks. Governors refresh menu and look every 4th tick; fireboxes visit the level state once per tick. The steam step itself is ~0.16 ms per tick, the rest of the step (saves, syncs) ~0.15. |

Not in 0.3 yet:

- The cooled grinder test plant reached 116 RPM, not 120 (criterion 10): one boiler's steam at the damper's 5.5 bar was the limit; the grinder runs to 128 cooled.
- A rusted-through governor or damper shows only its rust line in the overlay, not its settings.

## Where 0.4 differs from the spec

Not tested in a game yet: built and checked with `cargo test` only (the sim, the recipe tree, translations).
The exit criteria are in section 9 of `specs/progression.md`; the `/fras` commands ([debugging.md](debugging.md))
are there to make that quick.

| Spec | 0.4 | Why |
| --- | --- | --- |
| Copper golem (`specs/copper-golem.md`) | Prototype on its own branch (`src/game/golem.rs`, `src/sim/golem.rs`) | Not merged into 0.4 until Marcin decides to keep it. See the rows below. |
| Golem: 8 Nm stall, 16 RPM top (CG1) | Holds the crank at 12 RPM (the grinder's minimum) with up to 12 Nm; slows beyond that | Marcin, 2026-11-27: the 8/16 curve sagged to 3 RPM under a grinder grinding ore. |
| Golem: the lead goes into a hitch you punch to unassign | Using the crank while leading the golem hitches it, whatever is in hand, and the lead goes into the crank; an empty hand or a lead on a crank with a golem takes it back on the player's lead; breaking the crank drops the lead | No knot entity without a fence; the crank itself is the hitch. Leading the golem uses the player's only lead, so hitching and unhitching need no lead item (Marcin, 2026-11-27). A crank with a golem is turned by hand only with something other than a lead in hand. |
| Golem: a brain behaviour holds it at the crank | The brain behaviour walks it there; at the spot it is snapped into place and its AI paused (`set_ai_paused`, saved by Horizon) | Paused AI also stops its errands and its looking about, so its head doesn't move while it works. |
| Golem: right arm rotates about the shoulder | It also stretches (0.6 to 1.5 times its length) | The vanilla arm has no elbow and the grip's distance from the shoulder changes through the turn. |
| Golem: a scraped statue carries on | The revived golem (a new UUID, vanilla) standing in the spot is taken back by the crank | Vanilla makes a new entity from the statue. |
| A line machine holds 2 items | Its built-in belt holds 2; a hopper can also fill its one hidden inbox slot with a stack | A `ModContainer` slot takes a whole stack. Belt ends wait until the inbox is empty, so lines back up as they should. |
| Placing a machine where it can't go does nothing | Refused, but the client shows the block for a moment | The refusal is server-side (`state_for_placement`); the client predicts the placement first. |
| Sneak-right-click puts the whole stack on a belt | Puts up to two (one block's worth) | Room appears only as the line moves; the rest stays in hand. |
| Hoppers can't feed a machine through its socket | They can, as in 0.1 | `ModContainer` faces are the same for every side. Belt ends check the face themselves. |
| Steam dome `CCC` / `C C`; flywheel `III` / `ISI` / `III` (`specs/multiblocks.md` 8) | Steam dome `CCC` / `CPC` (a copper pipe in the gap); flywheel `IBI` / `ISI` / `IBI` (2 iron blocks) | The dome's grid is vanilla's copper helmet and the flywheel's is the large iron pulley's, so neither could be made (Marcin, 2026-11-27). `recipe_tree.rs` now fails on any such clash. |

## Where 0.5 differs from the spec

The spec is `specs/boilers.md`; its exit criteria are in section 12.

| Spec | 0.5 | Why |
| --- | --- | --- |
| One shared fuel inventory, one slot per block; one screen with every slot (3.4) | Each firebox block keeps its own slot; the holder (the lowest corner) burns from its own and swaps in a member's fuel when its slot has nothing to burn (an empty bucket goes back). Every block's screen shows its own slot and the whole fire's data; a comparator reads its own block's slot | A `ModContainer` can't forward to another block entity. Hoppers fill any block as the spec wants. |
| Door on the first placed block's facing, or away from the boiler (3.4) | The holder's facing, or away from the boiler when it faces into it; every door block is turned to it | Placement order isn't saved. |
| Door scaled to the face, connected brick model (3.4) | The bottom row of the door face draws the door (the middle one of three); the other blocks are plain brick. Light only on the door blocks | A connected firebox model is left for later; the look already reads as one firebox. |
| Chimney found on block changes on or above its path and on heightmap updates (5.5) | Found when a chimney block is placed or broken, after every plant rebuild, and every 2 s (`boiler_house::chimneys`) | No hook for arbitrary block changes or heightmap updates without a mixin. A firebox the game hasn't checked yet doesn't smoke. |
| "Darkness-like" reduced vision in the smoke (5.2) | Vanilla Darkness, 3 s, refreshed every second for players within the cloud's radius | The closest vanilla effect, with no damage. |
| Flat boilers: boxy, flat riveted panels, the same bands (2.2) | The shell loader draws them without rounded edges, with the same textures (a `flat` block state) | |
| Creative firebox (not in the spec) | Always one block; its set heat goes in as it is (no ×2 per block, economy or chimney); may heat a boiler of any size | It is a testing tool: what you set is what the boiler gets. |

## Where 0.6 differs from the spec

The spec is `specs/waterworks.md`; its exit criteria are in section 10.

| Spec | 0.6 | Why |
| --- | --- | --- |
| A bank's outlet buffer is held by its outlet block (3.2) | Held by its first block, which keys the bank, sized 100 mB per block | One key for the bank's state, routing and buffer. The buffer isn't saved per block, so nothing a player sees changes. |
| A leaking block drips "its leak" from the bank's intake (3.2) | Each leaking block drips 10 mB/s of the bank's intake, shown at that block | One leak rate per rusted-through block, as for other parts. |
| Placement fix: "the placement fluid is a water source" (2.2) | The event's fluid is a source and the block being replaced is water or a bubble column | The hook gives the fluid as a key; reading the block there needs no key lookup. |
| Bubble column at soul sand's strength (2.6) | Each tick an entity in the column gains up to 0.06 blocks a tick of upward speed, up to 0.7, both scaled by the vent's flow; over the last 2 blocks before the surface that speed tapers to nothing (feet 0.4 under) and a faster riser is braked by up to 0.15 a tick, so there is no surface launch | Soul sand's in-water numbers down low. The column is refreshed with the plant step (every 4 ticks). Soul sand's hard top edge made a swimmer bob (±0.3, then ±0.12 with the top block left out) and threw items 1.6 blocks out of the water (0.6.1 retest); the taper lands both at rest. |
| Every waterloggable part takes a bucket (2.3) | Parts that use a right-click (emergency valve, sight glass, pressure gauge, tachometer, crank) take one only while sneaking | As a vanilla chest: the click goes to the part first. |
| Gauge face, needle colours (fluids 10.1, regulation) | An upright dial with painted green / amber / red zones and a black needle, the red line at 80 % of the scale; the readout screen is unchanged | Readable at a glance from a few blocks; the old flat plate turned its needle yellow or red. |
| Templates: heavy core for the parts that had no waterloggable one (2.4) | Heavy core for 17 parts, with their old template's sounds declared; parts whose template gave their shape get a full cube; the wooden bevel gear and crank no longer burn | The W8 spike passed in game. Heavy core isn't flammable. |

## Testing in a game

Use a separate instance (`fras-dev`). Speed things up: `/tp` to the test site instead of walking, and
`/tick rate 100` (or `/tick sprint`) while waiting for spin-up, coasting, warnings or grinding. The exit
criteria are in section 13 of `specs/rotational-network.md` (0.1), section 11 of `specs/regulation.md` (0.3), section 9 of `specs/progression.md` (0.4). For 0.4, `/fras scenario ore_line` and `/fras run` (see [debugging.md](debugging.md)) save building and waiting.
Start the client with `offscreen` when its window isn't visible (a hidden window gets no frames, so the
game stalls). For rust, `/gamerule random_tick_speed 300` and rain; feed test boilers from a big tank
(`fill … fras:storage_tank{pv:1,water:4000d,content:"water"}`) or they run dry and burst.
