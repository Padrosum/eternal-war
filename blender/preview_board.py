"""Karoları altıgen ızgaraya dizip oyun kamerası açısından çeker; üstlerine
birkaç birlik koyar: renders/board.png (yalnız göz kontrolü)."""

import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402

lib.reset()
sc = bpy.context.scene
sc.render.engine = "BLENDER_EEVEE"
sc.render.resolution_x, sc.render.resolution_y = 1600, 1000
kinds = ["cloud", "marble", "throne", "garden", "pillars", "blood", "shadow"]


def load(path, loc, scale=1.0, rot=0.0):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    for o in set(bpy.data.objects) - before:
        if o.parent is None:
            o.location = loc
            o.scale = (scale,) * 3
            o.rotation_euler = (0, 0, rot)


s3 = math.sqrt(3)
i = 0
for r in range(-2, 3):
    for q in range(-3, 4):
        x = s3 * (q + r / 2)
        y = -1.5 * r
        kind = kinds[(i * 3 + r) % len(kinds)] if (q, r) != (0, 0) else "throne"
        load(os.path.join(lib.MODELS, "tiles", f"{kind}_{i % 2}.glb"), (x, y, 0))
        i += 1
units = [("michael", (-s3, 0)), ("angel_guard", (-s3 * 2, 0)), ("seraph", (-s3 * 1.5, 1.5)),
         ("red_demon", (s3, 0)), ("imp", (s3 * 2, 0)), ("lucifer", (s3 * 1.5, 1.5)), ("hooded", (s3 * 1.5, -1.5))]
for name, (x, y) in units:
    load(os.path.join(lib.MODELS, f"{name}.glb"), (x, y, 0), 0.5)
w = bpy.data.worlds.new("w")
sc.world = w
w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.9, 0.75, 0.55, 1)
w.node_tree.nodes["Background"].inputs[1].default_value = 0.6
bpy.ops.object.light_add(type="SUN", location=(0, 0, 10))
L = bpy.context.active_object
L.data.energy = 3
L.rotation_euler = (math.radians(40), 0, math.radians(30))
bpy.ops.object.camera_add(location=(0, -9.5, 9.0), rotation=(math.radians(45), 0, 0))
cam = bpy.context.active_object
cam.data.lens = 30
sc.camera = cam
sc.render.filepath = os.path.join(lib.ROOT, "renders", "board.png")
bpy.ops.render.render(write_still=True)
print("yazıldı", sc.render.filepath)
