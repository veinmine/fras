# Boilers, fireboxes and chimneys: subsystem spec

**Draft** (2026-11-28), scope: **milestone 0.5 (Boiler house)**, after 0.4. Questions Q1 to Q4 answered by Marcin (section 15); the rest are open. Amends `specs/multiblocks.md` (spec 4, section 3), `specs/steam-and-heat.md`
(spec 2, sections 3 and 4) and `specs/regulation.md` (sections 4 and 5). Builds on `Fire, rust and steam - design.md`
v2.1 (sections 4.1 and 4.4) and on what 0.2 to 0.4 shipped (`docs/development.md`). Where this spec and the specs it
amends differ, this spec wins; section 13 lists the changes to them.

Written from a design discussion with Marcin on 2026-11-28 (the "Round Boiler Balance" explainer page). Section 14
lists the open questions with the assumption this draft makes for each.

Numbers marked *(tune)* are starting values for balancing, not commitments.

---

## 1. Why

Today a boiler's water, steam space and warm-up all grow with its block count whatever its shape, and the only
thing shape changes is how many fireboxes fit (below or beside the bottom layer). So the best boiler is one block
tall and spread out (an 8-block iron boiler takes 20 fireboxes as 1×2×4, 26 as 1×1×8, 12 as 2×2×2), while real
boilers are round. Even the cube takes far more fire than one boiler should feed, and a bigger boiler gains nothing
per block over two small ones.

This spec makes four changes and adds one block:

1. **Round or flat:** round boilers get their full rated pressure, flat ones two thirds of it (section 2).
2. **Bigger limits:** iron goes from 8 to 16 blocks so 2×2 barrels fit (section 2).
3. **One firebox per boiler:** the firebox becomes a compact multiblock, at most half its boiler (section 3).
4. **Economy:** more boiler per firebox block gets more steam from each fuel item (section 4).
5. **Chimney:** every firebox needs a chimney open to the sky, or it smokes (section 5).

## 2. Boiler shapes

### 2.1 Round and flat

- A formed boiler is **round** when its two shortest dimensions are equal (1×1×n, 2×2×n, 3×3×n). Otherwise it is
  **flat**.
- A round boiler has its material's full rated pressure. A flat one has **two thirds** of it *(tune)*, which sets
  the network's red line as before (spec 2, 6). Domes take their boiler's rating, flat or round.

  | Material | Round | Flat | Size limit |
  | --- | --- | --- | --- |
  | Copper | 4 bar | 2.7 bar | 4 blocks (unchanged) |
  | Iron | 6 bar | 4 bar | **16 blocks** (was 8) |
  | Steel (tier 2) | its rating | two thirds | ~27 |

- So copper's round shapes are 1×1×1 to 1×1×4. Iron adds 1×1×5 to 1×1×16 and the 2×2 barrels 2×2×2, 2×2×3 and
  2×2×4. 2×2×1 and every 1×2×n are flat.
- Engine power grows with the square of pressure (spec 2, 9.1: torque and top speed both scale with `P`), so a
  flat iron boiler's engines give 4/9 of a round one's at their red lines. Flat stays legal for tight builds.

### 2.2 Look

- Round boilers keep the shell of spec 4, 6.1 (chamfered edges along the long axis, bands, rivets).
- Flat boilers draw as a **boxy tank**: no chamfers, flat riveted panels, and the same bands. The difference is the
  hint; the wrench states the rule.
- The long axis rule is unchanged.

### 2.3 Unchanged

Cuboid rule, all or nothing, materials never joining, domes, feed faces, gauges, contents on split and merge (spec
4, 3) all stay as they are. Explosion power `0.25 · P · ∛n` stays, capped at 4 in tier 1; a 16-block iron boiler
reaches the cap at about 6.3 bar.

## 3. Firebox multiblock

### 3.1 Formation

- A **group** of firebox blocks connected face to face forms one firebox **if and only if** it fills a complete
  cuboid that is a **box**: no side longer than twice its shortest *(tune)*. So 1×1×1, 1×1×2, 1×2×2, 2×2×1, 2×2×2,
  2×2×3, 2×3×3 and 3×3×3 form; 1×1×3, 1×1×4 and 2×2×5 don't. All or nothing, deterministic, as spec 4, 2.
- The size limit is 12 blocks in tier 1 *(tune)*: enough for half of a 16-block iron boiler plus a 2×2×3 for steel
  later.
- A single firebox block is a 1×1×1 firebox, so the entry game is unchanged in look.

### 3.2 Which boiler it heats

- A firebox **touches** a boiler when one of its blocks is directly below a block of the boiler's bottom layer, or
  beside one (the spots of spec 4, 3.3, unchanged).
- **One to one:** a firebox heats exactly one boiler, and a boiler is heated by exactly one firebox. A firebox
  touching two boilers, or a second firebox on a boiler, heats nothing; the wrench says why ("Touches two boilers:
  a firebox heats one", "This boiler already has a firebox at 12 64 -30"). Which one wins on a boiler is decided by
  position (the lowest, then by X, then by Z), so the result doesn't depend on placement order.
- **Size cap:** a firebox may be at most **half its boiler's block count** *(tune)*. A bigger one still forms but
  heats nothing ("Too big for this boiler: 6 blocks, this boiler takes 4").

### 3.3 Heat and fuel

- Each firebox block is worth **two of today's fireboxes**: a firebox of `f` blocks gives `2f` × the fuel's heat
  rate and burns fuel `2f` times as fast *(tune)*. The fuel table (spec 2, 3.1) is unchanged; heat per fuel item
  is unchanged.
- The heat into the boiler is then scaled by the boiler's **economy** (section 4), its damper and its bellows
  (section 6).

### 3.4 Inventory, door, automation

- One shared fuel inventory for the whole firebox: **one slot per firebox block** *(tune)*, and one item burning per
  pair of "today's fireboxes" is shown as one burn bar (the firebox burns as one fire).
- Hoppers and droppers insert from the top and sides of **any** block, as today; the comparator reads the shared
  inventory from any block.
- The screen is today's with more slots. Right-click on any block opens it.
- **Door:** the firebox draws one door and mouth on its front face (set by the first block placed's facing, or the
  face away from the boiler), centred, scaled to the face: a 1-block door on a 1×1 face, a 2-wide door on a
  2-wide face.
- Light 13 while burning on the door blocks; the rest of the firebox gives light 0 (it is a brick box).
- Rendering as one object uses the connected-model approach of spec 4, 6.1 (inner faces hidden, brick bonding
  continuous).

## 4. Economy

- The share of a firebox's heat that boils water depends on the ratio `r = boiler blocks / firebox blocks`:

  `economy(r) = 1.5 · r / (r + 2)` *(tune)*

  | r | 2 (largest firebox) | 4 | 6 | 8 | 16 |
  | --- | --- | --- | --- | --- | --- |
  | economy | 75% | 100% | 112% | 120% | 133% |

- At 4 boiler blocks per firebox block a boiler gets today's numbers (one coal makes 3,200 mB of steam). The
  largest firebox runs at 75%: overfiring wastes fuel. A big boiler on a small fire saves fuel, less and less, up
  to a limit of 1.5×.
- So the firebox sets **power** (fuel burnt per second) and the boiler's size per firebox block sets **economy**
  (steam per fuel item): the player's choice.

  | Boiler | Firebox | Economy | Steam on coal |
  | --- | --- | --- | --- |
  | Copper 1×1×4 | 1 block | 100% | 80 mB/s |
  | Iron 2×2×2 | 2×1×1 | 100% | 160 mB/s |
  | Iron 2×2×4 | 2×1×1 | 120% | 192 mB/s |
  | Iron 2×2×4 | 2×2×1 | 100% | 320 mB/s |
  | Iron 2×2×4 | 2×2×2 | 75% | 480 mB/s |

## 5. Chimney

### 5.1 Blocks

- A **chimney** block: a brick column block (narrower than a full block, like a wall), stacking vertically. Brick,
  so it never rusts.
- A **flue** is a chimney block placed horizontally, connecting a firebox to a chimney column; it runs at most
  **4 blocks** sideways *(tune)*, with any number of turns, so a firebox under a boiler can reach past it.
- A chimney **starts** at any face of the firebox but the door face, and **ends** at a chimney block whose top is
  under open sky (no block above it with a collision shape, checked against the level's heightmap). The column
  needs no minimum height *(tune: draft, section 5.4)*.

### 5.2 Without a chimney

- A firebox burning with **no chimney or a blocked one** (the top covered, the flue broken) **smokes**:
  - its heat is **halved** *(tune)* and fuel burns at the normal rate, so half the fuel is wasted;
  - dark smoke pours from the door, and a **smoke cloud** fills the space around it: particles that thicken over
    10 s to a radius of 4 blocks *(tune)*;
  - players inside the cloud get **Darkness**-like reduced vision (no damage) *(tune)*.
- The wrench says "No chimney: smoke can't get out" or "Chimney blocked at 12 70 -30".
- A firebox that isn't burning doesn't smoke, and a banked fire (damper shut) doesn't either.

### 5.3 With a chimney

- Smoke rises from the chimney top: grey for wood fuels, black for coal and charcoal, none for lava *(tune)*, its
  amount following the burn rate. A plant is visible from a distance.
- **One chimney per firebox.** Two fireboxes sharing a column through flues is left for later (section 14).

### 5.4 Reserved

- **Draft:** a taller chimney raising the fire's heat, beside the bellows (forced draft). Not in this spec; the
  chimney stores its height so it can be added.
- Tier 2 stacks for the coke oven and blast furnace.

### 5.5 Checks

- The chimney is found when the firebox forms or a block on or above its path changes, like multiblock validation
  (spec 4, 2), and on the heightmap update of the column's top. Never per tick.

## 6. Regulation

- **Damper** (regulation 4): unchanged in effect. With one firebox per boiler, "every firebox heating that
  boiler" is one firebox; its burn timer runs at the damper's `h`.
- **Bellows** (regulation 5): **one bellows per 2 firebox blocks** counts, each boosting its share of the firebox
  *(tune)*; a 1-block firebox takes one. Load per bellows unchanged. The boost formula is unchanged.

## 7. Wrench and tooltips

| Situation | Message |
| --- | --- |
| Formed boiler | adds "Round: rated 6 bar" or "Flat: rated 4 bar (make the two short sides equal for 6)" |
| Firebox not a box | "Not a box: no side may be more than twice the shortest" |
| Firebox too big for its boiler | "Too big for this boiler: 6 blocks, this boiler takes 4" |
| Firebox on two boilers | "Touches two boilers: a firebox heats one" |
| Second firebox | "This boiler already has a firebox at …" |
| Firebox heat | "Coal: 2 × 1000 kW × 2 blocks × 100% economy × 60% damper = 2400 kW" |
| No chimney | "No chimney: smoke can't get out" (red) |
| Chimney | "Chimney: 6 blocks, open to the sky" |

## 8. Recipes *(tune)*

| Result | Recipe |
| --- | --- |
| Firebox | unchanged: 8 bricks around a furnace (one block now does the work of two) |
| 4 chimney | `B B` / `B B` / `B B` (6 bricks) |

## 9. Existing worlds

**No migration** (decision Q3). Worlds from before 0.5 load under the new rules as they are:

- Old fireboxes load as 1×1×1 fireboxes. On a boiler with several, the first by position heats it and the rest heat
  nothing until they are rebuilt into one firebox. Each 1-block firebox now gives twice the heat it did.
- Flat boilers load derated. One running above its new red line climbs the failure ladder (spec 2, 7) like any
  over-pressure boiler; the 10 s warning still gives a player on the spot a chance.
- Fireboxes without a chimney start smoking.
- The 0.5 changelog warns in its first line: rebuild boiler houses (one firebox per boiler, round shapes,
  chimneys) before loading an old world, or load it with the explosion mode set to Off (spec 2, 7.5).

## 10. On Horizon

- The firebox becomes a multiblock kind in `sim::multi` (group, cuboid, box rule) and a part of the plant; the
  plant's firebox list becomes a list of firebox multiblocks, each with its boiler.
- Fireboxes still tick (one block entity per firebox: the lowest block holds the inventory and timer; the others
  forward their container capability to it).
- The chimney path search runs in the level tick after block changes, capped at the flue length plus the build
  height.

## 11. Code layout and tests

- `sim::multi::firebox` (box rule, size cap, one-to-one pairing by position), `sim::steam` (economy, round/flat
  rating), `sim::chimney` (path and sky check against a game-free height lookup).
- **Unit tests** at least for: round and flat in every orientation; ratings and red lines; every box shape forms
  and 1×1×3 doesn't; the size cap; one-to-one pairing independent of placement order; heat and burn rate per block;
  economy at r = 2, 4, 8; damper and bellows with a 4-block firebox; chimney found through a flue with turns,
  blocked by a block on top, broken flue; smoke halves heat; the load migration (old fireboxes, flat derating).

## 12. Exit criteria

1. A 2×2×4 iron barrel on a 2×2×1 firebox with a chimney feeds two loaded twin engines on coal without its pressure sagging below 5 bar.
2. The same boiler as 1×2×4 (flat) shows "rated 4 bar" and its gauge red line at 4.
3. A 2×2×4 on a 2×1×1 firebox makes about 20% more steam per coal than a 2×2×2 on the same firebox (measured over
   a stack of coal).
4. A firebox with its chimney capped smokes the room within 10 s and its boiler's boil rate halves; uncapping
   clears it.
5. In a world from before 0.5, the wrench explains every firebox that stopped heating and every boiler whose
   rating dropped.
6. Performance: the 0.3 benchmark plant rebuilt with multiblock fireboxes and chimneys stays within its 0.6 ms.

## 13. Changes to other specs

- **Spec 4, 3.1:** iron limit 16; round and flat (section 2). **3.3:** fireboxes are multiblocks, one per
  boiler, at most half its size (section 3). **6.1:** flat boilers draw boxy.
- **Spec 2, 3:** firebox heat per block doubles, one boiler per firebox, smoke without a chimney. **4.1:** heat is
  scaled by economy. **4.2:** targets restated with one 1-block firebox per copper 1×1×4 and a 2-block firebox per
  iron 2×2×2. **6:** flat ratings.
- **Regulation 4.3, 5.1:** one firebox per boiler; one bellows per 2 firebox blocks.
- **Design doc 4.4:** iron boilers up to 16 blocks, round shapes rated higher, one firebox per boiler, chimneys.

## 14. Open questions

Each with the assumption this draft makes.

Q1 to Q4 are answered (section 15).

1. **Q5. Flat boilers:** derated to two thirds, or not allowed to form at all? *Draft: derated.*
2. **Q6. One to one:** may one firebox heat two boilers (split, as today), or a boiler take two fireboxes?
   *Draft: no to both.*
3. **Q7. Economy above 100%:** keep "today = 100%, up to 150%", or rescale so the best economy is 100% and raise
   heat rates to match? Only changes what the wrench shows. *Draft: keep, show "economy 120%".*
4. **Q8. Firebox cost:** one block does two fireboxes' work for the same recipe. Make it dearer (two furnaces)?
   *Draft: unchanged.*
5. **Q9. Bellows:** one per 2 firebox blocks, or one per firebox with a boost that scales? *Draft: one per 2.*
6. **Q10. Chimney material and look:** brick only, or also iron pipe chimneys (rust)? *Draft: brick only.*
7. **Q11. Flue length:** 4 blocks sideways? Any minimum chimney height? *Draft: 4, no minimum.*
8. **Q12. Shared chimneys** between several fireboxes in this spec or later? *Draft: later.*
9. **Q13. Iron limit:** 16 (2×2×4), or 12 (2×2×3)? *Draft: 16.*
10. **Q14. Firebox size limit and box ratio** (12 blocks, 2:1)? *Draft: as written.*
11. **Q15. Inventory:** one slot per block, or a fixed 3 slots? *Draft: one per block.*
12. **Q16. Smoke when a boiler runs dry or a firebox is overfired?** *Draft: no, smoke is only the chimney rule.*

## 15. Decisions

Answered by Marcin on 2026-11-28.

1. **Q1. Its own milestone after 0.4** (0.5), so 0.4 ships as tested.
2. **Q2. No chimney: half heat, smoke that dims vision,** no damage (5.2).
3. **Q3. No migration:** old boiler houses need rebuilding (section 9).
4. **Q4. Fireboxes touch below or beside the bottom layer,** as today (3.2).
