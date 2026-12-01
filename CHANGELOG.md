# Changelog

## 0.6.1 — Polish

- The tachometer's housing clamps a plain shaft only: it no longer hangs in the air over a broken shaft
  or shows through a bearing, pulley or clutch.
- Bubble columns ease off near the surface: a swimmer rests there with their head out instead of bobbing,
  and dropped items are no longer thrown out of the water.
- Sneak-wrenching a radiator also shows its heat exchanger and bank, so a bank with radiators on every face
  can still be read.
- **The furnace damper moved to the firebox**: it is the firebox's air door, on any of its side faces, and
  reads the boiler's pressure through a pipe from the port on its top. With no pipe it stays open (the
  wrench says why). **Dampers on boilers do nothing now: move them to the firebox.** Its flap swings smoothly
  with the opening instead of jumping between three positions, and creaks as it moves.
- The bellows are smithy bellows now: teardrop boards hinged at a brass nozzle, an accordion of leather,
  the crank on a riveted pedestal.
- The 0.4 line machines now show their station items and the speed of their tops and the trommel's middle
  (those values never reached the client).

## 0.6 — Waterworks

No migration, and nothing to rebuild: parts that newly take water load dry, every steam dome is now a
Copper Steam Dome at the same 100 mB/s.

- **Two heat exchangers placed outlet to inlet now form a bank**: their outlet gives hot water instead of
  water. Put a pipe between them to keep two stages.
- Waterlogging: FRAS parts placed in a water source keep it (before, placing one deleted the water). Pipes,
  pump, valves, vents, drain, radiators, gauges, sight glass, tachometer, bevel gears, crank and gearbox
  can now be waterlogged too.
- Heat exchanger banks: up to 8 in a line along their pipe axis act as one, up to 200 mB/s.
- Radiators give three times their power when waterlogged.
- Iron steam dome (200 mB/s, rusts). A boiler's domes add up.
- A waterlogged pump counts itself as a water source.
- Underwater vents bubble and don't scald; facing up they make a bubble column that lifts what is above.

## 0.5 — Boiler house

**Rebuild your boiler houses before loading a world from 0.4 or earlier** (one firebox per boiler, round
shapes, a chimney on every firebox), **or load it with the "Explosions" setting on Off.** There is no
migration: old boilers load under the new rules as they are.

- What changes in an old world: fireboxes load as 1-block fireboxes, each giving twice its old heat. On a
  boiler with several, the lowest heats it and the rest heat nothing until they are rebuilt into one box;
  touching ones join. Flat boilers (1×2×4, 2×2×1, …) are now rated two thirds, so one running above its
  new red line starts its 10-second warning and bursts. Every firebox without a chimney starts smoking.
- Round and flat boilers: round (the two short sides equal) gets the material's full rating, flat two
  thirds. Flat boilers draw as boxy tanks. Iron boilers go up to 16 blocks.
- Fireboxes are multiblocks: a box of up to 12 blocks, at most half its boiler (a 1-block boiler takes a
  1-block firebox), heating exactly one boiler. Each block is worth two 0.4 fireboxes. One bellows counts per two blocks.
- Economy: a bigger boiler per firebox block makes more steam per fuel item (75% to 150%).
- Chimney: a new brick block, a column or a flue. A firebox without one smokes, gives half its heat and
  darkens the sight of players near it.
- The wrench explains firebox pairing, heat, economy and chimneys, and round or flat ratings.
