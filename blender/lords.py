"""Cehennem efendileri (padrosum.uk "Cehennem Efendileri"): Lucifer'in safına
geçen büyük melekler, PS2 bütçesi. Meleklerin gövdesi (angels.figure) koyu
renklerle, kırık hale ve boynuzla kurulur; her efendiye kendi günahının
işaretleri eklenir. Beelzebub (sinek başlı obur) ve Satan (yılan gövdeli
ayartıcı) ayrı kurulur.

Ayakları orijinde, yüzleri -Y'ye dönük; Body, Head, kanat ve kol eklemleri
rigkit.rig ile.
"""

import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import angels  # noqa: E402
import lib  # noqa: E402
import ps2  # noqa: E402
from demons import membrane  # noqa: E402
from rigkit import eye, horn, rig, teeth  # noqa: E402

V = Vector

FALLEN = dict(robe_dark=(0.05, 0.03, 0.04), wing_tip=(0.06, 0.03, 0.03), broken_halo=True, horns=True, span=1.05)


def crown(name, loc, r, n, height, material):
    """Diken taç: halka ve sivri uçlar (Head eklemine)."""
    out = [ps2.tube(f"{name}ring", V(loc) + V((0, 0, -0.02)), V(loc) + V((0, 0, 0.03)), r, r, material, seg=10)]
    for k in range(n):
        a = k / n * math.tau
        base = V(loc) + V((math.cos(a) * r, math.sin(a) * r, 0.02))
        out.append(ps2.spike(f"{name}sp{k}", base, base + V((0, 0, height * (1.3 if k % 2 == 0 else 0.8))), 0.025, material, seg=4))
    return out


# ---------------------------------------------------------------- günah işaretleri

def mammon_extra(m, o):
    """Altın taç, altın kese ve sikkeler, asa."""
    gold = ps2.flat("mam-gold", (1.0, 0.78, 0.25), emit=(0.6, 0.42, 0.08), strength=1.2, metal=0.8, rough=0.35)
    sack = ps2.tmat("mam-sack", ps2.tex_cloth(901, (0.45, 0.3, 0.14), (0.2, 0.1, 0.04), 32, 0.2))
    h = V(o["hand_l"])
    body = [ps2.ball("staffsack", h + V((0, -0.04, -0.16)), (0.13, 0.12, 0.15), sack, seg=8, rings=6),
            ps2.tube("staffsackneck", h + V((0, -0.04, -0.03)), h + V((0, -0.04, 0.03)), 0.05, 0.035, sack, seg=6)]
    for k in range(5):
        a = k * 1.3
        body.append(ps2.tube(f"staffcoin{k}", h + V((math.cos(a) * 0.06, -0.12, -0.08 - k * 0.04)),
                             h + V((math.cos(a) * 0.06, -0.13, -0.075 - k * 0.04)), 0.03, 0.03, gold, seg=8))
    # boyunda sikke kolyesi
    for k in range(7):
        a = math.pi * (0.15 + k * 0.7 / 6)
        body.append(ps2.tube(f"coin{k}", V((math.cos(a) * 0.2, -0.17 - math.sin(a) * 0.04, 1.52 - math.sin(a) * 0.08)),
                             V((math.cos(a) * 0.2, -0.19 - math.sin(a) * 0.04, 1.52 - math.sin(a) * 0.08)), 0.035, 0.035, gold, seg=8))
    head = crown("crown", (0, -0.03, 2.0), 0.12, 7, 0.1, gold)
    return body + angels.staff(o["hand_r"], m, (1.0, 0.8, 0.2)), head


def belphegor_extra(m, o):
    """Koç boynuzları, keçi sakalı, elde garip bir alet (teknoloji, rahatlık)."""
    horn_m = ps2.tmat("bel-horn", ps2.tex_bone(911, 32, 0.6))
    beard = ps2.tmat("bel-beard", ps2.tex_hair(912, 32, (0.55, 0.5, 0.6)))
    brass = ps2.flat("bel-brass", (0.7, 0.55, 0.25), metal=0.7, rough=0.4)
    glow = ps2.flat("bel-screen", (0.4, 1.0, 0.8), emit=(0.3, 1.0, 0.7), strength=4.0)
    head = [ps2.spike("beard", (0, -0.13, 1.79), (0, -0.16, 1.55), 0.07, beard, seg=6)]
    for sx in (-1, 1):
        head += horn(f"ram{sx}", (sx * 0.1, -0.02, 1.98),
                     [(sx * 0.09, 0.04, 0.05), (sx * 0.05, 0.08, -0.06), (sx * -0.01, 0.0, -0.09), (sx * 0.0, -0.06, -0.03)],
                     0.045, horn_m, seg=6)
    h = V(o["hand_l"])
    body = [ps2.box("staffbox", h + V((0, -0.06, 0.05)), (0.18, 0.12, 0.1), brass),
            ps2.box("staffscreen", h + V((0, -0.125, 0.06)), (0.13, 0.01, 0.06), glow)]
    for k in range(3):
        body.append(ps2.tube(f"staffgear{k}", h + V((-0.06 + k * 0.06, -0.02, 0.11)), h + V((-0.06 + k * 0.06, -0.02, 0.14)),
                             0.03, 0.03, brass, seg=6))
    return body + angels.staff(o["hand_r"], m, (0.4, 1.0, 0.8)), head


def baal_extra(m, o):
    """Boğa başı ve boynuzları, arkada güneş kursu, kurban bıçağı."""
    hide = ps2.tmat("baal-hide", ps2.tex_skin(921, (0.35, 0.18, 0.1), (0.15, 0.06, 0.03), 32))
    horn_m = ps2.tmat("baal-horn", ps2.tex_bone(922, 32, 0.4))
    sun = ps2.flat("baal-sun", (0.85, 0.42, 0.08), emit=(0.7, 0.28, 0.03), strength=1.2)
    void = ps2.flat("baal-nostril", (0.05, 0.0, 0.0))
    head = [ps2.ball("snout", (0, -0.19, 1.84), (0.09, 0.08, 0.07), hide, seg=8, rings=6),
            ps2.ball("brow", (0, -0.1, 1.94), (0.14, 0.1, 0.08), hide, seg=8, rings=5)]
    for sx in (-1, 1):
        head.append(ps2.ball(f"nost{sx}", (sx * 0.035, -0.265, 1.83), (0.015, 0.01, 0.015), void, seg=5, rings=3))
        head += horn(f"bull{sx}", (sx * 0.12, -0.06, 1.97),
                     [(sx * 0.12, 0.0, 0.02), (sx * 0.1, -0.02, 0.07), (sx * 0.02, -0.03, 0.1)], 0.045, horn_m, seg=6)
    bpy.ops.mesh.primitive_cylinder_add(vertices=16, radius=0.24, depth=0.02, location=(0, 0.2, 1.97), rotation=(math.pi / 2, 0, 0))
    disc = bpy.context.active_object
    disc.name = "sundisc"
    disc.data.materials.append(sun)
    head.append(disc)
    h = V(o["hand_r"])
    knife = [ps2.box("staffhilt", h + V((0, -0.02, 0.0)), (0.04, 0.04, 0.12), m["trim"]),
             ps2.spike("staffknife", h + V((0, -0.03, 0.06)), h + V((0, -0.08, 0.45)), 0.05, m["armor"], seg=4)]
    return knife, head


def asmodeus_extra(m, o):
    """Üç baş (boğa, insan, koç), alevli kılıç: öfkenin efendisi."""
    hide = ps2.tmat("asm-hide", ps2.tex_skin(931, (0.55, 0.12, 0.08), (0.25, 0.04, 0.02), 32))
    horn_m = ps2.tmat("asm-horn", ps2.tex_bone(932, 32, 0.7))
    eyem = ps2.flat("asm-eye", (1.0, 0.4, 0.1), emit=(1.0, 0.35, 0.05), strength=4.0)
    head = []
    for sx, kind in ((-1, "bull"), (1, "ram")):
        c = V((sx * 0.2, -0.02, 1.8))
        head.append(ps2.ball(f"{kind}head", c, (0.08, 0.09, 0.08), hide, seg=8, rings=6))
        head.append(ps2.ball(f"{kind}snout", c + V((sx * 0.01, -0.08, -0.02)), (0.05, 0.05, 0.04), hide, seg=6, rings=4))
        head.append(eye(f"{kind}eye", c + V((sx * 0.03, -0.075, 0.02)), 0.012, eyem))
        if kind == "bull":
            head.append(ps2.spike("bullhorn", c + V((-0.05, 0, 0.05)), c + V((-0.16, -0.03, 0.12)), 0.025, horn_m, seg=4))
        else:
            head += horn("ramhorn", c + V((0.04, 0.02, 0.05)), [(0.06, 0.04, 0.02), (0.03, 0.04, -0.05), (-0.02, -0.02, -0.04)],
                         0.03, horn_m, seg=5)
    return angels.sword(o["hand_r"], m, flame=True), head


def astaroth_extra(m, o):
    """Kitap ve elde yılan: geçmişin ve geleceğin bilgisi."""
    page = ps2.flat("ast-page", (0.9, 0.85, 0.7))
    cover = ps2.tmat("ast-cover", ps2.tex_cloth(941, (0.15, 0.1, 0.3), (0.05, 0.02, 0.1), 32, 0.1))
    scale = ps2.tmat("ast-snake", ps2.tex_skin(942, (0.2, 0.45, 0.25), (0.05, 0.15, 0.05), 32, spots=0.3))
    glow = ps2.flat("ast-rune", (0.5, 0.7, 1.0), emit=(0.4, 0.6, 1.0), strength=4.0)
    h = V(o["hand_l"])
    body = [ps2.box("staffbook", h + V((0, -0.08, 0.04)), (0.26, 0.18, 0.04), cover, rot=(0.5, 0, 0)),
            ps2.box("staffpages", h + V((0, -0.1, 0.07)), (0.23, 0.15, 0.03), page, rot=(0.5, 0, 0)),
            ps2.box("staffrune", h + V((0, -0.12, 0.1)), (0.1, 0.06, 0.005), glow, rot=(0.5, 0, 0))]
    r = V(o["hand_r"])
    pts = [r + V((0.0, 0.0, -0.05)), r + V((0.05, -0.08, 0.1)), r + V((-0.03, -0.12, 0.25)), r + V((0.02, -0.18, 0.38))]
    for k in range(3):
        body.append(ps2.tube(f"staffsnake{k}", pts[k], pts[k + 1], 0.03 - k * 0.006, 0.026 - k * 0.006, scale, seg=5))
    body.append(ps2.ball("staffsnakehead", pts[3] + V((0, -0.03, 0.01)), (0.035, 0.05, 0.025), scale, seg=6, rings=4))
    return body, []


LORDS = {
    "mammon": dict(seed=301, robe=(0.12, 0.2, 0.12), cloak=(0.1, 0.3, 0.12), armor=(0.85, 0.65, 0.2),
                   metal=(1.0, 0.75, 0.2), skin=(0.85, 0.7, 0.45), hair=(0.2, 0.15, 0.05), wing=(0.25, 0.2, 0.08),
                   eye=(1.0, 0.85, 0.2), halo=(1.0, 0.75, 0.15), hand_l=(-0.33, -0.28, 1.15), extra=mammon_extra),
    "belphegor": dict(seed=311, robe=(0.3, 0.22, 0.35), cloak=(0.22, 0.12, 0.3), armor=(0.4, 0.35, 0.42),
                      metal=(0.6, 0.5, 0.35), skin=(0.65, 0.58, 0.72), hair=(0.5, 0.45, 0.55), wing=(0.3, 0.25, 0.35),
                      eye=(0.4, 1.0, 0.8), halo=(0.4, 0.9, 0.7), span=0.9, hand_l=(-0.3, -0.3, 1.2), extra=belphegor_extra),
    "baal": dict(seed=321, robe=(0.4, 0.12, 0.05), cloak=(0.55, 0.25, 0.05), armor=(0.6, 0.38, 0.18),
                 metal=(0.85, 0.5, 0.18), skin=(0.4, 0.22, 0.12), hair=(0.15, 0.08, 0.04), wing=(0.35, 0.15, 0.05),
                 eye=(1.0, 0.5, 0.1), halo=(1.0, 0.5, 0.1), horns=False, hand_r=(0.36, -0.3, 1.2), extra=baal_extra),
    "asmodeus": dict(seed=331, robe=(0.35, 0.04, 0.04), cloak=(0.2, 0.02, 0.02), armor=(0.5, 0.1, 0.08),
                     metal=(0.3, 0.25, 0.25), skin=(0.75, 0.3, 0.25), hair=(0.1, 0.05, 0.05), wing=(0.2, 0.05, 0.05),
                     eye=(1.0, 0.35, 0.1), halo=(1.0, 0.25, 0.05), helm=True, hand_r=(0.38, -0.3, 1.25), extra=asmodeus_extra),
    "astaroth": dict(seed=341, robe=(0.1, 0.1, 0.22), cloak=(0.08, 0.06, 0.2), armor=(0.25, 0.28, 0.4),
                     metal=(0.55, 0.6, 0.8), skin=(0.65, 0.72, 0.85), hair=(0.85, 0.88, 0.95), wing=(0.15, 0.18, 0.35),
                     eye=(0.5, 0.7, 1.0), halo=(0.45, 0.6, 1.0), hand_l=(-0.28, -0.3, 1.25), extra=astaroth_extra),
}


def build_figure(key):
    o = dict(angels.BASE)
    o.update(FALLEN)
    o.update(LORDS[key])
    o["key"] = key
    lib.reset()
    root = lib.empty(key)
    body, head, neck, m = angels.figure(o)
    extra_body, extra_head = o["extra"](m, o)
    rig(root, body + extra_body, head + extra_head, neck)
    return root


# ---------------------------------------------------------------- Beelzebub

def build_beelzebub():
    """Sineklerin efendisi: şiş gövde, sinek başı (bileşik gözler, hortum),
    saydam böcek kanatları, çürük taç."""
    lib.reset()
    root = lib.empty("beelzebub")
    shell = ps2.tmat("bz-shell", ps2.tex_skin(951, (0.18, 0.22, 0.12), (0.05, 0.08, 0.02), 64, spots=0.3))
    belly = ps2.tmat("bz-belly", ps2.tex_skin(952, (0.45, 0.5, 0.25), (0.25, 0.3, 0.1), 64, spots=0.2))
    hair = ps2.flat("bz-hair", (0.05, 0.05, 0.04))
    compound = ps2.tmat("bz-eye", ps2.image("bz-facets", 16, lambda u, v: (0.75, 0.08, 0.05) if (int(u * 16) + int(v * 16)) % 2 else (0.45, 0.02, 0.02)),
                        emit=(0.6, 0.05, 0.02), strength=1.5)
    wing = ps2.flat("bz-wing", (0.75, 0.85, 0.8), emit=(0.25, 0.3, 0.28), strength=1.0, double=True, rough=0.2)
    vein = ps2.flat("bz-vein", (0.15, 0.12, 0.08))
    rot = ps2.flat("bz-crown", (0.55, 0.45, 0.2), metal=0.5, rough=0.6)
    body = []
    for sx in (-1, 1):
        body += ps2.limb(f"leg{sx}", [(sx * 0.2, 0.05, 0.62), (sx * 0.28, -0.05, 0.32), (sx * 0.24, 0.0, 0.05)],
                         [0.1, 0.08, 0.06], shell, seg=6)
        body.append(ps2.box(f"foot{sx}", (sx * 0.24, -0.05, 0.03), (0.12, 0.2, 0.06), hair))
    body.append(ps2.ball("gut", (0, -0.02, 0.98), (0.45, 0.42, 0.42), shell, seg=12, rings=9))
    body.append(ps2.ball("bellyfront", (0, -0.25, 0.92), (0.34, 0.2, 0.32), belly, seg=10, rings=7))
    for k in range(4):  # karın halkaları
        z = 0.72 + k * 0.13
        body.append(ps2.tube(f"ring{k}", (0, -0.03, z), (0, -0.03, z + 0.02), 0.4 - abs(k - 1.5) * 0.05, None, hair, seg=12))
    body.append(ps2.ball("chest", (0, 0.0, 1.38), (0.34, 0.28, 0.22), shell, seg=10, rings=7))
    for sx in (-1, 1):
        wrist = V((sx * 0.42, -0.3, 1.12))
        body += ps2.limb(f"arm{sx}", [(sx * 0.34, 0.0, 1.45), (sx * 0.5, -0.2, 1.3), wrist], [0.08, 0.065, 0.05], shell, seg=6)
        body.append(ps2.ball(f"fist{sx}", wrist, (0.06, 0.07, 0.05), shell, seg=6, rings=4))
        # ikinci çift ince böcek kolu
        body += ps2.limb(f"bugarm{sx}", [(sx * 0.3, -0.1, 1.15), (sx * 0.5, -0.3, 1.0), (sx * 0.4, -0.45, 0.85)],
                         [0.025, 0.02, 0.015], hair, seg=4)
        # saydam kanatlar: iki çift, damarlı
        r0 = V((sx * 0.12, 0.25, 1.48))
        for j, (dx, dz) in enumerate(((0.95, 0.35), (0.75, -0.25))):
            tip = r0 + V((sx * dx, 0.35, dz))
            mid = r0 + V((sx * dx * 0.55, 0.38, dz + 0.18))
            low = r0 + V((sx * dx * 0.5, 0.3, dz - 0.15))
            body.append(membrane(f"wing{sx}{j}", [r0, mid, tip, low], wing))
            body.append(ps2.tube(f"wf{sx}{j}", r0, tip, 0.008, 0.004, vein, seg=3))
    neck = V((0, -0.05, 1.56))
    head = [ps2.ball("skull", (0, -0.08, 1.7), (0.16, 0.15, 0.14), shell, seg=9, rings=7)]
    for sx in (-1, 1):
        head.append(ps2.ball(f"ceye{sx}", (sx * 0.12, -0.16, 1.73), (0.1, 0.09, 0.11), compound, seg=10, rings=8))
        head.append(ps2.spike(f"antenna{sx}", (sx * 0.04, -0.17, 1.83), (sx * 0.14, -0.3, 1.98), 0.01, hair, seg=3))
    head += [ps2.tube("proboscis", (0, -0.22, 1.63), (0, -0.3, 1.45), 0.035, 0.015, hair, seg=5),
             ps2.ball("probtip", (0, -0.3, 1.44), (0.035, 0.035, 0.02), hair, seg=5, rings=4)]
    head += crown("crown", (0, -0.06, 1.83), 0.1, 5, 0.08, rot)
    rig(root, body, head, neck)
    return root


# ---------------------------------------------------------------- Satan

def build_satan():
    """Ayartıcı: belden aşağısı kıvrılmış yılan, kobra yakası, elde elma
    (Havva'ya fısıldayan)."""
    lib.reset()
    root = lib.empty("satan")
    scale = ps2.tmat("st-scale", ps2.tex_skin(961, (0.15, 0.32, 0.18), (0.04, 0.12, 0.05), 64, spots=0.35))
    belly = ps2.tmat("st-belly", ps2.tex_skin(962, (0.6, 0.55, 0.3), (0.35, 0.3, 0.12), 64))
    hood_m = ps2.tmat("st-hood", ps2.tex_skin(963, (0.2, 0.4, 0.2), (0.6, 0.5, 0.15), 64, spots=0.5), double=True)
    eyem = ps2.flat("st-eye", (1.0, 0.9, 0.2), emit=(1.0, 0.85, 0.1), strength=4.0)
    pupil = ps2.flat("st-pupil", (0.0, 0.0, 0.0))
    tongue = ps2.flat("st-tongue", (0.75, 0.1, 0.15))
    apple = ps2.flat("st-apple", (0.85, 0.08, 0.06), rough=0.3)
    leaf = ps2.flat("st-leaf", (0.2, 0.55, 0.15))
    fang = ps2.flat("st-fang", (0.95, 0.92, 0.85))
    body = []
    # yılan kangalı: yerde iki halka, sonra gövdeye yükselen kuyruk
    pts = []
    for k in range(29):
        t = k / 28
        a = t * math.tau * 1.6
        r = 0.42 - t * 0.2
        pts.append(V((math.cos(a) * r, 0.05 + math.sin(a) * r, 0.1 + t * 0.55)))
    pts.append(V((0, 0.0, 0.85)))
    pts.append(V((0, -0.02, 1.05)))
    for k in range(len(pts) - 1):
        r0 = 0.06 + (k / len(pts)) * 0.12
        body.append(ps2.tube(f"coil{k}", pts[k], pts[k + 1], r0, r0 + 0.005, scale, seg=7))
    body.append(ps2.spike("tailtip", pts[0], pts[0] + V((0.12, -0.08, -0.02)), 0.06, scale, seg=5))
    # insan gövdesi, pullu
    body.append(ps2.tube("waist", (0, -0.02, 1.0), (0, 0.0, 1.32), 0.18, 0.23, scale, seg=9))
    body.append(ps2.box("bellyplate", (0, -0.2, 1.18), (0.16, 0.03, 0.4), belly))
    body.append(ps2.ball("chest", (0, 0.0, 1.45), (0.27, 0.19, 0.21), scale, seg=10, rings=7))
    for sx in (-1, 1):
        sh = V((sx * 0.3, 0.0, 1.56))
        hand = V((sx * 0.34, -0.3, 1.25)) if sx < 0 else V((0.3, -0.22, 1.12))
        elbow = sh + (hand - sh) * 0.5 + V((sx * 0.12, 0.08, -0.06))
        body += ps2.limb(f"arm{sx}", [sh, elbow, hand], [0.07, 0.06, 0.05], scale, seg=6)
        body.append(ps2.ball(f"fist{sx}", hand, (0.05, 0.055, 0.05), scale, seg=6, rings=4))
    # sol elde elma
    h = V((-0.34, -0.3, 1.25))
    body += [ps2.ball("staffapple", h + V((0, -0.06, 0.08)), (0.075, 0.075, 0.07), apple, seg=8, rings=6),
             ps2.tube("staffstem", h + V((0, -0.06, 0.14)), h + V((0.01, -0.06, 0.18)), 0.008, 0.006, leaf, seg=3),
             ps2.box("staffleaf", h + V((0.03, -0.06, 0.17)), (0.05, 0.005, 0.025), leaf, rot=(0, 0.5, 0))]
    neck = V((0, -0.02, 1.66))
    head = [ps2.tube("neck", (0, 0.0, 1.6), (0, -0.03, 1.76), 0.07, 0.065, scale),
            ps2.ball("skull", (0, -0.05, 1.86), (0.11, 0.14, 0.12), scale, seg=9, rings=7),
            ps2.ball("snout", (0, -0.16, 1.82), (0.07, 0.08, 0.05), scale, seg=8, rings=5),
            ps2.box("tongue", (0, -0.26, 1.79), (0.012, 0.1, 0.006), tongue),
            ps2.box("tongueL", (-0.015, -0.32, 1.79), (0.008, 0.04, 0.005), tongue, rot=(0, 0, 0.4)),
            ps2.box("tongueR", (0.015, -0.32, 1.79), (0.008, 0.04, 0.005), tongue, rot=(0, 0, -0.4))]
    for sx in (-1, 1):
        head.append(ps2.ball(f"eye{sx}", (sx * 0.06, -0.17, 1.89), (0.03, 0.02, 0.025), eyem, seg=7, rings=5))
        head.append(ps2.box(f"slit{sx}", (sx * 0.06, -0.19, 1.89), (0.006, 0.004, 0.035), pupil))
        head.append(ps2.spike(f"fang{sx}", (sx * 0.03, -0.21, 1.79), (sx * 0.03, -0.22, 1.73), 0.008, fang, seg=3))
    # kobra yakası: başın arkasında açılmış yelpaze
    hood = [V((0, 0.06, 1.75))]
    for k in range(9):
        a = math.pi * (0.05 + 0.9 * k / 8)
        hood.append(V((math.cos(a) * 0.3, 0.08, 1.78 + math.sin(a) * 0.32)))
    head.append(membrane("cobrahood", hood, hood_m))
    head += teeth("tu", (0, -0.2, 1.8), 0.06, 4, 0.015, fang, down=True)
    rig(root, body, head, neck)
    return root


def export(name, root):
    print(name, "üçgen:", ps2.tri_count(root))
    lib.export_glb(os.path.join(lib.MODELS, f"{name}.glb"), root)


def main():
    only = os.environ.get("EW_ONLY")
    for key in LORDS:
        if not only or only == key:
            export(key, build_figure(key))
    for key, build in (("beelzebub", build_beelzebub), ("satan", build_satan)):
        if not only or only == key:
            export(key, build())


if __name__ == "__main__":
    main()
