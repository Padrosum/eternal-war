"""Altıgen arazi karoları: göklerde yüzen ada parçaları. Sivri tepeli altıgen,
çevrel yarıçap 1 (oyunda karo merkezleri arası √3). Üst yüz z=0'da; altında
kayalık ya da bulutlu gövde aşağı sarkar, 2.5D kamerada yüzen adalar gibi
görünür.

Türler (oyundaki `Terrain` sırası): bulut, mermer, taht, bahçe, sütunlar,
kan gölü, gölge. Her türün iki çeşidi (a, b) var; oyun karo konumuna göre
seçer. Ayrıca gökyüzü küresi ve aşağıdaki bulut denizi (sky.glb).
"""

import math
import os
import random
import sys

import bmesh
import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

V = Vector
R = 0.97  # karolar arasında ince bir boşluk kalsın: ızgara okunur


def hex_pts(r, z=0.0):
    return [V((r * math.cos(math.radians(30 + 60 * k)), r * math.sin(math.radians(30 + 60 * k)), z)) for k in range(6)]


# ---------------------------------------------------------------- dokular

def tex_cloud(seed, size=64):
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 3, 4)
        return ps2.mix((0.78, 0.8, 0.88), (1.0, 0.96, 0.88), n)
    return ps2.image(f"cloud{seed}", size, paint)


def tex_marble_tiles(seed, size=128):
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 4, 4)
        c = tuple(x * (0.86 + 0.14 * n) for x in (0.93, 0.91, 0.86))
        w = abs(math.sin((u * 2 + v * 3 + n * 3) * math.pi))
        if w < 0.06:
            c = ps2.mix(c, (0.78, 0.6, 0.28), 0.75)
        gu, gv = (u * 4) % 1.0, (v * 4) % 1.0
        if gu < 0.035 or gv < 0.035:
            c = ps2.mix(c, (0.6, 0.55, 0.48), 0.6)
        return c
    return ps2.image(f"marbletiles{seed}", size, paint)


def tex_grass(seed, size=64):
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 6, 3)
        d = ps2.fbm(u, v, seed + 5, 16, 1)
        c = ps2.mix((0.22, 0.45, 0.14), (0.45, 0.62, 0.22), n)
        if d > 0.75:
            c = ps2.mix(c, (0.95, 0.9, 0.55), 0.6)  # küçük çiçekler
        return c
    return ps2.image(f"grass{seed}", size, paint)


def tex_rock(seed, tint=(0.52, 0.47, 0.42), size=64):
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 4, 4)
        s = ps2.fbm(u, v * 3, seed + 3, 6, 2)
        return tuple(t * (0.55 + 0.6 * n) * (0.85 + 0.15 * s) for t in tint)
    return ps2.image(f"rock{seed}", size, paint)


def tex_blood(seed, size=64):
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 4, 3)
        w = 0.5 + 0.5 * math.sin((u * 6 + n * 4) * math.tau)
        return ps2.mix((0.32, 0.02, 0.02), (0.62, 0.05, 0.04), n * 0.7 + w * 0.3)
    return ps2.image(f"blood{seed}", size, paint)


def tex_obsidian_cracks(seed, size=64):
    """Kara camda akkor çatlaklar; doku kendi ışır (emit="tex")."""
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 5, 4)
        c = abs(n - 0.5)
        if c < 0.025:
            return (1.0, 0.45, 0.08)
        if c < 0.045:
            return (0.55, 0.1, 0.02)
        return tuple(x * (0.6 + 0.4 * n) for x in (0.06, 0.05, 0.07))
    return ps2.image(f"obsidian{seed}", size, paint)


def tex_sky(size=(16, 128)):
    def paint(u, v):
        # v=0 aşağı (ufuk altı), v=1 tepe
        if v < 0.45:
            return ps2.mix((0.95, 0.72, 0.45), (1.0, 0.86, 0.62), v / 0.45)
        return ps2.mix((1.0, 0.86, 0.62), (0.32, 0.45, 0.72), (v - 0.45) / 0.55)
    return ps2.image("sky", size, paint)


# ---------------------------------------------------------------- gövde

def prism(name, r, z0, z1, material):
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    top = [bm.verts.new(p) for p in hex_pts(r, z1)]
    bot = [bm.verts.new(p) for p in hex_pts(r, z0)]
    bm.faces.new(top)
    bm.faces.new(list(reversed(bot)))
    for k in range(6):
        j = (k + 1) % 6
        bm.faces.new((bot[k], bot[j], top[j], top[k]))
    bm.to_mesh(me)
    bm.free()
    me.uv_layers.new(name="UVMap")
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    ps2.box_uv(ob, 1.2)
    return ob


def cap(name, r, z, material, scale=0.5):
    """Üst yüz: düz altıgen, dünya ölçeğinde planar UV."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    c = bm.verts.new(V((0, 0, z)))
    ring = [bm.verts.new(p) for p in hex_pts(r, z)]
    for k in range(6):
        bm.faces.new((c, ring[k], ring[(k + 1) % 6]))
    bm.to_mesh(me)
    bm.free()
    me.uv_layers.new(name="UVMap")
    for poly in me.polygons:
        for li in poly.loop_indices:
            co = me.vertices[me.loops[li].vertex_index].co
            me.uv_layers[0].data[li].uv = (co.x * scale + 0.5, co.y * scale + 0.5)
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    return ob


def underside(name, seed, material, depth=1.3):
    """Ada altı: kenardan aşağı daralan kayalık koni."""
    rng = random.Random(seed)
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    rings = []
    for i, (r, z) in enumerate([(R, -0.22), (0.8, -0.5), (0.5, -0.85), (0.22, -depth)]):
        ring = []
        for k in range(12):
            a = math.tau * k / 12 + 0.26
            rr = r * (1.0 if i == 0 else rng.uniform(0.82, 1.12))
            # ilk halka altıgen kenarına oturur
            if i == 0:
                hk = hex_pts(R)
                p0, p1 = hk[k // 2], hk[(k // 2 + 1) % 6]
                p = p0 if k % 2 == 0 else (p0 + p1) / 2
                ring.append(bm.verts.new(V((p.x, p.y, z))))
            else:
                ring.append(bm.verts.new(V((math.cos(a) * rr, math.sin(a) * rr, z + rng.uniform(-0.08, 0.08)))))
        rings.append(ring)
    for a, b in zip(rings, rings[1:]):
        for k in range(12):
            j = (k + 1) % 12
            bm.faces.new((a[k], b[k], b[j], a[j]))
    tip = bm.verts.new(V((rng.uniform(-0.1, 0.1), rng.uniform(-0.1, 0.1), -depth - 0.3)))
    for k in range(12):
        bm.faces.new((rings[-1][k], tip, rings[-1][(k + 1) % 12]))
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    ps2.box_uv(ob, 1.2)
    return ob


def puffs(name, seed, material, n=10, z=-0.15, spread=1.0, size=0.38):
    rng = random.Random(seed)
    out = []
    for k in range(n):
        a = math.tau * k / n + rng.uniform(-0.2, 0.2)
        r = R * spread * rng.uniform(0.8, 1.0)
        s = size * rng.uniform(0.7, 1.2)
        out.append(ps2.ball(f"{name}{k}", (math.cos(a) * r, math.sin(a) * r, z + rng.uniform(-0.25, 0.05)),
                            (s, s, s * 0.7), material, seg=7, rings=5))
    return out


# ---------------------------------------------------------------- süsler

def tree(seed, at, m_wood, m_leaf, m_fruit):
    rng = random.Random(seed)
    at = V(at)
    out = [ps2.tube("trunk", at, at + V((0.05, 0.02, 0.55)), 0.07, 0.045, m_wood, seg=6)]
    for k in range(5):
        c = at + V((rng.uniform(-0.18, 0.18), rng.uniform(-0.18, 0.18), 0.6 + rng.uniform(0, 0.25)))
        s = rng.uniform(0.2, 0.3)
        out.append(ps2.ball(f"leaf{k}", c, (s, s, s * 0.85), m_leaf, seg=7, rings=5))
    for k in range(5):
        c = at + V((rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 0.5 + rng.uniform(0, 0.3)))
        out.append(ps2.ball(f"fruit{k}", c, (0.045, 0.045, 0.045), m_fruit, seg=5, rings=4))
    return out


def throne(m_gold, m_marble, m_cloth):
    out = [
        ps2.box("dais", (0, 0, 0.06), (0.9, 0.7, 0.12), m_marble),
        ps2.box("dais2", (0, 0.05, 0.16), (0.7, 0.5, 0.1), m_marble),
        ps2.box("seat", (0, 0.05, 0.38), (0.5, 0.4, 0.12), m_gold),
        ps2.box("cushion", (0, 0.03, 0.46), (0.42, 0.34, 0.05), m_cloth),
        ps2.box("back", (0, 0.24, 0.85), (0.52, 0.08, 0.9), m_gold),
        ps2.box("backcloth", (0, 0.19, 0.8), (0.36, 0.02, 0.62), m_cloth),
    ]
    for sx in (-1, 1):
        out.append(ps2.box(f"arm{sx}", (sx * 0.27, 0.05, 0.58), (0.07, 0.4, 0.07), m_gold))
        out.append(ps2.spike(f"fin{sx}", (sx * 0.24, 0.24, 1.3), (sx * 0.3, 0.24, 1.55), 0.05, m_gold, seg=5))
    out.append(ps2.ball("sun", (0, 0.22, 1.4), (0.14, 0.04, 0.14), m_gold, seg=8, rings=5))
    return out


def pillar(name, at, h, m_stone, m_crystal):
    at = V(at)
    return [ps2.tube(f"{name}base", at, at + V((0, 0, 0.12)), 0.16, 0.13, m_stone, seg=8),
            ps2.tube(f"{name}shaft", at + V((0, 0, 0.12)), at + V((0, 0, h)), 0.09, 0.08, m_crystal, seg=6),
            ps2.spike(f"{name}tip", at + V((0, 0, h)), at + V((0, 0, h + 0.25)), 0.08, m_crystal, seg=6)]


# ---------------------------------------------------------------- karolar

def build_tile(kind, variant):
    lib.reset()
    seed = KINDS.index(kind) * 100 + variant * 31 + 7
    root = lib.empty(f"{kind}_{variant}")
    rock = ps2.tmat("rock", tex_rock(5 + variant))
    parts = []
    if kind == "cloud":
        cl = ps2.tmat("cloud", tex_cloud(11 + variant), emit=(0.25, 0.22, 0.18), strength=0.6)
        parts.append(prism("body", R, -0.25, 0.0, cl))
        parts.append(cap("top", R, 0.001, cl))
        parts += puffs("puff", seed, cl, n=11, z=-0.25, size=0.42)
        parts += puffs("puffl", seed + 7, cl, n=6, z=-0.6, spread=0.6, size=0.45)
    elif kind in ("marble", "throne", "pillars"):
        mt = ps2.tmat("marble", tex_marble_tiles(21 + variant))
        parts.append(prism("body", R, -0.22, 0.0, ps2.tmat("rimstone", tex_rock(9, (0.85, 0.82, 0.76)))))
        parts.append(cap("top", R, 0.002, mt, scale=0.45))
        parts.append(underside("under", seed, rock))
        gold = ps2.tmat("gold", ps2.tex_metal(31, (0.85, 0.66, 0.25), 32, 0.05), rough=0.4, metal=0.7)
        if kind == "throne":
            cloth = ps2.tmat("throne-cloth", ps2.tex_cloth(33, (0.6, 0.06, 0.06), (0.3, 0.02, 0.02), 32, 0.05))
            th = throne(gold, mt, cloth)
            for o in th:
                o.location += V((0, 0.35, 0))
            parts += th
        elif kind == "pillars":
            crystal = ps2.flat("crystal", (0.75, 0.9, 1.0), emit=(0.6, 0.85, 1.0), strength=1.6)
            rng = random.Random(seed)
            for k, a in enumerate((0.4, 2.5, 4.6)):
                a += rng.uniform(-0.3, 0.3)
                parts += pillar(f"p{k}", (math.cos(a) * 0.55, math.sin(a) * 0.55, 0), rng.uniform(0.7, 1.15), mt, crystal)
        else:
            # kırık sütun kaidesi, mermerde iz
            if variant == 1:
                # devrilmiş sütun: kısa kırık kaide ve yanında yatan gövde parçası
                parts.append(ps2.tube("stubbase", (0.45, -0.3, 0), (0.45, -0.3, 0.1), 0.17, 0.15, mt, seg=8))
                stub = ps2.tube("stub", (0.45, -0.3, 0.1), (0.45, -0.3, 0.32), 0.11, 0.1, mt, seg=7)
                ps2.jitter(stub, 0.02, seed)
                parts.append(stub)
                parts.append(ps2.tube("fallen", (0.05, -0.55, 0.1), (0.5, -0.65, 0.1), 0.1, 0.1, mt, seg=7))
    elif kind == "garden":
        gr = ps2.tmat("grass", tex_grass(41 + variant))
        parts.append(prism("body", R, -0.25, 0.0, ps2.tmat("soil", tex_rock(43, (0.4, 0.28, 0.18)))))
        parts.append(cap("top", R, 0.002, gr, scale=0.6))
        parts.append(underside("under", seed, rock))
        wood = ps2.tmat("wood", ps2.tex_wood(44, 32))
        leaf = ps2.tmat("leaf", tex_grass(45, 32))
        fruit = ps2.flat("fruit", (0.85, 0.08, 0.05))
        spots = [(-0.35, 0.3, 0), (0.4, 0.2, 0)] if variant == 0 else [(0.0, 0.4, 0), (-0.42, -0.25, 0), (0.45, -0.2, 0)]
        for k, at in enumerate(spots):
            parts += tree(seed + k, at, wood, leaf, fruit)
    elif kind == "blood":
        rim = ps2.tmat("rimdark", tex_rock(51, (0.45, 0.36, 0.34)))
        bl = ps2.tmat("blood", tex_blood(52 + variant), emit=(0.25, 0.0, 0.0), strength=1.0, rough=0.2)
        parts.append(prism("body", R, -0.22, 0.0, rim))
        parts.append(cap("rimtop", R, 0.002, rim))
        parts.append(cap("pool", R * 0.78, 0.01, bl, scale=0.7))
        parts.append(underside("under", seed, rock))
        # kanın aşağı damlayan sızıntısı
        rng = random.Random(seed)
        for k in range(3):
            a = rng.uniform(0, math.tau)
            p = V((math.cos(a) * R * 0.92, math.sin(a) * R * 0.92, -0.1))
            parts.append(ps2.spike(f"drip{k}", p, p + V((0, 0, -rng.uniform(0.4, 0.9))), 0.06, bl, seg=4))
    elif kind == "shadow":
        ob = ps2.tmat("obsidian", tex_obsidian_cracks(61 + variant), emit="tex", strength=1.2, rough=0.3)
        dark = ps2.tmat("darkrock", tex_rock(62, (0.16, 0.13, 0.15)))
        parts.append(prism("body", R, -0.25, 0.0, dark))
        parts.append(cap("top", R, 0.002, ob, scale=0.5))
        parts.append(underside("under", seed, dark, depth=1.6))
        rng = random.Random(seed)
        for k in range(2 + variant):
            a = rng.uniform(0, math.tau)
            at = V((math.cos(a) * 0.5, math.sin(a) * 0.5, 0))
            parts.append(ps2.spike(f"shard{k}", at, at + V((rng.uniform(-0.1, 0.1), rng.uniform(-0.1, 0.1), rng.uniform(0.35, 0.7))),
                                   0.1, dark, seg=4))
    for p in parts:
        p.parent = root
    print(kind, variant, "üçgen:", ps2.tri_count(root))
    lib.export_glb(os.path.join(lib.MODELS, "tiles", f"{kind}_{variant}.glb"), root)


def build_sky():
    lib.reset()
    root = lib.empty("sky")
    sky = ps2.tmat("sky", tex_sky(), emit="tex", strength=1.0, double=True)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=16, ring_count=10, radius=120.0, location=(0, 0, 0))
    s = bpy.context.active_object
    s.name = "dome"
    s.data.materials.append(sky)
    me = s.data
    uv = me.uv_layers.active
    for poly in me.polygons:
        for li in poly.loop_indices:
            co = me.vertices[me.loops[li].vertex_index].co
            uv.data[li].uv = (0.5, 0.5 + 0.5 * co.z / 120.0)
    s.parent = root
    cl = ps2.tmat("cloudsea", tex_cloud(71, 128), emit="tex", strength=0.9)
    bpy.ops.mesh.primitive_circle_add(vertices=24, radius=110.0, fill_type="TRIFAN", location=(0, 0, -7.0))
    sea = bpy.context.active_object
    sea.name = "sea"
    sea.data.materials.append(cl)
    sea.data.uv_layers.new(name="UVMap")
    for poly in sea.data.polygons:
        for li in poly.loop_indices:
            co = sea.data.vertices[sea.data.loops[li].vertex_index].co
            sea.data.uv_layers[0].data[li].uv = (co.x / 14.0, co.y / 14.0)
    sea.parent = root
    # bulut denizinden yükselen kümeler
    rng = random.Random(3)
    cl2 = ps2.tmat("cloudpuff", tex_cloud(72, 32), emit="tex", strength=0.8)
    for k in range(40):
        a = rng.uniform(0, math.tau)
        r = rng.uniform(16, 70)
        s = rng.uniform(2.5, 6.0)
        ps2.ball(f"cl{k}", (math.cos(a) * r, math.sin(a) * r, -7.0), (s * 1.6, s * 1.6, s * 0.7), cl2, root, seg=8, rings=5)
    lib.export_glb(os.path.join(lib.MODELS, "sky.glb"), root)


KINDS = ["cloud", "marble", "throne", "garden", "pillars", "blood", "shadow"]


def main():
    only = os.environ.get("EW_ONLY")
    for kind in KINDS:
        if only and only != kind:
            continue
        for v in (0, 1):
            build_tile(kind, v)
    if not only or only == "sky":
        build_sky()


if __name__ == "__main__":
    main()
