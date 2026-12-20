#!/usr/bin/env bash
# Blender 5 başsız çalışır; elle .blend tutulmaz. Çıktı assets/ ve src/dice_faces.rs.
set -euo pipefail
cd "$(dirname "$0")"
blender -b --python-exit-code 1 -P blender/angels.py
blender -b --python-exit-code 1 -P blender/demons.py
blender -b --python-exit-code 1 -P blender/lords.py   # cehennem efendileri
blender -b --python-exit-code 1 -P blender/tiles.py
blender -b --python-exit-code 1 -P blender/age.py
blender -b --python-exit-code 1 -P blender/dice.py
blender -b --python-exit-code 1 -P blender/ui.py   # portreler (modellerden sonra)
python3 tools/ui.py
python3 tools/sfx.py
# isteğe bağlı önizlemeler renders/ altına
if [ "${EW_PREVIEW:-0}" = 1 ]; then
  EW_SET=angels blender -b -P blender/preview.py
  blender -b -P blender/preview_board.py
fi
python3 tools/brand.py
echo "assets ready"
