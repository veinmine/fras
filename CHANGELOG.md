# Changelog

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
