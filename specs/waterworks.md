# Waterlogging, exchanger banks and the iron dome: subsystem spec

Version 1.0 (2026-11-30), scope: **milestone 0.6 (Waterworks**, working name**)**, after 0.5.
Amends `specs/cooling.md` (sections 5, 6 and 12), `specs/multiblocks.md` (3.2), `specs/fluids-and-pipes.md` (7.2)
and `specs/steam-and-heat.md` (the dome's throughput). Builds on what 0.2 to 0.5 shipped (`docs/development.md`).
Where this spec and the specs it amends differ, this spec wins; section 12 lists the changes to them.

Written from Marcin's four asks on 2026-11-30 (an iron dome; chainable heat exchangers; waterloggable radiators,
pipes, pumps, shafts and pulleys; exchanger cooling that depends on waterlogged radiators) and a read of the code
on `develop` after PR #17. **Reviewed with Marcin** on 2026-11-30: section 13 lists the questions, section 14 the
decisions (W5 and W6 changed the draft: the governor stays dry, the gearbox waterlogs, vents make bubble columns).

Numbers marked *(tune)* are starting values for balancing, not commitments.

---

## 1. Why

- **0.5 doubled the steam a firebox block makes** (80 mB/s on coal at 100% economy), but cooling stayed at 0.3's
  numbers. One fully fitted, waterlogged exchanger still condenses about 38 mB/s, so a 2×2×4 iron barrel on a
  2×2×1 firebox (320 mB/s) needs nine exchangers, each with its own tee, and 36 radiators. That is the "pain in
  the ass": the 0.3 rule of thumb (one exchanger per firebox) is now one exchanger per half a firebox block.
- **Domes cap at 100 mB/s each**, so the same boiler needs four copper domes and its iron pipes (200 mB/s) are
  never full from one dome.
- **Placing a FRAS part in water deletes the water**, even for parts that already have a `waterlogged` state
  (section 2.2). Pumps sit by water, shafts cross rivers, exchangers want to be in water, and all of them destroy
  it today.

## 2. Waterlogging

### 2.1 What Horizon offers

- A Horizon block gets its block class, and so its waterlogging, from its vanilla **template**. There is no
  "waterloggable" flag in a declaration (SDK `content_declarations.rs`: a `Block` has a `template` and
  `state_properties` "which its template does not have").
- FRAS already uses `minecraft:iron_chain` as the template of the wooden and iron shafts, bearing, clutch, the
  four pulleys and the heat exchanger. They all have a `waterlogged` state, plus the chain's `axis`.
- A waterlogged block holds a water **source**: it renders water, spreads it, lets a bucket take it out, and
  keeps it when the water around it is drained. Flowing water never waterlogs a block. All vanilla behaviour.

### 2.2 The bug today

`BlockHooks::state_for_placement` (`src/game/parts.rs`) answers every FRAS placement and starts from the block's
**default** state, which has `waterlogged=false`; it never reads the event's `fluid`. So a shaft, pulley or
exchanger placed in water comes out dry and the water is gone. The only way to get a waterlogged exchanger (and
its 0.3 bonus) is to place it dry and bucket water into it afterwards.

**Fix (all waterloggable blocks, one place):** after the per-block match, if the block has a `waterlogged`
property and the placement fluid is a water source, set `waterlogged=true`.

### 2.3 Which blocks

| Waterloggable in 0.6 | Why |
| --- | --- |
| Wooden and iron shafts, bearing, clutch, the four pulleys | Already have the state; only the placement fix (2.2) |
| Heat exchanger | Already has the state; placement fix |
| Copper and iron radiators | Marcin's ask; they now cool better in water (section 4) |
| Copper and iron pipes | Marcin's ask: a pipe through a lake or into a sea intake |
| Pump | Marcin's ask; finishes fluids spec 7.2: a waterlogged pump counts itself as one of its five sources (0.2 left this out, `docs/development.md`) |
| Manual and redstone valve | In-line pipe parts: a pipe run underwater shouldn't break at the valve |
| Steam release, emergency valve | Pipe-end parts; underwater they vent as a bubble column (2.6) |
| Drain | An underwater outfall is the obvious place for one |
| Pressure gauge, sight glass, tachometer | Thin attachments on parts that can now be underwater |
| Wooden and iron bevel gears, crank | Thin drivetrain parts next to waterlogged shafts |
| Gearbox | Its gears run in a closed case (Marcin, W5) |

| Left dry | Why |
| --- | --- |
| Boilers, tanks, domes, cylinder, flywheel, firebox, chimney, bellows | Full blocks or multiblocks; a waterlogged firebox or chimney makes no sense |
| Governor | Its flyballs spin in the open: water would stop them (Marcin, W5). A governor in a waterlogged pipe run is a dry gap: water stops at it |
| Water wheel | A waterlogged hub would spill a source into its own paddle ring, which cancels the push (0.1 found open water over the hub does that) |
| Belts, elevators, machines | Water pushes item entities; underwater belts would fight it |
| Damper | Sits on a firebox since 0.6.1 (regulation 4.1), which stays dry; nothing gained |
| Creative blocks | Not needed |

### 2.4 Templates

- **Plan:** give every block in the first table a waterloggable template. The proven one is `minecraft:iron_chain`.
  Its cost: a spare `axis` property on blocks that use `facing` (three times the states: an iron pipe goes from
  640 to 3,840 states), and blocks that declare their own `axis` (manual and redstone valve) must drop
  it and use the chain's, which has the same name and values.
- **Spike first** (half a day on archmage, before the rest of 0.6): try a template whose only state is
  `waterlogged`, so no spare `axis`: `minecraft:heavy_core` (no known side behaviour) or
  `minecraft:waxed_copper_grate` (lets light through). Check placement, bucket in and out, a sponge, survival in
  a block update, and that nothing of the template's behaviour shows. If neither is clean, use the chain.
- Sounds and hardness come from the declaration, as now, so a template change doesn't change how a part feels.

### 2.5 Side effects

- **Rust:** a waterlogged iron part already rusts at the fastest rate (rust spec, cause "waterlogged"). Underwater
  iron pipes, pumps, shafts and radiators must be painted, or built in copper. That is the intended trade, not a
  bug, but the wrench should say it ("waterlogged: rusts fastest, paint it").
- **Hot pipes** still burn on touch when waterlogged.
- **Vents underwater:** see 2.6.
- **Drain:** waterlogged, dumping hot water shows bubbles instead of steam puffs.
- **One bucket is enough:** waterlogging needs a source in the block, not a lake. Tier 1 has no environmental
  heat, so a bucket in a sealed pocket cools forever. Accepted as in 0.3.
- **Rebuilds:** filling or emptying a waterlogged block is a state change. Plant parts already queue a refresh
  on any state change (`on_block_state_change`), so wet exchangers and radiators update; shafts get the usual
  property refresh, not a network rebuild. Buckets are rare, so the cost is fine.

### 2.6 Vents make bubble columns

- A waterlogged steam release or emergency valve **facing up**, while it vents, makes an **upward bubble column**
  like soul sand's *(Marcin, W6)*: bubbles rise from it through the water above to the surface, and players, mobs,
  items and boats in that water are pushed up. It stops when the vent closes. A vent facing sideways or down
  bubbles and hisses but makes no column. Underwater vents don't scald *(tune)*.
- The push follows the flow: full strength (soul sand's) at 100 mB/s or more, less below *(tune)*. The column
  reaches up to 16 blocks of water *(tune)*.
- **Not vanilla's bubble column block:** vanilla checks for soul sand or magma below by block, so a column on a FRAS
  block would pop the next tick, and making it stay needs a mixin. FRAS draws its own column instead: bubble
  particles, and in the level tick a push on every entity in the water above each venting vent
  (`level_entities_in` and `entity_push`, both server side). Venting vents are few, so this costs little.
- **Check in game:** that a server-side push moves a swimming player smoothly (player motion is the client's).
  If it stutters, the column only pushes mobs, items and boats, and the player gets the particles.

## 3. Heat exchanger banks

### 3.1 Formation

- **Heat exchangers in a straight line along their pipe axis, all facing the same way, outlet face to inlet face,
  form one bank** *(Marcin: "chainable")*. Its inlet is the first block's inlet face, its outlet the last block's
  outlet face. Inner faces join the blocks, not pipes.
- Up to **8 blocks** *(tune)*. A longer line is all or nothing like other multiblocks: it doesn't work, and the
  wrench says "Too long: 9 heat exchangers, a bank takes 8".
- Found at plant rebuild, like boilers. No new block, no formed state to save.
- A single exchanger is a bank of one, so nothing changes for 0.3 builds with one.
- Every block keeps its **four side faces for radiators**, which is why a bank runs along the pipe axis and not
  side by side.

### 3.2 What a bank does

- **One consumer on its inlet network:** its power is the sum of its blocks' powers (section 4), its capacity is
  power / heat per mB, capped at **200 mB/s** *(tune)* for the bank, one iron valve body's worth, the same as an
  iron pipe can bring.
- **One conversion,** as a single exchanger: exhaust to hot water, or hot water to water. A bank with power to
  spare doesn't also cool its condensate.
- **Two stages stay possible:** two banks with a pipe between them, the second taking the first's hot water.
- Outlet buffer **100 mB per block** *(tune)*, held by the outlet block.
- A leaking (rusted through) block in a bank drips its leak from the bank's intake, as a leaking exchanger does now.
- `damaged` and rust stay per block.

### 3.3 Flow balancing

- With banks, routing sees one consumer per bank, so there's nothing new to balance. Several banks on one exhaust
  line split by capacity as parallel exchangers do today (cooling 5.3; per-source trees, `docs/development.md`).
- A big plant needs several banks anyway: 320 mB/s of exhaust is more than one iron pipe or one bank's 200. The
  natural build is one exhaust pipe and one bank per engine.

### 3.4 What changes for existing builds

Two exchangers already placed outlet-to-inlet (a series pair, cooling 5.3) become a bank: their outlet gives hot
water instead of water. Put a pipe between them to keep two stages. The changelog says so.

## 4. Cooling power

### 4.1 Rule

- An exchanger block's power is its own (in air or waterlogged, as in 0.3) plus each radiator on its side faces;
  a radiator gives more **when it is waterlogged itself**. The exchanger's own state doesn't change its radiators,
  and the other way round.
- Proposed numbers *(tune)*, recommended option (question W3):

  | Source | In air | Waterlogged |
  | --- | --- | --- |
  | Exchanger block | 250 kW | 500 kW |
  | Copper radiator | 125 kW | **375 kW** |
  | Iron radiator | 75 kW | **225 kW** |

- A leaking iron radiator gives nothing, wet or dry.

### 4.2 What that gives

| Exchanger block | Power | Condenses |
| --- | --- | --- |
| In air, 4 copper radiators in air | 750 kW | 29 mB/s |
| Waterlogged, radiators in air (today's best) | 1000 kW | 38 mB/s |
| Waterlogged, 4 iron radiators waterlogged | 1400 kW | 54 mB/s |
| **Waterlogged, 4 copper radiators waterlogged** | **2000 kW** | **77 mB/s** |

- **New rule of thumb: one fully wet exchanger block per firebox block** (80 mB/s), which puts back what 0.3
  promised before 0.5 doubled the firebox. So the 2×2×4 barrel on a 2×2×1 firebox (320 mB/s) needs four wet
  blocks, as two banks of two on two exhaust pipes, instead of nine piped exchangers.
- In air nothing changes, so dry 0.3 builds cool exactly as before. Waterlogging becomes worth 2.7× instead of
  1.3×: the reason to build the condenser in a pool.
- On hot water a single wet block reaches the 200 mB/s cap (2000 / 7 = 286), so hot water banks are only worth it
  in air.

### 4.3 Code

`exchange::power(waterlogged, radiators)` takes a radiator's wet state (`Radiator::Copper { wet }` or a wet flag
per entry); `prepare_cooling` reads it from the radiator's `spec.wet`, which `blocks.rs` sets from `waterlogged`
for radiators as it does for the exchanger; banks sum their blocks before `capacity`.

## 5. Iron steam dome

- A new block, `fras:iron_steam_dome`: **200 mB/s** *(tune)*, matching the iron pipe. The existing
  `fras:steam_dome` keeps its id and becomes **Copper Steam Dome** in English (Miedziany kołpak parowy) at 100 mB/s.
- Same rules as the copper dome (multiblocks 3.2): on a boiler's top face, takes the boiler's rating, works on
  either material, doesn't count toward the size limit.
- **Mixed domes add up:** a boiler's dome throughput is the sum of its domes (today `DOME × count` in
  `plant/build.rs`; becomes a sum per dome).
- **It rusts** unless painted, like the iron boiler under it. Leaking, it leaks steam like other leaking steam
  parts (rust spec 6) and keeps its throughput.
- Recipe *(tune)*: `PTP` / `P P` (4 iron plates, 1 rivet), the machine parts layer like the iron boiler
  (progression spec). A painted variant joins `PAINTED`.
- For the 2×2×4 barrel at 320 mB/s: two iron domes instead of four copper ones.

## 6. Wrench overlay, tooltips

- **Exchanger:** "Bank of 3: 3 × 500 kW waterlogged + 6 copper radiators in water + 2 in air = 4,250 kW;
  capped at 200 mB/s". Single blocks as in 0.3, with each radiator's wet state.
- **Radiator:** "375 kW (waterlogged)" or "125 kW: waterlog it for 375".
- **Any waterlogged iron part:** its rust line adds "waterlogged".
- **Dome:** material and mB/s; the boiler's line sums them ("Domes: 2 iron, 1 copper = 500 mB/s").
- Tooltips: iron dome "Lets steam out of a boiler: 200 mB/s."; exchanger "Line them up to make a bank. Radiators
  and water help."; radiator "Three times as good in water."

## 7. Existing worlds

**No migration code**, as in 0.5:

- Blocks whose template changes load with `waterlogged=false` (vanilla reads a saved state's properties by name
  and gives missing ones their default), so pipes, pumps and the rest come up dry with nothing lost. A block that
  was underwater before 0.6 already lost its water when it was placed. The spike checks this on a copy of a 0.5
  world.
- Blocks that drop their own `axis` for the chain's keep their saved value (same name and values).
- Series pairs of exchangers become banks (3.4).
- Every existing `steam_dome` is a copper dome, at the same 100 mB/s.

## 8. On Horizon

- No mixins. Waterlogging is the template plus the placement fix (2.2).
- New translation keys in `en_us.json` and `pl_pl.json` (the test fails otherwise).
- Banks are computed in `sim::plant` at rebuild. Rebuilds still rebuild every plant in the level (0.2 note), so a
  long bank doesn't make them noticeably slower.

## 9. Code layout and tests

- `game::effects` (or a small `game::bubbles`): the vent bubble column and its push.
- `sim::fluid::exchange`: wet radiators, bank power and capacity; `sim::plant::build`: bank formation (line, same
  facing, length cap, all or nothing), dome throughput per dome; `game::parts`: the placement fix; `game::blocks`:
  `wet` for radiators, iron dome; `tools/gen_content.py`: templates, the new block, recipe, painted item.
- **Unit tests** at least for: power with wet and dry radiators of both metals and a leaking one; a bank of 1, 3
  and 8 sums power and caps at 200; 9 in a line doesn't work; opposite facings don't join; a bank's outlet
  converts once; two banks with a pipe give two stages; banks in parallel split by capacity; a leaking block in a
  bank; mixed domes sum; the column's push from the vent's flow and its height through water; the iron dome rusts and leaks; the pump counts itself when waterlogged (5 sources at
  most); the recipe tree still reaches every item and no recipe clashes.

## 10. Exit criteria

1. Every block in the first table of 2.3 placed in a water source stays waterlogged; a bucket takes the water out
   and puts it back; none of the second table's blocks waterlog.
2. A 2×2×4 iron barrel on a 2×2×1 firebox, two iron domes, a twin engine on coal: its exhaust is fully condensed
   by two wet banks of two with copper radiators in water, with no exhaust venting at the cylinders.
3. The same banks in air vent most of the exhaust, and the wrench shows why.
4. Two exchangers outlet-to-inlet show "Bank of 2"; with a pipe between them, the second cools to water.
5. A waterlogged pump with no water around it pumps 25 mB/s.
6. An upward steam release venting at the bottom of a 5-deep pool lifts a dropped item and a player to the surface,
   and stops when it closes.
7. A 0.5 world loads with every part in place and dry, and its boilers keep their domes.
8. Performance: the 0.5 benchmark plant with its exchangers rebuilt as banks stays within 0.6 ms.

## 11. Starting numbers *(tune)*

Exchanger block 250 kW in air, 500 waterlogged. Copper radiator 125 in air, 375 waterlogged; iron 75 and 225. Bank
up to 8 blocks, 200 mB/s, buffer 100 mB per block. Copper dome 100 mB/s, iron dome 200. Waterlogged vents don't
scald; their bubble column pushes with soul sand's strength from 100 mB/s, up to 16 blocks. Pump: itself counts as a source when waterlogged, 5 at most (unchanged).

| Result | Recipe |
| --- | --- |
| Iron steam dome | `PTP` / `P P` (4 iron plates, 1 rivet) |

Polish terms: Iron steam dome: Żelazny kołpak parowy; Copper steam dome: Miedziany kołpak parowy; heat exchanger
bank: bateria wymienników ciepła; waterlogged: zalany (as vanilla's "zalany wodą" where it exists).

## 12. Changes to other specs

- **Cooling 5.1, 5.3:** exchangers in line form banks; series by adjacency becomes a bank. **5.2:** radiators
  depend on their own waterlogging; new rule of thumb. **6:** "waterlogging a radiator neither helps nor hurts" is
  replaced by 4.1. **12:** waterlogging works at placement.
- **Multiblocks 3.2:** copper and iron domes, throughput summed per dome.
- **Fluids and pipes 7.2:** the waterlogged pump counts itself (now implemented). Pipes, valves, vents and drains
  are waterloggable.
- **Design doc 4.5:** condensers in banks; one wet exchanger block per firebox block.

## 13. Questions asked

All nine were put to Marcin; his answers are in section 14.

1. **W1. Chaining means a bank:** exchangers in line along their axis act as one (section 3). *Alternative:* keep
   them separate and make tees cheaper (an exchanger with a pass-through face), which keeps parallel builds but
   still needs one pipe per exchanger.
2. **W2. A bank does one conversion and caps at 200 mB/s** (3.2), so big plants use one bank per engine.
   *Alternative:* 200 mB/s per block with inlets on every block, which also needs more pipes in.
3. **W3. Wet radiators give three times their dry power** (copper 375, iron 225), so one fully wet block condenses
   one firebox block's 80 mB/s. *Alternative:* twice (250 and 150): 58 mB/s per block, about 1.4 blocks per
   firebox block, closer to today's balance.
4. **W4. An iron dome is a new block** (section 5). *Alternative:* no new block; a dome's throughput follows the
   boiler under it (100 on copper, 200 on iron), so existing iron boilers get it for free but there's no progression
   step or rust.
5. **W5. The waterlog list of 2.3,** including valves, governor, vents, drain, gauges, bevel gears and crank; the
   water wheel, gearbox, belts and boiler-house blocks stay dry.
6. **W6. Waterlogged vents bubble and don't scald** (2.5).
7. **W7. Existing series pairs become banks** with no migration (3.4, 7).
8. **W8. Spike for a waterlogged-only template** before building 0.6, falling back to the chain (2.4).
9. **W9. Name and scope:** "0.6 Waterworks", only these changes. Anything else for it (lagging, a hot water
   bucket, shared chimneys from boilers Q12)?

## 14. Decisions

Reviewed with Marcin on 2026-11-30.

1. **W1. Chaining is a bank** of exchangers in line (section 3).
2. **W2. One conversion per bank, 200 mB/s** (3.2).
3. **W3. Wet radiators give three times their dry power** (4.1).
4. **W4. The iron dome is a new block** (section 5).
5. **W5. The waterlog list of 2.3, changed:** the **governor stays dry** (water would stop its flyballs) and the
   **gearbox waterlogs** (its gears are in a case).
6. **W6. Waterlogged vents don't scald, and upward ones make bubble columns** like soul sand (2.6).
7. **W7. No migration:** no backward compatibility is needed before 1.0 (section 7).
8. **W8. Spike for a waterlogged-only template first,** falling back to the chain (2.4).
9. **W9. Scope as written** for now; still planning.
