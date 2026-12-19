"""Birlikleri yan yana dizip önden çeker (yalnız göz kontrolü).
EW_SET=angels|demons; çıktı renders/<set>.png."""

import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402

SETS = {
    "angels": ["angel_guard", "angel_archer", "seraph", "michael", "gabriel", "raphael", "azrael", "azazel", "semyaza", "lucifer"],
    "demons": ["red_demon", "imp", "hooded", "eye_beast", "lucifer"],
}
key = os.environ.get("EW_SET", "angels")
names = SETS[key]
lib.reset()
sc = bpy.context.scene
sc.render.engine = "BLENDER_EEVEE"
sc.render.resolution_x, sc.render.resolution_y = 260 * len(names), 640
w = bpy.data.worlds.new("w")
sc.world = w
w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.25, 0.3, 0.4, 1)
n = len(names)
for i, name in enumerate(names):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, f"{name}.glb"))
    for o in set(bpy.data.objects) - before:
        if o.parent is None:
            o.location.x += (i - (n - 1) / 2) * 2.4
bpy.ops.object.light_add(type="SUN", location=(0, -4, 6))
L = bpy.context.active_object
L.data.energy = 4
L.rotation_euler = (math.radians(50), 0, math.radians(-20))
dist = 2.4 * n * 0.95
bpy.ops.object.camera_add(location=(0, -dist, 2.2), rotation=(math.radians(86), 0, 0))
cam = bpy.context.active_object
cam.data.lens = 40
sc.camera = cam
os.makedirs(os.path.join(lib.ROOT, "renders"), exist_ok=True)
sc.render.filepath = os.path.join(lib.ROOT, "renders", f"{key}.png")
bpy.ops.render.render(write_still=True)
print("yazıldı", sc.render.filepath)
