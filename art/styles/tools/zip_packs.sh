#!/bin/sh
# Zip each style's pack into DEST (default: the fras-dev instance's resourcepacks).
DEST=${1:-$HOME/.local/share/horizon/instances/fras-dev/resourcepacks}
cd "$(dirname "$0")/.." || exit 1
for s in vanilla brass castiron rustic enamel; do
  rm -f "$DEST/fras-style-$s.zip"
  (cd "$s/pack" && python3 -I -m zipfile -c "$DEST/fras-style-$s.zip" assets pack.mcmeta)
done
ls -la "$DEST"
