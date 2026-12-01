# Brass and Rivets: FRAS's look

FRAS's blocks are drawn in one style, Brass and Rivets: polished brass and copper, blackened riveted iron,
varnished mahogany, leather belting and a cream dial face, all 16×16 textures. This folder holds the art
sources the mod builds from.

- `brass/models/`: the hand-made block models (`block/…`) and the turning parts drawn in code
  (`part/…`), as Minecraft model JSON. `tools/gen_content.py` lays them over the models it generates
  (`art_models`), and generates their rust stages.
- `brass/bbmodel/`: the same models as Blockbench projects, for editing.
- `brass/textures/`: the textures, copied to `assets/fras/textures/block/brass/` by the generator.
- `brass/spec.json`: the cube data Blockbench builds the models from (written by `tools/gen.py`).
- `tools/gen.py`, `tools/brass_more.py`, `tools/brass_rest.py`, `tools/tex.py`: the cube data and the
  pure-Python texture generator (no PIL); `tools/bb_build.js`: the Blockbench script that builds a model
  per spec entry, saves its `.bbmodel` and writes the compiled model.

## Rebuilding

```sh
python3 -I art/styles/tools/gen.py [<vanilla textures/block dir>] # textures, spec.json, derived models
# in Blockbench, run tools/bb_build.js with execute_script, params {specs: ["<abs>/art/styles/brass/spec.json"]}
# (add only: ["tachometer_wall", ...] to rebuild just those models)
python3 tools/gen_content.py                                        # the mod's models and blockstates
```

The vanilla textures directory is only needed for the few models that keep a vanilla sprite (redstone); without
the argument `gen.py` takes the newest game the Horizon launcher has prepared. The paths inside `spec.json` are
relative to its folder, so it works from any checkout.
How the look is applied (the `BRASS_LOOK` table, `IRONISH`, `game::skin`, `game::part_models`) is
described in `docs/development.md`.
