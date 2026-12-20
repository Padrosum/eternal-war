"""Göksel Ordu ve başmelekler, PS2 bütçesi (Infernal Till'in şeytanlarıyla aynı
araçlar). Ayakları orijinde, yüzleri -Y'ye dönük, boyları ≈2 m.

Her modelde "Body" örgüsü, "Head" eklemi, WingL/WingR kanat eklemleri ve
ArmL/ArmR kol eklemleri vardır; oyun kanatları çırpar, başı sallar.

Birlikler: muhafız (mızrak + kalkan), okçu (ışık yayı), seraf (altı kanat,
alevli kılıç). Komutanlar: Michael, Cebrail, Raphael, Azrail; şüpheliler
Azazel ve Semyaza; isyanın başı Lucifer.
"""

import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402
from rigkit import eye, rig  # noqa: E402

V = Vector


# ---------------------------------------------------------------- dokular

def tex_feather(seed, base, tip, size=64):
    """Tüy sıraları: kökte açık, uca doğru koyulaşan çizgili tüyler."""

    def paint(u, v):
        n = ps2.fbm(u, v, seed, 8, 2)
        stripe = 0.5 + 0.5 * math.sin(u * math.tau * 10 + n * 3)
        c = ps2.mix(base, tip, ps2.clamp01(v * 1.3 - 0.15))
        return tuple(x * (0.78 + 0.22 * stripe) for x in c)

    return ps2.image(f"feather{seed}", size, paint)


def tex_marble(seed, base=(0.92, 0.9, 0.86), vein=(0.75, 0.62, 0.32), size=64):
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 4, 4)
        w = abs(math.sin((u * 3 + v * 2 + n * 4) * math.pi))
        c = tuple(b * (0.88 + 0.12 * n) for b in base)
        if w < 0.08:
            c = ps2.mix(c, vein, 0.7)
        return c

    return ps2.image(f"marble{seed}", size, paint)


# ---------------------------------------------------------------- parçalar

def _fan(name, pts, material):
    """Ardışık noktalardan üçgen yelpaze (ilk nokta merkez): kanat yüzeyi."""
    import bmesh
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    vs = [bm.verts.new(V(p)) for p in pts]
    for i in range(1, len(vs) - 1):
        bm.faces.new((vs[0], vs[i], vs[i + 1]))
    bm.to_mesh(me)
    bm.free()
    me.uv_layers.new(name="UVMap")
    xs = [p[0] for p in pts]
    zs = [p[2] for p in pts]
    x0, x1, z0, z1 = min(xs), max(xs), min(zs), max(zs)
    for poly in me.polygons:
        for li in poly.loop_indices:
            co = me.vertices[me.loops[li].vertex_index].co
            me.uv_layers[0].data[li].uv = ((co.x - x0) / max(x1 - x0, 1e-3), 1.0 - (co.z - z0) / max(z1 - z0, 1e-3))
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    return ob


# Kanat dış hattı (yan uzaklık, yükseklik): omuzdan yukarı kavis, uç, arka kenar.
WING_OUTLINE = [(0.10, 1.55), (0.30, 1.85), (0.55, 2.12), (0.85, 2.3), (1.15, 2.32), (1.38, 2.2),
                (1.42, 1.95), (1.3, 1.6), (1.12, 1.25), (0.9, 0.95), (0.62, 0.82), (0.38, 0.95), (0.18, 1.25)]


def wing(name, side, root_pt, span, droop, feather, rows=3, scale=1.0):
    """Tüylü kanat: dolu tüy yüzeyi ve arka kenarda üst üste binen birincil
    tüyler. Kanat geriye süpürülür (dışa gittikçe +Y). Adları "wing" ile
    başlar: rig() WingL/WingR'e bağlar."""
    out = []
    rx, ry, rz = root_pt
    k = span * scale

    def at(x, z, lift=0.0):
        zz = rz + (z - 1.55) * k - droop * (x / 1.4)
        return (side * (abs(rx) + x * k), ry + 0.08 + x * 0.32 * k + lift, zz)

    pts = [at(0.35, 1.45)] + [at(x, z) for x, z in WING_OUTLINE]
    out.append(_fan(f"wings{side}", pts, feather))
    # örtü tüyleri: üst kenarda kalın kemik hattı
    top = [at(x, z, -0.01) for x, z in WING_OUTLINE[:6]]
    for i in range(len(top) - 1):
        out.append(ps2.tube(f"wingb{side}{i}", top[i], top[i + 1], 0.05 * k, 0.04 * k, feather, seg=5))
    # birincil tüyler: arka kenardan aşağı-dışa sarkan yassı kanatçıklar
    edge = WING_OUTLINE[5:]
    n = 9
    for j in range(n):
        t = j / (n - 1)
        f = t * (len(edge) - 1)
        i0 = min(int(f), len(edge) - 2)
        u = f - i0
        x = edge[i0][0] + (edge[i0 + 1][0] - edge[i0][0]) * u
        z = edge[i0][1] + (edge[i0 + 1][1] - edge[i0][1]) * u
        base = V(at(x, z + 0.12, 0.005 * j))
        out_dir = V((side * (0.55 - t * 0.5), 0.12, -1.0)).normalized()
        L = (0.42 - t * 0.18) * k
        end = base + out_dir * L
        fe = ps2.tube(f"wingf{side}{j}", base, end, 0.075 * k, 0.03 * k, feather, seg=4)
        fe.scale = (fe.scale[0], 0.3, fe.scale[2])
        out.append(fe)
    return out


def halo(name, loc, r, material, gap=False):
    bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=r * 0.12, major_segments=14, minor_segments=4,
                                     location=loc, rotation=(0.35, 0, 0))
    ob = bpy.context.active_object
    ob.name = name
    ob.data.materials.append(material)
    if gap:  # kırık hale: bir dilimi sil
        import bmesh
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        doomed = [v for v in bm.verts if v.co.x > r * 0.35 and v.co.y < 0]
        bmesh.ops.delete(bm, geom=doomed, context="VERTS")
        bm.to_mesh(ob.data)
        bm.free()
    return ob


def figure(o):
    """Ortak melek gövdesi. o: sözlük (renkler, silah, kanat sayısı...).
    Döndürür: body parçaları, head parçaları, boyun noktası."""
    robe = ps2.tmat(f"{o['key']}-robe", ps2.tex_cloth(o["seed"], o["robe"], o["robe_dark"], 64, 0.05), double=True)
    trim = ps2.tmat(f"{o['key']}-trim", ps2.tex_metal(o["seed"] + 1, o["metal"], 32, 0.05), rough=0.4, metal=0.7)
    armor = ps2.tmat(f"{o['key']}-armor", ps2.tex_metal(o["seed"] + 2, o["armor"], 32, 0.08), rough=0.35, metal=0.75)
    skin = ps2.tmat(f"{o['key']}-skin", ps2.tex_skin(o["seed"] + 3, o["skin"], tuple(c * 0.7 for c in o["skin"]), 32))
    hair = ps2.tmat(f"{o['key']}-hair", ps2.tex_hair(o["seed"] + 4, 32, o["hair"]))
    # tüyler hafifçe ışır: üstten bakan kamerada dik kanat gölgede kalıp kirli görünmesin
    feather = ps2.tmat(f"{o['key']}-feather", tex_feather(o["seed"] + 5, o["wing"], o["wing_tip"]), double=True,
                       emit=tuple(c * 0.45 for c in o["wing"]), strength=1.0)
    eyem = ps2.flat(f"{o['key']}-eye", o["eye"], emit=o["eye"], strength=4.0)
    glow = ps2.flat(f"{o['key']}-halo", o["halo"], emit=o["halo"], strength=5.0)
    cloak = None
    if o.get("cloak"):
        cloak = ps2.tmat(f"{o['key']}-cloak", ps2.tex_cloth(o["seed"] + 6, o["cloak"], tuple(c * 0.45 for c in o["cloak"]), 64, 0.1), double=True)

    body = []
    # etek: belden yere genişleyen cüppe, altın kenar
    r = ps2.tube("robe", (0, 0.03, 1.08), (0, 0.06, 0.04), 0.22, 0.4, robe, seg=10)
    ps2.jitter(r, 0.015, o["seed"])
    body.append(r)
    body.append(ps2.tube("hem", (0, 0.06, 0.1), (0, 0.06, 0.02), 0.405, 0.415, trim, seg=10))
    for sx in (-1, 1):
        body.append(ps2.box(f"sandal{sx}", (sx * 0.12, -0.2, 0.03), (0.1, 0.2, 0.05), trim))
    # gövde, göğüs zırhı, kemer
    body.append(ps2.tube("waist", (0, 0.03, 1.0), (0, 0.02, 1.3), 0.21, 0.25, robe, seg=9))
    body.append(ps2.ball("chest", (0, 0.0, 1.45), (0.29, 0.2, 0.24), armor, seg=10, rings=7))
    body.append(ps2.box("plate", (0, -0.17, 1.42), (0.3, 0.06, 0.28), armor, rot=(0.12, 0, 0)))
    body.append(ps2.tube("belt", (0, 0.02, 1.06), (0, 0.02, 1.13), 0.235, 0.235, trim, seg=10))
    body.append(ps2.ball("gem", (0, -0.22, 1.1), (0.035, 0.02, 0.035), glow, seg=6, rings=4))
    if o.get("tabard"):
        body.append(ps2.box("tabard", (0, -0.25, 0.7), (0.2, 0.02, 0.62), cloak or robe, rot=(-0.05, 0, 0)))
    if cloak:
        c = ps2.tube("cloak", (0, 0.16, 1.62), (0, 0.32, 0.08), 0.3, 0.5, cloak, seg=8)
        # yalnız arka yarı: ön yüzleri sil
        import bmesh
        bm = bmesh.new()
        bm.from_mesh(c.data)
        mw = c.matrix_world
        doomed = [v for v in bm.verts if (mw @ v.co).y < 0.12]
        bmesh.ops.delete(bm, geom=doomed, context="VERTS")
        bm.to_mesh(c.data)
        bm.free()
        body.append(c)
    # omuzluklar ve kollar
    for sx in (-1, 1):
        sh = V((sx * 0.33, 0.0, 1.58))
        body.append(ps2.ball(f"paul{sx}", sh + V((sx * 0.03, 0, 0.04)), (0.15, 0.15, 0.11), armor, seg=8, rings=5))
        hand = V(o["hand_r"] if sx > 0 else o["hand_l"])
        elbow = sh + (hand - sh) * 0.5 + V((sx * 0.12, 0.08, -0.06))
        body += ps2.limb(f"arm{sx}", [sh + V((sx * 0.02, 0, -0.05)), elbow, hand], [0.075, 0.065, 0.055], robe, seg=6)
        body.append(ps2.tube(f"armbr{sx}", elbow + (hand - elbow) * 0.35, elbow + (hand - elbow) * 0.9, 0.07, 0.062, trim, seg=6))
        body.append(ps2.ball(f"fist{sx}", hand, (0.055, 0.06, 0.06), skin, seg=6, rings=4))
    # kanatlar: çift ya da seraf için üç çift
    pairs = o.get("wings", 1)
    for p in range(pairs):
        z = 1.6 - p * 0.42
        span = (1.0 if pairs == 1 else (0.6, 0.85, 0.55)[p]) * o.get("span", 1.0)
        droop = (0.0 if pairs == 1 else (-0.15, 0.1, 0.55)[p])
        for sx in (-1, 1):
            body += wing("wing", sx, (sx * 0.12, 0.2 + p * 0.03, z), span, droop, feather)
    neck = V((0, -0.02, 1.68))
    head = [
        ps2.tube("neck", (0, 0.0, 1.62), (0, -0.03, 1.78), 0.075, 0.07, skin),
        ps2.ball("skull", (0, -0.04, 1.88), (0.12, 0.13, 0.14), skin, seg=9, rings=7),
        ps2.ball("jaw", (0, -0.09, 1.8), (0.085, 0.08, 0.06), skin, seg=8, rings=5),
        ps2.ball("nose", (0, -0.165, 1.86), (0.018, 0.025, 0.03), skin, seg=5, rings=4),
        eye("eyeL", (-0.045, -0.15, 1.9), 0.016, eyem), eye("eyeR", (0.045, -0.15, 1.9), 0.016, eyem),
    ]
    if o.get("hood"):
        head.append(ps2.ball("hood", (0, 0.0, 1.9), (0.17, 0.18, 0.19), cloak or robe, seg=9, rings=7))
    elif o.get("helm"):
        head.append(ps2.ball("helm", (0, -0.02, 1.93), (0.135, 0.145, 0.12), armor, seg=9, rings=6))
        head.append(ps2.box("crest", (0, 0.0, 2.06), (0.03, 0.22, 0.08), trim))
        for sx in (-1, 1):
            head.append(ps2.spike(f"hwing{sx}", (sx * 0.12, 0.0, 1.95), (sx * 0.26, 0.08, 2.1), 0.035, trim, seg=4))
    else:
        head.append(ps2.ball("hair", (0, 0.02, 1.93), (0.135, 0.14, 0.12), hair, seg=9, rings=6))
        head.append(ps2.box("hairback", (0, 0.1, 1.78), (0.2, 0.08, 0.22), hair))
    if o.get("horns"):
        for sx in (-1, 1):
            head.append(ps2.spike(f"horn{sx}", (sx * 0.08, -0.04, 1.99), (sx * 0.16, 0.06, 2.14), 0.03, trim, seg=5))
    head.append(halo("halo", (0, 0.06, 2.12), 0.16, glow, gap=o.get("broken_halo", False)))
    return body, head, neck, dict(robe=robe, trim=trim, armor=armor, skin=skin, glow=glow, cloak=cloak)


# ---------------------------------------------------------------- silahlar
# Adları "staff…" ile başlar: rigkit ARM_PART onları ArmR eklemine bağlar.

def spear(hand, m):
    a = V(hand) + V((0, 0.05, -0.75))
    b = V(hand) + V((0, -0.15, 0.95))
    return [ps2.tube("staffpole", a, b, 0.022, 0.022, m["trim"], seg=5),
            ps2.spike("staffhead", b, b + (b - a).normalized() * 0.26, 0.05, m["glow"], seg=4)]


def shield(hand, m):
    c = V(hand) + V((-0.05, -0.1, 0))
    bpy.ops.mesh.primitive_cylinder_add(vertices=8, radius=0.3, depth=0.04, location=c, rotation=(math.pi / 2 - 0.15, 0, 0))
    s = bpy.context.active_object
    s.name = "armshield"
    s.data.materials.append(m["armor"])
    boss = ps2.ball("armboss", c + V((0, -0.035, 0)), (0.08, 0.03, 0.08), m["glow"], seg=6, rings=4)
    return [s, boss]


def sword(hand, m, flame=False):
    h = V(hand)
    blade_m = m["glow"] if flame else m["armor"]
    return [ps2.box("staffguard", h + V((0, -0.02, 0.07)), (0.2, 0.04, 0.03), m["trim"]),
            ps2.box("staffblade", h + V((0, -0.06, 0.5)), (0.05, 0.015, 0.8), blade_m, rot=(-0.12, 0, 0)),
            ps2.ball("staffpommel", h + V((0, 0.02, -0.1)), (0.03, 0.03, 0.03), m["trim"], seg=5, rings=4)]


def bow(hand, m):
    h = V(hand)
    out = []
    pts = [h + V((0, -0.05 + 0.08 * math.sin(t * math.pi), -0.6 + 1.2 * t)) for t in (0, 0.25, 0.5, 0.75, 1.0)]
    for k in range(4):
        out.append(ps2.tube(f"staffbow{k}", pts[k], pts[k + 1], 0.02, 0.02, m["trim"], seg=4))
    out.append(ps2.tube("staffstring", pts[0] + V((0, 0.06, 0)), pts[-1] + V((0, 0.06, 0)), 0.004, 0.004, m["glow"], seg=3))
    return out


def staff(hand, m, gem_color):
    h = V(hand)
    gem = ps2.flat(f"gem{gem_color}", gem_color, emit=gem_color, strength=5.0)
    return [ps2.tube("staffrod", h + V((0, 0, -0.95)), h + V((0, 0, 0.6)), 0.025, 0.02, m["trim"], seg=5),
            ps2.ball("staffgem", h + V((0, 0, 0.7)), (0.07, 0.07, 0.09), gem, seg=6, rings=4)]


def scythe(hand, m):
    h = V(hand)
    top = h + V((0, 0, 0.95))
    return [ps2.tube("staffshaft", h + V((0, 0.05, -0.9)), top, 0.024, 0.02, m["trim"], seg=5),
            ps2.box("staffscythe", top + V((0.26, -0.03, -0.1)), (0.5, 0.02, 0.08), m["glow"], rot=(0, 0.4, 0))]


def horn_trumpet(hand, m):
    h = V(hand)
    return [ps2.tube("stafftrumpet", h + V((0, 0.05, -0.05)), h + V((0, -0.35, 0.35)), 0.02, 0.09, m["trim"], seg=8)]


def orb(hand, m):
    return [ps2.ball("stafforb", V(hand) + V((0, -0.05, 0.12)), (0.09, 0.09, 0.09), m["glow"], seg=8, rings=6)]


# ---------------------------------------------------------------- birlikler

WHITE = (0.93, 0.92, 0.88)
GOLD = (0.85, 0.66, 0.25)
SKIN = (0.92, 0.78, 0.66)
BLUE_EYE = (0.6, 0.85, 1.0)
HALO = (1.0, 0.85, 0.45)

BASE = dict(robe=WHITE, robe_dark=(0.7, 0.68, 0.62), metal=GOLD, armor=(0.8, 0.78, 0.72), skin=SKIN,
            hair=(1.0, 0.85, 0.5), wing=(0.98, 0.97, 0.93), wing_tip=(0.72, 0.7, 0.66), eye=BLUE_EYE, halo=HALO,
            hand_r=(0.36, -0.22, 1.12), hand_l=(-0.36, -0.22, 1.12))

UNITS = {
    "uriel": dict(seed=201, wings=2, span=1.05, hair=(0.94,0.48,0.09), armor=(0.90,0.45,0.08),
                  robe=(1,0.90,0.65), cloak=(0.80,0.18,0.03), wing_tip=(1,0.32,0.04),
                  halo=(1,0.22,0.02), hand_r=(0.42,-0.34,1.25),
                  weapons=lambda m,o: sword(o["hand_r"],m,flame=True)),
    "sentinel": dict(seed=211, helm=True, tabard=True, span=0.78, robe=(0.10,0.19,0.36),
                     armor=(0.68,0.82,0.95), cloak=(0.11,0.20,0.51), halo=(0.44,0.75,1),
                     weapons=lambda m,o: sword(o["hand_r"],m)+shield(o["hand_l"],m)),
    "fallen": dict(seed=221, hood=True, broken_halo=True, wing=(0.24,0.19,0.27), wing_tip=(0.44,0.05,0.11),
                   eye=(1,0.2,0.07), halo=(0.90,0.13,0.04), armor=(0.39,0.24,0.27),
                   robe=(0.15,0.08,0.12), cloak=(0.33,0.03,0.12),
                   weapons=lambda m,o: spear(o["hand_r"],m)),
    "angel_guard": dict(seed=101, helm=True, tabard=True, cloak=(0.75, 0.62, 0.25),
                        weapons=lambda m, o: spear(o["hand_r"], m) + shield(o["hand_l"], m)),
    "angel_archer": dict(seed=111, robe=(0.85, 0.88, 0.92), hair=(0.85, 0.7, 0.45), hand_l=(-0.32, -0.3, 1.25),
                         weapons=lambda m, o: bow(o["hand_l"], m)),
    "seraph": dict(seed=121, wings=3, span=0.85, robe=(1.0, 0.88, 0.7), wing=(1.0, 0.85, 0.55), wing_tip=(0.95, 0.4, 0.12),
                   halo=(1.0, 0.55, 0.15), eye=(1.0, 0.7, 0.3), hand_r=(0.38, -0.3, 1.2),
                   weapons=lambda m, o: sword(o["hand_r"], m, flame=True)),
    "michael": dict(seed=131, helm=True, cloak=(0.72, 0.08, 0.06), armor=(0.86, 0.72, 0.38), span=1.15,
                    hand_r=(0.38, -0.3, 1.25),
                    weapons=lambda m, o: sword(o["hand_r"], m) + shield(o["hand_l"], m)),
    "gabriel": dict(seed=141, robe=(0.78, 0.86, 1.0), cloak=(0.25, 0.4, 0.8), hair=(0.95, 0.9, 0.75), span=1.1,
                    hand_r=(0.3, -0.28, 1.3), weapons=lambda m, o: horn_trumpet(o["hand_r"], m)),
    "raphael": dict(seed=151, robe=(0.85, 0.95, 0.82), cloak=(0.2, 0.55, 0.3), hair=(0.6, 0.4, 0.2), span=1.05,
                    weapons=lambda m, o: staff(o["hand_r"], m, (0.3, 1.0, 0.5))),
    "azrael": dict(seed=161, robe=(0.12, 0.12, 0.14), robe_dark=(0.04, 0.04, 0.05), hood=True, cloak=(0.08, 0.08, 0.1),
                   skin=(0.8, 0.8, 0.82), wing=(0.25, 0.25, 0.28), wing_tip=(0.06, 0.06, 0.07), eye=(0.8, 0.95, 1.0),
                   halo=(0.75, 0.9, 1.0), armor=(0.3, 0.3, 0.33), span=1.1,
                   weapons=lambda m, o: scythe(o["hand_r"], m)),
    "azazel": dict(seed=171, robe=(0.45, 0.42, 0.5), robe_dark=(0.2, 0.15, 0.25), cloak=(0.3, 0.12, 0.4),
                   hair=(0.2, 0.15, 0.12), wing=(0.7, 0.68, 0.72), wing_tip=(0.3, 0.25, 0.35), halo=(0.85, 0.55, 1.0),
                   weapons=lambda m, o: staff(o["hand_r"], m, (0.7, 0.3, 1.0))),
    "semyaza": dict(seed=181, helm=True, armor=(0.62, 0.45, 0.28), metal=(0.7, 0.5, 0.25), robe=(0.82, 0.76, 0.66),
                    cloak=(0.5, 0.35, 0.18), hand_l=(-0.32, -0.3, 1.25),
                    weapons=lambda m, o: bow(o["hand_l"], m)),
    "lucifer": dict(seed=191, robe=(0.1, 0.08, 0.1), robe_dark=(0.3, 0.05, 0.05), armor=(0.15, 0.13, 0.15),
                    metal=(0.85, 0.6, 0.2), cloak=(0.45, 0.03, 0.05), skin=(0.95, 0.88, 0.85), hair=(0.95, 0.93, 0.9),
                    wing=(0.12, 0.1, 0.12), wing_tip=(0.5, 0.05, 0.05), eye=(1.0, 0.25, 0.15), halo=(1.0, 0.3, 0.12),
                    broken_halo=True, horns=True, span=1.25, hand_l=(-0.3, -0.3, 1.3),
                    weapons=lambda m, o: sword(o["hand_r"], m, flame=True) + orb(o["hand_l"], m)),
}


def build(key):
    o = dict(BASE)
    o.update(UNITS[key])
    o["key"] = key
    lib.reset()
    root = lib.empty(key)
    body, head, neck, m = figure(o)
    body += o["weapons"](m, o)
    rig(root, body, head, neck)
    print(key, "üçgen:", ps2.tri_count(root))
    lib.export_glb(os.path.join(lib.MODELS, f"{key}.glb"), root)


def main():
    only = os.environ.get("EW_ONLY")
    for key in UNITS:
        if not only or only == key:
            build(key)


if __name__ == "__main__":
    main()
