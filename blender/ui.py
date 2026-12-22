"""Arayüz için ham çekimler (şeffaf zemin): renders/ui/<ad>.png.
Infernal Till'in `blender/ui.py`'sinden: 24 birliğin kafa portresi.
PS2 dither'ı ve demir çerçeve `tools/ui.py` ile, çıktı assets/ui/.
"""

import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import sculpt  # noqa: E402

OUT = os.path.join(lib.ROOT, "renders", "ui")


def scene(size):
    lib.reset()
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x = sc.render.resolution_y = size
    sc.render.film_transparent = True
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.08, 0.04, 0.03, 1)
    sc.view_settings.view_transform = "Standard"
    return sc


def load(name):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, f"{name}.glb"))
    sculpt.show_vertex_colors()
    return [o for o in set(bpy.data.objects) - before]


def light(loc, energy, color, size=0.3):
    bpy.ops.object.light_add(type="POINT", location=loc)
    L = bpy.context.active_object
    L.data.energy = energy
    L.data.color = color
    L.data.shadow_soft_size = size


def bbox(objs):
    pts = [o.matrix_world @ Vector(c) for o in objs if o.type == "MESH" for c in o.bound_box]
    lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    return lo, hi


def shoot(name, objs, size=160, tilt=12.0, margin=1.3, warm=1.0):
    """Ortografik kamera nesneleri önden (−Y), hafif yukarıdan çerçeveler."""
    bpy.context.view_layer.update()
    lo, hi = bbox(objs)
    c = (lo + hi) / 2
    ext = max(hi.x - lo.x, (hi.z - lo.z) + (hi.y - lo.y) * math.sin(math.radians(tilt))) * margin
    t = math.radians(tilt)
    dist = 4.0
    loc = c + Vector((0, -math.cos(t) * dist, math.sin(t) * dist))
    bpy.ops.object.camera_add(location=loc, rotation=(math.pi / 2 - t, 0, 0))
    cam = bpy.context.active_object
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = ext
    bpy.context.scene.camera = cam
    r = ext
    light(c + Vector((-r * 1.2, -r * 2.0, r * 1.4)), 14 * r * r * 40 * warm, (1.0, 0.78, 0.55), r * 0.4)
    light(c + Vector((r * 1.4, r * 0.8, r * 0.6)), 9 * r * r * 40, (1.0, 0.3, 0.1), r * 0.4)
    light(c + Vector((0, -r * 2.0, -r * 0.6)), 3 * r * r * 40, (1.0, 0.5, 0.25), r * 0.4)
    sc = bpy.context.scene
    sc.render.resolution_x = sc.render.resolution_y = size
    sc.render.filepath = os.path.join(OUT, f"{name}.png")
    bpy.ops.render.render(write_still=True)


UNITS = ["uriel", "sentinel", "fallen", "angel_guard", "angel_archer", "seraph", "michael", "gabriel", "raphael", "azrael",
         "azazel", "semyaza", "red_demon", "imp", "hooded", "eye_beast", "lucifer",
         "mammon", "belphegor", "baal", "beelzebub", "asmodeus", "astaroth", "satan"]
LORDS = ("mammon", "belphegor", "baal", "beelzebub", "asmodeus", "astaroth", "satan")


CROP = {"eye_beast": 1.3, "imp": 0.6, "satan": 0.8, "baal": 0.74, "red_demon": 0.8}


def head_of(objs):
    heads = [o for o in objs if o.name.startswith(("HeadMesh", "JawMesh"))]
    return heads or objs


def main():
    os.makedirs(OUT, exist_ok=True)
    only = os.environ.get("EW_ONLY")
    for k in UNITS:
        if only and k not in only.split(","):
            continue
        scene(256)
        objs = load(k)
        heads = head_of(objs)
        bpy.context.view_layer.update()
        for o in objs:  # hafif yandan: burun, sorguç ve boynuz okunsun
            if o.parent is None:
                o.rotation_mode = "XYZ"
                o.rotation_euler.z = math.radians(-20)
        bpy.context.view_layer.update()
        lo, hi = bbox(heads)
        lo.z = max(lo.z, hi.z - CROP.get(k, 0.66))  # uzun saç kadrajı genişletmesin
        mid = (lo.x + hi.x) / 2
        half = min(hi.x - lo.x, (hi.z - lo.z) * 1.1) / 2
        lo.x, hi.x = mid - half, mid + half
        angel = k not in ("fallen", "red_demon", "imp", "hooded", "eye_beast", "lucifer") + LORDS
        lord = k in LORDS
        pad = (hi.z - lo.z) * (0.12 if angel else 0.22 if lord else 0.3)
        marks = []
        for p in ((lo.x, lo.y, lo.z - pad), (hi.x, hi.y, hi.z)):
            bpy.ops.mesh.primitive_cube_add(size=0.001, location=p)
            marks.append(bpy.context.active_object)
            marks[-1].hide_render = True
        shoot(f"portrait_{k}", marks, size=256, tilt=4.0, margin=1.0 if angel else 1.05 if lord else 1.15,
              warm=0.55 if angel else 0.9 if lord else 1.2)


if __name__ == "__main__":
    main()
