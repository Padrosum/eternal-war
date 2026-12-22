"""Fragmanın Blender çekimleri: oyunun kendi modelleriyle Yeni Yaratılış
sahneleri. Kullanım:

    blender -b -P blender/trailer.py -- <çekim>

Çekimler: janlon, meclis, michael, lucifer, suphe, efendiler, son.
Çıktı trailer/blender/<çekim>/f####.png (640×360; PS2 görünümü için
kurguda en yakın komşuyla büyütülür)."""

import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import sculpt  # noqa: E402

S3 = math.sqrt(3)
FPS = 30


def hexp(q, r):
    return (S3 * (q + r / 2), -1.5 * r)


def load(path, loc, scale=1.0, face=0.0):
    """GLB'yi yükler; kökünü yerleştirir. face: derece, 0 = -Y'ye (kameraya) bakar."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    sculpt.show_vertex_colors()
    roots = [o for o in set(bpy.data.objects) - before if o.parent is None]
    for o in roots:
        o.location = loc
        o.scale = (scale,) * 3
        o.rotation_mode = "XYZ"
        o.rotation_euler = (0, 0, math.radians(face))
    return roots


def tile(kind, q, r, v=0, z=0.0):
    x, y = hexp(q, r)
    return load(os.path.join(lib.MODELS, "tiles", f"{kind}_{v}.glb"), (x, y, z), 1.0, 0 if kind == "throne" else (q * 3 + r * 5) % 6 * 60)


def unit(name, q, r, face=0.0, scale=0.6, bob=0.0, phase=0.0, z=0.0):
    x, y = hexp(q, r)
    roots = load(os.path.join(lib.MODELS, f"{name}.glb"), (x, y, z), scale, face)
    if bob:
        sc = bpy.context.scene
        for o in roots:
            for f in range(sc.frame_start, sc.frame_end + 1, 6):
                o.location.z = z + bob * (0.5 + 0.5 * math.sin(f / FPS * 2.2 + phase))
                o.keyframe_insert("location", index=2, frame=f)
    return roots


def cluster(kinds, rings=2, skip=()):
    """Merkez etrafında halka halka karo; kinds(q, r) karo türünü verir."""
    for q in range(-rings - 2, rings + 3):
        for r in range(-rings, rings + 1):
            if abs(q + r / 2) > rings + 1.6 or (q, r) in skip:
                continue
            k = kinds(q, r)
            if k:
                tile(k, q, r, (q * 7 + r * 13) % 2)


def world(color, strength):
    w = bpy.data.worlds.get("w") or bpy.data.worlds.new("w")
    bpy.context.scene.world = w
    w.use_nodes = True
    bg = w.node_tree.nodes["Background"]
    bg.inputs[0].default_value = (*color, 1)
    bg.inputs[1].default_value = strength
    return bg


def sun(rot, color, energy, name="sun"):
    bpy.ops.object.light_add(type="SUN", location=(0, 0, 10))
    s = bpy.context.active_object
    s.name = name
    s.rotation_euler = tuple(math.radians(a) for a in rot)
    s.data.color = color
    s.data.energy = energy
    return s


def point(loc, color, energy, radius=1.0):
    bpy.ops.object.light_add(type="POINT", location=loc)
    p = bpy.context.active_object
    p.data.color = color
    p.data.energy = energy
    p.data.shadow_soft_size = radius
    return p


def camera(keys, lens=35):
    """keys: [(kare, konum, bakış)]; aralar yumuşak (Bezier)."""
    bpy.ops.object.camera_add()
    cam = bpy.context.active_object
    cam.data.lens = lens
    cam.data.clip_end = 400
    bpy.ops.object.empty_add(location=keys[0][2])
    aim = bpy.context.active_object
    c = cam.constraints.new("TRACK_TO")
    c.target = aim
    c.track_axis = "TRACK_NEGATIVE_Z"
    c.up_axis = "UP_Y"
    for f, loc, look in keys:
        cam.location = loc
        cam.keyframe_insert("location", frame=f)
        aim.location = look
        aim.keyframe_insert("location", frame=f)
    bpy.context.scene.camera = cam
    return cam


def sky():
    load(os.path.join(lib.MODELS, "sky.glb"), (0, 0, 0))


# ---------------------------------------------------------------- çekimler

def heaven_light():
    world((0.95, 0.82, 0.6), 0.75)
    sun((48, 0, 35), (1.0, 0.9, 0.72), 3.2)


def meclis_layout():
    """Göksel Taht önü: Michael (sol) ve Lucifer (sağ) yüz yüze, arkalarında
    melekler; ortada arada kalan Azazel ve Semyaza."""
    sky()
    cluster(lambda q, r: "throne" if (q, r) == (0, -1) else ("pillars" if abs(q) == 3 and r != 0 else "marble"))
    unit("michael", -1, 0, face=90, scale=0.68)
    unit("lucifer", 1, 0, face=-90, scale=0.68)
    for i, (n, q, r) in enumerate([("gabriel", -2, -1), ("raphael", -3, 0), ("azrael", -3, -1),
                                   ("seraph", -2, -2), ("angel_guard", -4, 0)]):
        unit(n, q, r, face=90, bob=0.08, phase=i)
    for i, (n, q, r) in enumerate([("angel_guard", 2, -1), ("angel_archer", 3, 0), ("seraph", 3, -1),
                                   ("angel_guard", 2, -2), ("angel_archer", 4, 0)]):
        unit(n, q, r, face=-90, bob=0.08, phase=i + 3)
    unit("azazel", 1, -2, face=-20, bob=0.05, phase=1.5)
    unit("semyaza", 0, -2, face=-10, bob=0.05, phase=2.5)


def shot_janlon():
    """Bulut denizinden göğe: Janlon'un ışığı."""
    sky()
    world((1.0, 0.9, 0.7), 1.1)
    sun((70, 0, 0), (1.0, 0.92, 0.75), 2.5)
    for i, (q, r) in enumerate([(0, 0), (1, 0), (-1, 1), (0, 1), (1, -1), (-1, 0), (0, -1)]):
        tile("cloud" if i % 2 else "marble", q, r, i % 2)
    # ufukta ışık küresi
    bpy.ops.mesh.primitive_uv_sphere_add(radius=9, location=(0, 90, 14))
    orb = bpy.context.active_object
    orb.data.materials.append(lib.mat("janlon", (1.0, 0.95, 0.8), emit=(1.0, 0.9, 0.65), strength=6.0))
    camera([(1, (0, -14, -2.5), (0, 0, -3.5)), (60, (0, -10, 2.0), (0, 0, 0.5)), (120, (0, -8, 3.0), (0, 40, 9))], lens=30)


def shot_meclis():
    meclis_layout()
    heaven_light()
    camera([(1, (0.6, -13, 4.2), (0, 0.5, 1.2)), (150, (0.0, -7.2, 2.1), (0, 0.5, 1.4))], lens=35)


def shot_michael():
    meclis_layout()
    heaven_light()
    point((-1.0, -2.5, 3.2), (1.0, 0.85, 0.55), 250)
    x, y = hexp(-1, 0)
    camera([(1, (x + 2.6, y - 4.4, 1.3), (x, y, 1.45)), (75, (x + 2.0, y - 3.5, 1.25), (x, y, 1.55))], lens=40)


def shot_lucifer():
    meclis_layout()
    heaven_light()
    point((2.0, -1.5, 2.6), (1.0, 0.25, 0.1), 400)
    x, y = hexp(1, 0)
    camera([(1, (x - 2.6, y - 4.6, 1.3), (x, y, 1.45)), (75, (x - 2.0, y - 3.7, 1.25), (x, y, 1.55))], lens=40)


def shot_suphe():
    """Azazel ve Semyaza: altın ışık kızıla döner."""
    sky()
    cluster(lambda q, r: "marble" if (q + r) % 3 else "cloud", rings=1)
    unit("azazel", 0, 0, face=-25, scale=0.7, bob=0.05)
    unit("semyaza", -1, 0, face=25, scale=0.7, bob=0.05, phase=2)
    bg = world((0.95, 0.82, 0.6), 0.7)
    s = sun((55, 0, 20), (1.0, 0.9, 0.72), 3.0)
    for f, col, wc, wstr in [(1, (1.0, 0.9, 0.72), (0.95, 0.82, 0.6), 0.7), (120, (1.0, 0.22, 0.12), (0.45, 0.08, 0.06), 0.5)]:
        s.data.color = col
        s.data.keyframe_insert("color", frame=f)
        bg.inputs[0].default_value = (*wc, 1)
        bg.inputs[0].keyframe_insert("default_value", frame=f)
        bg.inputs[1].default_value = wstr
        bg.inputs[1].keyframe_insert("default_value", frame=f)
    x = hexp(-0.5, 0)[0]
    camera([(1, (x - 3.0, -4.6, 1.6), (x, 0, 1.45)), (120, (x + 2.6, -4.4, 1.5), (x, 0, 1.45))], lens=38)


def shot_efendiler():
    """Lucifer ve yedi cehennem efendisi, kan gölleri ve gölge kıyısında."""
    world((0.32, 0.05, 0.03), 0.55)
    sun((62, 0, -30), (1.0, 0.35, 0.18), 3.2)
    point((0, -3, 4), (1.0, 0.4, 0.2), 500, 2.0)
    cluster(lambda q, r: "blood" if (q * 2 + r) % 3 == 0 else "shadow", rings=2)
    unit("lucifer", 0, 0, scale=0.72)
    lords = ["satan", "mammon", "belphegor", "baal", "beelzebub", "asmodeus", "astaroth"]
    spots = [(-3, 1), (-2, 0), (-1, -1), (0, -2), (1, -1), (2, 0), (3, 1)]
    for i, (n, (q, r)) in enumerate(zip(lords, spots)):
        x, y = hexp(q, r)
        unit(n, q, r, face=-math.degrees(math.atan2(x, -y)) * 0.35, scale=0.62, bob=0.04, phase=i)
    camera([(1, (-7.5, -8.0, 2.6), (-2.5, 0, 1.3)), (110, (4.0, -8.5, 2.4), (1.5, 0, 1.3)),
            (180, (0.0, -4.6, 1.6), (0, 0, 1.55))], lens=35)


def shot_son():
    """Kapanış: iki ordu, ortada taht; kamera geri ve yukarı çekilir."""
    sky()
    world((0.8, 0.6, 0.45), 0.6)
    sun((50, 0, 90), (1.0, 0.88, 0.7), 2.6, "gold")
    sun((50, 0, -90), (1.0, 0.25, 0.12), 2.2, "red")
    cluster(lambda q, r: "throne" if (q, r) == (0, 0) else ("blood" if q >= 2 and (q + r) % 2 else ("shadow" if q >= 2 else "marble")), rings=2)
    unit("michael", -2, 0, face=90, scale=0.68)
    unit("lucifer", 2, 0, face=-90, scale=0.68)
    for i, (n, q, r) in enumerate([("gabriel", -3, -1), ("raphael", -3, 1), ("azrael", -4, 0), ("seraph", -2, -1), ("angel_guard", -2, 1)]):
        unit(n, q, r, face=90, bob=0.08, phase=i)
    for i, (n, q, r) in enumerate([("satan", 3, -1), ("baal", 3, 1), ("asmodeus", 4, 0), ("red_demon", 2, -1), ("imp", 2, 1)]):
        unit(n, q, r, face=-90, scale=0.62 if n != "imp" else 0.7, bob=0.04, phase=i)
    camera([(1, (0, -6.5, 2.2), (0, 0, 1.3)), (150, (0, -12, 6.0), (0, 0, 0.9))], lens=32)


SHOTS = {
    "janlon": (shot_janlon, 120),
    "meclis": (shot_meclis, 150),
    "michael": (shot_michael, 75),
    "lucifer": (shot_lucifer, 75),
    "suphe": (shot_suphe, 120),
    "efendiler": (shot_efendiler, 180),
    "son": (shot_son, 150),
}


def main():
    name = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "meclis"
    build, frames = SHOTS[name]
    lib.reset()
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x, sc.render.resolution_y = 640, 360
    sc.render.fps = FPS
    sc.frame_start, sc.frame_end = 1, frames
    if os.environ.get("EW_STILL"):
        sc.frame_end = 1
    sc.eevee.taa_render_samples = 16
    build()
    out = os.path.join(lib.ROOT, "trailer", "blender", name)
    os.makedirs(out, exist_ok=True)
    sc.render.filepath = os.path.join(out, "f")
    sc.render.image_settings.file_format = "PNG"
    if os.environ.get("EW_STILL"):
        for f in [int(x) for x in os.environ["EW_STILL"].split(",")]:
            sc.frame_set(f)
            sc.render.filepath = os.path.join(out, f"still{f:04d}.png")
            bpy.ops.render.render(write_still=True)
    else:
        bpy.ops.render.render(animation=True)
    print("yazıldı", out)


main()
