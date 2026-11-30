First published build of FRAS (Fire, Rust and Steam), a native Horizon technology mod for Minecraft 26.3. **Pre-release:** built from the milestone 0.5 branch (`claude/project-thread-9p1qy9`, PR #17) before it is merged into `develop`.

> **Rebuild your boiler houses before loading a world from 0.4 or earlier**, or load it with "Explosions" off. There is no migration: old boilers load under the new rules. See `CHANGELOG.md`.

## Install

Native mod pinned to Horizon build `f1bb66f` (game 26.3, mod API 0.2). Add `fras.hmod` to a Horizon instance on that build; the launcher builds it natively (`--trust-native-code`).

## What's in it

**0.5, boiler house (new)**
- Round boilers get their material's full rating, flat ones two thirds and draw as boxy tanks. Iron boilers go up to 16 blocks.
- Fireboxes are multiblocks (up to 12 blocks, at most half their boiler, one per boiler); each block is worth two old fireboxes. Bigger boilers per firebox block burn fuel more economically (75% to 150%).
- New brick chimney, as a column or a flue. A firebox without a clear chimney gives half its heat and smokes, darkening players' sight nearby.
- The wrench and screens explain firebox pairing, heat, economy, chimneys and round/flat ratings. `/fras scenario boiler_house` rig.

**0.4, factory**
- Conveyor belts, elevators and diverters; line machines with a built-in belt (inline grinder, washer, three-block trommel, lathe) that make the parts for better machines.
- Copper golem crank prototype, new steam dome and flywheel recipes.

**0.3, regulation and rust**
- Governors, dampers, emergency valves and bellows; rusting blocks and painted variants.

**0.2, steam**
- Multiblock boilers and tanks, fireboxes, steam engines, pipes, valves and pumps, with pressure, warnings and bursts.

**0.1, shaft power**
- Shafts, gears, cranks and water wheels in a rotational network with torque, speed and damage; the grinder.

Languages: English and Polish.

## Known issues
- The manifest still says version `0.1.0`; it hasn't been bumped per milestone yet.
- Not yet checked against an old 0.4 world or the perf benchmark (0.5 exit criteria 5 and 6).
